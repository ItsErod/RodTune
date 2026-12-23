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
        hw.XmpLikelyOff = HardwareRules.IsXmpLikelyOff(hw.RamType, hw.RamConfiguredMhz);
        if (hw.XmpLikelyOff)
        {
            report.Findings.Add(new Finding
            {
                Id = "xmp",
                Title = "RAM is running at a JEDEC speed",
                Detail = $"{hw.RamType} is configured at {hw.RamConfiguredMhz} MHz. That usually means XMP or EXPO is off in BIOS, which costs FPS and 1% lows on Ryzen and Intel systems.",
                Severity = FindingSeverity.ActionNeeded,
                Category = "RAM"
            });
        }
        else if (hw.RamConfiguredMhz > 0)
        {
            report.Findings.Add(Good("ram-ok", "RAM speed", $"{hw.TotalRamGb:0.#} GB {hw.RamType} at {hw.RamConfiguredMhz} MHz across {hw.RamStickCount} stick(s).", "RAM"));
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
                Category = "GPU"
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
            report.Findings.Add(Good("gpu-ok", "GPU", $"{hw.GpuName} with {hw.GpuVramGb:0.#} GB VRAM, driver {hw.GpuDriverVersion}.", "GPU"));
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
                    Title = $"{monitor.Name} is not using its full refresh rate",
                    Detail = $"This display supports {monitor.MaxHz} Hz but Windows is currently set to {monitor.CurrentHz} Hz. A 120 Hz or faster panel stuck at 60 Hz makes every game feel worse, even if FPS is high.",
                    Severity = FindingSeverity.ActionNeeded,
                    Category = "Display"
                });
            }
            else if (monitor.CurrentHz > 0)
            {
                report.Findings.Add(Good($"monitor-ok-{monitor.Name}", monitor.Name, $"Running at {monitor.CurrentHz} Hz (max detected {monitor.MaxHz} Hz).", "Display"));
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
        else if (caches.TotalBytes > 256L * 1024 * 1024)
        {
            report.Findings.Add(new Finding
            {
                Id = "caches-cleanable",
                Title = "Shader caches and Temp folders can be cleaned",
                Detail = $"RodTune found {HardwareRules.FormatBytes(caches.TotalBytes)} in DXCache and Temp folders. Cleaning them is optional and never touches Downloads or Documents.",
                Severity = FindingSeverity.Info,
                Fix = FixKind.CleanCaches,
                RequiresAdmin = caches.WindowsTempBytes > 0,
                Category = "Storage"
            });
        }
        else
        {
            report.Findings.Add(Good("caches-ok", "Shader caches and Temp", $"Combined size is {HardwareRules.FormatBytes(caches.TotalBytes)}.", "Storage"));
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
            app.IsProtected = AntiCheatGuard.IsProtected($"{app.DisplayName} {app.Command} {app.ValueName}");
            if (app.IsProtected)
            {
                app.IsOffender = false;
                continue;
            }

            if (StartupCatalog.TryMatchOffender(app.DisplayName, app.Command, out var label))
            {
                app.IsOffender = true;
                app.DisplayName = string.IsNullOrWhiteSpace(app.DisplayName) ? label : app.DisplayName;
            }
        }

        var offenders = report.StartupApps.Where(a => a.IsOffender && !a.IsProtected).ToList();
        if (offenders.Count > 0)
        {
            var names = string.Join(", ", offenders.Select(o => o.DisplayName).Distinct());
            report.Findings.Add(new Finding
            {
                Id = "startup",
                Title = "Background launchers are set to start with Windows",
                Detail = $"{offenders.Count} common startup app(s) found: {names}. These sit in RAM and can steal CPU time from games. Pick which ones to disable. Anti-cheat services such as Vanguard are never touched.",
                Severity = FindingSeverity.Warning,
                Fix = FixKind.DisableStartupApps,
                Category = "Windows"
            });
        }
        else
        {
            report.Findings.Add(Good("startup-ok", "Startup apps", "No common gaming startup offenders were found.", "Windows"));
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

    private static void AddHardwareGuides(ScanReport report)
    {
        var hw = report.Hardware;
        if (hw.XmpLikelyOff)
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-xmp",
                Title = "Enable XMP or EXPO in BIOS",
                Body = "Restart, enter BIOS (usually Del or F2), find XMP on Intel or EXPO / DOCP on AMD, enable the profile that matches your kit, save, and reboot. RodTune never writes BIOS settings."
            });
        }

        if (hw.ResizableBarDisabled || string.Equals(hw.ResizableBarStatus, "Unknown", StringComparison.OrdinalIgnoreCase))
        {
            report.Guides.Add(new GuideCard
            {
                Id = "guide-rebar",
                Title = "Enable Resizable BAR and Above 4G Decoding",
                Body = "In BIOS, turn on Above 4G Decoding and Resizable BAR (sometimes called Smart Access Memory or Re-Size BAR). Then confirm in the GPU control panel. RodTune does not change firmware."
            });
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
            Id = "guide-overlay",
            Title = "Turn off the NVIDIA App or AMD overlay if stutter remains",
            Body = "Overlays hook every frame. In the NVIDIA App, disable Overlay. In AMD Software, disable the in-game overlay. This is optional and fully reversible."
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
                ? " On X3D chips, keep the latest chipset driver and avoid aggressive undervolts until the system is stable."
                : "";
            report.Guides.Add(new GuideCard
            {
                Id = "guide-ryzen",
                Title = "Ryzen Curve Optimizer tip",
                Body = "If you already enabled EXPO and still see uneven 1% lows, a mild negative Curve Optimizer offset in BIOS can help some Ryzen CPUs hold boost clocks. Change one step at a time and test stability. RodTune never writes these values." + x3d
            });
        }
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
