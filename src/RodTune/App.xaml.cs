using System.Text.Json;
using System.Windows;
using RodTune.Core.Models;
using RodTune.Native;
using RodTune.Services.Fixes;
using RodTune.Services.Scanning;

namespace RodTune;

public partial class App : Application
{
    private void OnStartup(object sender, StartupEventArgs e)
    {
        var args = e.Args;
        if (args.Length == 0)
        {
            new MainWindow().Show();
            return;
        }

        NativeMethods.AttachConsole(-1);
        var code = RunCli(args);
        Shutdown(code);
    }

    private static int RunCli(string[] args)
    {
        try
        {
            if (args[0] == "--scan-json")
            {
                var report = new HardwareScanner().Scan();
                var json = JsonSerializer.Serialize(report, new JsonSerializerOptions { WriteIndented = true });
                if (args.Length > 1)
                {
                    File.WriteAllText(args[1], json);
                }
                else
                {
                    Console.WriteLine(json);
                }

                return 0;
            }

            if (args[0] == "--apply-fix" && args.Length > 1)
            {
                if (!Enum.TryParse<FixKind>(args[1], out var kind))
                {
                    return 2;
                }

                var scanner = new HardwareScanner();
                var report = scanner.Scan();
                List<StartupApp>? startup = null;
                var startupArg = args.SkipWhile(a => a != "--startup").Skip(1).FirstOrDefault();
                if (!string.IsNullOrWhiteSpace(startupArg))
                {
                    var ids = startupArg.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
                        .ToHashSet(StringComparer.OrdinalIgnoreCase);
                    startup = report.StartupApps.Where(a => ids.Contains(a.Id)).ToList();
                    foreach (var app in startup)
                    {
                        app.Selected = true;
                    }
                }

                var restore = args.Contains("--restore-point");
                var result = new FixEngine().Apply(kind, report, startup, restore);
                WriteCliResult(result);
                return result.Success ? 0 : 1;
            }

            if (args[0] == "--undo")
            {
                var result = new FixEngine().UndoLatest();
                WriteCliResult(result);
                return result.Success ? 0 : 1;
            }

            return 2;
        }
        catch (Exception ex)
        {
            WriteCliResult(new FixResult { Success = false, Message = ex.Message });
            return 1;
        }
    }

    private static void WriteCliResult(FixResult result)
    {
        var dir = Path.Combine(Path.GetTempPath(), "RodTune");
        Directory.CreateDirectory(dir);
        File.WriteAllText(Path.Combine(dir, "last-fix-result.json"), JsonSerializer.Serialize(result));
        Console.WriteLine(result.Message);
    }
}
