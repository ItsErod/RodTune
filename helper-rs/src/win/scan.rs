#![cfg(windows)]

use crate::analyzer;
use crate::bios;
use crate::catalog;
use crate::memory::{self, RamStickInfo};
use crate::models::*;
use crate::rules;
use crate::search_plan::{self, WindowsSearchSnapshot};
use crate::win::process::{powershell, run};
use crate::win::registry;
use crate::win::startup;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub fn scan() -> ScanReport {
    let mut report = ScanReport {
        scanned_at_utc: now_utc(),
        bios_vendor: "generic".into(),
        pc_name: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "this PC".into()),
        ..ScanReport::default()
    };
    report.hardware.is_desktop = true;
    report.hardware.cpu_name = "Unknown CPU".into();
    report.hardware.motherboard = "Unknown motherboard".into();
    report.hardware.bios_version = "Unknown".into();
    report.hardware.bios_date = "Unknown".into();
    report.hardware.power_plan_name = "Unknown".into();
    report.hardware.ram_type = "Unknown".into();
    report.hardware.ram_layout = "Unknown".into();
    report.hardware.ram_speed_display = "unknown speed".into();
    report.hardware.xmp_state = "Unknown".into();
    report.hardware.gpu_name = "Unknown GPU".into();
    report.hardware.gpu_driver_version = "Unknown".into();
    report.hardware.gpu_driver_date = "Unknown".into();
    report.hardware.gpu_vendor = "Unknown".into();
    report.hardware.resizable_bar_status = "Unknown".into();
    report.thermals.gpu_source = "N/A".into();
    report.thermals.cpu_source = "N/A".into();
    report.network.adapter_name = "Unknown".into();
    report.network.adapter_type = "Unknown".into();
    report.network.link_speed = "Unknown".into();
    report.network.dns_label = "Unknown".into();

    scan_cpu_board(&mut report);
    scan_power(&mut report);
    scan_ram(&mut report);
    scan_gpu(&mut report);
    scan_monitors(&mut report);
    scan_drives(&mut report);
    scan_caches(&mut report);
    scan_windows(&mut report);
    report.startup_apps = startup::list();
    scan_game_libraries(&mut report);
    scan_drive_media(&mut report);
    scan_games(&mut report);
    scan_pcie(&mut report);
    scan_thermals(&mut report);
    scan_network(&mut report);
    scan_overlays(&mut report);
    scan_uptime(&mut report);
    scan_vrr(&mut report);
    scan_display_stability(&mut report);
    scan_tune(&mut report);
    scan_gpu_settings(&mut report);
    scan_secure_boot(&mut report);
    report.bios_vendor = bios::detect_vendor(&report.hardware.motherboard, &report.hardware.motherboard);
    let search = search_snapshot();
    let audit_input = crate::win::audit::collect(&report);
    analyzer::apply(&mut report, Some(&search), &audit_input);
    let key = crate::win::history_key();
    report.startup_keep_ids = startup::default_keep_ids(&report.startup_apps, &startup::load_keep_ids(&key));
    report.overlay_keep_names = load_overlay_keep();
    for overlay in &mut report.overlays {
        overlay.kept = report.overlay_keep_names.iter().any(|n| n.eq_ignore_ascii_case(&overlay.process_name) || n.eq_ignore_ascii_case(&overlay.name));
    }
    report
}

fn cim(query: &str) -> Vec<Value> {
    let script = format!("Get-CimInstance -Query \"{query}\" | ConvertTo-Json -Compress -Depth 3");
    parse_json_list(&powershell(&script, 12000))
}

fn parse_json_list(text: &str) -> Vec<Value> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(Value::Array(items)) => items,
        Ok(other) => vec![other],
        Err(_) => Vec::new(),
    }
}

fn jstr(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| {
        if x.is_string() {
            x.as_str().map(|s| s.to_string())
        } else if x.is_number() {
            Some(x.to_string())
        } else {
            None
        }
    })
}

fn jint(v: &Value, key: &str) -> i32 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|n| n as i64)).or_else(|| x.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0) as i32
}

fn jlong(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|n| n as i64)).or_else(|| x.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0)
}

fn scan_cpu_board(report: &mut ScanReport) {
    if let Some(cpu) = cim("SELECT Name, NumberOfCores, NumberOfLogicalProcessors FROM Win32_Processor").first() {
        report.hardware.cpu_name = jstr(cpu, "Name").unwrap_or(report.hardware.cpu_name.clone());
        report.hardware.cpu_cores = jint(cpu, "NumberOfCores");
        report.hardware.cpu_threads = jint(cpu, "NumberOfLogicalProcessors");
    }
    report.hardware.is_ryzen = report.hardware.cpu_name.to_ascii_lowercase().contains("ryzen");
    report.hardware.is_x3_d = report.hardware.cpu_name.to_ascii_lowercase().contains("x3d");
    if let Some(board) = cim("SELECT Manufacturer, Product FROM Win32_BaseBoard").first() {
        let maker = jstr(board, "Manufacturer").unwrap_or_default();
        let product = jstr(board, "Product").unwrap_or_default();
        let label = format!("{maker} {product}").trim().to_string();
        if !label.is_empty() {
            report.hardware.motherboard = label;
        }
    }
    if report.hardware.motherboard == "Unknown motherboard" || report.hardware.motherboard.is_empty() {
        if let Some(sys) = cim("SELECT Manufacturer, Model FROM Win32_ComputerSystem").first() {
            let maker = jstr(sys, "Manufacturer").unwrap_or_default();
            let model = jstr(sys, "Model").unwrap_or_default();
            let label = format!("{maker} {model}").trim().to_string();
            if !label.is_empty() {
                report.hardware.motherboard = label;
            }
        }
    }
    if let Some(bios) = cim("SELECT SMBIOSBIOSVersion, ReleaseDate FROM Win32_BIOS").first() {
        report.hardware.bios_version = jstr(bios, "SMBIOSBIOSVersion").unwrap_or_else(|| "Unknown".into());
        if let Some(date) = jstr(bios, "ReleaseDate") {
            report.hardware.bios_date = cim_date(&date).unwrap_or_else(|| "Unknown".into());
        }
    }
    report.hardware.is_desktop = cim("SELECT DeviceID FROM Win32_Battery").is_empty();
}

