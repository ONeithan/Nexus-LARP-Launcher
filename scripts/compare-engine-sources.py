"""Compare two locally available engine revisions. Run with --help for usage."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess


CATEGORIES = {
    "residency": ("pager", "cardmem", "residency", "tileheap", "tile_heap", "allocator"),
    "streaming": ("stream", "storage", "decompress", "upload"),
    "pipelines": ("pipeline", "pso", "shader", "dxil"),
    "synchronization": ("queue", "fence", "submit", "barrier", "command_list"),
}


def git(root, *args):
    cmd = ["git", "-c", f"safe.directory={root.as_posix()}", "-C", str(root), *args]
    return subprocess.run(cmd, check=True, capture_output=True, encoding="utf-8",
                          errors="replace").stdout


def read_sites(root, revision):
    """Literal Rust environment reads. This deliberately excludes comments and indirect helpers."""
    pattern = r'(?:std::)?env::var(?:_os)?\s*\(\s*"((?:LARP|DOOMSDAY)_[A-Z0-9_]+)"'
    search = subprocess.run(
        ["git", "-c", f"safe.directory={root.as_posix()}", "-C", str(root), "grep",
         "--no-color", "-n", "-I", "-F", "-e", "env::var", revision, "--", "*.rs"],
        capture_output=True, encoding="utf-8", errors="replace"
    )
    if search.returncode not in (0, 1):
        raise RuntimeError(search.stderr.strip() or "git grep failed")
    sites = {}
    for row in search.stdout.splitlines():
        match = re.match(r"^[0-9a-f]+:(.*?):(\d+):(.*)$", row)
        if not match:
            continue
        path, line_number, line = match.groups()
        code = line.split("//", 1)[0]
        for flag in re.findall(pattern, code):
            sites.setdefault(flag, []).append({"file": path, "line": int(line_number)})
    return sites


def inspect(root, base, candidate):
    # Resolve both revisions before using them as arguments to diff/log.
    def resolve(ref):
        return git(root, "rev-parse", "--verify", "--end-of-options", ref + "^{commit}").strip()

    left, right = resolve(base), resolve(candidate)
    if not all(re.fullmatch(r"[a-f0-9]{40,64}", value) for value in (left, right)):
        raise ValueError("Invalid object identifier")
    paths = git(root, "diff", "--no-ext-diff", "--name-only", "-z", left, right).split("\0")
    files = []
    counts = Counter()
    for path in filter(None, paths):
        categories = [name for name, tokens in CATEGORIES.items()
                      if any(word in path.lower() for word in tokens)]
        if categories:
            counts.update(categories)
            files.append({"path": path, "areas": categories})
    licenses = [p for p in git(root, "ls-tree", "--name-only", right).splitlines()
                if p.lower().startswith(("license", "copying"))]
    commits = git(root, "log", "--no-decorate", "--format=%H%x09%s", left + ".." + right)
    return {"base": left, "candidate": right, "license_files": licenses,
            "commits": [c.split("\t", 1) for c in commits.splitlines()],
            "changed_files_by_area": dict(counts), "files": files}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True, help="Local Git checkout with both revisions")
    parser.add_argument("--base", required=True)
    parser.add_argument("--candidate", required=True)
    parser.add_argument("--registry", type=Path, help="Nexus launcher/projects.json, optional")
    parser.add_argument("--env-reads", action="store_true",
                        help="Index literal LARP/DOOMSDAY env::var and var_os reads by revision")
    parser.add_argument("--out", type=Path, help="Write UTF-8 JSON, otherwise print")
    args = parser.parse_args()
    report = inspect(args.repo.resolve(strict=True), args.base, args.candidate)
    if args.env_reads:
        base_reads = read_sites(args.repo.resolve(), report["base"])
        candidate_reads = read_sites(args.repo.resolve(), report["candidate"])
        report["literal_env_reads"] = {
            "base": base_reads, "candidate": candidate_reads,
            "newly_observed": sorted(candidate_reads.keys() - base_reads.keys()),
            "no_longer_observed": sorted(base_reads.keys() - candidate_reads.keys()),
        }
    if args.registry:
        projects = json.loads(args.registry.read_text(encoding="utf-8-sig"))
        report["registered_projects"] = [
            {key: p["manifest"].get(key) for key in ("id", "name", "source_url", "compatibility")}
            for p in projects
        ]
    payload = json.dumps(report, ensure_ascii=False, indent=2)
    if args.out:
        args.out.write_text(payload + "\n", encoding="utf-8")
    else:
        print(payload)


if __name__ == "__main__":
    main()
