using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using Xunit;

namespace RodTune.Tests;

public class FairScoringTests
{
    [Theory]
    [InlineData(0, 1)]
    [InlineData(2, 1)]
    [InlineData(8, 0.5)]
    [InlineData(14, 0)]
    [InlineData(30, 0)]
    public void CrashCostFadesWithAge(double ageDays, double expected)
    {
        Assert.Equal(expected, CrashAgeWeight.Factor(ageDays), 3);
    }

    [Fact]
    public void CrashWeightUsesMostRecentEvent()
    {
        var now = new DateTimeOffset(2026, 12, 23, 18, 0, 0, TimeSpan.Zero);
        Assert.Equal(4, CrashAgeWeight.Weight(4, now.AddDays(-1).ToString("o"), now));
        Assert.Equal(2, CrashAgeWeight.Weight(4, now.AddDays(-8).ToString("o"), now));
        Assert.Equal(0, CrashAgeWeight.Weight(4, now.AddDays(-15).ToString("o"), now));
        Assert.Equal(4, CrashAgeWeight.Weight(4, null, now));
    }

    [Fact]
    public void ExemptFindingsDoNotCostPoints()
    {
        var findings = new List<Finding>
        {
            new() { Id = "startup", Severity = FindingSeverity.Warning },
            new() { Id = "overlays", Severity = FindingSeverity.Warning, ScoreExempt = true }
        };
        Assert.Equal(96, HealthScorer.Score(findings));
        findings[0].ScoreExempt = true;
        Assert.Equal(100, HealthScorer.Score(findings));
    }

    [Fact]
    public void AgedCrashWeightLowersTheDeduction()
    {
        var findings = new List<Finding>
        {
            new() { Id = "display-stability", Severity = FindingSeverity.Warning, ScoreWeight = 2 }
        };
        Assert.Equal(98, HealthScorer.Score(findings));
    }

    [Theory]
    [InlineData("Claude_pzs8sxrjxfjjc", "Claude")]
    [InlineData("Microsoft.WindowsTerminal_8wekyb3d8bbwe", "Windows Terminal")]
    [InlineData("Microsoft.GamingApp_8wekyb3d8bbwe", "Xbox")]
    [InlineData("Mozilla-Firefox-308046B0AF4A39CB", "Firefox")]
    [InlineData("KINETIC Tray.lnk", "KINETIC Tray")]
    [InlineData("OBS Replay Buffer", "OBS Replay Buffer")]
    public void PackageIdsGetFriendlyNames(string raw, string expected)
    {
        Assert.Equal(expected, StartupPolicy.TidyPackageName(raw));
    }

    [Fact]
    public void TeamsIsNotRenamedToSteam()
    {
        var app = new StartupApp { DisplayName = "MSTeams_8wekyb3d8bbwe", Command = "MSTeams_8wekyb3d8bbwe!TeamsTfwStartupTask" };
        StartupManager.Classify(app);
        Assert.NotEqual("Steam", app.DisplayName);
        Assert.Contains("Teams", app.DisplayName);
    }

    [Fact]
    public void SteamIsStillMatched()
    {
        Assert.True(StartupCatalog.TryMatchOffender("Steam", "\"C:\\Program Files (x86)\\Steam\\steam.exe\" -silent", out var label));
        Assert.Equal("Steam", label);
    }

    [Fact]
    public void OverlayKeepIsRemembered()
    {
        var root = Path.Combine(Path.GetTempPath(), "rodtune-tests-" + Guid.NewGuid().ToString("N"));
        try
        {
            var store = new OverlayKeepStore(root);
            Assert.Empty(store.Load());
            store.Save(["Discord", "discord", "NVIDIA Overlay"]);
            var again = new OverlayKeepStore(root).Load();
            Assert.Equal(2, again.Count);
            Assert.Contains("Discord", again);
        }
        finally
        {
            if (Directory.Exists(root)) Directory.Delete(root, true);
        }
    }
}
