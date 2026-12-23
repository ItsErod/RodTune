using System.Diagnostics;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RodTune.Core.Safety;

public sealed class IdleWatch
{
    public static readonly TimeSpan DefaultTimeout = TimeSpan.FromHours(1);

    private readonly TimeSpan _timeout;
    private DateTime _lastActivityUtc;
    private int _busyCount;

    public IdleWatch(TimeSpan? timeout = null, DateTime? startedUtc = null)
    {
        _timeout = timeout ?? DefaultTimeout;
        _lastActivityUtc = startedUtc ?? DateTime.UtcNow;
    }

    public void Touch(DateTime utcNow) => _lastActivityUtc = utcNow;

    public void BeginWork(DateTime utcNow)
    {
        _busyCount++;
        _lastActivityUtc = utcNow;
    }

    public void EndWork(DateTime utcNow)
    {
        if (_busyCount > 0)
        {
            _busyCount--;
        }

        _lastActivityUtc = utcNow;
    }

    public bool IsBusy => _busyCount > 0;

    public bool ShouldExit(DateTime utcNow)
    {
        if (_busyCount > 0)
        {
            return false;
        }

        return utcNow - _lastActivityUtc >= _timeout;
    }
}

public sealed class HelperFileIdentity
{
    public string? ProductName { get; init; }
    public string? CompanyName { get; init; }
    public string? OriginalFilename { get; init; }
    public string? FileDescription { get; init; }
}

public static class HelperSelfDelete
{
    public const string RunOnceValueName = "RodTuneHelperCleanup";
    public const string HelperFileName = "RodTune-Helper.exe";
    public const string HelperAssemblyName = "RodTune-Helper";

    private static readonly Regex HelperNamePattern = new(
        @"^RodTune-Helper(?: \(\d+\)|\(\d+\)| - Copy)?\.exe$",
        RegexOptions.IgnoreCase | RegexOptions.CultureInvariant | RegexOptions.Compiled);

    public static bool IsHelperExe(string? path) => IsHelperFileName(path);

    public static bool IsHelperFileName(string? path)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return false;
        }

        return HelperNamePattern.IsMatch(Path.GetFileName(path));
    }

    public static bool IsRodTuneIdentity(HelperFileIdentity? identity)
    {
        if (identity is null)
        {
            return false;
        }

        var product = identity.ProductName?.Trim() ?? "";
        var company = identity.CompanyName?.Trim() ?? "";
        var original = identity.OriginalFilename?.Trim() ?? "";
        var description = identity.FileDescription?.Trim() ?? "";

        var namedRodTune = product.Equals("RodTune", StringComparison.OrdinalIgnoreCase)
            || company.Equals("RodTune", StringComparison.OrdinalIgnoreCase);
        if (!namedRodTune)
        {
            return false;
        }

        if (original.Length == 0 && description.Length == 0)
        {
            return true;
        }

        return original.StartsWith("RodTune-Helper", StringComparison.OrdinalIgnoreCase)
            || description.Contains("RodTune", StringComparison.OrdinalIgnoreCase)
            || product.Equals("RodTune", StringComparison.OrdinalIgnoreCase);
    }

    public static HelperFileIdentity? ReadIdentity(string? path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return null;
        }

        try
        {
            var info = FileVersionInfo.GetVersionInfo(path);
            return new HelperFileIdentity
            {
                ProductName = info.ProductName,
                CompanyName = info.CompanyName,
                OriginalFilename = info.OriginalFilename,
                FileDescription = info.FileDescription
            };
        }
        catch
        {
            return null;
        }
    }

    public static bool IsVerifiedHelperExe(string? path)
    {
        if (!IsHelperFileName(path) || string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return false;
        }

        return IsRodTuneIdentity(ReadIdentity(path));
    }

    public static bool IsRunningHelperProcess(string? path)
    {
        if (!IsHelperFileName(path) || string.IsNullOrWhiteSpace(path))
        {
            return false;
        }

        var processPath = Environment.ProcessPath;
        if (string.IsNullOrWhiteSpace(processPath))
        {
            return false;
        }

        try
        {
            if (!Path.GetFullPath(path).Equals(Path.GetFullPath(processPath), StringComparison.OrdinalIgnoreCase))
            {
                return false;
            }
        }
        catch
        {
            return false;
        }

        var entry = Assembly.GetEntryAssembly()?.GetName().Name;
        return string.Equals(entry, HelperAssemblyName, StringComparison.OrdinalIgnoreCase);
    }

    public static bool CanManageCurrentHelper(string? path)
    {
        return IsRunningHelperProcess(path) || IsVerifiedHelperExe(path);
    }

    public static string? DeleteCommand(string? exePath)
    {
        if (!CanManageCurrentHelper(exePath))
        {
            return null;
        }

        return FormatDeleteCommand(Path.GetFullPath(exePath!));
    }

    public static string FormatDeleteCommand(string fullPath)
    {
        return $"cmd.exe /c ping 127.0.0.1 -n 4 > nul & del /f /q \"{fullPath}\"";
    }

    public static IReadOnlyList<string> FindDuplicateHelpers(string? currentPath)
    {
        if (string.IsNullOrWhiteSpace(currentPath) || !CanManageCurrentHelper(currentPath))
        {
            return [];
        }

        string fullCurrent;
        string? dir;
        try
        {
            fullCurrent = Path.GetFullPath(currentPath);
            dir = Path.GetDirectoryName(fullCurrent);
        }
        catch
        {
            return [];
        }

        if (string.IsNullOrWhiteSpace(dir) || !Directory.Exists(dir))
        {
            return [];
        }

        var found = new List<string>();
        foreach (var file in Directory.GetFiles(dir, "RodTune-Helper*.exe"))
        {
            string full;
            try
            {
                full = Path.GetFullPath(file);
            }
            catch
            {
                continue;
            }

            if (full.Equals(fullCurrent, StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            if (!IsHelperFileName(full) || !IsVerifiedHelperExe(full))
            {
                continue;
            }

            found.Add(full);
        }

        return found;
    }

    public static int CleanupDuplicateHelpers(string? currentPath)
    {
        var deleted = 0;
        foreach (var file in FindDuplicateHelpers(currentPath))
        {
            try
            {
                File.Delete(file);
                deleted++;
            }
            catch
            {
                // A second running helper can keep its own file locked.
            }
        }

        return deleted;
    }
}
