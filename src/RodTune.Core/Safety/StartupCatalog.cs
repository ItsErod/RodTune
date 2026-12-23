namespace RodTune.Core.Safety;

public static class StartupCatalog
{
    private static readonly (string Token, string Label)[] Offenders =
    [
        ("riot client", "Riot Client"),
        ("riotclient", "Riot Client"),
        ("ituneshelper", "iTunes Helper"),
        ("itunes helper", "iTunes Helper"),
        ("unified remote", "Unified Remote"),
        ("unifiedremote", "Unified Remote"),
        ("onedrive", "Microsoft OneDrive"),
        ("epicgameslauncher", "Epic Games Launcher"),
        ("epic games launcher", "Epic Games Launcher"),
        ("eadm", "EA App"),
        ("eadesktop", "EA App"),
        ("ea desktop", "EA App"),
        ("ea app", "EA App"),
        ("origin", "EA App"),
        ("battle.net", "Battle.net"),
        ("battlenet", "Battle.net"),
        ("upc.exe", "Ubisoft Connect"),
        ("ubisoft connect", "Ubisoft Connect"),
        ("ubisoftconnect", "Ubisoft Connect"),
        ("steam", "Steam"),
        ("discordcanary", "Discord Canary"),
        ("discord canary", "Discord Canary"),
        ("discord", "Discord"),
        ("com.overwolf.curseforge", "CurseForge"),
        ("curseforge", "CurseForge"),
        ("electron.app.u.gg", "U.GG"),
        ("u.gg", "U.GG"),
        ("spotify", "Spotify"),
        ("skype", "Skype"),
        ("teams", "Microsoft Teams"),
        ("ccleaner", "CCleaner"),
        ("overwolf", "Overwolf"),
        ("wallpaper engine", "Wallpaper Engine"),
        ("wallpaper32", "Wallpaper Engine")
    ];

    public static bool TryMatchOffender(string? name, string? command, out string label)
    {
        label = "";
        var haystack = $"{name} {command}".ToLowerInvariant();
        if (string.IsNullOrWhiteSpace(haystack) || AntiCheatGuard.IsProtected(haystack) || StartupPolicy.IsEssential(name, command))
        {
            return false;
        }

        foreach (var (token, offenderLabel) in Offenders)
        {
            // Match whole words so "MSTeams" is not read as "Steam".
            if (System.Text.RegularExpressions.Regex.IsMatch(haystack, "(?<![a-z0-9])" + System.Text.RegularExpressions.Regex.Escape(token) + "(?![a-z0-9])")
                || (token.Length > 5 && haystack.Contains(token, StringComparison.Ordinal)))
            {
                label = offenderLabel;
                return true;
            }
        }

        return false;
    }
}
