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

        return string.IsNullOrWhiteSpace(name) ? "Startup app" : name.Trim();
    }
}
