using System.Diagnostics;
using System.Diagnostics.Eventing.Reader;
using System.Globalization;
using System.Management;
using System.Text.RegularExpressions;
using Microsoft.Win32;
using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Core.Safety;

namespace RodTune.Services.Scanning;

internal static class ExtraScanner
{
    public static void Scan(ScanReport report)
    {
        ScanDriveMedia(report);
        ScanGames(report);
        ScanPcie(report);
        ScanThermals(report);
        ScanNetwork(report);
        ScanOverlays(report);
        ScanUptime(report);
        ScanVrr(report);
        ScanDisplayStability(report);
        ScanTune(report);
        report.PcName = Environment.MachineName;
        report.BiosVendor = BiosCatalog.DetectVendor(report.Hardware.Motherboard, report.Hardware.Motherboard);
    }

    private static void ScanDriveMedia(ScanReport report)
    {
        var map = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        try
        {
            foreach (var partition in Wmi.Query("SELECT DriveLetter, DiskNumber FROM MSFT_Partition", @"root\Microsoft\Windows\Storage"))
            {
                var letter = Wmi.String(partition, "DriveLetter");
                var diskNumber = Wmi.Int(partition, "DiskNumber");
                if (string.IsNullOrWhiteSpace(letter))
                {
                    continue;
                }

                foreach (var disk in Wmi.Query($"SELECT DeviceId, MediaType, BusType FROM MSFT_PhysicalDisk WHERE DeviceId='{diskNumber}'", @"root\Microsoft\Windows\Storage"))
                {
                    var media = Wmi.Int(disk, "MediaType");
                    var bus = Wmi.Int(disk, "BusType");
                    var label = bus == 17 ? "NVMe" : media == 4 ? "SSD" : media == 3 ? "HDD" : "Unknown";
                    map[letter.TrimEnd(':') + ":"] = label;
                }
            }
        }
        catch
        {
            // Storage WMI is optional.
        }

        foreach (var drive in report.Hardware.Drives)
        {
            if (map.TryGetValue(drive.Letter, out var media))
            {
                drive.MediaType = media;
            }
        }
    }

