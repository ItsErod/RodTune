use crate::bios;
use crate::catalog;
use crate::crash;
use crate::memory;
use crate::models::*;
use crate::rules;
use crate::score;
use crate::search_plan::{self, WindowsSearchSnapshot};

pub fn apply(report: &mut ScanReport, search: Option<&WindowsSearchSnapshot>, audit_input: &AuditInput) {
    report.findings.clear();
    report.guides.clear();
    analyze_power(report);
    analyze_ram(report);
    analyze_gpu(report);
    analyze_gpu_settings(report);
    analyze_monitors(report);
    analyze_storage(report);
    analyze_caches(report);
    analyze_windows(report);
    analyze_startup(report);
    analyze_defender(report);
    analyze_pcie_and_cable(report);
    analyze_thermals(report);
    analyze_network(report);
    analyze_games(report);
    analyze_overlays(report);
    analyze_uptime(report);
    analyze_display_stability(report);
    analyze_tune(report);
    add_hardware_guides(report);
    apply_kept_and_faded(report);
    if let Some(snap) = search {
        add_search_finding(report, snap);
    }
    report.audit = build_audit(report, search, audit_input);
    for finding in &mut report.findings {
        decorate(finding);
    }
    for finding in &mut report.audit.problems {
        decorate(finding);
    }
    report.health_score = score::score(&report.findings);
    report.health_grade = score::grade(report.health_score).to_string();
}

#[derive(Debug, Clone, Default)]
pub struct AuditInput {
    pub start_menu_ok: Option<bool>,
    pub taskbar_ok: Option<bool>,
    pub adapter_disabled: bool,
    pub dns_looks_bad: bool,
    pub smart_warning: bool,
    pub smart_detail: String,
    pub vc_redist_ok: Option<bool>,
    pub directx_ok: Option<bool>,
    pub dotnet_ok: Option<bool>,
    pub pending_reboot: bool,
    pub audio_ok: Option<bool>,
    pub time_sync_ok: Option<bool>,
    pub system_files_hint: Option<bool>,
}

fn finding(id: &str, title: &str, detail: &str, severity: FindingSeverity, fix: FixKind, category: &str) -> Finding {
    Finding {
        id: id.into(),
        title: title.into(),
        detail: detail.into(),
        severity,
        fix,
        category: category.into(),
        section: if category == "Audit" { "audit".into() } else { "fps".into() },
        ..Finding::default()
    }
}

fn good(id: &str, title: &str, detail: &str, category: &str) -> Finding {
    finding(id, title, detail, FindingSeverity::Good, FixKind::None, category)
}

fn analyze_power(report: &mut ScanReport) {
    let hw = &report.hardware;
    if rules::is_power_plan_weak_for_desktop(&hw.power_plan_name, &hw.power_plan_guid, hw.is_desktop) {
        let mut f = finding(
            "power-plan",
            "Power plan is holding the CPU back",
            &format!("This desktop is on {}. Balanced and Power Saver can hold clocks down and hurt 1% lows. High Performance keeps the CPU ready.", hw.power_plan_name),
            FindingSeverity::ActionNeeded,
            FixKind::EnableHighPerformancePowerPlan,
            "CPU",
        );
        f.fps_impact = "High".into();
        f.recommended = true;
        f.plain_title = "Give your games full power".into();
        f.plain_summary = "Windows is on a balanced power plan, which can hold the PC back.".into();
        report.findings.push(f);
    } else {
        report.findings.push(good("power-plan-ok", "Power plan", &format!("Current plan: {}.", hw.power_plan_name), "CPU"));
    }
}

fn analyze_ram(report: &mut ScanReport) {
    let hw = &mut report.hardware;
    if hw.ram_configured_mts <= 0 {
        hw.ram_configured_mts = hw.ram_configured_mhz;
    }
    if hw.xmp_state.trim().is_empty() || hw.xmp_state == "Unknown" {
        hw.xmp_state = memory::evaluate_xmp(&hw.ram_type, hw.ram_configured_mts, hw.ram_rated_mts).as_str().into();
    }
    hw.xmp_likely_off = hw.xmp_state == "Off";
    if hw.ram_configured_mts > 0 && (hw.ram_speed_display.trim().is_empty() || hw.ram_speed_display == "unknown speed") {
        hw.ram_speed_display = memory::format_speed(hw.ram_configured_mts);
        hw.ram_clock_mhz = memory::clock_mhz(hw.ram_configured_mts);
    }
    if hw.xmp_likely_off {
        let rated = if hw.ram_rated_mts > 0 {
            format!(", below the kit rating of {} MT/s", hw.ram_rated_mts)
        } else {
            String::new()
        };
        let mut f = finding(
            "xmp",
            "RAM is running slower than the kit rating",
            &format!("{} is running at {}{}. That usually means XMP or EXPO is off in BIOS.", hw.ram_type, memory::format_speed(hw.ram_configured_mts), rated),
            FindingSeverity::Warning,
            FixKind::None,
            "RAM",
        );
        f.score_weight = 5;
        f.bios_only = true;
        f.fps_impact = "High".into();
        f.jargon_hint = "XMP or EXPO, RAM speed profile".into();
        report.findings.push(f);
    } else if hw.ram_configured_mts > 0 {
        report.findings.push(good(
            "ram-ok",
            "RAM speed",
            &format!("{:.0} GB {} at {} across {} stick(s).", hw.total_ram_gb, hw.ram_type, memory::format_speed(hw.ram_configured_mts), hw.ram_stick_count),
            "RAM",
        ));
    }
    if hw.total_ram_gb > 0.0 && hw.total_ram_gb < 16.0 {
        let mut f = finding(
            "ram-capacity",
            "System RAM is tight for modern games",
            &format!("{:.1} GB is installed. 16 GB is the practical floor, 32 GB is more comfortable.", hw.total_ram_gb),
            FindingSeverity::Warning,
            FixKind::None,
            "RAM",
        );
        f.fps_impact = "Medium".into();
        report.findings.push(f);
    }
}

