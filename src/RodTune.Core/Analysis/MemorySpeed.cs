namespace RodTune.Core.Analysis;

/// <summary>
/// Memory speed helpers. Windows reports Win32_PhysicalMemory.Speed and ConfiguredClockSpeed
/// as the DDR data rate in MT/s (mega transfers per second), even though older docs label it MHz.
/// The real memory clock in MHz is half of the MT/s value because DDR transfers twice per clock.
/// Example: DDR4-3200 runs at 3200 MT/s, which is a 1600 MHz clock.
/// </summary>
public enum XmpState
{
    Unknown,
    On,
    Off
}

public sealed class RamStickInfo
{
    /// <summary>Win32_PhysicalMemory.ConfiguredClockSpeed, in MT/s. 0 means not reported.</summary>
    public int ConfiguredMts { get; set; }

    /// <summary>Win32_PhysicalMemory.Speed (SMBIOS rated speed), in MT/s. 0 means not reported.</summary>
    public int RatedMts { get; set; }

    public int SmbiosMemoryType { get; set; }
    public string PartNumber { get; set; } = "";
}

public sealed class RamSpeedSummary
{
    /// <summary>Lowest configured data rate across sticks, in MT/s. 0 means unknown.</summary>
    public int ConfiguredMts { get; set; }

    /// <summary>Rated data rate of the kit, in MT/s. 0 means unknown.</summary>
    public int RatedMts { get; set; }

    public string RamType { get; set; } = "Unknown";
    public XmpState Xmp { get; set; } = XmpState.Unknown;
    public string Display { get; set; } = "unknown";
}

public static class MemorySpeed
{
    /// <summary>
    /// Reads a rated DDR4 or DDR5 data rate from a module part number, for example TEAMGROUP-UD4-3200 or LD4U16G32C16LG.
    /// Returns 0 when no clear rating is present.
    /// </summary>
    public static int RatedFromPartNumber(string? partNumber, string ramType)
    {
        if (string.IsNullOrWhiteSpace(partNumber))
        {
            return 0;
        }

        var text = partNumber.ToUpperInvariant();
        var ddr5 = ramType.Contains("DDR5", StringComparison.OrdinalIgnoreCase);
        var candidates = ddr5
            ? new[] { 4800, 5200, 5600, 6000, 6200, 6400, 6600, 6800, 7000, 7200, 7600, 8000, 8200, 8400, 8800 }
            : new[] { 2133, 2400, 2666, 2800, 2933, 3000, 3200, 3333, 3466, 3600, 3733, 3866, 4000, 4133, 4266, 4400, 4600 };

        // Explicit four digit rate anywhere in the part number.
        foreach (var rate in candidates.OrderByDescending(c => c))
        {
            if (System.Text.RegularExpressions.Regex.IsMatch(text, $@"(?<![0-9]){rate}(?![0-9])"))
            {
                return rate;
            }
        }

        // Short codes such as G32 (DDR4-3200) or 60 (DDR5) are too ambiguous on their own, so skip them.
        return 0;
    }

    public static int ClockMhz(int mts) => mts > 0 ? (int)Math.Round(mts / 2d) : 0;

    /// <summary>Formats a data rate as "3200 MT/s (1600 MHz clock)". Never labels MT/s as MHz.</summary>
    public static string Format(int mts)
    {
        if (mts <= 0)
        {
            return "unknown speed";
        }

        return mts % 2 == 0
            ? $"{mts} MT/s ({mts / 2} MHz clock)"
            : $"{mts} MT/s ({mts / 2d:0.#} MHz clock)";
    }

    public static int JedecBaseMts(string ramType)
    {
        if (ramType.Contains("DDR5", StringComparison.OrdinalIgnoreCase))
        {
            return 4800;
        }

        if (ramType.Contains("DDR4", StringComparison.OrdinalIgnoreCase))
        {
            return 2133;
        }

        return 0;
    }

    /// <summary>Highest JEDEC standard rate for the type. At or below this, a profile is not needed to reach it.</summary>
    public static int JedecMaxMts(string ramType)
    {
        if (ramType.Contains("DDR5", StringComparison.OrdinalIgnoreCase))
        {
            return 4800;
        }

        if (ramType.Contains("DDR4", StringComparison.OrdinalIgnoreCase))
        {
            return 3200;
        }

        return 0;
    }

    public static RamSpeedSummary Summarize(IReadOnlyList<RamStickInfo> sticks)
    {
        var summary = new RamSpeedSummary();
        if (sticks.Count == 0)
        {
            summary.Display = "unknown speed";
            return summary;
        }

        var configured = sticks.Select(s => s.ConfiguredMts).Where(v => v > 0).ToList();
        // Mixed sticks run together at the lowest configured rate.
        summary.ConfiguredMts = configured.Count == 0 ? 0 : configured.Min();

        var typeCode = sticks.Select(s => s.SmbiosMemoryType).FirstOrDefault(t => t > 0);
        summary.RamType = HardwareRules.ClassifyRamType(typeCode, summary.ConfiguredMts);

        var rated = sticks.Select(s => s.RatedMts > 0 ? s.RatedMts : RatedFromPartNumber(s.PartNumber, summary.RamType)).Where(v => v > 0).ToList();
        // The kit is limited by its slowest rated stick.
        summary.RatedMts = rated.Count == 0 ? 0 : rated.Min();

        summary.Xmp = EvaluateXmp(summary.RamType, summary.ConfiguredMts, summary.RatedMts);
        summary.Display = Format(summary.ConfiguredMts);
        return summary;
    }

    public static XmpState EvaluateXmp(string ramType, int configuredMts, int ratedMts)
    {
        if (configuredMts <= 0)
        {
            return XmpState.Unknown;
        }

        if (ratedMts > 0)
        {
            if (configuredMts >= ratedMts)
            {
                return XmpState.On;
            }

            // Configured below the module rating. Only call it off when the configured rate is a
            // JEDEC base rate for the type; otherwise a manual setting could be in play.
            return configuredMts <= JedecMaxMts(ramType) || JedecMaxMts(ramType) == 0 ? XmpState.Off : XmpState.Unknown;
        }

        // No rating reported. Above the JEDEC base the profile must be on.
        // At or below the JEDEC base (DDR5 4800, DDR4 2666) the profile is off, same as earlier versions.
        if (ramType.Contains("DDR5", StringComparison.OrdinalIgnoreCase) && configuredMts <= 4800)
        {
            return XmpState.Off;
        }

        if (ramType.Contains("DDR4", StringComparison.OrdinalIgnoreCase) && configuredMts <= 2666)
        {
            return XmpState.Off;
        }

        var jedecBase = JedecBaseMts(ramType);
        if (jedecBase > 0 && configuredMts > jedecBase && ramType.Contains("DDR5", StringComparison.OrdinalIgnoreCase))
        {
            return XmpState.On;
        }

        if (ramType.Contains("DDR4", StringComparison.OrdinalIgnoreCase) && configuredMts > 2666)
        {
            return XmpState.On;
        }

        return XmpState.Unknown;
    }
}
