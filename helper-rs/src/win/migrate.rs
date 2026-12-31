#![cfg(windows)]

use crate::win::local_root;
use crate::win::registry;
use std::fs;
use std::path::PathBuf;

pub fn migrate_from_v2() {
    let root = local_root();
    let _ = fs::create_dir_all(&root);
    migrate_startup();
    cleanup_old_binaries();
    let marker = root.join("migrated-v3.txt");
    if !marker.exists() {
        let _ = fs::write(marker, crate::VERSION);
    }
}

fn migrate_startup() {
    let old = registry::get_string("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "RodTune");
    let current = registry::get_string("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "FPSTune");
    if current.is_none() {
        if let Ok(exe) = std::env::current_exe() {
            if old.is_some() {
                registry::set_string(
                    "HKCU",
                    r"Software\Microsoft\Windows\CurrentVersion\Run",
                    "FPSTune",
                    &format!("\"{}\" --no-browser --tray", exe.display()),
                );
            }
        }
    }
    if old.is_some() {
        registry::delete_value("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "RodTune");
    }
}

fn cleanup_old_binaries() {
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("exe.old");
        let _ = fs::remove_file(old);
        if let Some(dir) = exe.parent() {
            let _ = fs::remove_file(dir.join("RodTune-Helper.exe"));
            let _ = fs::remove_file(dir.join("RodTune-Helper.exe.old"));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let legacy = PathBuf::from(local).join("RodTune-Helper.exe");
        let _ = fs::remove_file(legacy);
    }
}

pub fn carried_history_present() -> bool {
    local_root().join("backups").exists() || local_root().join("history-key.txt").exists()
}
