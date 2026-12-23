namespace RodTune.Core.Safety;

public static class StartupCatalog
{
    private static readonly (string Token, string Label)[] Offenders =
    [
        ("riot client", "Riot Client"),
        ("riotclient", "Riot Client"),
        ("lghub", "Logitech G HUB"),
        ("logitech gaming", "Logitech G HUB"),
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
        ("wallpaper32", "Wallpaper Engine"),
        ("razer synapse", "Razer Synapse"),
        ("razeraxon", "Razer Synapse"),
        ("icue", "Corsair iCUE"),
        ("corsair", "Corsair iCUE"),
        ("steelseries", "SteelSeries GG"),
        ("nzxt cam", "NZXT CAM"),
        ("armoury crate", "Armoury Crate"),
        ("armourycrate", "Armoury Crate"),
        ("nvidia app", "NVIDIA App"),
        ("nvbackend", "NVIDIA App"),
        ("geforce experience", "NVIDIA App")
    ];

    public static bool TryMatchOffender(string? name, string? command, out string label)
    {
        label = "";
        var haystack = $"{name} {command}".ToLowerInvariant();
        if (string.IsNullOrWhiteSpace(haystack) || AntiCheatGuard.IsProtected(haystack))
        {
            return false;
        }

        foreach (var (token, offenderLabel) in Offenders)
        {
            if (haystack.Contains(token, StringComparison.Ordinal))
            {
                label = offenderLabel;
                return true;
            }
        }

        return false;
    }
}
