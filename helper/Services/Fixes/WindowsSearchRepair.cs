using System.Diagnostics;
using Microsoft.Win32;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Services.Backup;
using RodTune.Services.Scanning;
using RodTune.Services.Search;

namespace RodTune.Services.Fixes;

internal static class WindowsSearchRepair
{
    private const string SearchKey = @"Software\Microsoft\Windows\CurrentVersion\Search";
    private const string ServiceKey = @"SYSTEM\CurrentControlSet\Services\WSearch";

    public static FixResult Repair(BackupStore backups)
    {
        var snap = WindowsSearchScanner.Snapshot();
        var family = snap.Family;
        var done = new List<string>();
        var skipped = new List<string>();

        var backup = new BackupRecord
        {
            FixId = "repair-windows-search",
            Description = "Repair Windows Search",
            RequiresAdmin = true,
            TimestampUtc = DateTimeOffset.UtcNow
        };

        backup.Service = new ServiceBackup
        {
            Name = "WSearch",
            Start = RegistryReader.GetValue(RegistryHive.LocalMachine, ServiceKey, "Start") as int?,
            DelayedAutostart = RegistryReader.GetValue(RegistryHive.LocalMachine, ServiceKey, "DelayedAutostart") as int?,
            WasRunning = snap.ServiceRunning == true
        };

        if (WindowsSearchPlan.UsesBingPanelFix(family))
        {
            backup.Registry.Add(RegistryWriter.Capture(RegistryHive.CurrentUser, "HKCU", SearchKey, "BingSearchEnabled"));
        }

        backups.Save(backup);

        // 1. End the search UI process so it relaunches clean.
        var processName = WindowsSearchPlan.SearchProcessName(family);
        var ended = 0;
        foreach (var process in Process.GetProcessesByName(processName))
        {
            try
            {
                process.Kill(true);
                ended++;
            }
            catch
            {
                // It may already be gone.
            }
            finally
            {
                process.Dispose();
            }
        }

        done.Add(ended > 0 ? $"closed {processName}.exe so it relaunches" : $"{processName}.exe was not running");

        // 2. Windows Search service to Automatic (Delayed Start) and start it.
        try
        {
            RegistryWriter.SetDword(RegistryHive.LocalMachine, ServiceKey, "Start", 2);
            RegistryWriter.SetDword(RegistryHive.LocalMachine, ServiceKey, "DelayedAutostart", 1);
            ProcessRunner.Run("sc.exe", "start WSearch", 20000);
            done.Add("set the Windows Search service to Automatic (Delayed Start) and started it");
        }
        catch (Exception ex)
        {
            skipped.Add("could not change the Windows Search service (" + ex.Message + ")");
        }

        // 3. Re-register the search package for this Windows version.
        var package = WindowsSearchPlan.SearchPackageName(family);
        try
        {
            var script = "Get-AppxPackage -AllUsers " + package + " | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register (Join-Path $_.InstallLocation 'AppxManifest.xml') }";
            ProcessRunner.Run("powershell.exe", "-NoProfile -ExecutionPolicy Bypass -Command \"" + script + "\"", 120000);
            done.Add($"re-registered the {package} search package");
        }
        catch (Exception ex)
        {
            skipped.Add("could not re-register the search package (" + ex.Message + ")");
        }

        // 4. Windows 10 only: Bing panel blank search fix.
        if (WindowsSearchPlan.UsesBingPanelFix(family))
        {
            try
            {
                RegistryWriter.SetDword(RegistryHive.CurrentUser, SearchKey, "BingSearchEnabled", 0);
                done.Add("turned off Bing web results in search (Windows 10 blank panel fix)");
            }
            catch (Exception ex)
            {
                skipped.Add("could not change BingSearchEnabled (" + ex.Message + ")");
            }
        }

        // 5. Restart Explorer gracefully.
        if (RestartExplorer())
        {
            done.Add("restarted Windows Explorer");
        }
        else
        {
            skipped.Add("could not restart Windows Explorer");
        }

        var message = "Windows Search repair finished: " + string.Join(", ", done) + ".";
        if (skipped.Count > 0)
        {
            message += " Skipped: " + string.Join(", ", skipped) + ".";
        }

        message += " If search is still blank, restart the PC. Use Undo to restore the previous service and registry settings.";
        return new FixResult { Success = true, BackupId = backup.Id, Message = message };
    }

    public static FixResult RebuildIndex()
    {
        try
        {
            const string path = @"SOFTWARE\Microsoft\Windows Search";
            RegistryWriter.SetDword(RegistryHive.LocalMachine, path, "SetupCompletedSuccessfully", 0);
            ProcessRunner.Run("sc.exe", "stop WSearch", 30000);
            Thread.Sleep(2000);
            ProcessRunner.Run("sc.exe", "start WSearch", 30000);
            return new FixResult
            {
                Success = true,
                Message = "Search index rebuild started. Windows rebuilds it in the background, which can take a while. Search results may be incomplete until it finishes."
            };
        }
        catch (Exception ex)
        {
            return new FixResult { Success = false, Message = "Could not start the index rebuild: " + ex.Message };
        }
    }

    public static void RestoreService(ServiceBackup service)
    {
        if (!service.Name.Equals("WSearch", StringComparison.OrdinalIgnoreCase))
        {
            return;
        }

        if (service.Start is int start)
        {
            RegistryWriter.SetDword(RegistryHive.LocalMachine, ServiceKey, "Start", start);
        }

        if (service.DelayedAutostart is int delayed)
        {
            RegistryWriter.SetDword(RegistryHive.LocalMachine, ServiceKey, "DelayedAutostart", delayed);
        }
        else
        {
            RegistryWriter.DeleteValue(RegistryHive.LocalMachine, ServiceKey, "DelayedAutostart");
        }

        if (!service.WasRunning)
        {
            ProcessRunner.Run("sc.exe", "stop WSearch", 20000);
        }
    }

    private static bool RestartExplorer()
    {
        try
        {
            foreach (var process in Process.GetProcessesByName("explorer"))
            {
                try
                {
                    process.CloseMainWindow();
                }
                catch
                {
                    // Fall through to kill.
                }
                finally
                {
                    process.Dispose();
                }
            }

            Thread.Sleep(1500);
            foreach (var process in Process.GetProcessesByName("explorer"))
            {
                try
                {
                    process.Kill();
                }
                catch
                {
                    // Ignore.
                }
                finally
                {
                    process.Dispose();
                }
            }

            Thread.Sleep(1000);
            if (Process.GetProcessesByName("explorer").Length == 0)
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "explorer.exe"),
                    UseShellExecute = true
                });
            }

            return true;
        }
        catch
        {
            return false;
        }
    }
}
