using System.Globalization;

namespace RodTune.Core.Analysis;

/// <summary>
/// Crash history costs less as it ages. Events from the last 2 days count fully,
/// then the cost fades in a straight line to 0 at 14 days.
/// </summary>
public static class CrashAgeWeight
{
    public const double FullDays = 2;
    public const double ZeroDays = 14;

    public static double Factor(double ageDays)
    {
        if (ageDays <= FullDays)
        {
            return 1;
        }

        if (ageDays >= ZeroDays)
        {
            return 0;
        }

        return (ZeroDays - ageDays) / (ZeroDays - FullDays);
    }

    /// <summary>Weight for the most recent event of this kind, rounded to a whole point.</summary>
    public static int Weight(int baseWeight, string? mostRecentUtc, DateTimeOffset now)
    {
        if (string.IsNullOrWhiteSpace(mostRecentUtc) ||
            !DateTimeOffset.TryParse(mostRecentUtc, CultureInfo.InvariantCulture, DateTimeStyles.AssumeUniversal, out var when))
        {
            return baseWeight;
        }

        var ageDays = (now - when).TotalDays;
        return (int)Math.Round(baseWeight * Factor(ageDays), MidpointRounding.AwayFromZero);
    }
}
