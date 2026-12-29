#![cfg(windows)]

use crate::commands;
use crate::models::{FixKind, FixResult};
use crate::security;
use crate::win::backup;
use crate::win::elevation;
use crate::win::fixes;
use crate::win::identity;
use crate::win::scan;
use crate::win::startup;
use crate::win::update;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

#[derive(Clone)]
pub struct Session {
    pub token: String,
    pub pairing_code: String,
    pub port: u16,
    pub local_url: Option<String>,
}

pub struct ServerState {
    pub session: Session,
    pub busy: AtomicUsize,
    pub quit: AtomicBool,
    pub applied: Mutex<Vec<String>>,
    pub job: Mutex<JobStatus>,
}

#[derive(Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobStatus {
    pub running: bool,
    pub kind: String,
    pub id: String,
    pub percent: i32,
    pub message: String,
    pub result: Option<FixResult>,
}

pub fn start(state: Arc<ServerState>) -> Result<(), String> {
    let addr = format!("127.0.0.1:{}", state.session.port);
    let server = Server::http(&addr).map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        for request in server.incoming_requests() {
            let state = state.clone();
            std::thread::spawn(move || handle(request, state));
        }
    });
    Ok(())
}

fn handle(mut request: Request, state: Arc<ServerState>) {
    let origin = header(&request, "Origin");
    let private_network = header(&request, "Access-Control-Request-Private-Network").as_deref() == Some("true");
    if request.method() == &Method::Options {
        let _ = request.respond(cors(Response::empty(204), origin.as_deref(), private_network));
        return;
    }
    if let Some(origin) = origin.as_deref() {
        if !security::origin_allowed(Some(origin)) {
            let _ = request.respond(json_response(403, json!({"error": "This page is not allowed to talk to FPSTune."}), Some(origin), private_network));
            return;
        }
    }
    let url = request.url().to_string();
    let path = url.split('?').next().unwrap_or("/").to_string();
    let method = request.method().clone();
    let mut body = String::new();
    let _ = request.as_reader().read_to_string(&mut body);

    if path == "/api/ping" && method == Method::Get {
        let update = update::last_status();
        let _ = request.respond(json_response(200, json!({
            "ok": true,
            "port": state.session.port,
            "name": crate::brand::PRODUCT_NAME,
            "version": update.current_version,
            "latestVersion": update.latest_version,
            "updateState": update.state,
            "updateMessage": update.message
        }), origin.as_deref(), private_network));
        return;
    }

    if path == "/api/pair" && method == Method::Post {
        let parsed: Value = serde_json::from_str(&body).unwrap_or(json!({}));
        let code = parsed.get("code").and_then(|v| v.as_str()).unwrap_or("").trim().to_ascii_uppercase();
        if !security::fixed_equals(Some(&code), Some(&state.session.pairing_code)) {
            let _ = request.respond(json_response(401, json!({"error": "That code did not match. Check the tray icon tooltip."}), origin.as_deref(), private_network));
            return;
        }
        let _ = request.respond(json_response(200, json!({
            "token": state.session.token,
            "port": state.session.port,
            "historyKey": crate::win::history_key()
        }), origin.as_deref(), private_network));
        return;
    }

    if !authorized(&request, &url, &state.session.token) {
        let _ = request.respond(json_response(401, json!({"error": "FPSTune needs the pairing code or a fresh open from the tray icon."}), origin.as_deref(), private_network));
        return;
    }

    let response = route(&path, &method, &url, &body, &state);
    let _ = request.respond(json_response(response.0, response.1, origin.as_deref(), private_network));
}

