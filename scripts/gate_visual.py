"""Compare recorded opaque RGB PNG captures of the same controlled scene."""
import argparse
import hashlib
import json
import math
import re
from io import BytesIO
from pathlib import Path

try:
    from PIL import Image, ImageChops
except ImportError:
    Image = ImageChops = None


CONDITIONS = ("camera", "content", "lighting", "hud", "graphics", "save_sha256")


def read_manifest(path):
    data = json.loads(path.read_text(encoding="utf-8-sig"))
    if not isinstance(data, dict) or data.get("schema") != "nexus-visual-1":
        raise ValueError("Expected a nexus-visual-1 manifest")
    if not isinstance(data.get("shots"), list) or not data["shots"]:
        raise ValueError("Missing captures")
    shots = {}
    for shot in data["shots"]:
        key = shot["id"]
        if not isinstance(key, str) or not key.strip() or key in shots:
            raise ValueError("Missing or duplicate capture ID")
        controls = shot["conditions"]
        if not isinstance(controls, dict) or any(
            not isinstance(controls.get(k), str) or not controls[k].strip() for k in CONDITIONS
        ):
            raise ValueError(f"{key}: camera, content and other capture conditions must be declared")
        if not re.fullmatch(r"[0-9a-fA-F]{64}", controls["save_sha256"]):
            raise ValueError(f"{key}: expected SHA-256 of save")
        controls["save_sha256"] = controls["save_sha256"].lower()
        shots[key] = shot
    return shots


def load_image(path, checksum):
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != checksum.lower():
        raise ValueError(f"Capture SHA-256 mismatch: {path.name}")
    with Image.open(BytesIO(raw), formats=("PNG",)) as img:
        if img.n_frames != 1 or img.mode not in ("RGB", "RGBA") or raw[24] != 8:
            raise ValueError(f"{path.name}: expected a single 8-bit RGB/RGBA PNG")
        if ("transparency" in img.info or (img.mode == "RGBA" and img.getchannel("A").getextrema() != (255, 255))
                or img.getexif().get(274, 1) != 1):
            raise ValueError(f"{path.name}: unsupported transparency or orientation")
        encoding = {key: img.info.get(key) for key in ("icc_profile", "gamma", "srgb", "chromaticity")}
        return img.convert("RGB"), encoding


def measure(mask, box, changed_limit):
    x0, y0, x1, y1 = box
    pixels = (x1 - x0) * (y1 - y0)
    changed = mask.crop(box).histogram()[255]
    return {"xyxy": box, "changed_pixels": changed, "percent": 100.0 * changed / pixels,
            "failed": changed * 100 > changed_limit * pixels}


def compare_shot(base, new, base_root, new_root, delta, limit, tile):
    if base["conditions"] != new["conditions"]:
        raise ValueError(f"{base['id']}: different capture conditions")
    a_path = base_root / base["file"]
    b_path = new_root / new["file"]
    if a_path.samefile(b_path):
        raise ValueError(f"{base['id']}: expected two independently archived files")
    a, a_encoding = load_image(a_path, base["sha256"])
    b, b_encoding = load_image(b_path, new["sha256"])
    if a.size != b.size or a_encoding != b_encoding:
        raise ValueError(f"{base['id']}: resolution or color encoding mismatch")
    w, h = a.size
    red, green, blue = ImageChops.difference(a, b).split()
    peak = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    mask = peak.point(lambda v: 255 if v > delta else 0)
    regions = {}
    specs = base.get("regions", {})
    if not isinstance(specs, dict):
        raise ValueError("Expected regions object in reference")
    for name, box in specs.items():
        if (not isinstance(box, list) or len(box) != 4 or not all(type(v) is int for v in box)
                or not (0 <= box[0] < box[2] <= w and 0 <= box[1] < box[3] <= h)):
            raise ValueError(f"{base['id']}: invalid region {name}")
        regions[name] = measure(mask, box, limit)
    worst = None
    failed_tiles = 0
    for y in range(0, h, tile):
        for x in range(0, w, tile):
            result = measure(mask, [x, y, min(x + tile, w), min(y + tile, h)], limit)
            failed_tiles += int(result["failed"])
            if worst is None or result["percent"] > worst["percent"]:
                worst = result
    return {"id": base["id"], "reference_sha256": base["sha256"], "candidate_sha256": new["sha256"],
            "width": w, "height": h, "full_image": measure(mask, [0, 0, w, h], limit),
            "failed_tiles": failed_tiles, "worst_tile": worst, "regions": regions,
            "failed": bool(failed_tiles or any(r["failed"] for r in regions.values()))}


def compare(reference, candidate, delta=12, limit=1.0, tile=64):
    if Image is None:
        raise ValueError("Pillow is required to decode the captures")
    if not 0 <= delta <= 254 or not math.isfinite(limit) or not 0 <= limit < 100 or tile < 1:
        raise ValueError("Invalid RGB difference, percent or tile size")
    base, new = read_manifest(reference), read_manifest(candidate)
    if base.keys() != new.keys():
        raise ValueError("Capture IDs differ between manifests")
    results = [compare_shot(shot, new[key], reference.parent, candidate.parent, delta, limit, tile)
               for key, shot in base.items()]
    return {"status": "fail" if any(r["failed"] for r in results) else "pass",
            "rgb_delta": delta, "max_changed_pct": limit, "tile_px": tile, "shots": results}


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("reference", type=Path)
    cli.add_argument("candidate", type=Path)
    cli.add_argument("--rgb-delta", type=int, default=12)
    cli.add_argument("--max-changed-pct", type=float, default=1.0)
    cli.add_argument("--tile", type=int, default=64)
    args = cli.parse_args()
    if Image is None:
        print(json.dumps({"status": "inconclusive", "reason": "Pillow is required to decode the captures"}))
        raise SystemExit(2)
    try:
        report = compare(args.reference, args.candidate, args.rgb_delta, args.max_changed_pct, args.tile)
    except (OSError, ValueError, TypeError, KeyError, AttributeError, Image.DecompressionBombError) as exc:
        print(json.dumps({"status": "inconclusive", "reason": str(exc)}))
        raise SystemExit(2)
    print(json.dumps(report, indent=2))
    raise SystemExit(int(report["status"] == "fail"))
