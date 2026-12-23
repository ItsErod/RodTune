using System.Diagnostics;
using Microsoft.Win32;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Services.Scanning;

namespace RodTune.Services.Search;

internal static class WindowsSearchScanner
{
    public static WindowsSearchSnapshot Snapshot()
    {
        var build = ReadBuild();
        var family = WindowsSearchPlan.FamilyFromBuild(build);
        var snap = new WindowsSearchSnapshot { Build = build, Family = family };

        try
        {
            var start = RegistryReader.GetValue(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Services\WSearch", "Start");
            if (start is int startValue)
            {
                snap.ServiceStart = startValue;
            }
        }
        catch
        {
            // Leave unknown.
        }

        try
        {
            foreach (var svc in Wmi.Query("SELECT State FROM Win32_Service WHERE Name='WSearch'"))
            {
                var state = Wmi.String(svc, "State");
                if (!string.IsNullOrWhiteSpace(state))
                {
                    snap.ServiceRunning = state.Equals("Running", StringComparison.OrdinalIgnoreCase);
                }

                break;
            }
        }
        catch
        {
            // Leave unknown.
        }

        try
        {
            var processes = Process.GetProcessesByName(WindowsSearchPlan.SearchProcessName(family));
            snap.SearchProcessRunning = processes.Length > 0;
            if (processes.Length > 0)
            {
                var responding = true;
                foreach (var process in processes)
                {
                    try
                    {
                        if (!process.Responding)
                        {
                            responding = false;
                        }
                    }
                    catch
                    {
                        // Treat unreadable as responding.
                    }
                    finally
                    {
                        process.Dispose();
                    }
                }

                snap.SearchProcessResponding = responding;
            }
        }
        catch
        {
            // Leave unknown.
        }

        snap.PackageInstalled = IsPackageInstalled(WindowsSearchPlan.SearchPackageName(family));

        if (WindowsSearchPlan.UsesBingPanelFix(family))
        {
            snap.BingSearchEnabled = ReadHkcuDword(@"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled");
            snap.CortanaConsent = ReadHkcuDword(@"Software\Microsoft\Windows\CurrentVersion\Search", "CortanaConsent");
        }

        return snap;
    }

    public static int ReadBuild()
    {
        try
        {
            var value = RegistryReader.GetString(RegistryHive.LocalMachine, @"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber")
                ?? RegistryReader.GetString(RegistryHive.LocalMachine, @"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuild");
            if (int.TryParse(value, out var build) && build > 0)
            {
                return build;
            }
        }
        catch
        {
            // Fall back to Environment.
        }

        return Environment.OSVersion.Version.Build;
    }

    private static int? ReadHkcuDword(string path, string name)
    {
        try
        {
            return RegistryReader.GetValue(RegistryHive.CurrentUser, path, name) is int value ? value : null;
        }
        catch
        {
            return null;
        }
    }

    /// <summary>
    /// Checks the current user's package repository, which does not need admin rights.
    /// Returns null when the repository cannot be read.
    /// </summary>
    public static bool? IsPackageInstalled(string packageName)
    {
        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(RegistryHive.CurrentUser, RegistryView.Registry64);
            using var key = baseKey.OpenSubKey(@"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages");
            if (key is null)
            {
                return null;
            }

            return key.GetSubKeyNames().Any(name => name.StartsWith(packageName + "_", StringComparison.OrdinalIgnoreCase));
        }
        catch
        {
            return null;
        }
    }

    public static void AddFinding(ScanReport report)
    {
        var snap = Snapshot();
        var assessment = WindowsSearchPlan.Assess(snap);
        report.Findings.Add(new Finding
        {
            Id = assessment.ProblemFound ? "windows-search" : "windows-search-ok",
            Title = assessment.ProblemFound ? "Windows Search may be broken" : "Windows Search",
            Detail = assessment.Summary + " Repair Windows Search restarts the search process, fixes the search service, re-registers the search package, and restarts Explorer. Registry and service changes can be undone.",
            Severity = assessment.ProblemFound ? FindingSeverity.Warning : FindingSeverity.Good,
            Fix = FixKind.None,
            RequiresAdmin = true,
            Category = "Windows",
            ScoreWeight = assessment.ProblemFound ? 3 : 0
        });
    }
}