fn cim_date(value: &str) -> Option<String> {
    if value.len() >= 8 && value.chars().take(8).all(|c| c.is_ascii_digit()) {
        return Some(format!("{}-{}-{}", &value[0..4], &value[4..6], &value[6..8]));
    }
    None
}

fn scan_power(report: &mut ScanReport) {
    let output = run("powercfg", "/getactivescheme", 8000);
    if let Some(start) = output.find(|c: char| c.is_ascii_hexdigit()) {
        let rest = &output[start..];
        if rest.len() >= 36 {
            let guid = rest[..36].to_string();
            if guid.chars().filter(|c| *c == '-').count() == 4 {
                report.hardware.power_plan_guid = guid;
            }
        }
    }
    if let Some(open) = output.find('(') {
        if let Some(close) = output[open..].find(')') {
            report.hardware.power_plan_name = output[open + 1..open + close].trim().to_string();
        }
    }
}

fn scan_ram(report: &mut ScanReport) {
    let mut total = 0i64;
    if let Some(sys) = cim("SELECT TotalPhysicalMemory FROM Win32_ComputerSystem").first() {
        total = jlong(sys, "TotalPhysicalMemory");
    }
    let sticks = cim("SELECT Capacity, Speed, ConfiguredClockSpeed, DeviceLocator, SMBIOSMemoryType, PartNumber FROM Win32_PhysicalMemory");
    let mut layout = Vec::new();
    let mut readings = Vec::new();
    for stick in &sticks {
        let capacity = jlong(stick, "Capacity");
        readings.push(RamStickInfo {
            configured_mts: jint(stick, "ConfiguredClockSpeed"),
            rated_mts: jint(stick, "Speed"),
            smbios_memory_type: jint(stick, "SMBIOSMemoryType"),
            part_number: jstr(stick, "PartNumber").unwrap_or_default(),
        });
        let locator = jstr(stick, "DeviceLocator").unwrap_or_else(|| "DIMM".into());
        layout.push(format!("{locator} {:.1} GB", capacity as f64 / (1024.0 * 1024.0 * 1024.0)));
    }
    let summary = memory::summarize(&readings);
    report.hardware.total_ram_gb = if total > 0 {
        total as f64 / (1024.0 * 1024.0 * 1024.0)
    } else {
        sticks.iter().map(|s| jlong(s, "Capacity")).sum::<i64>() as f64 / (1024.0 * 1024.0 * 1024.0)
    };
    report.hardware.ram_stick_count = sticks.len() as i32;
    report.hardware.ram_layout = if layout.is_empty() { "Unknown".into() } else { layout.join(", ") };
    report.hardware.ram_configured_mhz = summary.configured_mts;
    report.hardware.ram_configured_mts = summary.configured_mts;
    report.hardware.ram_clock_mhz = memory::clock_mhz(summary.configured_mts);
    report.hardware.ram_rated_mts = summary.rated_mts;
    report.hardware.ram_type = summary.ram_type;
    report.hardware.xmp_state = summary.xmp.as_str().into();
    report.hardware.xmp_likely_off = summary.xmp == memory::XmpState::Off;
    report.hardware.ram_speed_display = summary.display;
}

