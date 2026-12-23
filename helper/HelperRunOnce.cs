using Microsoft.Win32;
using RodTune.Core.Safety;

namespace RodTune;

internal static class HelperRunOnce
{
    private const string RunOncePath = @"Software\Microsoft\Windows\CurrentVersion\RunOnce";

    public static void Register()
    {
        var command = HelperSelfDelete.DeleteCommand(Environment.ProcessPath);
        if (command is null)
        {
            return;
        }

        try
        {
            using var key = Registry.CurrentUser.CreateSubKey(RunOncePath, true);
            key?.SetValue(HelperSelfDelete.RunOnceValueName, command, RegistryValueKind.String);
        }
        catch
        {
            // RunOnce is best effort. Idle cleanup still removes the exe.
        }
    }

    public static void Clear()
    {
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(RunOncePath, true);
            key?.DeleteValue(HelperSelfDelete.RunOnceValueName, false);
        }
        catch
        {
            // Best effort.
        }
    }
}
