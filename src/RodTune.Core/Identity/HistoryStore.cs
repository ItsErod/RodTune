namespace RodTune.Core.Identity;

public sealed class HistoryStore
{
    public const string KeyFileName = "history-key.txt";
    public const string NameFileName = "display-name.txt";

    private readonly string _root;

    public HistoryStore(string? root = null)
    {
        _root = root ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "RodTune");
    }

    public string Root => _root;
    public string KeyPath => Path.Combine(_root, KeyFileName);
    public string NamePath => Path.Combine(_root, NameFileName);

    public string GetOrCreateKey()
    {
        Directory.CreateDirectory(_root);
        if (File.Exists(KeyPath))
        {
            var existing = File.ReadAllText(KeyPath).Trim();
            if (HistoryKey.IsValid(existing))
            {
                return existing;
            }
        }

        var created = HistoryKey.Create();
        File.WriteAllText(KeyPath, created);
        return created;
    }

    public string? LoadSavedName()
    {
        try
        {
            if (!File.Exists(NamePath))
            {
                return null;
            }

            var name = File.ReadAllText(NamePath).Trim();
            return string.IsNullOrWhiteSpace(name) ? null : name[..Math.Min(name.Length, 40)];
        }
        catch
        {
            return null;
        }
    }

    public void SaveName(string? name)
    {
        Directory.CreateDirectory(_root);
        var trimmed = (name ?? "").Trim();
        if (trimmed.Length == 0)
        {
            if (File.Exists(NamePath))
            {
                File.Delete(NamePath);
            }

            return;
        }

        File.WriteAllText(NamePath, trimmed[..Math.Min(trimmed.Length, 40)]);
    }
}
