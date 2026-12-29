import type { Finding } from "./types";
import { severityRank } from "./report";

export function friendlyTitle(finding: Finding): string {
  return finding.plainTitle || finding.title;
}

export function friendlySummary(finding: Finding): string {
  return finding.plainSummary || finding.detail;
}

export function impactLabel(finding: Finding): string {
  const impact = (finding.fpsImpact || "").toLowerCase();
  if (impact === "high") return "Big FPS boost";
  if (impact === "medium") return "Good FPS boost";
  if (impact === "low") return "Small FPS boost";
  if (severityRank(finding.severity) >= 3) return "Worth doing";
  return "Nice to have";
}

export function scoreWord(score: number): string {
  if (score >= 90) return "Excellent!";
  if (score >= 80) return "Great";
  if (score >= 70) return "Good, room to improve";
  if (score >= 60) return "A few easy fixes";
  return "Let's make games faster";
}

export function jargonLine(finding: Finding): string {
  return finding.jargonHint || "";
}
