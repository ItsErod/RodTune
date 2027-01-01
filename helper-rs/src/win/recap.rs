//! Weekly recap from local sessions, plus an opt-in friends leaderboard.

#![cfg(windows)]

use crate::session::SessionReport;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyRecap {
    pub sessions: u32,
    pub avg_fps: f32,
    pub stutter_count: u32,
    pub best_game: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LeaderRow {
    pub display_name: String,
    pub score: i32,
    pub avg_fps: f32,
}

pub fn weekly() -> WeeklyRecap {
    let reports = crate::win::logger::week_reports();
    if reports.is_empty() {
        return WeeklyRecap {
            summary: "No game sessions this week yet. Play with FPSTune in the tray and the recap fills in.".into(),
            ..WeeklyRecap::default()
        };
    }
    let sessions = reports.len() as u32;
    let fps_vals: Vec<f32> = reports.iter().map(|r| r.avg_fps).filter(|v| *v > 0.0).collect();
    let avg_fps = if fps_vals.is_empty() { 0.0 } else { fps_vals.iter().sum::<f32>() / fps_vals.len() as f32 };
    let stutter_count = reports.iter().map(|r| r.stutter_count).sum();
    let best = reports.iter().max_by(|a, b| a.avg_fps.partial_cmp(&b.avg_fps).unwrap_or(std::cmp::Ordering::Equal));
    let best_game = best.map(|r| r.game.clone()).unwrap_or_default();
    WeeklyRecap {
        sessions,
        avg_fps,
        stutter_count,
        best_game: best_game.clone(),
        summary: format!("{sessions} sessions, {avg_fps:.0} FPS average, {stutter_count} stutter events. Best session: {best_game}."),
    }
}

pub fn submit(score: i32, avg_fps: f32) -> Result<String, String> {
    let settings = crate::win::store::load_settings();
    if !settings.leaderboard_opt_in {
        return Err("Leaderboard sharing is off. Turn it on in Settings first.".into());
    }
    let name = crate::win::load_saved_name().unwrap_or_else(|| "Player".into());
    let key = crate::win::history_key();
    let body = serde_json::json!({
        "historyKey": key,
        "displayName": name,
        "score": score,
        "avgFps": avg_fps,
    });
    let response = ureq::post(&format!("{}/api/leaderboard", crate::PRODUCTION_ORIGIN))
        .set("Content-Type", "application/json")
        .set("X-RodTune-History-Key", &key)
        .timeout(std::time::Duration::from_secs(8))
        .send_string(&body.to_string());
    let Ok(response) = response else {
        return Err("Leaderboard offline".into());
    };
    if response.status() == 404 || response.status() >= 500 {
        return Err("Leaderboard offline".into());
    }
    if response.status() >= 300 {
        return Err(format!("Leaderboard upload failed ({})", response.status()));
    }
    Ok("Shared this week's score and FPS with the friends leaderboard.".into())
}

pub fn fetch() -> Result<Vec<LeaderRow>, String> {
    let response = ureq::get(&format!("{}/api/leaderboard", crate::PRODUCTION_ORIGIN))
        .timeout(std::time::Duration::from_secs(8))
        .call();
    let Ok(response) = response else {
        return Err("Leaderboard offline".into());
    };
    if response.status() != 200 {
        return Err("Leaderboard offline".into());
    }
    let Ok(text) = response.into_string() else {
        return Err("Leaderboard offline".into());
    };
    serde_json::from_str::<LeaderboardPayload>(&text)
        .map(|payload| payload.rows)
        .map_err(|_| "Leaderboard offline".into())
}

pub fn plain_board(result: Result<Vec<LeaderRow>, String>) -> String {
    match result {
        Err(_) => "Leaderboard offline".into(),
        Ok(rows) if rows.is_empty() => "No scores shared yet.".into(),
        Ok(rows) => rows.iter().take(5).map(|row| format!("{} {:.0} FPS", row.display_name, row.avg_fps)).collect::<Vec<_>>().join(", "),
    }
}

#[derive(Deserialize)]
struct LeaderboardPayload {
    rows: Vec<LeaderRow>,
}

pub fn last_session() -> Option<SessionReport> {
    crate::win::logger::load_last_report()
}
