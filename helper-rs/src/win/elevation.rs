#![cfg(windows)]

use std::os::windows::process::CommandExt;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub fn is_administrator() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

pub fn run_elevated(arguments: &str) -> i32 {
    let exe = std::env::current_exe().ok();
    let Some(exe) = exe else { return 1 };
    let status = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "Start-Process -FilePath '{}' -ArgumentList '{}' -Verb RunAs -Wait -PassThru | ForEach-Object {{ exit $_.ExitCode }}",
                exe.display(),
                arguments.replace('\'', "''")
            ),
        ])
        .creation_flags(0x08000000)
        .status();
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(_) => 1223,
    }
}

pub fn read_elevated_result(code: i32) -> crate::models::FixResult {
    if code == 1223 {
        return crate::models::FixResult {
            success: false,
            message: "The permission prompt was cancelled. Nothing was changed.".into(),
            ..Default::default()
        };
    }
    let path = std::env::temp_dir().join("RodTune").join("last-fix-result.json");
    if let Ok(text) = std::fs::read_to_string(path) {
        if let Ok(result) = serde_json::from_str::<crate::models::FixResult>(&text) {
            return result;
        }
    }
    crate::models::FixResult {
        success: code == 0,
        message: if code == 0 { "Done.".into() } else { "The permission step did not finish.".into() },
        ..Default::default()
    }
}

pub fn write_cli_result(result: &crate::models::FixResult) {
    let dir = std::env::temp_dir().join("RodTune");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string(result) {
        let _ = std::fs::write(dir.join("last-fix-result.json"), json);
    }
    println!("{}", result.message);
}
