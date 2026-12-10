import json
import tempfile
import unittest
from pathlib import Path

from analyze_gpu_faults import analyze, compare_memory
from datetime import datetime, timedelta, timezone


class OfflineDredTest(unittest.TestCase):
    def test_windows_commit_tracks_headroom_from_same_sample(self):
        with tempfile.TemporaryDirectory() as tmp:
            file = Path(tmp) / "play.log"
            prefix = "card's own in use 100 MB of a budget of 200 MB, the PC's shared with the card in use 20 MB"
            file.write_text("\n".join(prefix + "; process commit " + fields for fields in (
                "101 MB; system commit 950 of 1000 MB", "801 MB; system commit unknown",
                "199 MB; system commit 2000 of 2400 MB")))
            self.assertEqual(analyze(file)["windows_commit"], {
                "samples": 3, "system_samples": 2, "peak_process_mib": 801, "min_system_headroom_mib": 50})

    def test_timed_correlations_and_dred_boundaries(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "play.log").write_text(
                "2026-12-09T21:55:00Z INFO larp_gpu::host: 3.8 fps, 260.1 ms/frame\n"
                "[2026-12-09 18:55:02] failed Present: DXGI_ERROR_DEVICE_REMOVED (0x887A0005)\n"
                "2026-12-09T21:55:03Z DRED reason: DXGI_ERROR_DEVICE_HUNG\n"
                "2026-12-09T21:55:04Z PageFaultVA: 0x1234\n"
                "2026-12-09T21:55:30Z RESOURCE_BARRIER_BEFORE_AFTER_MISMATCH\n"
                "Documentation: 0x887a0006\n", encoding="utf-8")
            dred = root / "dred.json"
            data = {"schema": "nexus-dred-1", "timestamp": "2026-12-09T21:55:05Z",
                    "device_removed_reason": "DXGI_ERROR_DEVICE_HUNG",
                    "page_fault": {"address": "0x1234", "existing": ["A"], "recently_freed": ["B"]},
                    "breadcrumbs": [{"queue": "q", "command_list": "main", "completed_count": 1,
                                     "operations": ["Draw", "Barrier"]}]}
            dred.write_text(json.dumps(data), encoding="utf-8")
            result = analyze(root, dred, "-03:00")
            self.assertEqual(result["log_signature_counts"], {"device_removed": 1, "device_hung": 2,
                                                             "page_fault": 1, "barrier": 1})
            events = result["log_observations"]
            self.assertEqual(events[0]["preceding_engine_sample"]["seconds_before"], 2)
            self.assertIsNone(events[-1]["preceding_engine_sample"])
            self.assertIsNone(events[-2]["preceding_engine_sample"])
            capture = result["decoded_dred"][0]
            self.assertEqual(capture["breadcrumbs"][0]["first_unconfirmed"], "Barrier")
            self.assertEqual(capture["page_fault_va"], "0x1234")
            self.assertEqual(capture["preceding_engine_sample"]["line"], 1)
            data["breadcrumbs"][0]["completed_count"] = 3
            dred.write_text(json.dumps(data), encoding="utf-8")
            with self.assertRaises(ValueError):
                analyze(root, dred)
            self.assertIsNone(analyze(root)["log_observations"][0]["utc"])

    def test_repeat_requires_known_conditions_and_stable_budget(self):
        start = datetime(2026, 12, 9, tzinfo=timezone.utc)
        with tempfile.TemporaryDirectory() as tmp:
            sessions = []
            for case in ("baseline", "repeat", "different_budget", "unknown_profile"):
                folder = Path(tmp) / case
                folder.mkdir()
                sessions.append(folder)
                metadata = dict(id=case, version="test1", profile="quality", execution_mode="original",
                                render="848x480", swap_chain="1280x720", xefg_last_enabled=True)
                if case == "unknown_profile":
                    metadata["profile"] = None
                (folder / "session.json").write_text(json.dumps(metadata), encoding="utf-8")
                lines = []
                for window in range(4):
                    for index in range(5):
                        stamp = (start + timedelta(seconds=window*300 + index*4)).isoformat()
                        lines.append(f"{stamp} larp_gpu::host: 20.0 fps, 50.0 ms/frame, 3500 draws/frame;")
                        budget = 7000 - (window*300 if case == "different_budget" else 0)
                        lines.append(f"{stamp} card's own in use {5500+window*100} MB of a budget of "
                                     f"{budget} MB, the PC's shared with the card in use 800 MB")
                (folder / "play.log").write_text("\n".join(lines), encoding="utf-8")
            report = compare_memory(sessions, None)
            self.assertEqual(report["repeated_growth_signals"],
                             [{"draws_per_frame": [3000,3999], "sessions": ["baseline","repeat"]}])
            with self.assertRaises(ValueError):
                compare_memory([sessions[0], sessions[0]], None)
            duplicate = sessions[1] / "session.json"
            repeated = json.loads(duplicate.read_text(encoding="utf-8"))
            repeated["id"] = "baseline"
            duplicate.write_text(json.dumps(repeated), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "appears more than once"):
                compare_memory(sessions[:2], None)


if __name__ == "__main__":
    unittest.main()
