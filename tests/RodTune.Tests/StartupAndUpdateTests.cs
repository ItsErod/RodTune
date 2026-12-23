using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using Xunit;

namespace RodTune.Tests;

public class StartupAndUpdateTests
{
    [Fact]
    public void CacheWarningStartsOnlyAboveTwentyFiveGigabytes()
    {
        var sixGb = (long)(6.0 * 1024 * 1024 * 1024);
        Assert.False(HardwareRules.CacheBloat(sixGb));
        Assert.False(HardwareRules.CacheBloat(HardwareRules.CacheWarningBytes));
        Assert.True(HardwareRules.CacheBloat(HardwareRules.CacheWarningBytes + 1));
    }

    [Fact]
    public void NormalCacheSizeDoesNotReduceScore()
    {
        var report = new ScanReport();
        report.Hardware.Caches.NvidiaDxCacheBytes = 3_710_000_000;
        report.Hardware.Caches.UserTempBytes = 2_290_000_000;
        ReportAnalyzer.Apply(report);

        var finding = Assert.Single(report.Findings, f => f.Id == "caches-ok");
        Assert.Equal(FindingSeverity.Good, finding.Severity);
        Assert.Equal(FixKind.CleanCaches, finding.Fix);
        Assert.Contains("normal size", finding.Title);
        Assert.Equal(100, HealthScorer.Score(report.Findings.Where(f => f.Id.StartsWith("caches"))));
    }

    [Fact]
    public void StartupApplyDisablesUncheckedAppsAndUndoRestoresThem()
    {
        var backend = new MemoryStartupBackend(
        [
            App("discord", "Discord", enabled: true, keep: false),
            App("lghub", "Logitech G HUB", enabled: true, keep: true),
            App("vanguard", "Riot Vanguard", enabled: true, keep: true, locked: true)
        ]);

        var applied = StartupManager.Apply(backend, ["lghub", "vanguard"], isAdmin: true);
        Assert.True(applied.Success);
        Assert.Equal(["Discord"], applied.DisabledNames);
        Assert.False(backend.List().Single(a => a.Id == "discord").Enabled);
        Assert.True(backend.List().Single(a => a.Id == "lghub").Enabled);
        Assert.True(backend.List().Single(a => a.Id == "vanguard").Enabled);

        backend.Restore(backend.Snapshot!);
        Assert.True(backend.List().Single(a => a.Id == "discord").Enabled);
    }

    [Fact]
    public void StartupApplyAsksForAdminWhenNeeded()
    {
        var backend = new MemoryStartupBackend(
        [
            new StartupApp { Id = "hklm", DisplayName = "Machine App", Enabled = true, RequiresAdmin = true, KeepByDefault = false }
        ]);

        var applied = StartupManager.Apply(backend, [], isAdmin: false);
        Assert.False(applied.Success);
        Assert.Contains("Machine App", applied.NeedsAdmin);
        Assert.True(backend.List().Single().Enabled);
    }

    [Fact]
    public void LockedStartupAppsCannotBeToggled()
    {
        var backend = new MemoryStartupBackend(
        [
            App("security", "Windows Security", enabled: true, keep: true, locked: true)
        ]);

        var result = StartupManager.SetEnabled(backend, "security", false, isAdmin: true);
        Assert.False(result.Success);
        Assert.True(backend.List().Single().Enabled);
    }

    [Fact]
    public void OverlayCloseAllowlistNeverIncludesUserAppsOrAntiCheat()
    {
        foreach (var allowed in OverlayClosePolicy.CloseAllowlist)
        {
            Assert.DoesNotContain("discord", allowed, StringComparison.OrdinalIgnoreCase);
            Assert.DoesNotContain("steam", allowed, StringComparison.OrdinalIgnoreCase);
            Assert.False(OverlayClosePolicy.IsNeverClose(allowed) && OverlayClosePolicy.CanClose(allowed));
        }

        foreach (var blocked in OverlayClosePolicy.NeverClose.Concat(["vgc", "EasyAntiCheat", "BEService", "FACEIT"]))
        {
            Assert.False(OverlayClosePolicy.CanClose(blocked));
        }

        Assert.False(OverlayClosePolicy.CanClose("Discord"));
        Assert.False(OverlayClosePolicy.CanClose("DiscordCanary"));
        Assert.False(OverlayClosePolicy.CanClose("DiscordPTB"));
        Assert.False(OverlayClosePolicy.CanClose("steam"));
        Assert.False(OverlayClosePolicy.CanClose("nvsphelper64", hasVisibleMainWindow: true));
        Assert.True(OverlayClosePolicy.CanClose("nvsphelper64"));
        Assert.False(OverlayCatalog.TryMatch("Discord", out _, out _, out var discordClose) && discordClose);
    }