fn analyze_gpu(report: &mut ScanReport) {
    let hw = &report.hardware;
    if hw.resizable_bar_disabled {
        let mut f = finding(
            "rebar",
            "Resizable BAR looks disabled",
            "Resizable BAR lets the CPU see more of GPU memory at once. Leaving it off can cost FPS.",
            FindingSeverity::Warning,
            FixKind::None,
            "GPU",
        );
        f.score_weight = 5;
        f.bios_only = true;
        f.fps_impact = "Medium".into();
        f.jargon_hint = "Resizable BAR, bigger GPU memory window".into();
        report.findings.push(f);
    } else if !hw.resizable_bar_status.eq_ignore_ascii_case("Unknown") {
        report.findings.push(good("rebar-ok", "Resizable BAR", &format!("Status: {}.", hw.resizable_bar_status), "GPU"));
    }
    match hw.secure_boot_enabled {
        Some(false) => {
            let mut f = finding(
                "secure-boot",
                "Secure Boot looks off",
                "Secure Boot is a BIOS setting. FPSTune does not change it. Some games and anti-cheat tools expect it on.",
                FindingSeverity::Info,
                FixKind::None,
                "BIOS",
            );
            f.bios_only = true;
            f.score_exempt = true;
            report.findings.push(f);
        }
        Some(true) => report.findings.push(good("secure-boot-ok", "Secure Boot", "Secure Boot is on.", "BIOS")),
        None => {}
    }
    if hw.gpu_driver_looks_old {
        let mut f = finding(
            "gpu-driver",
            "GPU driver looks old",
            &format!("Driver {} is dated {}. Game-ready drivers often fix stutter.", hw.gpu_driver_version, hw.gpu_driver_date),
            FindingSeverity::Warning,
            FixKind::None,
            "GPU",
        );
        f.fps_impact = "Medium".into();
        report.findings.push(f);
    } else {
        let driver = if hw.gpu_driver_display.is_empty() { &hw.gpu_driver_version } else { &hw.gpu_driver_display };
        report.findings.push(good(
            "gpu-ok",
            "GPU",
            &format!("{} with {:.0} GB VRAM ({} MiB), driver {}.", hw.gpu_name, hw.gpu_vram_gb, hw.gpu_vram_mib, driver),
            "GPU",
        ));
    }
}

fn analyze_gpu_settings(report: &mut ScanReport) {
    let gpu = &report.gpu_settings;
    if gpu.vendor == "NVIDIA" {
        if gpu.power_management_max == Some(false) {
            let mut f = finding(
                "nvidia-power",
                "NVIDIA power mode is not max performance",
                "Prefer Maximum Performance keeps the GPU from dropping clocks in the middle of a fight.",
                FindingSeverity::Warning,
                FixKind::EnableNvidiaMaxPerformance,
                "GPU",
            );
            f.requires_admin = true;
            f.fps_impact = "High".into();
            f.recommended = true;
            f.jargon_hint = "Power management, GPU clock mode".into();
            report.findings.push(f);
        }
        if gpu.low_latency_on == Some(false) {
            let mut f = finding(
                "nvidia-latency",
                "NVIDIA Low Latency Mode is off",
                "Low Latency Mode can cut input delay in many games.",
                FindingSeverity::Warning,
                FixKind::EnableNvidiaLowLatency,
                "GPU",
            );
            f.requires_admin = true;
            f.fps_impact = "Medium".into();
            f.recommended = true;
            f.jargon_hint = "Low Latency Mode, faster input response".into();
            report.findings.push(f);
        }
        if gpu.shader_cache_unlimited == Some(false) {
            let mut f = finding(
                "nvidia-shader",
                "NVIDIA shader cache size is limited",
                "A larger shader cache, saved game graphics data, reduces hitching after the first launch.",
                FindingSeverity::Info,
                FixKind::SetNvidiaShaderCacheUnlimited,
                "GPU",
            );
            f.requires_admin = true;
            f.fps_impact = "Low".into();
            f.jargon_hint = "Shader cache, saved game graphics data".into();
            report.findings.push(f);
        }
    }
    if gpu.vendor == "AMD" && gpu.amd_anti_lag_on == Some(false) {
        let mut f = finding(
            "amd-antilag",
            "AMD Anti-Lag looks off",
            "Anti-Lag can reduce input delay on AMD cards.",
            FindingSeverity::Info,
            FixKind::EnableAmdAntiLag,
            "GPU",
        );
        f.fps_impact = "Medium".into();
        f.jargon_hint = "Anti-Lag, faster input response".into();
        report.findings.push(f);
    }
}

