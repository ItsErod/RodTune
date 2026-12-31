#![cfg(windows)]

use crate::history_log::HistoryEntry;
use crate::settings::AppSettings;
use crate::win::local_root;
use std::fs;
use std::path::PathBuf;

pub fn settings_path() -> PathBuf {
    local_root().join("settings.json")
}

pub fn history_path() -> PathBuf {
    local_root().join("fix-history.json")
}

pub fn load_settings() -> AppSettings {
    let Ok(text) = fs::read_to_string(settings_path()) else {
        return AppSettings::default();
    };
    serde_json::from_str::<AppSettings>(&text)
        .unwrap_or_default()
        .sanitize()
}

pub fn save_settings(settings: &AppSettings) {
    let _ = fs::create_dir_all(local_root());
    if let Ok(json) = serde_json::to_string_pretty(&settings.clone().sanitize()) {
        let _ = fs::write(settings_path(), json);
    }
}

pub fn load_history() -> Vec<HistoryEntry> {
    let Ok(text) = fs::read_to_string(history_path()) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_history(entries: &[HistoryEntry]) {
    let _ = fs::create_dir_all(local_root());
    if let Ok(json) = serde_json::to_string_pretty(entries) {
        let _ = fs::write(history_path(), json);
    }
}

pub fn push_history(entry: HistoryEntry) {
    let mut items = load_history();
    items.insert(0, entry);
    if items.len() > 200 {
        items.truncate(200);
    }
    save_history(&items);
}