fn scan_gpu(report: &mut ScanReport) {
    for gpu in cim("SELECT Name, AdapterRAM, DriverVersion, DriverDate FROM Win32_VideoController") {
        let name = jstr(&gpu, "Name").unwrap_or_default();
        if name.to_ascii_lowercase().contains("microsoft basic") {
            continue;
        }
        let integrated = looks_integrated(&name);
        if integrated {
            report.hardware.has_integrated_gpu = true;
        } else {
            report.hardware.has_discrete_gpu = true;
        }
        if report.hardware.gpu_name == "Unknown GPU" || !integrated {
            report.hardware.gpu_name = name.clone();
        }
        let ram = jlong(&gpu, "AdapterRAM");
        if ram > 0 && report.hardware.gpu_vram_gb < 0.5 {
            report.hardware.gpu_vram_mib = ((ram as f64) / (1024.0 * 1024.0)).round() as i32;
            report.hardware.gpu_vram_gb = rules::round_vram_gb(ram as f64 / (1024.0 * 1024.0 * 1024.0));
        }
        report.hardware.gpu_driver_version = jstr(&gpu, "DriverVersion").unwrap_or_else(|| "Unknown".into());
        report.hardware.gpu_vendor = if name.to_ascii_lowercase().contains("nvidia") {
            "NVIDIA".into()
        } else if name.to_ascii_lowercase().contains("amd") || name.to_ascii_lowercase().contains("radeon") {
            "AMD".into()
        } else if name.to_ascii_lowercase().contains("intel") {
            "Intel".into()
        } else {
            "Unknown".into()
        };
        report.hardware.gpu_driver_display = if report.hardware.gpu_vendor == "NVIDIA" {
            rules::nvidia_friendly_driver(&report.hardware.gpu_driver_version)
        } else if report.hardware.gpu_vendor == "AMD" {
            registry::get_string("HKLM", r"SOFTWARE\AMD\CN", "ReleaseVersion")
                .or_else(|| registry::get_string("HKLM", r"SOFTWARE\AMD\CN", "RadeonSoftwareVersion"))
                .unwrap_or_else(|| report.hardware.gpu_driver_version.clone())
        } else {
            report.hardware.gpu_driver_version.clone()
        };
        if let Some(date) = jstr(&gpu, "DriverDate") {
            report.hardware.gpu_driver_date = cim_date(&date).unwrap_or_else(|| "Unknown".into());
            let today = now_utc();
            report.hardware.gpu_driver_looks_old = rules::driver_looks_old(Some(&report.hardware.gpu_driver_date), &today);
        }
        if !integrated {
            break;
        }
    }
    detect_rebar(report);
}

fn looks_integrated(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.contains("intel") && (n.contains("uhd") || n.contains("iris") || n.contains("hd graphics"))
        || n.contains("radeon graphics") && !n.contains("rx ")
}

fn detect_rebar(report: &mut ScanReport) {
    let smi = run("nvidia-smi", "-q", 8000);
    if !smi.trim().is_empty() {
        let lower = smi.to_ascii_lowercase();
        if let Some(idx) = lower.find("resizable bar") {
            let slice = &smi[idx..];
            if slice.to_ascii_lowercase().contains("yes") || slice.to_ascii_lowercase().contains("enabled") {
                report.hardware.resizable_bar_status = "Enabled".into();
                report.hardware.resizable_bar_disabled = false;
                return;
            }
            if slice.to_ascii_lowercase().contains("no") || slice.to_ascii_lowercase().contains("disabled") {
                report.hardware.resizable_bar_status = "Disabled".into();
                report.hardware.resizable_bar_disabled = true;
                return;
            }
        }
        if let Some(bar1) = rules::parse_bar1_total_mib(&smi) {
            if let Some(enabled) = rules::classify_rebar_from_bar1_mib(bar1, report.hardware.gpu_vram_mib as f64) {
                report.hardware.resizable_bar_status = if enabled { "Enabled".into() } else { "Disabled".into() };
                report.hardware.resizable_bar_disabled = !enabled;
            }
        }
    }
}

fn scan_monitors(report: &mut ScanReport) {
    let output = powershell(
        "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Screen]::AllScreens | ForEach-Object { $_.DeviceName + '|' + $_.Primary + '|' + $_.Bounds.Width + '|' + $_.Bounds.Height }",
        8000,
    );
    for line in output.lines() {
        let parts: Vec<&str> = line.trim().split('|').collect();
        if parts.len() < 4 {
            continue;
        }
        let device = parts[0].to_string();
        let current = current_hz(&device);
        let max = max_hz(&device, current);
        report.hardware.monitors.push(MonitorInfo {
            name: device.clone(),
            device_name: device,
            is_primary: parts[1].eq_ignore_ascii_case("True"),
            width: parts[2].parse().unwrap_or(0),
            height: parts[3].parse().unwrap_or(0),
            current_hz: current,
            max_hz: max,
            connected_to_integrated_gpu: report.hardware.has_integrated_gpu && report.hardware.has_discrete_gpu && report.hardware.monitors.is_empty(),
            ..MonitorInfo::default()
        });
    }
}

fn current_hz(device: &str) -> i32 {
    let script = format!(
        "$m = Get-CimInstance -Namespace root\\wmi -ClassName WmiMonitorListedSupportedSourceModes -ErrorAction SilentlyContinue; 0"
    );
    let _ = script;
    let out = run("powershell.exe", &format!("-NoProfile -Command \"(Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer').dummy\""), 2000);
    let _ = out;
    let freq = powershell(
        &format!("$sig = @'\nusing System; using System.Runtime.InteropServices; public class D {{ [DllImport(\"user32.dll\")] public static extern bool EnumDisplaySettings(string d, int m, ref DEVMODE dm); [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Ansi)] public struct DEVMODE {{ [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string dmDeviceName; public short dmSpecVersion; public short dmDriverVersion; public short dmSize; public short dmDriverExtra; public int dmFields; public int dmPositionX; public int dmPositionY; public int dmDisplayOrientation; public int dmDisplayFixedOutput; public short dmColor; public short dmDuplex; public short dmYResolution; public short dmTTOption; public short dmCollate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string dmFormName; public short dmLogPixels; public int dmBitsPerPel; public int dmPelsWidth; public int dmPelsHeight; public int dmDisplayFlags; public int dmDisplayFrequency; }} }}\n'@; Add-Type $sig; $dm = New-Object D+DEVMODE; $dm.dmSize = [Runtime.InteropServices.Marshal]::SizeOf($dm); [void][D]::EnumDisplaySettings('{device}', -1, [ref]$dm); $dm.dmDisplayFrequency"),
        8000,
    );
    freq.trim().parse().unwrap_or(0)
}

