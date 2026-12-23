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
    gpuDriverVersion: "32.0.15.6094",
    gpuDriverDate: "2025-01-14",
    resizableBarStatus: "Unknown",
    monitors: [{ name: "Main display", currentHz: 60, maxHz: 165, stuckBelowMax: true }],
    drives: [{ letter: "C:", label: "Windows", freePercent: 18, freeGb: 180, totalGb: 1000, isSystemDrive: true }],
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
      title: "Main display is not using its full refresh rate",
      detail: "This display supports 165 Hz but Windows is currently set to 60 Hz.",
      severity: "ActionNeeded",
      fix: "None",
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
      body: "Restart, enter BIOS, enable the memory profile that matches your kit, save, and reboot. RodTune never writes BIOS settings."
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
    }
  ],
  startupApps: [
    { id: "HKCU:OneDrive", displayName: "OneDrive", location: "HKCU Run", hive: "HKCU", isOffender: true, isProtected: false },
    { id: "HKCU:EpicGamesLauncher", displayName: "Epic Games Launcher", location: "HKCU Run", hive: "HKCU", isOffender: true, isProtected: false }
  ],
  healthScore: 44,
  healthGrade: "F",
  appliedFixes: []
};
