using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Core.Privacy;

namespace RodTune.Core.Formatting;

public sealed class ReportPayload
{
    public string DisplayName { get; set; } = "";
    public string Kind { get; set; } = "scan";
    public int HealthScore { get; set; }
    public string HealthGrade { get; set; } = "";
    public string Cpu { get; set; } = "";
    public string Gpu { get; set; } = "";
    public string Ram { get; set; } = "";
    public string PowerPlan { get; set; } = "";
    public List<string> Monitors { get; set; } = [];
    public List<string> Issues { get; set; } = [];
    public List<string> AppliedFixes { get; set; } = [];
    public string ScannedAtUtc { get; set; } = "";
    public string DisplayStability { get; set; } = "";
}

public static class ReportPayloadFactory
{
    public static ReportPayload FromScan(ScanReport report, string? displayName, string kind)
    {
        var hw = report.Hardware;
        var payload = new ReportPayload
        {
            DisplayName = SanitizeName(displayName),
            Kind = kind is "updated" ? "updated" : "scan",
            HealthScore = report.HealthScore,
            HealthGrade = report.HealthGrade,
            Cpu = PrivacySanitizer.Sanitize($"{hw.CpuName} ({hw.CpuCores}c/{hw.CpuThreads}t)"),
            Gpu = PrivacySanitizer.Sanitize($"{hw.GpuName} ({hw.GpuVramGb:0} GB, driver {(string.IsNullOrWhiteSpace(hw.GpuDriverDisplay) ? hw.GpuDriverVersion : hw.GpuDriverDisplay)})"),
            Ram = PrivacySanitizer.Sanitize($"{hw.TotalRamGb:0.#} GB {hw.RamType} @ {(string.IsNullOrWhiteSpace(hw.RamSpeedDisplay) || hw.RamSpeedDisplay == "unknown speed" ? MemorySpeed.Format(hw.RamConfiguredMhz) : hw.RamSpeedDisplay)}{(hw.XmpLikelyOff ? " (XMP/EXPO likely off)" : "")}"),
            PowerPlan = PrivacySanitizer.Sanitize(hw.PowerPlanName),
            Monitors = hw.Monitors.Select(m => PrivacySanitizer.Sanitize($"{m.Name} {m.CurrentHz} Hz, max {m.MaxHz} Hz")).ToList(),
            Issues = report.Findings
                .Where(f => f.Severity is FindingSeverity.ActionNeeded or FindingSeverity.Warning)
                .OrderByDescending(f => f.Severity)
                .Take(8)
                .Select(f => PrivacySanitizer.Sanitize(f.Title))
                .ToList(),
            AppliedFixes = report.AppliedFixes.Select(PrivacySanitizer.Sanitize).ToList(),
            ScannedAtUtc = report.ScannedAtUtc.UtcDateTime.ToString("o"),
            DisplayStability = PrivacySanitizer.Sanitize($"TDR {report.DisplayStability.TdrCount}, NVIDIA {report.DisplayStability.NvidiaDriverErrorCount}, AMD {report.DisplayStability.AmdDriverErrorCount}, unexpected restarts {report.DisplayStability.KernelPowerCount}, latest hang {report.DisplayStability.MostRecentHangUtc ?? "none"}")
        };

        if (payload.Issues.Count == 0)
        {
            payload.Issues.Add("None. This PC looks healthy for gaming.");
        }

        return payload;
    }

    public static string SanitizeName(string? name)
    {
        var clean = PrivacySanitizer.Sanitize(name ?? "").Trim();
        if (clean.Length > 40)
        {
            clean = clean[..40];
        }

        return clean;
    }

    public static string ToMarkdown(ReportPayload payload)
    {
        var who = string.IsNullOrWhiteSpace(payload.DisplayName) ? "a friend" : payload.DisplayName;
        var lines = new List<string>
        {
            $"**RodTune report from {who}**",
            $"Health: {payload.HealthScore}/100 ({payload.HealthGrade})",
            $"CPU: {payload.Cpu}",
            $"GPU: {payload.Gpu}",
            $"RAM: {payload.Ram}",
            $"Power plan: {payload.PowerPlan}"
        };
        lines.AddRange(payload.Monitors.Select(m => $"Monitor: {m}"));
        lines.Add("");
        lines.Add("**Top issues**");
        lines.AddRange(payload.Issues.Select(i => $"- {i}"));
        lines.Add("");
        lines.Add("**Fixed this session**");
        if (payload.AppliedFixes.Count == 0)
        {
            lines.Add("- Nothing applied yet");
        }
        else
        {
            lines.AddRange(payload.AppliedFixes.Select(f => $"- {f}"));
        }

        return PrivacySanitizer.Sanitize(string.Join('\n', lines));
    }
}
