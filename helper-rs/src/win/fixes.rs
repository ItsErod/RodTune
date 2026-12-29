#![cfg(windows)]

use crate::catalog;
use crate::models::{FixKind, FixResult, ScanReport};
use crate::search_plan;
use crate::win::backup::{self, new_backup};
use crate::win::elevation;
use crate::win::process::{powershell, run};
use crate::win::registry;
use crate::win::scan;
use crate::win::startup;
use std::fs;
use std::path::{Path, PathBuf};

pub fn apply(kind: FixKind, report: &ScanReport, startup_ids: &[String]) -> FixResult {
    if kind == FixKind::None {
        return fail("No automatic fix is available for this item.");
    }
    if kind.needs_admin() && !elevation::is_administrator() {
        return fail("This change needs permission. FPSTune will ask Windows for it.");
    }
    match kind {
        FixKind::EnableHighPerformancePowerPlan => enable_high_performance(),
        FixKind::EnableGameMode => enable_game_mode(),
        FixKind::EnableHags => enable_hags(),
        FixKind::DisableGameDvr => disable_game_dvr(),
        FixKind::DisableMouseAcceleration => disable_mouse_accel(),
        FixKind::CleanCaches => clean_caches(),
        FixKind::AddDefenderExclusions => add_defender(report),
        FixKind::DisableStartupApps => disable_startup(startup_ids),
        FixKind::SetMonitorMaxHz => set_monitor_hz(report),
        FixKind::DisableEthernetPowerSaving => disable_eee(report),
        FixKind::DisablePcieAspm => disable_aspm(),
        FixKind::DisableNicInterruptModeration => disable_nic(report, "Interrupt Moderation", "disable-nic-im"),
        FixKind::DisableNicFlowControl => disable_nic(report, "Flow Control", "disable-nic-flow"),
        FixKind::RaiseTdrDelay => raise_tdr(),
        FixKind::DisableFastStartup => disable_fast_startup(),
        FixKind::RepairWindowsSearch => repair_search(),
        FixKind::RebuildSearchIndex => rebuild_index(),
        FixKind::EnableNvidiaMaxPerformance => nvidia_max_perf(),
        FixKind::EnableNvidiaLowLatency => nvidia_low_latency(),
        FixKind::SetNvidiaShaderCacheUnlimited => nvidia_shader_unlimited(),
        FixKind::EnableAmdAntiLag => amd_anti_lag(),
        FixKind::DisableFullscreenOptimizations => disable_fso(report),
        FixKind::DisableMpo => disable_mpo(),
        FixKind::EnableTimerResolutionRequests => enable_timer_requests(),
        FixKind::SetVisualEffectsPerformance => visual_performance(),
        FixKind::DisableGameBarCapture => disable_game_bar(),
        FixKind::RepairStartMenu => repair_start_menu(),
        FixKind::RepairTaskbar => repair_taskbar(),
        FixKind::EnableNetworkAdapter => enable_adapter(),
        FixKind::FlushDns => flush_dns(),
        FixKind::ResetNetworkStack => reset_network(),
        FixKind::RepairAudio => repair_audio(),
        FixKind::SyncClock => sync_clock(),
        FixKind::RepairSystemFiles => repair_system_files(),
        FixKind::RestartPendingUpdate => restart_pending(),
        FixKind::StopBackgroundHogs => fail("Tick overlay helpers in the list. FPSTune does not close Discord or other apps you use."),
        FixKind::None => fail("No automatic fix is available for this item."),
    }
}

pub fn restore(record: &crate::models::BackupRecord) -> FixResult {
    if record.requires_admin && !elevation::is_administrator() {
        return fail("Restoring this backup needs permission.");
    }
    if record.irreversible {
        return fail("This change cannot be undone. Deleted cache files are already gone. Games rebuild them later.");
    }
    for entry in &record.registry {
        registry::restore(entry);
    }
    if let Some(service) = &record.service {
        if service.name.eq_ignore_ascii_case("WSearch") {
            if let Some(start) = service.start {
                registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\WSearch", "Start", start as u32);
            }
            if let Some(delayed) = service.delayed_autostart {
                registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\WSearch", "DelayedAutostart", delayed as u32);
            }
        }
    }
    if !record.startup.is_empty() {
        if let Some(snapshot) = startup::load_snapshot() {
            startup::restore(&snapshot);
        }
    }
    if let Some(guid) = &record.previous_power_plan_guid {
        if !guid.is_empty() {
            run("powercfg", &format!("/setactive {guid}"), 8000);
        }
    }
    for path in &record.defender_exclusions_added {
        powershell(&format!("Remove-MpPreference -ExclusionPath '{}'", path.replace('\'', "''")), 15000);
    }
    ok_msg(&format!("Restored the backup from {}.", record.timestamp_utc), Some(record.id.clone()), false)
}