fn route(path: &str, method: &Method, url: &str, body: &str, state: &ServerState) -> (u16, Value) {
    match (path, method) {
        ("/api/scan", Method::Get) | ("/api/scan", Method::Post) => {
            begin(state);
            let mut report = scan::scan();
            report.applied_fixes = state.applied.lock().map(|g| g.clone()).unwrap_or_default();
            end(state);
            (200, serde_json::to_value(report).unwrap_or(json!({})))
        }
        ("/api/update", Method::Post) => {
            let status = update::check(true, state.busy.load(Ordering::SeqCst) > 0);
            (200, serde_json::to_value(status).unwrap_or(json!({})))
        }
        ("/api/identity", Method::Get) => {
            let client = query(url, "discordClientId");
            let (name, source, uid) = identity::detect(client.as_deref());
            (200, json!({
                "historyKey": crate::win::history_key(),
                "detectedName": name,
                "nameSource": source,
                "savedName": crate::win::load_saved_name(),
                "discordUserId": uid,
                "theme": crate::win::load_theme()
            }))
        }
        ("/api/identity", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            if let Some(name) = parsed.get("displayName").and_then(|v| v.as_str()) {
                crate::win::save_name(name);
            }
            if let Some(theme) = parsed.get("theme").and_then(|v| v.as_str()) {
                crate::win::save_theme(theme);
            }
            (200, json!({"ok": true, "savedName": crate::win::load_saved_name(), "theme": crate::win::load_theme()}))
        }
        ("/api/fix", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let fix_name = parsed.get("fix").and_then(|v| v.as_str()).unwrap_or("");
            let Some(kind) = FixKind::parse(fix_name) else {
                return (400, json!({"success": false, "message": "That fix is not on the list."}));
            };
            let ids = parsed.get("startupIds").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).unwrap_or_default();
            set_job(state, "fix", fix_name, 10, "Working on that change...");
            begin(state);
            let result = apply_fix(kind, &ids);
            end(state);
            finish_job(state, &result);
            if result.success {
                if let Ok(mut applied) = state.applied.lock() {
                    applied.push(result.message.clone());
                }
            }
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/fix-all", Method::Post) => {
            begin(state);
            let report = scan::scan();
            let mut results = Vec::new();
            for finding in report.findings.iter().filter(|f| f.recommended && f.fix != FixKind::None && f.fix != FixKind::DisableStartupApps) {
                let result = apply_fix(finding.fix, &[]);
                if result.success {
                    if let Ok(mut applied) = state.applied.lock() {
                        applied.push(result.message.clone());
                    }
                }
                results.push(result);
            }
            end(state);
            (200, json!({"results": results, "applied": state.applied.lock().map(|g| g.clone()).unwrap_or_default()}))
        }
        ("/api/undo", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            begin(state);
            let result = if let Some(id) = parsed.get("backupId").and_then(|v| v.as_str()) {
                match backup::find(id) {
                    Some(record) => restore_maybe_elevate(&record),
                    None => FixResult { success: false, message: "That backup was not found.".into(), ..Default::default() },
                }
            } else {
                match backup::latest() {
                    Some(record) => restore_maybe_elevate(&record),
                    None => FixResult { success: false, message: "No FPSTune backup was found.".into(), ..Default::default() },
                }
            };
            end(state);
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/backups", Method::Get) => {
            let items: Vec<Value> = backup::list().into_iter().map(|b| json!({
                "id": b.id,
                "fixId": b.fix_id,
                "description": b.description,
                "timestampUtc": b.timestamp_utc,
                "irreversible": b.irreversible,
                "requiresAdmin": b.requires_admin
            })).collect();
            (200, json!(items))
        }
        ("/api/commands", Method::Get) => {
            let items: Vec<Value> = commands::COMMANDS.iter().map(|c| json!({
                "id": c.id,
                "title": c.title,
                "plain": c.plain,
                "jargonHint": c.jargon_hint,
                "needsAdmin": c.needs_admin,
                "section": c.section,
                "confirm": c.confirm
            })).collect();
            (200, json!(items))
        }
        ("/api/command", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let id = parsed.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if !commands::is_allowed(id) {
                return (400, json!({"success": false, "message": "That action is not allowed."}));
            }
            set_job(state, "command", id, 8, "Starting...");
            begin(state);
            let result = run_command_maybe_elevate(id);
            end(state);
            finish_job(state, &result);
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/job", Method::Get) => {
            let job = state.job.lock().map(|g| g.clone()).unwrap_or_default();
            (200, serde_json::to_value(job).unwrap_or(json!({})))
        }
        ("/api/startup/keep", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let ids = parsed.get("keepIds").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).unwrap_or_default();
            startup::save_keep_ids(&crate::win::history_key(), &ids);
            (200, json!({"ok": true}))
        }
        ("/api/startup/apply", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let ids = parsed.get("keepIds").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).unwrap_or_default();
            startup::save_keep_ids(&crate::win::history_key(), &ids);
            let result = if !elevation::is_administrator() {
                let code = elevation::run_elevated(&format!("--startup-apply \"{}\"", ids.join(",")));
                elevation::read_elevated_result(code)
            } else {
                startup::apply_keep(&ids, true)
            };
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/startup/toggle", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let id = parsed.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let enabled = parsed.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
            let result = startup::toggle(id, enabled, elevation::is_administrator());
            let result = if !result.success && result.message.contains("permission") {
                let code = elevation::run_elevated(&format!("--startup-toggle \"{id}\" {}", if enabled { "on" } else { "off" }));
                elevation::read_elevated_result(code)
            } else {
                result
            };
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/startup/undo", Method::Post) => {
            let result = match startup::load_snapshot() {
                Some(snapshot) => {
                    startup::restore(&snapshot);
                    FixResult { success: true, message: "Startup apps were put back the way they were.".into(), ..Default::default() }
                }
                None => FixResult { success: false, message: "No startup backup is saved.".into(), ..Default::default() },
            };
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/overlays/keep", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let names = parsed.get("keepNames").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).unwrap_or_default();
            scan::save_overlay_keep(&names);
            (200, json!({"ok": true}))
        }
        ("/api/overlays/close", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let names = parsed.get("processNames").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).unwrap_or_default();
            let result = fixes::close_overlays(&names);
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/open", Method::Post) => {
            let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
            let target = parsed.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let url = match target {
                "display" => "ms-settings:display",
                "graphics" => "ms-settings:display-advancedgraphics",
                "gamemode" => "ms-settings:gaming-gamemode",
                "startup" => "ms-settings:startupapps",
                "network" => "ms-settings:network",
                "windowsupdate" => "ms-settings:windowsupdate",
                "nvidia" => "https://www.nvidia.com/Download/index.aspx",
                "amd" => "https://www.amd.com/en/support",
                "intel" => "https://www.intel.com/content/www/us/en/download-center/home.html",
                _ => "",
            };
            if url.is_empty() {
                (400, json!({"success": false, "message": "That settings page is not on the list."}))
            } else {
                crate::win::process::open_url(url);
                (200, json!({"success": true, "message": "Opened the settings page."}))
            }
        }
        ("/api/reboot-firmware", Method::Post) => {
            let out = crate::win::process::run("shutdown", "/r /fw /t 0", 4000);
            let _ = out;
            (200, json!({"success": true, "message": "Restarting into BIOS."}))
        }
        ("/api/crash-dumps", Method::Get) => {
            let mut dumps = Vec::new();
            if let Ok(entries) = std::fs::read_dir(r"C:\Windows\Minidump") {
                for entry in entries.flatten().take(8) {
                    dumps.push(json!({"name": entry.file_name().to_string_lossy(), "writtenUtc": ""}));
                }
            }
            (200, json!({"dumps": dumps, "bugChecks": []}))
        }
        ("/api/memory-diagnostic", Method::Post) => {
            let _ = std::process::Command::new("mdsched.exe").spawn();
            (200, json!({"success": true, "message": "Windows Memory Diagnostic is open. Choose Restart now if you want the test."}))
        }
        ("/api/repair-windows", Method::Post) => {
            begin(state);
            let result = apply_fix(FixKind::RepairSystemFiles, &[]);
            end(state);
            (if result.success { 200 } else { 400 }, serde_json::to_value(result).unwrap_or(json!({})))
        }
        ("/api/driver-check", Method::Get) => {
            let report = scan::scan();
            let vendor = report.hardware.gpu_vendor;
            let installed = if report.hardware.gpu_driver_display.is_empty() { report.hardware.gpu_driver_version } else { report.hardware.gpu_driver_display };
            let page = if vendor.eq_ignore_ascii_case("AMD") { "amd" } else if vendor.eq_ignore_ascii_case("Intel") { "intel" } else { "nvidia" };
            (200, json!({"installed": installed, "vendor": vendor, "page": page, "message": format!("Installed driver {installed}. Use the vendor driver page for the newest one.")}))
        }
        ("/api/cleanup", Method::Post) => {
            state.quit.store(true, Ordering::SeqCst);
            (200, json!({"ok": true, "message": "FPSTune is closing. Your history and undo backups stay."}))
        }
        _ => (404, json!({"error": "Not found."})),
    }
}

