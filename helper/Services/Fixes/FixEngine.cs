using System.Runtime.InteropServices;
using Microsoft.Win32;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Native;
using RodTune.Services.Backup;
using RodTune.Services.Scanning;

namespace RodTune.Services.Fixes;

public sealed class FixEngine
{
    private readonly BackupStore _backups = new();

    public static bool NeedsAdmin(FixKind kind) => kind is
        FixKind.EnableHags or
        FixKind.AddDefenderExclusions or
        FixKind.CleanCaches or
        FixKind.DisableEthernetPowerSaving or
        FixKind.DisablePcieAspm or
        FixKind.DisableNicInterruptModeration or
        FixKind.DisableNicFlowControl or
        FixKind.RaiseTdrDelay or
        FixKind.DisableFastStartup or
        FixKind.RepairWindowsSearch or
        FixKind.RebuildSearchIndex;

    public FixResult Apply(FixKind kind, ScanReport report, IReadOnlyList<StartupApp>? selectedStartup = null, bool createRestorePoint = false)
    {
        if (kind == FixKind.None)
        {
            return new FixResult { Success = false, Message = "No automatic fix is available for this item." };
        }

        if (NeedsAdmin(kind) && !Elevation.IsAdministrator())
        {
            return new FixResult { Success = false, Message = "This fix needs administrator rights." };
        }

        if (createRestorePoint && Elevation.IsAdministrator())
        {
            TryCreateRestorePoint();
        }

        return kind switch
        {
            FixKind.EnableHighPerformancePowerPlan => EnableHighPerformance(),
            FixKind.EnableGameMode => EnableGameMode(),
            FixKind.EnableHags => EnableHags(),
            FixKind.DisableGameDvr => DisableGameDvr(),
            FixKind.DisableMouseAcceleration => DisableMouseAcceleration(),
            FixKind.CleanCaches => CleanCaches(report),
            FixKind.AddDefenderExclusions => AddDefenderExclusions(report),
            FixKind.DisableStartupApps => DisableStartup(selectedStartup ?? []),
            FixKind.SetMonitorMaxHz => SetMonitorMaxHz(report),
            FixKind.DisableEthernetPowerSaving => DisableEthernetPowerSaving(report),
            FixKind.DisablePcieAspm => DisablePcieAspm(),
            FixKind.DisableNicInterruptModeration => DisableNicProperty(report, "Interrupt Moderation", "disable-nic-im"),
            FixKind.DisableNicFlowControl => DisableNicProperty(report, "Flow Control", "disable-nic-flow"),
            FixKind.StopBackgroundHogs => StopBackgroundHogs(report),
            FixKind.RaiseTdrDelay => RaiseTdrDelay(),
            FixKind.DisableFastStartup => DisableFastStartup(),
            FixKind.RepairWindowsSearch => WindowsSearchRepair.Repair(_backups),
            FixKind.RebuildSearchIndex => WindowsSearchRepair.RebuildIndex(),
            _ => new FixResult { Success = false, Message = "Unknown fix." }
        };
    }

    public FixResult UndoLatest()
    {
        var latest = _backups.Latest();
        if (latest is null)
        {
            return new FixResult { Success = false, Message = "No RodTune backup was found." };
        }

        return Restore(latest);
    }