pub fn undo_latest() -> FixResult {
    match backup::latest() {
        Some(record) => restore(&record),
        None => fail("No FPSTune backup was found."),
    }
}

fn enable_high_performance() -> FixResult {
    let mut backup = new_backup("enable-high-performance", "Turn on High Performance power", false);
    backup.previous_power_plan_guid = Some(active_plan_guid());
    backup::save(&backup);
    run("powercfg", "/setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", 8000);
    if active_plan_guid() != "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c" {
        run("powercfg", "-duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61", 8000);
        run("powercfg", "/setactive e9a42b02-d5df-448d-aa00-03f14749eb61", 8000);
    }
    ok(&backup, "Power plan set to High Performance, or Ultimate Performance if High Performance was unavailable.")
}

fn enable_game_mode() -> FixResult {
    let mut backup = new_backup("enable-game-mode", "Turn on Windows Game Mode", false);
    backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\GameBar", "AutoGameModeEnabled"));
    backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\GameBar", "AllowAutoGameMode"));
    backup::save(&backup);
    registry::set_dword("HKCU", r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
    registry::set_dword("HKCU", r"Software\Microsoft\GameBar", "AllowAutoGameMode", 1);
    ok(&backup, "Windows Game Mode is on.")
}

fn enable_hags() -> FixResult {
    let mut backup = new_backup("enable-hags", "Turn on hardware GPU scheduling", true);
    backup.registry.push(registry::capture("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode"));
    backup::save(&backup);
    registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2);
    ok_msg("Hardware GPU scheduling is on. Restart Windows for the change to take effect.", Some(backup.id), true)
}

fn disable_game_dvr() -> FixResult {
    let mut backup = new_backup("disable-game-dvr", "Turn off Xbox background recording", false);
    backup.registry.push(registry::capture("HKCU", r"System\GameConfigStore", "GameDVR_Enabled"));
    backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"));
    backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "HistoricalCaptureEnabled"));
    backup::save(&backup);
    registry::set_dword("HKCU", r"System\GameConfigStore", "GameDVR_Enabled", 0);
    registry::set_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0);
    registry::set_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "HistoricalCaptureEnabled", 0);
    ok(&backup, "Xbox background recording is off.")
}

fn disable_game_bar() -> FixResult {
    let mut backup = new_backup("disable-game-bar", "Turn off Game Bar capture", false);
    backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"));
    backup::save(&backup);
    registry::set_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0);
    ok(&backup, "Xbox Game Bar capture is off.")
}

fn disable_mouse_accel() -> FixResult {
    let mut backup = new_backup("disable-mouse-accel", "Turn off mouse acceleration", false);
    backup.registry.push(registry::capture("HKCU", r"Control Panel\Mouse", "MouseSpeed"));
    backup.registry.push(registry::capture("HKCU", r"Control Panel\Mouse", "MouseThreshold1"));
    backup.registry.push(registry::capture("HKCU", r"Control Panel\Mouse", "MouseThreshold2"));
    backup::save(&backup);
    registry::set_string("HKCU", r"Control Panel\Mouse", "MouseSpeed", "0");
    registry::set_string("HKCU", r"Control Panel\Mouse", "MouseThreshold1", "0");
    registry::set_string("HKCU", r"Control Panel\Mouse", "MouseThreshold2", "0");
    ok(&backup, "Mouse acceleration is off.")
}

