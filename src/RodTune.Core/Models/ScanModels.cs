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
    DisableStartupApps,
    SetMonitorMaxHz,
    DisableEthernetPowerSaving,
    DisablePcieAspm,
    DisableNicInterruptModeration,
    DisableNicFlowControl,
    StopBackgroundHogs,
    RaiseTdrDelay,
    DisableFastStartup,
    RepairWindowsSearch,
    RebuildSearchIndex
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
    public List<DetectedGame> DetectedGames { get; set; } = [];
    public List<GameTip> GameTips { get; set; } = [];
    public ThermalSnapshot Thermals { get; set; } = new();
    public NetworkSnapshot Network { get; set; } = new();
    public PcieSnapshot Pcie { get; set; } = new();
    public List<OverlayProcess> Overlays { get; set; } = [];
    public UptimeSnapshot Uptime { get; set; } = new();
    public string BiosVendor { get; set; } = "generic";
    public string PcName { get; set; } = "";
    public DisplayStabilitySnapshot DisplayStability { get; set; } = new();
    public TuneSnapshot Tune { get; set; } = new();
    public int HealthScore { get; set; }
    public string HealthGrade { get; set; } = "F";
    public List<string> AppliedFixes { get; set; } = [];
    public List<string> StartupKeepIds { get; set; } = [];
    public List<string> OverlayKeepNames { get; set; } = [];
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

    /// <summary>Configured data rate in MT/s (same value as RamConfiguredMhz, which holds MT/s despite its name).</summary>
    public int RamConfiguredMts { get; set; }

    /// <summary>Real memory clock in MHz, half of the MT/s data rate.</summary>
    public int RamClockMhz { get; set; }

    /// <summary>Rated kit data rate in MT/s. 0 means unknown.</summary>
    public int RamRatedMts { get; set; }

    /// <summary>On, Off, or Unknown.</summary>
    public string XmpState { get; set; } = "Unknown";

    /// <summary>Display text such as "3200 MT/s (1600 MHz clock)".</summary>
    public string RamSpeedDisplay { get; set; } = "unknown speed";
    public string GpuName { get; set; } = "Unknown GPU";
    public double GpuVramGb { get; set; }
    public int GpuVramMib { get; set; }
    public string GpuDriverVersion { get; set; } = "Unknown";
    public string GpuDriverDate { get; set; } = "Unknown";
    public bool GpuDriverLooksOld { get; set; }
    public string GpuVendor { get; set; } = "Unknown";
    public string GpuDriverDisplay { get; set; } = "";
    public string ResizableBarStatus { get; set; } = "Unknown";
    public bool ResizableBarDisabled { get; set; }
    public bool HasDiscreteGpu { get; set; }
    public bool HasIntegratedGpu { get; set; }
    public List<MonitorInfo> Monitors { get; set; } = [];
    public List<DriveInfoSnapshot> Drives { get; set; } = [];
    public CacheSnapshot Caches { get; set; } = new();
}

public sealed class MonitorInfo
{
    public string Name { get; set; } = "Display";
    public string DeviceName { get; set; } = "";
    public string AdapterName { get; set; } = "";
    public bool IsPrimary { get; set; }
    public int Width { get; set; }
    public int Height { get; set; }
    public int CurrentHz { get; set; }
    public int MaxHz { get; set; }
    public bool StuckBelowMax { get; set; }
    public bool ConnectedToIntegratedGpu { get; set; }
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
    public string MediaType { get; set; } = "Unknown";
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
    public bool? VrrEnabled { get; set; }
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
    public int ScoreWeight { get; set; }
    /// <summary>Set when the finding should not cost any points, for example kept apps or crash history that faded out.</summary>
    public bool ScoreExempt { get; set; }
    public bool BiosOnly { get; set; }
}

public sealed class GuideCard
{
    public string Id { get; set; } = "";
    public string Title { get; set; } = "";
    public string Body { get; set; } = "";
    public string SelectedVendor { get; set; } = "";
    public List<BiosVendorGuide> Vendors { get; set; } = [];
}

public sealed class BiosVendorGuide
{
    public string Id { get; set; } = "";
    public string Label { get; set; } = "";
    public string Body { get; set; } = "";
}

public sealed class OverlayProcess
{
    public string Name { get; set; } = "";
    public string ProcessName { get; set; } = "";
    public string Note { get; set; } = "";
    public bool SafeToClose { get; set; }
    public bool CanClose { get; set; }
    public bool GuideOnly { get; set; }
    /// <summary>The user marked this overlay or companion app as "I use this, keep it".</summary>
    public bool Kept { get; set; }
}

public sealed class UptimeSnapshot
{
    public double Hours { get; set; }
    public bool NeedsRestart { get; set; }
}

public sealed class DisplayStabilitySnapshot
{
    public int TdrCount { get; set; }
    public int NvidiaDriverErrorCount { get; set; }
    public int AmdDriverErrorCount { get; set; }
    public int KernelPowerCount { get; set; }
    public string? MostRecentUtc { get; set; }
    public string? MostRecentHangUtc { get; set; }
    public string? MostRecentKernelPowerUtc { get; set; }
    public bool Readable { get; set; }
    public int DriverHangCount => TdrCount + NvidiaDriverErrorCount + AmdDriverErrorCount;
    public List<StabilityEvent> RecentEvents { get; set; } = [];
}

