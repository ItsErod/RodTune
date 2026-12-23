import { ramSpeedText } from "./ramSpeed";
import { sanitizeText } from "./privacy";
import type { ReportPayload, ScanReport } from "./types";

export function buildReportPayload(report: ScanReport, displayName: string, kind: "scan" | "updated", beforeAfter: string[] = []): ReportPayload {
  const hw = report.hardware;
  const issues = report.findings
    .filter((finding) => severityRank(finding.severity) >= 2)
    .sort((a, b) => severityRank(b.severity) - severityRank(a.severity))
    .slice(0, 8)
    .map((finding) => sanitizeText(finding.title));

  return {
    displayName: sanitizeText(displayName).slice(0, 40),
    kind,
    healthScore: report.healthScore,
    healthGrade: report.healthGrade,
    cpu: sanitizeText(`${hw.cpuName} (${hw.cpuCores}c/${hw.cpuThreads}t)`),
    gpu: sanitizeText(`${hw.gpuName} (${Math.round(hw.gpuVramGb)} GB, driver ${hw.gpuDriverDisplay || hw.gpuDriverVersion})`),
    ram: sanitizeText(`${hw.totalRamGb.toFixed(1)} GB ${hw.ramType} @ ${ramSpeedText(hw)}${hw.xmpLikelyOff ? " (XMP/EXPO likely off)" : ""}`),
    powerPlan: sanitizeText(hw.powerPlanName),
    monitors: hw.monitors.map((monitor) => sanitizeText(`${monitor.name}${monitor.isPrimary ? " (primary)" : ""} ${monitor.currentHz} Hz, max ${monitor.maxHz} Hz`)),
    issues: issues.length ? issues : ["None. This PC looks healthy for gaming."],
    appliedFixes: report.appliedFixes.map(sanitizeText),
    scannedAtUtc: report.scannedAtUtc,
    beforeAfter: beforeAfter.map(sanitizeText),
    displayStability: sanitizeText(`TDR ${report.displayStability?.tdrCount ?? 0}, NVIDIA ${report.displayStability?.nvidiaDriverErrorCount ?? 0}, AMD ${report.displayStability?.amdDriverErrorCount ?? 0}, unexpected restarts ${report.displayStability?.kernelPowerCount ?? 0}, latest hang ${report.displayStability?.mostRecentHangUtc ?? "none"}`),
    undoneFixes: []
  };
}

export function payloadMarkdown(payload: ReportPayload): string {
  const who = payload.displayName || "a friend";
  return [
    `**RodTune report from ${who}**`,
    `Health: ${payload.healthScore}/100 (${payload.healthGrade})`,
    `CPU: ${payload.cpu}`,
    `GPU: ${payload.gpu}`,
    `RAM: ${payload.ram}`,
    `Power plan: ${payload.powerPlan}`,
    ...payload.monitors.map((monitor) => `Monitor: ${monitor}`),
    "",
    "**Top issues**",
    ...payload.issues.map((issue) => `- ${issue}`),
    "",
    "**Fixed this session**",
    ...(payload.appliedFixes.length ? payload.appliedFixes.map((fix) => `- ${fix}`) : ["- Nothing applied yet"]),
    "",
    "**Before and after**",
    ...(payload.beforeAfter.length ? payload.beforeAfter.map((line) => `- ${line}`) : ["- No baseline yet"]),
    "",
    "**Display and driver stability**",
    payload.displayStability
  ].join("\n");
}

export function severityRank(severity: ScanReport["findings"][number]["severity"]): number {
  if (severity === "ActionNeeded" || severity === 3) return 3;
  if (severity === "Warning" || severity === 2) return 2;
  if (severity === "Info" || severity === 1) return 1;
  return 0;
}

export function severityLabel(severity: ScanReport["findings"][number]["severity"]): string {
  const rank = severityRank(severity);
  if (rank === 3) return "Action Needed";
  if (rank === 2) return "Warning";
  if (rank === 1) return "Info";
  return "Good";
}

export function fixName(fix: ScanReport["findings"][number]["fix"]): string {
  return String(fix);
}
