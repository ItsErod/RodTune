using System.Text.RegularExpressions;

namespace RodTune.Core.Security;

public static partial class OriginAllowlist
{
    public const string ProductionOrigin = "https://rodtune.erod.dev";

    public static bool IsAllowed(string? origin)
    {
        if (string.IsNullOrWhiteSpace(origin))
        {
            return false;
        }

        if (string.Equals(origin, ProductionOrigin, StringComparison.OrdinalIgnoreCase))
        {
            return true;
        }

        return LocalhostOriginRegex().IsMatch(origin);
    }

    [GeneratedRegex(@"^http://(localhost|127\.0\.0\.1)(:\d+)?$", RegexOptions.IgnoreCase)]
    private static partial Regex LocalhostOriginRegex();
}
