using RodTune.Core.Models;
using RodTune.Core.Safety;

namespace RodTune.Core.Analysis;

public static class ReportAnalyzer
{
    public static void Apply(ScanReport report)
    {
        report.Findings.Clear();
        report.Guides.Clear();

        AnalyzePower(report);
        AnalyzeRam(report);
        AnalyzeGpu(report);
        AnalyzeMonitors(report);
        AnalyzeStorage(report);
        AnalyzeCaches(report);
        AnalyzeWindows(report);
        AnalyzeStartup(report);
        AnalyzeDefender(report);
        AnalyzePcieAndCable(report);
        AnalyzeThermals(report);
        AnalyzeNetwork(report);
        AnalyzeGames(report);
        AnalyzeOverlays(report);
        AnalyzeUptime(report);
        AnalyzeDisplayStability(report);
        AnalyzeTune(report);
        AddHardwareGuides(report);

        report.HealthScore = HealthScorer.Score(report.Findings);
        report.HealthGrade = HealthScorer.Grade(report.HealthScore);
    }

    private static void AnalyzePower(ScanReport report)
    {
        var hw = report.Hardware;
        if (HardwareRules.IsPowerPlanWeakForDesktop(hw.PowerPlanName, hw.PowerPlanGuid, hw.IsDesktop))
        {
            report.Findings.Add(new Finding
            {
                Id = "power-plan",
                Title = "Power plan is limiting CPU boost",
                Detail = $"This desktop is on {hw.PowerPlanName}. Balanced and Power Saver can hold clocks down and hurt 1% lows. High Performance keeps the CPU ready for sudden frame-time spikes.",
                Severity = FindingSeverity.ActionNeeded,
                Fix = FixKind.EnableHighPerformancePowerPlan,
                Category = "CPU"
            });
        }
        else
        {
            report.Findings.Add(Good("power-plan-ok", "Power plan", $"Current plan: {hw.PowerPlanName}.", "CPU"));
        }
    }

    private static void AnalyzeRam(ScanReport report)
    {
        var hw = report.Hardware;
        // The scanner sets XmpState from configured MT/s versus the rated MT/s. Keep that result.
        if (hw.RamConfiguredMts <= 0)
        {
            hw.RamConfiguredMts = hw.RamConfiguredMhz;
        }

        // Reports that did not come from the v1.3.2 scanner have no XmpState. Work it out from the configured MT/s.
        if (string.IsNullOrWhiteSpace(hw.XmpState) || hw.XmpState == "Unknown")
        {
            hw.XmpState = MemorySpeed.EvaluateXmp(hw.RamType, hw.RamConfiguredMts, hw.RamRatedMts).ToString();
        }

        hw.XmpLikelyOff = hw.XmpState == "Off";
        if (hw.RamConfiguredMts <= 0)
        {
            hw.RamConfiguredMts = hw.RamConfiguredMhz;
        }

        if (hw.RamConfiguredMts > 0 && (string.IsNullOrWhiteSpace(hw.RamSpeedDisplay) || hw.RamSpeedDisplay == "unknown speed"))
        {
            hw.RamSpeedDisplay = MemorySpeed.Format(hw.RamConfiguredMts);
            hw.RamClockMhz = MemorySpeed.ClockMhz(hw.RamConfiguredMts);
        }

        if (hw.XmpLikelyOff)
        {
            report.Findings.Add(new Finding
            {
                Id = "xmp",
                Title = "RAM is running at a JEDEC speed",
                Detail = $"{hw.RamType} is running at {MemorySpeed.Format(hw.RamConfiguredMts)}{(hw.RamRatedMts > 0 ? $", below the kit rating of {hw.RamRatedMts} MT/s" : "")}. That usually means XMP or EXPO is off in BIOS, which costs FPS and 1% lows on Ryzen and Intel systems.",
                Severity = FindingSeverity.Warning,
                Category = "RAM",
                ScoreWeight = 5,
                BiosOnly = true
            });
        }
        else if (hw.RamConfiguredMts > 0)
        {
            var xmpNote = hw.XmpState switch
            {
                "On" => " XMP or EXPO is on.",
                "Unknown" => " RodTune could not tell whether XMP or EXPO is on.",
                _ => ""
            };
            report.Findings.Add(Good("ram-ok", "RAM speed", $"{hw.TotalRamGb:0.#} GB {hw.RamType} at {MemorySpeed.Format(hw.RamConfiguredMts)} across {hw.RamStickCount} stick(s).{xmpNote}", "RAM"));
        }

        if (hw.TotalRamGb > 0 && hw.TotalRamGb < 16)
        {
            report.Findings.Add(new Finding
            {
                Id = "ram-capacity",
                Title = "System RAM is tight for modern games",
                Detail = $"{hw.TotalRamGb:0.#} GB is installed. Many current titles hitch when Windows and the game compete for memory. 16 GB is the practical floor, 32 GB is more comfortable.",
                Severity = FindingSeverity.Warning,
                Category = "RAM"
            });
        }
    }

