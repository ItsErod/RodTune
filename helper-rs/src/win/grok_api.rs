//! Localhost-only GrokKick API. Bound to 127.0.0.1:8749 and gated by a shared token.

#![cfg(windows)]

use crate::win::live::{self, LiveEvent, LiveSnapshot};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

pub const PORT: u16 = 8749;

pub fn token_path() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("FPSTune").join("api.token")
}

pub fn ensure_token() -> Result<String, String> {
    let path = token_path();
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if trimmed.len() >= 32 {
            return Ok(trimmed.to_string());
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let token = crate::security::create_history_key();
    std::fs::write(&path, &token).map_err(|e| e.to_string())?;
    Ok(token)
}

pub fn start() {
    let token = match ensure_token() {
        Ok(token) => token,
        Err(_) => return,
    };
    crate::win::live::start_sampler();
    std::thread::spawn(move || {
        let Ok(server) = Server::http(format!("127.0.0.1:{PORT}")) else { return };
        for request in server.incoming_requests() {
            handle(request, &token);
        }
    });
}

fn handle(mut request: Request, token: &str) {
    if !authorized(&request, token) {
        respond(request, 401, json!({ "error": "A valid FPSTune API token is required." }));
        return;
    }
    let url = request.url().to_string();
    let path = url.split('?').next().unwrap_or("");
    match (request.method().clone(), path) {
        (Method::Get, "/v1/live") => {
            let live = live::snapshot();
            respond(request, 200, live_json(&live));
        }
        (Method::Get, "/v1/events") => {
            let since = query_value(&url, "since").and_then(|value| value.parse::<u64>().ok()).unwrap_or(0);
            let events = live::events_since(since);
            respond(request, 200, json!({ "events": events.iter().map(event_json).collect::<Vec<_>>() }));
        }
        (Method::Get, "/v1/game") => {
            respond(request, 200, game_json());
        }
        (Method::Post, "/v1/profile/apply") => {
            let body = read_body(&mut request);
            let (status, payload) = apply_profile(&body);
            respond(request, status, payload);
        }
        (Method::Post, "/v1/profile/undo") => {
            let (status, payload) = undo_profile();
            respond(request, status, payload);
        }
        _ => respond(request, 404, json!({ "error": "Unknown FPSTune API path." })),
    }
}

fn authorized(request: &Request, token: &str) -> bool {
    let bearer = header(request, "Authorization").and_then(|value| value.strip_prefix("Bearer ").map(|item| item.trim().to_string()));
    let direct = header(request, "X-FPSTune-Token");
    bearer.as_deref() == Some(token) || direct.as_deref() == Some(token)
}

fn apply_profile(body: &str) -> (u16, Value) {
    if crate::win::gamewatch::game_running() {
        return (409, json!({ "ok": false, "error": "A game is open. Profiles wait until the game closes." }));
    }
    let named = serde_json::from_str::<ApplyBody>(body).ok().and_then(|item| item.game);
    let Some(id) = resolve_profile(named.as_deref()) else {
        return (404, json!({ "ok": false, "error": "No per-game profile exists for that game." }));
    };
    match crate::win::profiles::apply(id) {
        Ok(message) => {
            let _ = std::fs::write(crate::win::local_root().join("last-profile.txt"), id);
            (200, json!({ "ok": true, "game": id, "changed": [message.clone()], "message": message }))
        }
        Err(error) => (400, json!({ "ok": false, "game": id, "error": error })),
    }
}

fn undo_profile() -> (u16, Value) {
    if crate::win::gamewatch::game_running() {
        return (409, json!({ "ok": false, "error": "A game is open. Profile undo waits until the game closes." }));
    }
    let Some(id) = last_profile() else {
        return (404, json!({ "ok": false, "error": "No profile backup is saved." }));
    };
    match crate::win::profiles::undo(id) {
        Ok(message) => (200, json!({ "ok": true, "game": id, "message": message })),
        Err(error) => (400, json!({ "ok": false, "game": id, "error": error })),
    }
}

fn resolve_profile(named: Option<&str>) -> Option<&'static str> {
    if let Some(name) = named.filter(|value| !value.trim().is_empty()) {
        return live::profile_id_for(name);
    }
    crate::win::gamewatch::active_game().and_then(|(_, exe)| live::profile_id_for(&exe)).or_else(last_saved_game).or_else(last_profile)
}

fn last_saved_game() -> Option<&'static str> {
    let report = crate::win::logger::load_last_report()?;
    live::profile_id_for(&report.game)
}

fn last_profile() -> Option<&'static str> {
    let text = std::fs::read_to_string(crate::win::local_root().join("last-profile.txt")).ok()?;
    live::profile_id_for(text.trim())
}

fn game_json() -> Value {
    let game = crate::win::gamewatch::active_game();
    let exe = game.as_ref().map(|(_, name)| name.clone());
    let profile = exe.as_deref().and_then(live::profile_id_for);
    json!({
        "detected": game.is_some(),
        "gameExe": exe,
        "gameName": exe.as_deref().map(live::friendly_name),
        "profileId": profile,
        "profileExists": profile.is_some(),
        "profileTitle": profile.and_then(|id| crate::win::profiles::list().iter().find(|item| item.id == id).map(|item| item.title)),
    })
}

fn live_json(live: &LiveSnapshot) -> Value {
    json!({
        "gameExe": live.game_exe,
        "gameName": live.game_name,
        "fps": live.fps,
        "frametimeMs": live.frametime_ms,
        "onePercentLow": live.one_percent_low,
        "pingMs": live.ping_ms,
        "cpuPercent": live.cpu_percent,
        "gpuPercent": live.gpu_percent,
        "gpuTempC": live.gpu_temp_c,
    })
}

fn event_json(event: &LiveEvent) -> Value {
    json!({
        "ts": event.ts,
        "gameExe": event.game_exe,
        "gameName": event.game_name,
        "cause": event.cause,
        "reason": event.reason,
        "frameMs": event.frame_ms,
        "pingMs": event.ping_ms,
    })
}

fn respond(request: Request, status: u16, body: Value) {
    let mut response = Response::from_string(body.to_string()).with_status_code(StatusCode(status));
    if let Ok(header) = Header::from_bytes("Content-Type", "application/json") {
        response.add_header(header);
    }
    let _ = request.respond(response);
}

fn read_body(request: &mut Request) -> String {
    let mut body = String::new();
    let _ = request.as_reader().take(4096).read_to_string(&mut body);
    body
}

fn header(request: &Request, name: &str) -> Option<String> {
    request.headers().iter().find(|header| header.field.as_str().as_str().eq_ignore_ascii_case(name)).map(|header| header.value.as_str().to_string())
}

fn query_value(url: &str, key: &str) -> Option<String> {
    let query = url.split('?').nth(1)?;
    for pair in query.split('&') {
        let mut parts = pair.splitn(2, '=');
        if parts.next() == Some(key) {
            return parts.next().map(|value| value.to_string());
        }
    }
    None
}

#[derive(Deserialize)]
struct ApplyBody {
    game: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_path_uses_roaming_fpstune_folder() {
        let path = token_path();
        assert!(path.ends_with(std::path::Path::new("FPSTune").join("api.token")));
    }

    #[test]
    fn apply_body_accepts_optional_game() {
        let body: ApplyBody = serde_json::from_str("{\"game\":\"cs2\"}").unwrap();
        assert_eq!(body.game.as_deref(), Some("cs2"));
        let empty: ApplyBody = serde_json::from_str("{}").unwrap();
        assert!(empty.game.is_none());
    }
}