fn clean_caches() -> FixResult {
    let mut backup = new_backup("clean-caches", "Clear saved game graphics and Temp folders", true);
    backup.irreversible = true;
    backup.notes.push("Deleted cache files cannot be restored. Games rebuild shader caches later.".into());
    backup::save(&backup);
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let targets = [
        PathBuf::from(&local).join("NVIDIA").join("DXCache"),
        PathBuf::from(&local).join("NVIDIA").join("GLCache"),
        PathBuf::from(&local).join("AMD").join("DxCache"),
        PathBuf::from(&local).join("AMD").join("DxcCache"),
        PathBuf::from(&local).join("D3DSCache"),
        std::env::temp_dir(),
        PathBuf::from(r"C:\Windows\Temp"),
    ];
    let mut freed = 0i64;
    for target in targets {
        if forbidden_clean(&target) { continue; }
        freed += clean_dir(&target);
    }
    ok(&backup, &format!("Cleared saved game graphics and Temp folders. Freed {}. Downloads and Documents were not touched.", crate::rules::format_bytes(freed)))
}

fn add_defender(report: &ScanReport) -> FixResult {
    let mut backup = new_backup("add-defender-exclusions", "Exclude game folders from Defender scans", true);
    backup::save(&backup);
    for lib in &report.game_libraries {
        if lib.excluded_from_defender { continue; }
        powershell(&format!("Add-MpPreference -ExclusionPath '{}'", lib.path.replace('\'', "''")), 15000);
        backup.defender_exclusions_added.push(lib.path.clone());
    }
    backup::save(&backup);
    ok(&backup, &format!("Added Defender exclusions for {} game folder(s). Defender stays on.", backup.defender_exclusions_added.len()))
}

fn disable_startup(ids: &[String]) -> FixResult {
    let apps = startup::list();
    let disable: std::collections::HashSet<String> = ids.iter().map(|s| s.to_ascii_lowercase()).collect();
    let keep: Vec<String> = apps.iter().filter(|a| a.locked || !disable.contains(&a.id.to_ascii_lowercase())).map(|a| a.id.clone()).collect();
    startup::apply_keep(&keep, elevation::is_administrator())
}

fn set_monitor_hz(report: &ScanReport) -> FixResult {
    let stuck: Vec<_> = report.hardware.monitors.iter().filter(|m| m.stuck_below_max && !m.device_name.is_empty()).collect();
    if stuck.is_empty() {
        return fail("No monitor is running below its max refresh rate.");
    }
    let backup = new_backup("set-monitor-hz", "Set monitors to max refresh rate", false);
    backup::save(&backup);
    let mut changed = 0;
    for monitor in stuck {
        let script = format!(
            "$sig = @'\nusing System; using System.Runtime.InteropServices; public class C {{ [DllImport(\"user32.dll\")] public static extern int ChangeDisplaySettingsEx(string d, ref DEVMODE dm, IntPtr h, int f, IntPtr l); [DllImport(\"user32.dll\")] public static extern bool EnumDisplaySettings(string d, int m, ref DEVMODE dm); [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Ansi)] public struct DEVMODE {{ [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string dmDeviceName; public short dmSpecVersion; public short dmDriverVersion; public short dmSize; public short dmDriverExtra; public int dmFields; public int dmPositionX; public int dmPositionY; public int dmDisplayOrientation; public int dmDisplayFixedOutput; public short dmColor; public short dmDuplex; public short dmYResolution; public short dmTTOption; public short dmCollate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string dmFormName; public short dmLogPixels; public int dmBitsPerPel; public int dmPelsWidth; public int dmPelsHeight; public int dmDisplayFlags; public int dmDisplayFrequency; }} }}\n'@; Add-Type $sig; $dm = New-Object C+DEVMODE; $dm.dmSize = [Runtime.InteropServices.Marshal]::SizeOf($dm); [void][C]::EnumDisplaySettings('{}', -1, [ref]$dm); $dm.dmDisplayFrequency = {}; $dm.dmFields = 0x400000; [C]::ChangeDisplaySettingsEx('{}', [ref]$dm, [IntPtr]::Zero, 1, [IntPtr]::Zero)",
            monitor.device_name, monitor.max_hz, monitor.device_name
        );
        let result = powershell(&script, 8000);
        if result.trim() == "0" { changed += 1; }
    }
    if changed > 0 {
        ok(&backup, &format!("Set {changed} monitor(s) to the highest refresh rate."))
    } else {
        fail("Windows did not accept the refresh rate change.")
    }
}

