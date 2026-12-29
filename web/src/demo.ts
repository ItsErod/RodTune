import type { HistoryScan, ScanReport } from "./types";

export const demoReport: ScanReport = {
  scannedAtUtc: new Date().toISOString(),
  hardware: {
    cpuName: "AMD Ryzen 7 7800X3D",
    cpuCores: 8,
    cpuThreads: 16,
    motherboard: "Example B650 board",
    biosVersion: "1.2.0",
    biosDate: "2025-11-02",
    powerPlanName: "Balanced",
    totalRamGb: 32,
    ramStickCount: 2,
    ramLayout: "DIMM_A2 16 GB, DIMM_B2 16 GB",
    ramConfiguredMhz: 4800,
    ramConfiguredMts: 4800,
    ramClockMhz: 2400,
    ramRatedMts: 6000,
    xmpState: "Off",
    ramSpeedDisplay: "4800 MT/s (2400 MHz clock)",
    ramType: "DDR5",
    xmpLikelyOff: true,
    gpuName: "NVIDIA GeForce RTX 4070",
    gpuVramGb: 12,
    gpuVramMib: 12288,
    gpuDriverVersion: "32.0.15.6094",
    gpuDriverDisplay: "560.94",
    gpuVendor: "NVIDIA",
    gpuDriverDate: "2025-01-14",
    resizableBarStatus: "Unknown",
    monitors: [
      { name: "LG ULTRAGEAR+", isPrimary: true, currentHz: 60, maxHz: 240, stuckBelowMax: true },
      { name: "Odyssey G70B", isPrimary: false, currentHz: 144, maxHz: 144, stuckBelowMax: false }
    ],
    drives: [{ letter: "C:", label: "Windows", freePercent: 18, freeGb: 180, totalGb: 1000, isSystemDrive: true, mediaType: "NVMe" }],
    caches: {
      nvidiaDxCacheBytes: 3_200_000_000,
      amdDxCacheBytes: 0,
      userTempBytes: 420_000_000,
      windowsTempBytes: 180_000_000,
      totalBytes: 3_800_000_000
    }
  },
  windows: {
    gameModeEnabled: true,
    hagsEnabled: false,
    gameDvrEnabled: true,
    mouseAccelerationEnabled: true
  },
  findings: [
    {
      id: "monitor",
      title: "LG ULTRAGEAR+ (primary) is not using its full refresh rate",
      detail: "This display supports 240 Hz but Windows is currently set to 60 Hz.",
      severity: "ActionNeeded",
      fix: "SetMonitorMaxHz",
      requiresAdmin: false,
      requiresReboot: false,
      category: "Display",
      fpsImpact: "High",
      recommended: true,
      plainTitle: "Use LG ULTRAGEAR+'s full speed",
      plainSummary: "LG ULTRAGEAR+ is set to 60 Hz, but it can run at 240 Hz.",
      jargonHint: "Refresh rate, how often the screen redraws"
    },
    {
      id: "game-dvr",
      title: "Xbox background recording is on",
      detail: "Background capture uses GPU and disk in the middle of a match.",
      severity: "ActionNeeded",
      fix: "DisableGameDvr",
      requiresAdmin: false,
      requiresReboot: false,
      category: "Windows",
      fpsImpact: "High",
      recommended: true,
      plainTitle: "Stop automatic game recording",
      plainSummary: "Windows is recording in the background, which can cause stutter."
    },
    {
      id: "power-plan",
      title: "Power plan is holding the CPU back",
      detail: "This desktop is on Balanced.",
      severity: "ActionNeeded",
      fix: "EnableHighPerformancePowerPlan",
      requiresAdmin: false,
      requiresReboot: false,
      category: "CPU",
      fpsImpact: "High",
      recommended: true,
      plainTitle: "Give your games full power",
      plainSummary: "Windows is on a balanced power plan, which can hold the PC back."
    },
    {
      id: "caches",
      title: "Saved game graphics files are large",
      detail: "Clearing these is safe. Games rebuild them later.",
      severity: "Warning",
      fix: "CleanCaches",
      requiresAdmin: true,
      requiresReboot: false,
      category: "Storage",
      fpsImpact: "Low",
      recommended: true,
      plainTitle: "Clear shader cache",
      plainSummary: "Old saved game graphics files can hitch the next launch.",
      jargonHint: "Shader cache, saved game graphics data"
    },
    {
      id: "hags",
      title: "Hardware GPU scheduling is off",
      detail: "This graphics setting can lower latency. Turning it on needs a restart.",
      severity: "Warning",
      fix: "EnableHags",
      requiresAdmin: true,
      requiresReboot: true,
      category: "Windows",
      fpsImpact: "Medium",
      plainTitle: "Turn on hardware GPU scheduling",
      plainSummary: "This can lower delay on supported graphics cards.",
      jargonHint: "HAGS, hardware GPU scheduling"
    },
    {
      id: "xmp",
      title: "RAM is running at a JEDEC speed",
      detail: "DDR5 is running at 4800 MT/s (2400 MHz clock). EXPO looks off.",
      severity: "ActionNeeded",
      fix: "None",
      requiresAdmin: false,
      requiresReboot: false,
      category: "RAM",
      biosOnly: true,
      fpsImpact: "High",
      plainTitle: "RAM is running slower than it should",
      plainSummary: "A BIOS setting called EXPO lets RAM run at full speed.",
      jargonHint: "EXPO, RAM speed profile"
    },
    {
      id: "windows-search",
      title: "Windows search may be broken",
      detail: "Windows search is not running.",
      severity: "Warning",
      fix: "RepairWindowsSearch",
      requiresAdmin: true,
      requiresReboot: false,
      category: "Audit",
      section: "audit",
      plainTitle: "Windows search is not working",
      plainSummary: "The search box may open blank or do nothing."
    }
  ],
  guides: [
    {
      id: "guide-xmp",
      title: "Turn on EXPO in BIOS",
      selectedVendor: "asus",
      body: "Press Del or F2. On EZ Mode, set EXPO to the profile that matches the kit, then save and reboot.",
      vendors: [
        { id: "asus", label: "ASUS", body: "Press Del or F2. On EZ Mode, set EXPO to the profile that matches the kit, then save and reboot." }
      ]
    }
  ],
  startupApps: [
    { id: "HKCU:Run:Discord", displayName: "Discord", valueName: "Discord", location: "HKCU Run", hive: "HKCU", isOffender: true, isProtected: false, enabled: true, keepByDefault: false },
    { id: "HKCU:Run:Steam", displayName: "Steam", valueName: "Steam", location: "HKCU Run", hive: "HKCU", isOffender: true, isProtected: false, enabled: true, keepByDefault: false }
  ],
  detectedGames: [
    { id: "valorant", name: "Valorant", driveLetter: "C:", mediaType: "NVMe", onHdd: false },
    { id: "fortnite", name: "Fortnite", driveLetter: "C:", mediaType: "NVMe", onHdd: false },
    { id: "battlefield", name: "Battlefield", driveLetter: "D:", mediaType: "NVMe", onHdd: false }
  ],
  gameTips: [
    { gameId: "valorant", gameName: "Valorant", tips: ["Turn on Reflex if the GPU supports it, and keep Vanguard untouched."], settings: ["Display Mode: Fullscreen", "NVIDIA Reflex: On plus Boost"] },
    { gameId: "fortnite", gameName: "Fortnite", tips: ["Keep Fortnite on an SSD."], settings: ["Window Mode: Fullscreen", "NVIDIA Reflex Low Latency: On"] },
    { gameId: "battlefield", gameName: "Battlefield", tips: ["Use fullscreen and the highest refresh rate."], settings: ["Display mode: Fullscreen", "NVIDIA Reflex: On"] }
  ],
  overlays: [
    { name: "NVIDIA overlay helper", processName: "NVIDIA Overlay", note: "A small NVIDIA overlay helper. Safe to close for this session if you tick it.", safeToClose: true, canClose: true },
    { name: "Discord", processName: "Discord", note: "FPSTune does not close Discord.", safeToClose: false, canClose: false, guideOnly: true }
  ],
  thermals: { gpuCelsius: 42, cpuCelsius: null, gpuSource: "demo", cpuSource: "N/A" },
  network: { adapterName: "Ethernet", adapterType: "Ethernet", linkSpeed: "1000 Mbps", dnsServers: ["1.1.1.1"], dnsLabel: "Cloudflare", energyEfficientEthernetEnabled: false },
  pcie: { currentWidth: 16, maxWidth: 16, currentGeneration: 4, maxGeneration: 4, belowMaxLink: false },
  uptime: { hours: 12, needsRestart: false },
  displayStability: { tdrCount: 0, nvidiaDriverErrorCount: 0, amdDriverErrorCount: 0, kernelPowerCount: 0, readable: true },
  pcName: "DEMO-PC",
  biosVendor: "asus",
  healthScore: 72,
  healthGrade: "C",
  appliedFixes: [],
  audit: {
    summary: "1 Windows problem found.",
    problemCount: 1,
    okCount: 6,
    problems: [
      {
        id: "audit-search",
        title: "Windows search is not working right",
        detail: "Windows search is not running.",
        severity: "ActionNeeded",
        fix: "RepairWindowsSearch",
        requiresAdmin: true,
        requiresReboot: false,
        category: "Audit",
        section: "audit",
        plainTitle: "Windows search is not working",
        plainSummary: "The search box may open blank or do nothing.",
        guideSteps: ["Tap Fix. FPSTune restarts search.", "If search is still blank, restart the PC."]
      }
    ],
    passed: [
      { id: "audit-audio-ok", title: "Audio", detail: "This check looks fine.", severity: "Good", fix: "None", requiresAdmin: false, requiresReboot: false, category: "Audit" }
    ]
  }
};

export const demoHistory: HistoryScan[] = [
  {
    id: "demo-1",
    scannedAt: "2026-12-10T18:04:00Z",
    healthScore: 72,
    healthGrade: "C",
    kind: "scan",
    payload: {
      displayName: "Demo Friend",
      kind: "scan",
      healthScore: 72,
      healthGrade: "C",
      cpu: "AMD Ryzen 7 7800X3D (8c/16t)",
      gpu: "NVIDIA GeForce RTX 4070 (12 GB, driver 560.94)",
      ram: "32.0 GB DDR5 @ 4800 MT/s (2400 MHz clock) (XMP/EXPO likely off)",
      powerPlan: "Balanced",
      monitors: ["LG ULTRAGEAR+ (primary) 60 Hz, max 240 Hz"],
      issues: ["Monitor is not using its full refresh rate"],
      appliedFixes: [],
      scannedAtUtc: "2026-12-10T18:04:00Z",
      beforeAfter: [],
      displayStability: "TDR 0, NVIDIA 0, AMD 0, unexpected restarts 0",
      undoneFixes: []
    }
  }
];
