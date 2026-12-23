using System.Diagnostics;
using RodTune.Core.Models;
using RodTune.Services.Scanning;

namespace RodTune.Services.Fixes;

internal static class SystemActions
{
    public static object ListCrashDumps()
    {
        var dumps = new List<object>();
        const string folder = @"C:\Windows\Minidump";
        if (Directory.Exists(folder))
        {
            foreach (var file in Directory.GetFiles(folder, "*.dmp").OrderByDescending(File.GetLastWriteTimeUtc).Take(8))
            {
                dumps.Add(new
                {
                    name = Path.GetFileName(file),
                    writtenUtc = File.GetLastWriteTimeUtc(file).ToString("o")
                });
            }
        }

        var bugChecks = new List<string>();
        try
        {
            var output = ProcessRunner.Run("powershell", "-NoProfile -Command \"Get-WinEvent -FilterHashtable @{LogName='System'; Id=1001} -MaxEvents 5 | ForEach-Object { $_.TimeCreated.ToString('o') + ' ' + $_.Message }\"");
            bugChecks.AddRange(output.Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries).Take(5));
        }
        catch
        {
            // BugCheck history is optional.
        }

        return new { dumps, bugChecks };
    }

    public static FixResult ScheduleMemoryDiagnostic()
    {
        Process.Start(new ProcessStartInfo { FileName = "mdsched.exe", UseShellExecute = true });
        return new FixResult { Success = true, Message = "Windows Memory Diagnostic is open. Choose Restart now and check for problems if you want the test on the next restart." };
    }

    public static FixResult RepairWindowsFiles()
    {
        if (!Elevation.IsAdministrator())
        {
            var code = Elevation.RunElevated("--repair-windows");
            return new FixResult { Success = code == 0, Message = code == 0 ? "Windows file repair finished." : "Windows file repair needs administrator rights." };
        }

        var sfc = ProcessRunner.Run("sfc", "/scannow");
        var dism = ProcessRunner.Run("DISM", "/Online /Cleanup-Image /RestoreHealth");
        var summary = (sfc + " " + dism).Replace('\n', ' ');
        if (summary.Length > 240) summary = summary[..240];
        return new FixResult { Success = true, Message = "Ran sfc /scannow and DISM RestoreHealth. " + summary };
    }

    public static FixResult RestartIntoBios()
    {
        try
        {
            var start = new ProcessStartInfo
            {
                FileName = "shutdown",
                Arguments = "/r /fw /t 0",
                UseShellExecute = false,
                RedirectStandardError = true,
                CreateNoWindow = true
            };
            using var process = Process.Start(start);
            process?.WaitForExit(4000);
            if (process is { HasExited: true, ExitCode: not 0 })
            {
                return new FixResult
                {
                    Success = false,
                    Message = "This PC did not accept restart into firmware. Use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings."
                };
            }

            return new FixResult { Success = true, Message = "Restarting into BIOS." };
        }
        catch
        {
            return new FixResult
            {
                Success = false,
                Message = "Restart into BIOS is not available. Use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings."
            };
        }
    }

    public static FixResult OpenTarget(string target)
    {
        var allowed = target switch
        {
            "display" => "ms-settings:display",
            "graphics" => "ms-settings:display-advancedgraphics",
            "gamemode" => "ms-settings:gaming-gamemode",
            "startup" => "ms-settings:startupapps",
            "network" => "ms-settings:network",
            "windowsupdate" => "ms-settings:windowsupdate",
            "nvidia" => "https://www.nvidia.com/Download/index.aspx",
            "amd" => "https://www.amd.com/en/support",
            "intel" => "https://www.intel.com/content/www/us/en/download-center/home.html",
            _ => ""
        };

        if (string.IsNullOrWhiteSpace(allowed))
        {
            return new FixResult { Success = false, Message = "That settings page is not on the allowlist." };
        }

        Process.Start(new ProcessStartInfo { FileName = allowed, UseShellExecute = true });
        return new FixResult { Success = true, Message = "Opened " + allowed };
    }

    public static object CheckDriver(ScanReport report)
    {
        var vendor = report.Hardware.GpuVendor;
        var installed = string.IsNullOrWhiteSpace(report.Hardware.GpuDriverDisplay) ? report.Hardware.GpuDriverVersion : report.Hardware.GpuDriverDisplay;
        var page = vendor.Equals("AMD", StringComparison.OrdinalIgnoreCase) ? "amd" : vendor.Equals("Intel", StringComparison.OrdinalIgnoreCase) ? "intel" : "nvidia";
        return new
        {
            installed,
            vendor,
            latest = (string?)null,
            page,
            message = $"Installed driver {installed}. RodTune could not confirm a newer public driver version, so use the vendor driver page."
        };
    }
}
