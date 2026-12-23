using RodTune.Core.Models;

namespace RodTune.Core.Analysis;

public static class HardwareRules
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

        // Unknown type: treat JEDEC-like desktop clocks as a likely profile miss.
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

    public static bool MonitorStuckAtLowRefresh(int currentHz, int maxHz)
    {
        if (maxHz >= 120 && currentHz > 0 && currentHz <= 60)
        {
            return true;
        }

        return maxHz >= 120 && currentHz > 0 && currentHz + 10 < maxHz;
    }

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

    public static bool CacheBloat(long totalBytes) => totalBytes >= 2L * 1024 * 1024 * 1024;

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
}
