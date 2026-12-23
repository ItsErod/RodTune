import type { HistoryScan, ReportPayload } from "./types";

const KEY_STORAGE = "rodtune.historyKey";
const NAME_PREFIX = "rodtune.name.";
const LOCAL_PREFIX = "rodtune.history.";
const PENDING_PREFIX = "rodtune.history.pending.";

export function loadStoredHistoryKey(): string | null {
  try {
    const value = localStorage.getItem(KEY_STORAGE);
    return value && /^[0-9a-f]{64}$/.test(value) ? value : null;
  } catch {
    return null;
  }
}

export function saveHistoryKey(key: string) {
  localStorage.setItem(KEY_STORAGE, key);
}

export function loadRememberedName(historyKey: string | null): string {
  if (!historyKey) return "";
  try {
    return localStorage.getItem(NAME_PREFIX + historyKey) ?? "";
  } catch {
    return "";
  }
}

export function rememberName(historyKey: string | null, name: string) {
  if (!historyKey) return;
  const trimmed = name.trim().slice(0, 40);
  if (!trimmed) {
    localStorage.removeItem(NAME_PREFIX + historyKey);
    return;
  }
  localStorage.setItem(NAME_PREFIX + historyKey, trimmed);
}

export function loadLocalHistory(historyKey: string): HistoryScan[] {
  try {
    const raw = localStorage.getItem(LOCAL_PREFIX + historyKey);
    return raw ? (JSON.parse(raw) as HistoryScan[]) : [];
  } catch {
    return [];
  }
}

export function saveLocalHistory(historyKey: string, scans: HistoryScan[]) {
  localStorage.setItem(LOCAL_PREFIX + historyKey, JSON.stringify(scans.slice(0, 100)));
}

export function loadPendingHistory(historyKey: string): ReportPayload[] {
  try {
    const raw = localStorage.getItem(PENDING_PREFIX + historyKey);
    return raw ? (JSON.parse(raw) as ReportPayload[]) : [];
  } catch {
    return [];
  }
}

export function savePendingHistory(historyKey: string, pending: ReportPayload[]) {
  localStorage.setItem(PENDING_PREFIX + historyKey, JSON.stringify(pending.slice(-20)));
}

export function clearLocalHistory(historyKey: string | null) {
  if (!historyKey) return;
  localStorage.removeItem(LOCAL_PREFIX + historyKey);
  localStorage.removeItem(PENDING_PREFIX + historyKey);
  localStorage.removeItem(NAME_PREFIX + historyKey);
}

export function localScanFromPayload(payload: ReportPayload): HistoryScan {
  return {
    id: `local-${payload.scannedAtUtc}-${payload.healthScore}`,
    scannedAt: payload.scannedAtUtc,
    healthScore: payload.healthScore,
    healthGrade: payload.healthGrade,
    kind: payload.kind,
    payload
  };
}

export function mergeHistory(remote: HistoryScan[], local: HistoryScan[]): HistoryScan[] {
  const seen = new Set<string>();
  const merged: HistoryScan[] = [];
  for (const scan of [...remote, ...local]) {
    const stamp = `${scan.scannedAt}|${scan.healthScore}|${scan.payload.kind}|${scan.payload.appliedFixes.join(",")}`;
    if (seen.has(scan.id) || seen.has(stamp)) continue;
    seen.add(scan.id);
    seen.add(stamp);
    merged.push(scan);
  }
  return merged.sort((a, b) => b.scannedAt.localeCompare(a.scannedAt));
}

export function diffScans(left: HistoryScan, right: HistoryScan): string[] {
  const lines: string[] = [];
  if (left.healthScore !== right.healthScore) {
    lines.push(`Health ${left.healthScore}/${left.healthGrade} to ${right.healthScore}/${right.healthGrade}`);
  }
  if (left.payload.cpu !== right.payload.cpu) lines.push(`CPU: ${left.payload.cpu} to ${right.payload.cpu}`);
  if (left.payload.gpu !== right.payload.gpu) lines.push(`GPU: ${left.payload.gpu} to ${right.payload.gpu}`);
  if (left.payload.ram !== right.payload.ram) lines.push(`RAM: ${left.payload.ram} to ${right.payload.ram}`);
  if (left.payload.powerPlan !== right.payload.powerPlan) lines.push(`Power plan: ${left.payload.powerPlan} to ${right.payload.powerPlan}`);

  const leftIssues = realIssues(left.payload.issues);
  const rightIssues = realIssues(right.payload.issues);
  for (const issue of rightIssues) {
    if (!leftIssues.includes(issue)) lines.push(`New issue: ${issue}`);
  }
  for (const issue of leftIssues) {
    if (!rightIssues.includes(issue)) lines.push(`Cleared issue: ${issue}`);
  }
  for (const fix of right.payload.appliedFixes) {
    if (!left.payload.appliedFixes.includes(fix)) lines.push(`Applied: ${fix}`);
  }
  for (const fix of right.payload.undoneFixes ?? []) {
    if (!(left.payload.undoneFixes ?? []).includes(fix)) lines.push(`Undone: ${fix}`);
  }
  return lines.length ? lines : ["These two scans look the same on the saved summary."];
}

function realIssues(issues: string[]): string[] {
  return issues.filter((issue) => !/^none\b/i.test(issue.trim()));
}
