using System.Text.Json;
using RodTune.Core.Models;

namespace RodTune.Core.Formatting;

public static class BackupSerializer
{
    private static readonly JsonSerializerOptions Options = new()
    {
        WriteIndented = true,
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase
    };

    public static string ToJson(BackupRecord record) => JsonSerializer.Serialize(record, Options);

    public static BackupRecord FromJson(string json) =>
        JsonSerializer.Deserialize<BackupRecord>(json, Options)
        ?? throw new InvalidOperationException("Backup JSON was empty.");
}
