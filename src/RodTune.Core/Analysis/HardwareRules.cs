using System.Globalization;
using System.Text.RegularExpressions;
using RodTune.Core.Models;

namespace RodTune.Core.Analysis;

public static partial class HardwareRules
{
    public static bool IsXmpLikelyOff(string ramType, int configuredMhz)
    {
        if (configuredMhz <= 0)
        {
            return false;
        }

        if (ramType.Contains("DDR5", StringComparison.OrdinalIgnoreCase))
        {
            return configuredMhz <= 4800;
        }

        if (ramType.Contains("DDR4", StringComparison.OrdinalIgnoreCase))
        {
            return configuredMhz <= 2666;
        }

        return configuredMhz <= 2666;
    }

    public static string ClassifyRamType(int smbiosMemoryType, int configuredMhz)
    {
        return smbiosMemoryType switch
        {
            26 => "DDR4",
            34 => "DDR5",
            24 => "DDR3",
            20 => "DDR",
            21 => "DDR2",
            _ => configuredMhz >= 4800 ? "DDR5" : configuredMhz > 0 ? "DDR4" : "Unknown"
        };
    }

    public static bool MonitorStuckBelowMax(int currentHz, int maxHz)
    {
        if (currentHz <= 0 || maxHz <= 0)
        {
            return false;
        }

        return currentHz + 1 < maxHz;
    }

    public static bool MonitorStuckAtLowRefresh(int currentHz, int maxHz) =>
        MonitorStuckBelowMax(currentHz, maxHz);

    public static bool IsLowFreeSpace(double freePercent) => freePercent < 15.0;

    public static bool IsPowerPlanWeakForDesktop(string planName, string planGuid, bool isDesktop)
    {
        if (!isDesktop)
        {
            return false;
        }

        var guid = planGuid.Trim().ToLowerInvariant();
        var name = planName.ToLowerInvariant();
        if (guid is "381b4222-f694-41f0-9685-ff5bb260df2e" or "a1841308-3541-4fab-bc81-f71556f20b4a")
        {
            return true;
        }

        return name.Contains("balanced") || name.Contains("power saver");
    }

    public static bool DriverLooksOld(DateTime? driverDate, DateTime utcNow)
    {
        if (driverDate is null)
        {
            return false;
        }

        return driverDate.Value < utcNow.AddMonths(-18);
    }

    public const long CacheWarningBytes = 25L * 1024 * 1024 * 1024;

    public static bool CacheBloat(long totalBytes) => totalBytes > CacheWarningBytes;

    public static string FormatBytes(long bytes)
    {
        if (bytes < 1024)
        {
            return $"{bytes} B";
        }

        double value = bytes;
        string[] units = ["KB", "MB", "GB", "TB"];
        var unit = -1;
        do
        {
            value /= 1024;
            unit++;
        } while (value >= 1024 && unit < units.Length - 1);

        return $"{value:0.##} {units[unit]}";
    }

    public static double BytesToMib(long bytes) => bytes / (1024d * 1024d);

    public static double RoundVramGb(double gib)
    {
        int[] tiers = [4, 6, 8, 10, 11, 12, 16, 20, 24, 32, 48];
        foreach (var tier in tiers)
        {
            if (Math.Abs(gib - tier) <= 0.5)
            {
                return tier;
            }
        }

        return Math.Round(gib, 1);
    }

    public static double? ParseBar1TotalMib(string? nvidiaSmiQuery)
    {
        if (string.IsNullOrWhiteSpace(nvidiaSmiQuery))
        {
            return null;
        }

        var section = Regex.Match(
            nvidiaSmiQuery,
            @"BAR1 Memory Usage\s*(.*?)(?:\r?\n\s*\r?\n|\r?\n[A-Z][^\r\n]*\r?\n|$)",
            RegexOptions.IgnoreCase | RegexOptions.Singleline);
        var haystack = section.Success ? section.Groups[1].Value : nvidiaSmiQuery;
        var total = Regex.Match(haystack, @"Total\s*:\s*([0-9]+(?:\.[0-9]+)?)\s*MiB", RegexOptions.IgnoreCase);
        if (!total.Success)
        {
            return null;
        }

        return double.Parse(total.Groups[1].Value, CultureInfo.InvariantCulture);
    }

    public static bool? ClassifyReBarFromBar1Mib(double bar1Mib, double vramMib)
    {
        if (bar1Mib <= 0)
        {
            return null;
        }

        if (bar1Mib >= 1024 || (vramMib > 0 && bar1Mib >= vramMib / 2d))
        {
            return true;
        }

        if (bar1Mib <= 512)
        {
            return false;
        }

        return null;
    }

    public static int NormalizeHz(int hz) => hz is > 1 ? hz : 0;

    public static int HzFromRational(uint numerator, uint denominator)
    {
        if (numerator == 0 || denominator == 0)
        {
            return 0;
        }

        return (int)Math.Round(numerator / (double)denominator);
    }
}
