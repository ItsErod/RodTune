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

    [Fact]
    public void OldDriversAreOlderThanEighteenMonths()
    {
        var now = new DateTime(2026, 12, 23, 0, 0, 0, DateTimeKind.Utc);
        Assert.True(HardwareRules.DriverLooksOld(now.AddMonths(-19), now));
        Assert.False(HardwareRules.DriverLooksOld(now.AddMonths(-6), now));
    }
}
