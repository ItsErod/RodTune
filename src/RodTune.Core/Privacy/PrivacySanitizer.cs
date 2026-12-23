using System.Net;
using System.Text.RegularExpressions;

namespace RodTune.Core.Privacy;

public static partial class PrivacySanitizer
{
    public static string Sanitize(string? text)
    {
        if (string.IsNullOrEmpty(text))
        {
            return "";
        }

        var result = text;
        result = UserPathRegex().Replace(result, @"C:\Users\<user>");
        result = UncPathRegex().Replace(result, @"\\<host>\<share>");
        result = Ipv4Regex().Replace(result, "<ip>");
        result = MacRegex().Replace(result, "<mac>");
        result = SerialLikeRegex().Replace(result, "<redacted>");
        return result;
    }

    public static bool ContainsPrivateData(string? text)
    {
        if (string.IsNullOrEmpty(text))
        {
            return false;
        }

        if (UserPathRegex().IsMatch(text) || Ipv4Regex().IsMatch(text) || MacRegex().IsMatch(text))
        {
            return true;
        }

        try
        {
            var host = Dns.GetHostName();
            if (!string.IsNullOrWhiteSpace(host) &&
                text.Contains(host, StringComparison.OrdinalIgnoreCase))
            {
                return true;
            }
        }
        catch
        {
            // Host lookup is best effort.
        }

        var user = Environment.UserName;
        return !string.IsNullOrWhiteSpace(user) &&
               user.Length >= 3 &&
               text.Contains(user, StringComparison.OrdinalIgnoreCase);
    }

    [GeneratedRegex(@"[A-Za-z]:\\Users\\[^\\/:*?""<>|\r\n]+", RegexOptions.IgnoreCase)]
    private static partial Regex UserPathRegex();

    [GeneratedRegex(@"\\\\[^\\]+\\[^\\\s]+")]
    private static partial Regex UncPathRegex();

    [GeneratedRegex(@"\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b")]
    private static partial Regex Ipv4Regex();

    [GeneratedRegex(@"\b(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}\b")]
    private static partial Regex MacRegex();

    [GeneratedRegex(@"\b(?:SN|S/N|Serial(?: Number)?)\s*[:#]?\s*[A-Za-z0-9\-]{6,}\b", RegexOptions.IgnoreCase)]
    private static partial Regex SerialLikeRegex();
}
