//! Apply and undo recommended game configs. Original files are copied first.

#![cfg(windows)]

use crate::profiles::{self, GameProfile};
use std::fs;
use std::path::{Path, PathBuf};

pub fn apply(id: &str) -> Result<String, String> {
    let path = config_path(id).ok_or_else(|| format!("FPSTune could not find the {id} config file."))?;
    backup_file(id, &path)?;
    let text = fs::read_to_string(&path).unwrap_or_default();
    let next = match id {
        "fortnite" => profiles::apply_ini_keys(&text, profiles::fortnite_keys()),
        "valorant" => profiles::apply_ini_keys(&text, profiles::valorant_keys()),
        "overwatch" => profiles::apply_ini_keys(&text, profiles::overwatch_keys()),
        "cs2" => profiles::apply_cs2_keys(&text, profiles::cs2_keys()),
        _ => return Err("Unknown game profile.".into()),
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&path, next).map_err(|e| e.to_string())?;
    Ok(format!("Applied the {id} profile. Undo restores the original file."))
}

pub fn undo(id: &str) -> Result<String, String> {
    let path = config_path(id).ok_or_else(|| format!("FPSTune could not find the {id} config file."))?;
    let backup = backup_path(id);
    if !backup.exists() {
        return Err("No profile backup is saved for this game.".into());
    }
    fs::copy(&backup, &path).map_err(|e| e.to_string())?;
    Ok(format!("Restored the original {id} config."))
}

pub fn list() -> &'static [GameProfile] {
    profiles::PROFILES
}

fn backup_file(id: &str, path: &Path) -> Result<(), String> {
    let dest = backup_path(id);
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if path.exists() {
        fs::copy(path, dest).map_err(|e| e.to_string())?;
    } else if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
        fs::write(path, "").map_err(|e| e.to_string())?;
        fs::write(dest, "").map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn backup_path(id: &str) -> PathBuf {
    crate::win::local_root().join("profile-backups").join(format!("{id}.bak"))
}

fn config_path(id: &str) -> Option<PathBuf> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let docs = std::env::var("USERPROFILE").ok()?;
    match id {
        "fortnite" => Some(PathBuf::from(local).join(r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini")),
        "valorant" => Some(PathBuf::from(local).join(r"VALORANT\Saved\Config\WindowsClient\GameUserSettings.ini")),
        "overwatch" => Some(PathBuf::from(&docs).join(r"Documents\Overwatch\Settings\Settings_v0.ini")),
        "cs2" => find_cs2_video(),
        _ => None,
    }
}

fn find_cs2_video() -> Option<PathBuf> {
    let steam = crate::win::registry::get_string("HKCU", r"Software\Valve\Steam", "SteamPath")
        .unwrap_or_else(|| r"C:\Program Files (x86)\Steam".into());
    let userdata = PathBuf::from(steam.replace('/', "\\")).join("userdata");
    let Ok(users) = fs::read_dir(userdata) else { return None };
    for user in users.flatten() {
        let candidate = user.path().join(r"730\local\cfg\cs2_video.txt");
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}
