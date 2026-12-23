namespace RodTune.Core.Safety;

public static class StartupPolicy
{
    private static readonly string[] LockedTokens =
    [
        "windows security",
        "securityhealth",
        "windows defender",
        "msmpeng",
        "smartscreen",
        "windefend",
        "windows\\system32",
        "windows\\syswow64",
        "microsoft\\windows defender"
    ];

    private static readonly string[] DriverTokens =
    [
        "driver",
        "nvlddmkm",
        "amdkmdag",
        "igfx"
    ];

    private static readonly string[] EssentialTokens =
    [
        "windows security",
        "securityhealth",
        "realtek",
        "audio",
        "nahimic",
        "nvidia",
        "nvcontainer",
        "nvbackend",
        "amd software",
        "radeon",
        "logitech",
        "lghub",
        "razer",
        "wooting",
        "keychron",
        "fan control",
        "fancontrol",
        "afterburner",
        "rtss",
        "rivatuner"
    ];

    public static bool IsLocked(string? name, string? command, string? publisher = null)
    {
        var haystack = $"{name} {command} {publisher}".ToLowerInvariant();
        if (string.IsNullOrWhiteSpace(haystack))
        {
            return false;
        }

        if (AntiCheatGuard.IsProtected(haystack))
        {
            return true;
        }

        if (LockedTokens.Any(token => haystack.Contains(token, StringComparison.Ordinal)))
        {
            return true;
        }

        return DriverTokens.Any(token => haystack.Contains(token, StringComparison.Ordinal)) &&
               haystack.Contains("windows", StringComparison.Ordinal);
    }

    public static bool IsEssential(string? name, string? command, string? publisher = null)
    {
        var haystack = $"{name} {command} {publisher}".ToLowerInvariant();
        return EssentialTokens.Any(token => haystack.Contains(token, StringComparison.Ordinal));
    }

    public static bool KeepByDefault(string? name, string? command, string? publisher = null)
    {
        if (IsLocked(name, command, publisher) || IsEssential(name, command, publisher))
        {
            return true;
        }

        return !StartupCatalog.TryMatchOffender(name, command, out _);
    }

    public static string FriendlyName(string? name, string? command)
    {
        if (StartupCatalog.TryMatchOffender(name, command, out var label))
        {
            return label;
        }

        if (IsEssential(name, command) && !string.IsNullOrWhiteSpace(name))
        {
            return name.Trim();
        }

        var tidy = TidyPackageName(name);
        if (tidy.StartsWith("electron.app.", StringComparison.OrdinalIgnoreCase))
        {
            tidy = tidy["electron.app.".Length..];
        }

        return tidy.Equals("SecurityHealth", StringComparison.OrdinalIgnoreCase) ? "Windows Security" : tidy;
    }

    private static readonly Dictionary<string, string> KnownPackages = new(StringComparer.OrdinalIgnoreCase)
    {
        ["Claude"] = "Claude",
        ["Microsoft.WindowsTerminal"] = "Windows Terminal",
        ["Microsoft.CommandPalette"] = "Command Palette",
        ["Microsoft.GamingApp"] = "Xbox",
        ["Microsoft.XboxGamingOverlay"] = "Xbox Game Bar",
        ["MSTeams"] = "Microsoft Teams",
        ["MicrosoftTeams"] = "Microsoft Teams",
        ["OpenAI.Codex"] = "Codex",
        ["LGElectronics.LGMonitorApp"] = "LG Monitor App",
        ["SpotifyAB.SpotifyMusic"] = "Spotify",
        ["Discord"] = "Discord",
        ["Microsoft.SkypeApp"] = "Skype",
        ["Microsoft.Todos"] = "Microsoft To Do",
        ["Microsoft.PowerToys"] = "PowerToys",
        ["NVIDIACorp.NVIDIAControlPanel"] = "NVIDIA Control Panel",
        ["electron.app.Grok Bot"] = "Grok Bot"
    };

    /// <summary>Turns package ids like Claude_pzs8sxrjxfjjc or Mozilla-Firefox-308046B0AF4A39CB into plain names.</summary>
    public static string TidyPackageName(string? name)
    {
        if (string.IsNullOrWhiteSpace(name))
        {
            return "Startup app";
        }

        var trimmed = name.Trim();
        var moz = System.Text.RegularExpressions.Regex.Match(trimmed, @"^Mozilla-([A-Za-z]+)-[0-9A-Fa-f]{8,}$");
        if (moz.Success)
        {
            return moz.Groups[1].Value;
        }

        var pkg = System.Text.RegularExpressions.Regex.Match(trimmed, @"^([A-Za-z0-9.\-]+)_([a-z0-9]{13})$");
        if (pkg.Success)
        {
            var family = pkg.Groups[1].Value;
            if (KnownPackages.TryGetValue(family, out var known))
            {
                return known;
            }

            var last = family.Contains('.') ? family[(family.LastIndexOf('.') + 1)..] : family;
            var spaced = System.Text.RegularExpressions.Regex.Replace(last, "(?<=[a-z])(?=[A-Z])", " ");
            return string.IsNullOrWhiteSpace(spaced) ? trimmed : spaced;
        }

        if (trimmed.EndsWith(".lnk", StringComparison.OrdinalIgnoreCase) || trimmed.EndsWith(".url", StringComparison.OrdinalIgnoreCase))
        {
            trimmed = trimmed[..^4];
        }

        return trimmed;
    }
}
