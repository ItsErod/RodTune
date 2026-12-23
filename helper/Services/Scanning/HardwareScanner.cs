using System.Globalization;
using System.Management;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using Microsoft.Win32;
using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Native;

namespace RodTune.Services.Scanning;

public sealed class HardwareScanner
{
    public ScanReport Scan()
    {
        var report = new ScanReport { ScannedAtUtc = DateTimeOffset.UtcNow };
        ScanCpuAndBoard(report);
        ScanPower(report);
        ScanRam(report);
        ScanGpu(report);
        ScanMonitors(report);
        ScanDrives(report);
        ScanCaches(report);
        ScanWindows(report);
        ScanStartup(report);
        ScanGameLibraries(report);
        ExtraScanner.Scan(report);
        ReportAnalyzer.Apply(report);
        // Added after Apply, because Apply rebuilds the findings list.
        RodTune.Services.Search.WindowsSearchScanner.AddFinding(report);
        ApplyKeptAppsAndFadedHistory(report);
        report.HealthScore = RodTune.Core.Analysis.HealthScorer.Score(report.Findings);
        report.HealthGrade = RodTune.Core.Analysis.HealthScorer.Grade(report.HealthScore);
        var history = new RodTune.Core.Identity.HistoryStore();
        report.StartupKeepIds = RodTune.Core.Safety.StartupManager.DefaultKeepIds(
            report.StartupApps,
            new RodTune.Core.Safety.StartupKeepStore().LoadKeepIds(history.GetOrCreateKey()));
        return report;
    }

    /// <summary>
    /// Startup apps the user leaves enabled count as kept, and overlay or companion apps marked
    /// "I use this, keep it" stop costing points. Crash history that faded to 0 also stops costing points.
    /// </summary>
    private static void ApplyKeptAppsAndFadedHistory(ScanReport report)
    {
        var overlayKeep = new RodTune.Core.Safety.OverlayKeepStore().Load();
        report.OverlayKeepNames = overlayKeep;
        foreach (var overlay in report.Overlays)
        {
            overlay.Kept = overlayKeep.Contains(overlay.ProcessName, StringComparer.OrdinalIgnoreCase) || overlayKeep.Contains(overlay.Name, StringComparer.OrdinalIgnoreCase);
        }

        foreach (var finding in report.Findings)
        {
            if (finding.Id is "startup" or "startup-ok")
            {
                finding.ScoreExempt = true;
            }

            if (finding.Id is "overlays" or "stop-hogs")
            {
                finding.ScoreExempt = report.Overlays.Count > 0 && report.Overlays.All(o => o.Kept);
            }

            if ((finding.Id is "display-stability" or "kernel-power") && finding.ScoreWeight == 0)
            {
                finding.ScoreExempt = true;
            }
        }
    }

    private static void ScanCpuAndBoard(ScanReport report)
    {
        foreach (var cpu in Wmi.Query("SELECT Name, NumberOfCores, NumberOfLogicalProcessors FROM Win32_Processor"))
        {
            report.Hardware.CpuName = Wmi.String(cpu, "Name") ?? report.Hardware.CpuName;
            report.Hardware.CpuCores = Wmi.Int(cpu, "NumberOfCores");
            report.Hardware.CpuThreads = Wmi.Int(cpu, "NumberOfLogicalProcessors");
            break;
        }

        report.Hardware.IsRyzen = report.Hardware.CpuName.Contains("Ryzen", StringComparison.OrdinalIgnoreCase);
        report.Hardware.IsX3D = report.Hardware.CpuName.Contains("X3D", StringComparison.OrdinalIgnoreCase);

        foreach (var board in Wmi.Query("SELECT Manufacturer, Product FROM Win32_BaseBoard"))
        {
            var maker = Wmi.String(board, "Manufacturer");
            var product = Wmi.String(board, "Product");
            report.Hardware.Motherboard = string.Join(" ", new[] { maker, product }.Where(s => !string.IsNullOrWhiteSpace(s)));
            break;
        }

        foreach (var bios in Wmi.Query("SELECT SMBIOSBIOSVersion, ReleaseDate FROM Win32_BIOS"))
        {
            report.Hardware.BiosVersion = Wmi.String(bios, "SMBIOSBIOSVersion") ?? "Unknown";
            var date = Wmi.CimDate(Wmi.String(bios, "ReleaseDate"));
            report.Hardware.BiosDate = date?.ToString("yyyy-MM-dd") ?? "Unknown";
            break;
        }

        report.Hardware.IsDesktop = !HasBattery();
    }