    [Fact]
    public void VersionCompareAndHashVerification()
    {
        Assert.True(HelperUpdate.IsNewer("1.2.0", "v1.3.0"));
        Assert.False(HelperUpdate.IsNewer("1.3.0", "1.3.0"));
        Assert.False(HelperUpdate.IsNewer("1.3.0", "1.2.9"));

        var bytes = "helper"u8.ToArray();
        var hash = HelperUpdate.Sha256Hex(bytes);
        Assert.True(HelperUpdate.HashMatches(bytes, hash));
        Assert.True(HelperUpdate.HashMatches(bytes, hash + "  RodTune-Helper.exe"));
        Assert.False(HelperUpdate.HashMatches(bytes, new string('0', 64)));
        Assert.True(HelperUpdate.IsAllowedDownloadUrl("https://github.com/ItsErod/RodTune/releases/download/v1.3.0/RodTune-Helper.exe"));
        Assert.False(HelperUpdate.IsAllowedDownloadUrl("https://example.com/RodTune-Helper.exe"));
        Assert.False(HelperUpdate.IsAllowedDownloadUrl("http://github.com/ItsErod/RodTune/releases/download/v1.3.0/RodTune-Helper.exe"));
    }

    [Fact]
    public void IdleWatchWaitsWhileBusyAndSelfDeleteOnlyTargetsHelper()
    {
        var start = new DateTime(2026, 12, 23, 12, 0, 0, DateTimeKind.Utc);
        var idle = new IdleWatch(TimeSpan.FromHours(1), start);
        idle.BeginWork(start.AddMinutes(10));
        Assert.False(idle.ShouldExit(start.AddHours(2)));
        idle.EndWork(start.AddHours(2));
        Assert.False(idle.ShouldExit(start.AddHours(2).AddMinutes(59)));
        Assert.True(idle.ShouldExit(start.AddHours(3)));

        Assert.True(HelperSelfDelete.IsHelperExe(Path.Combine(Path.GetTempPath(), "RodTune-Helper.exe")));
        Assert.True(HelperSelfDelete.IsHelperFileName(Path.Combine(Path.GetTempPath(), "RodTune-Helper(1).exe")));
        Assert.True(HelperSelfDelete.IsHelperFileName(Path.Combine(Path.GetTempPath(), "RodTune-Helper (1).exe")));
        Assert.True(HelperSelfDelete.IsHelperFileName(Path.Combine(Path.GetTempPath(), "RodTune-Helper (2).exe")));
        Assert.False(HelperSelfDelete.IsHelperExe(Path.Combine(Path.GetTempPath(), "other.exe")));
        Assert.False(HelperSelfDelete.IsHelperFileName(Path.Combine(Path.GetTempPath(), "RodTune-HelperSetup.exe")));
        Assert.Null(HelperSelfDelete.DeleteCommand(Path.Combine(Path.GetTempPath(), "notes.txt")));
        Assert.Null(HelperSelfDelete.DeleteCommand(Path.Combine(Path.GetTempPath(), "RodTune-Helper(1).exe")));
        var command = HelperSelfDelete.FormatDeleteCommand(Path.Combine(Path.GetTempPath(), "RodTune-Helper(1).exe"));
        Assert.Contains("RodTune-Helper(1).exe", command);
        Assert.Contains("\"", command);
    }

