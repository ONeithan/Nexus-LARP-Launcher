import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from gate_visual import Image, compare


@unittest.skipIf(Image is None, "Pillow required for visual comparison fixtures")
class VisualGateTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.clean = Image.new("RGB", (320, 240), (70, 90, 105))
        self.reference = self.capture("base", self.clean)

    def capture(self, name, image, *, controls=None, extra=None):
        folder = self.root / name
        folder.mkdir(exist_ok=True)
        png = folder / "shot.png"
        image.save(png)
        conditions = {"camera": "fixed_02", "content": "spawn17",
                      "lighting": "noon clear", "hud": "off",
                      "graphics": "fixture", "save_sha256": "a" * 64}
        conditions.update(controls or {})
        entry = {"id": "roof", "file": png.name, "sha256": hashlib.sha256(png.read_bytes()).hexdigest(),
                 "conditions": conditions, "regions": {"sign": [10, 10, 14, 14]}}
        entry.update(extra or {})
        path = folder / "shots.json"
        path.write_text(json.dumps({"schema": "nexus-visual-1", "shots": [entry]}), encoding="utf-8")
        return path

    def run_cli(self, candidate, expected_code):
        cmd = [sys.executable, str(Path(__file__).with_name("gate_visual.py")),
               str(self.reference), str(candidate)]
        run = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual(run.returncode, expected_code, run.stderr)
        return json.loads(run.stdout)

    def test_identical_and_tolerated_noise(self):
        for image in (self.clean, Image.new("RGB", self.clean.size, (82, 90, 105))):
            report = self.run_cli(self.capture("candidate", image), 0)
            self.assertEqual(report["status"], "pass")
            self.assertEqual(report["shots"][0]["full_image"]["changed_pixels"], 0)

    def test_tile_exposes_small_black_patch(self):
        altered = self.clean.copy()
        altered.paste((0, 0, 0), (130, 130, 138, 138))
        shot = self.run_cli(self.capture("candidate", altered), 1)["shots"][0]
        self.assertFalse(shot["full_image"]["failed"])
        self.assertEqual(shot["full_image"]["changed_pixels"], 64)
        self.assertEqual(shot["failed_tiles"], 1)
        self.assertEqual(shot["worst_tile"]["xyxy"], [128, 128, 192, 192])

    def test_reference_region_exposes_point_defect(self):
        altered = self.clean.copy()
        altered.putpixel((12, 12), (83, 90, 105))
        result = compare(self.reference, self.capture("candidate", altered))
        shot = result["shots"][0]
        self.assertEqual(result["status"], "fail")
        self.assertEqual(shot["regions"]["sign"]["percent"], 6.25)
        self.assertEqual(shot["failed_tiles"], 0)

    def test_non_equivalence(self):
        for conditions in ({"camera": "moving"}, {"content": ""}, {"content": "different actors"}):
            with self.subTest(controls=conditions):
                report = self.run_cli(self.capture("candidate", self.clean, controls=conditions), 2)
                self.assertEqual(report["status"], "inconclusive")
        candidate = self.capture("candidate", self.clean.resize((160, 120)))
        self.assertIn("resolution", self.run_cli(candidate, 2)["reason"])

    def test_broken_reference_and_missing_shot(self):
        candidate = self.capture("candidate", self.clean, extra={"id": "bridge"})
        self.assertIn("IDs differ", self.run_cli(candidate, 2)["reason"])
        candidate = self.capture("candidate", self.clean)
        self.clean.resize((4, 4)).save(self.reference.parent / "shot.png")
        self.assertIn("SHA-256", self.run_cli(candidate, 2)["reason"])


if __name__ == "__main__":
    unittest.main()
