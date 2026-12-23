namespace RodTune.Core.Models;

public enum FindingSeverity
{
    Good = 0,
    Info = 1,
    Warning = 2,
    ActionNeeded = 3
}

public enum FixKind
{
    None = 0,
    EnableHighPerformancePowerPlan,
    EnableGameMode,
    EnableHags,
    DisableGameDvr,
    DisableMouseAcceleration,
    CleanCaches,
    AddDefenderExclusions,
    DisableStartupApps
}

public sealed class ScanReport
{
    public DateTimeOffset ScannedAtUtc { get; set; } = DateTimeOffset.UtcNow;
    public HardwareSnapshot Hardware { get; set; } = new();
    public WindowsGamingSnapshot Windows { get; set; } = new();
    public List<Finding> Findings { get; set; } = [];
    public List<GuideCard> Guides { get; set; } = [];
    public List<StartupApp> StartupApps { get; set; } = [];
    public List<GameLibrary> GameLibraries { get; set; } = [];
    public int HealthScore { get; set; }
    public string HealthGrade { get; set; } = "F";
    public List<string> AppliedFixes { get; set; } = [];
}

public sealed class HardwareSnapshot
{
    public string CpuName { get; set; } = "Unknown CPU";
    public int CpuCores { get; set; }
    public int CpuThreads { get; set; }
    public bool IsRyzen { get; set; }
    public bool IsX3D { get; set; }
    public string Motherboard { get; set; } = "Unknown motherboard";
    public string BiosVersion { get; set; } = "Unknown";
    public string BiosDate { get; set; } = "Unknown";
    public string PowerPlanName { get; set; } = "Unknown";
    public string PowerPlanGuid { get; set; } = "";
    public bool IsDesktop { get; set; } = true;
    public double TotalRamGb { get; set; }
    public int RamStickCount { get; set; }
    public string RamLayout { get; set; } = "Unknown";
    public int RamConfiguredMhz { get; set; }
    public string RamType { get; set; } = "Unknown";
    public bool XmpLikelyOff { get; set; }
    public string GpuName { get; set; } = "Unknown GPU";
    public double GpuVramGb { get; set; }
    public string GpuDriverVersion { get; set; } = "Unknown";
    public string GpuDriverDate { get; set; } = "Unknown";
    public bool GpuDriverLooksOld { get; set; }
    public string ResizableBarStatus { get; set; } = "Unknown";
    public bool ResizableBarDisabled { get; set; }
    public List<MonitorInfo> Monitors { get; set; } = [];
    public List<DriveInfoSnapshot> Drives { get; set; } = [];
    public CacheSnapshot Caches { get; set; } = new();
}

public sealed class MonitorInfo
{
    public string Name { get; set; } = "Display";
    public int CurrentHz { get; set; }
    public int MaxHz { get; set; }
    public bool StuckBelowMax { get; set; }
}

public sealed class DriveInfoSnapshot
{
    public string Letter { get; set; } = "";
    public string Label { get; set; } = "";
    public string Kind { get; set; } = "Fixed";
    public double TotalGb { get; set; }
    public double FreeGb { get; set; }
    public double FreePercent { get; set; }
    public bool LowFreeSpace { get; set; }
    public bool IsSystemDrive { get; set; }
}

public sealed class CacheSnapshot
{
    public long NvidiaDxCacheBytes { get; set; }
    public long AmdDxCacheBytes { get; set; }
    public long UserTempBytes { get; set; }
    public long WindowsTempBytes { get; set; }
    public long TotalBytes => NvidiaDxCacheBytes + AmdDxCacheBytes + UserTempBytes + WindowsTempBytes;
}

public sealed class WindowsGamingSnapshot
{
    public bool? GameModeEnabled { get; set; }
    public bool? HagsEnabled { get; set; }
    public bool GameDvrEnabled { get; set; }
    public bool MouseAccelerationEnabled { get; set; }
    public bool DefenderExclusionsReadable { get; set; }
    public List<string> DefenderExclusions { get; set; } = [];
}

public sealed class Finding
{
    public string Id { get; set; } = "";
    public string Title { get; set; } = "";
    public string Detail { get; set; } = "";
    public FindingSeverity Severity { get; set; }
    public FixKind Fix { get; set; }
    public bool RequiresAdmin { get; set; }
    public bool RequiresReboot { get; set; }
    public string Category { get; set; } = "General";
}

public sealed class GuideCard
{
    public string Id { get; set; } = "";
    public string Title { get; set; } = "";
    public string Body { get; set; } = "";
}

public sealed class StartupApp
{
    public string Id { get; set; } = "";
    public string DisplayName { get; set; } = "";
    public string Command { get; set; } = "";
    public string Location { get; set; } = "";
    public string Hive { get; set; } = "HKCU";
    public string RegistryPath { get; set; } = "";
    public string ValueName { get; set; } = "";
    public bool IsOffender { get; set; }
    public bool IsProtected { get; set; }
    public bool Selected { get; set; }
}

public sealed class GameLibrary
{
    public string Vendor { get; set; } = "";
    public string Path { get; set; } = "";
    public bool ExcludedFromDefender { get; set; }
}

public sealed class BackupRecord
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N");
    public DateTimeOffset TimestampUtc { get; set; } = DateTimeOffset.UtcNow;
    public string FixId { get; set; } = "";
    public string Description { get; set; } = "";
    public bool RequiresAdmin { get; set; }
    public bool Irreversible { get; set; }
    public string? PreviousPowerPlanGuid { get; set; }
    public List<RegistryBackupEntry> Registry { get; set; } = [];
    public List<StartupBackupEntry> Startup { get; set; } = [];
    public List<string> DefenderExclusionsAdded { get; set; } = [];
    public List<string> Notes { get; set; } = [];
}

public sealed class RegistryBackupEntry
{
    public string Hive { get; set; } = "HKCU";
    public string Path { get; set; } = "";
    public string Name { get; set; } = "";
    public string Kind { get; set; } = "DWord";
    public bool Existed { get; set; }
    public string? Value { get; set; }
}

public sealed class StartupBackupEntry
{
    public string Hive { get; set; } = "HKCU";
    public string Path { get; set; } = "";
    public string Name { get; set; } = "";
    public string Command { get; set; } = "";
}

public sealed class FixResult
{
    public bool Success { get; set; }
    public string Message { get; set; } = "";
    public string? BackupId { get; set; }
    public bool RequiresReboot { get; set; }
}
