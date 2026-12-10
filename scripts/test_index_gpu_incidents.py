import json
import sqlite3
import tempfile
import unittest
from pathlib import Path

from index_gpu_incidents import index_sessions, read_index


class IncidentIndexTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.database = self.root / "cases.sqlite"

    def folder(self, name, **metadata):
        directory = self.root / name
        directory.mkdir()
        (directory / "session.json").write_text(json.dumps(metadata), encoding="utf-8")
        return directory

    def test_session_signature_deduplication_and_partial_reimport(self):
        folder = self.folder("first", id="s1", version="test1", xefg_last_enabled=False)
        (folder / "play.log").write_text(
            "2026-01-01T00:00:00Z DXGI_ERROR_DEVICE_HUNG private-marker\n"
            "Documentation mentions DXGI_ERROR_DEVICE_HUNG\n", encoding="utf-8")
        (folder / "play.log.err").write_text("0x887a0005\n", encoding="utf-8")
        (folder / "dred.json").write_text(json.dumps({
            "schema": "nexus-dred-1", "timestamp": "2026-01-01T00:00:01Z",
            "device_removed_reason": -2005270522, "page_fault": {"address": "0x2000"}}),
            encoding="utf-8")
        second = self.folder("metadata-only", id="s2")
        for _ in range(2):
            index_sessions(self.database, [folder, second])
        # A partial archive with the same recorded ID updates only the file it carries.
        extra = self.folder("copy", id="s1")
        (extra / "play.log.err").write_text("No observed error\n", encoding="utf-8")
        index_sessions(self.database, [extra])
        report = read_index(self.database)
        self.assertEqual([s["session_id"] for s in report["sessions"]], ["s1", "s2"])
        self.assertEqual(report["sessions"][0]["version"], "test1")
        self.assertIsNone(report["sessions"][0]["profile"])
        self.assertFalse(report["sessions"][0]["xefg_last_enabled"])
        self.assertFalse(report["sessions"][1]["sources"]["play.log"]["present"])
        self.assertIsNone(report["sessions"][1]["sources"]["play.log"]["timed_engine_samples"])
        hang, fault = report["incidents"]
        self.assertEqual((hang["signature"], hang["log_mentions"], hang["decoded_dred_observations"],
                          hang["observations_without_time"]), ("device_hung", 2, 1, 1))
        self.assertEqual(hang["last_utc"], "2026-01-01T00:00:01+00:00")
        self.assertEqual((fault["signature"], fault["log_mentions"]), ("page_fault", 0))
        self.assertEqual(read_index(self.database, "device_removed")["incidents"], [])
        self.assertNotIn(b"private-marker", self.database.read_bytes())

    def test_missing_evidence_and_failed_import_leave_consistent_state(self):
        folder = self.folder("unknown")
        (folder / "play.log").write_text("0x887a0005\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "session-id"):
            index_sessions(self.database, [folder])
        index_sessions(self.database, [folder], fallback_id="s1")
        record = read_index(self.database)["incidents"][0]
        self.assertIsNone(record["decoded_dred_observations"])
        self.assertIsNone(record["first_utc"])
        other = self.folder("other", id="s2")
        (other / "dred.json").write_text("{}", encoding="utf-8")
        first = self.folder("valid", id="s3")
        with self.assertRaises(ValueError):
            index_sessions(self.database, [first, other])
        self.assertEqual(len(read_index(self.database)["sessions"]), 1)
        other_db = self.root / "foreign.sqlite"
        db = sqlite3.connect(other_db)
        try:
            db.execute("CREATE TABLE valuable(v)")
            db.commit()
        finally:
            db.close()
        with self.assertRaisesRegex(ValueError, "schema version"):
            index_sessions(other_db, [first])


if __name__ == "__main__":
    unittest.main()
