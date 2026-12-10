import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path

from gate_base_fps import compare


class RegressionGateTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.start = datetime(2026, 12, 9, 12, tzinfo=timezone.utc)
        self.baseline = self.write_run("base", [30] * 36)

    def write_run(self, name, fps, *, controls=None, missing=(), tail=""):
        run = self.root / name
        run.mkdir(exist_ok=True)
        start = self.start + timedelta(hours=int(name != "base"))
        rows = []
        for index, value in enumerate(fps):
            if index not in missing:
                time = start + timedelta(seconds=5 * (index + 1))
                rows.append(f"{time.isoformat()} INFO larp_gpu::host: {value} fps, 33.3 ms/frame")
        rows.append(f"{(start + timedelta(seconds=185)).isoformat()} INFO larp_gpu::host: 0 fps, 999 ms/frame")
        (run / "play.log.err").write_text("\n".join(rows), encoding="utf-8")
        (run / "OptiScaler.log").write_text(tail, encoding="utf-8")
        metadata = {"gpu": "Test GPU", "cpu": "Test CPU", "driver": "one", "os_build": "test",
                    "ram": "32 GiB", "route": "avenue", "resolution": "1080p", "preset": "S",
                    "save_sha256": "a" * 64, "settings_sha256": "c" * 64, "card_times": False,
                    "cache": "warm", "fg": "off"}
        metadata.update(controls or {})
        path = run / "run.json"
        logs = [{"name": n, "sha256": hashlib.sha256((run / n).read_bytes()).hexdigest()}
                for n in ("play.log.err", "OptiScaler.log")]
        path.write_text(json.dumps({"schema": "nexus-fps-gate-1", "controls": metadata,
                                    "start": start.isoformat(), "engine_sha256": ("1" if name == "base" else "2") * 64,
                                    "logs": logs}), encoding="utf-8")
        return path

    def test_threshold_and_scope(self):
        report = compare(self.baseline, self.write_run("candidate", [28.5] * 36))
        self.assertEqual(report["status"], "pass")
        self.assertEqual(report["candidate"]["samples"], 36)
        self.assertEqual(report["candidate"]["sample_mean_base_fps"], 28.5)
        self.assertEqual(len(report["candidate"]["logs"][0]["sha256"]), 64)

    def test_absolute_target(self):
        for low, expected in ((29.9, "fail"), (30, "pass")):
            run = self.write_run("candidate", [low] + [35] * 35)
            self.assertEqual(compare(self.baseline, run, minimum_sample_fps=30)["status"], expected)

    def test_short_log_cannot_pass_long_session(self):
        for duration in (300, 2700):
            with self.assertRaisesRegex(ValueError, "Only"):
                compare(self.baseline, self.write_run("candidate", [30] * 36), duration=duration)

    def test_tail_and_collapse(self):
        for values, failure in (([25] * 36, "sample_mean_base_fps"),
                                ([20] * 4 + [33] * 32, "sample_p10_base_fps"),
                                ([4] + [35] * 35, "sample_below_5_fps")):
            with self.subTest(failure=failure):
                report = compare(self.baseline, self.write_run("candidate", values))
                self.assertEqual(report["status"], "fail")
                self.assertIn(failure, report["failed_criteria"])

    def test_incompatible_or_insufficient_evidence(self):
        cases = (({"controls": {"driver": "two"}}, "driver"),
                 ({"controls": {"fg": "on"}}, "FG"),
                 ({"tail": "Activate SetEnabled: true, result: XEFG_SWAPCHAIN_RESULT_SUCCESS"}, "activation"),
                 ({"missing": (7, 8)}, "gap"), ({"missing": range(8)}, "Only"))
        for kwargs, message in cases:
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                compare(self.baseline, self.write_run("candidate", [30] * 36, **kwargs))
        with self.assertRaisesRegex(ValueError, "same frame log"):
            compare(self.baseline, self.baseline)
        candidate = self.write_run("candidate", [30] * 36)
        with (candidate.parent / "play.log.err").open("a") as log:
            log.write("\nadditional line")
        with self.assertRaisesRegex(ValueError, "SHA-256 mismatch"):
            compare(self.baseline, candidate)

    def test_cli_exit_codes(self):
        for values, expected_code, status in (([30] * 36, 0, "pass"), ([20] * 36, 1, "fail"), ([20], 2, "inconclusive")):
            with self.subTest(status=status):
                candidate = self.write_run("candidate", values)
                result = subprocess.run([sys.executable, str(Path(__file__).with_name("gate_base_fps.py")),
                                         str(self.baseline), str(candidate)], capture_output=True, text=True)
                self.assertEqual(result.returncode, expected_code, result.stderr)
                self.assertEqual(json.loads(result.stdout)["status"], status)


if __name__ == "__main__":
    unittest.main()
