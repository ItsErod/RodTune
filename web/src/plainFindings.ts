import type { Finding, ScanReport } from "./types";
import { fixName, severityRank } from "./report";

// Plain-language presentation of scan findings. This file only changes what the
// page shows and how cards are grouped. It never changes what a fix does.

export type FindingGroup = "quick" | "bios" | "info" | "good";

export const GROUP_ORDER: FindingGroup[] = ["quick", "bios", "info", "good"];

export const GROUP_TEXT: Record<FindingGroup, { title: string; blurb: string }> = {
  quick: { title: "Quick fixes", blurb: "RodTune can change these for you. Each one is backed up, so Undo can put it back." },
  bios: { title: "Needs BIOS", blurb: "These are switched on in BIOS, the setup screen before Windows starts. RodTune shows the steps for your motherboard." },
  info: { title: "Just so you know", blurb: "Worth a look, but not a one-click fix." },
  good: { title: "Already good", blurb: "These checks passed." }
};

type Copy = { title: string; summary: string };

const COPY: Record<string, Copy> = {
  "xmp": { title: "Your RAM is running slower than it should", summary: "A BIOS setting called XMP (or EXPO on AMD) lets your RAM run at its full speed. It looks like it is off, which can cost FPS and make 1% lows worse." },
  "rebar": { title: "Resizable BAR looks off", summary: "Resizable BAR is a BIOS setting that can give a few extra FPS on newer graphics cards." },
  "game-dvr": { title: "Xbox background recording is on", summary: "Windows records gameplay in the background, which can cause stutters and lower 1% lows. Turning it off is safe." },
  "power-plan": { title: "Windows power plan is holding the CPU back", summary: "The Balanced plan lets the CPU slow down to save power. A performance plan keeps it ready for sudden action in games." },
  "hags": { title: "Hardware GPU scheduling is off", summary: "This graphics setting can lower latency on supported cards. Turning it on needs a restart." },
  "mouse-accel": { title: "Mouse acceleration is on", summary: "Windows changes how far the cursor moves based on how fast you move the mouse, which makes aim less consistent." },
  "display-stability": { title: "Your graphics driver crashed and recovered recently", summary: "Windows had to restart the graphics driver in the last 14 days. This can cause freezes or black screens." },
  "kernel-power": { title: "Your PC restarted unexpectedly", summary: "Windows logged a restart that was not a normal shutdown, such as a crash, freeze, or power loss." },
  "startup": { title: "Some apps start with Windows", summary: "Apps that launch at startup use memory and CPU in the background. Pick the ones you want to keep." },
  "overlays": { title: "Overlay apps are running", summary: "Overlays draw on top of games and can cost FPS. Discord, Steam, and other apps you use are never closed." },
  "stop-hogs": { title: "Overlay helper apps are running", summary: "Small helper processes for overlays can run in the background. Discord, Steam, and other apps you use are never closed." },
  "windows-search": { title: "Windows Search may be broken", summary: "Search looks like it could open blank or do nothing. Repair Windows Search can fix the common causes." },
  "windows-search-ok": { title: "Windows Search", summary: "Search looks normal. If it still opens blank or does nothing, you can repair it here." },
  "vbs": { title: "Memory Integrity is on", summary: "This Windows security feature can cost a few percent FPS on some CPUs. RodTune leaves it on." },
  "game-mode": { title: "Game Mode is off", summary: "Game Mode tells Windows to give your game priority." },
  "gpu-driver": { title: "Graphics driver may be out of date", summary: "Newer drivers often fix stutter and crashes in recent games." },
  "uptime": { title: "Your PC has not fully restarted in a while", summary: "Fast Startup means Shut down does not fully restart Windows. A full restart can clear slowdowns." },
  "caches": { title: "Shader caches are large", summary: "Old shader cache files take disk space. Clearing them is safe, but games rebuild them, so the first launch can stutter." },
  "defender": { title: "Game folders are not excluded from virus scans", summary: "Windows Defender can scan game files while you play, which can cause stutter." },
  "pcie": { title: "Graphics card link is slower than expected", summary: "The graphics card may be in the wrong slot or set to a lower speed." },
  "wifi": { title: "You are on Wi-Fi", summary: "A wired connection is usually more stable for online games." },
  "ram-capacity": { title: "RAM is limited", summary: "Low memory can cause stutter when games and background apps compete for it." }
};

function keyFor(id: string): string {
  if (id.startsWith("monitor")) return "monitor";
  if (id.startsWith("hdd-")) return "hdd";
  if (id.startsWith("cable-")) return "cable";
  return id;
}

export function plainTitle(finding: Finding): string {
  const key = keyFor(finding.id);
  if (key === "monitor" && severityRank(finding.severity) > 0) return "Your monitor is not using its full refresh rate";
  if (key === "hdd" && severityRank(finding.severity) > 0) return "A game is installed on a hard drive";
  return COPY[key]?.title ?? finding.title;
}

export function plainSummary(finding: Finding): string {
  const key = keyFor(finding.id);
  if (key === "monitor" && severityRank(finding.severity) > 0) return "Windows is set to a lower refresh rate than the monitor supports, so games look less smooth than they could.";
  if (key === "hdd" && severityRank(finding.severity) > 0) return "Hard drives load games much slower than SSDs, which can cause stutter while playing.";
  return COPY[key]?.summary ?? finding.detail;
}

export function hasDetails(finding: Finding): boolean {
  return plainSummary(finding) !== finding.detail || finding.id === "display-stability" || finding.id === "kernel-power";
}

export function isBiosFinding(finding: Finding): boolean {
  if (finding.biosOnly) return true;
  return finding.id === "xmp" || finding.id === "rebar";
}

export function groupForFinding(finding: Finding): FindingGroup {
  const rank = severityRank(finding.severity);
  if (rank === 0) return "good";
  if (isBiosFinding(finding)) return "bios";
  const fix = fixName(finding.fix);
  const fixable = fix !== "None" && fix !== "DisableStartupApps" && fix !== "StopBackgroundHogs";
  if (fixable || finding.id === "startup") return "quick";
  return "info";
}

export function groupFindings(findings: Finding[]): Record<FindingGroup, Finding[]> {
  const groups: Record<FindingGroup, Finding[]> = { quick: [], bios: [], info: [], good: [] };
  const sorted = findings.slice().sort((a, b) => severityRank(b.severity) - severityRank(a.severity));
  for (const finding of sorted) groups[groupForFinding(finding)].push(finding);
  return groups;
}

// The most important items first: things that hurt FPS and 1% lows the most.
const PRIORITY = ["xmp", "monitor", "game-dvr", "power-plan", "rebar", "hags", "startup", "overlays", "stop-hogs", "game-mode", "caches", "mouse-accel"];

export function topThings(report: Pick<ScanReport, "findings">, limit = 3): Finding[] {
  const issues = report.findings.filter((finding) => severityRank(finding.severity) > 0);
  const score = (finding: Finding) => {
    const index = PRIORITY.indexOf(keyFor(finding.id));
    return severityRank(finding.severity) * 100 + (index === -1 ? 0 : PRIORITY.length - index);
  };
  return issues.sort((a, b) => score(b) - score(a)).slice(0, limit);
}

export function summaryHeadline(report: Pick<ScanReport, "findings">): string {
  const count = report.findings.filter((finding) => severityRank(finding.severity) > 0).length;
  if (count === 0) return "Nothing to fix. Your PC looks good for gaming.";
  const top = Math.min(3, count);
  if (count <= 3) return count === 1 ? "1 thing to look at" : count + " things to look at";
  return "Your top " + top + " things to fix first (" + count + " in total)";
}
