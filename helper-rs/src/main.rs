#![cfg_attr(windows, windows_subsystem = "windows")]

use rodtune_helper::security;
use rodtune_helper::DEFAULT_PORT;
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if is_cli_invocation(&args) {
        attach_console();
        std::process::exit(run_cli(&args));
    }
    #[cfg(windows)]
    {
        std::process::exit(run_tray(&args));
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
        Some("--scan-json" | "--apply-fix" | "--undo" | "--command" | "--startup-apply" | "--startup-toggle" | "--serve")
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
fn run_tray(args: &[String]) -> i32 {
    use rodtune_helper::win::http::{start, ServerState, Session};
    use rodtune_helper::win::tray;
    use rodtune_helper::win::update;
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::AtomicUsize;
    use std::sync::{Arc, Mutex};

    let options = parse_options(args);
    let session_token = options.token.unwrap_or_else(security::create_token);
    let pairing = security::create_code();
    let mut bound = None;
    for port in port_candidates(options.port) {
        let session = Session {
            token: session_token.clone(),
            pairing_code: pairing.clone(),
            port,
            local_url: options.local_url.clone(),
        };
        let state = Arc::new(ServerState {
            session,
            busy: AtomicUsize::new(0),
            quit: AtomicBool::new(false),
            applied: Mutex::new(Vec::new()),
            job: Mutex::new(Default::default()),
        });
        if start(state.clone()).is_ok() {
            bound = Some(state);
            break;
        }
    }
    let Some(state) = bound else {
        eprintln!("FPSTune could not start.");
        return 1;
    };
    let _ = update::check(true, false);
    if !options.no_browser {
        let root = options.local_url.clone().unwrap_or_else(|| format!("{}/", rodtune_helper::brand::SITE_ORIGIN));
        let root = if root.ends_with('/') { root } else { format!("{root}/") };
        rodtune_helper::win::process::open_url(&format!("{root}?port={}&token={}&scan=1", state.session.port, state.session.token));
    }
    if options.no_tray {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    }
    tray::run(state);
    0
}

#[cfg(windows)]
fn serve_headless(args: &[String]) -> i32 {
    use rodtune_helper::win::http::{start, ServerState, Session};
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::AtomicUsize;
    use std::sync::{Arc, Mutex};

    let options = parse_options(args);
    let session = Session {
        token: options.token.unwrap_or_else(|| "ci-token".into()),
        pairing_code: "CITEST".into(),
        port: options.port,
        local_url: options.local_url.clone(),
    };
    let token = session.token.clone();
    let port = session.port;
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
    println!("READY {port} {token} CITEST");
    std::thread::sleep(std::time::Duration::from_millis(options.serve_ms));
    0
}

struct Options {
    port: u16,
    local_url: Option<String>,
    token: Option<String>,
    no_browser: bool,
    no_tray: bool,
    serve_ms: u64,
}

fn parse_options(args: &[String]) -> Options {
    let mut options = Options {
        port: DEFAULT_PORT,
        local_url: None,
        token: None,
        no_browser: false,
        no_tray: false,
        serve_ms: 20000,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" if i + 1 < args.len() => {
                options.port = args[i + 1].parse().unwrap_or(DEFAULT_PORT);
                i += 1;
            }
            "--local-url" if i + 1 < args.len() => {
                options.local_url = Some(args[i + 1].clone());
                i += 1;
            }
            "--token" if i + 1 < args.len() => {
                options.token = Some(args[i + 1].clone());
                i += 1;
            }
            "--no-browser" => options.no_browser = true,
            "--no-tray" => options.no_tray = true,
            "--serve-ms" if i + 1 < args.len() => {
                options.serve_ms = args[i + 1].parse().unwrap_or(20000);
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    options
}

fn port_candidates(preferred: u16) -> Vec<u16> {
    let mut ports = vec![preferred];
    for port in 47822..=47830 {
        if port != preferred {
            ports.push(port);
        }
    }
    ports
}

fn attach_console() {
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
}
