//! Find old games and junk, and move a game to the fastest drive after a tap.

#![cfg(windows)]

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupItem {
    pub kind: String,
    pub path: String,
    pub detail: String,
    pub bytes: u64,
}

pub fn scan_items() -> Vec<CleanupItem> {
    let mut items = Vec::new();
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    add_junk(&mut items, "junk", &PathBuf::from(&local).join("Temp"), "User temp files");
    add_junk(&mut items, "junk", &PathBuf::from(&local).join(r"NVIDIA\DXCache"), "NVIDIA shader cache");
    add_junk(&mut items, "junk", &PathBuf::from(&local).join("D3DSCache"), "DirectX shader cache");
    for root in game_roots() {
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let age_days = age_days(&path);
                if age_days >= 60 {
                    items.push(CleanupItem {
                        kind: "old-game".into(),
                        path: path.to_string_lossy().into(),
                        detail: format!("Last changed about {age_days} days ago"),
                        bytes: folder_size(&path),
                    });
                }
            }
        }
    }
    items
}

pub fn clean_junk(path: &str) -> Result<String, String> {
    let p = PathBuf::from(path);
    if !is_safe_junk(&p) {
        return Err("FPSTune only cleans known junk folders.".into());
    }
    let backup = crate::win::local_root().join("cleanup-backup").join(p.file_name().unwrap_or_default());
    let _ = fs::create_dir_all(backup.parent().unwrap());
    if backup.exists() {
        let _ = fs::remove_dir_all(&backup);
    }
    copy_dir(&p, &backup)?;
    clear_dir(&p)?;
    Ok(format!("Moved junk from {path} into an FPSTune backup. Undo restores it."))
}

pub fn undo_junk(path: &str) -> Result<String, String> {
    let p = PathBuf::from(path);
    let backup = crate::win::local_root().join("cleanup-backup").join(p.file_name().unwrap_or_default());
    if !backup.exists() {
        return Err("No junk backup is saved.".into());
    }
    copy_dir(&backup, &p)?;
    Ok(format!("Restored {path}."))
}

pub fn fastest_drive() -> String {
    let report = crate::win::scan::scan();
    let mut best = report
        .hardware
        .drives
        .iter()
        .filter(|d| d.free_gb > 20.0)
        .max_by(|a, b| score_drive(a).partial_cmp(&score_drive(b)).unwrap_or(std::cmp::Ordering::Equal));
    if best.is_none() {
        best = report.hardware.drives.first();
    }
    best.map(|d| d.letter.clone()).unwrap_or_else(|| "C:".into())
}

pub fn move_game(path: &str) -> Result<String, String> {
    let src = PathBuf::from(path);
    if !src.is_dir() {
        return Err("That game folder was not found.".into());
    }
    let drive = fastest_drive();
    if path.to_ascii_uppercase().starts_with(&drive.to_ascii_uppercase()) {
        return Err("That game is already on the fastest drive.".into());
    }
    let name = src.file_name().ok_or_else(|| "Bad game path".to_string())?;
    let dest = PathBuf::from(format!("{drive}\\FPSTuneGames")).join(name);
    let _ = fs::create_dir_all(dest.parent().unwrap());
    copy_dir(&src, &dest)?;
    let stamp = crate::win::local_root().join("move-backup.txt");
    let _ = fs::write(stamp, format!("{}|{}", src.display(), dest.display()));
    fs::remove_dir_all(&src).map_err(|e| e.to_string())?;
    junction(&src, &dest)?;
    Ok(format!("Moved the game to {drive} and left a shortcut folder in the old place. Undo moves it back."))
}

pub fn undo_move() -> Result<String, String> {
    let text = fs::read_to_string(crate::win::local_root().join("move-backup.txt")).map_err(|_| "No move backup is saved.".to_string())?;
    let mut parts = text.trim().split('|');
    let src = PathBuf::from(parts.next().unwrap_or(""));
    let dest = PathBuf::from(parts.next().unwrap_or(""));
    if src.as_os_str().is_empty() || dest.as_os_str().is_empty() {
        return Err("The move backup is incomplete.".into());
    }
    let _ = fs::remove_dir(&src);
    copy_dir(&dest, &src)?;
    let _ = fs::remove_dir_all(&dest);
    Ok(format!("Moved the game back to {}.", src.display()))
}

fn score_drive(drive: &crate::models::DriveInfoSnapshot) -> f32 {
    let media = if drive.media_type.eq_ignore_ascii_case("NVMe") {
        3.0
    } else if drive.media_type.eq_ignore_ascii_case("SSD") {
        2.0
    } else {
        1.0
    };
    media * 1000.0 + drive.free_gb as f32
}

fn game_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let steam = crate::win::registry::get_string("HKCU", r"Software\Valve\Steam", "SteamPath")
        .unwrap_or_else(|| r"C:\Program Files (x86)\Steam".into());
    roots.push(PathBuf::from(steam.replace('/', "\\")).join(r"steamapps\common"));
    for path in [r"C:\Program Files\Epic Games", r"C:\Riot Games", r"C:\XboxGames"] {
        roots.push(PathBuf::from(path));
    }
    roots
}

fn add_junk(items: &mut Vec<CleanupItem>, kind: &str, path: &Path, detail: &str) {
    if path.exists() {
        items.push(CleanupItem {
            kind: kind.into(),
            path: path.to_string_lossy().into(),
            detail: detail.into(),
            bytes: folder_size(path),
        });
    }
}

fn is_safe_junk(path: &Path) -> bool {
    let text = path.to_string_lossy().to_ascii_lowercase();
    text.ends_with("\\temp") || text.ends_with("\\dxcache") || text.ends_with("\\d3dscache")
}

fn age_days(path: &Path) -> u64 {
    let Ok(meta) = fs::metadata(path) else { return 0 };
    let Ok(modified) = meta.modified() else { return 0 };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let then = modified.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    now.saturating_sub(then) / 86400
}

fn folder_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = fs::read_dir(path) else { return 0 };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total = total.saturating_add(folder_size(&p));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

fn copy_dir(src: &Path, dest: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let to = dest.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn clear_dir(path: &Path) -> Result<(), String> {
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        if p.is_dir() {
            fs::remove_dir_all(p).map_err(|e| e.to_string())?;
        } else {
            fs::remove_file(p).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn junction(link: &Path, target: &Path) -> Result<(), String> {
    let output = crate::win::process::run(
        "cmd",
        &format!("/C mklink /J \"{}\" \"{}\"", link.display(), target.display()),
        8000,
    );
    if link.exists() {
        Ok(())
    } else {
        Err(format!("Could not leave a shortcut folder. {output}"))
    }
}
