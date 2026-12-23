namespace RodTune.Core.Identity;

public sealed record DetectedName(string Name, string Source);

public static class NameResolver
{
    public const string DiscordSource = "Discord";
    public const string WindowsSource = "Windows account";
    public const string PcSource = "PC name";

    public static DetectedName Resolve(string? discordName, string? windowsDisplayName, string? windowsUserName, string? pcName)
    {
        if (Clean(discordName) is { } discord)
        {
            return new DetectedName(discord, DiscordSource);
        }

        if (Clean(windowsDisplayName) is { } display)
        {
            return new DetectedName(display, WindowsSource);
        }

        if (Clean(windowsUserName) is { } user)
        {
            return new DetectedName(user, WindowsSource);
        }

        return new DetectedName(Clean(pcName) ?? "this PC", PcSource);
    }

    public static string? Clean(string? value)
    {
        var text = value?.Trim();
        if (string.IsNullOrWhiteSpace(text))
        {
            return null;
        }

        return text.Length <= 40 ? text : text[..40];
    }
}