fn max_hz(device: &str, current: i32) -> i32 {
    let freq = powershell(
        &format!("$sig = @'\nusing System; using System.Runtime.InteropServices; public class E {{ [DllImport(\"user32.dll\")] public static extern bool EnumDisplaySettings(string d, int m, ref DEVMODE dm); [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Ansi)] public struct DEVMODE {{ [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string dmDeviceName; public short dmSpecVersion; public short dmDriverVersion; public short dmSize; public short dmDriverExtra; public int dmFields; public int dmPositionX; public int dmPositionY; public int dmDisplayOrientation; public int dmDisplayFixedOutput; public short dmColor; public short dmDuplex; public short dmYResolution; public short dmTTOption; public short dmCollate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string dmFormName; public short dmLogPixels; public int dmBitsPerPel; public int dmPelsWidth; public int dmPelsHeight; public int dmDisplayFlags; public int dmDisplayFrequency; }} }}\n'@; Add-Type $sig; $max=0; $i=0; $dm = New-Object E+DEVMODE; $dm.dmSize = [Runtime.InteropServices.Marshal]::SizeOf($dm); while([E]::EnumDisplaySettings('{device}', $i, [ref]$dm)) {{ if($dm.dmDisplayFrequency -gt $max) {{ $max = $dm.dmDisplayFrequency }}; $i++ }}; $max"),
        10000,
    );
    let parsed = freq.trim().parse().unwrap_or(current);
    parsed.max(current)
}

fn scan_drives(report: &mut ScanReport) {
    let output = powershell(
        "Get-CimInstance Win32_LogicalDisk -Filter \"DriveType=3\" | ForEach-Object { $_.DeviceID + '|' + $_.VolumeName + '|' + $_.Size + '|' + $_.FreeSpace }",
        8000,
    );
    let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    for line in output.lines() {
        let parts: Vec<&str> = line.trim().split('|').collect();
        if parts.len() < 4 {
            continue;
        }
        let total = parts[2].parse::<f64>().unwrap_or(0.0);
        let free = parts[3].parse::<f64>().unwrap_or(0.0);
        let percent = if total <= 0.0 { 0.0 } else { free * 100.0 / total };
        report.hardware.drives.push(DriveInfoSnapshot {
            letter: parts[0].into(),
            label: if parts[1].trim().is_empty() { "Local Disk".into() } else { parts[1].into() },
            kind: "Fixed".into(),
            total_gb: total / (1024.0 * 1024.0 * 1024.0),
            free_gb: free / (1024.0 * 1024.0 * 1024.0),
            free_percent: percent,
            is_system_drive: parts[0].eq_ignore_ascii_case(&system),
            media_type: "Unknown".into(),
            ..DriveInfoSnapshot::default()
        });
    }
}

fn folder_size(path: &Path) -> i64 {
    fn walk(path: &Path, total: &mut i64) {
        let Ok(entries) = fs::read_dir(path) else { return };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, total);
            } else if let Ok(meta) = entry.metadata() {
                *total += meta.len() as i64;
            }
        }
    }
    let mut total = 0;
    if path.exists() {
        walk(path, &mut total);
    }
    total
}

fn scan_caches(report: &mut ScanReport) {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    report.hardware.caches.nvidia_dx_cache_bytes = folder_size(&PathBuf::from(&local).join("NVIDIA").join("DXCache"))
        + folder_size(&PathBuf::from(&local).join("NVIDIA").join("GLCache"));
    report.hardware.caches.amd_dx_cache_bytes = folder_size(&PathBuf::from(&local).join("AMD").join("DxCache"))
        + folder_size(&PathBuf::from(&local).join("AMD").join("DxcCache"));
    report.hardware.caches.d3d_cache_bytes = folder_size(&PathBuf::from(&local).join("D3DSCache"));
    report.hardware.caches.user_temp_bytes = folder_size(&std::env::temp_dir());
    report.hardware.caches.windows_temp_bytes = folder_size(Path::new(r"C:\Windows\Temp"));
}

fn scan_windows(report: &mut ScanReport) {
    let game_mode = registry::get_dword("HKCU", r"Software\Microsoft\GameBar", "AutoGameModeEnabled")
        .or_else(|| registry::get_dword("HKCU", r"Software\Microsoft\GameBar", "AllowAutoGameMode"));
    report.windows.game_mode_enabled = Some(game_mode.map(|v| v != 0).unwrap_or(true));
    report.windows.hags_enabled = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode").map(|v| v == 2);
    let dvr = registry::get_dword("HKCU", r"System\GameConfigStore", "GameDVR_Enabled").unwrap_or(0);
    let capture = registry::get_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled").unwrap_or(0);
    report.windows.game_dvr_enabled = dvr != 0 || capture != 0;
    report.windows.game_bar_capture_enabled = capture != 0;
    let mouse_speed = registry::get_string("HKCU", r"Control Panel\Mouse", "MouseSpeed");
    report.windows.mouse_acceleration_enabled = mouse_speed.as_deref() != Some("0");
    let visual = registry::get_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", "VisualFXSetting");
    report.windows.visual_effects_performance = visual.map(|v| v == 2);
    report.windows.mpo_disabled = registry::get_dword("HKLM", r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode").map(|v| v == 5);
    report.windows.timer_requests_enabled = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel", "GlobalTimerResolutionRequests").map(|v| v == 1);
    report.windows.fullscreen_optimizations_on = Some(true);
    read_defender(report);
}

fn read_defender(report: &mut ScanReport) {
    let output = powershell(
        "try { (Get-Item 'HKLM:\\SOFTWARE\\Microsoft\\Windows Defender\\Exclusions\\Paths').GetValueNames() | ConvertTo-Json -Compress } catch { 'UNREADABLE' }",
        8000,
    );
    if output.contains("UNREADABLE") || output.trim().is_empty() {
        report.windows.defender_exclusions_readable = false;
        return;
    }
    report.windows.defender_exclusions_readable = true;
    report.windows.defender_exclusions = parse_json_list(&output)
        .into_iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string()))
        .collect();
}

