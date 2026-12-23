using System.Security.Cryptography;
using System.Text.RegularExpressions;

namespace RodTune.Core.Safety;

public static class HelperUpdate
{
    public const string LatestReleaseApi = "https://api.github.com/repos/ItsErod/RodTune/releases/latest";
    public const string ReleaseDownloadPrefix = "https://github.com/ItsErod/RodTune/releases/download/";

    public static bool IsNewer(string? current, string? latest)
    {
        return TryParse(latest, out var next) && TryParse(current, out var now) && next > now;
    }

    public static bool TryParse(string? value, out Version version)
    {
        version = new Version(0, 0, 0);
        if (string.IsNullOrWhiteSpace(value))
        {
            return false;
        }

        var trimmed = value.Trim().TrimStart('v', 'V');
        var match = Regex.Match(trimmed, @"^(\d+)\.(\d+)\.(\d+)");
        if (!match.Success)
        {
            return false;
        }

        version = new Version(int.Parse(match.Groups[1].Value), int.Parse(match.Groups[2].Value), int.Parse(match.Groups[3].Value));
        return true;
    }

    public static bool IsAllowedDownloadUrl(string? url)
    {
        if (!Uri.TryCreate(url, UriKind.Absolute, out var uri) || uri.Scheme != Uri.UriSchemeHttps)
        {
            return false;
        }

        if (uri.Host.Equals("api.github.com", StringComparison.OrdinalIgnoreCase))
        {
            return uri.AbsolutePath.StartsWith("/repos/ItsErod/RodTune/releases/", StringComparison.OrdinalIgnoreCase);
        }

        if (uri.Host.Equals("github.com", StringComparison.OrdinalIgnoreCase))
        {
            return uri.AbsolutePath.StartsWith("/ItsErod/RodTune/releases/", StringComparison.OrdinalIgnoreCase);
        }

        return uri.Host.Equals("objects.githubusercontent.com", StringComparison.OrdinalIgnoreCase) ||
               uri.Host.Equals("release-assets.githubusercontent.com", StringComparison.OrdinalIgnoreCase);
    }

    public static string Sha256Hex(byte[] bytes)
    {
        return Convert.ToHexString(SHA256.HashData(bytes));
    }

    public static bool HashMatches(byte[] fileBytes, string? sha256FileText)
    {
        var expected = ExtractHash(sha256FileText);
        if (expected is null)
        {
            return false;
        }

        var actual = Sha256Hex(fileBytes);
        return actual.Equals(expected, StringComparison.OrdinalIgnoreCase);
    }

    public static string? ExtractHash(string? sha256FileText)
    {
        if (string.IsNullOrWhiteSpace(sha256FileText))
        {
            return null;
        }

        var match = Regex.Match(sha256FileText.Trim(), @"\b([A-Fa-f0-9]{64})\b");
        return match.Success ? match.Groups[1].Value.ToUpperInvariant() : null;
    }
}