fn apply_fix(kind: FixKind, ids: &[String]) -> FixResult {
    if kind.needs_admin() && !elevation::is_administrator() {
        let mut args = format!("--apply-fix {}", kind.as_str());
        if !ids.is_empty() {
            args.push_str(&format!(" --startup \"{}\"", ids.join(",")));
        }
        let code = elevation::run_elevated(&args);
        return elevation::read_elevated_result(code);
    }
    let report = scan::scan();
    fixes::apply(kind, &report, ids)
}

fn restore_maybe_elevate(record: &crate::models::BackupRecord) -> FixResult {
    if record.requires_admin && !elevation::is_administrator() {
        let code = elevation::run_elevated(&format!("--undo {}", record.id));
        return elevation::read_elevated_result(code);
    }
    fixes::restore(record)
}

fn run_command_maybe_elevate(id: &str) -> FixResult {
    if let Some(cmd) = commands::find(id) {
        if cmd.needs_admin && !elevation::is_administrator() {
            let code = elevation::run_elevated(&format!("--command {id}"));
            return elevation::read_elevated_result(code);
        }
    }
    fixes::run_command(id)
}

fn begin(state: &ServerState) {
    state.busy.fetch_add(1, Ordering::SeqCst);
}

fn end(state: &ServerState) {
    state.busy.fetch_sub(1, Ordering::SeqCst);
}