fn disable_eee(report: &ScanReport) -> FixResult {
    let adapter = &report.network.energy_efficient_ethernet_adapter;
    if adapter.is_empty() {
        return fail("No Ethernet power-saving property was found.");
    }
    let mut backup = new_backup("disable-eee", "Turn off Energy-Efficient Ethernet", true);
    backup.nic_properties.push(crate::models::NicPropertyBackup { adapter_name: adapter.clone(), display_name: "Energy-Efficient Ethernet".into(), display_value: "Enabled".into() });
    backup::save(&backup);
    powershell(&format!("Get-NetAdapterAdvancedProperty -Name '{}' | Where-Object {{ $_.DisplayName -match 'Energy|Green|EEE' }} | ForEach-Object {{ Set-NetAdapterAdvancedProperty -Name $_.Name -DisplayName $_.DisplayName -DisplayValue 'Disabled' }}", adapter.replace('\'', "''")), 15000);
    ok(&backup, "Energy-Efficient Ethernet is off.")
}

fn disable_aspm() -> FixResult {
    let backup = new_backup("disable-pcie-aspm", "Turn off PCIe power saving", true);
    backup::save(&backup);
    run("powercfg", "/setacvalueindex SCHEME_CURRENT SUB_PCIEXPRESS ASPM 0", 8000);
    run("powercfg", "/setdcvalueindex SCHEME_CURRENT SUB_PCIEXPRESS ASPM 0", 8000);
    run("powercfg", "/setactive SCHEME_CURRENT", 8000);
    ok(&backup, "PCIe power saving is off for the current power plan.")
}

fn disable_nic(report: &ScanReport, display: &str, fix_id: &str) -> FixResult {
    let adapter = &report.tune.nic_adapter_name;
    if adapter.is_empty() {
        return fail("No active network adapter was found.");
    }
    let mut backup = new_backup(fix_id, &format!("Turn off {display}"), true);
    backup.nic_properties.push(crate::models::NicPropertyBackup { adapter_name: adapter.clone(), display_name: display.into(), display_value: "Enabled".into() });
    backup::save(&backup);
    powershell(&format!("Get-NetAdapterAdvancedProperty -Name '{}' | Where-Object {{ $_.DisplayName -match '{}' }} | ForEach-Object {{ Set-NetAdapterAdvancedProperty -Name $_.Name -DisplayName $_.DisplayName -DisplayValue 'Disabled' }}", adapter.replace('\'', "''"), display.replace('\'', "''")), 15000);
    ok(&backup, &format!("{display} is off on {adapter}."))
}

