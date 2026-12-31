use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum FindingSeverity {
    Good = 0,
    Info = 1,
    Warning = 2,
    ActionNeeded = 3,
}

impl Default for FindingSeverity {
    fn default() -> Self {
        Self::Good
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum FixKind {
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
    RebuildSearchIndex,
    EnableNvidiaMaxPerformance,
    EnableNvidiaLowLatency,
    SetNvidiaShaderCacheUnlimited,
    EnableAmdAntiLag,
    DisableFullscreenOptimizations,
    DisableMpo,
    EnableTimerResolutionRequests,
    SetVisualEffectsPerformance,
    DisableGameBarCapture,
    RepairStartMenu,
    RepairTaskbar,
    EnableNetworkAdapter,
    FlushDns,
    ResetNetworkStack,
    RepairAudio,
    SyncClock,
    RepairSystemFiles,
    RestartPendingUpdate,
}

impl Default for FixKind {
    fn default() -> Self {
        Self::None
    }
}

impl FixKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::EnableHighPerformancePowerPlan => "EnableHighPerformancePowerPlan",
            Self::EnableGameMode => "EnableGameMode",
            Self::EnableHags => "EnableHags",
            Self::DisableGameDvr => "DisableGameDvr",
            Self::DisableMouseAcceleration => "DisableMouseAcceleration",
            Self::CleanCaches => "CleanCaches",
            Self::AddDefenderExclusions => "AddDefenderExclusions",
            Self::DisableStartupApps => "DisableStartupApps",
            Self::SetMonitorMaxHz => "SetMonitorMaxHz",
            Self::DisableEthernetPowerSaving => "DisableEthernetPowerSaving",
            Self::DisablePcieAspm => "DisablePcieAspm",
            Self::DisableNicInterruptModeration => "DisableNicInterruptModeration",
            Self::DisableNicFlowControl => "DisableNicFlowControl",
            Self::StopBackgroundHogs => "StopBackgroundHogs",
            Self::RaiseTdrDelay => "RaiseTdrDelay",
            Self::DisableFastStartup => "DisableFastStartup",
            Self::RepairWindowsSearch => "RepairWindowsSearch",
            Self::RebuildSearchIndex => "RebuildSearchIndex",
            Self::EnableNvidiaMaxPerformance => "EnableNvidiaMaxPerformance",
            Self::EnableNvidiaLowLatency => "EnableNvidiaLowLatency",
            Self::SetNvidiaShaderCacheUnlimited => "SetNvidiaShaderCacheUnlimited",
            Self::EnableAmdAntiLag => "EnableAmdAntiLag",
            Self::DisableFullscreenOptimizations => "DisableFullscreenOptimizations",
            Self::DisableMpo => "DisableMpo",
            Self::EnableTimerResolutionRequests => "EnableTimerResolutionRequests",
            Self::SetVisualEffectsPerformance => "SetVisualEffectsPerformance",
            Self::DisableGameBarCapture => "DisableGameBarCapture",
            Self::RepairStartMenu => "RepairStartMenu",
            Self::RepairTaskbar => "RepairTaskbar",
            Self::EnableNetworkAdapter => "EnableNetworkAdapter",
            Self::FlushDns => "FlushDns",
            Self::ResetNetworkStack => "ResetNetworkStack",
            Self::RepairAudio => "RepairAudio",
            Self::SyncClock => "SyncClock",
            Self::RepairSystemFiles => "RepairSystemFiles",
            Self::RestartPendingUpdate => "RestartPendingUpdate",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "None" => Self::None,
            "EnableHighPerformancePowerPlan" => Self::EnableHighPerformancePowerPlan,
            "EnableGameMode" => Self::EnableGameMode,
            "EnableHags" => Self::EnableHags,
            "DisableGameDvr" => Self::DisableGameDvr,
            "DisableMouseAcceleration" => Self::DisableMouseAcceleration,
            "CleanCaches" => Self::CleanCaches,
            "AddDefenderExclusions" => Self::AddDefenderExclusions,
            "DisableStartupApps" => Self::DisableStartupApps,
            "SetMonitorMaxHz" => Self::SetMonitorMaxHz,
            "DisableEthernetPowerSaving" => Self::DisableEthernetPowerSaving,
            "DisablePcieAspm" => Self::DisablePcieAspm,
            "DisableNicInterruptModeration" => Self::DisableNicInterruptModeration,
            "DisableNicFlowControl" => Self::DisableNicFlowControl,
            "StopBackgroundHogs" => Self::StopBackgroundHogs,
            "RaiseTdrDelay" => Self::RaiseTdrDelay,
            "DisableFastStartup" => Self::DisableFastStartup,
            "RepairWindowsSearch" => Self::RepairWindowsSearch,
            "RebuildSearchIndex" => Self::RebuildSearchIndex,
            "EnableNvidiaMaxPerformance" => Self::EnableNvidiaMaxPerformance,
            "EnableNvidiaLowLatency" => Self::EnableNvidiaLowLatency,
            "SetNvidiaShaderCacheUnlimited" => Self::SetNvidiaShaderCacheUnlimited,
            "EnableAmdAntiLag" => Self::EnableAmdAntiLag,
            "DisableFullscreenOptimizations" => Self::DisableFullscreenOptimizations,
            "DisableMpo" => Self::DisableMpo,
            "EnableTimerResolutionRequests" => Self::EnableTimerResolutionRequests,
            "SetVisualEffectsPerformance" => Self::SetVisualEffectsPerformance,
            "DisableGameBarCapture" => Self::DisableGameBarCapture,
            "RepairStartMenu" => Self::RepairStartMenu,
            "RepairTaskbar" => Self::RepairTaskbar,
            "EnableNetworkAdapter" => Self::EnableNetworkAdapter,
            "FlushDns" => Self::FlushDns,
            "ResetNetworkStack" => Self::ResetNetworkStack,
            "RepairAudio" => Self::RepairAudio,
            "SyncClock" => Self::SyncClock,
            "RepairSystemFiles" => Self::RepairSystemFiles,
            "RestartPendingUpdate" => Self::RestartPendingUpdate,
            _ => return None,
        })
    }

    pub fn needs_admin(self) -> bool {
        matches!(
            self,
            Self::EnableHags
                | Self::AddDefenderExclusions
                | Self::CleanCaches
                | Self::DisableEthernetPowerSaving
                | Self::DisablePcieAspm
                | Self::DisableNicInterruptModeration
                | Self::DisableNicFlowControl
                | Self::RaiseTdrDelay
                | Self::DisableFastStartup
                | Self::RepairWindowsSearch
                | Self::RebuildSearchIndex
                | Self::EnableNvidiaMaxPerformance
                | Self::EnableNvidiaLowLatency
                | Self::SetNvidiaShaderCacheUnlimited
                | Self::DisableMpo
                | Self::EnableTimerResolutionRequests
                | Self::RepairStartMenu
                | Self::RepairTaskbar
                | Self::EnableNetworkAdapter
                | Self::ResetNetworkStack
                | Self::RepairAudio
                | Self::SyncClock
                | Self::RepairSystemFiles
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub severity: FindingSeverity,
    pub fix: FixKind,
    pub requires_admin: bool,
    pub requires_reboot: bool,
    pub category: String,
    pub score_weight: i32,
    pub score_exempt: bool,
    pub bios_only: bool,
    #[serde(default)]
    pub fps_impact: String,
    #[serde(default)]
    pub plain_title: String,
    #[serde(default)]
    pub plain_summary: String,
    #[serde(default)]
    pub jargon_hint: String,
    #[serde(default)]
    pub section: String,
    #[serde(default)]
    pub recommended: bool,
    #[serde(default)]
    pub guide_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub scanned_at_utc: String,
    pub hardware: HardwareSnapshot,
    pub windows: WindowsGamingSnapshot,
    pub findings: Vec<Finding>,
    pub guides: Vec<GuideCard>,
    pub startup_apps: Vec<StartupApp>,
    pub game_libraries: Vec<GameLibrary>,
    pub detected_games: Vec<DetectedGame>,
    pub game_tips: Vec<GameTip>,
    pub thermals: ThermalSnapshot,
    pub network: NetworkSnapshot,
    pub pcie: PcieSnapshot,
    pub overlays: Vec<OverlayProcess>,
    pub uptime: UptimeSnapshot,
    pub bios_vendor: String,
    pub pc_name: String,
    pub display_stability: DisplayStabilitySnapshot,
    pub tune: TuneSnapshot,
    pub health_score: i32,
    pub health_grade: String,
    pub applied_fixes: Vec<String>,
    pub startup_keep_ids: Vec<String>,
    pub overlay_keep_names: Vec<String>,
    #[serde(default)]
    pub audit: HealthAudit,
    #[serde(default)]
    pub gpu_settings: GpuSettingsSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HardwareSnapshot {
    pub cpu_name: String,
    pub cpu_cores: i32,
    pub cpu_threads: i32,
    pub is_ryzen: bool,
    pub is_x3_d: bool,
    pub motherboard: String,
    pub bios_version: String,
    pub bios_date: String,
    pub power_plan_name: String,
    pub power_plan_guid: String,
    pub is_desktop: bool,
    pub total_ram_gb: f64,
    pub ram_stick_count: i32,
    pub ram_layout: String,
    pub ram_configured_mhz: i32,
    pub ram_type: String,
    pub xmp_likely_off: bool,
    pub ram_configured_mts: i32,
    pub ram_clock_mhz: i32,
    pub ram_rated_mts: i32,
    pub xmp_state: String,
    pub ram_speed_display: String,
    pub gpu_name: String,
    pub gpu_vram_gb: f64,
    pub gpu_vram_mib: i32,
    pub gpu_driver_version: String,
    pub gpu_driver_date: String,
    pub gpu_driver_looks_old: bool,
    pub gpu_vendor: String,
    pub gpu_driver_display: String,
    pub resizable_bar_status: String,
    pub resizable_bar_disabled: bool,
    pub has_discrete_gpu: bool,
    pub has_integrated_gpu: bool,
    #[serde(default)]
    pub secure_boot_enabled: Option<bool>,
    pub monitors: Vec<MonitorInfo>,
    pub drives: Vec<DriveInfoSnapshot>,
    pub caches: CacheSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub name: String,
    pub device_name: String,
    pub adapter_name: String,
    pub is_primary: bool,
    pub width: i32,
    pub height: i32,
    pub current_hz: i32,
    pub max_hz: i32,
    pub stuck_below_max: bool,
    pub connected_to_integrated_gpu: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfoSnapshot {
    pub letter: String,
    pub label: String,
    pub kind: String,
    pub total_gb: f64,
    pub free_gb: f64,
    pub free_percent: f64,
    pub low_free_space: bool,
    pub is_system_drive: bool,
    pub media_type: String,
    #[serde(default)]
    pub smart_warning: bool,
    #[serde(default)]
    pub smart_detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CacheSnapshot {
    pub nvidia_dx_cache_bytes: i64,
    pub amd_dx_cache_bytes: i64,
    pub user_temp_bytes: i64,
    pub windows_temp_bytes: i64,
    #[serde(default)]
    pub d3d_cache_bytes: i64,
}

impl CacheSnapshot {
    pub fn total_bytes(&self) -> i64 {
        self.nvidia_dx_cache_bytes + self.amd_dx_cache_bytes + self.user_temp_bytes + self.windows_temp_bytes + self.d3d_cache_bytes
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WindowsGamingSnapshot {
    pub game_mode_enabled: Option<bool>,
    pub hags_enabled: Option<bool>,
    pub game_dvr_enabled: bool,
    pub mouse_acceleration_enabled: bool,
    pub vrr_enabled: Option<bool>,
    pub defender_exclusions_readable: bool,
    pub defender_exclusions: Vec<String>,
    #[serde(default)]
    pub game_bar_capture_enabled: bool,
    #[serde(default)]
    pub visual_effects_performance: Option<bool>,
    #[serde(default)]
    pub fullscreen_optimizations_on: Option<bool>,
    #[serde(default)]
    pub mpo_disabled: Option<bool>,
    #[serde(default)]
    pub timer_requests_enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GpuSettingsSnapshot {
    pub vendor: String,
    pub power_management_max: Option<bool>,
    pub low_latency_on: Option<bool>,
    pub shader_cache_unlimited: Option<bool>,
    pub amd_anti_lag_on: Option<bool>,
    pub gsync_or_freesync_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GuideCard {
    pub id: String,
    pub title: String,
    pub body: String,
    pub selected_vendor: String,
    pub vendors: Vec<BiosVendorGuide>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BiosVendorGuide {
    pub id: String,
    pub label: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OverlayProcess {
    pub name: String,
    pub process_name: String,
    pub note: String,
    pub safe_to_close: bool,
    pub can_close: bool,
    pub guide_only: bool,
    pub kept: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UptimeSnapshot {
    pub hours: f64,
    pub needs_restart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DisplayStabilitySnapshot {
    pub tdr_count: i32,
    pub nvidia_driver_error_count: i32,
    pub amd_driver_error_count: i32,
    pub kernel_power_count: i32,
    pub most_recent_utc: Option<String>,
    pub most_recent_hang_utc: Option<String>,
    pub most_recent_kernel_power_utc: Option<String>,
    pub readable: bool,
    pub recent_events: Vec<StabilityEvent>,
}

impl DisplayStabilitySnapshot {
    pub fn driver_hang_count(&self) -> i32 {
        self.tdr_count + self.nvidia_driver_error_count + self.amd_driver_error_count
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StabilityEvent {
    pub source: String,
    pub event_id: i32,
    pub time_utc: String,
    pub excerpt: String,
    pub kernel_power: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TuneSnapshot {
    pub memory_integrity_enabled: Option<bool>,
    pub vbs_enabled: Option<bool>,
    pub pcie_aspm_enabled: bool,
    pub nic_interrupt_moderation_enabled: bool,
    pub nic_flow_control_enabled: bool,
    pub nic_adapter_name: String,
    pub d3d_cache_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StartupApp {
    pub id: String,
    pub display_name: String,
    pub command: String,
    pub location: String,
    pub hive: String,
    pub registry_path: String,
    pub value_name: String,
    pub publisher: String,
    pub source: String,
    pub kind: String,
    pub approved_path: String,
    pub approved_name: String,
    pub enabled: bool,
    pub is_offender: bool,
    pub is_protected: bool,
    pub locked: bool,
    pub keep_by_default: bool,
    pub requires_admin: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GameLibrary {
    pub vendor: String,
    pub path: String,
    pub excluded_from_defender: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    pub id: String,
    pub name: String,
    pub drive_letter: String,
    pub media_type: String,
    pub on_hdd: bool,
    #[serde(default)]
    pub exe_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GameTip {
    pub game_id: String,
    pub game_name: String,
    pub tips: Vec<String>,
    #[serde(default)]
    pub settings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ThermalSnapshot {
    pub gpu_celsius: Option<f64>,
    pub cpu_celsius: Option<f64>,
    pub gpu_source: String,
    pub cpu_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSnapshot {
    pub adapter_name: String,
    pub adapter_type: String,
    pub link_speed: String,
    pub dns_servers: Vec<String>,
    pub dns_label: String,
    pub energy_efficient_ethernet_enabled: bool,
    pub energy_efficient_ethernet_adapter: String,
    pub realtek_gaming25_gb_e: bool,
    #[serde(default)]
    pub adapter_disabled: bool,
    #[serde(default)]
    pub dns_looks_bad: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PcieSnapshot {
    pub current_generation: Option<i32>,
    pub max_generation: Option<i32>,
    pub current_width: Option<i32>,
    pub max_width: Option<i32>,
    pub below_max_link: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HealthAudit {
    pub summary: String,
    pub problem_count: i32,
    pub ok_count: i32,
    pub problems: Vec<Finding>,
    pub passed: Vec<Finding>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FixResult {
    pub success: bool,
    pub message: String,
    pub backup_id: Option<String>,
    pub requires_reboot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BackupRecord {
    pub id: String,
    pub timestamp_utc: String,
    pub fix_id: String,
    pub description: String,
    pub requires_admin: bool,
    pub irreversible: bool,
    pub previous_power_plan_guid: Option<String>,
    pub registry: Vec<RegistryBackupEntry>,
    pub startup: Vec<StartupBackupEntry>,
    pub defender_exclusions_added: Vec<String>,
    pub display_modes: Vec<DisplayModeBackup>,
    pub nic_properties: Vec<NicPropertyBackup>,
    pub notes: Vec<String>,
    pub service: Option<ServiceBackup>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RegistryBackupEntry {
    pub hive: String,
    pub path: String,
    pub name: String,
    pub kind: String,
    pub existed: bool,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StartupBackupEntry {
    pub hive: String,
    pub path: String,
    pub name: String,
    pub command: String,
    pub kind: String,
    pub approved_path: String,
    pub approved_name: String,
    pub previous_approved_base64: Option<String>,
    pub was_enabled: bool,
    pub task_name: String,
    pub store_package: String,
    pub store_task: String,
    pub previous_store_state: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DisplayModeBackup {
    pub device_name: String,
    pub width: i32,
    pub height: i32,
    pub bits_per_pel: i32,
    pub frequency: i32,
    pub position_x: i32,
    pub position_y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NicPropertyBackup {
    pub adapter_name: String,
    pub display_name: String,
    pub display_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ServiceBackup {
    pub name: String,
    pub start: Option<i32>,
    pub delayed_autostart: Option<i32>,
    pub was_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StartupSnapshot {
    pub timestamp_utc: String,
    pub entries: Vec<StartupSnapshotEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StartupSnapshotEntry {
    pub id: String,
    pub display_name: String,
    pub kind: String,
    pub hive: String,
    pub approved_path: String,
    pub approved_name: String,
    pub previous_approved_base64: Option<String>,
    pub was_enabled: bool,
    pub task_name: String,
    pub store_package: String,
    pub store_task: String,
    pub previous_store_state: Option<i32>,
}

pub fn now_utc() -> String {
    // RFC3339-ish UTC stamp without extra crates.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = secs / 86400;
    let tod = secs % 86400;
    let (y, m, d) = civil_from_days(days as i64);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

pub fn new_id() -> String {
    let mut bytes = [0u8; 16];
    let _ = getrandom::getrandom(&mut bytes);
    hex::encode(bytes)
}
