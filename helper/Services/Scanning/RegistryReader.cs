using Microsoft.Win32;

namespace RodTune.Services.Scanning;

internal static class RegistryReader
{
    public static object? GetValue(RegistryHive hive, string path, string name)
    {
        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
            using var key = baseKey.OpenSubKey(path);
            return key?.GetValue(name);
        }
        catch
        {
            return null;
        }
    }

    public static int? GetDword(RegistryHive hive, string path, string name)
    {
        var value = GetValue(hive, path, name);
        if (value is null)
        {
            return null;
        }

        try
        {
            return Convert.ToInt32(value);
        }
        catch
        {
            return null;
        }
    }

    public static string? GetString(RegistryHive hive, string path, string name) =>
        GetValue(hive, path, name)?.ToString();

    public static IEnumerable<(string Name, string Value)> GetValues(RegistryHive hive, string path)
    {
        RegistryKey? key = null;
        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
            key = baseKey.OpenSubKey(path);
            if (key is null)
            {
                yield break;
            }

            foreach (var name in key.GetValueNames())
            {
                yield return (name, key.GetValue(name)?.ToString() ?? "");
            }
        }
        finally
        {
            key?.Dispose();
        }
    }

    public static IEnumerable<string> GetSubKeyNames(RegistryHive hive, string path)
    {
        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
            using var key = baseKey.OpenSubKey(path);
            return key?.GetSubKeyNames() ?? [];
        }
        catch
        {
            return [];
        }
    }
}
