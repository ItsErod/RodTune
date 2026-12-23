using RodTune.Core.Analysis;
using RodTune.Core.Safety;
using Xunit;

namespace RodTune.Tests;

public class MemorySpeedTests
{
    private static RamStickInfo Stick(int configured, int rated, int type, string part = "") =>
        new() { ConfiguredMts = configured, RatedMts = rated, SmbiosMemoryType = type, PartNumber = part };

    [Fact]
    public void Ddr4_3200_XmpOn_ReadsConfiguredEqualsRated()
    {
        var summary = MemorySpeed.Summarize([Stick(3200, 3200, 26, "TEAMGROUP-UD4-3200"), Stick(3200, 3200, 26, "LD4U16G32C16LG")]);
        Assert.Equal(3200, summary.ConfiguredMts);
        Assert.Equal("DDR4", summary.RamType);
        Assert.Equal(XmpState.On, summary.Xmp);
        Assert.Equal("3200 MT/s (1600 MHz clock)", summary.Display);
    }

    [Theory]
    [InlineData(2133)]
    [InlineData(2400)]
    public void Ddr4_3200_XmpOff_ConfiguredAtJedec(int configured)
    {
        var summary = MemorySpeed.Summarize([Stick(configured, 3200, 26)]);
        Assert.Equal(XmpState.Off, summary.Xmp);
        Assert.Equal(configured == 2133 ? "2133 MT/s (1066.5 MHz clock)" : $"{configured} MT/s ({configured / 2} MHz clock)", summary.Display);
    }

    [Fact]
    public void Ddr5_6000_IsOn_And_4800_RatedHigher_IsOff()
    {
        var on = MemorySpeed.Summarize([Stick(6000, 6000, 34)]);
        Assert.Equal("DDR5", on.RamType);
        Assert.Equal(XmpState.On, on.Xmp);
        Assert.Equal("6000 MT/s (3000 MHz clock)", on.Display);

        var off = MemorySpeed.Summarize([Stick(4800, 6000, 34)]);
        Assert.Equal(XmpState.Off, off.Xmp);
        Assert.Equal("4800 MT/s (2400 MHz clock)", off.Display);
    }

    [Fact]
    public void MixedSticksUseLowestConfigured()
    {
        var summary = MemorySpeed.Summarize([Stick(3200, 3200, 26), Stick(2400, 3200, 26)]);
        Assert.Equal(2400, summary.ConfiguredMts);
        Assert.Equal(XmpState.Off, summary.Xmp);
    }

    [Fact]
    public void MissingConfiguredIsUnknownAndNotGuessed()
    {
        var summary = MemorySpeed.Summarize([Stick(0, 3200, 26)]);
        Assert.Equal(0, summary.ConfiguredMts);
        Assert.Equal(XmpState.Unknown, summary.Xmp);
        Assert.Equal("unknown speed", summary.Display);
        Assert.Equal(XmpState.Unknown, MemorySpeed.Summarize([]).Xmp);
    }

    [Fact]
    public void PartNumberGivesRatingWhenSmbiosSpeedMissing()
    {
        Assert.Equal(3200, MemorySpeed.RatedFromPartNumber("TEAMGROUP-UD4-3200", "DDR4"));
        Assert.Equal(0, MemorySpeed.RatedFromPartNumber("LD4U16G32C16LG", "DDR4"));
        var summary = MemorySpeed.Summarize([Stick(2400, 0, 26, "TEAMGROUP-UD4-3200")]);
        Assert.Equal(3200, summary.RatedMts);
        Assert.Equal(XmpState.Off, summary.Xmp);
    }

    [Fact]
    public void ClockIsHalfTheDataRate()
    {
        Assert.Equal(1600, MemorySpeed.ClockMhz(3200));
        Assert.Equal(1066, MemorySpeed.ClockMhz(2133));
    }
}

public class WindowsSearchPlanTests
{
    [Theory]
    [InlineData(19045, WindowsFamily.Windows10)]
    [InlineData(21999, WindowsFamily.Windows10)]
    [InlineData(22000, WindowsFamily.Windows11)]
    [InlineData(26300, WindowsFamily.Windows11)]
    public void FamilyComesFromBuildNumber(int build, WindowsFamily expected)
    {
        Assert.Equal(expected, WindowsSearchPlan.FamilyFromBuild(build));
    }

    [Fact]
    public void ProcessAndPackageMatchTheWindowsVersion()
    {
        Assert.Equal("SearchHost", WindowsSearchPlan.SearchProcessName(WindowsFamily.Windows11));
        Assert.Equal("SearchApp", WindowsSearchPlan.SearchProcessName(WindowsFamily.Windows10));
        Assert.Equal("MicrosoftWindows.Client.CBS", WindowsSearchPlan.SearchPackageName(WindowsFamily.Windows11));
        Assert.Equal("Microsoft.Windows.Search", WindowsSearchPlan.SearchPackageName(WindowsFamily.Windows10));
    }

    [Fact]
    public void BingFixOnlyOnWindows10()
    {
        Assert.True(WindowsSearchPlan.UsesBingPanelFix(WindowsFamily.Windows10));
        Assert.False(WindowsSearchPlan.UsesBingPanelFix(WindowsFamily.Windows11));
        Assert.Contains(WindowsSearchPlan.RepairSteps(WindowsFamily.Windows10), s => s.Contains("BingSearchEnabled"));
        Assert.DoesNotContain(WindowsSearchPlan.RepairSteps(WindowsFamily.Windows11), s => s.Contains("BingSearchEnabled"));
        Assert.Contains(WindowsSearchPlan.RepairSteps(WindowsFamily.Windows11), s => s.Contains("SearchHost"));
        Assert.Contains(WindowsSearchPlan.RepairSteps(WindowsFamily.Windows10), s => s.Contains("Microsoft.Windows.Search"));
    }

    [Fact]
    public void DetectsStoppedServiceAndBingPanel()
    {
        var bad = WindowsSearchPlan.Assess(new WindowsSearchSnapshot { Family = WindowsFamily.Windows10, ServiceRunning = false, BingSearchEnabled = 1 });
        Assert.True(bad.ProblemFound);
        Assert.Equal(2, bad.Problems.Count);

        var win11Bing = WindowsSearchPlan.Assess(new WindowsSearchSnapshot { Family = WindowsFamily.Windows11, ServiceRunning = true, BingSearchEnabled = 1 });
        Assert.False(win11Bing.ProblemFound);

        var ok = WindowsSearchPlan.Assess(new WindowsSearchSnapshot { Family = WindowsFamily.Windows11, ServiceRunning = true, ServiceStart = 2 });
        Assert.False(ok.ProblemFound);
        Assert.Contains("Repair Windows Search", ok.Summary);
    }
}