public sealed class StabilityEvent
{
    public string Source { get; set; } = "";
    public int EventId { get; set; }
    public string TimeUtc { get; set; } = "";
    public string Excerpt { get; set; } = "";
    public bool KernelPower { get; set; }
}

public sealed class TuneSnapshot
{
    public bool? MemoryIntegrityEnabled { get; set; }
    public bool? VbsEnabled { get; set; }
    public bool PcieAspmEnabled { get; set; }
    public bool NicInterruptModerationEnabled { get; set; }
    public bool NicFlowControlEnabled { get; set; }
    public string NicAdapterName { get; set; } = "";
    public long D3dCacheBytes { get; set; }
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
    public string Publisher { get; set; } = "";
    public string Source { get; set; } = "";
    public string Kind { get; set; } = "Run";
    public string ApprovedPath { get; set; } = "";
    public string ApprovedName { get; set; } = "";
    public bool Enabled { get; set; } = true;
    public bool IsOffender { get; set; }
    public bool IsProtected { get; set; }
    public bool Locked { get; set; }
    public bool KeepByDefault { get; set; }
    public bool RequiresAdmin { get; set; }
    public bool Selected { get; set; }
}

public sealed class StartupKeepState
{
    public string HistoryKey { get; set; } = "";
    public List<string> KeepIds { get; set; } = [];
}

public sealed class StartupSnapshot
{
    public DateTimeOffset TimestampUtc { get; set; } = DateTimeOffset.UtcNow;
    public List<StartupSnapshotEntry> Entries { get; set; } = [];
}

public sealed class StartupSnapshotEntry
{
    public string Id { get; set; } = "";
    public string DisplayName { get; set; } = "";
    public string Kind { get; set; } = "";
    public string Hive { get; set; } = "";
    public string ApprovedPath { get; set; } = "";
    public string ApprovedName { get; set; } = "";
    public string? PreviousApprovedBase64 { get; set; }
    public bool WasEnabled { get; set; }
    public string TaskName { get; set; } = "";
    public string StorePackage { get; set; } = "";
    public string StoreTask { get; set; } = "";
    public int? PreviousStoreState { get; set; }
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
    public List<DisplayModeBackup> DisplayModes { get; set; } = [];
    public List<NicPropertyBackup> NicProperties { get; set; } = [];
    public List<string> Notes { get; set; } = [];
    public ServiceBackup? Service { get; set; }
}

public sealed class ServiceBackup
{
    public string Name { get; set; } = "";
    /// <summary>Registry Start value: 2 auto, 3 manual, 4 disabled.</summary>
    public int? Start { get; set; }
    public int? DelayedAutostart { get; set; }
    public bool WasRunning { get; set; }
}

public sealed class DisplayModeBackup
{
    public string DeviceName { get; set; } = "";
    public int Width { get; set; }
    public int Height { get; set; }
    public int BitsPerPel { get; set; }
    public int Frequency { get; set; }
    public int PositionX { get; set; }
    public int PositionY { get; set; }
}

public sealed class NicPropertyBackup
{
    public string AdapterName { get; set; } = "";
    public string DisplayName { get; set; } = "";
    public string DisplayValue { get; set; } = "";
}

public sealed class DetectedGame
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string DriveLetter { get; set; } = "";
    public string MediaType { get; set; } = "Unknown";
    public bool OnHdd { get; set; }
}

public sealed class GameTip
{
    public string GameId { get; set; } = "";
    public string GameName { get; set; } = "";
    public List<string> Tips { get; set; } = [];
}

public sealed class ThermalSnapshot
{
    public double? GpuCelsius { get; set; }
    public double? CpuCelsius { get; set; }
    public string GpuSource { get; set; } = "N/A";
    public string CpuSource { get; set; } = "N/A";
}

public sealed class NetworkSnapshot
{
    public string AdapterName { get; set; } = "Unknown";
    public string AdapterType { get; set; } = "Unknown";
    public string LinkSpeed { get; set; } = "Unknown";
    public List<string> DnsServers { get; set; } = [];
    public string DnsLabel { get; set; } = "Unknown";
    public bool EnergyEfficientEthernetEnabled { get; set; }
    public string EnergyEfficientEthernetAdapter { get; set; } = "";
    public bool RealtekGaming25GbE { get; set; }
}

public sealed class PcieSnapshot
{
    public int? CurrentGeneration { get; set; }
    public int? MaxGeneration { get; set; }
    public int? CurrentWidth { get; set; }
    public int? MaxWidth { get; set; }
    public bool BelowMaxLink { get; set; }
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
    public string Kind { get; set; } = "";
    public string ApprovedPath { get; set; } = "";
    public string ApprovedName { get; set; } = "";
    public string? PreviousApprovedBase64 { get; set; }
    public bool WasEnabled { get; set; } = true;
    public string TaskName { get; set; } = "";
    public string StorePackage { get; set; } = "";
    public string StoreTask { get; set; } = "";
    public int? PreviousStoreState { get; set; }
}

public sealed class FixResult
{
    public bool Success { get; set; }
    public string Message { get; set; } = "";
    public string? BackupId { get; set; }
    public bool RequiresReboot { get; set; }
}
