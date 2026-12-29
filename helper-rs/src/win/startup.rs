#![cfg(windows)]

use crate::catalog;
use crate::models::{StartupApp, StartupSnapshot, StartupSnapshotEntry, now_utc};
use crate::win::local_root;
use crate::win::process::run;
use crate::win::registry;
use std::fs;

pub fn list() -> Vec<StartupApp> {
    let mut apps = Vec::new();
    add_run(&mut apps, "HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", "Run", false);
    add_run(&mut apps, "HKLM", r"Software\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", "Run", true);
    add_run(&mut apps, "HKCU", r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32", "Run32", false);
    add_run(&mut apps, "HKLM", r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32", "Run32", true);
    apps.sort_by(|a, b| a.display_name.to_ascii_lowercase().cmp(&b.display_name.to_ascii_lowercase()));
    apps.dedup_by(|a, b| a.id.eq_ignore_ascii_case(&b.id));
    apps
}

fn add_run(apps: &mut Vec<StartupApp>, hive: &str, path: &str, approved: &str, kind: &str, admin: bool) {
    let output = crate::win::process::powershell(
        &format!("(Get-Item '{hive}:\\{path}' -ErrorAction SilentlyContinue).Property"),
        6000,
    );
    for name in output.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let command = registry::get_string(hive, path, name).unwrap_or_default();
        let approved_bytes = registry::get_binary(hive, approved, name);
        let enabled = !is_disabled(approved_bytes.as_deref());
        let mut app = StartupApp {
            id: format!("{hive}:{kind}:{name}"),
            display_name: name.into(),
            command: command.clone(),
            location: format!("{hive} {kind}"),
            source: format!("{hive} {kind}"),
            hive: hive.into(),
            registry_path: path.into(),
            value_name: name.into(),
            kind: kind.into(),
            approved_path: approved.into(),
            approved_name: name.into(),
            enabled,
            requires_admin: admin,
            ..StartupApp::default()
        };
        app.is_protected = catalog::anti_cheat_protected(&format!("{} {}", app.display_name, app.command));
        app.locked = app.is_protected || catalog::startup_locked(&app.display_name, &app.command, "");
        if let Some(label) = catalog::startup_offender(&app.display_name, &app.command) {
            app.display_name = label.into();
            app.is_offender = !app.locked;
        }
        app.keep_by_default = app.locked || catalog::startup_keep_by_default(&app.display_name, &app.command, "");
        apps.push(app);
    }
}

fn is_disabled(value: Option<&[u8]>) -> bool {
    matches!(value.and_then(|v| v.first().copied()), Some(0x03 | 0x07))
}

fn enabled_value() -> Vec<u8> {
    vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
}

fn disabled_value() -> Vec<u8> {
    let mut bytes = vec![0u8; 12];
    bytes[0] = 0x03;
    bytes
}

pub fn set_enabled(app: &StartupApp, enabled: bool) {
    if app.locked {
        return;
    }
    let value = if enabled { enabled_value() } else { disabled_value() };
    registry::set_binary(&app.hive, &app.approved_path, &app.approved_name, &value);
}

pub fn capture() -> StartupSnapshot {
    let mut snapshot = StartupSnapshot { timestamp_utc: now_utc(), entries: Vec::new() };
    for app in list() {
        let previous = registry::get_binary(&app.hive, &app.approved_path, &app.approved_name).map(|b| base64_encode(&b));
        snapshot.entries.push(StartupSnapshotEntry {
            id: app.id,
            display_name: app.display_name,
            kind: app.kind,
            hive: app.hive,
            approved_path: app.approved_path,
            approved_name: app.approved_name,
            previous_approved_base64: previous,
            was_enabled: app.enabled,
            ..StartupSnapshotEntry::default()
        });
    }
    snapshot
}

pub fn save_snapshot(snapshot: &StartupSnapshot) {
    let _ = fs::create_dir_all(local_root());
    let _ = fs::write(local_root().join("startup-snapshot.json"), serde_json::to_string(snapshot).unwrap_or_default());
}

pub fn load_snapshot() -> Option<StartupSnapshot> {
    let text = fs::read_to_string(local_root().join("startup-snapshot.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn restore(snapshot: &StartupSnapshot) {
    for entry in &snapshot.entries {
        if let Some(prev) = &entry.previous_approved_base64 {
            if let Some(bytes) = base64_decode(prev) {
                registry::set_binary(&entry.hive, &entry.approved_path, &entry.approved_name, &bytes);
            }
        } else {
            registry::delete_value(&entry.hive, &entry.approved_path, &entry.approved_name);
        }
    }
}

pub fn load_keep_ids(history_key: &str) -> Vec<String> {
    let text = fs::read_to_string(local_root().join("startup-keep.json")).unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap_or(serde_json::json!({}));
    if value.get("historyKey").and_then(|v| v.as_str()) != Some(history_key) {
        return Vec::new();
    }
    value.get("keepIds").and_then(|v| v.as_array()).map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()).unwrap_or_default()
}

pub fn save_keep_ids(history_key: &str, keep_ids: &[String]) {
    let _ = fs::create_dir_all(local_root());
    let body = serde_json::json!({ "historyKey": history_key, "keepIds": keep_ids });
    let _ = fs::write(local_root().join("startup-keep.json"), body.to_string());
}

pub fn default_keep_ids(apps: &[StartupApp], remembered: &[String]) -> Vec<String> {
    if !remembered.is_empty() {
        let mut ids = remembered.to_vec();
        for app in apps.iter().filter(|a| a.locked) {
            if !ids.iter().any(|id| id.eq_ignore_ascii_case(&app.id)) {
                ids.push(app.id.clone());
            }
        }
        return ids;
    }
    apps.iter().filter(|a| a.keep_by_default || a.locked).map(|a| a.id.clone()).collect()
}

pub fn apply_keep(keep_ids: &[String], is_admin: bool) -> crate::models::FixResult {
    let apps = list();
    let keep: std::collections::HashSet<String> = keep_ids.iter().map(|s| s.to_ascii_lowercase()).collect();
    let to_disable: Vec<_> = apps.iter().filter(|app| app.enabled && !app.locked && !keep.contains(&app.id.to_ascii_lowercase())).cloned().collect();
    if to_disable.is_empty() {
        return crate::models::FixResult { success: true, message: "No startup apps needed to be turned off.".into(), ..Default::default() };
    }
    if to_disable.iter().any(|a| a.requires_admin) && !is_admin {
        return crate::models::FixResult { success: false, message: "Some startup apps need permission to change.".into(), ..Default::default() };
    }
    save_snapshot(&capture());
    for app in &to_disable {
        set_enabled(app, false);
    }
    let names = to_disable.iter().map(|a| a.display_name.clone()).collect::<Vec<_>>().join(", ");
    crate::models::FixResult { success: true, message: format!("Turned off {} startup app(s): {names}. Undo can turn them back on.", to_disable.len()), ..Default::default() }
}

fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as u32;
        let b = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let c = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (a << 16) | (b << 8) | c;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = text.bytes().filter(|b| *b != b'=' && !b.is_ascii_whitespace()).collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        let mut n = 0u32;
        for (i, b) in chunk.iter().enumerate() {
            n |= (val(*b)? as u32) << (18 - 6 * i);
        }
        out.push(((n >> 16) & 255) as u8);
        if chunk.len() > 2 { out.push(((n >> 8) & 255) as u8); }
        if chunk.len() > 3 { out.push((n & 255) as u8); }
    }
    Some(out)
}

pub fn toggle(id: &str, enabled: bool, is_admin: bool) -> crate::models::FixResult {
    let Some(app) = list().into_iter().find(|a| a.id.eq_ignore_ascii_case(id)) else {
        return crate::models::FixResult { success: false, message: "That startup app was not found.".into(), ..Default::default() };
    };
    if app.locked {
        return crate::models::FixResult { success: false, message: format!("{} is locked and was left unchanged.", app.display_name), ..Default::default() };
    }
    if app.requires_admin && !is_admin {
        return crate::models::FixResult { success: false, message: format!("{} needs permission to change.", app.display_name), ..Default::default() };
    }
    save_snapshot(&capture());
    set_enabled(&app, enabled);
    let _ = run;
    crate::models::FixResult {
        success: true,
        message: format!("{} is now {} at startup.", app.display_name, if enabled { "on" } else { "off" }),
        ..Default::default()
    }
}