    public FixResult Restore(BackupRecord record)
    {
        if (record.RequiresAdmin && !Elevation.IsAdministrator())
        {
            return new FixResult { Success = false, Message = "Restoring this backup needs administrator rights." };
        }

        if (record.Irreversible)
        {
            return new FixResult
            {
                Success = false,
                Message = "Cache cleaning cannot be undone. Deleted Temp and shader cache files are already gone. Games rebuild shader caches on the next launch."
            };
        }

        try
        {
            foreach (var entry in record.Registry)
            {
                RegistryWriter.Restore(entry);
            }

            if (record.Service is not null)
            {
                WindowsSearchRepair.RestoreService(record.Service);
            }

            if (record.Startup.Count > 0)
            {
                var snapshot = new StartupSnapshot
                {
                    Entries = record.Startup.Select(start => new StartupSnapshotEntry
                    {
                        Id = start.Name,
                        DisplayName = start.Name,
                        Kind = string.IsNullOrWhiteSpace(start.Kind) ? "Run" : start.Kind,
                        Hive = start.Hive,
                        ApprovedPath = start.ApprovedPath,
                        ApprovedName = string.IsNullOrWhiteSpace(start.ApprovedName) ? start.Name : start.ApprovedName,
                        PreviousApprovedBase64 = start.PreviousApprovedBase64,
                        WasEnabled = start.WasEnabled,
                        TaskName = start.TaskName,
                        StorePackage = start.StorePackage,
                        StoreTask = start.StoreTask,
                        PreviousStoreState = start.PreviousStoreState
                    }).ToList()
                };

                if (record.Startup.Any(start => !string.IsNullOrWhiteSpace(start.ApprovedPath) || start.Kind is "Task" or "Store" or "StartupFolder" or "Run32"))
                {
                    new RodTune.Services.Startup.WindowsStartupBackend().Restore(snapshot);
                }
                else
                {
                    foreach (var start in record.Startup)
                    {
                        var hive = start.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase)
                            ? RegistryHive.LocalMachine
                            : RegistryHive.CurrentUser;
                        RegistryWriter.SetString(hive, start.Path, start.Name, start.Command);
                    }
                }
            }

            if (!string.IsNullOrWhiteSpace(record.PreviousPowerPlanGuid))
            {
                ProcessRunner.Run("powercfg", $"/setactive {record.PreviousPowerPlanGuid}");
            }

            foreach (var path in record.DefenderExclusionsAdded)
            {
                ProcessRunner.Run("powershell", $"-NoProfile -Command \"Remove-MpPreference -ExclusionPath '{EscapePs(path)}'\"");
            }

            foreach (var mode in record.DisplayModes)
            {
                RestoreDisplayMode(mode);
            }

            foreach (var nic in record.NicProperties)
            {
                ProcessRunner.Run("powershell", $"-NoProfile -Command \"Set-NetAdapterAdvancedProperty -Name '{EscapePs(nic.AdapterName)}' -DisplayName '{EscapePs(nic.DisplayName)}' -DisplayValue '{EscapePs(nic.DisplayValue)}'\"");
            }

            ApplyMouseFromRegistry();
            return new FixResult { Success = true, Message = $"Restored backup from {record.TimestampUtc.LocalDateTime:g}.", BackupId = record.Id };
        }
        catch (Exception ex)
        {
            return new FixResult { Success = false, Message = "Undo failed: " + ex.Message };
        }
    }

    private FixResult EnableHighPerformance()
    {
        var backup = NewBackup("enable-high-performance", "Enable High Performance power plan", requiresAdmin: false);
        backup.PreviousPowerPlanGuid = ReadActivePowerPlanGuid();
        _backups.Save(backup);

        ProcessRunner.Run("powercfg", "/setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c");
        var current = ReadActivePowerPlanGuid();
        if (!string.Equals(current, "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", StringComparison.OrdinalIgnoreCase))
        {
            ProcessRunner.Run("powercfg", "-duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61");
            ProcessRunner.Run("powercfg", "/setactive e9a42b02-d5df-448d-aa00-03f14749eb61");
        }

        return Ok(backup, "Power plan set to High Performance (or Ultimate Performance if High Performance was unavailable).");
    }

    private FixResult EnableGameMode()
    {
        var backup = NewBackup("enable-game-mode", "Enable Windows Game Mode", requiresAdmin: false);
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Software\Microsoft\GameBar", "AutoGameModeEnabled"));
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Software\Microsoft\GameBar", "AllowAutoGameMode"));
        _backups.Save(backup);
        RegistryWriter.SetDword(RegistryHive.CurrentUser, @"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
        RegistryWriter.SetDword(RegistryHive.CurrentUser, @"Software\Microsoft\GameBar", "AllowAutoGameMode", 1);
        return Ok(backup, "Windows Game Mode is on.");
    }

    private FixResult RaiseTdrDelay()
    {
        const string path = @"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
        var backup = NewBackup("raise-tdr", "Raise TDR timeout to 8 seconds", requiresAdmin: true);
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.LocalMachine, "HKLM", path, "TdrDelay"));
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.LocalMachine, "HKLM", path, "TdrDdiDelay"));
        _backups.Save(backup);
        RegistryWriter.SetDword(RegistryHive.LocalMachine, path, "TdrDelay", 8);
        RegistryWriter.SetDword(RegistryHive.LocalMachine, path, "TdrDdiDelay", 8);
        return new FixResult { Success = true, Message = "TDR timeout set to 8 seconds. Restart Windows for the change to take effect.", BackupId = backup.Id, RequiresReboot = true };
    }

    private FixResult DisableFastStartup()
    {
        const string path = @"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
        var backup = NewBackup("disable-fast-startup", "Turn off Fast Startup", requiresAdmin: true);
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.LocalMachine, "HKLM", path, "HiberbootEnabled"));
        _backups.Save(backup);
        RegistryWriter.SetDword(RegistryHive.LocalMachine, path, "HiberbootEnabled", 0);
        return Ok(backup, "Fast Startup is off. The next Restart or Shut Down will fully reset the kernel.");
    }

    private FixResult EnableHags()
    {
        var backup = NewBackup("enable-hags", "Enable Hardware-Accelerated GPU Scheduling", requiresAdmin: true);
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.LocalMachine, "HKLM", @"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode"));
        _backups.Save(backup);
        RegistryWriter.SetDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2);
        return new FixResult
        {
            Success = true,
            BackupId = backup.Id,
            RequiresReboot = true,
            Message = "HAGS is enabled. Restart Windows for the change to take effect."
        };
    }

    private FixResult DisableGameDvr()
    {
        var backup = NewBackup("disable-game-dvr", "Disable Xbox Game DVR background capture", requiresAdmin: false);
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"System\GameConfigStore", "GameDVR_Enabled"));
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"));
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Software\Microsoft\Windows\CurrentVersion\GameDVR", "HistoricalCaptureEnabled"));
        _backups.Save(backup);
        RegistryWriter.SetDword(RegistryHive.CurrentUser, @"System\GameConfigStore", "GameDVR_Enabled", 0);
        RegistryWriter.SetDword(RegistryHive.CurrentUser, @"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0);
        RegistryWriter.SetDword(RegistryHive.CurrentUser, @"Software\Microsoft\Windows\CurrentVersion\GameDVR", "HistoricalCaptureEnabled", 0);
        return Ok(backup, "Xbox Game DVR background recording is off.");
    }

    private FixResult DisableMouseAcceleration()
    {
        var backup = NewBackup("disable-mouse-accel", "Disable Enhance Pointer Precision", requiresAdmin: false);
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Control Panel\Mouse", "MouseSpeed"));
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Control Panel\Mouse", "MouseThreshold1"));
        backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", @"Control Panel\Mouse", "MouseThreshold2"));
        _backups.Save(backup);
        RegistryWriter.SetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseSpeed", "0");
        RegistryWriter.SetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseThreshold1", "0");
        RegistryWriter.SetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseThreshold2", "0");
        var mouse = new[] { 0, 0, 0 };
        NativeMethods.SystemParametersInfo(NativeMethods.SpiSetMouse, 0, mouse, NativeMethods.SpifUpdateIniFile | NativeMethods.SpifSendChange);
        return Ok(backup, "Mouse acceleration is off.");
    }

    private FixResult CleanCaches(ScanReport report)
    {
        var backup = NewBackup("clean-caches", "Clean shader caches and Temp folders", requiresAdmin: true);
        backup.Irreversible = true;
        backup.Notes.Add("Deleted cache files cannot be restored. Games rebuild shader caches later.");
        _backups.Save(backup);

        var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        var targets = new[]
        {
            Path.Combine(local, "NVIDIA", "DXCache"),
            Path.Combine(local, "NVIDIA", "GLCache"),
            Path.Combine(local, "AMD", "DxCache"),
            Path.Combine(local, "AMD", "DxcCache"),
            Path.Combine(local, "D3DSCache"),
            Path.GetTempPath(),
            @"C:\Windows\Temp"
        };

        long freed = 0;
        foreach (var target in targets)
        {
            if (IsForbiddenCleanPath(target))
            {
                continue;
            }

            freed += CleanDirectoryContents(target);
        }

        _ = report;
        return Ok(backup, $"Cleaned NVIDIA DXCache, AMD DxCache, D3DSCache, and Temp folders. Reclaimed {Core.Analysis.HardwareRules.FormatBytes(freed)}. Downloads and Documents were not touched.");
    }

    private FixResult AddDefenderExclusions(ScanReport report)
    {
        var missing = report.GameLibraries.Where(l => !l.ExcludedFromDefender).ToList();
        if (missing.Count == 0 && report.Windows.DefenderExclusionsReadable)
        {
            return new FixResult { Success = true, Message = "Detected game libraries are already excluded." };
        }

        var backup = NewBackup("add-defender-exclusions", "Add Defender exclusions for game libraries", requiresAdmin: true);
        _backups.Save(backup);

        foreach (var lib in report.GameLibraries)
        {
            if (lib.ExcludedFromDefender)
            {
                continue;
            }

            ProcessRunner.Run("powershell", $"-NoProfile -Command \"Add-MpPreference -ExclusionPath '{EscapePs(lib.Path)}'\"");
            backup.DefenderExclusionsAdded.Add(lib.Path);
        }

        _backups.Save(backup);
        return Ok(backup, $"Added Defender exclusions for {backup.DefenderExclusionsAdded.Count} game library folder(s). Defender stays on.");
    }

    private FixResult DisableStartup(IReadOnlyList<StartupApp> selected)
    {
        var backend = new RodTune.Services.Startup.WindowsStartupBackend();
        var apps = backend.List();
        var disableIds = selected.Where(s => s.Selected).Select(s => s.Id).ToHashSet(StringComparer.OrdinalIgnoreCase);
        var keepIds = apps.Where(app => app.Locked || !disableIds.Contains(app.Id)).Select(app => app.Id).ToList();
        var applied = RodTune.Core.Safety.StartupManager.Apply(backend, keepIds, Elevation.IsAdministrator());
        if (!applied.Success)
        {
            return new FixResult { Success = false, Message = applied.Message };
        }

        var snapshot = new RodTune.Core.Safety.StartupKeepStore().LoadSnapshot() ?? backend.Capture();
        var backup = NewBackup("disable-startup", "Disable selected startup apps", apps.Any(app => disableIds.Contains(app.Id) && app.RequiresAdmin));
        foreach (var entry in snapshot.Entries.Where(entry => disableIds.Contains(entry.Id) || applied.DisabledNames.Contains(entry.DisplayName)))
        {
            backup.Startup.Add(new StartupBackupEntry
            {
                Hive = entry.Hive,
                Path = entry.ApprovedPath,
                Name = entry.Id,
                Kind = entry.Kind,
                ApprovedPath = entry.ApprovedPath,
                ApprovedName = entry.ApprovedName,
                PreviousApprovedBase64 = entry.PreviousApprovedBase64,
                WasEnabled = entry.WasEnabled,
                TaskName = entry.TaskName,
                StorePackage = entry.StorePackage,
                StoreTask = entry.StoreTask,
                PreviousStoreState = entry.PreviousStoreState
            });
        }

        _backups.Save(backup);
        return Ok(backup, applied.Message + " Undo restores the StartupApproved flags.");
    }

    private FixResult SetMonitorMaxHz(ScanReport report)
    {
        var stuck = report.Hardware.Monitors.Where(m => m.StuckBelowMax && !string.IsNullOrWhiteSpace(m.DeviceName)).ToList();
        if (stuck.Count == 0)
        {
            return new FixResult { Success = false, Message = "No monitor is running below its max refresh rate." };
        }

        var backup = NewBackup("set-monitor-hz", "Set monitors to max refresh rate", requiresAdmin: false);
        foreach (var monitor in stuck)
        {
            var current = DisplayProbe.ReadCurrentMode(monitor.DeviceName);
            backup.DisplayModes.Add(new DisplayModeBackup
            {
                DeviceName = monitor.DeviceName,
                Width = current.dmPelsWidth,
                Height = current.dmPelsHeight,
                BitsPerPel = current.dmBitsPerPel,
                Frequency = current.dmDisplayFrequency,
                PositionX = current.dmPositionX,
                PositionY = current.dmPositionY
            });
        }

        _backups.Save(backup);
        var changed = 0;
        foreach (var monitor in stuck)
        {
            var mode = DisplayProbe.ReadCurrentMode(monitor.DeviceName);
            mode.dmDisplayFrequency = monitor.MaxHz;
            mode.dmFields = 0x400000 | 0x80000 | 0x100000 | 0x40000;
            if (NativeMethods.ChangeDisplaySettingsEx(monitor.DeviceName, ref mode, IntPtr.Zero, NativeMethods.CdsUpdateRegistry, IntPtr.Zero) == NativeMethods.DispChangeSuccessful)
            {
                changed++;
            }
        }

        return changed > 0
            ? Ok(backup, $"Set {changed} monitor(s) to the highest refresh rate at the current resolution.")
            : new FixResult { Success = false, Message = "Windows did not accept the refresh rate change.", BackupId = backup.Id };
    }

    private FixResult DisablePcieAspm()
    {
        var backup = NewBackup("disable-pcie-aspm", "Disable PCIe Link State Power Management", requiresAdmin: true);
        backup.Notes.Add("Undo restores the previous power plan ASPM setting by turning it back to Moderate savings if it was on.");
        _backups.Save(backup);
        ProcessRunner.Run("powercfg", "/setacvalueindex SCHEME_CURRENT SUB_PCIEXPRESS ASPM 0");
        ProcessRunner.Run("powercfg", "/setdcvalueindex SCHEME_CURRENT SUB_PCIEXPRESS ASPM 0");
        ProcessRunner.Run("powercfg", "/setactive SCHEME_CURRENT");
        return Ok(backup, "PCIe Link State Power Management is off for the current power plan.");
    }

    private FixResult DisableNicProperty(ScanReport report, string displayName, string fixId)
    {
        var adapter = report.Tune.NicAdapterName;
        if (string.IsNullOrWhiteSpace(adapter))
        {
            return new FixResult { Success = false, Message = "No active network adapter was found." };
        }

        var backup = NewBackup(fixId, $"Disable {displayName}", requiresAdmin: true);
        backup.NicProperties.Add(new NicPropertyBackup
        {
            AdapterName = adapter,
            DisplayName = displayName,
            DisplayValue = "Enabled"
        });
        _backups.Save(backup);
        ProcessRunner.Run("powershell", $"-NoProfile -Command \"Get-NetAdapterAdvancedProperty -Name '{EscapePs(adapter)}' | Where-Object {{ $_.DisplayName -match '{EscapePs(displayName)}' }} | ForEach-Object {{ Set-NetAdapterAdvancedProperty -Name $_.Name -DisplayName $_.DisplayName -DisplayValue 'Disabled' }}\"");
        return Ok(backup, $"{displayName} is disabled on {adapter}.");
    }

    public FixResult CloseSelectedOverlays(IReadOnlyCollection<string> processNames)
    {
        var names = processNames
            .Where(name => OverlayClosePolicy.CanClose(name))
            .Distinct(StringComparer.OrdinalIgnoreCase)
            .ToList();
        if (names.Count == 0)
        {
            return new FixResult { Success = false, Message = "Tick at least one overlay helper. User apps are never closed." };
        }

        return StopNamedOverlays(names);
    }

    private FixResult StopBackgroundHogs(ScanReport report)
    {
        _ = report;
        return new FixResult { Success = false, Message = "Tick overlay helpers in the checklist. RodTune does not close Discord or other user apps." };
    }

    private FixResult StopNamedOverlays(IReadOnlyCollection<string> names)
    {

        var backup = NewBackup("stop-hogs", "Stop background overlay processes", requiresAdmin: false);
        backup.Notes.Add("Stopped processes are not restarted by Undo. Startup entries are unchanged unless you also disable them.");
        backup.Irreversible = true;
        _backups.Save(backup);

        var stopped = 0;
        foreach (var process in System.Diagnostics.Process.GetProcesses())
        {
            try
            {
                var visible = false;
                try { visible = process.MainWindowHandle != IntPtr.Zero; } catch { visible = true; }
                if (names.Contains(process.ProcessName, StringComparer.OrdinalIgnoreCase) &&
                    OverlayClosePolicy.CanClose(process.ProcessName, visible))
                {
                    process.Kill(true);
                    stopped++;
                }
            }
            catch
            {
                // Skip processes that cannot be closed.
            }
            finally
            {
                process.Dispose();
            }
        }

        return Ok(backup, $"Stopped {stopped} background process(es). Anti-cheat services were not touched.");
    }

    private FixResult DisableEthernetPowerSaving(ScanReport report)
    {
        var adapter = report.Network.EnergyEfficientEthernetAdapter;
        if (string.IsNullOrWhiteSpace(adapter))
        {
            return new FixResult { Success = false, Message = "No Ethernet power-saving property was found." };
        }

        var backup = NewBackup("disable-eee", "Disable Energy-Efficient Ethernet", requiresAdmin: true);
        backup.NicProperties.Add(new NicPropertyBackup
        {
            AdapterName = adapter,
            DisplayName = "Energy-Efficient Ethernet",
            DisplayValue = "Enabled"
        });
        _backups.Save(backup);
        ProcessRunner.Run("powershell", $"-NoProfile -Command \"Get-NetAdapterAdvancedProperty -Name '{EscapePs(adapter)}' | Where-Object {{ $_.DisplayName -match 'Energy|Green|EEE' }} | ForEach-Object {{ Set-NetAdapterAdvancedProperty -Name $_.Name -DisplayName $_.DisplayName -DisplayValue 'Disabled' }}\"");
        return Ok(backup, "Energy-Efficient Ethernet is disabled.");
    }

    private static void RestoreDisplayMode(DisplayModeBackup mode)
    {
        var dev = DisplayProbe.NewDevMode();
        NativeMethods.EnumDisplaySettings(mode.DeviceName, NativeMethods.EnumCurrentSettings, ref dev);
        dev.dmPelsWidth = mode.Width;
        dev.dmPelsHeight = mode.Height;
        dev.dmBitsPerPel = mode.BitsPerPel;
        dev.dmDisplayFrequency = mode.Frequency;
        dev.dmPositionX = mode.PositionX;
        dev.dmPositionY = mode.PositionY;
        NativeMethods.ChangeDisplaySettingsEx(mode.DeviceName, ref dev, IntPtr.Zero, NativeMethods.CdsUpdateRegistry, IntPtr.Zero);
    }

    private BackupRecord NewBackup(string fixId, string description, bool requiresAdmin) => new()
    {
        FixId = fixId,
        Description = description,
        RequiresAdmin = requiresAdmin,
        TimestampUtc = DateTimeOffset.UtcNow
    };

    private FixResult Ok(BackupRecord backup, string message) => new()
    {
        Success = true,
        BackupId = backup.Id,
        Message = message
    };

    private static string ReadActivePowerPlanGuid()
    {
        var output = ProcessRunner.Run("powercfg", "/getactivescheme");
        var parts = output.Split(' ', StringSplitOptions.RemoveEmptyEntries);
        return parts.FirstOrDefault(p => Guid.TryParse(p, out _)) ?? "";
    }

    private static bool IsForbiddenCleanPath(string path)
    {
        var full = Path.GetFullPath(path);
        var downloads = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");
        var documents = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
        return full.StartsWith(downloads, StringComparison.OrdinalIgnoreCase) ||
               full.StartsWith(documents, StringComparison.OrdinalIgnoreCase);
    }

    private static long CleanDirectoryContents(string path)
    {
        if (!Directory.Exists(path))
        {
            return 0;
        }

        long freed = 0;
        foreach (var file in Directory.EnumerateFiles(path, "*", SearchOption.AllDirectories))
        {
            try
            {
                var info = new FileInfo(file);
                var size = info.Length;
                info.Attributes = FileAttributes.Normal;
                info.Delete();
                freed += size;
            }
            catch
            {
                // Files in use stay put.
            }
        }

        return freed;
    }

    private static string EscapePs(string value) => value.Replace("'", "''");

    private static void ApplyMouseFromRegistry()
    {
        var speed = RegistryReader.GetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseSpeed");
        var t1 = RegistryReader.GetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseThreshold1");
        var t2 = RegistryReader.GetString(RegistryHive.CurrentUser, @"Control Panel\Mouse", "MouseThreshold2");
        int.TryParse(t1, out var threshold1);
        int.TryParse(t2, out var threshold2);
        var accel = speed == "0" ? 0 : 1;
        var mouse = new[] { threshold1, threshold2, accel };
        NativeMethods.SystemParametersInfo(NativeMethods.SpiSetMouse, 0, mouse, NativeMethods.SpifUpdateIniFile | NativeMethods.SpifSendChange);
    }

    private static void TryCreateRestorePoint()
    {
        try
        {
            var scope = new System.Management.ManagementScope(@"\\localhost\root\default");
            using var restore = new System.Management.ManagementClass(scope, new System.Management.ManagementPath("SystemRestore"), null);
            var args = restore.GetMethodParameters("CreateRestorePoint");
            args["Description"] = "RodTune before gaming fix";
            args["RestorePointType"] = 12;
            args["EventType"] = 100;
            restore.InvokeMethod("CreateRestorePoint", args, null);
        }
        catch
        {
            // System Restore is optional and may be disabled.
        }
    }
}