fn scan_game_libraries(report: &mut ScanReport) {
    let mut found = Vec::new();
    let steam = registry::get_string("HKCU", r"Software\Valve\Steam", "SteamPath").unwrap_or_else(|| r"C:\Program Files (x86)\Steam".into());
    add_if_exists(&mut found, "Steam", &PathBuf::from(steam.replace('/', "\\")).join("steamapps"));
    for path in [
        r"C:\Program Files\Epic Games",
        r"C:\Program Files (x86)\Epic Games",
        r"C:\Riot Games",
        r"C:\Program Files\EA Games",
        r"C:\XboxGames",
        r"C:\Program Files (x86)\Origin Games",
        r"C:\Program Files\Electronic Arts",
    ] {
        add_if_exists(&mut found, vendor_for(path), Path::new(path));
    }
    for lib in &mut found {
        lib.excluded_from_defender = report.windows.defender_exclusions.iter().any(|ex| paths_overlap(ex, &lib.path));
    }
    report.game_libraries = found;
}

fn vendor_for(path: &str) -> &'static str {
    let p = path.to_ascii_lowercase();
    if p.contains("epic") { "Epic Games" } else if p.contains("riot") { "Riot Games" } else if p.contains("ea") { "EA" } else if p.contains("xbox") { "Xbox" } else { "Games" }
}

fn add_if_exists(found: &mut Vec<GameLibrary>, vendor: &str, path: &Path) {
    if path.exists() {
        found.push(GameLibrary { vendor: vendor.into(), path: path.to_string_lossy().into(), excluded_from_defender: false });
    }
}

fn paths_overlap(a: &str, b: &str) -> bool {
    let a = a.to_ascii_lowercase();
    let b = b.to_ascii_lowercase();
    a.contains(&b) || b.contains(&a)
}

fn scan_drive_media(report: &mut ScanReport) {
    let output = powershell(
        "Get-PhysicalDisk | ForEach-Object { $_.DeviceId.ToString() + '|' + $_.MediaType + '|' + $_.BusType }",
        8000,
    );
    let mut kinds = Vec::new();
    for line in output.lines() {
        let parts: Vec<&str> = line.trim().split('|').collect();
        if parts.len() < 3 { continue; }
        let label = if parts[2].eq_ignore_ascii_case("NVMe") { "NVMe" } else if parts[1].eq_ignore_ascii_case("SSD") { "SSD" } else if parts[1].eq_ignore_ascii_case("HDD") { "HDD" } else { "Unknown" };
        kinds.push(label.to_string());
    }
    if let Some(kind) = kinds.first() {
        for drive in &mut report.hardware.drives {
            if drive.media_type == "Unknown" {
                drive.media_type = kind.clone();
            }
        }
    }
}