    private static void ScanGames(ScanReport report)
    {
        var found = new Dictionary<string, DetectedGame>(StringComparer.OrdinalIgnoreCase);
        foreach (var library in report.GameLibraries)
        {
            ScanFolderNames(found, library.Path, report);
            if (library.Vendor == "Steam")
            {
                ScanSteamManifests(found, library.Path, report);
            }
        }

        var epicManifests = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData), "Epic", "EpicGamesLauncher", "Data", "Manifests");
        if (Directory.Exists(epicManifests))
        {
            foreach (var file in Directory.EnumerateFiles(epicManifests, "*.item"))
            {
                try
                {
                    var text = File.ReadAllText(file);
                    TryAddGame(found, text, GuessDrive(text), report);
                }
                catch
                {
                    // Skip unreadable manifests.
                }
            }
        }

        report.DetectedGames = found.Values.OrderBy(g => g.Name).ToList();
        report.GameTips = report.DetectedGames.Select(game => new GameTip
        {
            GameId = game.Id,
            GameName = game.Name,
            Tips = [.. GameCatalog.TipsFor(game.Id)]
        }).ToList();
    }

    private static void ScanSteamManifests(Dictionary<string, DetectedGame> found, string steamapps, ScanReport report)
    {
        if (!Directory.Exists(steamapps))
        {
            return;
        }

        foreach (var file in Directory.EnumerateFiles(steamapps, "appmanifest_*.acf"))
        {
            try
            {
                var text = File.ReadAllText(file);
                var name = Regex.Match(text, "\"name\"\\s+\"([^\"]+)\"").Groups[1].Value;
                TryAddGame(found, name, GuessDrive(steamapps), report);
            }
            catch
            {
                // Skip unreadable manifests.
            }
        }
    }

    private static void ScanFolderNames(Dictionary<string, DetectedGame> found, string path, ScanReport report)
    {
        if (!Directory.Exists(path))
        {
            return;
        }

        try
        {
            foreach (var dir in Directory.EnumerateDirectories(path))
            {
                TryAddGame(found, Path.GetFileName(dir), GuessDrive(dir), report);
            }
        }
        catch
        {
            // Skip locked libraries.
        }
    }

    private static void TryAddGame(Dictionary<string, DetectedGame> found, string text, string drive, ScanReport report)
    {
        if (!GameCatalog.TryMatch(text, out var id, out var name) || found.ContainsKey(id))
        {
            return;
        }

        var media = report.Hardware.Drives.FirstOrDefault(d => d.Letter.Equals(drive, StringComparison.OrdinalIgnoreCase))?.MediaType ?? "Unknown";
        found[id] = new DetectedGame
        {
            Id = id,
            Name = name,
            DriveLetter = drive,
            MediaType = media,
            OnHdd = media.Equals("HDD", StringComparison.OrdinalIgnoreCase)
        };
    }

    private static string GuessDrive(string text)
    {
        var match = Regex.Match(text, @"([A-Za-z]):\\");
        return match.Success ? match.Groups[1].Value.ToUpperInvariant() + ":" : "";
    }

    private static void ScanPcie(ScanReport report)
    {
        var output = ProcessRunner.Run("nvidia-smi", "--query-gpu=pcie.link.gen.current,pcie.link.gen.max,pcie.link.width.current,pcie.link.width.max --format=csv,noheader,nounits");
        var parts = output.Split(',', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries);
        if (parts.Length >= 4 &&
            int.TryParse(parts[0], out var gen) &&
            int.TryParse(parts[1], out var genMax) &&
            int.TryParse(parts[2], out var width) &&
            int.TryParse(parts[3], out var widthMax))
        {
            report.Pcie.CurrentGeneration = gen;
            report.Pcie.MaxGeneration = genMax;
            report.Pcie.CurrentWidth = width;
            report.Pcie.MaxWidth = widthMax;
            report.Pcie.BelowMaxLink = width > 0 && widthMax > 0 && width < widthMax;
        }
    }

    private static void ScanThermals(ScanReport report)
    {
        var gpu = ProcessRunner.Run("nvidia-smi", "--query-gpu=temperature.gpu --format=csv,noheader,nounits").Trim().Split('\n')[0].Trim();
        if (double.TryParse(gpu, NumberStyles.Any, CultureInfo.InvariantCulture, out var gpuTemp) && gpuTemp is >= 10 and <= 110)
        {
            report.Thermals.GpuCelsius = gpuTemp;
            report.Thermals.GpuSource = "nvidia-smi";
        }
        else
        {
            var amd = ProcessRunner.Run("amd-smi", "metric --temperature").Trim();
            var match = System.Text.RegularExpressions.Regex.Match(amd, @"([0-9]+(?:\.[0-9]+)?)\s*C", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
            if (match.Success && double.TryParse(match.Groups[1].Value, NumberStyles.Any, CultureInfo.InvariantCulture, out var amdTemp) && amdTemp is >= 10 and <= 110)
            {
                report.Thermals.GpuCelsius = amdTemp;
                report.Thermals.GpuSource = "amd-smi";
            }
        }

        foreach (var zone in Wmi.Query("SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature", @"root\wmi"))
        {
            var raw = Wmi.Int(zone, "CurrentTemperature");
            if (raw <= 0)
            {
                continue;
            }

            var celsius = raw / 10d - 273.15;
            if (celsius is >= 10 and <= 115)
            {
                report.Thermals.CpuCelsius = Math.Round(celsius, 1);
                report.Thermals.CpuSource = "ACPI thermal zone";
                break;
            }
        }
    }

    private static void ScanNetwork(ScanReport report)
    {
        foreach (var adapter in Wmi.Query("SELECT Name, AdapterType, Speed, NetConnectionID, NetEnabled FROM Win32_NetworkAdapter WHERE NetEnabled=True"))
        {
            var name = Wmi.String(adapter, "NetConnectionID") ?? Wmi.String(adapter, "Name") ?? "Adapter";
            var type = Wmi.String(adapter, "AdapterType") ?? "";
            var speed = Wmi.Long(adapter, "Speed");
            var adapterName = Wmi.String(adapter, "Name") ?? name;
            if (adapterName.Contains("Realtek Gaming 2.5GbE", StringComparison.OrdinalIgnoreCase) ||
                name.Contains("Realtek Gaming 2.5GbE", StringComparison.OrdinalIgnoreCase))
            {
                report.Network.RealtekGaming25GbE = true;
            }

            var wireless = type.Contains("Wireless", StringComparison.OrdinalIgnoreCase) ||
                           name.Contains("Wi-Fi", StringComparison.OrdinalIgnoreCase) ||
                           name.Contains("Wireless", StringComparison.OrdinalIgnoreCase);
            report.Network.AdapterName = name;
            report.Network.AdapterType = wireless ? "Wi-Fi" : "Ethernet";
            report.Network.LinkSpeed = speed > 0 ? $"{speed / 1_000_000d:0} Mbps" : "Unknown";
            if (!wireless)
            {
                break;
            }
        }

        foreach (var config in Wmi.Query("SELECT DNSServerSearchOrder FROM Win32_NetworkAdapterConfiguration WHERE IPEnabled=True"))
        {
            try
            {
                if (config["DNSServerSearchOrder"] is string[] servers && servers.Length > 0)
                {
                    report.Network.DnsServers = servers.ToList();
                    break;
                }
            }
            catch
            {
                // DNS is optional.
            }
        }

        report.Network.DnsLabel = ClassifyDns(report.Network.DnsServers);
        ScanEee(report);
    }

    private static string ClassifyDns(List<string> servers)
    {
        if (servers.Count == 0)
        {
            return "Unknown";
        }

        if (servers.Any(s => s is "1.1.1.1" or "1.0.0.1"))
        {
            return "Cloudflare";
        }

        if (servers.Any(s => s is "8.8.8.8" or "8.8.4.4"))
        {
            return "Google";
        }

        if (servers.Any(s => s is "9.9.9.9" or "149.112.112.112"))
        {
            return "Quad9";
        }

        return "ISP or custom";
    }

    private static void ScanEee(ScanReport report)
    {
        var output = ProcessRunner.Run("powershell", "-NoProfile -Command \"Get-NetAdapterAdvancedProperty | Where-Object { $_.DisplayName -match 'Energy|Green|EEE' } | Select-Object Name, DisplayName, DisplayValue | ConvertTo-Csv -NoTypeInformation\"");
        foreach (var line in output.Split('\n').Skip(1))
        {
            var cols = line.Split(',', StringSplitOptions.TrimEntries);
            if (cols.Length < 3)
            {
                continue;
            }

            var value = cols[2].Trim('"');
            if (value.Contains("Enabled", StringComparison.OrdinalIgnoreCase) || value.Contains("On", StringComparison.OrdinalIgnoreCase))
            {
                report.Network.EnergyEfficientEthernetEnabled = true;
                report.Network.EnergyEfficientEthernetAdapter = cols[0].Trim('"');
                break;
            }
        }
    }

    private static void ScanOverlays(ScanReport report)
    {
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        foreach (var process in Process.GetProcesses())
        {
            try
            {
                if (!OverlayCatalog.TryMatch(process.ProcessName, out var name, out var note, out var safe))
                {
                    continue;
                }

                if (!seen.Add(name))
                {
                    continue;
                }

                var visible = false;
                try { visible = process.MainWindowHandle != IntPtr.Zero; } catch { visible = true; }
                var canClose = OverlayClosePolicy.CanClose(process.ProcessName, visible);
                report.Overlays.Add(new OverlayProcess
                {
                    Name = name,
                    ProcessName = process.ProcessName,
                    Note = note,
                    SafeToClose = canClose,
                    CanClose = canClose,
                    GuideOnly = !canClose
                });
            }
            catch
            {
                // Skip processes that exit mid-scan.
            }
            finally
            {
                process.Dispose();
            }
        }
    }

    private static void ScanUptime(ScanReport report)
    {
        report.Uptime.Hours = Math.Round(Environment.TickCount64 / 3_600_000d, 1);
        report.Uptime.NeedsRestart = report.Uptime.Hours >= 72;
    }

    private static void ScanVrr(ScanReport report)
    {
        var value = RegistryReader.GetString(RegistryHive.CurrentUser, @"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings");
        if (string.IsNullOrWhiteSpace(value))
        {
            report.Windows.VrrEnabled = null;
            return;
        }

        report.Windows.VrrEnabled = value.Contains("VRROptimizeEnable=1", StringComparison.OrdinalIgnoreCase);
    }

    private static void ScanTune(ScanReport report)
    {
        var hvci = RegistryReader.GetDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled");
        report.Tune.MemoryIntegrityEnabled = hvci is null ? null : hvci.Value != 0;
        var vbs = RegistryReader.GetDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Control\DeviceGuard", "EnableVirtualizationBasedSecurity");
        report.Tune.VbsEnabled = vbs is null ? null : vbs.Value != 0;

        var aspm = ProcessRunner.Run("powercfg", "/query SCHEME_CURRENT SUB_PCIEXPRESS ASPM");
        report.Tune.PcieAspmEnabled = aspm.Contains("Current AC Power Setting Index: 0x00000001", StringComparison.OrdinalIgnoreCase) ||
                                      aspm.Contains("Current AC Power Setting Index: 0x00000002", StringComparison.OrdinalIgnoreCase);

        var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        report.Tune.D3dCacheBytes = FolderSize.Measure(Path.Combine(local, "D3DSCache"));
        report.Hardware.Caches.UserTempBytes += 0;

        var nic = ProcessRunner.Run("powershell", "-NoProfile -Command \"Get-NetAdapter | Where-Object Status -eq 'Up' | Select-Object -First 1 -ExpandProperty Name\"").Trim();
        report.Tune.NicAdapterName = nic;
        if (!string.IsNullOrWhiteSpace(nic))
        {
            var props = ProcessRunner.Run("powershell", $"-NoProfile -Command \"Get-NetAdapterAdvancedProperty -Name '{nic.Replace("'", "''")}' | Select-Object DisplayName, DisplayValue | ConvertTo-Csv -NoTypeInformation\"");
            foreach (var line in props.Split('\n').Skip(1))
            {
                if (line.Contains("Interrupt Moderation", StringComparison.OrdinalIgnoreCase) && line.Contains("Enabled", StringComparison.OrdinalIgnoreCase))
                {
                    report.Tune.NicInterruptModerationEnabled = true;
                }

                if (line.Contains("Flow Control", StringComparison.OrdinalIgnoreCase) &&
                    (line.Contains("Rx", StringComparison.OrdinalIgnoreCase) || line.Contains("Tx", StringComparison.OrdinalIgnoreCase) || line.Contains("Enabled", StringComparison.OrdinalIgnoreCase)) &&
                    !line.Contains("Disabled", StringComparison.OrdinalIgnoreCase))
                {
                    report.Tune.NicFlowControlEnabled = true;
                }
            }
        }
    }

    private static void ScanDisplayStability(ScanReport report)
    {
        var snapshot = report.DisplayStability;
        try
        {
            const long fourteenDaysMs = 14L * 24 * 60 * 60 * 1000;
            var query = new EventLogQuery("System", PathType.LogName, $"*[System[(EventID=4101 or EventID=41 or EventID=13 or EventID=14 or EventID=153) and TimeCreated[timediff(@SystemTime) <= {fourteenDaysMs}]]]");
            using var reader = new EventLogReader(query);
            DateTime? newestHang = null;
            DateTime? newestPower = null;
            for (var record = reader.ReadEvent(); record is not null; record = reader.ReadEvent())
            {
                using (record)
                {
                    var provider = record.ProviderName ?? "";
                    var id = record.Id;
                    var hang = false;
                    if (id == 4101)
                    {
                        snapshot.TdrCount++;
                        hang = true;
                    }
                    else if (provider.Contains("nvlddmkm", StringComparison.OrdinalIgnoreCase) && id is 13 or 14 or 153)
                    {
                        snapshot.NvidiaDriverErrorCount++;
                        hang = true;
                    }
                    else if (provider.Contains("amdkmdag", StringComparison.OrdinalIgnoreCase) && id is 13 or 14 or 153)
                    {
                        snapshot.AmdDriverErrorCount++;
                        hang = true;
                    }
                    else if (provider.Contains("Kernel-Power", StringComparison.OrdinalIgnoreCase) && id == 41)
                    {
                        snapshot.KernelPowerCount++;
                        if (record.TimeCreated is DateTime powerCreated && (newestPower is null || powerCreated > newestPower))
                        {
                            newestPower = powerCreated;
                        }
                    }

                    if (hang && record.TimeCreated is DateTime created && (newestHang is null || created > newestHang))
                    {
                        newestHang = created;
                    }

                    if ((hang || (provider.Contains("Kernel-Power", StringComparison.OrdinalIgnoreCase) && id == 41)) && snapshot.RecentEvents.Count < 6)
                    {
                        var message = "";
                        try { message = record.FormatDescription() ?? ""; } catch { message = ""; }
                        if (message.Length > 180) message = message[..180];
                        snapshot.RecentEvents.Add(new StabilityEvent
                        {
                            Source = provider,
                            EventId = id,
                            TimeUtc = record.TimeCreated?.ToUniversalTime().ToString("o") ?? "",
                            Excerpt = message,
                            KernelPower = provider.Contains("Kernel-Power", StringComparison.OrdinalIgnoreCase) && id == 41
                        });
                    }
                }
            }

            snapshot.Readable = true;
            snapshot.MostRecentHangUtc = newestHang?.ToUniversalTime().ToString("o");
            snapshot.MostRecentKernelPowerUtc = newestPower?.ToUniversalTime().ToString("o");
            snapshot.MostRecentUtc = snapshot.MostRecentHangUtc ?? snapshot.MostRecentKernelPowerUtc;
        }
        catch
        {
            snapshot.Readable = false;
        }
    }
}