    private static void AnalyzeGpu(ScanReport report)
    {
        var hw = report.Hardware;
        if (hw.ResizableBarDisabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "rebar",
                Title = "Resizable BAR looks disabled",
                Detail = "Resizable BAR (and Above 4G Decoding) lets the CPU see more of GPU memory at once. Leaving it off can cost FPS on NVIDIA, AMD, and Intel cards.",
                Severity = FindingSeverity.Warning,
                Category = "GPU",
                ScoreWeight = 5,
                BiosOnly = true
            });
        }
        else if (!string.Equals(hw.ResizableBarStatus, "Unknown", StringComparison.OrdinalIgnoreCase))
        {
            report.Findings.Add(Good("rebar-ok", "Resizable BAR", $"Status: {hw.ResizableBarStatus}.", "GPU"));
        }

        if (hw.GpuDriverLooksOld)
        {
            report.Findings.Add(new Finding
            {
                Id = "gpu-driver",
                Title = "GPU driver looks old",
                Detail = $"Driver {hw.GpuDriverVersion} is dated {hw.GpuDriverDate}. Game-ready drivers often fix stutter and 1% lows. Update from NVIDIA, AMD, or Intel, not from a random driver site.",
                Severity = FindingSeverity.Warning,
                Category = "GPU"
            });
        }
        else
        {
            var driver = string.IsNullOrWhiteSpace(hw.GpuDriverDisplay) ? hw.GpuDriverVersion : hw.GpuDriverDisplay;
            report.Findings.Add(Good("gpu-ok", "GPU", $"{hw.GpuName} with {hw.GpuVramGb:0} GB VRAM ({hw.GpuVramMib} MiB), driver {driver}.", "GPU"));
        }
    }

    private static void AnalyzeMonitors(ScanReport report)
    {
        foreach (var monitor in report.Hardware.Monitors)
        {
            monitor.StuckBelowMax = HardwareRules.MonitorStuckAtLowRefresh(monitor.CurrentHz, monitor.MaxHz);
            if (monitor.StuckBelowMax)
            {
                report.Findings.Add(new Finding
                {
                    Id = $"monitor-{monitor.Name}",
                    Title = $"{monitor.Name}{(monitor.IsPrimary ? " (primary)" : "")} is not using its full refresh rate",
                    Detail = $"This display supports {monitor.MaxHz} Hz but Windows is currently set to {monitor.CurrentHz} Hz. RodTune can set it to the highest rate at the current resolution, and Undo restores the previous mode.",
                    Severity = FindingSeverity.ActionNeeded,
                    Fix = FixKind.SetMonitorMaxHz,
                    Category = "Display"
                });
            }
            else if (monitor.CurrentHz > 0)
            {
                report.Findings.Add(Good($"monitor-ok-{monitor.Name}", $"{monitor.Name}{(monitor.IsPrimary ? " (primary)" : "")}", $"Running at {monitor.CurrentHz} Hz (max detected {monitor.MaxHz} Hz).", "Display"));
            }
        }
    }

    private static void AnalyzeStorage(ScanReport report)
    {
        foreach (var drive in report.Hardware.Drives)
        {
            drive.LowFreeSpace = HardwareRules.IsLowFreeSpace(drive.FreePercent);
            if (drive.LowFreeSpace)
            {
                report.Findings.Add(new Finding
                {
                    Id = $"drive-{drive.Letter}",
                    Title = $"Drive {drive.Letter} is low on free space",
                    Detail = $"{drive.FreePercent:0.#}% free ({drive.FreeGb:0.#} GB of {drive.TotalGb:0.#} GB). Games and Windows hitch when a drive is nearly full, especially the system SSD.",
                    Severity = drive.IsSystemDrive ? FindingSeverity.ActionNeeded : FindingSeverity.Warning,
                    Category = "Storage"
                });
            }
        }
    }

    private static void AnalyzeCaches(ScanReport report)
    {
        var caches = report.Hardware.Caches;
        if (HardwareRules.CacheBloat(caches.TotalBytes))
        {
            report.Findings.Add(new Finding
            {
                Id = "caches",
                Title = "Shader caches and Temp folders are large",
                Detail = $"NVIDIA DXCache {HardwareRules.FormatBytes(caches.NvidiaDxCacheBytes)}, AMD DxCache {HardwareRules.FormatBytes(caches.AmdDxCacheBytes)}, user Temp {HardwareRules.FormatBytes(caches.UserTempBytes)}, Windows Temp {HardwareRules.FormatBytes(caches.WindowsTempBytes)}. Clearing these is safe. Games rebuild shader caches on the next launch.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.CleanCaches,
                RequiresAdmin = caches.WindowsTempBytes > 0,
                Category = "Storage"
            });
        }
        else
        {
            report.Findings.Add(new Finding
            {
                Id = "caches-ok",
                Title = "Shader caches and Temp folders are a normal size",
                Detail = $"NVIDIA DXCache {HardwareRules.FormatBytes(caches.NvidiaDxCacheBytes)}, AMD DxCache {HardwareRules.FormatBytes(caches.AmdDxCacheBytes)}, user Temp {HardwareRules.FormatBytes(caches.UserTempBytes)}, Windows Temp {HardwareRules.FormatBytes(caches.WindowsTempBytes)}. Combined size is {HardwareRules.FormatBytes(caches.TotalBytes)}. Clearing these is optional and never touches Downloads or Documents.",
                Severity = FindingSeverity.Good,
                Fix = caches.TotalBytes > 0 ? FixKind.CleanCaches : FixKind.None,
                RequiresAdmin = caches.WindowsTempBytes > 0,
                Category = "Storage"
            });
        }
    }

    private static void AnalyzeWindows(ScanReport report)
    {
        var win = report.Windows;
        if (win.GameModeEnabled == false)
        {
            report.Findings.Add(new Finding
            {
                Id = "game-mode",
                Title = "Windows Game Mode is off",
                Detail = "Game Mode asks Windows to favor the game over background work. Turning it on is a safe, reversible setting.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.EnableGameMode,
                Category = "Windows"
            });
        }
        else
        {
            report.Findings.Add(Good("game-mode-ok", "Game Mode", "Windows Game Mode is on.", "Windows"));
        }

        if (win.HagsEnabled == false)
        {
            report.Findings.Add(new Finding
            {
                Id = "hags",
                Title = "Hardware-Accelerated GPU Scheduling is off",
                Detail = "HAGS can reduce latency on supported GPUs. Enabling it is a Windows graphics setting and needs a reboot.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.EnableHags,
                RequiresAdmin = true,
                RequiresReboot = true,
                Category = "Windows"
            });
        }
        else if (win.HagsEnabled == true)
        {
            report.Findings.Add(Good("hags-ok", "HAGS", "Hardware-Accelerated GPU Scheduling is on.", "Windows"));
        }

        if (win.GameDvrEnabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "game-dvr",
                Title = "Xbox Game DVR background recording is on",
                Detail = "Background capture uses GPU and disk in the middle of a match and is a common 1% low killer. Turning it off does not affect anti-cheat.",
                Severity = FindingSeverity.ActionNeeded,
                Fix = FixKind.DisableGameDvr,
                Category = "Windows"
            });
        }
        else
        {
            report.Findings.Add(Good("game-dvr-ok", "Game DVR", "Background recording is off.", "Windows"));
        }

        if (win.VrrEnabled == false)
        {
            report.Findings.Add(new Finding
            {
                Id = "vrr",
                Title = "Windows Variable Refresh Rate is off",
                Detail = "VRR can smooth frame pacing on a compatible monitor. Turning it on is a Windows graphics setting.",
                Severity = FindingSeverity.Info,
                Category = "Display"
            });
        }
        else if (win.VrrEnabled == true)
        {
            report.Findings.Add(Good("vrr-ok", "Variable Refresh Rate", "Windows VRR optimization is on.", "Display"));
        }

        if (win.MouseAccelerationEnabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "mouse-accel",
                Title = "Enhance Pointer Precision is on",
                Detail = "Mouse acceleration changes aim based on how fast you move. Competitive games feel more consistent with it off.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.DisableMouseAcceleration,
                Category = "Windows"
            });
        }
        else
        {
            report.Findings.Add(Good("mouse-ok", "Mouse acceleration", "Enhance Pointer Precision is off.", "Windows"));
        }
    }

    private static void AnalyzeStartup(ScanReport report)
    {
        foreach (var app in report.StartupApps)
        {
            StartupManager.Classify(app);
        }

        var offenders = report.StartupApps.Where(a => a.Enabled && a.IsOffender && !a.Locked).ToList();
        if (offenders.Count > 0)
        {
            var names = string.Join(", ", offenders.Select(o => o.DisplayName).Distinct());
            report.Findings.Add(new Finding
            {
                Id = "startup",
                Title = "Background launchers are set to start with Windows",
                Detail = $"{offenders.Count} common startup app(s) found: {names}. Choose which apps to keep. Apply disables the rest without deleting the entries. Anti-cheat, drivers, and Windows Security stay locked.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.DisableStartupApps,
                Category = "Windows"
            });
        }
        else
        {
            report.Findings.Add(Good("startup-ok", "Startup apps", "No common gaming startup launchers are enabled.", "Windows"));
        }
    }

    private static void AnalyzeDefender(ScanReport report)
    {
        var missing = report.GameLibraries.Where(lib => !lib.ExcludedFromDefender).ToList();
        if (!report.Windows.DefenderExclusionsReadable)
        {
            if (report.GameLibraries.Count > 0)
            {
                report.Findings.Add(new Finding
                {
                    Id = "defender-unknown",
                    Title = "Game library Defender exclusions could not be fully read",
                    Detail = "RodTune found installed game libraries. Reading or adding Windows Defender exclusions needs administrator rights. Scanning still works without admin.",
                    Severity = FindingSeverity.Info,
                    Fix = FixKind.AddDefenderExclusions,
                    RequiresAdmin = true,
                    Category = "Windows"
                });
            }

            return;
        }

        if (missing.Count > 0)
        {
            var vendors = string.Join(", ", missing.Select(m => m.Vendor).Distinct());
            report.Findings.Add(new Finding
            {
                Id = "defender",
                Title = "Game libraries are not excluded from Defender real-time scanning",
                Detail = $"These libraries are scanned while games load: {vendors}. Adding folder exclusions for game libraries is a common, reversible step and does not disable Defender.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.AddDefenderExclusions,
                RequiresAdmin = true,
                Category = "Windows"
            });
        }
        else if (report.GameLibraries.Count > 0)
        {
            report.Findings.Add(Good("defender-ok", "Defender exclusions", "Detected game libraries are already excluded from real-time scanning.", "Windows"));
        }
    }

    private static void AnalyzePcieAndCable(ScanReport report)
    {
        foreach (var monitor in report.Hardware.Monitors.Where(m => m.ConnectedToIntegratedGpu))
        {
            report.Findings.Add(new Finding
            {
                Id = $"cable-{monitor.Name}",
                Title = $"{monitor.Name} looks plugged into the integrated GPU",
                Detail = "A discrete GPU is present, but this display appears to be driven by the iGPU. Plug the cable into the graphics card ports, not the motherboard video ports.",
                Severity = FindingSeverity.ActionNeeded,
                Category = "Display"
            });
        }

        if (report.Pcie.BelowMaxLink)
        {
            report.Findings.Add(new Finding
            {
                Id = "pcie",
                Title = "GPU PCIe link is below the maximum width",
                Detail = $"The GPU is running at x{report.Pcie.CurrentWidth} Gen {report.Pcie.CurrentGeneration}, while the card supports x{report.Pcie.MaxWidth} Gen {report.Pcie.MaxGeneration}. Reseat the card in the top x16 slot if this is a desktop.",
                Severity = FindingSeverity.Warning,
                Category = "GPU"
            });
        }
        else if (report.Pcie.CurrentWidth is > 0)
        {
            report.Findings.Add(Good("pcie-ok", "PCIe link", $"GPU link is x{report.Pcie.CurrentWidth} Gen {report.Pcie.CurrentGeneration}.", "GPU"));
        }
    }

    private static void AnalyzeThermals(ScanReport report)
    {
        var gpu = report.Thermals.GpuCelsius;
        var cpu = report.Thermals.CpuCelsius;
        if (gpu is >= 65)
        {
            report.Findings.Add(new Finding
            {
                Id = "gpu-temp",
                Title = "GPU idle temperature looks high",
                Detail = $"GPU temperature is {gpu:0.#} °C. Idle temps at or above 65 °C can mean dust, a weak fan curve, dry paste, or a cooler problem.",
                Severity = FindingSeverity.Warning,
                Category = "Thermals"
            });
        }

        if (cpu is >= 75)
        {
            report.Findings.Add(new Finding
            {
                Id = "cpu-temp",
                Title = "CPU temperature looks high",
                Detail = $"CPU temperature is {cpu:0.#} °C. Temps at or above 75 °C at idle can mean dust, a bad fan curve, dry paste, or a dead AIO pump.",
                Severity = FindingSeverity.Warning,
                Category = "Thermals"
            });
        }

        if (gpu is null && cpu is null)
        {
            report.Findings.Add(new Finding
            {
                Id = "temps-na",
                Title = "Temperatures were not readable",
                Detail = "RodTune shows N/A when Windows blocks CPU temperature without a driver, and when no GPU sensor is available.",
                Severity = FindingSeverity.Info,
                Category = "Thermals"
            });
        }
    }

    private static void AnalyzeNetwork(ScanReport report)
    {
        var net = report.Network;
        if (net.AdapterType == "Wi-Fi")
        {
            report.Findings.Add(new Finding
            {
                Id = "wifi",
                Title = "This PC is gaming on Wi-Fi",
                Detail = $"Active adapter {net.AdapterName} is Wi-Fi at {net.LinkSpeed}. Ethernet is more stable for competitive 1% lows.",
                Severity = FindingSeverity.Warning,
                Category = "Network"
            });
        }
        else if (net.AdapterType == "Ethernet")
        {
            report.Findings.Add(Good("eth-ok", "Network", $"Ethernet {net.AdapterName} at {net.LinkSpeed}. DNS: {net.DnsLabel}.", "Network"));
        }

        if (net.RealtekGaming25GbE && report.DetectedGames.Any(g => g.Id == "fortnite"))
        {
            report.Findings.Add(new Finding
            {
                Id = "realtek-fortnite",
                Title = "Realtek Gaming 2.5GbE can stutter Fortnite",
                Detail = "This PC has a Realtek Gaming 2.5GbE Family Controller and Fortnite. Updating that NIC driver and disabling Energy-Efficient Ethernet fixes a well-known Fortnite stutter bug.",
                Severity = FindingSeverity.Warning,
                Fix = net.EnergyEfficientEthernetEnabled ? FixKind.DisableEthernetPowerSaving : FixKind.None,
                RequiresAdmin = net.EnergyEfficientEthernetEnabled,
                Category = "Network"
            });
        }

        if (net.EnergyEfficientEthernetEnabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "eee",
                Title = "Energy-Efficient Ethernet is on",
                Detail = "EEE or Green Ethernet can add latency spikes. RodTune can turn it off and restore the previous value later.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.DisableEthernetPowerSaving,
                RequiresAdmin = true,
                Category = "Network"
            });
        }
    }

    private static void AnalyzeGames(ScanReport report)
    {
        foreach (var game in report.DetectedGames.Where(g => g.OnHdd))
        {
            report.Findings.Add(new Finding
            {
                Id = $"hdd-{game.Id}",
                Title = $"{game.Name} is installed on a mechanical HDD",
                Detail = $"{game.Name} is on {game.DriveLetter} ({game.MediaType}). Moving competitive games to an SSD reduces hitching and load stutter.",
                Severity = FindingSeverity.Warning,
                Category = "Games"
            });
        }
    }

    private static void AnalyzeOverlays(ScanReport report)
    {
        if (report.Overlays.Count == 0)
        {
            return;
        }

        var names = string.Join(", ", report.Overlays.Select(o => o.Name));
        report.Findings.Add(new Finding
        {
            Id = "overlays",
            Title = "Background overlays or companion apps are running",
            Detail = $"{names}. Most of these are safe to close while gaming. Anti-cheat services are never listed.",
            Severity = FindingSeverity.Warning,
            Category = "Windows"
        });
    }

    private static void AnalyzeUptime(ScanReport report)
    {
        if (!report.Uptime.NeedsRestart)
        {
            return;
        }

        report.Findings.Add(new Finding
        {
            Id = "uptime",
            Title = "Windows has been up for 3 days or more",
            Detail = $"Uptime is {report.Uptime.Hours:0.#} hours. Windows Shut Down uses Fast Startup by default and does not fully reset the kernel. Click Restart to clear weird frame-time stutter.",
            Severity = FindingSeverity.Warning,
            Category = "Windows"
        });
    }

    private static void AnalyzeDisplayStability(ScanReport report)
    {
        var stability = report.DisplayStability;
        var mismatchedHz = report.Hardware.Monitors.Select(m => m.CurrentHz).Where(hz => hz > 0).Distinct().Count() > 1;
        if (!stability.Readable)
        {
            report.Findings.Add(new Finding
            {
                Id = "display-stability-na",
                Title = "Display driver history could not be read",
                Detail = "RodTune could not read the Windows System event log for the last 14 days.",
                Severity = FindingSeverity.Info,
                Category = "Display"
            });
            return;
        }

        var hangRecent = FormatStamp(stability.MostRecentHangUtc);
        if (stability.DriverHangCount > 0)
        {
            report.Findings.Add(new Finding
            {
                Id = "display-stability",
                ScoreWeight = CrashAgeWeight.Weight(4, stability.MostRecentHangUtc, DateTimeOffset.UtcNow),
                Title = "Display driver hangs showed up in the last 14 days",
                Detail = $"TDR recoveries: {stability.TdrCount}. NVIDIA driver errors: {stability.NvidiaDriverErrorCount}. AMD driver errors: {stability.AmdDriverErrorCount}. Most recent hang: {hangRecent}. Likely causes: GPU overclock or undervolt too aggressive, outdated or corrupted driver, MPO or mixed refresh on multiple monitors, Discord or Chrome hardware acceleration on a second monitor, or a PSU or cable problem.",
                Severity = FindingSeverity.Warning,
                Category = "Display"
            });
        }
        else
        {
            report.Findings.Add(Good("display-stability-ok", "Display and driver stability", "No TDR, NVIDIA, or AMD driver hang events in the last 14 days.", "Display"));
        }

        if (stability.KernelPowerCount > 0)
        {
            var powerRecent = FormatStamp(stability.MostRecentKernelPowerUtc);
            report.Findings.Add(new Finding
            {
                Id = "kernel-power",
                ScoreWeight = CrashAgeWeight.Weight(4, stability.MostRecentKernelPowerUtc, DateTimeOffset.UtcNow),
                Title = "Windows recorded an unexpected restart",
                Detail = $"Kernel-Power event 41 showed up {stability.KernelPowerCount} time(s) in the last 14 days. Most recent: {powerRecent}. This is an unexpected restart or hard freeze, not a display driver hang. Likely causes: CPU or GPU overclock, Curve Optimizer or undervolt too aggressive, EXPO or XMP RAM instability, PSU, overheating, or a forced power-off. RodTune will not change overclocks, Curve Optimizer, or BIOS settings. Try a milder CO like -15 or reset your GPU OC to test.",
                Severity = FindingSeverity.Warning,
                Category = "Windows"
            });
        }

        if (stability.DriverHangCount > 0 || mismatchedHz)
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-ddu",
                Title = "Display Freeze and DDU Guide",
                Body = "If the screen freezes, press Win + Ctrl + Shift + B to reset the graphics driver without unplugging DisplayPort. For a clean driver install, boot Safe Mode, run Display Driver Uninstaller (DDU), then install a fresh NVIDIA, AMD, or Intel driver. Use a VESA-certified DisplayPort cable, and turn off Discord or Chrome hardware acceleration if a secondary monitor hitches."
            });
        }
    }

    private static void AnalyzeTune(ScanReport report)
    {
        report.Findings.Add(new Finding
        {
            Id = "vbs",
            Title = report.Tune.MemoryIntegrityEnabled == true ? "Memory Integrity is on" : "VBS and Memory Integrity",
            Detail = "RodTune does not turn Memory Integrity off. Open the guide for the tradeoff and the Windows Security path.",
            Severity = FindingSeverity.Good,
            Category = "Windows"
        });

        if (report.Tune.PcieAspmEnabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "aspm",
                Title = "PCIe Link State Power Management is on",
                Detail = "ASPM can add latency on the GPU link. RodTune can turn it off in the current power plan and you can undo that later.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.DisablePcieAspm,
                RequiresAdmin = true,
                Category = "Windows"
            });
        }

        if (report.Tune.NicInterruptModerationEnabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "nic-im",
                Title = "NIC Interrupt Moderation is on",
                Detail = "Interrupt Moderation can add network latency. RodTune can turn it off on the active adapter.",
                Severity = FindingSeverity.Info,
                Fix = FixKind.DisableNicInterruptModeration,
                RequiresAdmin = true,
                Category = "Network"
            });
        }

        if (report.Tune.NicFlowControlEnabled)
        {
            report.Findings.Add(new Finding
            {
                Id = "nic-flow",
                Title = "NIC Flow Control is on",
                Detail = "Flow Control can add latency spikes. RodTune can turn it off on the active adapter.",
                Severity = FindingSeverity.Info,
                Fix = FixKind.DisableNicFlowControl,
                RequiresAdmin = true,
                Category = "Network"
            });
        }

        if (report.Overlays.Count > 0)
        {
            report.Findings.Add(new Finding
            {
                Id = "stop-hogs",
                Title = "Overlay helpers are running",
                Detail = "Tick dedicated overlay helpers in the checklist if you want RodTune to close them. Discord, Steam, launchers, browsers, and other user apps are never closed.",
                Severity = FindingSeverity.Info,
                Fix = FixKind.None,
                Category = "Windows"
            });
        }
    }

    private static GuideCard BiosGuide(string id, string title, string topic, string vendor)
    {
        var vendors = BiosCatalog.GuidesFor(topic)
            .Select(v => new BiosVendorGuide { Id = v.Id, Label = v.Label, Body = v.Body })
            .ToList();
        var selected = vendors.FirstOrDefault(v => v.Id == vendor) ?? vendors.LastOrDefault();
        return new GuideCard
        {
            Id = id,
            Title = title,
            SelectedVendor = selected?.Id ?? "generic",
            Body = selected?.Body ?? "",
            Vendors = vendors
        };
    }

    private static void AddHardwareGuides(ScanReport report)
    {
        var hw = report.Hardware;
        report.Guides.Add(new GuideCard
        {
            Id = "guide-windows-search",
            Title = "Windows Search opens blank or does nothing",
            Body = "Repair Windows Search on the Windows Search card does these steps for you: it closes the search window process (SearchHost.exe on Windows 11, SearchApp.exe on Windows 10) so it relaunches, sets the Windows Search service to Automatic (Delayed Start) and starts it, re-registers the search package (MicrosoftWindows.Client.CBS on Windows 11, Microsoft.Windows.Search on Windows 10), turns off Bing web results on Windows 10 only, and restarts Explorer. Registry and service changes are backed up, so Undo restores them. If search is still blank, restart the PC. Rebuild search index is a separate optional step for missing results."
        });
        if (hw.XmpLikelyOff)
        {
            report.Guides.Add(BiosGuide("guide-xmp", "Enable XMP or EXPO in BIOS", "xmp", report.BiosVendor));
        }

        if (hw.ResizableBarDisabled || string.Equals(hw.ResizableBarStatus, "Unknown", StringComparison.OrdinalIgnoreCase))
        {
            report.Guides.Add(BiosGuide("guide-rebar", "Enable Resizable BAR and Above 4G Decoding", "rebar", report.BiosVendor));
        }

        if (hw.Monitors.Any(m => m.StuckBelowMax))
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-hz",
                Title = "Set the monitor to its highest refresh rate",
                Body = "Open Windows Settings, System, Display, Advanced display, and pick the highest refresh rate for each monitor. Also check the GPU control panel if the top rate is missing."
            });
        }

        report.Guides.Add(new GuideCard
        {
            Id = "guide-discord",
            Title = "Turn off Discord overlay and hardware acceleration",
            Body = "In Discord, open User Settings, Overlay, and turn off Enable in-game overlay. Then open Settings, Advanced, and turn off Hardware Acceleration. Restart Discord after that. RodTune does not close Discord."
        });

        report.Guides.Add(new GuideCard
        {
            Id = "guide-overlay",
            Title = "Turn off the NVIDIA App or AMD overlay if stutter remains",
            Body = "Overlays hook every frame. In the NVIDIA App, disable Overlay. In AMD Software, disable the in-game overlay. This is optional and fully reversible."
        });

        report.Guides.Add(new GuideCard
        {
            Id = "guide-vbs",
            Title = "VBS and Memory Integrity tradeoff",
            Body = report.Tune.MemoryIntegrityEnabled == true
                ? "Memory Integrity is on. It improves security and can cost a few percent FPS on some CPUs. RodTune does not turn it off. If you change it, use Windows Security, Device security, Core isolation, then reboot."
                : "Memory Integrity looks off or unreadable. Leave it on if you want the extra Windows protection. RodTune does not change this setting."
        });

        if (hw.GpuVendor == "AMD")
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-amd-panel",
                Title = "AMD Adrenalin guidance",
                Body = "In AMD Software, turn Anti-Lag on, leave Radeon Chill off for competitive games, leave Enhanced Sync off, set Shader Cache to AMD Optimized, and enable FreeSync if the monitor supports it. Confirm Smart Access Memory is on if Resizable BAR is enabled in BIOS."
            });
        }
        else
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-nvidia-panel",
                Title = "NVIDIA control panel guidance",
                Body = "In the NVIDIA App or Control Panel, use Low Latency Mode On or Ultra, or Reflex in supported games. Set Power Management Mode to Prefer Maximum Performance for the game profile. Keep Shader Cache Size at Driver Default or Unlimited. Enable G-SYNC if the monitor supports it."
            });
        }

        report.Guides.Add(new GuideCard
        {
            Id = "guide-frame-cap",
            Title = "Frame cap and VRR",
            Body = "With G-SYNC or FreeSync on, cap FPS a few frames below the monitor refresh rate. Prefer in-game Reflex on NVIDIA or Anti-Lag on AMD over a raw driver cap when the game supports it."
        });

        report.Guides.Add(new GuideCard
        {
            Id = "guide-cooling",
            Title = "CPU temperature and fan curve",
            Body = "If CPU temperature stays high at idle, clean dust, check the cooler mount, and set a smoother fan curve. Fan Control is a common Windows app for that. RodTune only reports Celsius and does not change fan firmware."
        });

        report.Guides.Add(new GuideCard
        {
            Id = "guide-accel",
            Title = "Discord and Chrome hardware acceleration",
            Body = "If a secondary monitor hitches, turn off hardware acceleration in Discord and Chrome, then restart those apps. This is optional and reversible."
        });

        if (hw.GpuDriverLooksOld)
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-driver",
                Title = "Update the GPU driver from the vendor",
                Body = "Download the latest Game Ready or Adrenalin driver from NVIDIA, AMD, or Intel. Avoid third-party driver packs. Reboot after the install."
            });
        }

        if (hw.IsRyzen)
        {
            var x3d = hw.IsX3D
                ? " This is an X3D chip. Prefer the latest chipset driver, keep EXPO stable, and avoid aggressive Curve Optimizer values until the system is proven stable."
                : " This is a non-X3D Ryzen chip. A mild negative Curve Optimizer offset can help boost, but change one step at a time.";
            var curve = BiosGuide("guide-ryzen", "Ryzen Curve Optimizer tip", "curve", report.BiosVendor);
            curve.Body += x3d;
            report.Guides.Add(curve);
        }
    }

    public static string FormatStamp(string? value)
    {
        if (string.IsNullOrWhiteSpace(value))
        {
            return "none";
        }

        if (!DateTimeOffset.TryParse(value, out var stamp))
        {
            return value.Trim().TrimEnd('.');
        }

        return stamp.ToLocalTime().ToString("MMM d, h:mm tt", System.Globalization.CultureInfo.InvariantCulture);
    }

    private static Finding Good(string id, string title, string detail, string category) => new()
    {
        Id = id,
        Title = title,
        Detail = detail,
        Severity = FindingSeverity.Good,
        Category = category
    };
}
