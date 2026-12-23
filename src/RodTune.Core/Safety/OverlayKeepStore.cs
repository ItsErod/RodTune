using System.Text.Json;

namespace RodTune.Core.Safety;

/// <summary>Overlay and companion apps the user marked "I use this, keep it". Stored locally next to the startup keep list.</summary>
public sealed class OverlayKeepStore
{
    private readonly string _path;

    public OverlayKeepStore(string? root = null)
    {
        _path = Path.Combine(root ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "RodTune"), "overlay-keep.json");
    }

    public List<string> Load()
    {
        try
        {
            if (!File.Exists(_path))
            {
                return [];
            }

            return JsonSerializer.Deserialize<List<string>>(File.ReadAllText(_path)) ?? [];
        }
        catch
        {
            return [];
        }
    }

    public void Save(IEnumerable<string> names)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(_path)!);
        File.WriteAllText(_path, JsonSerializer.Serialize(names.Where(n => !string.IsNullOrWhiteSpace(n)).Distinct(StringComparer.OrdinalIgnoreCase).ToList()));
    }
}
