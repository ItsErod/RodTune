using RodTune.Core.Formatting;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Core.Security;
using Xunit;

namespace RodTune.Tests;

public class SecurityAndReportTests
{
    [Theory]
    [InlineData("https://rodtune.erod.dev", true)]
    [InlineData("http://localhost:5173", true)]
    [InlineData("http://127.0.0.1:4173", true)]
    [InlineData("https://evil.example", false)]
    [InlineData("http://localhost.evil.com", false)]
    public void OriginAllowlistMatchesSiteAndLocalhost(string origin, bool expected)
    {
        Assert.Equal(expected, OriginAllowlist.IsAllowed(origin));
    }

    [Fact]
    public void PairingCodeIsSixSafeCharacters()
    {
        var code = Pairing.CreateCode();
        Assert.Equal(6, code.Length);
        Assert.DoesNotContain("0", code);
        Assert.DoesNotContain("O", code);
        Assert.True(Pairing.FixedEquals(code, code));
        Assert.False(Pairing.FixedEquals(code, "XXXXXX"));
    }

    [Fact]
    public void BiosVendorDetectsAsusAndOem()
    {
        Assert.Equal("asus", BiosCatalog.DetectVendor("ASUSTeK COMPUTER INC.", "ROG STRIX B650"));
        Assert.Equal("lenovo", BiosCatalog.DetectVendor("LENOVO", "Legion"));
        Assert.Equal("dell", BiosCatalog.DetectVendor("Dell Inc.", "Alienware"));
        Assert.Equal("hp", BiosCatalog.DetectVendor("HP", "OMEN"));
        Assert.Equal("acer", BiosCatalog.DetectVendor("Acer", "Predator"));
        Assert.Equal("asus", BiosCatalog.DetectVendor("ASUSTeK COMPUTER INC.", "TUF GAMING"));
        Assert.Contains("Del", BiosCatalog.BiosKey("msi"));
        Assert.Contains(BiosCatalog.GuidesFor("xmp"), g => g.Id == "msi");
    }

    [Fact]
    public void GameAndOverlayCatalogsMatchKnownNames()
    {
        Assert.True(GameCatalog.TryMatch("VALORANT", out var id, out var name));
        Assert.Equal("valorant", id);
        Assert.Equal("Valorant", name);
        Assert.Contains(GameCatalog.TipsFor("fortnite"), tip => tip.Contains("Pre-download Streamed Assets"));
        Assert.Contains(GameCatalog.TipsFor("fortnite"), tip => tip.Contains("Realtek Gaming 2.5GbE"));
        Assert.True(OverlayCatalog.TryMatch("wallpaper64", out var overlay, out _, out var safe));
        Assert.Equal("Wallpaper Engine", overlay);
        Assert.False(safe);
        Assert.False(OverlayCatalog.TryMatch("vgc", out _, out _, out _));
    }

    [Fact]
    public void ReportPayloadStripsPrivatePaths()
    {
        var report = new ScanReport
        {
            HealthScore = 70,
            HealthGrade = "C",
            Hardware = new HardwareSnapshot
            {
                CpuName = @"AMD Ryzen 7 C:\Users\Ethan\secret",
                CpuCores = 8,
                CpuThreads = 16,
                GpuName = "NVIDIA GeForce RTX 4070",
                GpuVramGb = 12,
                GpuDriverVersion = "32.0.15.6094",
                TotalRamGb = 32,
                RamType = "DDR5",
                RamConfiguredMhz = 6000,
                PowerPlanName = "High performance"
            }
        };

        var payload = ReportPayloadFactory.FromScan(report, "Cam", "scan");
        Assert.Equal("Cam", payload.DisplayName);
        Assert.DoesNotContain("Ethan", payload.Cpu);
        Assert.Contains("Ryzen", payload.Cpu);
        var markdown = ReportPayloadFactory.ToMarkdown(payload);
        Assert.DoesNotContain(@"C:\Users\Ethan", markdown);
    }
}
