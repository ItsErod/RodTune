using System.Text;
using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Core.Privacy;

namespace RodTune.Core.Formatting;

public static class DiscordFormatter
{
    public static string Format(ScanReport report)
    {
        var hw = report.Hardware;
        var sb = new StringBuilder();
        sb.AppendLine("**RodTune scan**");
        sb.AppendLine($"Health: {report.HealthScore}/100 ({report.HealthGrade})");
        sb.AppendLine($"CPU: {hw.CpuName} ({hw.CpuCores}c/{hw.CpuThreads}t)");
        sb.AppendLine($"GPU: {hw.GpuName} ({hw.GpuVramGb:0.#} GB, driver {hw.GpuDriverVersion})");
        sb.AppendLine($"RAM: {hw.TotalRamGb:0.#} GB {hw.RamType} @ {(string.IsNullOrWhiteSpace(hw.RamSpeedDisplay) || hw.RamSpeedDisplay == "unknown speed" ? RodTune.Core.Analysis.MemorySpeed.Format(hw.RamConfiguredMhz) : hw.RamSpeedDisplay)}{(hw.XmpLikelyOff ? " (XMP/EXPO likely off)" : "")}");
        sb.AppendLine($"Power plan: {hw.PowerPlanName}");

        if (hw.Monitors.Count == 0)
        {
            sb.AppendLine("Monitor: none detected");
        }
        else
        {
            foreach (var monitor in hw.Monitors)
            {
                var flag = monitor.StuckBelowMax ? " (below max Hz)" : "";
                sb.AppendLine($"Monitor: {monitor.Name} {monitor.CurrentHz} Hz, max {monitor.MaxHz} Hz{flag}");
            }
        }

        sb.AppendLine($"Caches: {HardwareRules.FormatBytes(hw.Caches.TotalBytes)}");
        sb.AppendLine();
        sb.AppendLine("**Top issues**");

        var issues = report.Findings
            .Where(f => f.Severity is FindingSeverity.ActionNeeded or FindingSeverity.Warning)
            .OrderByDescending(f => f.Severity)
            .Take(8)
            .ToList();

        if (issues.Count == 0)
        {
            sb.AppendLine("- None. This PC looks healthy for gaming.");
        }
        else
        {
            foreach (var issue in issues)
            {
                sb.AppendLine($"- {issue.Title}");
            }
        }

        sb.AppendLine();
        sb.AppendLine("**Fixed this session**");
        if (report.AppliedFixes.Count == 0)
        {
            sb.AppendLine("- Nothing applied yet");
        }
        else
        {
            foreach (var fix in report.AppliedFixes)
            {
                sb.AppendLine($"- {fix}");
            }
        }

        sb.AppendLine();
        sb.AppendLine("RodTune: anti-cheat-safe scan, backups, and undo.");
        return PrivacySanitizer.Sanitize(sb.ToString().TrimEnd());
    }
}
