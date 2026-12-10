"""Inspect a single recorded LARP session and optional decoded DRED evidence offline."""
import argparse
import bisect
import json
import re
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from statistics import median

ANSI = re.compile(r"\x1b\[[0-9;]*m")
STAMP = re.compile(r"^\[?(\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(?:\.\d+)?(?:Z|[+-]\d\d:\d\d)?)")
FRAME = re.compile(r"larp_gpu::host:\s*([\d.]+) fps, ([\d.]+) ms/frame")
MEMORY = re.compile(r"card's own in use (\d+) MB of a budget of (\d+) MB, the PC's shared with the card in use (\d+) MB")
DRAWS = re.compile(r"(\d+) draws/frame")
COMMIT = re.compile(r"; process commit (\d+) MB; system commit (?:(\d+) of (\d+) MB|unknown)")
SIGNS = {
    "device_removed": re.compile(r"\b(?:DXGI_ERROR_DEVICE_REMOVED|0x887a0005)\b|(?<!\d)-2005270523\b", re.I),
    "device_hung": re.compile(r"\b(?:DXGI_ERROR_DEVICE_HUNG|0x887a0006)\b|(?<!\d)-2005270522\b", re.I),
    "page_fault": re.compile(r"\b(?:GPU page fault|DRED[^\n]{0,35}page fault|PageFaultVA)\b", re.I),
    "barrier": re.compile(r"\b(?:RESOURCE_BARRIER_[A-Z_]+|D3D12_BARRIER_SYNC_NONE)\b|\bbarrier\b.{0,70}\b(?:invalid|mismatch)\b", re.I),
}


def utc_time(raw, offset=None):
    match = STAMP.match(raw)
    if not match:
        return None
    try:
        date = datetime.fromisoformat(match[1].replace("Z", "+00:00"))
        if date.tzinfo is None:
            if offset is None:
                return None
            date = datetime.fromisoformat(match[1] + offset)
        return date.astimezone(timezone.utc)
    except ValueError:
        return None


def parse_session(paths, offset, commit_summary=None):
    observations, samples, memory_rows = [], [], []
    for source in paths:
        last_workload = None
        with source.open("r", encoding="utf-8-sig", errors="replace") as fp:
            for number, raw in enumerate(fp, 1):
                line = ANSI.sub("", raw.rstrip())
                frame = FRAME.search(line)
                if frame:
                    last_workload = None
                    stamp = utc_time(line, offset)
                    if stamp:
                        samples.append((stamp, {"source": source.name, "line": number,
                                                "fps": float(frame[1]), "ms_per_frame": float(frame[2])}))
                        draws = DRAWS.search(line)
                        if draws:
                            last_workload = (stamp, int(draws[1]))
                mem = MEMORY.search(line)
                if mem and commit_summary is not None:
                    commit = COMMIT.search(line)
                    if commit:
                        commit_summary["samples"] += 1
                        used = int(commit[1])
                        peak = commit_summary["peak_process_mib"]
                        commit_summary["peak_process_mib"] = used if peak is None else max(used, peak)
                        if commit[2] is not None:
                            commit_summary["system_samples"] += 1
                            headroom = int(commit[3]) - int(commit[2])
                            previous = commit_summary["min_system_headroom_mib"]
                            commit_summary["min_system_headroom_mib"] = headroom if previous is None else min(headroom, previous)
                if mem and last_workload:
                    stamp = utc_time(line, offset)
                    previous, draws = last_workload
                    if stamp and 0 <= (stamp - previous).total_seconds() <= 1:
                        memory_rows.append((stamp, draws, *map(int, mem.groups())))
                    last_workload = None
                signs = [key for key, pattern in SIGNS.items() if pattern.search(line)]
                if signs:
                    observations.append((utc_time(line, offset), {
                        "source": source.name, "line": number, "signatures_mentioned": signs,
                        "excerpt": line[:700],
                    }))
    return observations, samples, memory_rows


def decoded(path, offset):
    """Read a normalized JSON projection from a decoded dump (see docs)."""
    data = json.loads(path.read_text(encoding="utf-8-sig"))
    if not isinstance(data, dict) or data.get("schema") != "nexus-dred-1":
        raise ValueError("Expected a decoded nexus-dred-1 object (see docs/GPU-FAULTS.md)")
    crumbs = []
    for node in data.get("breadcrumbs", []):
        ops, completed = node["operations"], node["completed_count"]
        if not isinstance(ops, list) or not all(isinstance(op, str) for op in ops):
            raise ValueError("operations must be an ordered list of decoded D3D12 operations")
        if type(completed) != int or not 0 <= completed <= len(ops):
            raise ValueError("completed_count lies outside operations")
        crumbs.append({"queue": node["queue"], "command_list": node["command_list"],
                       "completed_count": completed, "total_count": len(ops),
                       "last_completed": ops[completed-1] if completed else None,
                       "first_unconfirmed": ops[completed] if completed < len(ops) else None})
    page = data.get("page_fault") or {}
    raw_va = page.get("address")
    va = int(raw_va, 0) if isinstance(raw_va, str) else raw_va
    if va is not None and (type(va) != int or not 0 <= va < 1 << 64):
        raise ValueError("Invalid GPU virtual address")
    evidence = {"source": path.name, "device_removed_reason": data.get("device_removed_reason"),
                "breadcrumbs": crumbs, "page_fault_va": hex(va) if va else None,
                "existing_allocation_matches": page.get("existing", []),
                "recently_freed_allocation_matches": page.get("recently_freed", [])}
    return utc_time(data.get("timestamp", ""), offset), evidence


