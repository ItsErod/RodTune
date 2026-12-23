namespace RodTune.Core.Safety;

public static class StartupApproved
{
    public const string RunPath = @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    public const string Run32Path = @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";
    public const string StartupFolderPath = @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";

    public static bool IsDisabled(byte[]? value)
    {
        if (value is null || value.Length == 0)
        {
            return false;
        }

        return value[0] is 0x03 or 0x07;
    }

    public static byte[] EnabledValue()
    {
        return [0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    }

    public static byte[] DisabledValue(DateTime utcNow)
    {
        var bytes = new byte[12];
        bytes[0] = 0x03;
        BitConverter.GetBytes(utcNow.ToFileTimeUtc()).CopyTo(bytes, 4);
        return bytes;
    }
}
