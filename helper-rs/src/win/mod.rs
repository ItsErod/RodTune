#![cfg(windows)]

pub mod audit;
pub mod backup;
pub mod cleanup;
pub mod drivers;
pub mod elevation;
pub mod engine;
pub mod etw_frames;
pub mod fixes;
pub mod gamewatch;
pub mod gpu_bench;
pub mod grok_api;
pub mod http;
pub mod live;
pub mod identity;
pub mod inputlag;
pub mod logger;
pub mod migrate;
pub mod ping;
pub mod pingwatch;
pub mod sensors;
pub mod process;
pub mod profiles;
pub mod recap;
pub mod registry;
pub mod restore;
pub mod scan;
pub mod share;
pub mod startup;
pub mod store;
pub mod trace_setup;
pub mod tray;
pub mod tray_host;
pub mod update;
pub mod usage;
pub mod wmi;

use std::path::PathBuf;

pub fn local_root() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("RodTune")
}

pub fn history_key() -> String {
    let root = local_root();
    let _ = std::fs::create_dir_all(&root);
    let path = root.join("history-key.txt");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if crate::security::history_key_valid(trimmed) {
            return trimmed.to_string();
        }
    }
    let created = crate::security::create_history_key();
    let _ = std::fs::write(&path, &created);
    created
}

pub fn load_saved_name() -> Option<String> {
    let path = local_root().join("display-name.txt");
    let name = std::fs::read_to_string(path).ok()?;
    crate::names::clean_name(Some(name.trim()))
}

pub fn load_theme() -> Option<String> {
    let text = std::fs::read_to_string(local_root().join("theme.txt")).ok()?;
    let theme = text.trim().to_string();
    if theme.is_empty() { None } else { Some(theme) }
}

pub fn save_theme(theme: &str) {
    let _ = std::fs::create_dir_all(local_root());
    let _ = std::fs::write(local_root().join("theme.txt"), theme.trim());
}

pub fn save_name(name: &str) {
    let root = local_root();
    let _ = std::fs::create_dir_all(&root);
    let path = root.join("display-name.txt");
    let trimmed = name.trim();
    if trimmed.is_empty() {
        let _ = std::fs::remove_file(path);
        return;
    }
    let clipped: String = trimmed.chars().take(40).collect();
    let _ = std::fs::write(path, clipped);
}
