namespace RodTune.Core.Safety;

public static class OverlayClosePolicy
{
    public static readonly string[] CloseAllowlist =
    [
        "nvsphelper64",
        "nvidia share",
        "nvidia overlay",
        "nvidia overlay.exe",
        "amdrsserv",
        "amdrssrcext",
        "gamebar",
        "gamebarftw",
        "xboxgamebar",
        "gamebarftserver"
    ];

    public static readonly string[] NeverClose =
    [
        "discord",
        "discordcanary",
        "discordptb",
        "discordsystemhelper",
        "steam",
        "steamwebhelper",
        "epicgameslauncher",
        "epicwebhelper",
        "battle.net",
        "battle.net helper",
        "eadesktop",
        "eabackgroundservice",
        "upc",
        "ubisoftconnect",
        "spotify",
        "chrome",
        "msedge",
        "firefox",
        "brave",
        "opera",
        "obs",
        "obs64",
        "lghub",
        "razer",
        "icue",
        "wallpaper32",
        "wallpaper64"
    ];

    public static bool CanClose(string? processName, bool hasVisibleMainWindow = false)
    {
        if (string.IsNullOrWhiteSpace(processName) || hasVisibleMainWindow)
        {
            return false;
        }

        if (AntiCheatGuard.IsProtected(processName) || IsNeverClose(processName))
        {
            return false;
        }

        var name = processName.Trim().ToLowerInvariant();
        return CloseAllowlist.Any(allowed => name.Equals(allowed, StringComparison.Ordinal) || name.Equals(allowed + ".exe", StringComparison.Ordinal));
    }

    public static bool IsNeverClose(string? processName)
    {
        if (string.IsNullOrWhiteSpace(processName))
        {
            return true;
        }

        var name = processName.Trim().ToLowerInvariant();
        return NeverClose.Any(token => name.Equals(token, StringComparison.Ordinal) || name.StartsWith(token, StringComparison.Ordinal));
    }

    public static bool IsDiscord(string? processName)
    {
        var name = processName?.Trim().ToLowerInvariant() ?? "";
        return name.StartsWith("discord", StringComparison.Ordinal);
    }
}
