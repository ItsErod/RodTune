import { formatRamSpeed } from "./ramSpeed";
import type { ScanReport } from "./types";

export interface BaselineSnapshot {
  displayName: string;
  healthScore: number;
  healthGrade: string;
  ramMhz: number;
  monitors: string[];
  powerPlan: string;
  gameMode: boolean | null;
  hags: boolean | null;
  cacheBytes: number;
  hddGames: string[];
  xmpLikelyOff: boolean;
  rebar: string;
}

const KEY = "rodtune.baseline";

export function loadBaseline(): BaselineSnapshot | null {
  try {
    const raw = localStorage.getItem(KEY);
    return raw ? (JSON.parse(raw) as BaselineSnapshot) : null;
  } catch {
    return null;
  }
}

export function saveBaseline(report: ScanReport, displayName: string): BaselineSnapshot {
  const snapshot = snapshotFromReport(report, displayName);
  localStorage.setItem(KEY, JSON.stringify(snapshot));
  return snapshot;
}

export function resetBaseline() {
  localStorage.removeItem(KEY);
}

export function snapshotFromReport(report: ScanReport, displayName: string): BaselineSnapshot {
  return {
    displayName,
    healthScore: report.healthScore,
    healthGrade: report.healthGrade,
    ramMhz: report.hardware.ramConfiguredMhz,
    monitors: report.hardware.monitors.map((monitor) => `${monitor.name} ${monitor.currentHz}/${monitor.maxHz} Hz`),
    powerPlan: report.hardware.powerPlanName,
    gameMode: report.windows.gameModeEnabled,
    hags: report.windows.hagsEnabled,
    cacheBytes: report.hardware.caches.totalBytes,
    hddGames: (report.detectedGames ?? []).filter((game) => game.onHdd).map((game) => game.name),
    xmpLikelyOff: report.hardware.xmpLikelyOff,
    rebar: report.hardware.resizableBarStatus
  };
}

export function diffBaseline(before: BaselineSnapshot, report: ScanReport): string[] {
  const lines: string[] = [];
  if (before.healthScore !== report.healthScore) {
    lines.push(`Score ${before.healthScore} -> ${report.healthScore}`);
  }
  if (before.ramMhz !== report.hardware.ramConfiguredMhz) {
    lines.push(`RAM ${formatRamSpeed(before.ramMhz)} -> ${formatRamSpeed(report.hardware.ramConfiguredMhz)}`);
  }
  const freed = before.cacheBytes - report.hardware.caches.totalBytes;
  if (freed > 50_000_000) {
    lines.push(`Freed ${(freed / (1024 * 1024 * 1024)).toFixed(1)} GB`);
  }
  report.hardware.monitors.forEach((monitor, index) => {
    const previous = before.monitors[index];
    const current = `${monitor.name} ${monitor.currentHz}/${monitor.maxHz} Hz`;
    if (previous && previous !== current) {
      lines.push(`${previous} -> ${current}`);
    }
  });
  if (before.powerPlan !== report.hardware.powerPlanName) {
    lines.push(`Power plan ${before.powerPlan} -> ${report.hardware.powerPlanName}`);
  }
  if (before.xmpLikelyOff && !report.hardware.xmpLikelyOff) {
    lines.push("XMP/EXPO now looks enabled");
  }
  if (before.rebar !== "Enabled" && report.hardware.resizableBarStatus === "Enabled") {
    lines.push("Resizable BAR now looks enabled");
  }
  return lines;
}

export function stillNeedsBios(report: ScanReport): string[] {
  const items: string[] = [];
  if (report.hardware.xmpLikelyOff) items.push("Enable XMP or EXPO in BIOS");
  if (report.hardware.resizableBarStatus !== "Enabled") items.push("Enable Resizable BAR and Above 4G Decoding");
  return items;
}
