using RodTune.Core.Analysis;
using Xunit;
using RodTune.Core.Formatting;
using RodTune.Core.Models;
using RodTune.Core.Privacy;
using RodTune.Core.Safety;

namespace RodTune.Tests;

public class ReportAndDiscordTests
{
    [Fact]
    public void AnalyzerFlagsJedecRamStuckMonitorAndGameDvr()
    {
        var report = SampleReport();
        ReportAnalyzer.Apply(report);

        Assert.Contains(report.Findings, f => f.Id == "xmp" && f.Severity == FindingSeverity.Warning && f.BiosOnly);
        Assert.Contains(report.Findings, f => f.Title.Contains("refresh rate") && f.Severity == FindingSeverity.ActionNeeded);
        Assert.Contains(report.Findings, f => f.Id == "game-dvr");
        Assert.Contains(report.Guides, g => g.Id == "guide-xmp");
        Assert.Contains(report.Guides, g => g.Id == "guide-ryzen");
        Assert.InRange(report.HealthScore, 0, 89);
        Assert.False(string.IsNullOrWhiteSpace(report.HealthGrade));
    }

    [Fact]
    public void DiscordSummaryOmitsPrivatePathsAndUserNames()
    {
        var report = SampleReport();
        report.Hardware.CpuName = @"AMD Ryzen 7 7800X3D C:\Users\Ethan\secret";
        ReportAnalyzer.Apply(report);
        report.AppliedFixes.Add("Enabled Game Mode");

        var markdown = DiscordFormatter.Format(report);
        Assert.Contains("**RodTune scan**", markdown);
        Assert.Contains("Ryzen", markdown);
        Assert.Contains("Enabled Game Mode", markdown);
        Assert.DoesNotContain(@"C:\Users\Ethan", markdown);
        Assert.DoesNotContain("Ethan", markdown);
        Assert.Contains(@"C:\Users\<user>", markdown);
    }

    [Fact]
    public void PrivacySanitizerRedactsUserPathsAndIps()
    {
        var clean = PrivacySanitizer.Sanitize(@"See C:\Users\Ethan\Documents and 192.168.1.20");
        Assert.DoesNotContain("Ethan", clean);
        Assert.DoesNotContain("192.168.1.20", clean);
    }

    [Fact]
    public void AntiCheatNamesAreProtectedAndNeverStartupOffenders()
    {
        Assert.True(AntiCheatGuard.IsProtected("vgc"));
        Assert.True(AntiCheatGuard.IsProtected("EasyAntiCheat_EOS"));
        Assert.True(AntiCheatGuard.IsProtected("BEService"));
        Assert.False(StartupCatalog.TryMatchOffender("vgtray", "C:\\Riot Vanguard\\vgtray.exe", out _));
        Assert.True(StartupCatalog.TryMatchOffender("OneDrive", "OneDrive.exe", out var label));
        Assert.Equal("Microsoft OneDrive", label);
    }

    [Fact]
    public void BackupJsonRoundTrips()
    {
        var record = new BackupRecord
        {
            FixId = "enable-game-mode",
            Description = "Enable Windows Game Mode",
            Registry =
            [
                new RegistryBackupEntry
                {
                    Hive = "HKCU",
                    Path = @"Software\Microsoft\GameBar",
                    Name = "AutoGameModeEnabled",
                    Kind = "DWord",
                    Existed = true,
                    Value = "0"
                }
            ]
        };

        var restored = BackupSerializer.FromJson(BackupSerializer.ToJson(record));
        Assert.Equal(record.FixId, restored.FixId);
        Assert.Single(restored.Registry);
        Assert.Equal("0", restored.Registry[0].Value);
    }

    [Fact]
    public void HealthScoreDropsForActionNeededFindings()
    {
        var findings = new[]
        {
            new Finding { Severity = FindingSeverity.ActionNeeded },
            new Finding { Severity = FindingSeverity.Warning },
            new Finding { Severity = FindingSeverity.Good }
        };

        Assert.Equal(88, HealthScorer.Score(findings));
        Assert.Equal("C", HealthScorer.Grade(79));
        Assert.Equal("A", HealthScorer.Grade(95));
    }

    private static ScanReport SampleReport()
    {
        return new ScanReport
        {
            Hardware = new HardwareSnapshot
            {
                CpuName = "AMD Ryzen 7 7800X3D",
                CpuCores = 8,
                CpuThreads = 16,
                IsRyzen = true,
                IsX3D = true,
                IsDesktop = true,
                PowerPlanName = "Balanced",
                PowerPlanGuid = "381b4222-f694-41f0-9685-ff5bb260df2e",
                TotalRamGb = 32,
                RamStickCount = 2,
                RamConfiguredMhz = 4800,
                RamType = "DDR5",
                GpuName = "NVIDIA GeForce RTX 4070",
                GpuVramGb = 12,
                GpuDriverVersion = "32.0.15.6094",
                GpuDriverDate = "2025-01-01",
                ResizableBarStatus = "Unknown",
                Monitors =
                [
                    new MonitorInfo { Name = "Main", CurrentHz = 60, MaxHz = 165 }
                ],
                Drives =
                [
                    new DriveInfoSnapshot { Letter = "C:", FreePercent = 40, TotalGb = 1000, FreeGb = 400, IsSystemDrive = true }
                ]
            },
            Windows = new WindowsGamingSnapshot
            {
                GameModeEnabled = true,
                HagsEnabled = true,
                GameDvrEnabled = true,
                MouseAccelerationEnabled = false,
                DefenderExclusionsReadable = true
            }
        };
    }
}
