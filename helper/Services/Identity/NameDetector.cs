using System.IO.Pipes;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using RodTune.Core.Identity;

namespace RodTune.Services.Identity;

internal static class NameDetector
{
    public static string? LastDiscordUserId { get; private set; }

    public static async Task<DetectedName> DetectAsync(string? discordClientId, CancellationToken cancellationToken = default)
    {
        string? discordName = null;
        LastDiscordUserId = null;
        var clientId = FirstClientId(discordClientId);
        if (DiscordIpc.IsUsableClientId(clientId))
        {
            var ready = await TryDiscordReadyAsync(clientId!, cancellationToken).ConfigureAwait(false);
            discordName = ready?.Name;
            LastDiscordUserId = ready?.UserId;
        }

        return NameResolver.Resolve(discordName, WindowsDisplayName(), Environment.UserName, Environment.MachineName);
    }

    public static string? FirstClientId(string? requested)
    {
        foreach (var candidate in new[]
                 {
                     requested,
                     Environment.GetEnvironmentVariable("RODTUNE_DISCORD_CLIENT_ID"),
                     ReadLocalConfigClientId()
                 })
        {
            if (DiscordIpc.IsUsableClientId(candidate))
            {
                return candidate!.Trim();
            }
        }

        return requested;
    }

    private static string? ReadLocalConfigClientId()
    {
        try
        {
            var path = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "RodTune", "config.json");
            if (!File.Exists(path))
            {
                return null;
            }

            using var doc = JsonDocument.Parse(File.ReadAllText(path));
            return doc.RootElement.TryGetProperty("discordClientId", out var value) ? value.GetString() : null;
        }
        catch
        {
            return null;
        }
    }

    private static async Task<(string? Name, string? UserId)?> TryDiscordReadyAsync(string clientId, CancellationToken outer)
    {
        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(outer);
        timeout.CancelAfter(DiscordIpc.DefaultTimeoutMs);

        for (var i = 0; i <= 9; i++)
        {
            if (timeout.IsCancellationRequested)
            {
                return null;
            }

            try
            {
                await using var pipe = new NamedPipeClientStream(".", $"discord-ipc-{i}", PipeDirection.InOut, PipeOptions.Asynchronous);
                await pipe.ConnectAsync(timeout.Token).ConfigureAwait(false);
                var ready = await DiscordIpc.HandshakeAndReadReadyAsync(pipe, clientId, timeout.Token).ConfigureAwait(false);
                if (ready is not null && (!string.IsNullOrWhiteSpace(ready.Value.Name) || !string.IsNullOrWhiteSpace(ready.Value.UserId)))
                {
                    return ready;
                }
            }
            catch
            {
                // Discord is not on this pipe, or the handshake timed out. Try the next pipe.
            }
        }

        return null;
    }

    private static string? WindowsDisplayName()
    {
        try
        {
            var size = 0;
            GetUserNameEx(3, null, ref size);
            if (size <= 0)
            {
                return null;
            }

            var buffer = new StringBuilder(size);
            return GetUserNameEx(3, buffer, ref size) ? NameResolver.Clean(buffer.ToString()) : null;
        }
        catch
        {
            return null;
        }
    }

    [DllImport("secur32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool GetUserNameEx(int nameFormat, StringBuilder? lpNameBuffer, ref int nSize);
}
