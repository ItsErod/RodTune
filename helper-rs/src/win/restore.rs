#![cfg(windows)]

use crate::win::process::powershell;

pub fn create_restore_point(label: &str) -> Result<String, String> {
    let safe = label.replace('\'', "''");
    let script = format!(
        "$ErrorActionPreference='Stop'; try {{ Checkpoint-Computer -Description '{safe}' -RestorePointType MODIFY_SETTINGS; 'ok' }} catch {{ $_.Exception.Message }}"
    );
    let output = powershell(&script, 120000);
    let trimmed = output.trim();
    if trimmed.eq_ignore_ascii_case("ok") || trimmed.to_ascii_lowercase().contains("ok") {
        return Ok(format!("Restore point created: {label}"));
    }
    if trimmed.is_empty() {
        return Err("Windows did not create a restore point. Per-fix Undo backups are still saved.".into());
    }
    Err(format!("Restore point was not created. {trimmed}"))
}

pub fn restart_to_firmware() -> Result<(), String> {
    let status = std::process::Command::new("shutdown")
        .args(["/r", "/fw", "/t", "3", "/c", "FPSTune is restarting into BIOS. Save your work."])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Windows did not accept the Restart to BIOS request.".into())
    }
}
