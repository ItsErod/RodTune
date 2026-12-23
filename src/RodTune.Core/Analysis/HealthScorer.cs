using RodTune.Core.Models;

namespace RodTune.Core.Analysis;

public static class HealthScorer
{
    public const int Floor = 25;

    public static int Score(IEnumerable<Finding> findings)
    {
        var score = 100;
        var biosDeduction = 0;
        foreach (var finding in findings)
        {
            if (finding.ScoreExempt)
            {
                continue;
            }

            var weight = finding.ScoreWeight > 0
                ? finding.ScoreWeight
                : finding.Severity switch
                {
                    FindingSeverity.ActionNeeded => 8,
                    FindingSeverity.Warning => 4,
                    FindingSeverity.Info => 1,
                    _ => 0
                };

            if (finding.BiosOnly)
            {
                biosDeduction += weight;
                continue;
            }

            score -= weight;
        }

        score -= Math.Min(biosDeduction, 10);
        if (score < Floor && findings.Any(f => f.Severity != FindingSeverity.Good))
        {
            score = Floor;
        }

        return Math.Clamp(score, 0, 100);
    }

    public static string Grade(int score) => score switch
    {
        >= 90 => "A",
        >= 80 => "B",
        >= 70 => "C",
        >= 60 => "D",
        _ => "F"
    };
}
