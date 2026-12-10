"""Compare two controlled LARP captures over a 3-, 5- or 45-minute window. Reads local files only."""
import argparse
import hashlib
import json
import math
import re
from datetime import datetime, timedelta
from pathlib import Path
from statistics import mean

from analyze_gpu_faults import ANSI, FRAME, utc_time


DURATION = 180
MIN_SAMPLES = 30
MAX_GAP = 12
TEXT_CONTROLS = ("gpu", "driver", "cpu", "ram", "os_build", "route", "resolution", "preset")
HASH_CONTROLS = ("save_sha256", "settings_sha256")
XEFG_ACTIVE = re.compile(r"SetEnabled:\s*true,\s*result:\s*XEFG_SWAPCHAIN_RESULT_SUCCESS", re.I)


def digest_field(data, key):
    value = data.get(key)
    if not isinstance(value, str) or not re.fullmatch(r"[0-9a-fA-F]{64}", value):
        raise ValueError(f"Expected a SHA-256 digest for {key}")
    return value.lower()


def read_run(manifest, duration=DURATION):
    data = json.loads(manifest.read_text(encoding="utf-8-sig"))
    if not isinstance(data, dict) or data.get("schema") != "nexus-fps-gate-1":
        raise ValueError("Expected a nexus-fps-gate-1 manifest")
    controls = data["controls"]
    if not isinstance(controls, dict):
        raise ValueError("Expected controls object")
    for key in TEXT_CONTROLS:
        if not isinstance(controls.get(key), str) or not controls[key].strip():
            raise ValueError(f"Missing control: {key}")
    for key in HASH_CONTROLS:
        controls[key] = digest_field(controls, key)
    if controls.get("cache") not in ("cold", "warm") or controls.get("fg") != "off":
        raise ValueError("Specify cold/warm cache and FG off")
    if type(controls.get("card_times")) is not bool:
        raise ValueError("Specify card_times as true or false")
    engine = digest_field(data, "engine_sha256")
    start = datetime.fromisoformat(data["start"].replace("Z", "+00:00"))
    if start.tzinfo is None:
        raise ValueError("Route start needs a UTC offset")
    end = start + timedelta(seconds=duration)
    files = data["logs"]
    if not isinstance(files, list) or not files:
        raise ValueError("Expected a list of session logs")
    frames, sources, frame_digests = [], [], set()
    for entry in files:
        if not isinstance(entry, dict):
            raise ValueError("Expected log object with name and sha256")
        name = entry.get("name")
        expected = digest_field(entry, "sha256")
        if not isinstance(name, str) or not name.strip():
            raise ValueError("Expected a log file name")
        sha = hashlib.sha256()
        count_before = len(frames)
        with (manifest.parent / name).open("rb") as stream:
            for raw in stream:
                sha.update(raw)
                line = ANSI.sub("", raw.decode("utf-8-sig", errors="replace"))
                if XEFG_ACTIVE.search(line):
                    raise ValueError(f"FG activation found in session log {name}")
                frame = FRAME.search(line)
                if frame:
                    timestamp = utc_time(line)
                    if timestamp is None:
                        raise ValueError(f"Missing timestamp with UTC offset in {name}")
                    if start <= timestamp <= end:
                        fps = float(frame[1])
                        if not math.isfinite(fps):
                            raise ValueError(f"Invalid FPS in {name}")
                        frames.append((timestamp, fps))
        digest = sha.hexdigest()
        if digest != expected:
            raise ValueError(f"Log SHA-256 mismatch: {name}")
        if len(frames) > count_before:
            frame_digests.add(digest)
        sources.append({"file": name, "sha256": digest})
    if len(frames) < math.ceil(MIN_SAMPLES * duration / DURATION):
        raise ValueError(f"Only {len(frames)} engine FPS samples in the route window")
    frames.sort()
    times = [stamp for stamp, _ in frames]
    if len(set(times)) != len(times):
        raise ValueError("Duplicate host sample timestamp")
    boundaries = [start, *times, end]
    max_gap = max((b - a).total_seconds() for a, b in zip(boundaries, boundaries[1:]))
    if max_gap > MAX_GAP:
        raise ValueError(f"Coverage gap of {max_gap:.2f}s exceeds {MAX_GAP}s")
    values = sorted(fps for _, fps in frames)
    return {
        "engine_sha256": engine, "controls": controls, "start": start.isoformat(),
        "logs": sources, "samples": len(values), "largest_gap_s": max_gap,
        "sample_mean_base_fps": mean(values), "sample_p10_base_fps": values[math.ceil(.1 * len(values)) - 1],
        "sample_min_base_fps": values[0], "samples_below_5_fps": sum(fps < 5 for fps in values),
    }, frame_digests


def compare(baseline, candidate, tolerance=5, minimum_sample_fps=None, duration=DURATION):
    if duration not in (180, 300, 2700):
        raise ValueError("Supported capture windows are 180, 300 and 2700 seconds")
    if minimum_sample_fps is not None and not (math.isfinite(minimum_sample_fps) and minimum_sample_fps > 0):
        raise ValueError("minimum-sample-fps must be finite and positive")
    if not 0 <= tolerance < 100:
        raise ValueError("max-drop-pct must be in [0,100)")
    base, base_logs = read_run(baseline, duration)
    new, new_logs = read_run(candidate, duration)
    if base_logs & new_logs:
        raise ValueError("Both runs refer to the same frame log content")
    if base["engine_sha256"] == new["engine_sha256"]:
        raise ValueError("This comparison requires distinct engine binaries")
    names = set(base["controls"]) | set(new["controls"])
    changed = [key for key in sorted(names)
               if key not in base["controls"] or key not in new["controls"]
               or json.dumps(base["controls"][key], sort_keys=True) != json.dumps(new["controls"][key], sort_keys=True)]
    if changed:
        raise ValueError("Control mismatch: " + ", ".join(changed))
    failures = []
    for metric in ("sample_mean_base_fps", "sample_p10_base_fps"):
        if new[metric] < base[metric] * (1 - tolerance / 100):
            failures.append(metric)
    if new["samples_below_5_fps"]:
        failures.append("sample_below_5_fps")
    if minimum_sample_fps is not None and new["sample_min_base_fps"] < minimum_sample_fps:
        failures.append("candidate_below_requested_sample_floor")
    return {"minimum_sample_fps": minimum_sample_fps, "status": "fail" if failures else "pass", "failed_criteria": failures,
            "max_drop_pct": tolerance, "duration_s": duration, "baseline": base, "candidate": new}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--max-drop-pct", type=float, default=5)
    parser.add_argument("--minimum-sample-fps", type=float, help="Minimum observed candidate host FPS")
    parser.add_argument("--duration-seconds", type=int, choices=(180, 300, 2700), default=DURATION)
    args = parser.parse_args()
    try:
        result = compare(args.baseline, args.candidate, args.max_drop_pct, args.minimum_sample_fps, args.duration_seconds)
    except (OSError, ValueError, TypeError, KeyError, AttributeError, OverflowError) as exc:
        print(json.dumps({"status": "inconclusive", "reason": str(exc)}, ensure_ascii=True))
        return 2
    print(json.dumps(result, indent=2, ensure_ascii=True))
    return int(result["status"] == "fail")


if __name__ == "__main__":
    raise SystemExit(main())