fn analyze_monitors(report: &mut ScanReport) {
    for monitor in &mut report.hardware.monitors {
        monitor.stuck_below_max = rules::monitor_stuck_below_max(monitor.current_hz, monitor.max_hz);
        if monitor.stuck_below_max {
            let mut f = finding(
                &format!("monitor-{}", monitor.name),
                &format!("{}{} is not using its full refresh rate", monitor.name, if monitor.is_primary { " (primary)" } else { "" }),
                &format!("This display supports {} Hz but Windows is currently set to {} Hz.", monitor.max_hz, monitor.current_hz),
                FindingSeverity::ActionNeeded,
                FixKind::SetMonitorMaxHz,
                "Display",
            );
            f.fps_impact = "High".into();
            f.recommended = true;
            f.plain_title = format!("Use {}'s full speed", monitor.name);
            f.plain_summary = format!("{} is set to {} Hz, but it can run at {} Hz.", monitor.name, monitor.current_hz, monitor.max_hz);
            f.jargon_hint = "Refresh rate, how often the screen redraws".into();
            report.findings.push(f);
        } else if monitor.current_hz > 0 {
            report.findings.push(good(
                &format!("monitor-ok-{}", monitor.name),
                &format!("{}{}", monitor.name, if monitor.is_primary { " (primary)" } else { "" }),
                &format!("Running at {} Hz (max detected {} Hz).", monitor.current_hz, monitor.max_hz),
                "Display",
            ));
        }
    }
}

fn analyze_storage(report: &mut ScanReport) {
    for drive in &mut report.hardware.drives {
        drive.low_free_space = rules::is_low_free_space(drive.free_percent);
        if drive.low_free_space {
            let mut f = finding(
                &format!("drive-{}", drive.letter),
                &format!("Drive {} is low on free space", drive.letter),
                &format!("{:.1}% free ({:.1} GB of {:.1} GB).", drive.free_percent, drive.free_gb, drive.total_gb),
                if drive.is_system_drive { FindingSeverity::ActionNeeded } else { FindingSeverity::Warning },
                FixKind::None,
                "Storage",
            );
            f.fps_impact = "Medium".into();
            report.findings.push(f);
        }
    }
}

fn analyze_caches(report: &mut ScanReport) {
    let caches = &report.hardware.caches;
    let total = caches.total_bytes();
    if rules::cache_bloat(total) {
        let mut f = finding(
            "caches",
            "Saved game graphics files are large",
            &format!(
                "NVIDIA DXCache {}, AMD DxCache {}, DirectX cache {}, user Temp {}, Windows Temp {}.",
                rules::format_bytes(caches.nvidia_dx_cache_bytes),
                rules::format_bytes(caches.amd_dx_cache_bytes),
                rules::format_bytes(caches.d3d_cache_bytes),
                rules::format_bytes(caches.user_temp_bytes),
                rules::format_bytes(caches.windows_temp_bytes)
            ),
            FindingSeverity::Warning,
            FixKind::CleanCaches,
            "Storage",
        );
        f.requires_admin = caches.windows_temp_bytes > 0;
        f.fps_impact = "Low".into();
        f.jargon_hint = "Shader cache, saved game graphics data".into();
        report.findings.push(f);
    } else {
        let mut f = finding(
            "caches-ok",
            "Saved game graphics files are a normal size",
            &format!("Combined size is {}.", rules::format_bytes(total)),
            FindingSeverity::Good,
            if total > 0 { FixKind::CleanCaches } else { FixKind::None },
            "Storage",
        );
        f.jargon_hint = "Shader cache, saved game graphics data".into();
        report.findings.push(f);
    }
}

fn analyze_windows(report: &mut ScanReport) {
    let win = report.windows.clone();
    if win.game_mode_enabled == Some(false) {
        let mut f = finding("game-mode", "Windows Game Mode is off", "Game Mode asks Windows to favor the game over background work.", FindingSeverity::Warning, FixKind::EnableGameMode, "Windows");
        f.fps_impact = "Medium".into();
        f.recommended = true;
        report.findings.push(f);
    } else {
        report.findings.push(good("game-mode-ok", "Game Mode", "Windows Game Mode is on.", "Windows"));
    }
    if win.hags_enabled == Some(false) {
        let mut f = finding("hags", "Hardware GPU scheduling is off", "This graphics setting can lower latency on supported cards. Turning it on needs a restart.", FindingSeverity::Warning, FixKind::EnableHags, "Windows");
        f.requires_admin = true;
        f.requires_reboot = true;
        f.fps_impact = "Medium".into();
        f.jargon_hint = "HAGS, hardware GPU scheduling".into();
        report.findings.push(f);
    } else if win.hags_enabled == Some(true) {
        report.findings.push(good("hags-ok", "HAGS", "Hardware GPU scheduling is on.", "Windows"));
    }
    if win.game_dvr_enabled {
        let mut f = finding("game-dvr", "Xbox background recording is on", "Background capture uses GPU and disk in the middle of a match.", FindingSeverity::ActionNeeded, FixKind::DisableGameDvr, "Windows");
        f.fps_impact = "High".into();
        f.recommended = true;
        report.findings.push(f);
    } else {
        report.findings.push(good("game-dvr-ok", "Game DVR", "Background recording is off.", "Windows"));
    }
    if win.game_bar_capture_enabled {
        let mut f = finding("game-bar", "Xbox Game Bar capture is on", "Game Bar capture can hitch games. Turning it off does not uninstall Xbox.", FindingSeverity::Warning, FixKind::DisableGameBarCapture, "Windows");
        f.fps_impact = "Medium".into();
        f.recommended = true;
        report.findings.push(f);
    }
    if win.vrr_enabled == Some(false) {
        let mut f = finding("vrr", "Windows Variable Refresh Rate is off", "VRR can smooth frame pacing on a compatible monitor.", FindingSeverity::Info, FixKind::None, "Display");
        f.jargon_hint = "VRR, variable refresh rate".into();
        f.fps_impact = "Low".into();
        report.findings.push(f);
    } else if win.vrr_enabled == Some(true) {
        report.findings.push(good("vrr-ok", "Variable Refresh Rate", "Windows VRR optimization is on.", "Display"));
    }
    if win.mouse_acceleration_enabled {
        let mut f = finding("mouse-accel", "Mouse acceleration is on", "Windows changes aim based on how fast you move the mouse.", FindingSeverity::Warning, FixKind::DisableMouseAcceleration, "Windows");
        f.fps_impact = "Low".into();
        report.findings.push(f);
    } else {
        report.findings.push(good("mouse-ok", "Mouse acceleration", "Enhance Pointer Precision is off.", "Windows"));
    }
    if win.visual_effects_performance == Some(false) {
        let mut f = finding("visual-fx", "Windows visual effects are set for looks", "Best performance turns off extra animations that can steal a little GPU time.", FindingSeverity::Info, FixKind::SetVisualEffectsPerformance, "Windows");
        f.fps_impact = "Low".into();
        report.findings.push(f);
    }
    if win.fullscreen_optimizations_on == Some(true) {
        let mut f = finding("fso", "Fullscreen optimizations are on for detected games", "Fullscreen optimizations can add latency in some games. FPSTune can turn them off per game and undo later.", FindingSeverity::Info, FixKind::DisableFullscreenOptimizations, "Windows");
        f.fps_impact = "Low".into();
        f.jargon_hint = "Fullscreen optimizations, Windows fullscreen helper".into();
        report.findings.push(f);
    }
    if win.mpo_disabled == Some(false) && report.display_stability.driver_hang_count() > 0 {
        let mut f = finding("mpo", "Multiplane overlay may be contributing to flicker", "MPO is a Windows display feature. Turning it off can help some flicker or hitch cases. Undo restores it.", FindingSeverity::Info, FixKind::DisableMpo, "Display");
        f.requires_admin = true;
        f.fps_impact = "Low".into();
        f.jargon_hint = "MPO, multiplane overlay".into();
        report.findings.push(f);
    }
    if win.timer_requests_enabled == Some(false) {
        let mut f = finding("timer", "Windows timer requests are limited", "Allowing timer requests can help frame pacing on some PCs. This is a Windows setting, not a background hack.", FindingSeverity::Info, FixKind::EnableTimerResolutionRequests, "Windows");
        f.requires_admin = true;
        f.fps_impact = "Low".into();
        f.jargon_hint = "Timer requests, smoother frame pacing".into();
        report.findings.push(f);
    }
}

