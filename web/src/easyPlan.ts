import type { CardAction } from "./cardActions";
import { fixName, severityRank } from "./report";
import type { Finding, ScanReport } from "./types";

// What the simple view shows. The big button only runs fixes that can be undone,
// need no administrator prompt, and do not change how the PC feels to use.

export type EasyFix = { fix: string; title: string; note: string };

const EASY_FIXES: EasyFix[] = [
  { fix: "SetMonitorMaxHz", title: "Make your screen smoother", note: "Your screen can move more smoothly than Windows is letting it. It may blink for a second." },
  { fix: "DisableGameDvr", title: "Stop Xbox recording in the background", note: "Recording can slow games down. Xbox clips of past gameplay will stop working." },
  { fix: "EnableHighPerformancePowerPlan", title: "Let your PC run at full power", note: "Windows is saving power instead of going full speed. This uses a little more electricity." },
  { fix: "EnableGameMode", title: "Put your game first", note: "Tells Windows to care about your game more than other apps." }
];

type Listed = Pick<ScanReport, "findings">;

function isIssue(finding: Finding): boolean {
  return severityRank(finding.severity) > 0;
}

export function easyFixes(report: Listed): EasyFix[] {
  const wanted = new Set(report.findings.filter(isIssue).map((finding) => fixName(finding.fix)));
  return EASY_FIXES.filter((item) => wanted.has(item.fix));
}

// These need their own decision: two are not automatic fixes, clearing caches cannot
// be undone, and Defender exclusions mean less virus scanning.
const NEVER_IN_BULK = new Set(["None", "DisableStartupApps", "StopBackgroundHogs", "CleanCaches", "AddDefenderExclusions"]);

export function bulkFixes(report: Listed): string[] {
  const names = report.findings.filter(isIssue).map((finding) => fixName(finding.fix));
  return [...new Set(names)].filter((name) => !NEVER_IN_BULK.has(name));
}

export type NextStep = { id: string; title: string; text: string; tag: string; action?: CardAction };

const STEPS: { match: (id: string) => boolean; step: Omit<NextStep, "id"> }[] = [
  {
    match: (id) => id === "xmp",
    step: { title: "Your memory is running slow", text: "This is often the biggest speed boost, but you have to change it yourself on a special startup screen. It's a good one to do with a friend.", tag: "Trickier", action: { kind: "bios", topic: "xmp", label: "Show me how" } }
  },
  {
    match: (id) => id === "display-stability",
    step: { title: "Your graphics card software crashed recently", text: "This can cause freezes or a black screen. Updating it often helps.", tag: "Worth doing", action: { kind: "driver", label: "Check for an update" } }
  },
  {
    match: (id) => id === "gpu-driver",
    step: { title: "Your graphics card software may be old", text: "Newer versions often fix stutter and crashes in games.", tag: "Worth doing", action: { kind: "driver", label: "Check for an update" } }
  },
  {
    match: (id) => id === "gpu-temp" || id === "cpu-temp",
    step: { title: "Your PC is running warm", text: "If you've just been playing, that's normal. If not, close other apps and check again. Dust in the fans can also cause it.", tag: "Good to know" }
  },
  {
    match: (id) => id === "kernel-power",
    step: { title: "Your PC turned off without warning", text: "If it only happened once, such as in a power cut, you can ignore it. If it keeps happening, ask someone to take a look.", tag: "Good to know" }
  },
  {
    match: (id) => id === "windows-search",
    step: { title: "Windows search may be broken", text: "The search box may open blank or do nothing. RodTune can repair it.", tag: "Worth doing", action: { kind: "fix", fix: "RepairWindowsSearch", label: "Repair search", confirm: "Repair Windows search? Your taskbar will disappear for a moment. Windows will ask for permission, so click Yes. You can undo this." } }
  },
  {
    match: (id) => id === "startup",
    step: { title: "Lots of apps open when your PC starts", text: "Turn off the ones you don't need straight away. You can still open them any time.", tag: "Easy", action: { kind: "guide", href: "#startup-apps", label: "Choose apps" } }
  },
  {
    match: (id) => id === "hags",
    step: { title: "A graphics speed setting is off", text: "It can make games respond a little faster. Restart your PC afterwards.", tag: "Optional", action: { kind: "fix", fix: "EnableHags", label: "Turn it on", confirm: "Turn on this graphics setting? Windows will ask for permission, so click Yes. Restart your PC afterwards. You can undo this." } }
  },
  {
    match: (id) => id === "mouse-accel",
    step: { title: "Your mouse speeds up when you move it fast", text: "Turning this off can make aiming steadier, but your mouse will feel different at first.", tag: "Optional", action: { kind: "fix", fix: "DisableMouseAcceleration", label: "Turn it off", confirm: "Turn this off? Your mouse will feel different at first. You can undo this." } }
  },
  {
    match: (id) => id === "uptime",
    step: { title: "Your PC needs a restart", text: "Click Start, then Power, then Restart. Pick Restart, not Shut down.", tag: "Easy" }
  },
  {
    match: (id) => id.startsWith("hdd-"),
    step: { title: "A game is on a slow drive", text: "Moving it to a faster drive (an SSD) makes it load quicker.", tag: "Trickier" }
  },
  {
    match: (id) => id === "ram-capacity",
    step: { title: "Your PC is low on memory", text: "Closing other apps before you play will help. Adding more memory fixes it for good.", tag: "Good to know" }
  },
  {
    match: (id) => id === "caches",
    step: { title: "Leftover files are taking up space", text: "They are safe to delete. Games may stutter the first time you open them afterwards.", tag: "Optional", action: { kind: "fix", fix: "CleanCaches", label: "Delete them", confirm: "Delete leftover game and Windows temporary files? This cannot be undone. Your documents and downloads are not touched." } }
  },
  {
    match: (id) => id === "wifi",
    step: { title: "You are playing over Wi-Fi", text: "Plugging in a network cable makes online games steadier.", tag: "Good to know" }
  }
];

export function nextSteps(report: Listed, limit = 4): { shown: NextStep[]; hidden: number } {
  const easy = new Set(easyFixes(report).map((item) => item.fix));
  const left = report.findings.filter((finding) => severityRank(finding.severity) >= 2 && !easy.has(fixName(finding.fix)));
  const steps: NextStep[] = [];
  for (const { match, step } of STEPS) {
    const finding = left.find((item) => match(item.id));
    if (finding) steps.push({ id: finding.id, ...step });
  }
  const shown = steps.slice(0, limit);
  const covered = left.filter((finding) => shown.some((step) => STEPS.some(({ match, step: known }) => known.title === step.title && match(finding.id))));
  return { shown, hidden: left.length - covered.length };
}

export function scoreWord(score: number): string {
  if (score >= 90) return "Running great";
  if (score >= 75) return "Running well";
  if (score >= 55) return "Could be better";
  return "Needs some help";
}
