"""Build Hydra and assemble its runtime with the licensed DLLs from the public v13."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "hydra"
BASE_URL = "https://github.com/ONeithan/Nexus-LARP-Launcher/releases/download/v1.0.13/Nexus-LARP-Launcher.exe"
BASE_SHA = "054489adaaea037cad1ae61dc03940f170de3b6067bc5acb3abf880320453c7a"
RUNTIME_SHA = "ac80a901bad279ed0083ef654bf3effe4bad4692cb1d32ba67c5e50097e484c9"
# Range in the exact, hash-pinned public standalone (raw ZIP embedded by Rust).
RUNTIME_OFFSET = 9263665
RUNTIME_LENGTH = 207590200


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def assemble(base, engine, shaders, output, work):
    if sha(base) != BASE_SHA:
        raise ValueError("Unexpected v1.0.13 reference standalone")
    reference = work / "reference.zip"
    with base.open("rb") as src, reference.open("wb") as dst:
        src.seek(RUNTIME_OFFSET)
        remaining = RUNTIME_LENGTH
        while remaining:
            block = src.read(min(remaining, 1024 * 1024))
            if not block:
                raise ValueError("Truncated embedded runtime")
            dst.write(block)
            remaining -= len(block)
    if sha(reference) != RUNTIME_SHA:
        raise ValueError("Invalid embedded runtime")
    # The shipped 2M heap also uses three upstream variants of the VODKA shaders.
    # Compile into the temporary package, keeping Cargo's normal output intact.
    variants = {}
    for hlsl in sorted((SOURCE / "shaders/compat-heap-2097152").glob("*.hlsl")):
        profile = {"pixel": "ps_6_6", "compute": "cs_6_6"}[hlsl.stem.split(".")[-1]]
        dxil = work / (hlsl.stem + ".dxil")
        subprocess.run([os.environ.get("DXC", "dxc"), "-nologo", "-T", profile,
                        "-E", "main", "-HV", "2021", "-O3", "-Qstrip_reflect", "-Qstrip_debug",
                        "-DLARP_VIEW_HEAP_SIZE=2097152u", str(hlsl), "-Fo", str(dxil)], check=True)
        variants["bin/shader-replace/heap-2097152/" + dxil.name] = dxil
    digest = sha(engine)
    with zipfile.ZipFile(reference) as old, zipfile.ZipFile(
        work / "hydra.zip", "w", zipfile.ZIP_DEFLATED
    ) as new:
        names = set(old.namelist())
        generated = {"bin/shader-replace/" + p.relative_to(shaders).as_posix(): p for p in shaders.rglob("*") if p.is_file()}
        generated.update(variants)
        if generated.keys() != {n for n in names if n.startswith("bin/shader-replace/")}:
            raise ValueError("DXC outputs differ from the v13 shader inventory")
        for name in sorted(names):
            if name in generated:
                new.write(generated[name], name)
            elif name == "bin/larp.exe":
                new.write(engine, name)
            elif name == ".nexus-larp-release.json":
                manifest = json.loads(old.read(name))
                manifest["exe_sha256"] = digest.upper()
                new.writestr(name, json.dumps(manifest))
            elif name == "BUILD.txt":
                new.writestr(name, f"Nexus Hydra v1.3.1-hydra.3 (source build)\nlarp.exe SHA-256: {digest}\n")
            elif name.endswith(".dll") or name in {"LICENSE-LARP.txt", "LICENSE-VODKA.txt", "controls.example.ini"}:
                with old.open(name) as src, new.open(name, "w") as dst:
                    shutil.copyfileobj(src, dst)
            else:
                raise ValueError(f"Unexpected reference file: {name}")
    os.replace(work / "hydra.zip", output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, help="already downloaded official v1.0.13 standalone")
    parser.add_argument("--target-dir", type=Path, default=SOURCE / "target")
    args = parser.parse_args()
    target = args.target_dir.resolve()
    if "host: x86_64-pc-windows-msvc" not in subprocess.check_output(["rustc", "-vV"], cwd=SOURCE, text=True):
        raise RuntimeError("Select the Rust x64 Windows MSVC host toolchain for Hydra")
    subprocess.run(["cargo", "build", "--locked", "--release", "-p", "larp",
                    "--target-dir", str(target)], cwd=SOURCE, check=True)
    output = ROOT / "launcher/standalone-exe/hydra.zip"
    with tempfile.TemporaryDirectory(dir=output.parent) as folder:
        work = Path(folder)
        base = args.reference
        if base is None:
            base = work / "official-v13.exe"
            urllib.request.urlretrieve(BASE_URL, base)
        assemble(base, target / "release/larp.exe",
                 SOURCE / "target/shader-replace", output, work)
    print(f"{output}: {sha(output)}")


if __name__ == "__main__":
    main()
