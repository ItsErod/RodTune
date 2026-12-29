#![cfg(windows)]

use crate::models::{now_utc, new_id, BackupRecord};
use crate::win::local_root;
use std::fs;
use std::path::PathBuf;

pub fn backups_dir() -> PathBuf {
    let dir = local_root().join("backups");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn save(record: &BackupRecord) {
    let stamp = record.timestamp_utc.replace([':', '-'], "");
    let short = if record.id.len() >= 8 { &record.id[..8] } else { &record.id };
    let file = backups_dir().join(format!("{stamp}-{}-{short}.json", record.fix_id));
    if let Ok(json) = serde_json::to_string_pretty(record) {
        let _ = fs::write(file, json);
    }
}

pub fn list() -> Vec<BackupRecord> {
    let mut items = Vec::new();
    let Ok(entries) = fs::read_dir(backups_dir()) else {
        return items;
    };
    let mut files: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    files.sort();
    files.reverse();
    for file in files {
        if file.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(text) = fs::read_to_string(&file) {
            if let Ok(record) = serde_json::from_str::<BackupRecord>(&text) {
                items.push(record);
            }
        }
    }
    items
}

pub fn latest() -> Option<BackupRecord> {
    list().into_iter().next()
}

pub fn find(id: &str) -> Option<BackupRecord> {
    list().into_iter().find(|b| b.id == id)
}

pub fn new_backup(fix_id: &str, description: &str, requires_admin: bool) -> BackupRecord {
    BackupRecord {
        id: new_id(),
        timestamp_utc: now_utc(),
        fix_id: fix_id.into(),
        description: description.into(),
        requires_admin,
        ..BackupRecord::default()
    }
}
