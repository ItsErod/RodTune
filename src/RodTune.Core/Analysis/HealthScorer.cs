using RodTune.Core.Models;

namespace RodTune.Core.Analysis;

public static class HealthScorer
{
    public static int Score(IEnumerable<Finding> findings)
    {
        var score = 100;
        foreach (var finding in findings)
        {
            score -= finding.Severity switch
            {
                FindingSeverity.ActionNeeded => 14,
                FindingSeverity.Warning => 7,
                FindingSeverity.Info => 2,
                _ => 0
            };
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
