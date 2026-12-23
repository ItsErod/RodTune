namespace RodTune.Core.Safety;

public sealed class IdleWatch
{
    public static readonly TimeSpan DefaultTimeout = TimeSpan.FromHours(1);

    private readonly TimeSpan _timeout;
    private DateTime _lastActivityUtc;
    private int _busyCount;

    public IdleWatch(TimeSpan? timeout = null, DateTime? startedUtc = null)
    {
        _timeout = timeout ?? DefaultTimeout;
        _lastActivityUtc = startedUtc ?? DateTime.UtcNow;
    }

    public void Touch(DateTime utcNow) => _lastActivityUtc = utcNow;

    public void BeginWork(DateTime utcNow)
    {
        _busyCount++;
        _lastActivityUtc = utcNow;
    }

    public void EndWork(DateTime utcNow)
    {
        if (_busyCount > 0)
        {
            _busyCount--;
        }

        _lastActivityUtc = utcNow;
    }

    public bool IsBusy => _busyCount > 0;

    public bool ShouldExit(DateTime utcNow)
    {
        if (_busyCount > 0)
        {
            return false;
        }

        return utcNow - _lastActivityUtc >= _timeout;
    }
}

public static class HelperSelfDelete
{
    public const string RunOnceValueName = "RodTuneHelperCleanup";
    public const string HelperFileName = "RodTune-Helper.exe";

    public static bool IsHelperExe(string? path)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return false;
        }

        return Path.GetFileName(path).Equals(HelperFileName, StringComparison.OrdinalIgnoreCase);
    }

    public static string? DeleteCommand(string? exePath)
    {
        if (!IsHelperExe(exePath))
        {
            return null;
        }

        var full = Path.GetFullPath(exePath!);
        return $"cmd.exe /c ping 127.0.0.1 -n 4 > nul & del /f /q \"{full}\"";
    }
}
