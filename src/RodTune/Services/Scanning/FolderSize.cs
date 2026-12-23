namespace RodTune.Services.Scanning;

internal static class FolderSize
{
    public static long Measure(string? path)
    {
        if (string.IsNullOrWhiteSpace(path) || !Directory.Exists(path))
        {
            return 0;
        }

        long total = 0;
        try
        {
            foreach (var file in Directory.EnumerateFiles(path, "*", SearchOption.AllDirectories))
            {
                try
                {
                    total += new FileInfo(file).Length;
                }
                catch
                {
                    // Skip files that vanish or deny access.
                }
            }
        }
        catch
        {
            // Skip folders we cannot enumerate.
        }

        return total;
    }

    public static string? FirstExisting(params string[] paths) =>
        paths.FirstOrDefault(Directory.Exists);
}
