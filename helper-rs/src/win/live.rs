//! Shared live snapshot and hitch events for the GrokKick localhost API.

#![cfg(windows)]

use crate::session::{self, Sample, SessionReport};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LiveSnapshot {
    pub game_exe: Option<String>,
    pub game_name: Option<String>,
    pub fps: Option<f32>,
    pub frametime_ms: Option<f32>,
    pub one_percent_low: Option<f32>,
    pub ping_ms: Option<f32>,
    pub cpu_percent: Option<f32>,
    pub gpu_percent: Option<f32>,
    pub gpu_temp_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveEvent {
    pub ts: u64,
    pub game_exe: Option<String>,
    pub game_name: Option<String>,
    pub cause: String,
    pub reason: String,
    pub frame_ms: Option<f32>,
    pub ping_ms: Option<f32>,
}

static LIVE: Mutex<LiveSnapshot> = Mutex::new(LiveSnapshot {
    game_exe: None,
    game_name: None,
    fps: None,
    frametime_ms: None,
    one_percent_low: None,
    ping_ms: None,
    cpu_percent: None,
    gpu_percent: None,
    gpu_temp_c: None,
});

static EVENTS: Mutex<Vec<LiveEvent>> = Mutex::new(Vec::new());
static LAST_POLL_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn publish_sample(game_exe: &str, frames: &[f32], sample: &Sample) {
    let fps = sample.frame_ms.filter(|ms| *ms > 0.0).map(|ms| 1000.0 / ms);
    let one_low = if frames.len() >= 20 {
        Some(crate::bench::percentile_low_fps(frames, 1.0))
    } else {
        None
    };
    let snapshot = LiveSnapshot {
        game_exe: Some(game_exe.to_string()),
        game_name: Some(friendly_name(game_exe)),
        fps,
        frametime_ms: sample.frame_ms,
        one_percent_low: one_low,
        ping_ms: sample.ping_ms,
        cpu_percent: (sample.cpu_percent > 0.0).then_some(sample.cpu_percent),
        gpu_percent: (sample.gpu_percent > 0.0).then_some(sample.gpu_percent),
        gpu_temp_c: sample.gpu_c,
    };
    if let Ok(mut guard) = LIVE.lock() {
        *guard = snapshot;
    }
}

pub fn clear_game() {
    if let Ok(mut guard) = LIVE.lock() {
        *guard = LiveSnapshot::default();
    }
}

pub fn record_report(game_exe: &str, report: &SessionReport) {
    let started = report.started_utc.parse::<u64>().unwrap_or(0).saturating_mul(1000);
    let mut events = Vec::new();
    for hitch in &report.hitches {
        let sample = report.samples.iter().find(|sample| sample.t_ms == hitch.t_ms);
        events.push(LiveEvent {
            ts: started.saturating_add(hitch.t_ms),
            game_exe: Some(game_exe.to_string()),
            game_name: Some(friendly_name(game_exe)),
            cause: if hitch.blame.is_empty() { "unknown".into() } else { hitch.blame.clone() },
            reason: if hitch.reason.is_empty() { hitch.explanation.clone() } else { hitch.reason.clone() },
            frame_ms: Some(hitch.frame_ms),
            ping_ms: sample.and_then(|item| item.ping_ms),
        });
    }
    if let Ok(mut guard) = EVENTS.lock() {
        guard.extend(events);
        if guard.len() > 400 {
            let extra = guard.len() - 400;
            guard.drain(0..extra);
        }
        let _ = save_events(&guard);
    }
    clear_game();
}

pub fn snapshot() -> LiveSnapshot {
    LAST_POLL_MS.store(now_ms(), std::sync::atomic::Ordering::Relaxed);
    let mut live = LIVE.lock().ok().map(|guard| guard.clone()).unwrap_or_default();
    if live.game_exe.is_none() {
        if let Some((_, exe)) = crate::win::gamewatch::active_game() {
            live.game_exe = Some(exe.clone());
            live.game_name = Some(friendly_name(&exe));
        }
    }
    live
}

pub fn start_sampler() {
    std::thread::spawn(|| loop {
        let polled = now_ms().saturating_sub(LAST_POLL_MS.load(std::sync::atomic::Ordering::Relaxed)) < 5000;
        let cpu = if polled { crate::win::usage::cpu_percent() } else { None };
        let gpu = if polled { crate::win::usage::gpu_percent() } else { None };
        let temp = if polled { crate::win::sensors::gpu_celsius() } else { None };
        let ping = if polled { crate::win::ping::sample().ms } else { None };
        let game = crate::win::gamewatch::active_game();
        if let Ok(mut guard) = LIVE.lock() {
            if guard.game_exe.is_none() {
                if let Some((_, exe)) = game {
                    guard.game_exe = Some(exe.clone());
                    guard.game_name = Some(friendly_name(&exe));
                }
            }
            if cpu.is_some() {
                guard.cpu_percent = cpu;
            }
            if gpu.is_some() {
                guard.gpu_percent = gpu;
            }
            if temp.is_some() {
                guard.gpu_temp_c = temp;
            }
            if ping.is_some() {
                guard.ping_ms = ping;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(1000));
    });
}

pub fn events_since(since: u64) -> Vec<LiveEvent> {
    load_events();
    EVENTS
        .lock()
        .ok()
        .map(|guard| guard.iter().filter(|event| event.ts > since).cloned().collect())
        .unwrap_or_default()
}

pub fn friendly_name(exe: &str) -> String {
    let lower = exe.to_ascii_lowercase();
    if lower.contains("cs2") {
        "CS2".into()
    } else if lower.contains("valorant") {
        "Valorant".into()
    } else if lower.contains("fortnite") {
        "Fortnite".into()
    } else if lower.contains("overwatch") {
        "Overwatch 2".into()
    } else if lower.contains("r5apex") {
        "Apex Legends".into()
    } else {
        exe.trim_end_matches(".exe").to_string()
    }
}

pub fn profile_id_for(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("fortnite") {
        Some("fortnite")
    } else if lower.contains("valorant") {
        Some("valorant")
    } else if lower.contains("cs2") || lower == "cs2" {
        Some("cs2")
    } else if lower.contains("overwatch") {
        Some("overwatch")
    } else {
        None
    }
}

fn events_path() -> std::path::PathBuf {
    crate::win::local_root().join("grokkick-events.json")
}

fn save_events(events: &[LiveEvent]) -> Result<(), String> {
    let _ = std::fs::create_dir_all(crate::win::local_root());
    let json = serde_json::to_string(events).map_err(|e| e.to_string())?;
    std::fs::write(events_path(), json).map_err(|e| e.to_string())
}

fn load_events() {
    let Ok(mut guard) = EVENTS.lock() else { return };
    if !guard.is_empty() {
        return;
    }
    if let Ok(text) = std::fs::read_to_string(events_path()) {
        if let Ok(items) = serde_json::from_str::<Vec<LiveEvent>>(&text) {
            *guard = items;
        }
    }
}

#[allow(dead_code)]
fn _session_link(sample: &Sample) -> (String, String) {
    session::blame_hitch(sample, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_ids_match_known_games() {
        assert_eq!(profile_id_for("cs2.exe"), Some("cs2"));
        assert_eq!(profile_id_for("VALORANT-Win64-Shipping.exe"), Some("valorant"));
        assert_eq!(profile_id_for("r5apex.exe"), None);
    }

    #[test]
    fn friendly_names_stay_short() {
        assert_eq!(friendly_name("cs2.exe"), "CS2");
        assert_eq!(friendly_name("FortniteClient-Win64-Shipping.exe"), "Fortnite");
    }
}