fn analyze_startup(report: &mut ScanReport) {
    for app in &mut report.startup_apps {
        app.is_protected = catalog::anti_cheat_protected(&format!("{} {} {} {}", app.display_name, app.command, app.value_name, app.publisher));
        app.locked = app.is_protected || catalog::startup_locked(&app.display_name, &app.command, &app.publisher);
        if let Some(label) = catalog::startup_offender(&app.display_name, &app.command) {
            app.display_name = label.into();
            app.is_offender = !app.locked;
        }
        app.keep_by_default = app.locked || catalog::startup_keep_by_default(&app.display_name, &app.command, &app.publisher);
    }
    let offenders: Vec<_> = report.startup_apps.iter().filter(|a| a.enabled && a.is_offender && !a.locked).collect();
    if !offenders.is_empty() {
        let names = offenders.iter().map(|o| o.display_name.clone()).collect::<Vec<_>>().join(", ");
        let mut f = finding(
            "startup",
            "Some apps start with Windows",
            &format!("{} common startup app(s) found: {names}. Choose which apps to keep.", offenders.len()),
            FindingSeverity::Warning,
            FixKind::DisableStartupApps,
            "Windows",
        );
        f.fps_impact = "Medium".into();
        f.score_exempt = true;
        report.findings.push(f);
    } else {
        let mut f = good("startup-ok", "Startup apps", "No common gaming startup launchers are enabled.", "Windows");
        f.score_exempt = true;
        report.findings.push(f);
    }
}

fn analyze_defender(report: &mut ScanReport) {
    let missing: Vec<_> = report.game_libraries.iter().filter(|lib| !lib.excluded_from_defender).cloned().collect();
    if !report.windows.defender_exclusions_readable {
        if !report.game_libraries.is_empty() {
            let mut f = finding("defender-unknown", "Game library Defender exclusions could not be fully read", "Reading or adding Windows Defender exclusions needs administrator rights.", FindingSeverity::Info, FixKind::AddDefenderExclusions, "Windows");
            f.requires_admin = true;
            report.findings.push(f);
        }
        return;
    }
    if !missing.is_empty() {
        let vendors = missing.iter().map(|m| m.vendor.clone()).collect::<Vec<_>>().join(", ");
        let mut f = finding("defender", "Game folders are not excluded from virus scans", &format!("These libraries are scanned while games load: {vendors}."), FindingSeverity::Warning, FixKind::AddDefenderExclusions, "Windows");
        f.requires_admin = true;
        f.fps_impact = "Medium".into();
        report.findings.push(f);
    } else if !report.game_libraries.is_empty() {
        report.findings.push(good("defender-ok", "Defender exclusions", "Detected game libraries are already excluded from real-time scanning.", "Windows"));
    }
}

