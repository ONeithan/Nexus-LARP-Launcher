export interface ParsedSemver {
  major: number;
  minor: number;
  patch: number;
  pre: string;
}

export function parseSemver(raw: string | null | undefined): ParsedSemver | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!trimmed || /^(desconhecida|unknown|—|-)$/i.test(trimmed)) return null;
  // Trata tags como "larp-amd-4.6.1", "amd-4.6.1", "2026.12.06-amd-4.3-test1", "doomsday-0.7.1", "v1.2.4"
  const calAmd = /^20\d{2}\.\d+\.\d+-amd-(\d+)\.(\d+)(?:\.(\d+))?(?:-(.+))?$/i.exec(trimmed);
  if (calAmd) {
    return {
      major: Number(calAmd[1]),
      minor: Number(calAmd[2]),
      patch: Number(calAmd[3] ?? 0),
      pre: (calAmd[4] ?? '').trim().toLowerCase(),
    };
  }
  const cleaned = trimmed.replace(/^(?:larp-amd-|amd-|doomsday-|larp-|v)/i, '');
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
