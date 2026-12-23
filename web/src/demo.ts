import type { ScanReport } from "./types";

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
      id: "xmp",
      title: "RAM is running at a JEDEC speed",
      detail: "DDR5 is configured at 4800 MHz. That usually means EXPO is off in BIOS, which costs FPS and 1% lows.",
      severity: "ActionNeeded",
      fix: "None",
      requiresAdmin: false,
      requiresReboot: false,
      category: "RAM"
    },
    {
      id: "monitor",
      title: "LG ULTRAGEAR+ (primary) is not using its full refresh rate",
      detail: "This display supports 240 Hz but Windows is currently set to 60 Hz.",
      severity: "ActionNeeded",
      fix: "SetMonitorMaxHz",
      requiresAdmin: false,
      requiresReboot: false,
      category: "Display"
    },
    {
      id: "game-dvr",
      title: "Xbox Game DVR background recording is on",
      detail: "Background capture uses GPU and disk in the middle of a match and is a common 1% low killer.",
      severity: "ActionNeeded",
      fix: "DisableGameDvr",
      requiresAdmin: false,
      requiresReboot: false,
      category: "Windows"
    },
    {
      id: "power-plan",
      title: "Power plan is limiting CPU boost",
      detail: "This desktop is on Balanced. High Performance keeps the CPU ready for sudden frame-time spikes.",
      severity: "ActionNeeded",
      fix: "EnableHighPerformancePowerPlan",
      requiresAdmin: false,
      requiresReboot: false,
      category: "CPU"
    },
    {
      id: "hags",
      title: "Hardware-Accelerated GPU Scheduling is off",
      detail: "HAGS can reduce latency on supported GPUs. Enabling it needs a reboot.",
      severity: "Warning",
      fix: "EnableHags",
      requiresAdmin: true,
      requiresReboot: true,
      category: "Windows"
    },
    {
      id: "mouse-accel",
      title: "Enhance Pointer Precision is on",
      detail: "Mouse acceleration changes aim based on how fast you move.",
      severity: "Warning",
      fix: "DisableMouseAcceleration",
      requiresAdmin: false,
      requiresReboot: false,
      category: "Windows"
    },
    {
      id: "startup",
      title: "Background launchers are set to start with Windows",
      detail: "OneDrive and Epic Games Launcher can sit in RAM and steal CPU time from games.",
      severity: "Warning",
      fix: "DisableStartupApps",
      requiresAdmin: false,
      requiresReboot: false,
      category: "Windows"
    }
  ],
  guides: [
    {
      id: "guide-xmp",
      title: "Enable XMP or EXPO in BIOS",
      selectedVendor: "asus",
      body: "Press Del or F2. On EZ Mode, set D.O.C.P., EXPO, or XMP to the profile that matches the kit, then save and reboot.",
      vendors: [
        { id: "asus", label: "ASUS", body: "Press Del or F2. On EZ Mode, set D.O.C.P., EXPO, or XMP to the profile that matches the kit, then save and reboot." },
        { id: "msi", label: "MSI", body: "Press Del. On EZ Mode, enable A-XMP or EXPO, then save and reboot." },
        { id: "gigabyte", label: "Gigabyte / AORUS", body: "Press Del. On Easy Mode, enable X.M.P. or EXPO, then save and reboot." },
        { id: "asrock", label: "ASRock", body: "Press F2 or Del. Open OC Tweaker, DRAM Profile Configuration, choose XMP or EXPO, then save and reboot." },
        { id: "oem", label: "Prebuilt / OEM", body: "Dell and Alienware usually use F2. HP OMEN usually uses F10. Lenovo Legion usually uses F1 or F2." }
      ]
    },
    {
      id: "guide-hz",
      title: "Set the monitor to its highest refresh rate",
      body: "Open Windows Settings, System, Display, Advanced display, and pick the highest refresh rate."
    },
    {
      id: "guide-rebar",
      title: "Enable Resizable BAR and Above 4G Decoding",
      body: "In BIOS, turn on Above 4G Decoding and Resizable BAR, then confirm in the GPU control panel."
    },
    {
      id: "guide-ryzen",
      title: "Ryzen Curve Optimizer tip",
      body: "If EXPO is already on and 1% lows still look uneven, a mild negative Curve Optimizer offset can help some Ryzen CPUs. Change one step at a time."
    },
    {
      id: "guide-ddu",
      title: "Display Freeze and DDU Guide",
      body: "If the screen freezes, press Win + Ctrl + Shift + B to reset the graphics driver without unplugging DisplayPort. For a clean driver install, boot Safe Mode, run Display Driver Uninstaller (DDU), then install a fresh driver."
    },
    {
      id: "guide-vbs",
      title: "VBS and Memory Integrity tradeoff",
      body: "Memory Integrity can cost a few percent FPS on some CPUs. RodTune does not turn it off."
    },
    {
      id: "guide-nvidia-panel",
      title: "NVIDIA control panel guidance",
      body: "Use Low Latency Mode or Reflex, Prefer Maximum Performance for the game profile, and enable G-SYNC if the monitor supports it."
    },
    {
      id: "guide-frame-cap",
      title: "Frame cap and VRR",
      body: "With G-SYNC or FreeSync on, cap FPS a few frames below the monitor refresh rate."
    },
    {
      id: "guide-cooling",
      title: "CPU temperature and fan curve",
      body: "If CPU temperature stays high at idle, clean dust and set a smoother fan curve. RodTune only reports Celsius."
    }
  ],
  startupApps: [
    { id: "HKCU:OneDrive", displayName: "Microsoft OneDrive", valueName: "OneDrive", location: "HKCU Run", hive: "HKCU", isOffender: true, isProtected: false },
    { id: "HKCU:EpicGamesLauncher", displayName: "Epic Games Launcher", valueName: "EpicGamesLauncher", location: "HKCU Run", hive: "HKCU", isOffender: true, isProtected: false }
  ],
  detectedGames: [
    { id: "valorant", name: "Valorant", driveLetter: "D:", mediaType: "HDD", onHdd: true },
    { id: "fortnite", name: "Fortnite", driveLetter: "C:", mediaType: "NVMe", onHdd: false }
  ],
  gameTips: [
    { gameId: "valorant", gameName: "Valorant", tips: ["Turn on Reflex if the GPU supports it, and keep Vanguard untouched.", "Use the highest refresh rate and disable extra overlays."] },
    { gameId: "fortnite", gameName: "Fortnite", tips: ["In Epic Games Launcher, open Fortnite, the three dots, Options, and turn Pre-download Streamed Assets on.", "Clear DXCache with RodTune, then let DirectX 12 finish shader caching before judging stutter."] }
  ],
  overlays: [{ name: "Wallpaper Engine", processName: "wallpaper64", note: "Animated wallpapers use GPU time in the background. Safe to pause or close while gaming.", safeToClose: true }],
  thermals: { gpuCelsius: 42, cpuCelsius: null, gpuSource: "demo", cpuSource: "N/A" },
  network: { adapterName: "Wi-Fi", adapterType: "Wi-Fi", linkSpeed: "400 Mbps", dnsServers: ["1.1.1.1"], dnsLabel: "Cloudflare", energyEfficientEthernetEnabled: false },
  pcie: { currentWidth: 16, maxWidth: 16, currentGeneration: 4, maxGeneration: 4, belowMaxLink: false },
  uptime: { hours: 80, needsRestart: true },
  displayStability: { tdrCount: 2, nvidiaDriverErrorCount: 1, amdDriverErrorCount: 0, kernelPowerCount: 1, mostRecentUtc: "2026-12-20T18:00:00Z", mostRecentHangUtc: "2026-12-20T18:00:00Z", mostRecentKernelPowerUtc: "2026-12-18T09:00:00Z", readable: true },
  pcName: "DEMO-PC",
  biosVendor: "asus",
  healthScore: 44,
  healthGrade: "F",
  appliedFixes: []
};