fn raise_tdr() -> FixResult {
    let mut backup = new_backup("raise-tdr", "Give the graphics driver more time to recover", true);
    backup.registry.push(registry::capture("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "TdrDelay"));
    backup.registry.push(registry::capture("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "TdrDdiDelay"));
    backup::save(&backup);
    registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "TdrDelay", 8);
    registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "TdrDdiDelay", 8);
    ok_msg("Graphics driver timeout set to 8 seconds. Restart Windows for the change to take effect.", Some(backup.id), true)
}

fn disable_fast_startup() -> FixResult {
    let mut backup = new_backup("disable-fast-startup", "Turn off Fast Startup", true);
    backup.registry.push(registry::capture("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled"));
    backup::save(&backup);
    registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled", 0);
    ok(&backup, "Fast Startup is off. The next Restart or Shut Down will fully reset Windows.")
}

fn repair_search() -> FixResult {
    let snap = scan::search_snapshot();
    let family = snap.family;
    let mut backup = new_backup("repair-windows-search", "Fix Windows search", true);
    backup.service = Some(crate::models::ServiceBackup {
        name: "WSearch".into(),
        start: snap.service_start,
        delayed_autostart: registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\WSearch", "DelayedAutostart").map(|v| v as i32),
        was_running: snap.service_running == Some(true),
    });
    if search_plan::uses_bing_panel_fix(family) {
        backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled"));
    }
    backup::save(&backup);
    let process_name = search_plan::search_process_name(family);
    run("taskkill", &format!("/IM {process_name}.exe /F"), 8000);
    registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\WSearch", "Start", 2);
    registry::set_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\WSearch", "DelayedAutostart", 1);
    run("sc.exe", "start WSearch", 20000);
    let package = search_plan::search_package_name(family);
    powershell(&format!("Get-AppxPackage -AllUsers {package} | ForEach-Object {{ Add-AppxPackage -DisableDevelopmentMode -Register (Join-Path $_.InstallLocation 'AppxManifest.xml') }}"), 120000);
    if search_plan::uses_bing_panel_fix(family) {
        registry::set_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", 0);
    }
    restart_explorer();
    ok(&backup, "Windows search repair finished. If search is still blank, restart the PC. Undo restores the previous search settings.")
}

fn rebuild_index() -> FixResult {
    registry::set_dword("HKLM", r"SOFTWARE\Microsoft\Windows Search", "SetupCompletedSuccessfully", 0);
    run("sc.exe", "stop WSearch", 30000);
    std::thread::sleep(std::time::Duration::from_secs(2));
    run("sc.exe", "start WSearch", 30000);
    ok_msg("Search list rebuild started. Results may be incomplete until it finishes.", None, false)
}

fn nvidia_max_perf() -> FixResult {
    let path = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000";
    let mut backup = new_backup("nvidia-max-perf", "Set NVIDIA power mode to max performance", true);
    backup.registry.push(registry::capture("HKLM", path, "PowerMizerEnable"));
    backup.registry.push(registry::capture("HKLM", path, "PowerMizerLevel"));
    backup.registry.push(registry::capture("HKLM", path, "PowerMizerLevelAC"));
    backup::save(&backup);
    registry::set_dword("HKLM", path, "PowerMizerEnable", 0);
    registry::set_dword("HKLM", path, "PowerMizerLevel", 1);
    registry::set_dword("HKLM", path, "PowerMizerLevelAC", 1);
    ok(&backup, "NVIDIA power mode is set toward maximum performance.")
}

fn nvidia_low_latency() -> FixResult {
    let mut backup = new_backup("nvidia-low-latency", "Turn on NVIDIA Low Latency Mode", true);
    backup.registry.push(registry::capture("HKCU", r"Software\NVIDIA Corporation\Global\NVTweak", "Gestalt"));
    backup::save(&backup);
    registry::set_dword("HKCU", r"Software\NVIDIA Corporation\Global\NVTweak", "Gestalt", 1);
    if registry::get_dword("HKCU", r"Software\NVIDIA Corporation\Global\NVTweak", "Gestalt") == Some(1) {
        ok(&backup, "NVIDIA Low Latency Mode is on.")
    } else {
        ok(&backup, "FPSTune could not confirm Low Latency Mode. Open the NVIDIA app, Graphics, and set Low Latency Mode to Ultra.")
    }
}

fn nvidia_shader_unlimited() -> FixResult {
    let path = r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Global\NVTweak";
    let mut backup = new_backup("nvidia-shader", "Set NVIDIA shader cache to unlimited", true);
    backup.registry.push(registry::capture("HKLM", path, "ShaderCacheSize"));
    backup::save(&backup);
    registry::set_dword("HKLM", path, "ShaderCacheSize", 0xFFFFFFFF);
    if registry::get_dword("HKLM", path, "ShaderCacheSize") == Some(0xFFFFFFFF) {
        ok(&backup, "NVIDIA shader cache, saved game graphics data, is set to unlimited.")
    } else {
        ok(&backup, "FPSTune could not confirm the shader cache size. Open the NVIDIA app, Graphics, and set Shader Cache Size to Unlimited.")
    }
}

fn amd_anti_lag() -> FixResult {
    let mut backup = new_backup("amd-antilag", "Turn on AMD Anti-Lag", false);
    backup.registry.push(registry::capture("HKCU", r"Software\AMD\DVR", "AntiLag"));
    backup::save(&backup);
    registry::set_dword("HKCU", r"Software\AMD\DVR", "AntiLag", 1);
    if registry::get_dword("HKCU", r"Software\AMD\DVR", "AntiLag") == Some(1) {
        ok(&backup, "AMD Anti-Lag is on.")
    } else {
        ok(&backup, "FPSTune could not confirm Anti-Lag. Open AMD Software, Gaming, Graphics, and turn Anti-Lag on.")
    }
}

fn disable_fso(report: &ScanReport) -> FixResult {
    let mut backup = new_backup("disable-fso", "Turn off fullscreen optimizations for detected games", false);
    backup::save(&backup);
    let mut count = 0;
    for game in &report.detected_games {
        if game.exe_path.is_empty() { continue; }
        let key = format!(r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers");
        backup.registry.push(registry::capture("HKCU", &key, &game.exe_path));
        registry::set_string("HKCU", &key, &game.exe_path, "~ DISABLEDXMAXIMIZEDWINDOWEDMODE");
        count += 1;
    }
    backup::save(&backup);
    if count == 0 {
        ok(&backup, "No game program path was found to change. Use each game's own fullscreen setting.")
    } else {
        ok(&backup, &format!("Turned off fullscreen optimizations for {count} game(s)."))
    }
}

fn disable_mpo() -> FixResult {
    let mut backup = new_backup("disable-mpo", "Turn off multiplane overlay", true);
    backup.registry.push(registry::capture("HKLM", r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode"));
    backup::save(&backup);
    registry::set_dword("HKLM", r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode", 5);
    ok_msg("Multiplane overlay is off. Restart Windows for the change to take effect.", Some(backup.id), true)
}

fn enable_timer_requests() -> FixResult {
    let path = r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel";
    let mut backup = new_backup("timer-requests", "Allow Windows timer requests", true);
    backup.registry.push(registry::capture("HKLM", path, "GlobalTimerResolutionRequests"));
    backup::save(&backup);
    registry::set_dword("HKLM", path, "GlobalTimerResolutionRequests", 1);
    ok_msg("Windows timer requests are allowed. Restart Windows for the change to take effect.", Some(backup.id), true)
}

fn visual_performance() -> FixResult {
    let mut backup = new_backup("visual-fx", "Set Windows visual effects to best performance", false);
    backup.registry.push(registry::capture("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", "VisualFXSetting"));
    backup::save(&backup);
    registry::set_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", "VisualFXSetting", 2);
    ok(&backup, "Windows visual effects are set to best performance.")
}

fn repair_start_menu() -> FixResult {
    let backup = new_backup("repair-start-menu", "Fix the Start menu", true);
    backup::save(&backup);
    powershell("Get-AppxPackage Microsoft.Windows.StartMenuExperienceHost | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register (Join-Path $_.InstallLocation 'AppxManifest.xml') }", 60000);
    restart_explorer();
    ok(&backup, "Start menu repair finished. If it still will not open, restart the PC.")
}

fn repair_taskbar() -> FixResult {
    let backup = new_backup("repair-taskbar", "Restart the taskbar", true);
    backup::save(&backup);
    restart_explorer();
    ok(&backup, "The taskbar was restarted.")
}

fn enable_adapter() -> FixResult {
    let backup = new_backup("enable-adapter", "Turn the network adapter back on", true);
    backup::save(&backup);
    powershell("Get-NetAdapter | Where-Object Status -eq 'Disabled' | Enable-NetAdapter -Confirm:$false", 20000);
    ok(&backup, "Tried to turn disabled network adapters back on.")
}

fn flush_dns() -> FixResult {
    run("ipconfig", "/flushdns", 8000);
    ok_msg("Internet name lookup was refreshed.", None, false)
}

fn reset_network() -> FixResult {
    let mut backup = new_backup("reset-network", "Reset network helpers", true);
    backup.irreversible = true;
    backup::save(&backup);
    run("netsh", "winsock reset", 15000);
    run("netsh", "int ip reset", 15000);
    ok_msg("Network helpers were reset. Restart the PC to finish.", Some(backup.id), true)
}

fn repair_audio() -> FixResult {
    let backup = new_backup("repair-audio", "Restart Windows audio", true);
    backup::save(&backup);
    run("net", "stop Audiosrv", 15000);
    run("net", "start Audiosrv", 15000);
    ok(&backup, "Windows audio was restarted.")
}

fn sync_clock() -> FixResult {
    run("w32tm", "/resync", 15000);
    ok_msg("Asked Windows to sync the clock.", None, false)
}

fn repair_system_files() -> FixResult {
    let sfc = run("sfc", "/scannow", 600000);
    let dism = run("DISM", "/Online /Cleanup-Image /RestoreHealth", 600000);
    let mut summary = format!("{sfc} {dism}").replace('\n', " ");
    if summary.len() > 240 { summary.truncate(240); }
    ok_msg(&format!("Ran the Windows file checker and image repair. {summary}"), None, false)
}

fn restart_pending() -> FixResult {
    run("shutdown", "/r /t 20 /c FPSTune needs a restart to finish a Windows update. Save your work.", 4000);
    ok_msg("Windows will restart in 20 seconds. Save your work.", None, true)
}

pub fn close_overlays(names: &[String]) -> FixResult {
    let allowed: Vec<String> = names.iter().filter(|n| catalog::can_close_overlay(n, false)).cloned().collect();
    if allowed.is_empty() {
        return fail("Tick at least one overlay helper. Apps you use are never closed.");
    }
    let mut backup = new_backup("stop-hogs", "Close ticked overlay helpers", false);
    backup.irreversible = true;
    backup::save(&backup);
    let mut stopped = 0;
    for name in allowed {
        let exe = if name.to_ascii_lowercase().ends_with(".exe") { name.clone() } else { format!("{name}.exe") };
        run("taskkill", &format!("/IM {exe} /F"), 8000);
        stopped += 1;
    }
    ok(&backup, &format!("Closed {stopped} overlay helper(s). Discord and other apps you use were left alone."))
}

pub fn run_command(id: &str) -> FixResult {
    let Some(cmd) = crate::commands::find(id) else {
        return fail("That action is not on the allowlist.");
    };
    if cmd.needs_admin && !elevation::is_administrator() {
        return fail("This action needs permission.");
    }
    match id {
        "clear-shader-cache" => clean_caches(),
        "flush-dns" => flush_dns(),
        "open-nvidia-panel" => {
            crate::win::process::open_url("https://www.nvidia.com/en-us/software/nvidia-app/");
            let _ = std::process::Command::new("cmd").args(["/C", "start", "", "nvcplui.exe"]).spawn();
            ok_msg("Opened NVIDIA graphics settings.", None, false)
        }
        "open-amd-software" => {
            crate::win::process::open_url("https://www.amd.com/en/products/software/adrenalin.html");
            ok_msg("Opened AMD graphics settings.", None, false)
        }
        "sfc-scannow" => {
            let out = run("sfc", "/scannow", 600000);
            ok_msg(&format!("Windows file check finished. {}", clip(&out)), None, false)
        }
        "dism-restore-health" => {
            let out = run("DISM", "/Online /Cleanup-Image /RestoreHealth", 600000);
            ok_msg(&format!("Windows image repair finished. {}", clip(&out)), None, false)
        }
        "reregister-windows-search" => repair_search(),
        "rebuild-search-index" => rebuild_index(),
        "winsock-reset" => {
            run("netsh", "winsock reset", 15000);
            ok_msg("Network helpers were reset. Restart the PC to finish.", None, true)
        }
        "ip-reset" => {
            run("netsh", "int ip reset", 15000);
            ok_msg("Internet address settings were reset. Restart the PC to finish.", None, true)
        }
        _ => fail("That action is not on the allowlist."),
    }
}

fn restart_explorer() {
    run("taskkill", "/IM explorer.exe /F", 8000);
    std::thread::sleep(std::time::Duration::from_millis(800));
    let explorer = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("explorer.exe");
    let _ = std::process::Command::new(explorer).spawn();
}

fn active_plan_guid() -> String {
    let output = run("powercfg", "/getactivescheme", 8000);
    output.split_whitespace().find(|p| p.len() == 36 && p.contains('-')).unwrap_or("").to_string()
}

fn forbidden_clean(path: &Path) -> bool {
    let full = path.to_string_lossy().to_ascii_lowercase();
    let profile = std::env::var("USERPROFILE").unwrap_or_default().to_ascii_lowercase();
    full.starts_with(&format!("{profile}\\downloads")) || full.starts_with(&format!("{profile}\\documents"))
}

fn clean_dir(path: &Path) -> i64 {
    if !path.exists() { return 0; }
    let mut freed = 0;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                freed += clean_dir(&p);
            } else if let Ok(meta) = entry.metadata() {
                let size = meta.len() as i64;
                if fs::remove_file(&p).is_ok() {
                    freed += size;
                }
            }
        }
    }
    freed
}

fn clip(text: &str) -> String {
    let flat = text.replace('\n', " ");
    if flat.len() > 180 { flat[..180].to_string() } else { flat }
}

fn fail(message: &str) -> FixResult {
    FixResult { success: false, message: message.into(), ..Default::default() }
}

fn ok(backup: &crate::models::BackupRecord, message: &str) -> FixResult {
    ok_msg(message, Some(backup.id.clone()), false)
}

fn ok_msg(message: &str, backup_id: Option<String>, reboot: bool) -> FixResult {
    FixResult { success: true, message: message.into(), backup_id, requires_reboot: reboot }
}