fn set_job(state: &ServerState, kind: &str, id: &str, percent: i32, message: &str) {
    if let Ok(mut job) = state.job.lock() {
        *job = JobStatus { running: true, kind: kind.into(), id: id.into(), percent, message: message.into(), result: None };
    }
}

fn finish_job(state: &ServerState, result: &FixResult) {
    if let Ok(mut job) = state.job.lock() {
        job.running = false;
        job.percent = 100;
        job.message = result.message.clone();
        job.result = Some(result.clone());
    }
}

fn authorized(request: &Request, url: &str, token: &str) -> bool {
    let header_token = header(request, "X-RodTune-Token");
    let query_token = query(url, "token");
    security::fixed_equals(header_token.as_deref(), Some(token)) || security::fixed_equals(query_token.as_deref(), Some(token))
}

fn header(request: &Request, name: &str) -> Option<String> {
    request.headers().iter().find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name)).map(|h| h.value.as_str().to_string())
}

fn query(url: &str, name: &str) -> Option<String> {
    let query = url.split('?').nth(1)?;
    for part in query.split('&') {
        let mut bits = part.splitn(2, '=');
        if bits.next()? == name {
            return bits.next().map(|v| urlencoding_decode(v));
        }
    }
    None
}

fn urlencoding_decode(value: &str) -> String {
    let mut out = String::new();
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&value[i + 1..i + 3], 16) {
                out.push(v as char);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { ' ' } else { bytes[i] as char });
        i += 1;
    }
    out
}

fn json_response(status: u16, payload: Value, origin: Option<&str>, private_network: bool) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = payload.to_string().into_bytes();
    let mut response = Response::from_data(body).with_status_code(StatusCode(status));
    response.add_header(Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap());
    cors(response, origin, private_network)
}

fn cors<R: std::io::Read>(mut response: Response<R>, origin: Option<&str>, private_network: bool) -> Response<R> {
    response.add_header(Header::from_bytes("Access-Control-Allow-Methods", "GET, POST, OPTIONS").unwrap());
    response.add_header(Header::from_bytes("Access-Control-Allow-Headers", "Content-Type, X-RodTune-Token, Authorization").unwrap());
    response.add_header(Header::from_bytes("Access-Control-Max-Age", "600").unwrap());
    if security::origin_allowed(origin) {
        if let Some(origin) = origin {
            if let Ok(header) = Header::from_bytes("Access-Control-Allow-Origin", origin) {
                response.add_header(header);
            }
            response.add_header(Header::from_bytes("Vary", "Origin").unwrap());
        }
    }
    if private_network {
        response.add_header(Header::from_bytes("Access-Control-Allow-Private-Network", "true").unwrap());
    }
    response
}