def memory_trends(rows):
    """Three consecutive five-minute windows, grouped by draw count after warmup."""
    if not rows:
        return {"paired_samples": 0, "comparable_triplets": 0, "growth_signals": []}
    rows = sorted(rows)
    first = rows[0][0]
    windows = {}
    for stamp, draws, local, budget, shared in rows:
        window = int((stamp - first).total_seconds()) // 300
        if window == 0:
            continue
        windows.setdefault((draws // 1000, window), []).append((local, budget, shared))
    triplets, signals = 0, []
    for band, window in sorted(windows):
        groups = [windows.get((band, w), []) for w in range(window, window + 3)]
        if any(len(g) < 5 for g in groups):
            continue
        triplets += 1
        usage = [median(v[0] for v in g) for g in groups]
        # A change in the process budget may independently cause a residency shift.
        budgets = [median(v[1] for v in g) for g in groups]
        if max(budgets) - min(budgets) > 256:
            continue
        if usage[1] - usage[0] >= 64 and usage[2] - usage[1] >= 64:
            signals.append({"draws_per_frame": [band * 1000, band * 1000 + 999],
                            "minutes_from_first_memory_sample": [5 * window, 5 * (window + 3)],
                            "counts": [len(g) for g in groups], "median_local_mb": usage,
                            "median_budget_mb": budgets,
                            "median_shared_mb": [median(v[2] for v in g) for g in groups]})
    return {"paired_samples": len(rows), "comparable_triplets": triplets, "growth_signals": signals}


def compare_memory(paths, offset):
    summaries = []
    seen = set()
    session_ids = set()
    for p in paths:
        resolved = p.resolve()
        folder = resolved if resolved.is_dir() else resolved.parent
        if folder in seen:
            raise ValueError("Each comparison input must be from a distinct session directory")
        seen.add(folder)
        result = analyze(p, offset=offset)
        meta = folder / "session.json"
        context = json.loads(meta.read_text(encoding="utf-8-sig")) if meta.is_file() else {}
        session_id = context.get("id")
        if session_id:
            if session_id in session_ids:
                raise ValueError(f"Recorded session {session_id} appears more than once")
            session_ids.add(session_id)
        summaries.append({"session": folder.name,
                          "conditions": {k: context.get(k) for k in
                                         ("version", "profile", "execution_mode", "render", "swap_chain", "xefg_last_enabled")},
                          "memory": result["memory_trends"]})
    coverage = {}
    for item in summaries:
        # Require matching known session configuration before grouping observations.
        conditions = tuple(item["conditions"].values())
        if any(value is None or (isinstance(value, str) and not value.strip()) for value in conditions):
            continue
        for band in {signal["draws_per_frame"][0] for signal in item["memory"]["growth_signals"]}:
            coverage.setdefault((conditions, band), []).append(item["session"])
    return {"sessions": summaries, "repeated_growth_signals": [
        {"draws_per_frame": [band, band + 999], "sessions": matches}
        for (_, band), matches in coverage.items() if len(matches) >= 2]}


def analyze(session, dred=None, offset=None, window_seconds=15):
    paths = [session] if session.is_file() else [session / n for n in ("play.log", "play.log.err", "crashes.log")
                                                if (session / n).is_file()]
    if not paths:
        raise ValueError("Expected a recorded session directory or a log file")
    commit = {"samples": 0, "system_samples": 0, "peak_process_mib": None, "min_system_headroom_mib": None}
    events, samples, memory_rows = parse_session(paths, offset, commit)
    samples.sort(key=lambda row: row[0])
    times = [t for t, _ in samples]
    counts = Counter(s for _, event in events for s in event["signatures_mentioned"])
    captures = [decoded(dred, offset)] if dred else []
    for stamp, item in events + captures:
        item["utc"] = stamp.isoformat() if stamp else None
        item["preceding_engine_sample"] = None
        if stamp:
            n = bisect.bisect_right(times, stamp) - 1
            if n >= 0:
                delta = (stamp - times[n]).total_seconds()
                if delta <= window_seconds:
                    item["preceding_engine_sample"] = dict(samples[n][1], seconds_before=delta)
    return {"sources": [p.name for p in paths], "timed_engine_samples": len(samples), "windows_commit": commit,
            "memory_trends": memory_trends(memory_rows),
            "log_signature_counts": counts, "log_observations": [item for _, item in events],
            "decoded_dred": [item for _, item in captures]}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("session", type=Path)
    parser.add_argument("--dred", type=Path, help="Decoded nexus-dred-1 JSON from this session")
    parser.add_argument("--local-offset", help="e.g. --local-offset=-03:00 for timestamps with no zone")
    parser.add_argument("--compare", type=Path, action="append", help="Compare memory observations to another session (repeatable)")
    args = parser.parse_args()
    if args.local_offset and not re.fullmatch(r"[+-](?:[01]\d|2[0-3]):[0-5]\d", args.local_offset):
        parser.error("Expected local offset in +/-HH:MM format")
    try:
        report = analyze(args.session, args.dred, args.local_offset)
        if args.compare:
            report["memory_comparison"] = compare_memory([args.session, *args.compare], args.local_offset)
        print(json.dumps(report, indent=2, ensure_ascii=True))
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.exit(2, f"Cannot analyze session: {error}\n")
