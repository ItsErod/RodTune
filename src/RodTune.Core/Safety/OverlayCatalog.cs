namespace RodTune.Core.Safety;

public static class OverlayCatalog
{
    private static readonly (string Token, string Name, string Note)[] Apps =
    [
        ("nvsphelper64", "NVIDIA Share helper", "Dedicated NVIDIA overlay helper. Safe to close for this session if you tick it."),
        ("nvidia share", "NVIDIA Share helper", "Dedicated NVIDIA overlay helper. Safe to close for this session if you tick it."),
        ("nvidia overlay", "NVIDIA overlay helper", "Dedicated NVIDIA overlay helper. Safe to close for this session if you tick it."),
        ("amdrsserv", "AMD overlay helper", "Dedicated AMD overlay helper. Safe to close for this session if you tick it."),
        ("amdrssrcext", "AMD overlay helper", "Dedicated AMD overlay helper. Safe to close for this session if you tick it."),
        ("gamebar", "Xbox Game Bar overlay", "Xbox Game Bar overlay helper. Safe to close for this session if you tick it."),
        ("xboxgamebar", "Xbox Game Bar overlay", "Xbox Game Bar overlay helper. Safe to close for this session if you tick it."),
        ("discord", "Discord", "Turn off Discord's in-game overlay and hardware acceleration in Settings. RodTune does not close Discord."),
        ("overwolf", "Overwolf", "Overwolf is a user app. RodTune does not close it."),
        ("wallpaper64", "Wallpaper Engine", "Wallpaper Engine is a user app. RodTune does not close it."),
        ("wallpaper32", "Wallpaper Engine", "Wallpaper Engine is a user app. RodTune does not close it.")
    ];

    public static bool TryMatch(string? processName, out string name, out string note, out bool safeToClose)
    {
        name = "";
        note = "";
        safeToClose = false;
        if (string.IsNullOrWhiteSpace(processName) || AntiCheatGuard.IsProtected(processName))
        {
            return false;
        }

        var haystack = processName.ToLowerInvariant();
        foreach (var app in Apps)
        {
            if (haystack.Contains(app.Token, StringComparison.Ordinal))
            {
                name = app.Name;
                note = app.Note;
                safeToClose = OverlayClosePolicy.CanClose(processName);
                return true;
            }
        }

        return false;
    }
}
