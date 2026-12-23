using System.Diagnostics;
using System.Text;
using System.Xml.Linq;
using Microsoft.Win32;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Services.Scanning;

namespace RodTune.Services.Startup;

internal sealed class WindowsStartupBackend : IStartupBackend
{
    private readonly StartupKeepStore _store;

    public WindowsStartupBackend(StartupKeepStore? store = null)
    {
        _store = store ?? new StartupKeepStore();
    }

    public IReadOnlyList<StartupApp> List()
    {
        var apps = new List<StartupApp>();
        AddRun(apps, RegistryHive.CurrentUser, "HKCU", @"Software\Microsoft\Windows\CurrentVersion\Run", StartupApproved.RunPath, "Run", false);
        AddRun(apps, RegistryHive.LocalMachine, "HKLM", @"Software\Microsoft\Windows\CurrentVersion\Run", StartupApproved.RunPath, "Run", true);
        AddRun(apps, RegistryHive.CurrentUser, "HKCU", @"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", StartupApproved.Run32Path, "Run32", false);
        AddRun(apps, RegistryHive.LocalMachine, "HKLM", @"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", StartupApproved.Run32Path, "Run32", true);
        AddFolder(apps, Environment.GetFolderPath(Environment.SpecialFolder.Startup), "HKCU", "User Startup folder", false);
        AddFolder(apps, Environment.GetFolderPath(Environment.SpecialFolder.CommonStartup), "HKLM", "Common Startup folder", true);
        AddLogonTasks(apps);
        AddStoreTasks(apps);
        foreach (var app in apps)
        {
            StartupManager.Classify(app);
        }

        return apps
            .GroupBy(app => app.Id, StringComparer.OrdinalIgnoreCase)
            .Select(group => group.First())
            .OrderBy(app => app.DisplayName, StringComparer.OrdinalIgnoreCase)
            .ToList();
    }

    public StartupSnapshot Capture()
    {
        var snapshot = new StartupSnapshot();
        foreach (var app in List())
        {
            snapshot.Entries.Add(new StartupSnapshotEntry
            {
                Id = app.Id,
                DisplayName = app.DisplayName,
                Kind = app.Kind,
                Hive = app.Hive,
                ApprovedPath = app.ApprovedPath,
                ApprovedName = app.ApprovedName,
                PreviousApprovedBase64 = ReadApproved(app),
                WasEnabled = app.Enabled,
                TaskName = app.Kind == "Task" ? app.ValueName : "",
                StorePackage = app.Kind == "Store" ? app.RegistryPath : "",
                StoreTask = app.Kind == "Store" ? app.ValueName : "",
                PreviousStoreState = app.Kind == "Store" ? ReadStoreState(app) : null
            });
        }

        return snapshot;
    }

    public void SaveSnapshot(StartupSnapshot snapshot) => _store.SaveSnapshot(snapshot);