    private static bool HasBattery()
    {
        return Wmi.Query("SELECT DeviceID FROM Win32_Battery").Count > 0;
    }

    private static void ScanPower(ScanReport report)
    {
        var output = ProcessRunner.Run("powercfg", "/getactivescheme");
        var match = Regex.Match(output, @"([0-9a-fA-F-]{36})\s+\((.+)\)");
        if (match.Success)
        {
            report.Hardware.PowerPlanGuid = match.Groups[1].Value;
            report.Hardware.PowerPlanName = match.Groups[2].Value.Trim();
        }
        else
        {
            report.Hardware.PowerPlanName = "Unknown";
        }
    }

    private static void ScanRam(ScanReport report)
    {
        long total = 0;
        foreach (var system in Wmi.Query("SELECT TotalPhysicalMemory FROM Win32_ComputerSystem"))
        {
            total = Wmi.Long(system, "TotalPhysicalMemory");
            break;
        }

        var sticks = Wmi.Query("SELECT Capacity, Speed, ConfiguredClockSpeed, DeviceLocator, SMBIOSMemoryType, PartNumber FROM Win32_PhysicalMemory");
        var layout = new List<string>();
        var readings = new List<RamStickInfo>();
        foreach (var stick in sticks)
        {
            var capacity = Wmi.Long(stick, "Capacity");
            // ConfiguredClockSpeed is the running data rate in MT/s. Do not fall back to Speed,
            // which is the module rating, because that would hide XMP or EXPO being off.
            readings.Add(new RamStickInfo
            {
                ConfiguredMts = Wmi.Int(stick, "ConfiguredClockSpeed"),
                RatedMts = Wmi.Int(stick, "Speed"),
                SmbiosMemoryType = Wmi.Int(stick, "SMBIOSMemoryType"),
                PartNumber = Wmi.String(stick, "PartNumber") ?? ""
            });
            var locator = Wmi.String(stick, "DeviceLocator") ?? "DIMM";
            layout.Add($"{locator} {capacity / (1024d * 1024d * 1024d):0.#} GB");
        }

        var summary = MemorySpeed.Summarize(readings);
        report.Hardware.TotalRamGb = total > 0
            ? total / (1024d * 1024d * 1024d)
            : sticks.Sum(s => Wmi.Long(s, "Capacity")) / (1024d * 1024d * 1024d);
        report.Hardware.RamStickCount = sticks.Count;
        report.Hardware.RamLayout = layout.Count == 0 ? "Unknown" : string.Join(", ", layout);
        report.Hardware.RamConfiguredMhz = summary.ConfiguredMts;
        report.Hardware.RamConfiguredMts = summary.ConfiguredMts;
        report.Hardware.RamClockMhz = MemorySpeed.ClockMhz(summary.ConfiguredMts);
        report.Hardware.RamRatedMts = summary.RatedMts;
        report.Hardware.RamType = summary.RamType;
        report.Hardware.XmpState = summary.Xmp.ToString();
        report.Hardware.XmpLikelyOff = summary.Xmp == XmpState.Off;
        report.Hardware.RamSpeedDisplay = summary.Display;
    }

