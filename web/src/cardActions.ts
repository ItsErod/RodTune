import type { Finding, ScanReport } from "./types";
import { fixName, severityRank } from "./report";

export type CardAction =
  | { kind: "fix"; fix: string; label: string; confirm?: string }
  | { kind: "open"; target: string; label: string }
  | { kind: "guide"; href: string; label: string }
  | { kind: "driver"; label: string }
  | { kind: "dumps"; label: string }
  | { kind: "memory"; label: string; confirm: string }
  | { kind: "repair"; label: string; confirm: string }
  | { kind: "bios"; topic: string; label: string };

export function actionsForFinding(finding: Finding, report: ScanReport): CardAction[] {
  if (severityRank(finding.severity) === 0 && finding.id !== "caches-ok" && finding.id !== "windows-search-ok") return [];

  const actions: CardAction[] = [];
  const fix = fixName(finding.fix);
  if (fix !== "None" && fix !== "DisableStartupApps" && fix !== "StopBackgroundHogs") {
    actions.push({
      kind: "fix",
      fix,
      label: fix === "CleanCaches" ? "Clear shader cache" : finding.requiresAdmin ? "Fix (admin)" : "Fix",
      confirm: finding.requiresAdmin ? "This change needs administrator rights. Continue?" : undefined
    });
  }

  if (finding.id === "startup" || finding.id === "startup-ok") actions.push({ kind: "guide", href: "#startup-apps", label: "Choose apps" });
  if (finding.id === "xmp") actions.push({ kind: "bios", topic: "xmp", label: "Show me how" });
  if (finding.id === "rebar") actions.push({ kind: "bios", topic: "rebar", label: "Show me how" });
  if (finding.id === "ram-capacity") actions.push({ kind: "guide", href: "#guide-cooling", label: "Show me how" });
  if (finding.id === "hdd-" || finding.id.startsWith("hdd-")) actions.push({ kind: "guide", href: "#game-tips", label: "Show me how" });
  if (finding.id === "realtek-fortnite" && fix === "None") actions.push({ kind: "open", target: "network", label: "Open setting" });
  if (finding.id === "display-stability-na") actions.push({ kind: "guide", href: "#display-stability", label: "See details" });
  if (finding.id === "game-dvr") actions.push({ kind: "open", target: "gamemode", label: "Open setting" });
  if (finding.id === "mouse-accel") actions.push({ kind: "open", target: "display", label: "Open setting" });
  if (finding.id === "game-mode") actions.push({ kind: "open", target: "gamemode", label: "Open setting" });
  if (finding.id === "hags" || finding.id === "vrr") actions.push({ kind: "open", target: "graphics", label: "Open setting" });
  if (finding.id.startsWith("monitor-") || finding.id === "monitor") actions.push({ kind: "open", target: "display", label: "Open setting" });
  if (finding.id === "wifi") actions.push({ kind: "open", target: "network", label: "Open setting" });
  if (finding.id === "gpu-driver" || finding.id === "display-stability") actions.push({ kind: "driver", label: "Check for newer driver" });
  if (finding.id === "display-stability") {
    actions.push({ kind: "fix", fix: "RaiseTdrDelay", label: "Raise TDR timeout to 8s", confirm: "This writes TdrDelay and needs administrator rights and a reboot. Continue?" });
    actions.push({ kind: "guide", href: "#guide-ddu", label: "Show me how" });
    actions.push({ kind: "guide", href: "#guide-accel", label: "Open guide" });
  }
  if (finding.id === "kernel-power") {
    actions.push({ kind: "dumps", label: "Check for crash dumps" });
    actions.push({ kind: "memory", label: "Test memory on next restart", confirm: "Schedule Windows Memory Diagnostic for the next restart?" });
    actions.push({ kind: "repair", label: "Repair Windows files", confirm: "Run sfc /scannow and DISM RestoreHealth? This needs administrator rights and can take a while." });
    actions.push({ kind: "fix", fix: "DisableFastStartup", label: "Turn off Fast Startup", confirm: "Turn off Fast Startup? This needs administrator rights and can be undone." });
    actions.push({ kind: "bios", topic: "curve", label: "Show me how" });
    actions.push({ kind: "bios", topic: "xmp", label: "Open BIOS guide" });
  }
  if (finding.id === "vbs") actions.push({ kind: "guide", href: "#guide-vbs", label: "Show me how" });
  if (finding.id === "cpu-temp" || finding.id === "gpu-temp" || finding.id === "temps-na") {
    actions.push({ kind: "guide", href: "#guide-cooling", label: "Show me how" });
    actions.push({ kind: "bios", topic: "fans", label: "BIOS fan guide" });
  }
  if (finding.id === "overlays" || finding.id === "stop-hogs") actions.push({ kind: "guide", href: "#overlays", label: "See details" });
  if (finding.id === "uptime") actions.push({ kind: "fix", fix: "DisableFastStartup", label: "Turn off Fast Startup", confirm: "Turn off Fast Startup? This needs administrator rights and can be undone." });
  if (finding.id === "pcie" || finding.id.startsWith("cable-")) actions.push({ kind: "guide", href: "#guide-rebar", label: "Show me how" });
  if ((finding.id === "gpu-ok" || finding.id === "gpu-driver") && report.hardware.gpuVendor) {
    actions.push({ kind: "guide", href: report.hardware.gpuVendor === "AMD" ? "#guide-amd-panel" : "#guide-nvidia-panel", label: "Open guide" });
  }
  if (finding.id === "windows-search" || finding.id === "windows-search-ok") {
    actions.push({ kind: "fix", fix: "RepairWindowsSearch", label: finding.id === "windows-search-ok" ? "Search not working? Repair it" : "Repair Windows Search", confirm: "Repair Windows Search? This restarts search and Explorer, needs administrator rights, and can be undone." });
    actions.push({ kind: "fix", fix: "RebuildSearchIndex", label: "Rebuild search index", confirm: "Rebuild the Windows search index? This needs administrator rights and can take a while." });
    actions.push({ kind: "guide", href: "#guide-windows-search", label: "Show me how" });
  }
  if (finding.id === "caches-ok") actions.push({ kind: "fix", fix: "CleanCaches", label: "Clear shader cache" });

  if (actions.length === 0) actions.push({ kind: "guide", href: "#startup-apps", label: "Show me how" });

  const seen = new Set<string>();
  return actions.filter((action) => {
    const key = JSON.stringify(action);
    if (seen.has(key)) return false;
    seen.add(key);
    if (action.kind === "guide" && action.href.startsWith("#guide-") && !report.guides.some((guide) => `#${guide.id}` === action.href) && action.href !== "#guide-ddu") {
      return report.guides.some((guide) => `#${guide.id}` === action.href);
    }
    return true;
  });
}
