namespace RodTune.Core.Safety;

public static class OverlayCatalog
{
    private static readonly (string Token, string Name, string Note, bool SafeToClose)[] Apps =
    [
        ("overwolf", "Overwolf", "Overwolf overlays and companion apps can hitch frame times. Safe to close while gaming.", true),
        ("wallpaper32", "Wallpaper Engine", "Animated wallpapers use GPU time in the background. Safe to pause or close while gaming.", true),
        ("wallpaper64", "Wallpaper Engine", "Animated wallpapers use GPU time in the background. Safe to pause or close while gaming.", true),
        ("icue", "Corsair iCUE", "iCUE is usually safe to close after lighting is set. Close it if you see hitching.", true),
        ("armourycrate", "Armoury Crate", "Armoury Crate and its lighting service can sit on the CPU. Safe to close while gaming if you do not need the overlay.", true),
        ("lightingservice", "ASUS Lighting Service", "ASUS lighting helpers can wake the CPU. Safe to close while gaming.", true),
        ("razer", "Razer Synapse", "Synapse is usually safe to close after DPI is set.", true),
        ("nzxt cam", "NZXT CAM", "CAM polling can hitch some systems. Safe to close while gaming.", true),
        ("nzxtcam", "NZXT CAM", "CAM polling can hitch some systems. Safe to close while gaming.", true),
        ("gcc", "Gigabyte Control Center", "Gigabyte Control Center is safe to close while gaming if you do not need it.", true),
        ("gigabytecontrolcenter", "Gigabyte Control Center", "Gigabyte Control Center is safe to close while gaming if you do not need it.", true),
        ("msi center", "MSI Center", "MSI Center is safe to close while gaming if you do not need it.", true),
        ("msicenter", "MSI Center", "MSI Center is safe to close while gaming if you do not need it.", true),
        ("steelseries", "SteelSeries GG", "SteelSeries GG Moments capture can hitch. Safe to close the overlay while gaming.", true),
        ("medal", "Medal", "Medal clip capture can hitch 1% lows. Safe to close while gaming.", true),
        ("nvidia overlay", "NVIDIA App Overlay", "The NVIDIA overlay hooks every frame. Safe to disable while gaming.", true),
        ("nvidia share", "NVIDIA Share", "NVIDIA Share capture can hitch. Safe to close while gaming.", true),
        ("discord", "Discord", "Discord is usually fine, but Hardware Overlay can hitch. Turn the overlay off if frames feel uneven.", true)
    ];

    public static bool TryMatch(string? processName, out string name, out string note, out bool safeToClose)
    {
        name = "";
        note = "";
        safeToClose = true;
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
                safeToClose = app.SafeToClose;
                return true;
            }
        }

        return false;
    }
}
