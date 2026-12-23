namespace RodTune.Core.Safety;

/// <summary>
/// Names RodTune must never disable, stop, or rewrite. Anti-cheat services stay untouched.
/// </summary>
public static class AntiCheatGuard
{
    private static readonly string[] ProtectedTokens =
    [
        "vanguard",
        "vgk",
        "vgc",
        "vgtray",
        "easyanticheat",
        "easy anti-cheat",
        "eac",
        "beservice",
        "bedaisy",
        "battleye",
        "battl eye",
        "faceit",
        "javelin",
        "ricochet",
        "atvi-randgrid",
        "randgrid",
        "mhyprot",
        "nprotect",
        "xigncode",
        "punkbuster",
        "pnkbstra",
        "equ8",
        "wellbia",
        "xhunter",
        "gameguard"
    ];

    public static bool IsProtected(string? text)
    {
        if (string.IsNullOrWhiteSpace(text))
        {
            return false;
        }

        var haystack = text.ToLowerInvariant();
        foreach (var token in ProtectedTokens)
        {
            if (haystack.Contains(token, StringComparison.Ordinal))
            {
                return true;
            }
        }

        return false;
    }
}