fn analyze_pcie_and_cable(report: &mut ScanReport) {
    for monitor in report.hardware.monitors.iter().filter(|m| m.connected_to_integrated_gpu) {
        let mut f = finding(
            &format!("cable-{}", monitor.name),
            &format!("{} looks plugged into the integrated GPU", monitor.name),
            "A discrete GPU is present, but this display appears to be driven by the motherboard video ports.",
            FindingSeverity::ActionNeeded,
            FixKind::None,
            "Display",
        );
        f.fps_impact = "High".into();
        report.findings.push(f);
    }
    if report.pcie.below_max_link {
        let mut f = finding(
            "pcie",
            "GPU PCIe link is below the maximum width",
            &format!(
                "The GPU is running at x{} Gen {}, while the card supports x{} Gen {}.",
                report.pcie.current_width.unwrap_or(0),
                report.pcie.current_generation.unwrap_or(0),
                report.pcie.max_width.unwrap_or(0),
                report.pcie.max_generation.unwrap_or(0)
            ),
            FindingSeverity::Warning,
            FixKind::None,
            "GPU",
        );
        f.fps_impact = "Medium".into();
        f.jargon_hint = "PCIe, the graphics card slot link".into();
        report.findings.push(f);
    } else if report.pcie.current_width.unwrap_or(0) > 0 {
        report.findings.push(good(
            "pcie-ok",
            "PCIe link",
            &format!("GPU link is x{} Gen {}.", report.pcie.current_width.unwrap_or(0), report.pcie.current_generation.unwrap_or(0)),
            "GPU",
        ));
    }
}

fn analyze_thermals(report: &mut ScanReport) {
    if let Some(gpu) = report.thermals.gpu_celsius {
        if gpu >= 65.0 {
            let mut f = finding("gpu-temp", "GPU idle temperature looks high", &format!("GPU temperature is {gpu:.1} C."), FindingSeverity::Warning, FixKind::None, "Thermals");
            f.fps_impact = "Medium".into();
            report.findings.push(f);
        }
    }
    if let Some(cpu) = report.thermals.cpu_celsius {
        if cpu >= 75.0 {
            let mut f = finding("cpu-temp", "CPU temperature looks high", &format!("CPU temperature is {cpu:.1} C."), FindingSeverity::Warning, FixKind::None, "Thermals");
            f.fps_impact = "Medium".into();
            report.findings.push(f);
        }
    }
    if report.thermals.gpu_celsius.is_none() && report.thermals.cpu_celsius.is_none() {
        report.findings.push(finding("temps-na", "Temperatures were not readable", "FPSTune shows N/A when Windows blocks CPU temperature without a driver.", FindingSeverity::Info, FixKind::None, "Thermals"));
    }
}

fn analyze_network(report: &mut ScanReport) {
    let net = &report.network;
    if net.adapter_type == "Wi-Fi" {
        let mut f = finding("wifi", "This PC is gaming on Wi-Fi", &format!("Active adapter {} is Wi-Fi at {}.", net.adapter_name, net.link_speed), FindingSeverity::Warning, FixKind::None, "Network");
        f.fps_impact = "Medium".into();
        report.findings.push(f);
    } else if net.adapter_type == "Ethernet" {
        report.findings.push(good("eth-ok", "Network", &format!("Ethernet {} at {}. DNS: {}.", net.adapter_name, net.link_speed, net.dns_label), "Network"));
    }
    if net.realtek_gaming25_gb_e && report.detected_games.iter().any(|g| g.id == "fortnite") {
        let mut f = finding("realtek-fortnite", "Realtek Gaming 2.5GbE can stutter Fortnite", "Updating that NIC driver and disabling Energy-Efficient Ethernet fixes a well-known Fortnite stutter bug.", FindingSeverity::Warning, if net.energy_efficient_ethernet_enabled { FixKind::DisableEthernetPowerSaving } else { FixKind::None }, "Network");
        f.requires_admin = net.energy_efficient_ethernet_enabled;
        f.fps_impact = "High".into();
        report.findings.push(f);
    }
    if net.energy_efficient_ethernet_enabled {
        let mut f = finding("eee", "Energy-Efficient Ethernet is on", "EEE or Green Ethernet can add latency spikes.", FindingSeverity::Warning, FixKind::DisableEthernetPowerSaving, "Network");
        f.requires_admin = true;
        f.fps_impact = "Medium".into();
        f.jargon_hint = "EEE, Ethernet power saving".into();
        report.findings.push(f);
    }
}

fn analyze_games(report: &mut ScanReport) {
    for game in report.detected_games.iter().filter(|g| g.on_hdd) {
        let mut f = finding(&format!("hdd-{}", game.id), &format!("{} is installed on a mechanical HDD", game.name), &format!("{} is on {} ({}).", game.name, game.drive_letter, game.media_type), FindingSeverity::Warning, FixKind::None, "Games");
        f.fps_impact = "High".into();
        report.findings.push(f);
    }
}

fn analyze_overlays(report: &mut ScanReport) {
    if report.overlays.is_empty() {
        return;
    }
    let names = report.overlays.iter().map(|o| o.name.clone()).collect::<Vec<_>>().join(", ");
    let mut f = finding("overlays", "Background overlays or companion apps are running", &format!("{names}. Discord and other apps you use are never closed."), FindingSeverity::Warning, FixKind::None, "Windows");
    f.fps_impact = "Medium".into();
    report.findings.push(f);
}

fn analyze_uptime(report: &mut ScanReport) {
    if !report.uptime.needs_restart {
        return;
    }
    let mut f = finding("uptime", "Windows has been up for 3 days or more", &format!("Uptime is {:.1} hours. A full Restart clears weird frame-time stutter.", report.uptime.hours), FindingSeverity::Warning, FixKind::None, "Windows");
    f.fps_impact = "Low".into();
    report.findings.push(f);
}