fn scan_games(report: &mut ScanReport) {
    let mut found = std::collections::BTreeMap::new();
    for lib in &report.game_libraries {
        if let Ok(entries) = fs::read_dir(&lib.path) {
            for entry in entries.flatten() {
                try_add_game(&mut found, &entry.file_name().to_string_lossy(), &lib.path, report);
            }
        }
        if lib.vendor == "Steam" {
            if let Ok(entries) = fs::read_dir(&lib.path) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("appmanifest_") {
                        if let Ok(text) = fs::read_to_string(entry.path()) {
                            if let Some(game_name) = text.split("\"name\"").nth(1) {
                                try_add_game(&mut found, game_name, &lib.path, report);
                                if let Some(info) = catalog::match_game(game_name) {
                                    if let Some(game) = found.get_mut(info.id) {
                                        if game.exe_path.is_empty() {
                                            game.exe_path = find_game_exe(&lib.path, &text, info.id);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    report.detected_games = found.into_values().collect();
    report.game_tips = report.detected_games.iter().filter_map(|game| {
        catalog::match_game(&game.name).map(|info| GameTip {
            game_id: info.id.into(),
            game_name: info.name.into(),
            tips: info.tips.iter().map(|t| t.to_string()).collect(),
            settings: info.settings.iter().map(|t| t.to_string()).collect(),
        })
    }).collect();
}

fn try_add_game(found: &mut std::collections::BTreeMap<String, DetectedGame>, text: &str, path: &str, report: &ScanReport) {
    let Some(info) = catalog::match_game(text) else { return };
    if found.contains_key(info.id) { return; }
    let drive = path.get(0..2).unwrap_or("C:").to_uppercase();
    let media = report.hardware.drives.iter().find(|d| d.letter.eq_ignore_ascii_case(&drive)).map(|d| d.media_type.clone()).unwrap_or_else(|| "Unknown".into());
    found.insert(info.id.into(), DetectedGame {
        id: info.id.into(),
        name: info.name.into(),
        drive_letter: drive,
        media_type: media.clone(),
        on_hdd: media.eq_ignore_ascii_case("HDD"),
        exe_path: find_exe_near(path, info.id),
    });
}

fn find_game_exe(steamapps: &str, manifest: &str, game_id: &str) -> String {
    let install = manifest.split("\"installdir\"").nth(1).and_then(|rest| {
        let start = rest.find('"')? + 1;
        let end = rest[start..].find('"')?;
        Some(rest[start..start + end].to_string())
    });
    if let Some(dir) = install {
        let folder = PathBuf::from(steamapps).join("common").join(dir);
        let found = find_exe_near(&folder.to_string_lossy(), game_id);
        if !found.is_empty() {
            return found;
        }
    }
    String::new()
}

fn find_exe_near(path: &str, game_id: &str) -> String {
    let hints: &[&str] = match game_id {
        "valorant" => &["VALORANT-Win64-Shipping.exe", "VALORANT.exe"],
        "fortnite" => &["FortniteClient-Win64-Shipping.exe"],
        "cs2" => &["cs2.exe"],
        "apex" => &["r5apex.exe"],
        "overwatch" => &["Overwatch.exe"],
        "battlefield" => &["bf2042.exe", "BF2042.exe"],
        "cod" => &["cod.exe", "ModernWarfare.exe"],
        _ => &[],
    };
    let root = Path::new(path);
    if !root.exists() {
        return String::new();
    }
    let mut stack = vec![root.to_path_buf()];
    let mut depth_guard = 0;
    while let Some(dir) = stack.pop() {
        depth_guard += 1;
        if depth_guard > 80 {
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if hints.iter().any(|hint| name.eq_ignore_ascii_case(hint)) {
                return p.to_string_lossy().into();
            }
        }
    }
    String::new()
}

fn scan_pcie(report: &mut ScanReport) {
    let output = run("nvidia-smi", "--query-gpu=pcie.link.gen.current,pcie.link.gen.max,pcie.link.width.current,pcie.link.width.max --format=csv,noheader,nounits", 8000);
    let parts: Vec<&str> = output.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if parts.len() >= 4 {
        report.pcie.current_generation = parts[0].parse().ok();
        report.pcie.max_generation = parts[1].parse().ok();
        report.pcie.current_width = parts[2].parse().ok();
        report.pcie.max_width = parts[3].parse().ok();
        if let (Some(w), Some(max)) = (report.pcie.current_width, report.pcie.max_width) {
            report.pcie.below_max_link = w > 0 && max > 0 && w < max;
        }
    }
}

fn scan_thermals(report: &mut ScanReport) {
    let gpu = run("nvidia-smi", "--query-gpu=temperature.gpu --format=csv,noheader,nounits", 6000);
    if let Ok(temp) = gpu.lines().next().unwrap_or("").trim().parse::<f64>() {
        if (10.0..=110.0).contains(&temp) {
            report.thermals.gpu_celsius = Some(temp);
            report.thermals.gpu_source = "nvidia-smi".into();
        }
    }
    for zone in parse_json_list(&powershell("Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature | ConvertTo-Json -Compress", 8000)) {
        let raw = jint(&zone, "CurrentTemperature");
        if raw <= 0 { continue; }
        let celsius = raw as f64 / 10.0 - 273.15;
        if (10.0..=115.0).contains(&celsius) {
            report.thermals.cpu_celsius = Some((celsius * 10.0).round() / 10.0);
            report.thermals.cpu_source = "ACPI thermal zone".into();
            break;
        }
    }
}

fn scan_network(report: &mut ScanReport) {
    for adapter in cim("SELECT Name, AdapterType, Speed, NetConnectionID, NetEnabled FROM Win32_NetworkAdapter WHERE NetEnabled=True") {
        let name = jstr(&adapter, "NetConnectionID").or_else(|| jstr(&adapter, "Name")).unwrap_or_else(|| "Adapter".into());
        let adapter_name = jstr(&adapter, "Name").unwrap_or_else(|| name.clone());
        let ty = jstr(&adapter, "AdapterType").unwrap_or_default();
        let speed = jlong(&adapter, "Speed");
        if adapter_name.to_ascii_lowercase().contains("realtek gaming 2.5gbe") || name.to_ascii_lowercase().contains("realtek gaming 2.5gbe") {
            report.network.realtek_gaming25_gb_e = true;
        }
        let wireless = ty.to_ascii_lowercase().contains("wireless") || name.to_ascii_lowercase().contains("wi-fi") || name.to_ascii_lowercase().contains("wireless");
        report.network.adapter_name = name;
        report.network.adapter_type = if wireless { "Wi-Fi".into() } else { "Ethernet".into() };
        report.network.link_speed = if speed > 0 { format!("{:.0} Mbps", speed as f64 / 1_000_000.0) } else { "Unknown".into() };
        if !wireless { break; }
    }
    let dns = powershell("(Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object { $_.ServerAddresses } | Select-Object -First 1 -ExpandProperty ServerAddresses) -join ','", 8000);
    report.network.dns_servers = dns.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    report.network.dns_label = classify_dns(&report.network.dns_servers);
    report.network.dns_looks_bad = report.network.dns_servers.is_empty();
    let eee = powershell("Get-NetAdapterAdvancedProperty | Where-Object { $_.DisplayName -match 'Energy|Green|EEE' } | Select-Object Name, DisplayValue | ConvertTo-Csv -NoTypeInformation", 10000);
    for line in eee.lines().skip(1) {
        if line.to_ascii_lowercase().contains("enabled") || line.to_ascii_lowercase().contains("on") {
            report.network.energy_efficient_ethernet_enabled = true;
            report.network.energy_efficient_ethernet_adapter = line.split(',').next().unwrap_or("").trim_matches('"').to_string();
            break;
        }
    }
}

fn classify_dns(servers: &[String]) -> String {
    if servers.is_empty() { return "Unknown".into(); }
    if servers.iter().any(|s| s == "1.1.1.1" || s == "1.0.0.1") { return "Cloudflare".into(); }
    if servers.iter().any(|s| s == "8.8.8.8" || s == "8.8.4.4") { return "Google".into(); }
    if servers.iter().any(|s| s == "9.9.9.9" || s == "149.112.112.112") { return "Quad9".into(); }
    "ISP or custom".into()
}

fn scan_overlays(report: &mut ScanReport) {
    let output = run("tasklist", "/FO CSV /NH", 8000);
    let mut seen = std::collections::HashSet::new();
    for line in output.lines() {
        let name = line.split(',').next().unwrap_or("").trim_matches('"');
        let process = name.trim_end_matches(".exe");
        if let Some((display, note, safe)) = catalog::overlay_match(process) {
            if seen.insert(display.to_string()) {
                let can_close = catalog::can_close_overlay(process, false);
                report.overlays.push(OverlayProcess {
                    name: display.into(),
                    process_name: process.into(),
                    note: note.into(),
                    safe_to_close: safe,
                    can_close,
                    guide_only: !can_close,
                    kept: false,
                });
            }
        }
    }
}

fn scan_uptime(report: &mut ScanReport) {
    let ms = powershell("[Environment]::TickCount64", 4000);
    let hours = ms.trim().parse::<f64>().unwrap_or(0.0) / 3_600_000.0;
    report.uptime.hours = (hours * 10.0).round() / 10.0;
    report.uptime.needs_restart = report.uptime.hours >= 72.0;
}

fn scan_vrr(report: &mut ScanReport) {
    let value = registry::get_string("HKCU", r"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings");
    report.windows.vrr_enabled = value.map(|v| v.to_ascii_lowercase().contains("vrroptimizeenable=1"));
}

fn scan_display_stability(report: &mut ScanReport) {
    let output = powershell(
        "Get-WinEvent -FilterHashtable @{LogName='System'; StartTime=(Get-Date).AddDays(-14)} -ErrorAction SilentlyContinue | Where-Object { $_.Id -in 4101,41,13,14,153 } | Select-Object -First 40 ProviderName, Id, TimeCreated, Message | ConvertTo-Json -Compress",
        15000,
    );
    if output.trim().is_empty() {
        report.display_stability.readable = true;
        return;
    }
    report.display_stability.readable = true;
    for event in parse_json_list(&output) {
        let provider = jstr(&event, "ProviderName").unwrap_or_default();
        let id = jint(&event, "Id");
        let time = jstr(&event, "TimeCreated").unwrap_or_default();
        let mut hang = false;
        if id == 4101 {
            report.display_stability.tdr_count += 1;
            hang = true;
        } else if provider.to_ascii_lowercase().contains("nvlddmkm") && matches!(id, 13 | 14 | 153) {
            report.display_stability.nvidia_driver_error_count += 1;
            hang = true;
        } else if provider.to_ascii_lowercase().contains("amdkmdag") && matches!(id, 13 | 14 | 153) {
            report.display_stability.amd_driver_error_count += 1;
            hang = true;
        } else if provider.to_ascii_lowercase().contains("kernel-power") && id == 41 {
            report.display_stability.kernel_power_count += 1;
            report.display_stability.most_recent_kernel_power_utc = Some(time.clone());
        }
        if hang {
            report.display_stability.most_recent_hang_utc = Some(time.clone());
        }
        if (hang || (provider.to_ascii_lowercase().contains("kernel-power") && id == 41)) && report.display_stability.recent_events.len() < 6 {
            let mut excerpt = jstr(&event, "Message").unwrap_or_default();
            if excerpt.len() > 180 { excerpt.truncate(180); }
            report.display_stability.recent_events.push(StabilityEvent {
                source: provider.clone(),
                event_id: id,
                time_utc: time,
                excerpt,
                kernel_power: provider.to_ascii_lowercase().contains("kernel-power") && id == 41,
            });
        }
    }
    report.display_stability.most_recent_utc = report.display_stability.most_recent_hang_utc.clone().or(report.display_stability.most_recent_kernel_power_utc.clone());
}

fn scan_tune(report: &mut ScanReport) {
    report.tune.memory_integrity_enabled = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled").map(|v| v != 0);
    report.tune.vbs_enabled = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\DeviceGuard", "EnableVirtualizationBasedSecurity").map(|v| v != 0);
    let aspm = run("powercfg", "/query SCHEME_CURRENT SUB_PCIEXPRESS ASPM", 8000);
    report.tune.pcie_aspm_enabled = aspm.contains("Current AC Power Setting Index: 0x00000001") || aspm.contains("Current AC Power Setting Index: 0x00000002");
    report.tune.d3d_cache_bytes = report.hardware.caches.d3d_cache_bytes;
    let nic = powershell("(Get-NetAdapter | Where-Object Status -eq 'Up' | Select-Object -First 1 -ExpandProperty Name)", 8000);
    report.tune.nic_adapter_name = nic.trim().to_string();
    if !report.tune.nic_adapter_name.is_empty() {
        let props = powershell(&format!("Get-NetAdapterAdvancedProperty -Name '{}' | Select-Object DisplayName, DisplayValue | ConvertTo-Csv -NoTypeInformation", report.tune.nic_adapter_name.replace('\'', "''")), 8000);
        for line in props.lines() {
            if line.to_ascii_lowercase().contains("interrupt moderation") && line.to_ascii_lowercase().contains("enabled") {
                report.tune.nic_interrupt_moderation_enabled = true;
            }
            if line.to_ascii_lowercase().contains("flow control") && !line.to_ascii_lowercase().contains("disabled") && (line.to_ascii_lowercase().contains("rx") || line.to_ascii_lowercase().contains("tx") || line.to_ascii_lowercase().contains("enabled")) {
                report.tune.nic_flow_control_enabled = true;
            }
        }
    }
}

fn scan_gpu_settings(report: &mut ScanReport) {
    report.gpu_settings.vendor = report.hardware.gpu_vendor.clone();
    if report.hardware.gpu_vendor == "NVIDIA" {
        let powermizer = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000", "PowerMizerEnable");
        report.gpu_settings.power_management_max = powermizer.map(|v| v == 0);
        let latency = registry::get_dword("HKCU", r"Software\NVIDIA Corporation\Global\NVTweak", "Gestalt");
        report.gpu_settings.low_latency_on = latency.map(|_| true).or(Some(false));
        let shader = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Global\NVTweak", "ShaderCacheSize");
        report.gpu_settings.shader_cache_unlimited = shader.map(|v| v == 0xFFFFFFFF || v >= 10240).or(Some(false));
        report.gpu_settings.gsync_or_freesync_hint = "Turn on G-SYNC in the NVIDIA app if the monitor supports it.".into();
    } else if report.hardware.gpu_vendor == "AMD" {
        report.gpu_settings.amd_anti_lag_on = registry::get_dword("HKCU", r"Software\AMD\DVR", "AntiLag").map(|v| v != 0).or(Some(false));
        report.gpu_settings.gsync_or_freesync_hint = "Turn on FreeSync in AMD Software if the monitor supports it.".into();
    }
}

pub fn search_snapshot() -> WindowsSearchSnapshot {
    let build = registry::get_string("HKLM", r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber")
        .and_then(|s| s.parse().ok())
        .unwrap_or(22000);
    let family = search_plan::family_from_build(build);
    let mut snap = WindowsSearchSnapshot { build, family, ..Default::default() };
    snap.service_start = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Services\WSearch", "Start").map(|v| v as i32);
    let state = powershell("(Get-Service WSearch -ErrorAction SilentlyContinue).Status", 6000);
    if !state.trim().is_empty() {
        snap.service_running = Some(state.trim().eq_ignore_ascii_case("Running"));
    }
    let proc_name = search_plan::search_process_name(family);
    let tasks = run("tasklist", "/FO CSV /NH", 6000);
    snap.search_process_running = Some(tasks.to_ascii_lowercase().contains(&proc_name.to_ascii_lowercase()));
    snap.search_process_responding = snap.search_process_running;
    let packages = powershell("Get-AppxPackage | Select-Object -ExpandProperty Name", 12000);
    snap.package_installed = Some(packages.contains(search_plan::search_package_name(family)));
    snap.start_menu_package_installed = Some(packages.contains("Microsoft.Windows.StartMenuExperienceHost") || packages.contains("Microsoft.Windows.ShellExperienceHost") || family == search_plan::WindowsFamily::Windows10);
    if search_plan::uses_bing_panel_fix(family) {
        snap.bing_search_enabled = registry::get_dword("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled").map(|v| v as i32);
    }
    snap
}

fn scan_secure_boot(report: &mut ScanReport) {
    if let Some(value) = registry::get_dword("HKLM", r"SYSTEM\CurrentControlSet\Control\SecureBoot\State", "UEFISecureBootEnabled") {
        report.hardware.secure_boot_enabled = Some(value == 1);
        return;
    }
    let output = powershell("try { if (Confirm-SecureBootUEFI) { 'on' } else { 'off' } } catch { 'unknown' }", 8000);
    let text = output.trim().to_ascii_lowercase();
    report.hardware.secure_boot_enabled = if text.contains("on") {
        Some(true)
    } else if text.contains("off") {
        Some(false)
    } else {
        None
    };
}

fn load_overlay_keep() -> Vec<String> {
    let path = crate::win::local_root().join("overlay-keep.json");
    fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_overlay_keep(names: &[String]) {
    let _ = fs::create_dir_all(crate::win::local_root());
    let _ = fs::write(crate::win::local_root().join("overlay-keep.json"), serde_json::to_string(names).unwrap_or_else(|_| "[]".into()));
}