    [Fact]
    public void RenamedHelperIdentityAndDuplicateCleanupStayStrict()
    {
        Assert.True(HelperSelfDelete.IsRodTuneIdentity(new HelperFileIdentity
        {
            ProductName = "RodTune",
            CompanyName = "RodTune",
            OriginalFilename = "RodTune-Helper.exe",
            FileDescription = "Quiet local helper for the RodTune web dashboard."
        }));
        Assert.False(HelperSelfDelete.IsRodTuneIdentity(new HelperFileIdentity
        {
            ProductName = "OtherApp",
            CompanyName = "OtherCo",
            OriginalFilename = "RodTune-Helper.exe"
        }));
        Assert.False(HelperSelfDelete.IsRodTuneIdentity(null));

        var dir = Path.Combine(Path.GetTempPath(), "rodtune-helper-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(dir);
        try
        {
            var current = Path.Combine(dir, "RodTune-Helper(1).exe");
            var duplicate = Path.Combine(dir, "RodTune-Helper.exe");
            var spaced = Path.Combine(dir, "RodTune-Helper (2).exe");
            var unrelated = Path.Combine(dir, "notes.exe");
            var spoofName = Path.Combine(dir, "RodTune-Helper (3).exe");
            File.WriteAllText(unrelated, "not a helper");
            File.WriteAllText(spoofName, "not a helper");

            if (OperatingSystem.IsWindows())
            {
                Assert.True(TryBuildRodTuneStub(dir, current));
                Assert.True(TryBuildRodTuneStub(dir, duplicate));
                Assert.True(TryBuildRodTuneStub(dir, spaced));
                Assert.True(HelperSelfDelete.IsVerifiedHelperExe(current));
                Assert.True(HelperSelfDelete.CanManageCurrentHelper(current));
                var delete = HelperSelfDelete.DeleteCommand(current);
                Assert.NotNull(delete);
                Assert.Contains("RodTune-Helper(1).exe", delete);

                var found = HelperSelfDelete.FindDuplicateHelpers(current);
                Assert.Contains(duplicate, found);
                Assert.Contains(spaced, found);
                Assert.DoesNotContain(current, found);
                Assert.DoesNotContain(unrelated, found);
                Assert.DoesNotContain(spoofName, found);

                Assert.Equal(2, HelperSelfDelete.CleanupDuplicateHelpers(current));
                Assert.True(File.Exists(current));
                Assert.False(File.Exists(duplicate));
                Assert.False(File.Exists(spaced));
                Assert.True(File.Exists(unrelated));
                Assert.True(File.Exists(spoofName));
            }
            else
            {
                File.WriteAllText(current, "not a helper");
                File.WriteAllText(duplicate, "not a helper");
                Assert.False(HelperSelfDelete.IsVerifiedHelperExe(current));
                Assert.Empty(HelperSelfDelete.FindDuplicateHelpers(current));
                Assert.Equal(0, HelperSelfDelete.CleanupDuplicateHelpers(current));
                Assert.True(File.Exists(duplicate));
            }
        }
        finally
        {
            try
            {
                Directory.Delete(dir, true);
            }
            catch
            {
                // Temp cleanup is best effort.
            }
        }
    }

    private static bool TryBuildRodTuneStub(string dir, string destination)
    {
        try
        {
            var work = Path.Combine(dir, "build-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(work);
            File.WriteAllText(Path.Combine(work, "stub.csproj"), """
                <Project Sdk="Microsoft.NET.Sdk">
                  <PropertyGroup>
                    <OutputType>Exe</OutputType>
                    <TargetFramework>net8.0</TargetFramework>
                    <AssemblyName>RodTune-Helper</AssemblyName>
                    <Product>RodTune</Product>
                    <Company>RodTune</Company>
                    <Version>1.3.1</Version>
                    <Description>Quiet local helper for the RodTune web dashboard.</Description>
                  </PropertyGroup>
                </Project>
                """);
            File.WriteAllText(Path.Combine(work, "Program.cs"), "System.Console.WriteLine(\"RodTune\");");
            var output = Path.Combine(work, "out");
            var start = new System.Diagnostics.ProcessStartInfo
            {
                FileName = "dotnet",
                Arguments = $"build \"{Path.Combine(work, "stub.csproj")}\" -c Release -o \"{output}\" --nologo",
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false
            };
            using var process = System.Diagnostics.Process.Start(start);
            if (process is null)
            {
                return false;
            }

            process.WaitForExit(120000);
            if (process.ExitCode != 0)
            {
                return false;
            }

            var built = Path.Combine(output, OperatingSystem.IsWindows() ? "RodTune-Helper.exe" : "RodTune-Helper");
            if (!File.Exists(built))
            {
                return false;
            }

            File.Copy(built, destination, true);
            return HelperSelfDelete.IsVerifiedHelperExe(destination);
        }
        catch
        {
            return false;
        }
    }

    [Fact]
    public void DisplayStabilityDatesAreFormattedWithoutRawIso()
    {
        var formatted = ReportAnalyzer.FormatStamp("2026-12-22T12:35:42Z");
        Assert.DoesNotContain("2026-12-22", formatted);
        Assert.DoesNotContain("..", formatted);
        Assert.Equal("none", ReportAnalyzer.FormatStamp(null));
    }

    private static StartupApp App(string id, string name, bool enabled, bool keep, bool locked = false) => new()
    {
        Id = id,
        DisplayName = name,
        Command = name,
        Enabled = enabled,
        KeepByDefault = keep,
        Locked = locked,
        IsProtected = locked
    };

    private sealed class MemoryStartupBackend : IStartupBackend
    {
        private readonly List<StartupApp> _apps;
        public StartupSnapshot? Snapshot { get; private set; }

        public MemoryStartupBackend(IEnumerable<StartupApp> apps) => _apps = apps.Select(Clone).ToList();

        public IReadOnlyList<StartupApp> List() => _apps.Select(Clone).ToList();

        public StartupSnapshot Capture() => new()
        {
            Entries = _apps.Select(app => new StartupSnapshotEntry { Id = app.Id, DisplayName = app.DisplayName, WasEnabled = app.Enabled }).ToList()
        };

        public void SaveSnapshot(StartupSnapshot snapshot) => Snapshot = snapshot;

        public void SetEnabled(StartupApp entry, bool enabled)
        {
            var app = _apps.Single(item => item.Id == entry.Id);
            app.Enabled = enabled;
        }

        public void Restore(StartupSnapshot snapshot)
        {
            foreach (var entry in snapshot.Entries)
            {
                var app = _apps.Single(item => item.Id == entry.Id);
                app.Enabled = entry.WasEnabled;
            }
        }

        private static StartupApp Clone(StartupApp app) => new()
        {
            Id = app.Id,
            DisplayName = app.DisplayName,
            Command = app.Command,
            Enabled = app.Enabled,
            KeepByDefault = app.KeepByDefault,
            Locked = app.Locked,
            IsProtected = app.IsProtected,
            RequiresAdmin = app.RequiresAdmin
        };
    }
}
