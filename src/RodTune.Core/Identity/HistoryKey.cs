using System.Security.Cryptography;
using System.Text.RegularExpressions;

namespace RodTune.Core.Identity;

public static class HistoryKey
{
    private static readonly Regex Pattern = new("^[0-9a-f]{64}$", RegexOptions.CultureInvariant | RegexOptions.Compiled);

    public static string Create()
    {
        return Convert.ToHexString(RandomNumberGenerator.GetBytes(32)).ToLowerInvariant();
    }

    public static bool IsValid(string? key)
    {
        return !string.IsNullOrWhiteSpace(key) && Pattern.IsMatch(key.Trim());
    }
}
