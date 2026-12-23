using RodTune.Core.Analysis;
using Xunit;

namespace RodTune.Tests;

public class HardwareRulesTests
{
    [Theory]
    [InlineData("DDR4", 2133, true)]
    [InlineData("DDR4", 2666, true)]
    [InlineData("DDR4", 3200, false)]
    [InlineData("DDR5", 4800, true)]
    [InlineData("DDR5", 6000, false)]
    public void XmpFlagMatchesJedecThresholds(string type, int mhz, bool expected)
    {
        Assert.Equal(expected, HardwareRules.IsXmpLikelyOff(type, mhz));
    }

    [Theory]
    [InlineData(60, 144, true)]
    [InlineData(144, 144, false)]
    [InlineData(60, 60, false)]
    [InlineData(120, 165, true)]
    public void MonitorFlagCatchesHighRefreshPanelsStuckLow(int current, int max, bool expected)
    {
        Assert.Equal(expected, HardwareRules.MonitorStuckAtLowRefresh(current, max));
    }

    [Fact]
    public void LowFreeSpaceUsesFifteenPercent()
    {
        Assert.True(HardwareRules.IsLowFreeSpace(14.9));
        Assert.False(HardwareRules.IsLowFreeSpace(15.0));
    }

    [Fact]
    public void DesktopBalancedPlanIsWeak()
    {
        Assert.True(HardwareRules.IsPowerPlanWeakForDesktop("Balanced", "381b4222-f694-41f0-9685-ff5bb260df2e", true));
        Assert.False(HardwareRules.IsPowerPlanWeakForDesktop("Balanced", "381b4222-f694-41f0-9685-ff5bb260df2e", false));
        Assert.False(HardwareRules.IsPowerPlanWeakForDesktop("High performance", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", true));
    }

    [Theory]
    [InlineData(15.92, 16)]
    [InlineData(11.9, 12)]
    [InlineData(7.8, 8)]
    [InlineData(23.7, 24)]
    public void VramRoundsToCommercialTiers(double gib, double expected)
    {
        Assert.Equal(expected, HardwareRules.RoundVramGb(gib));
    }

    [Fact]
    public void Bar1TotalDetectsModernReBar()
    {
        const string smi = """
            BAR1 Memory Usage
                Total                             : 16384 MiB
                Used                              : 12 MiB
                Free                              : 16372 MiB
            """;
        Assert.Equal(16384, HardwareRules.ParseBar1TotalMib(smi));
        Assert.True(HardwareRules.ClassifyReBarFromBar1Mib(16384, 16303));
        Assert.False(HardwareRules.ClassifyReBarFromBar1Mib(256, 16303));
    }

    [Fact]
    public void MostlyFineRigDoesNotScoreNearZero()
    {
        var findings = new[]
        {
            new RodTune.Core.Models.Finding { Severity = RodTune.Core.Models.FindingSeverity.Warning, BiosOnly = true, ScoreWeight = 5 },
            new RodTune.Core.Models.Finding { Severity = RodTune.Core.Models.FindingSeverity.Warning },
            new RodTune.Core.Models.Finding { Severity = RodTune.Core.Models.FindingSeverity.Good }
        };
        var score = RodTune.Core.Analysis.HealthScorer.Score(findings);
        Assert.True(score >= 80);
        Assert.Equal(RodTune.Core.Analysis.HealthScorer.Grade(score), score >= 90 ? "A" : "B");
    }

    [Fact]
    public void ScoreFloorKeepsANoisyScanAboveImplausibleLows()
    {
        var findings = Enumerable.Range(0, 20).Select(_ => new RodTune.Core.Models.Finding { Severity = RodTune.Core.Models.FindingSeverity.ActionNeeded });
        Assert.Equal(RodTune.Core.Analysis.HealthScorer.Floor, RodTune.Core.Analysis.HealthScorer.Score(findings));
    }

    [Fact]
    public void OldDriversAreOlderThanEighteenMonths()
    {
        var now = new DateTime(2026, 12, 23, 0, 0, 0, DateTimeKind.Utc);
        Assert.True(HardwareRules.DriverLooksOld(now.AddMonths(-19), now));
        Assert.False(HardwareRules.DriverLooksOld(now.AddMonths(-6), now));
    }
}
