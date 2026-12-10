import io
import unittest
from analyze_wpa_file_io import summarize


class WpaEvents(unittest.TestCase):
    header = "Process,File Name,Type,File Offset,Size (B),Start Time (s),Duration (ms),Count\n"
    rows = ("larp.exe (123),C:/game/pack.rpf,Read,0x100,512,1.0,0.1,1\n"
            "larp.exe (123),C:/GAME/pack.rpf,Read,256,512,1.4,2.3,1\n"
            "larp.exe (123),C:/game/pack.rpf,Write,256,512,1.5,0.1,1\n"
            "larp.exe (123),C:/game/pack.rpf,Read,384,512,2.0,0.2,1\n")

    def test_range_and_repeats(self):
        report = summarize(io.StringIO(self.header+self.rows), "larp.exe", 1, 2)
        self.assertEqual((report["reads"],report["bytes"],report["repeat_bytes"],report["p95_io_ms"]),
                         (2,1024,512,2.3))
        self.assertEqual(report["pid"], "123")

    def test_ambiguous_header(self):
        with self.assertRaisesRegex(ValueError, "Ambiguous"):
            summarize(io.StringIO(self.header.rstrip() + ",Operation\n"), "larp.exe")

    def test_aggregated_input(self):
        with self.assertRaisesRegex(ValueError, "aggregate"):
            summarize(io.StringIO(self.header+self.rows.replace("0.1,1","0.1,2")), "larp.exe")

    def test_mixed_instances_and_pid(self):
        rows = self.rows.replace("(123)", "(456)", 1)
        with self.assertRaisesRegex(ValueError, "Multiple instances"):
            summarize(io.StringIO(self.header+rows), "larp.exe")
        self.assertEqual(summarize(io.StringIO(self.header+rows), "larp.exe", pid="456")["reads"],1)

    def test_frozen_prefetch_and_unused_bytes(self):
        # Training: 0 -> 128, 128 -> 0. Validation introduces an unseen branch.
        offsets = [0,128,0,128,0,256,0,256]
        rows = "".join(f"larp.exe (1),C:/t,Read,{off},64,{i},1,1\n"
                       for i,off in enumerate(offsets))
        result = summarize(io.StringIO(self.header + rows), "larp.exe", prefetch_split=4)["prefetch"]
        score = result["strategies"]["learned_next_extent"]
        self.assertEqual(result["eligible_validation_reads"],4)
        self.assertEqual((score["issued"],score["exact_hits"],score["unused_bytes"]),(3,1,128))

    def test_prefetch_skips_simultaneous_reads(self):
        rows = "".join(f"larp.exe (1),C:/t,Read,{off},64,{t},1,1\n"
                       for t,off in [(0,0),(1,64),(2,128),(2,256),(3,320),(4,352)])
        result = summarize(io.StringIO(self.header + rows), "larp.exe", prefetch_split=2)["prefetch"]
        self.assertEqual(result["eligible_validation_reads"],1)
        score = result["strategies"]["sequential_offset"]
        self.assertEqual((score["useful_bytes"],score["unused_bytes"]),(32,32))

    def test_lru_promotes_hits_and_compares_capacity(self):
        rows = "".join(f"larp.exe (1),C:/t,Read,{off},64,{i},1,1\n"
                       for i,off in enumerate([0,64,0,128,0,64]))
        report = summarize(io.StringIO(self.header+rows), "larp.exe", cache_budgets=[0,64,128,192])
        zero, one, two, three = report["cache_lru"]["budgets"]
        self.assertEqual((zero["hits"],zero["oversized_bypasses"],zero["peak_payload_bytes"]),(0,6,0))
        self.assertEqual((one["hits"],one["evictions"]),(0,5))
        self.assertEqual((two["hits"],two["evictions"],two["avoided_request_bytes"]),(2,2,128))
        self.assertEqual((three["hits"],three["evictions"],three["remaining_request_bytes"]),(3,0,192))

    def test_lru_bypasses_oversize_and_preserves_full_extent_identity(self):
        # Another path or length is a distinct extent. The oversized request must not evict A.
        events = [("A",0,16),("B",0,16),("A",0,128),("A",0,16),("A",0,8),("A",8,0)]
        rows = "".join(f"larp.exe (1),{path},Read,{off},{size},{t},1,1\n"
                       for t,(path,off,size) in enumerate(events))
        cache = summarize(io.StringIO(self.header+rows),"larp.exe",cache_budgets=[32])["cache_lru"]
        self.assertEqual(cache["read_requests"],5)
        row=cache["budgets"][0]
        self.assertEqual((row["hits"], row["misses"],row["evictions"],row["avoided_request_bytes"]),(1,4,1,16))


if __name__ == "__main__":
    unittest.main()
