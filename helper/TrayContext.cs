using System.Diagnostics;
using RodTune.Helper;

namespace RodTune;

internal sealed class TrayContext : ApplicationContext
{
    private readonly HelperSession _session;
    private readonly LocalHttpServer _server;
    private readonly HelperOptions _options;
    private readonly NotifyIcon _tray;
    private bool _cleanupStarted;

    public TrayContext(HelperSession session, LocalHttpServer server, HelperOptions options)
    {
        _session = session;
        _server = server;
        _options = options;

        var menu = new ContextMenuStrip();
        menu.Items.Add("Open RodTune", null, (_, _) => Program.OpenDashboard(_options.LocalUrl, _server.Port, _session.Token));
        menu.Items.Add("Copy pairing code", null, (_, _) => Clipboard.SetText(_session.PairingCode));
        menu.Items.Add("Quit", null, (_, _) => ExitQuietly(deleteExe: false, deleteBackups: false));
        menu.Items.Add("Quit and Remove", null, (_, _) => ExitQuietly(deleteExe: true, deleteBackups: false));

        _tray = new NotifyIcon
        {
            Text = $"RodTune Helper  code {_session.PairingCode}",
            Visible = true,
            ContextMenuStrip = menu,
            Icon = LoadIcon()
        };
        _tray.DoubleClick += (_, _) => Program.OpenDashboard(_options.LocalUrl, _server.Port, _session.Token);
    }

    public void RequestCleanup()
    {
        var deleteBackups = _session.DeleteBackupsOnCleanup;
        if (_tray.ContextMenuStrip?.InvokeRequired == true)
        {
            _tray.ContextMenuStrip.BeginInvoke(() => ExitQuietly(true, deleteBackups));
            return;
        }

        ExitQuietly(true, deleteBackups);
    }

    private void ExitQuietly(bool deleteExe, bool deleteBackups)
    {
        if (_cleanupStarted)
        {
            return;
        }

        _cleanupStarted = true;
        _tray.Visible = false;
        _server.Dispose();

        if (deleteBackups)
        {
            try
            {
                var backups = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "RodTune", "backups");
                if (Directory.Exists(backups))
                {
                    Directory.Delete(backups, true);
                }
            }
            catch
            {
                // Backup cleanup is best effort.
            }
        }

        if (deleteExe)
        {
            ScheduleSelfDelete();
        }

        ExitThread();
    }

    private static void ScheduleSelfDelete()
    {
        var exe = Environment.ProcessPath;
        if (string.IsNullOrWhiteSpace(exe))
        {
            return;
        }

        var cmd = $"/c ping 127.0.0.1 -n 3 > nul & del /f /q \"{exe}\"";
        Process.Start(new ProcessStartInfo
        {
            FileName = "cmd.exe",
            Arguments = cmd,
            CreateNoWindow = true,
            UseShellExecute = false
        });
    }

    private static Icon LoadIcon()
    {
        try
        {
            var path = Path.Combine(AppContext.BaseDirectory, "RodTune.ico");
            if (File.Exists(path))
            {
                return new Icon(path);
            }
        }
        catch
        {
            // Fall back to the default application icon.
        }

        return SystemIcons.Application;
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _tray.Dispose();
        }

        base.Dispose(disposing);
    }
}
