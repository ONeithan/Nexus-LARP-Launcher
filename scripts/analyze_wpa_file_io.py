"""Summarize individual read events exported from WPA's File I/O table."""
import argparse
import csv
from collections import Counter, defaultdict, OrderedDict
from itertools import groupby
import json
from math import ceil, isfinite
import ntpath
from pathlib import Path
import re
import sys


COLUMNS = {
    "process": ("Process", "Process Name", "Image Name"),
    "pid": ("PID", "Process ID"),
    "file": ("File Name", "Path", "File Path", "FileName"),
    "kind": ("I/O Type", "IO Type", "Type", "Operation", "Event Type"),
    "offset": ("Offset", "Byte Offset", "File Offset", "Offset (B)", "Offset (Bytes)"),
    "size": ("Size", "Size (B)", "Size (Bytes)", "I/O Size (Bytes)", "Transfer Size (Bytes)", "Bytes"),
    "time": ("Start Time (s)", "Time (s)", "Timestamp (s)"),
    "latency": ("Duration (ms)", "I/O Time (ms)", "IO Time (ms)", "Response Time (ms)"),
    "count": ("Count", "I/O Count"),
}
OPTIONAL = {"pid", "latency", "count"}


def resolve(headers):
    names = {}
    for key, aliases in COLUMNS.items():
        choices = {name.casefold() for name in aliases}
        hits = [name for name in headers if name.strip().casefold() in choices]
        if len(hits) > 1:
            raise ValueError(f"Ambiguous {key} columns: {hits}. Keep one.")
        if hits:
            names[key] = hits[0]
        elif key not in OPTIONAL:
            raise ValueError(f"Missing {key} column. Supported names: {', '.join(aliases)}")
    return names


def integer(value):
    number = int(value, 16 if value.lower().startswith("0x") else 10)
    if number < 0:
        raise ValueError("negative byte count or offset")
    return number


def real(value):
    x = float(value)
    if not isfinite(x) or x < 0:
        raise ValueError("expected a finite, nonnegative number")
    return x


def evaluate_prefetch(events, split):
    """Freeze transition counts at split. Test one predicted extent per read."""
    transitions = defaultdict(Counter)
    # Tied start times provide no order. Keep a gap on either side of each tie.
    ordered = sorted(events, key=lambda event: event[0])
    groups = []
    for timestamp, same_time in groupby(ordered, key=lambda event: event[0]):
        batch = list(same_time)
        groups.append((timestamp, batch[0][1] if len(batch) == 1 else None))
    train_count = sum(t < split for t, _ in events)
    if train_count < 2 or train_count == len(events):
        raise ValueError("Prefetch evaluation requires at least two reads before split and one after")
    for (_, previous), (t, current) in zip(groups, groups[1:]):
        if t >= split:
            break
        if previous and current:
            transitions[previous][current] += 1
    learned = {}
    for previous, choices in transitions.items():
        best = choices.most_common(2)
        if len(best) == 1 or best[0][1] > best[1][1]:
            learned[previous] = best[0][0]
    scores = {name: dict(issued=0, exact_hits=0, useful_bytes=0, unused_bytes=0)
              for name in ("learned_next_extent", "sequential_offset")}
    eligible = 0
    for (_, previous), (t, target) in zip(groups, groups[1:]):
        if t < split or previous is None or target is None:
            continue
        eligible += 1
        pid, path, offset, size = previous
        candidates = {"learned_next_extent": learned.get(previous),
                      "sequential_offset": (pid, path, offset + size, size)}
        for name, expected in candidates.items():
            if expected is None:
                continue
            score = scores[name]
            score["issued"] += 1
            if expected == target:
                score["exact_hits"] += 1
            # Only count the byte intersection with the immediately following read.
            overlap = 0
            if expected[:2] == target[:2]:
                lo = max(expected[2], target[2])
                hi = min(expected[2] + expected[3], target[2] + target[3])
                overlap = max(0, hi - lo)
            score["useful_bytes"] += overlap
            score["unused_bytes"] += expected[3] - overlap
    for score in scores.values():
        score["exact_hit_rate"] = score["exact_hits"] / score["issued"] if score["issued"] else None
        score["coverage"] = score["issued"] / eligible if eligible else None
    return {"split_time_s": split, "training_reads": train_count,
            "validation_reads": len(events) - train_count, "eligible_validation_reads": eligible,
            "trained_predecessors": len(learned), "strategies": scores}


def replay_lru(events, capacities):
    """Cold, read-only extent cache. Store only identities, never file contents."""
    ordered = sorted(events, key=lambda event: event[0])
    total_bytes = sum(extent[3] for _, extent in ordered)
    nonempty = sum(extent[3] > 0 for _, extent in ordered)
    reports = []
    for budget in sorted(set(capacities)):
        if budget < 0:
            raise ValueError("Cache capacity must be nonnegative")
        cache = OrderedDict()
        held = peak = hits = evictions = saved = bypassed = 0
        for _, extent in ordered:
            size = extent[3]
            if size == 0:
                continue
            if size > budget:
                bypassed += 1
                continue
            if extent in cache:
                hits += 1
                saved += size
                cache.move_to_end(extent)
                continue
            while held + size > budget:
                victim, _ = cache.popitem(last=False)
                held -= victim[3]
                evictions += 1
            cache[extent] = None
            held += size
            peak = max(peak, held)
        reports.append({"capacity_bytes": budget, "hits": hits, "misses": nonempty - hits,
                        "oversized_bypasses": bypassed, "evictions": evictions,
                        "peak_payload_bytes": peak, "avoided_request_bytes": saved,
                        "remaining_request_bytes": total_bytes - saved,
                        "hit_rate": hits / nonempty if nonempty else None})
    tied = sum(1 for i in range(1, len(ordered)) if ordered[i][0] == ordered[i-1][0])
    return {"read_requests": nonempty, "equal_timestamp_pairs": tied, "budgets": reports}


