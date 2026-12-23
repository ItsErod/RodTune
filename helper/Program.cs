using System.Diagnostics;
using System.Text.Json;
using RodTune.Core.Models;
using RodTune.Core.Security;
using RodTune.Helper;
using RodTune.Native;
using RodTune.Services.Fixes;
using RodTune.Services.Scanning;

namespace RodTune;

internal static class Program
{
    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Length > 0 && args[0].StartsWith("--", StringComparison.Ordinal))
        {
            NativeMethods.AttachConsole(-1);
            return RunCli(args);
        }

        ApplicationConfiguration.Initialize();
        var options = HelperOptions.Parse(args);
        var session = new HelperSession
        {
            Token = string.IsNullOrWhiteSpace(options.Token) ? Pairing.CreateToken() : options.Token,
            PairingCode = Pairing.CreateCode()
        };

        LocalHttpServer? server = null;
        foreach (var port in PortCandidates(options.Port))
        {
            try
            {
                server = new LocalHttpServer(session, port);
                server.Start();
                break;
            }
            catch
            {
                server?.Dispose();
                server = null;
            }
        }

        if (server is null)
        {
            MessageBox.Show("RodTune Helper could not bind a local port.", "RodTune");
            return 1;
        }

        RodTune.Services.Update.HelperUpdater.DeleteOldExe();
        RodTune.Core.Safety.HelperSelfDelete.CleanupDuplicateHelpers(Environment.ProcessPath);
        _ = RodTune.Services.Update.HelperUpdater.CheckAsync(true, () => server.Idle.IsBusy, server.Port, session.Token, options.LocalUrl);

        if (!options.NoBrowser)
        {
            OpenDashboard(options.LocalUrl, server.Port, session.Token);
        }

        if (options.NoTray)
        {
            Thread.Sleep(Timeout.Infinite);
            return 0;
        }

        HelperRunOnce.Register();
        using var tray = new TrayContext(session, server, options);
        server.CleanupRequested += () => tray.RequestCleanup();
        Application.Run(tray);
        HelperRunOnce.Clear();
        server.Dispose();
        return 0;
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

            if (args[0] == "--apply-fix" && args.Length > 1 && Enum.TryParse<FixKind>(args[1], true, out var kind))
            {
                var report = new HardwareScanner().Scan();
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

                var result = new FixEngine().Apply(kind, report, startup, args.Contains("--restore-point"));
                WriteCliResult(result);
                return result.Success ? 0 : 1;
            }

            if (args[0] == "--undo")
            {
                var engine = new FixEngine();
                FixResult result;
                if (args.Length > 1)
                {
                    var store = new Services.Backup.BackupStore();
                    var record = store.List().Select(b => b.Record).FirstOrDefault(b => b.Id == args[1]);
                    result = record is null
                        ? new FixResult { Success = false, Message = "Backup not found." }
                        : engine.Restore(record);
                }
                else
                {
                    result = engine.UndoLatest();
                }

                WriteCliResult(result);
                return result.Success ? 0 : 1;
            }

            if (args[0] == "--startup-apply" && args.Length > 1)
            {
                var keep = args[1].Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
                var result = RodTune.Core.Safety.StartupManager.Apply(new RodTune.Services.Startup.WindowsStartupBackend(), keep, RodTune.Services.Fixes.Elevation.IsAdministrator());
                WriteCliResult(new FixResult { Success = result.Success, Message = result.Message });
                return result.Success ? 0 : 1;
            }

            if (args[0] == "--startup-toggle" && args.Length > 2)
            {
                var enabled = args[2].Equals("on", StringComparison.OrdinalIgnoreCase);
                var result = RodTune.Core.Safety.StartupManager.SetEnabled(new RodTune.Services.Startup.WindowsStartupBackend(), args[1], enabled, RodTune.Services.Fixes.Elevation.IsAdministrator());
                WriteCliResult(new FixResult { Success = result.Success, Message = result.Message });
                return result.Success ? 0 : 1;
            }

            if (args[0] == "--startup-undo")
            {
                var snapshot = new RodTune.Core.Safety.StartupKeepStore().LoadSnapshot();
                if (snapshot is null)
                {
                    WriteCliResult(new FixResult { Success = false, Message = "No startup snapshot is saved." });
                    return 1;
                }

                new RodTune.Services.Startup.WindowsStartupBackend().Restore(snapshot);
                WriteCliResult(new FixResult { Success = true, Message = "Restored the startup snapshot from before the last Apply." });
                return 0;
            }

            if (args[0] == "--repair-windows")
            {
                var result = RodTune.Services.Fixes.SystemActions.RepairWindowsFiles();
                WriteCliResult(result);
                return result.Success ? 0 : 1;
            }

            if (args[0] == "--serve")
            {
                var options = HelperOptions.Parse(args);
                var session = new HelperSession
                {
                    Token = string.IsNullOrWhiteSpace(options.Token) ? "ci-token" : options.Token,
                    PairingCode = "CITEST"
                };
                RodTune.Core.Safety.HelperSelfDelete.CleanupDuplicateHelpers(Environment.ProcessPath);
                using var server = new LocalHttpServer(session, options.Port);
                server.Start();
                Console.WriteLine($"READY {server.Port} {session.Token} {session.PairingCode}");
                Thread.Sleep(options.ServeMs);
                return 0;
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

    internal static IEnumerable<int> PortCandidates(int preferred)
    {
        yield return preferred;
        for (var port = 47822; port <= 47830; port++)
        {
            if (port != preferred)
            {
                yield return port;
            }
        }
    }

    internal static void OpenDashboard(string? localUrl, int port, string token)
    {
        var root = string.IsNullOrWhiteSpace(localUrl) ? "https://rodtune.erod.dev/" : localUrl.TrimEnd('/') + "/";
        var url = $"{root}?port={port}&token={Uri.EscapeDataString(token)}";
        try
        {
            Process.Start(new ProcessStartInfo { FileName = url, UseShellExecute = true });
        }
        catch
        {
            // Browser launch is best effort. The tray still shows the pairing code.
        }
    }
}

internal sealed class HelperOptions
{
    public int Port { get; set; } = 47821;
    public string? LocalUrl { get; set; }
    public string? Token { get; set; }
    public bool NoBrowser { get; set; }
    public bool NoTray { get; set; }
    public int ServeMs { get; set; } = 20000;

    public static HelperOptions Parse(string[] args)
    {
        var options = new HelperOptions();
        for (var i = 0; i < args.Length; i++)
        {
            switch (args[i])
            {
                case "--port" when i + 1 < args.Length && int.TryParse(args[i + 1], out var port):
                    options.Port = port;
                    i++;
                    break;
                case "--local-url" when i + 1 < args.Length:
                    options.LocalUrl = args[++i];
                    break;
                case "--token" when i + 1 < args.Length:
                    options.Token = args[++i];
                    break;
                case "--no-browser":
                    options.NoBrowser = true;
                    break;
                case "--no-tray":
                    options.NoTray = true;
                    break;
                case "--serve-ms" when i + 1 < args.Length && int.TryParse(args[i + 1], out var ms):
                    options.ServeMs = ms;
                    i++;
                    break;
            }
        }

        return options;
    }
}
