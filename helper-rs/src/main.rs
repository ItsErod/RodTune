#![cfg_attr(windows, windows_subsystem = "windows")]

use rodtune_helper::security;
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if is_cli_invocation(&args) {
        attach_console();
        std::process::exit(run_cli(&args));
    }
    #[cfg(windows)]
    {
        std::process::exit(run_app(&args));
    }
    #[cfg(not(windows))]
    {
        eprintln!("FPSTune runs on Windows.");
        std::process::exit(1);
    }
}

fn is_cli_invocation(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("--scan-json" | "--apply-fix" | "--undo" | "--command" | "--startup-apply" | "--startup-toggle" | "--serve" | "--bench-json")
    )
}

fn run_cli(args: &[String]) -> i32 {
    #[cfg(windows)]
    {
        return run_cli_windows(args);
    }
    #[cfg(not(windows))]
    {
        if args.first().map(|s| s.as_str()) == Some("--scan-json") {
            println!("{{\"error\":\"Scan needs Windows.\"}}");
            return 1;
        }
        let _ = args;
        2
    }
}

#[cfg(windows)]
fn run_cli_windows(args: &[String]) -> i32 {
    use rodtune_helper::models::FixKind;
    use rodtune_helper::win::elevation;
    use rodtune_helper::win::fixes;
    use rodtune_helper::win::scan;
    use rodtune_helper::win::startup;

    if args.first().map(|s| s.as_str()) == Some("--scan-json") {
        let report = scan::scan();
        let json = serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".into());
        if let Some(path) = args.get(1) {
            let _ = std::fs::write(path, &json);
        } else {
            println!("{json}");
        }
        return 0;
    }
    if args.first().map(|s| s.as_str()) == Some("--bench-json") {
        let result = rodtune_helper::win::gpu_bench::run_full(|_, _, _| {}, || false);
        println!("{}", serde_json::to_string_pretty(&result).unwrap_or_else(|_| "{}".into()));
        return 0;
    }
    if args.first().map(|s| s.as_str()) == Some("--apply-fix") {
        let Some(kind) = args.get(1).and_then(|s| FixKind::parse(s)) else {
            elevation::write_cli_result(&rodtune_helper::models::FixResult { success: false, message: "Unknown fix.".into(), ..Default::default() });
            return 1;
        };
        let ids = args.windows(2).find(|w| w[0] == "--startup").map(|w| w[1].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>()).unwrap_or_default();
        let report = scan::scan();
        let result = fixes::apply(kind, &report, &ids);
        elevation::write_cli_result(&result);
        return if result.success { 0 } else { 1 };
    }
    if args.first().map(|s| s.as_str()) == Some("--undo") {
        let result = if let Some(id) = args.get(1) {
            match rodtune_helper::win::backup::find(id) {
                Some(record) => fixes::restore(&record),
                None => rodtune_helper::models::FixResult { success: false, message: "Backup not found.".into(), ..Default::default() },
            }
        } else {
            fixes::undo_latest()
        };
        elevation::write_cli_result(&result);
        return if result.success { 0 } else { 1 };
    }
    if args.first().map(|s| s.as_str()) == Some("--command") {
        let id = args.get(1).map(|s| s.as_str()).unwrap_or("");
        let result = fixes::run_command(id);
        elevation::write_cli_result(&result);
        return if result.success { 0 } else { 1 };
    }
    if args.first().map(|s| s.as_str()) == Some("--startup-apply") {
        let keep = args.get(1).map(|s| s.split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect::<Vec<_>>()).unwrap_or_default();
        let result = startup::apply_keep(&keep, elevation::is_administrator());
        elevation::write_cli_result(&result);
        return if result.success { 0 } else { 1 };
    }
    if args.first().map(|s| s.as_str()) == Some("--startup-toggle") {
        let id = args.get(1).cloned().unwrap_or_default();
        let enabled = args.get(2).map(|s| s.eq_ignore_ascii_case("on")).unwrap_or(false);
        let result = startup::toggle(&id, enabled, elevation::is_administrator());
        elevation::write_cli_result(&result);
        return if result.success { 0 } else { 1 };
    }
    if args.first().map(|s| s.as_str()) == Some("--serve") {
        return serve_headless(args);
    }
    2
}

