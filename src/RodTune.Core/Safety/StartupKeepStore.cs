using System.Text.Json;
using RodTune.Core.Models;

namespace RodTune.Core.Safety;

public sealed class StartupKeepStore
{
    public const string KeepFileName = "startup-keep.json";
    public const string SnapshotFileName = "startup-snapshot.json";

    private readonly string _root;

    public StartupKeepStore(string? root = null)
    {
        _root = root ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "RodTune");
    }

    public string KeepPath => Path.Combine(_root, KeepFileName);
    public string SnapshotPath => Path.Combine(_root, SnapshotFileName);

    public List<string> LoadKeepIds(string historyKey)
    {
        try
        {
            if (!File.Exists(KeepPath))
            {
                return [];
            }

            var state = JsonSerializer.Deserialize<StartupKeepState>(File.ReadAllText(KeepPath));
            if (state is null || !state.HistoryKey.Equals(historyKey, StringComparison.OrdinalIgnoreCase))
            {
                return [];
            }

            return state.KeepIds;
        }
        catch
        {
            return [];
        }
    }

    public void SaveKeepIds(string historyKey, IEnumerable<string> keepIds)
    {
        Directory.CreateDirectory(_root);
        var state = new StartupKeepState
        {
            HistoryKey = historyKey,
            KeepIds = keepIds.Distinct(StringComparer.OrdinalIgnoreCase).ToList()
        };
        File.WriteAllText(KeepPath, JsonSerializer.Serialize(state));
    }

    public void SaveSnapshot(StartupSnapshot snapshot)
    {
        Directory.CreateDirectory(_root);
        File.WriteAllText(SnapshotPath, JsonSerializer.Serialize(snapshot));
    }

    public StartupSnapshot? LoadSnapshot()
    {
        try
        {
            return File.Exists(SnapshotPath)
                ? JsonSerializer.Deserialize<StartupSnapshot>(File.ReadAllText(SnapshotPath))
                : null;
        }
        catch
        {
            return null;
        }
    }
}