def summarize(stream, process, start=None, end=None, pid=None, delimiter=",", prefetch_split=None,
              cache_budgets=None):
    reader = csv.DictReader(stream, delimiter=delimiter)
    fields = resolve(reader.fieldnames or [])
    paths = Counter()
    bytes_by_path = Counter()
    repeat_by_path = Counter()
    extents = set()
    latencies = []
    times = []
    events = []
    proc_ids = set()
    for row in reader:
        try:
            if row[fields["kind"]].strip().casefold() not in {"read", "fileread", "fileio/read"}:
                continue
            proc = row[fields["process"]].strip()
            match = re.fullmatch(r"(.*?)\s*\((\d+)\)", proc)
            parsed_pid = match.group(2) if match else ""
            name = ntpath.basename(match.group(1).strip() if match else proc)
            if name.casefold() != process.casefold():
                continue
            raw_pid = row[fields["pid"]].strip() if "pid" in fields else ""
            if parsed_pid and raw_pid and parsed_pid != raw_pid:
                raise ValueError("process label and PID column disagree")
            proc_id = raw_pid or parsed_pid
            if pid and not proc_id:
                raise ValueError("specified PID unavailable in export")
            if pid and proc_id != pid:
                continue
            t = real(row[fields["time"]])
            if (start is not None and t < start) or (end is not None and t >= end):
                continue
            if "count" in fields and integer(row[fields["count"]].strip()) != 1:
                raise ValueError("aggregate rows unsupported; export individual events")
            file_name = row[fields["file"]].strip()
            if not file_name:
                raise ValueError("missing file path")
            path = ntpath.normcase(ntpath.normpath(file_name))
            address = integer(row[fields["offset"]].strip())
            size = integer(row[fields["size"]].strip())
            extent = (proc_id, path, address, size)
            if prefetch_split is not None or cache_budgets:
                events.append((t, extent))
            if extent in extents:
                repeat_by_path[path] += size
            extents.add(extent)
            paths[path] += 1
            bytes_by_path[path] += size
            times.append(t)
            proc_ids.add(proc_id)
            if "latency" in fields and row[fields["latency"]].strip():
                latencies.append(real(row[fields["latency"]]))
        except (TypeError, AttributeError, ValueError) as exc:
            raise ValueError(f"Row {reader.line_num}: {exc}") from exc
    if len(proc_ids) > 1 and not pid:
        raise ValueError(f"Multiple instances of {process}: {sorted(proc_ids)}. Specify --pid.")
    latencies.sort()
    report = {
        "process": process, "pid": next(iter(proc_ids), "") or None,
        "interval_s": [start, end], "observed_range_s": [min(times), max(times)] if times else None,
        "reads": len(times), "bytes": sum(bytes_by_path.values()),
        "repeat_reads": len(times) - len(extents), "repeat_bytes": sum(repeat_by_path.values()),
        "latency_samples": len(latencies),
        "p95_io_ms": latencies[ceil(len(latencies)*0.95)-1] if latencies else None,
        "files": [{"file": p, "reads": paths[p], "bytes": n, "repeat_bytes": repeat_by_path[p]}
                  for p, n in bytes_by_path.most_common()],
    }
    if prefetch_split is not None:
        report["prefetch"] = evaluate_prefetch(events, prefetch_split)
    if cache_budgets:
        report["cache_lru"] = replay_lru(events, cache_budgets)
    return report


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("csv", type=Path)
    p.add_argument("--process", default="larp.exe")
    p.add_argument("--pid")
    p.add_argument("--start", type=real)
    p.add_argument("--end", type=real)
    p.add_argument("--delimiter", choices=[",", ";", "tab"], default=",")
    p.add_argument("--encoding", default="utf-8-sig")
    p.add_argument("--cache-mib", nargs="+", type=integer, help="Replay cold LRU cache at these capacities (MiB)")
    p.add_argument("--prefetch-split", type=real, help="Validate prefetch at/after this trace time (seconds)")
    p.add_argument("--out", type=Path)
    args = p.parse_args()
    if args.start is not None and args.end is not None and args.end <= args.start:
        p.error("--end must be greater than --start")
    try:
        with args.csv.open(encoding=args.encoding, newline="") as source:
            result = summarize(source, args.process, args.start, args.end, args.pid,
                               "\t" if args.delimiter == "tab" else args.delimiter, args.prefetch_split,
                               [v * 1024 * 1024 for v in args.cache_mib] if args.cache_mib else None)
        text = json.dumps(result, ensure_ascii=False, indent=2)
        if args.out:
            args.out.write_text(text + "\n", encoding="utf-8")
        else:
            print(text)
    except (ValueError, OSError, csv.Error) as exc:
        p.exit(2, f"{exc}\n")


if __name__ == "__main__":
    main()