#[cfg(windows)]
fn run_app(args: &[String]) -> i32 {
    rodtune_helper::win::migrate::migrate_from_v2();
    if args.iter().any(|a| a == "--setup-trace") {
        if rodtune_helper::win::elevation::is_administrator() {
            let _ = rodtune_helper::win::trace_setup::apply_setup();
        } else {
            let _ = rodtune_helper::win::elevation::run_elevated("--setup-trace");
        }
        return 0;
    }
    if args.iter().any(|a| a == "--undo-trace") {
        if rodtune_helper::win::elevation::is_administrator() {
            let _ = rodtune_helper::win::trace_setup::undo_setup();
        } else {
            let _ = rodtune_helper::win::elevation::run_elevated("--undo-trace");
        }
        return 0;
    }
    if args.iter().any(|a| a == "--trace-helper") {
        rodtune_helper::win::etw_frames::run_helper();
        return 0;
    }
    if args.iter().any(|a| a == "--report") {
        rodtune_helper::ui::run_report();
        return 0;
    }
    if args.iter().any(|a| a == "--flyout") {
        rodtune_helper::ui::run_flyout();
        return 0;
    }
    if args.iter().any(|a| a == "--ui") {
        let preview = args.windows(2).find(|pair| pair[0] == "--preview").map(|pair| pair[1].clone());
        rodtune_helper::ui::run_preview(preview.as_deref());
        return 0;
    }
    if let Some(path) = args.windows(2).find(|pair| pair[0] == "--write-card").map(|pair| pair[1].clone()) {
        let png = rodtune_helper::win::share::render_card(&rodtune_helper::win::share::CardData {
            pc_name: "Ethan's PC".into(),
            gpu: "RTX 5080".into(),
            cpu: "Ryzen 7 5800X3D".into(),
            before_fps: 112,
            after_fps: 138,
            before_low: 84,
            after_low: 102,
            before_score: 62,
            after_score: 88,
            gain: 23,
        });
        return match png.and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string())) {
            Ok(()) => 0,
            Err(_) => 1,
        };
    }
    let tray_only = args.iter().any(|a| a == "--tray" || a == "--no-browser");
    rodtune_helper::win::tray_host::run(!tray_only);
    0
}

#[cfg(windows)]
fn serve_headless(args: &[String]) -> i32 {
    use rodtune_helper::win::http::{start, ServerState, Session};
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::AtomicUsize;
    use std::sync::{Arc, Mutex};

    let port = args.windows(2).find(|w| w[0] == "--port").and_then(|w| w[1].parse().ok()).unwrap_or(rodtune_helper::DEFAULT_PORT);
    let token = args.windows(2).find(|w| w[0] == "--token").map(|w| w[1].clone()).unwrap_or_else(|| "ci-token".into());
    let serve_ms = args.windows(2).find(|w| w[0] == "--serve-ms").and_then(|w| w[1].parse().ok()).unwrap_or(20000);
    let session = Session {
        token: token.clone(),
        pairing_code: "CITEST".into(),
        port,
        local_url: None,
    };
    let state = Arc::new(ServerState {
        session,
        busy: AtomicUsize::new(0),
        quit: AtomicBool::new(false),
        applied: Mutex::new(Vec::new()),
        job: Mutex::new(Default::default()),
    });
    if start(state).is_err() {
        return 1;
    }
    attach_console();
    println!("READY {port} {token} CITEST");
    std::thread::sleep(std::time::Duration::from_millis(serve_ms));
    0
}

fn attach_console() {
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
}

#[allow(dead_code)]
fn _keep_security() {
    let _ = security::create_token();
}
