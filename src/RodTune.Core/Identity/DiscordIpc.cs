using System.Buffers.Binary;
using System.Text;
using System.Text.Json;

namespace RodTune.Core.Identity;

public static class DiscordIpc
{
    public const int HandshakeOpcode = 0;
    public const int FrameOpcode = 1;
    public const int DefaultTimeoutMs = 1000;

    public static bool IsUsableClientId(string? clientId)
    {
        var value = clientId?.Trim();
        if (string.IsNullOrWhiteSpace(value))
        {
            return false;
        }

        if (value.Contains("YOUR_DISCORD", StringComparison.OrdinalIgnoreCase) ||
            value.Contains("PLACEHOLDER", StringComparison.OrdinalIgnoreCase))
        {
            return false;
        }

        return value.All(char.IsDigit) && value.Length is >= 16 and <= 22;
    }

    public static byte[] EncodeFrame(int opcode, string json)
    {
        var payload = Encoding.UTF8.GetBytes(json);
        var buffer = new byte[8 + payload.Length];
        BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(0, 4), opcode);
        BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(4, 4), payload.Length);
        payload.CopyTo(buffer.AsSpan(8));
        return buffer;
    }

    public static string? UserIdFromReadyJson(string json)
    {
        try
        {
            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;
            if (!root.TryGetProperty("evt", out var evt) || !string.Equals(evt.GetString(), "READY", StringComparison.Ordinal))
            {
                return null;
            }

            if (!root.TryGetProperty("data", out var data) || !data.TryGetProperty("user", out var user))
            {
                return null;
            }

            if (user.TryGetProperty("id", out var id) && id.ValueKind == JsonValueKind.String)
            {
                var value = id.GetString();
                return string.IsNullOrWhiteSpace(value) ? null : value.Trim();
            }
        }
        catch
        {
            return null;
        }

        return null;
    }

    public static string? NameFromReadyJson(string json)
    {
        try
        {
            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;
            if (!root.TryGetProperty("evt", out var evt) || !string.Equals(evt.GetString(), "READY", StringComparison.Ordinal))
            {
                return null;
            }

            if (!root.TryGetProperty("data", out var data) || !data.TryGetProperty("user", out var user))
            {
                return null;
            }

            if (user.TryGetProperty("global_name", out var globalName) && globalName.ValueKind == JsonValueKind.String)
            {
                var preferred = NameResolver.Clean(globalName.GetString());
                if (preferred is not null)
                {
                    return preferred;
                }
            }

            if (user.TryGetProperty("username", out var username) && username.ValueKind == JsonValueKind.String)
            {
                return NameResolver.Clean(username.GetString());
            }
        }
        catch
        {
            return null;
        }

        return null;
    }

    public static async Task<string?> HandshakeAndReadNameAsync(Stream stream, string clientId, CancellationToken cancellationToken)
    {
        var ready = await HandshakeAndReadReadyAsync(stream, clientId, cancellationToken).ConfigureAwait(false);
        return ready?.Name;
    }

    public static async Task<(string? Name, string? UserId)?> HandshakeAndReadReadyAsync(Stream stream, string clientId, CancellationToken cancellationToken)
    {
        try
        {
            var handshake = JsonSerializer.Serialize(new Dictionary<string, object>
            {
                ["v"] = 1,
                ["client_id"] = clientId
            });
            var frame = EncodeFrame(HandshakeOpcode, handshake);
            await stream.WriteAsync(frame, cancellationToken).ConfigureAwait(false);
            await stream.FlushAsync(cancellationToken).ConfigureAwait(false);

            for (var i = 0; i < 4; i++)
            {
                var read = await ReadFrameAsync(stream, cancellationToken).ConfigureAwait(false);
                if (read is null)
                {
                    return null;
                }

                var name = NameFromReadyJson(read.Value.Json);
                var userId = UserIdFromReadyJson(read.Value.Json);
                if (!string.IsNullOrWhiteSpace(name) || !string.IsNullOrWhiteSpace(userId))
                {
                    return (name, userId);
                }
            }
        }
        catch
        {
            return null;
        }

        return null;
    }

    public static async Task<(int Opcode, string Json)?> ReadFrameAsync(Stream stream, CancellationToken cancellationToken)
    {
        var header = new byte[8];
        if (!await ReadExactAsync(stream, header, cancellationToken).ConfigureAwait(false))
        {
            return null;
        }

        var opcode = BinaryPrimitives.ReadInt32LittleEndian(header.AsSpan(0, 4));
        var length = BinaryPrimitives.ReadInt32LittleEndian(header.AsSpan(4, 4));
        if (length is < 0 or > 1_000_000)
        {
            return null;
        }

        var payload = new byte[length];
        if (length > 0 && !await ReadExactAsync(stream, payload, cancellationToken).ConfigureAwait(false))
        {
            return null;
        }

        return (opcode, Encoding.UTF8.GetString(payload));
    }

    private static async Task<bool> ReadExactAsync(Stream stream, byte[] buffer, CancellationToken cancellationToken)
    {
        var offset = 0;
        while (offset < buffer.Length)
        {
            var read = await stream.ReadAsync(buffer.AsMemory(offset, buffer.Length - offset), cancellationToken).ConfigureAwait(false);
            if (read <= 0)
            {
                return false;
            }

            offset += read;
        }

        return true;
    }
}