fn analyze_display_stability(report: &mut ScanReport) {
    let stability = report.display_stability.clone();
    if !stability.readable {
        report.findings.push(finding("display-stability-na", "Display driver history could not be read", "FPSTune could not read the Windows System event log for the last 14 days.", FindingSeverity::Info, FixKind::None, "Display"));
        return;
    }
    if stability.driver_hang_count() > 0 {
        let mut f = finding("display-stability", "Display driver hangs showed up in the last 14 days", &format!("TDR recoveries: {}. NVIDIA driver errors: {}. AMD driver errors: {}.", stability.tdr_count, stability.nvidia_driver_error_count, stability.amd_driver_error_count), FindingSeverity::Warning, FixKind::None, "Display");
        f.score_weight = crash::weight(4, age_days(stability.most_recent_hang_utc.as_deref()));
        f.fps_impact = "Medium".into();
        f.jargon_hint = "TDR, graphics driver recovery".into();
        report.findings.push(f);
    } else {
        report.findings.push(good("display-stability-ok", "Display and driver stability", "No TDR, NVIDIA, or AMD driver hang events in the last 14 days.", "Display"));
    }
    if stability.kernel_power_count > 0 {
        let mut f = finding("kernel-power", "Windows recorded an unexpected restart", &format!("Kernel-Power event 41 showed up {} time(s) in the last 14 days.", stability.kernel_power_count), FindingSeverity::Warning, FixKind::None, "Windows");
        f.score_weight = crash::weight(4, age_days(stability.most_recent_kernel_power_utc.as_deref()));
        report.findings.push(f);
    }
}

fn analyze_tune(report: &mut ScanReport) {
    report.findings.push(finding(
        "vbs",
        if report.tune.memory_integrity_enabled == Some(true) { "Memory Integrity is on" } else { "VBS and Memory Integrity" },
        "FPSTune does not turn Memory Integrity off.",
        FindingSeverity::Good,
        FixKind::None,
        "Windows",
    ));
    if report.tune.pcie_aspm_enabled {
        let mut f = finding("aspm", "PCIe Link State Power Management is on", "ASPM can add latency on the GPU link.", FindingSeverity::Warning, FixKind::DisablePcieAspm, "Windows");
        f.requires_admin = true;
        f.fps_impact = "Low".into();
        f.jargon_hint = "ASPM, PCIe power saving".into();
        report.findings.push(f);
    }
    if report.tune.nic_interrupt_moderation_enabled {
        let mut f = finding("nic-im", "NIC Interrupt Moderation is on", "Interrupt Moderation can add network latency.", FindingSeverity::Info, FixKind::DisableNicInterruptModeration, "Network");
        f.requires_admin = true;
        f.fps_impact = "Low".into();
        report.findings.push(f);
    }
    if report.tune.nic_flow_control_enabled {
        let mut f = finding("nic-flow", "NIC Flow Control is on", "Flow Control can add latency spikes.", FindingSeverity::Info, FixKind::DisableNicFlowControl, "Network");
        f.requires_admin = true;
        f.fps_impact = "Low".into();
        report.findings.push(f);
    }
    if !report.overlays.is_empty() {
        report.findings.push(finding("stop-hogs", "Overlay helpers are running", "Tick dedicated overlay helpers if you want FPSTune to close them. Discord, Steam, and other apps you use are never closed.", FindingSeverity::Info, FixKind::None, "Windows"));
    }
}

fn add_hardware_guides(report: &mut ScanReport) {
    let hw = report.hardware.clone();
    if hw.xmp_likely_off {
        report.guides.push(bios_guide("guide-xmp", "Enable XMP or EXPO in BIOS", "xmp", &report.bios_vendor));
    }
    if hw.resizable_bar_disabled || hw.resizable_bar_status.eq_ignore_ascii_case("Unknown") {
        report.guides.push(bios_guide("guide-rebar", "Enable Resizable BAR and Above 4G Decoding", "rebar", &report.bios_vendor));
    }
    report.guides.push(GuideCard {
        id: "guide-nvidia-panel".into(),
        title: if hw.gpu_vendor == "AMD" { "AMD Adrenalin guidance".into() } else { "NVIDIA control panel guidance".into() },
        body: if hw.gpu_vendor == "AMD" {
            "In AMD Software, turn Anti-Lag on, leave Enhanced Sync off, and enable FreeSync if the monitor supports it.".into()
        } else {
            "In the NVIDIA App or Control Panel, use Low Latency Mode On or Ultra, set Power Management Mode to Prefer Maximum Performance, keep Shader Cache Size at Unlimited, and enable G-SYNC if the monitor supports it.".into()
        },
        ..GuideCard::default()
    });
    if hw.is_ryzen {
        report.guides.push(bios_guide("guide-ryzen", "Ryzen Curve Optimizer tip", "curve", &report.bios_vendor));
    }
}

fn bios_guide(id: &str, title: &str, topic: &str, vendor: &str) -> GuideCard {
    let vendors: Vec<BiosVendorGuide> = bios::guides_for(topic)
        .into_iter()
        .map(|(id, label, body)| BiosVendorGuide { id, label, body })
        .collect();
    let selected = vendors.iter().find(|v| v.id == vendor).or_else(|| vendors.last());
    GuideCard {
        id: id.into(),
        title: title.into(),
        selected_vendor: selected.map(|v| v.id.clone()).unwrap_or_else(|| "generic".into()),
        body: selected.map(|v| v.body.clone()).unwrap_or_default(),
        vendors,
    }
}

fn apply_kept_and_faded(report: &mut ScanReport) {
    let all_kept = !report.overlays.is_empty() && report.overlays.iter().all(|o| o.kept);
    for finding in &mut report.findings {
        if finding.id == "startup" || finding.id == "startup-ok" {
            finding.score_exempt = true;
        }
        if finding.id == "overlays" || finding.id == "stop-hogs" {
            finding.score_exempt = all_kept;
        }
        if (finding.id == "display-stability" || finding.id == "kernel-power") && finding.score_weight == 0 {
            finding.score_exempt = true;
        }
    }
}