    public void SetEnabled(StartupApp entry, bool enabled)
    {
        if (entry.Locked || AntiCheatGuard.IsProtected(entry.DisplayName + " " + entry.Command))
        {
            return;
        }

        if (entry.Kind == "Task")
        {
            ProcessRunner.Run("schtasks", $"/Change /TN \"{entry.ValueName}\" {(enabled ? "/ENABLE" : "/DISABLE")}");
            return;
        }

        if (entry.Kind == "Store")
        {
            WriteStoreState(entry, enabled ? 2 : 1);
            return;
        }

        var hive = entry.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase) ? RegistryHive.LocalMachine : RegistryHive.CurrentUser;
        WriteApproved(hive, entry.ApprovedPath, entry.ApprovedName, enabled ? StartupApproved.EnabledValue() : StartupApproved.DisabledValue(DateTime.UtcNow));
    }

    public void Restore(StartupSnapshot snapshot)
    {
        foreach (var entry in snapshot.Entries)
        {
            if (entry.Kind == "Task")
            {
                ProcessRunner.Run("schtasks", $"/Change /TN \"{entry.TaskName}\" {(entry.WasEnabled ? "/ENABLE" : "/DISABLE")}");
                continue;
            }

            if (entry.Kind == "Store")
            {
                WriteStoreState(new StartupApp { RegistryPath = entry.StorePackage, ValueName = entry.StoreTask }, entry.PreviousStoreState ?? (entry.WasEnabled ? 2 : 1));
                continue;
            }

            var hive = entry.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase) ? RegistryHive.LocalMachine : RegistryHive.CurrentUser;
            if (string.IsNullOrWhiteSpace(entry.PreviousApprovedBase64))
            {
                DeleteApproved(hive, entry.ApprovedPath, entry.ApprovedName);
            }
            else
            {
                WriteApproved(hive, entry.ApprovedPath, entry.ApprovedName, Convert.FromBase64String(entry.PreviousApprovedBase64));
            }
        }
    }

    private static void AddRun(List<StartupApp> apps, RegistryHive hive, string hiveName, string path, string approvedPath, string kind, bool requiresAdmin)
    {
        foreach (var (name, value) in RegistryReader.GetValues(hive, path))
        {
            var approved = ReadApprovedBytes(hive, approvedPath, name);
            apps.Add(new StartupApp
            {
                Id = $"{hiveName}:{kind}:{name}",
                DisplayName = name,
                Command = value,
                Location = $"{hiveName} {kind}",
                Source = $"{hiveName} {kind}",
                Hive = hiveName,
                RegistryPath = path,
                ValueName = name,
                Kind = kind,
                ApprovedPath = approvedPath,
                ApprovedName = name,
                Enabled = !StartupApproved.IsDisabled(approved),
                RequiresAdmin = requiresAdmin,
                Publisher = PublisherFromCommand(value)
            });
        }
    }

    private static void AddFolder(List<StartupApp> apps, string folder, string hiveName, string source, bool requiresAdmin)
    {
        if (!Directory.Exists(folder))
        {
            return;
        }

        foreach (var file in Directory.EnumerateFiles(folder))
        {
            var fileName = Path.GetFileName(file);
            if (fileName.Equals("desktop.ini", StringComparison.OrdinalIgnoreCase) || fileName.Equals("thumbs.db", StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            var approved = ReadApprovedBytes(hiveName == "HKLM" ? RegistryHive.LocalMachine : RegistryHive.CurrentUser, StartupApproved.StartupFolderPath, fileName);
            apps.Add(new StartupApp
            {
                Id = $"folder:{hiveName}:{fileName}",
                DisplayName = Path.GetFileNameWithoutExtension(file),
                Command = file,
                Location = source,
                Source = source,
                Hive = hiveName,
                RegistryPath = folder,
                ValueName = fileName,
                Kind = "StartupFolder",
                ApprovedPath = StartupApproved.StartupFolderPath,
                ApprovedName = fileName,
                Enabled = !StartupApproved.IsDisabled(approved),
                RequiresAdmin = requiresAdmin
            });
        }
    }

    private static void AddLogonTasks(List<StartupApp> apps)
    {
        var root = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "System32", "Tasks");
        if (!Directory.Exists(root))
        {
            return;
        }

        foreach (var file in SafeFileWalk.EnumerateFiles(root))
        {
            try
            {
                var xml = File.ReadAllText(file);
                if (!xml.Contains("LogonTrigger", StringComparison.OrdinalIgnoreCase))
                {
                    continue;
                }

                var doc = XDocument.Parse(xml);
                XNamespace ns = doc.Root?.Name.Namespace ?? XNamespace.None;
                var command = doc.Descendants(ns + "Command").FirstOrDefault()?.Value ?? "";
                var enabled = !string.Equals(doc.Descendants(ns + "Enabled").FirstOrDefault()?.Value, "false", StringComparison.OrdinalIgnoreCase);
                var taskName = "\\" + Path.GetRelativePath(root, file).Replace('/', '\\');
                var display = Path.GetFileName(file);
                apps.Add(new StartupApp
                {
                    Id = "task:" + taskName,
                    DisplayName = display,
                    Command = command,
                    Location = "Scheduled task",
                    Source = "Logon scheduled task",
                    Hive = "Task",
                    RegistryPath = file,
                    ValueName = taskName,
                    Kind = "Task",
                    Enabled = enabled,
                    RequiresAdmin = true,
                    Publisher = PublisherFromCommand(command)
                });
            }
            catch
            {
                // Some task files are unreadable without admin. Skip them.
            }
        }
    }

    private static void AddStoreTasks(List<StartupApp> apps)
    {
        const string root = @"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";
        foreach (var package in RegistryReader.GetSubKeyNames(RegistryHive.CurrentUser, root))
        {
            foreach (var task in RegistryReader.GetSubKeyNames(RegistryHive.CurrentUser, root + "\\" + package))
            {
                var state = RegistryReader.GetDword(RegistryHive.CurrentUser, root + "\\" + package + "\\" + task, "State");
                if (state is null)
                {
                    continue;
                }

                apps.Add(new StartupApp
                {
                    Id = $"store:{package}:{task}",
                    DisplayName = package,
                    Command = task,
                    Location = "Store startup task",
                    Source = "Store app startup task",
                    Hive = "HKCU",
                    RegistryPath = package,
                    ValueName = task,
                    Kind = "Store",
                    Enabled = state is 2 or 4 or 5,
                    RequiresAdmin = false
                });
            }
        }
    }

    private static string? ReadApproved(StartupApp app)
    {
        if (app.Kind is "Task" or "Store")
        {
            return null;
        }

        var hive = app.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase) ? RegistryHive.LocalMachine : RegistryHive.CurrentUser;
        var bytes = ReadApprovedBytes(hive, app.ApprovedPath, app.ApprovedName);
        return bytes is null ? null : Convert.ToBase64String(bytes);
    }

    private static byte[]? ReadApprovedBytes(RegistryHive hive, string path, string name)
    {
        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
            using var key = baseKey.OpenSubKey(path);
            return key?.GetValue(name) as byte[];
        }
        catch
        {
            return null;
        }
    }

    private static void WriteApproved(RegistryHive hive, string path, string name, byte[] value)
    {
        using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
        using var key = baseKey.CreateSubKey(path, true) ?? throw new InvalidOperationException("Could not open StartupApproved.");
        key.SetValue(name, value, RegistryValueKind.Binary);
    }

    private static void DeleteApproved(RegistryHive hive, string path, string name)
    {
        using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
        using var key = baseKey.OpenSubKey(path, true);
        key?.DeleteValue(name, false);
    }

    private static int? ReadStoreState(StartupApp app)
    {
        return RegistryReader.GetDword(
            RegistryHive.CurrentUser,
            $@"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\{app.RegistryPath}\{app.ValueName}",
            "State");
    }

    private static void WriteStoreState(StartupApp app, int state)
    {
        using var baseKey = RegistryKey.OpenBaseKey(RegistryHive.CurrentUser, RegistryView.Registry64);
        using var key = baseKey.CreateSubKey($@"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\{app.RegistryPath}\{app.ValueName}", true);
        key?.SetValue("State", state, RegistryValueKind.DWord);
    }

    private static string PublisherFromCommand(string command)
    {
        try
        {
            var path = command.Trim().Trim('"');
            var exe = path.Split(' ')[0].Trim('"');
            if (!File.Exists(exe))
            {
                return "";
            }

            return FileVersionInfo.GetVersionInfo(exe).CompanyName ?? "";
        }
        catch
        {
            return "";
        }
    }
}
