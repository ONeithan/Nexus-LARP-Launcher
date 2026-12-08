export interface ParsedSemver {
  major: number;
  minor: number;
  patch: number;
  pre: string;
}

export function parseSemver(raw: string | null | undefined): ParsedSemver | null {
  if (!raw) return null;
  const cleaned = raw.trim().replace(/^v/i, '');
  const m = /^(\d+)\.(\d+)(?:\.(\d+))?(?:-(.+))?$/.exec(cleaned);
  if (!m) return null;
  return {
    major: Number(m[1]),
    minor: Number(m[2]),
    patch: Number(m[3] ?? 0),
    pre: (m[4] ?? '').trim().toLowerCase(),
  };
}

export function compareSemver(aRaw: string, bRaw: string): number {
  const a = parseSemver(aRaw);
  const b = parseSemver(bRaw);
  if (!a || !b) {
    return aRaw.localeCompare(bRaw, undefined, { numeric: true, sensitivity: 'base' });
  }
  if (a.major !== b.major) return a.major - b.major;
  if (a.minor !== b.minor) return a.minor - b.minor;
  if (a.patch !== b.patch) return a.patch - b.patch;
  if (a.pre === b.pre) return 0;
  // Release (no pre) > prerelease
  if (!a.pre) return 1;
  if (!b.pre) return -1;
  return a.pre.localeCompare(b.pre, undefined, { numeric: true, sensitivity: 'base' });
}

export function compareBaseSemver(aRaw: string, bRaw: string): number {
  const a = parseSemver(aRaw);
  const b = parseSemver(bRaw);
  if (!a || !b) {
    return compareSemver(aRaw, bRaw);
  }
  if (a.major !== b.major) return a.major - b.major;
  if (a.minor !== b.minor) return a.minor - b.minor;
  return a.patch - b.patch;
}

export function isNewerVersion(
  candidate: string | null | undefined,
  installed: string | null | undefined,
): boolean {
  const c = parseSemver(candidate);
  const i = parseSemver(installed);
  if (!c || !i || !candidate || !installed) return false;
  return compareSemver(candidate, installed) > 0;
}
