using RodTune.Core.Formatting;
using RodTune.Core.Models;

namespace RodTune.Services.Backup;

public sealed class BackupStore
{
    public string Root { get; }

    public BackupStore()
    {
        Root = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "RodTune",
            "backups");
        Directory.CreateDirectory(Root);
    }

    public string Save(BackupRecord record)
    {
        Directory.CreateDirectory(Root);
        var stamp = record.TimestampUtc.ToString("yyyyMMdd-HHmmss");
        var file = Path.Combine(Root, $"{stamp}-{record.FixId}-{record.Id[..8]}.json");
        File.WriteAllText(file, BackupSerializer.ToJson(record));
        return file;
    }

    public IReadOnlyList<(string Path, BackupRecord Record)> List()
    {
        if (!Directory.Exists(Root))
        {
            return [];
        }

        var items = new List<(string, BackupRecord)>();
        foreach (var file in Directory.GetFiles(Root, "*.json").OrderByDescending(f => f))
        {
            try
            {
                items.Add((file, BackupSerializer.FromJson(File.ReadAllText(file))));
            }
            catch
            {
                // Skip corrupt backups.
            }
        }

        return items;
    }

    public BackupRecord? Latest() => List().FirstOrDefault().Record;
}
