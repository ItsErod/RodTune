namespace RodTune.Core.Safety;

/// <summary>
/// Lists files under a folder without failing the whole walk when one subfolder denies access.
/// Directory.EnumerateFiles with AllDirectories throws UnauthorizedAccessException mid enumeration,
/// for example under C:\Windows\System32\Tasks when the helper is not elevated.
/// </summary>
public static class SafeFileWalk
{
    public static List<string> EnumerateFiles(string root)
    {
        var files = new List<string>();
        if (string.IsNullOrWhiteSpace(root) || !Directory.Exists(root))
        {
            return files;
        }

        var pending = new Stack<string>();
        pending.Push(root);
        while (pending.Count > 0)
        {
            var dir = pending.Pop();
            try
            {
                files.AddRange(Directory.GetFiles(dir));
            }
            catch (Exception ex) when (ex is UnauthorizedAccessException or IOException or System.Security.SecurityException)
            {
                // Skip folders we cannot read.
            }

            try
            {
                foreach (var sub in Directory.GetDirectories(dir))
                {
                    try
                    {
                        if ((File.GetAttributes(sub) & FileAttributes.ReparsePoint) != 0)
                        {
                            continue;
                        }
                    }
                    catch
                    {
                        continue;
                    }

                    pending.Push(sub);
                }
            }
            catch (Exception ex) when (ex is UnauthorizedAccessException or IOException or System.Security.SecurityException)
            {
                // Skip folders we cannot list.
            }
        }

        return files;
    }
}
