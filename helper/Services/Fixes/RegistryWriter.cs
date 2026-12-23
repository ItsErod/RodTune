using Microsoft.Win32;
using RodTune.Core.Models;
using RodTune.Services.Scanning;

namespace RodTune.Services.Fixes;

internal static class RegistryWriter
{
    public static RegistryBackupEntry Capture(RegistryHive hive, string hiveName, string path, string name)
    {
        var value = RegistryReader.GetValue(hive, path, name);
        var entry = new RegistryBackupEntry
        {
            Hive = hiveName,
            Path = path,
            Name = name,
            Existed = value is not null
        };

        if (value is int or uint)
        {
            entry.Kind = "DWord";
            entry.Value = Convert.ToInt32(value).ToString();
        }
        else
        {
            entry.Kind = "String";
            entry.Value = value?.ToString();
        }

        return entry;
    }

    public static void SetDword(RegistryHive hive, string path, string name, int value)
    {
        using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
        using var key = baseKey.CreateSubKey(path, true) ?? throw new InvalidOperationException($"Could not open {path}");
        key.SetValue(name, value, RegistryValueKind.DWord);
    }

    public static void SetString(RegistryHive hive, string path, string name, string value)
    {
        using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
        using var key = baseKey.CreateSubKey(path, true) ?? throw new InvalidOperationException($"Could not open {path}");
        key.SetValue(name, value, RegistryValueKind.String);
    }

    public static void DeleteValue(RegistryHive hive, string path, string name)
    {
        using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
        using var key = baseKey.OpenSubKey(path, true);
        key?.DeleteValue(name, false);
    }

    public static void Restore(RegistryBackupEntry entry)
    {
        var hive = entry.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase)
            ? RegistryHive.LocalMachine
            : RegistryHive.CurrentUser;

        if (!entry.Existed)
        {
            DeleteValue(hive, entry.Path, entry.Name);
            return;
        }

        if (entry.Kind == "DWord" && int.TryParse(entry.Value, out var dword))
        {
            SetDword(hive, entry.Path, entry.Name, dword);
        }
        else
        {
            SetString(hive, entry.Path, entry.Name, entry.Value ?? "");
        }
    }
}
