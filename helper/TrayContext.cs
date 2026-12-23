using System.Diagnostics;
using RodTune.Helper;

namespace RodTune;

internal sealed class TrayContext : ApplicationContext
{
    private readonly HelperSession _session;
    private readonly LocalHttpServer _server;
    private readonly HelperOptions _options;
    private readonly NotifyIcon _tray;
    private readonly System.Windows.Forms.Timer _idleTimer;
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

        _idleTimer = new System.Windows.Forms.Timer { Interval = 30_000 };
        _idleTimer.Tick += (_, _) =>
        {
            if (_server.Idle.ShouldExit(DateTime.Now.ToUniversalTime()))
            {
                RequestCleanup();
            }
        };
        _idleTimer.Start();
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
            HelperRunOnce.Clear();
            ScheduleSelfDelete();
        }

        _idleTimer.Stop();
        ExitThread();
    }

    private static void ScheduleSelfDelete()
    {
        var command = RodTune.Core.Safety.HelperSelfDelete.DeleteCommand(Environment.ProcessPath);
        if (command is null)
        {
            return;
        }

        Process.Start(new ProcessStartInfo
        {
            FileName = "cmd.exe",
            Arguments = command["cmd.exe ".Length..],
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
            _idleTimer.Dispose();
            _tray.Dispose();
        }

        base.Dispose(disposing);
    }
}