fn add_search_finding(report: &mut ScanReport, snap: &WindowsSearchSnapshot) {
    let assessment = search_plan::assess(snap);
    let mut f = finding(
        if assessment.problem_found { "windows-search" } else { "windows-search-ok" },
        if assessment.problem_found { "Windows search may be broken" } else { "Windows search" },
        &assessment.summary,
        if assessment.problem_found { FindingSeverity::Warning } else { FindingSeverity::Good },
        if assessment.problem_found { FixKind::RepairWindowsSearch } else { FixKind::None },
        "Audit",
    );
    f.requires_admin = true;
    f.section = "audit".into();
    f.score_weight = if assessment.problem_found { 3 } else { 0 };
    report.findings.push(f);
}

fn build_audit(report: &ScanReport, search: Option<&WindowsSearchSnapshot>, input: &AuditInput) -> HealthAudit {
    let mut problems = Vec::new();
    let mut passed = Vec::new();
    let mut push_problem = |f: Finding| problems.push(f);
    let mut push_ok = |id: &str, title: &str| {
        passed.push(good(id, title, "This check looks fine.", "Audit"));
    };

    if let Some(snap) = search {
        let assessment = search_plan::assess(snap);
        if assessment.problem_found {
            let mut f = finding("audit-search", "Windows search is not working right", &assessment.summary, FindingSeverity::ActionNeeded, FixKind::RepairWindowsSearch, "Audit");
            f.requires_admin = true;
            f.guide_steps = vec![
                "Tap Fix. FPSTune restarts search and reinstalls the search window.".into(),
                "If search is still blank, restart the PC.".into(),
            ];
            push_problem(f);
        } else {
            push_ok("audit-search-ok", "Windows search");
        }
        if snap.start_menu_package_installed == Some(false) || input.start_menu_ok == Some(false) {
            let mut f = finding("audit-start", "Start menu may not open", "The Start menu package looks missing or stuck.", FindingSeverity::ActionNeeded, FixKind::RepairStartMenu, "Audit");
            f.requires_admin = true;
            push_problem(f);
        } else {
            push_ok("audit-start-ok", "Start menu");
        }
    }
    if input.taskbar_ok == Some(false) {
        let mut f = finding("audit-taskbar", "The taskbar looks stuck", "Restarting Explorer usually brings the taskbar back.", FindingSeverity::Warning, FixKind::RepairTaskbar, "Audit");
        f.requires_admin = true;
        push_problem(f);
    } else if input.taskbar_ok == Some(true) {
        push_ok("audit-taskbar-ok", "Taskbar");
    }
    if input.adapter_disabled {
        let mut f = finding("audit-adapter", "The network adapter is turned off", "Windows cannot reach the internet while the adapter is disabled.", FindingSeverity::ActionNeeded, FixKind::EnableNetworkAdapter, "Audit");
        f.requires_admin = true;
        push_problem(f);
    }
    if input.dns_looks_bad {
        let mut f = finding("audit-dns", "Internet name lookup looks broken", "DNS, internet name lookup, is empty or failing. Refreshing it is a safe first step.", FindingSeverity::Warning, FixKind::FlushDns, "Audit");
        f.jargon_hint = "DNS, internet name lookup".into();
        push_problem(f);
    }
    if input.smart_warning {
        let mut f = finding("audit-smart", "A drive reported a health warning", &input.smart_detail, FindingSeverity::ActionNeeded, FixKind::None, "Audit");
        f.guide_steps = vec![
            "Back up important files now.".into(),
            "Open Windows Security, Device performance and health, and check drive health.".into(),
            "If the warning stays, replace the drive.".into(),
        ];
        f.jargon_hint = "SMART, drive health report".into();
        push_problem(f);
    } else {
        push_ok("audit-smart-ok", "Drive health");
    }
    if let Some(system) = report.hardware.drives.iter().find(|d| d.is_system_drive) {
        if system.low_free_space {
            let mut f = finding("audit-space", "The Windows drive is low on free space", &format!("{} has {:.1}% free.", system.letter, system.free_percent), FindingSeverity::ActionNeeded, FixKind::CleanCaches, "Audit");
            f.requires_admin = true;
            push_problem(f);
        } else {
            push_ok("audit-space-ok", "Windows drive space");
        }
    }
    if input.vc_redist_ok == Some(false) {
        let mut f = finding("audit-vc", "Visual C++ game files look missing", "Many games need the Microsoft Visual C++ runtime.", FindingSeverity::Warning, FixKind::None, "Audit");
        f.guide_steps = vec![
            "Download the latest Visual C++ Redistributable from Microsoft.".into(),
            "Install both the x64 and x86 packages.".into(),
            "Restart the game.".into(),
        ];
        f.jargon_hint = "Visual C++, game runtime files".into();
        push_problem(f);
    } else if input.vc_redist_ok == Some(true) {
        push_ok("audit-vc-ok", "Visual C++ runtime");
    }
    if input.directx_ok == Some(false) {
        let mut f = finding("audit-dx", "DirectX runtime looks incomplete", "DirectX is the Windows graphics layer games use.", FindingSeverity::Warning, FixKind::None, "Audit");
        f.guide_steps = vec!["Download the DirectX End-User Runtime from Microsoft, install it, then restart the game.".into()];
        f.jargon_hint = "DirectX, Windows graphics runtime".into();
        push_problem(f);
    } else if input.directx_ok == Some(true) {
        push_ok("audit-dx-ok", "DirectX runtime");
    }
    if input.dotnet_ok == Some(false) {
        let mut f = finding("audit-dotnet", ".NET runtime games need looks missing", "Some launchers and games need .NET Desktop Runtime.", FindingSeverity::Info, FixKind::None, "Audit");
        f.guide_steps = vec!["Install .NET Desktop Runtime 6 or newer from Microsoft, then restart the launcher.".into()];
        f.jargon_hint = ".NET, app runtime games use".into();
        push_problem(f);
    }
    if input.pending_reboot {
        let mut f = finding("audit-reboot", "Windows is waiting to finish an update", "A restart will finish the update and can clear odd slowdowns.", FindingSeverity::Warning, FixKind::RestartPendingUpdate, "Audit");
        f.requires_reboot = true;
        push_problem(f);
    }
    if report.hardware.gpu_driver_looks_old || report.display_stability.driver_hang_count() > 0 {
        let mut f = finding("audit-gpu", "Graphics driver needs a look", "The driver looks old, or Windows logged a graphics driver recovery.", FindingSeverity::Warning, FixKind::None, "Audit");
        f.guide_steps = vec![
            "Download the latest driver from NVIDIA, AMD, or Intel.".into(),
            "Restart after the install.".into(),
        ];
        push_problem(f);
    } else {
        push_ok("audit-gpu-ok", "Graphics driver");
    }
    if input.audio_ok == Some(false) {
        let mut f = finding("audit-audio", "No working audio device was found", "Windows audio may be stopped or the device is missing.", FindingSeverity::Warning, FixKind::RepairAudio, "Audit");
        f.requires_admin = true;
        push_problem(f);
    } else if input.audio_ok == Some(true) {
        push_ok("audit-audio-ok", "Audio");
    }
    if input.time_sync_ok == Some(false) {
        let mut f = finding("audit-time", "PC clock is not syncing", "A wrong clock can break game login and updates.", FindingSeverity::Warning, FixKind::SyncClock, "Audit");
        f.requires_admin = true;
        push_problem(f);
    } else if input.time_sync_ok == Some(true) {
        push_ok("audit-time-ok", "Clock sync");
    }
    if input.system_files_hint == Some(false) {
        let mut f = finding("audit-sfc", "Windows system files may be damaged", "FPSTune can run the Windows file checker and image repair.", FindingSeverity::Warning, FixKind::RepairSystemFiles, "Audit");
        f.requires_admin = true;
        f.jargon_hint = "SFC and DISM, Windows file repair".into();
        push_problem(f);
    }

    problems.sort_by(|a, b| severity_rank(b.severity).cmp(&severity_rank(a.severity)));
    let problem_count = problems.len() as i32;
    let ok_count = passed.len() as i32;
    let summary = if problem_count == 0 {
        "PC health looks good. No common Windows problems showed up.".into()
    } else if problem_count == 1 {
        "1 Windows problem found.".into()
    } else {
        format!("{problem_count} Windows problems found.")
    };
    HealthAudit { summary, problem_count, ok_count, problems, passed }
}

