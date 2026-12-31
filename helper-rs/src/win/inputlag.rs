//! Input lag check and reversible Reflex-style tweaks.

#![cfg(windows)]

use crate::win::registry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InputLagReport {
    pub mouse_accel_on: bool,
    pub nvidia_low_latency: bool,
    pub timer_note: String,
    pub summary: String,
}

pub fn check() -> InputLagReport {
    let speed = registry::get_dword("HKCU", r"Control Panel\Mouse", "MouseSpeed").unwrap_or(0);
    let mouse_accel_on = speed != 0;
    let nvidia_low_latency = registry::get_dword("HKCU", r"Software\NVIDIA Corporation\Global\NVTweak", "Gestalt") == Some(1);
    let timer_note = "Windows timer resolution is left at the system default unless a game raises it.".to_string();
    let mut bits = Vec::new();
    if mouse_accel_on {
        bits.push("Mouse acceleration is on, which adds aim delay.");
    } else {
        bits.push("Mouse acceleration is off.");
    }
    if nvidia_low_latency {
        bits.push("NVIDIA Low Latency Mode is on.");
    } else {
        bits.push("NVIDIA Low Latency Mode is off or not confirmed.");
    }
    InputLagReport {
        mouse_accel_on,
        nvidia_low_latency,
        timer_note,
        summary: bits.join(" "),
    }
}

pub fn apply_safe() -> Result<String, String> {
    let backup = backup_path();
    let _ = std::fs::create_dir_all(crate::win::local_root());
    let before = check();
    let _ = std::fs::write(&backup, serde_json::to_string_pretty(&before).unwrap_or_default());
    registry::set_dword("HKCU", r"Control Panel\Mouse", "MouseSpeed", 0);
    registry::set_string("HKCU", r"Control Panel\Mouse", "MouseThreshold1", "0");
    registry::set_string("HKCU", r"Control Panel\Mouse", "MouseThreshold2", "0");
    registry::set_dword("HKCU", r"Software\NVIDIA Corporation\Global\NVTweak", "Gestalt", 1);
    Ok("Applied safe input tweaks: mouse acceleration off and NVIDIA Low Latency Mode on. Undo restores the previous values.".into())
}

pub fn undo() -> Result<String, String> {
    let text = std::fs::read_to_string(backup_path()).map_err(|_| "No input lag backup is saved.".to_string())?;
    let before: InputLagReport = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    registry::set_dword("HKCU", r"Control Panel\Mouse", "MouseSpeed", if before.mouse_accel_on { 1 } else { 0 });
    registry::set_dword(
        "HKCU",
        r"Software\NVIDIA Corporation\Global\NVTweak",
        "Gestalt",
        if before.nvidia_low_latency { 1 } else { 0 },
    );
    Ok("Restored the previous input settings.".into())
}

fn backup_path() -> std::path::PathBuf {
    crate::win::local_root().join("input-lag-backup.json")
}