    private static void ScanGpu(ScanReport report)
    {
        var adapters = DxgiProbe.EnumerateAdapters();
        var discrete = adapters
            .OrderByDescending(a => a.DedicatedVideoMemory)
            .FirstOrDefault();

        if (discrete is not null)
        {
            report.Hardware.GpuName = discrete.Description;
            report.Hardware.GpuVramMib = (int)Math.Round(discrete.DedicatedVideoMemory / (1024d * 1024d));
            report.Hardware.GpuVramGb = HardwareRules.RoundVramGb(discrete.DedicatedVideoMemory / (1024d * 1024d * 1024d));
        }

        foreach (var gpu in Wmi.Query("SELECT Name, AdapterRAM, DriverVersion, DriverDate FROM Win32_VideoController"))
        {
            var name = Wmi.String(gpu, "Name") ?? "";
            if (name.Contains("Microsoft Basic", StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            if (DisplayProbe.LooksLikeIntegratedGpu(name))
            {
                report.Hardware.HasIntegratedGpu = true;
            }
            else
            {
                report.Hardware.HasDiscreteGpu = true;
            }

            if (string.IsNullOrWhiteSpace(report.Hardware.GpuName) || report.Hardware.GpuName == "Unknown GPU")
            {
                report.Hardware.GpuName = name;
            }

            if (report.Hardware.GpuVramGb < 0.5)
            {
                var ram = ReadGpuMemoryFromRegistry();
                if (ram <= 0)
                {
                    ram = Wmi.Long(gpu, "AdapterRAM");
                }

                if (ram > 0)
                {
                    report.Hardware.GpuVramMib = (int)Math.Round(ram / (1024d * 1024d));
                    report.Hardware.GpuVramGb = HardwareRules.RoundVramGb(ram / (1024d * 1024d * 1024d));
                }
            }

            report.Hardware.GpuDriverVersion = Wmi.String(gpu, "DriverVersion") ?? "Unknown";
            report.Hardware.GpuVendor = name.Contains("NVIDIA", StringComparison.OrdinalIgnoreCase) ? "NVIDIA"
                : name.Contains("AMD", StringComparison.OrdinalIgnoreCase) || name.Contains("Radeon", StringComparison.OrdinalIgnoreCase) ? "AMD"
                : name.Contains("Intel", StringComparison.OrdinalIgnoreCase) ? "Intel"
                : "Unknown";
            report.Hardware.GpuDriverDisplay = ReadFriendlyDriverVersion(report.Hardware.GpuVendor, report.Hardware.GpuDriverVersion);
            var driverDate = Wmi.CimDate(Wmi.String(gpu, "DriverDate"));
            report.Hardware.GpuDriverDate = driverDate?.ToString("yyyy-MM-dd") ?? "Unknown";
            report.Hardware.GpuDriverLooksOld = HardwareRules.DriverLooksOld(driverDate, DateTime.UtcNow);
            break;
        }

        DetectResizableBar(report);
    }

    private static string ReadFriendlyDriverVersion(string vendor, string wmiVersion)
    {
        if (vendor == "AMD")
        {
            var release = RegistryReader.GetString(RegistryHive.LocalMachine, @"SOFTWARE\AMD\CN", "ReleaseVersion")
                          ?? RegistryReader.GetString(RegistryHive.LocalMachine, @"SOFTWARE\AMD\CN", "RadeonSoftwareVersion");
            if (!string.IsNullOrWhiteSpace(release))
            {
                return release;
            }
        }

        if (vendor == "NVIDIA")
        {
            var parts = wmiVersion.Split('.');
            if (parts.Length == 4 && parts[2].Length >= 1 && parts[3].Length >= 2)
            {
                var combined = parts[2] + parts[3];
                if (combined.Length >= 5)
                {
                    return combined[^5..].Insert(3, ".");
                }
            }
        }

        return wmiVersion;
    }

    private static long ReadGpuMemoryFromRegistry()
    {
        const string classPath = @"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        foreach (var sub in RegistryReader.GetSubKeyNames(RegistryHive.LocalMachine, classPath))
        {
            if (!int.TryParse(sub, out _))
            {
                continue;
            }

            var value = RegistryReader.GetValue(RegistryHive.LocalMachine, $@"{classPath}\{sub}", "HardwareInformation.qwMemorySize");
            if (value is long l && l > 0)
            {
                return l;
            }

            if (value is byte[] bytes && bytes.Length >= 8)
            {
                return BitConverter.ToInt64(bytes, 0);
            }
        }

        return 0;
    }

    private static void DetectResizableBar(ScanReport report)
    {
        var smi = ProcessRunner.Run("nvidia-smi", "-q");
        if (!string.IsNullOrWhiteSpace(smi))
        {
            var match = Regex.Match(smi, @"Resizable BAR\s*:\s*(\w+)", RegexOptions.IgnoreCase);
            if (match.Success)
            {
                var enabled = match.Groups[1].Value.StartsWith("Y", StringComparison.OrdinalIgnoreCase) ||
                              match.Groups[1].Value.Equals("Enabled", StringComparison.OrdinalIgnoreCase);
                report.Hardware.ResizableBarStatus = enabled ? "Enabled" : "Disabled";
                report.Hardware.ResizableBarDisabled = !enabled;
                return;
            }

            var bar1Mib = HardwareRules.ParseBar1TotalMib(smi);
            var classified = bar1Mib is null ? null : HardwareRules.ClassifyReBarFromBar1Mib(bar1Mib.Value, report.Hardware.GpuVramMib);
            if (classified is not null)
            {
                report.Hardware.ResizableBarStatus = classified.Value ? "Enabled" : "Disabled";
                report.Hardware.ResizableBarDisabled = !classified.Value;
                return;
            }
        }

        const string classPath = @"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        foreach (var sub in RegistryReader.GetSubKeyNames(RegistryHive.LocalMachine, classPath))
        {
            var path = $@"{classPath}\{sub}";
            foreach (var name in new[] { "RMEnableReBAR", "KMD_EnableReBar", "EnableResizableBar" })
            {
                var value = RegistryReader.GetDword(RegistryHive.LocalMachine, path, name);
                if (value is null)
                {
                    continue;
                }

                var enabled = value.Value != 0;
                report.Hardware.ResizableBarStatus = enabled ? "Enabled" : "Disabled";
                report.Hardware.ResizableBarDisabled = !enabled;
                return;
            }
        }

        report.Hardware.ResizableBarStatus = "Unknown";
        report.Hardware.ResizableBarDisabled = false;
    }

    private static void ScanMonitors(ScanReport report)
    {
        report.Hardware.Monitors = DisplayProbe.Scan();
        foreach (var monitor in report.Hardware.Monitors)
        {
            monitor.ConnectedToIntegratedGpu = monitor.ConnectedToIntegratedGpu && report.Hardware.HasDiscreteGpu;
        }
    }

    private static int MarshalSize<T>() => System.Runtime.InteropServices.Marshal.SizeOf<T>();

    private static void ScanDrives(ScanReport report)
    {
        var system = Path.GetPathRoot(Environment.SystemDirectory) ?? "C:\\";
        foreach (var drive in DriveInfo.GetDrives())
        {
            try
            {
                if (!drive.IsReady || drive.DriveType != DriveType.Fixed)
                {
                    continue;
                }

                var total = drive.TotalSize / (1024d * 1024d * 1024d);
                var free = drive.AvailableFreeSpace / (1024d * 1024d * 1024d);
                var percent = drive.TotalSize == 0 ? 0 : drive.AvailableFreeSpace * 100d / drive.TotalSize;
                report.Hardware.Drives.Add(new DriveInfoSnapshot
                {
                    Letter = drive.Name.TrimEnd('\\'),
                    Label = string.IsNullOrWhiteSpace(drive.VolumeLabel) ? "Local Disk" : drive.VolumeLabel,
                    Kind = drive.DriveFormat,
                    TotalGb = total,
                    FreeGb = free,
                    FreePercent = percent,
                    IsSystemDrive = drive.Name.StartsWith(system, StringComparison.OrdinalIgnoreCase)
                });
            }
            catch
            {
                // Skip drives that disappear mid-scan.
            }
        }
    }

    private static void ScanCaches(ScanReport report)
    {
        var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        var nvidia = FolderSize.FirstExisting(
            Path.Combine(local, "NVIDIA", "DXCache"),
            Path.Combine(local, "NVIDIA", "GLCache"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData), "NVIDIA Corporation", "NV_Cache"));
        var amd = FolderSize.FirstExisting(
            Path.Combine(local, "AMD", "DxCache"),
            Path.Combine(local, "AMD", "DxcCache"),
            Path.Combine(local, "AMD", "GLCache"));

        report.Hardware.Caches.NvidiaDxCacheBytes = FolderSize.Measure(Path.Combine(local, "NVIDIA", "DXCache"))
            + FolderSize.Measure(Path.Combine(local, "NVIDIA", "GLCache"));
        report.Hardware.Caches.AmdDxCacheBytes = FolderSize.Measure(Path.Combine(local, "AMD", "DxCache"))
            + FolderSize.Measure(Path.Combine(local, "AMD", "DxcCache"));
        report.Hardware.Caches.UserTempBytes = FolderSize.Measure(Path.GetTempPath());
        report.Hardware.Caches.WindowsTempBytes = FolderSize.Measure(@"C:\Windows\Temp");
        _ = nvidia;
        _ = amd;
    }

    private static void ScanWindows(ScanReport report)
    {
        var gameMode = RegistryReader.GetDword(RegistryHive.CurrentUser, @"Software\Microsoft\GameBar", "AutoGameModeEnabled")
                       ?? RegistryReader.GetDword(RegistryHive.CurrentUser, @"Software\Microsoft\GameBar", "AllowAutoGameMode");
        report.Windows.GameModeEnabled = gameMode is null ? true : gameMode.Value != 0;

        var hags = RegistryReader.GetDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode");
        report.Windows.HagsEnabled = hags is null ? null : hags.Value == 2;

        var dvr = RegistryReader.GetDword(RegistryHive.CurrentUser, @"System\GameConfigStore", "GameDVR_Enabled");
        var capture = RegistryReader.GetDword(RegistryHive.CurrentUser, @"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled");
        report.Windows.GameDvrEnabled = (dvr ?? 0) != 0 || (capture ?? 0) != 0;

        var mouseSpeed = RegistryReader.GetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseSpeed");
        var accel = mouseSpeed is not null && mouseSpeed != "0";
        var mouse = new int[3];
        if (NativeMethods.SystemParametersInfo(NativeMethods.SpiGetMouse, 0, mouse, 0))
        {
            accel = mouse[2] != 0;
        }

        report.Windows.MouseAccelerationEnabled = accel;
        ReadDefenderExclusions(report);
    }

    private static void ReadDefenderExclusions(ScanReport report)
    {
        const string path = @"SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths";
        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64);
            using var key = baseKey.OpenSubKey(path);
            if (key is null)
            {
                report.Windows.DefenderExclusionsReadable = false;
                return;
            }

            report.Windows.DefenderExclusionsReadable = true;
            report.Windows.DefenderExclusions = key.GetValueNames().Where(n => !string.IsNullOrWhiteSpace(n)).ToList();
        }
        catch
        {
            report.Windows.DefenderExclusionsReadable = false;
        }
    }

    private static void ScanStartup(ScanReport report)
    {
        report.StartupApps = [.. new RodTune.Services.Startup.WindowsStartupBackend().List()];
    }

    private static void ScanGameLibraries(ScanReport report)
    {
        var found = new List<GameLibrary>();
        AddSteamLibraries(found);
        AddIfExists(found, "Epic Games", @"C:\Program Files\Epic Games");
        AddIfExists(found, "Epic Games", @"C:\Program Files (x86)\Epic Games");
        AddIfExists(found, "Riot Games", @"C:\Riot Games");
        AddIfExists(found, "Battlestate Games", @"C:\Battlestate Games");
        AddIfExists(found, "Battlestate Games", @"C:\Program Files\Battlestate Games");
        AddIfExists(found, "Battle.net", @"C:\Program Files (x86)\Battle.net");
        AddIfExists(found, "Battle.net", @"C:\Program Files\Battle.net");
        AddIfExists(found, "EA", @"C:\Program Files\EA Games");
        AddIfExists(found, "EA", @"C:\Program Files\Electronic Arts");
        AddIfExists(found, "Ubisoft", @"C:\Program Files (x86)\Ubisoft");
        AddIfExists(found, "Ubisoft", @"C:\Program Files\Ubisoft");
        AddIfExists(found, "Xbox", @"C:\XboxGames");

        foreach (var drive in DriveInfo.GetDrives().Where(d => d.IsReady && d.DriveType == DriveType.Fixed))
        {
            AddIfExists(found, "Steam", Path.Combine(drive.Name, "SteamLibrary", "steamapps"));
            AddIfExists(found, "Epic Games", Path.Combine(drive.Name, "Epic Games"));
            AddIfExists(found, "Riot Games", Path.Combine(drive.Name, "Riot Games"));
            AddIfExists(found, "Xbox", Path.Combine(drive.Name, "XboxGames"));
        }

        foreach (var lib in found)
        {
            lib.ExcludedFromDefender = report.Windows.DefenderExclusions.Any(ex =>
                PathsOverlap(ex, lib.Path));
        }

        report.GameLibraries = found
            .GroupBy(l => l.Path, StringComparer.OrdinalIgnoreCase)
            .Select(g => g.First())
            .ToList();
    }

    private static void AddSteamLibraries(List<GameLibrary> found)
    {
        var steamPath = RegistryReader.GetString(RegistryHive.CurrentUser, @"Software\Valve\Steam", "SteamPath");
        if (string.IsNullOrWhiteSpace(steamPath))
        {
            steamPath = @"C:\Program Files (x86)\Steam";
        }

        steamPath = steamPath.Replace('/', '\\');
        AddIfExists(found, "Steam", Path.Combine(steamPath, "steamapps"));

        var vdf = Path.Combine(steamPath, "steamapps", "libraryfolders.vdf");
        if (!File.Exists(vdf))
        {
            return;
        }

        try
        {
            var text = File.ReadAllText(vdf);
            foreach (Match match in Regex.Matches(text, "\"path\"\\s+\"([^\"]+)\""))
            {
                var lib = match.Groups[1].Value.Replace(@"\\", @"\");
                AddIfExists(found, "Steam", Path.Combine(lib, "steamapps"));
            }
        }
        catch
        {
            // Steam library file is optional.
        }
    }

    private static void AddIfExists(List<GameLibrary> found, string vendor, string path)
    {
        if (Directory.Exists(path))
        {
            found.Add(new GameLibrary { Vendor = vendor, Path = path });
        }
    }

    private static bool PathsOverlap(string exclusion, string library)
    {
        try
        {
            var a = Path.GetFullPath(exclusion).TrimEnd('\\') + "\\";
            var b = Path.GetFullPath(library).TrimEnd('\\') + "\\";
            return a.StartsWith(b, StringComparison.OrdinalIgnoreCase) ||
                   b.StartsWith(a, StringComparison.OrdinalIgnoreCase);
        }
        catch
        {
            return exclusion.Contains(library, StringComparison.OrdinalIgnoreCase) ||
                   library.Contains(exclusion, StringComparison.OrdinalIgnoreCase);
        }
    }
}