fn severity_rank(severity: FindingSeverity) -> i32 {
    match severity {
        FindingSeverity::ActionNeeded => 3,
        FindingSeverity::Warning => 2,
        FindingSeverity::Info => 1,
        FindingSeverity::Good => 0,
    }
}

fn decorate(finding: &mut Finding) {
    if finding.plain_title.is_empty() {
        finding.plain_title = finding.title.clone();
    }
    if finding.plain_summary.is_empty() {
        finding.plain_summary = finding.detail.clone();
    }
    if finding.section.is_empty() {
        finding.section = if finding.category == "Audit" { "audit".into() } else { "fps".into() };
    }
}

fn age_days(stamp: Option<&str>) -> Option<f64> {
    let stamp = stamp?;
    // Expect YYYY-MM-DD...
    if stamp.len() < 10 {
        return None;
    }
    let y: i32 = stamp.get(0..4)?.parse().ok()?;
    let m: u32 = stamp.get(5..7)?.parse().ok()?;
    let d: u32 = stamp.get(8..10)?.parse().ok()?;
    let then = days_from_civil(y, m, d);
    let now = {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64 / 86400
    };
    Some((now - then) as f64)
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp as u64 + 2) / 5 + d as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ram_speed_stays_mts_and_mhz_clock() {
        let mut report = ScanReport::default();
        report.hardware.ram_type = "DDR4".into();
        report.hardware.ram_configured_mts = 3200;
        report.hardware.ram_rated_mts = 3200;
        report.hardware.xmp_state = "On".into();
        report.hardware.total_ram_gb = 32.0;
        report.hardware.ram_stick_count = 2;
        report.windows.game_mode_enabled = Some(true);
        report.display_stability.readable = true;
        apply(&mut report, None, &AuditInput::default());
        let ram = report.findings.iter().find(|f| f.id == "ram-ok").unwrap();
        assert!(ram.detail.contains("3200 MT/s"));
        assert!(ram.detail.contains("1600 MHz clock"));
        assert!(!ram.detail.contains("3200 MHz"));
    }

    #[test]
    fn audit_only_flags_real_problems() {
        let mut report = ScanReport::default();
        report.windows.game_mode_enabled = Some(true);
        report.display_stability.readable = true;
        report.hardware.drives.push(DriveInfoSnapshot {
            letter: "C:".into(),
            is_system_drive: true,
            free_percent: 40.0,
            ..DriveInfoSnapshot::default()
        });
        apply(&mut report, None, &AuditInput { audio_ok: Some(true), time_sync_ok: Some(true), vc_redist_ok: Some(true), directx_ok: Some(true), ..AuditInput::default() });
        assert_eq!(report.audit.problem_count, 0);
        apply(&mut report, None, &AuditInput { pending_reboot: true, ..AuditInput::default() });
        assert!(report.audit.problems.iter().any(|p| p.id == "audit-reboot"));
    }
}
