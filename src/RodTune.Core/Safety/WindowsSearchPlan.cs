namespace RodTune.Core.Safety;

public enum WindowsFamily
{
    Windows10,
    Windows11
}

public sealed class WindowsSearchSnapshot
{
    public WindowsFamily Family { get; set; }
    public int Build { get; set; }

    /// <summary>Service start value from HKLM Services\WSearch Start: 2 auto, 3 manual, 4 disabled. Null if unknown.</summary>
    public int? ServiceStart { get; set; }
    public bool? ServiceRunning { get; set; }

    /// <summary>True if the search UI process exists, false if missing, null if unknown.</summary>
    public bool? SearchProcessRunning { get; set; }
    public bool? SearchProcessResponding { get; set; }

    /// <summary>True if the search app package is installed for this user.</summary>
    public bool? PackageInstalled { get; set; }

    public int? BingSearchEnabled { get; set; }
    public int? CortanaConsent { get; set; }
}

public sealed class WindowsSearchAssessment
{
    public bool ProblemFound { get; set; }
    public List<string> Problems { get; set; } = [];
    public string Summary { get; set; } = "";
}

public static class WindowsSearchPlan
{
    public const int Windows11FirstBuild = 22000;

    public static WindowsFamily FamilyFromBuild(int build) =>
        build >= Windows11FirstBuild ? WindowsFamily.Windows11 : WindowsFamily.Windows10;

    public static string SearchProcessName(WindowsFamily family) =>
        family == WindowsFamily.Windows11 ? "SearchHost" : "SearchApp";

    public static string SearchPackageName(WindowsFamily family) =>
        family == WindowsFamily.Windows11 ? "MicrosoftWindows.Client.CBS" : "Microsoft.Windows.Search";

    /// <summary>The Bing panel blank search issue and its registry fix apply to Windows 10 only.</summary>
    public static bool UsesBingPanelFix(WindowsFamily family) => family == WindowsFamily.Windows10;

    public static List<string> RepairSteps(WindowsFamily family)
    {
        var steps = new List<string>
        {
            "End " + SearchProcessName(family) + ".exe so Windows Search relaunches",
            "Set the Windows Search service to Automatic (Delayed Start) and start it",
            "Re-register the " + SearchPackageName(family) + " search package"
        };

        if (UsesBingPanelFix(family))
        {
            steps.Add("Set BingSearchEnabled to 0 (Windows 10 blank search panel fix)");
        }

        steps.Add("Restart Windows Explorer");
        return steps;
    }

    public static WindowsSearchAssessment Assess(WindowsSearchSnapshot snap)
    {
        var result = new WindowsSearchAssessment();
        var familyName = snap.Family == WindowsFamily.Windows11 ? "Windows 11" : "Windows 10";

        if (snap.ServiceStart == 4)
        {
            result.Problems.Add("The Windows Search service is disabled.");
        }

        if (snap.ServiceRunning == false)
        {
            result.Problems.Add("The Windows Search service is not running.");
        }

        if (snap.SearchProcessRunning == true && snap.SearchProcessResponding == false)
        {
            result.Problems.Add(SearchProcessName(snap.Family) + ".exe is not responding.");
        }

        if (snap.PackageInstalled == false)
        {
            result.Problems.Add("The " + SearchPackageName(snap.Family) + " search package is missing for this user.");
        }

        if (UsesBingPanelFix(snap.Family) && snap.BingSearchEnabled == 1)
        {
            result.Problems.Add("Bing web results are on in Windows 10 search, which can leave the search panel blank.");
        }

        result.ProblemFound = result.Problems.Count > 0;
        result.Summary = result.ProblemFound
            ? string.Join(" ", result.Problems)
            : familyName + " search looks normal from here. If search still opens blank or does nothing, run Repair Windows Search.";
        return result;
    }
}
