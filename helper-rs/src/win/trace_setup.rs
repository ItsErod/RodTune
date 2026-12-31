//! Lets a normal user record DXGI frame times without running the tray as admin.
//! Setup adds the account to Performance Log Users and installs an on-demand
//! elevated trace task. Uninstall reverses both changes.

#![cfg(windows)]

use crate::win::elevation;
use crate::win::local_root;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const TASK_NAME: &str = "FPSTuneFrameTrace";
const GROUP_NAME: &str = "Performance Log Users";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SetupRecord {
    added_group: bool,
    task_installed: bool,
    declined: bool,
    sign_out_needed: bool,
}

pub fn setup_record_path() -> PathBuf {
    local_root().join("trace-setup.json")
}

pub fn frames_path() -> PathBuf {
    local_root().join("trace-frames.bin")
}

pub fn pid_path() -> PathBuf {
    local_root().join("trace-pid.txt")
}

pub fn stop_path() -> PathBuf {
    local_root().join("trace-stop.txt")
}

pub fn ensure_from_tray() {
    if can_start_trace() || task_installed() {
        return;
    }
    let record = load_record();
    if record.declined {
        return;
    }
    let _ = std::thread::spawn(|| {
        let code = if elevation::is_administrator() {
            match apply_setup() {
                Ok(_) => 0,
                Err(_) => 1,
            }
        } else {
            elevation::run_elevated("--setup-trace")
        };
        if code != 0 {
            let mut record = load_record();
            record.declined = code == 1223;
            save_record(&record);
        }
    });
}

pub fn apply_setup() -> Result<String, String> {
    let mut record = load_record();
    let user = current_user();
    if !user_in_perf_group(&user) {
        let output = crate::win::process::run("net", &format!("localgroup \"{GROUP_NAME}\" \"{user}\" /add"), 8000);
        if user_in_perf_group(&user) || output.to_ascii_lowercase().contains("success") || output.trim().is_empty() {
            record.added_group = true;
            record.sign_out_needed = !token_has_perf_group();
        } else {
            return Err(format!("Could not add this account to Performance Log Users. {output}"));
        }
    }
    install_task()?;
    record.task_installed = true;
    record.declined = false;
    save_record(&record);
    Ok(plain_setup_message(&record))
}

pub fn undo_setup() -> Result<String, String> {
    let record = load_record();
    let _ = crate::win::process::run("schtasks", &format!("/Delete /TN {TASK_NAME} /F"), 8000);
    if record.added_group {
        let user = current_user();
        let _ = crate::win::process::run("net", &format!("localgroup \"{GROUP_NAME}\" \"{user}\" /delete"), 8000);
    }
    let _ = fs::remove_file(setup_record_path());
    Ok("Removed the frame trace task and undid the Performance Log Users change FPSTune made.".into())
}

fn plain_setup_message(record: &SetupRecord) -> String {
    if record.sign_out_needed || (record.added_group && !token_has_perf_group()) {
        "FPSTune added this Windows account to Performance Log Users. That group change takes effect after you sign out and sign back in. You do not need to sign out to get frame times now, because FPSTune uses a small Windows task to start the trace.".into()
    } else {
        "Frame times can be recorded without running FPSTune as admin.".into()
    }
}

pub fn user_message() -> Option<String> {
    let record = load_record();
    if record.added_group && !token_has_perf_group() {
        Some(plain_setup_message(&record))
    } else if record.declined {
        Some("Windows needs one approval so FPSTune can record frame times. The tray itself stays a normal app.".into())
    } else {
        None
    }
}

pub fn task_installed() -> bool {
    let output = crate::win::process::run("schtasks", &format!("/Query /TN {TASK_NAME}"), 4000);
    output.to_ascii_lowercase().contains(&TASK_NAME.to_ascii_lowercase())
}

pub fn start_helper_task() -> bool {
    let _ = fs::create_dir_all(local_root());
    let _ = fs::remove_file(stop_path());
    let _ = fs::write(frames_path(), []);
    let output = crate::win::process::run("schtasks", &format!("/Run /TN {TASK_NAME}"), 5000);
    output.to_ascii_lowercase().contains("success") || output.to_ascii_lowercase().contains("running")
}

pub fn request_helper_stop() {
    let _ = fs::write(stop_path(), "stop");
}

pub fn can_start_trace() -> bool {
    crate::win::etw_frames::probe_start()
}

fn install_task() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let user = current_user();
    let script = format!(
        "$action = New-ScheduledTaskAction -Execute '{}' -Argument '--trace-helper'; $principal = New-ScheduledTaskPrincipal -UserId '{}' -RunLevel Highest -LogonType Interactive; Register-ScheduledTask -TaskName '{}' -Action $action -Principal $principal -Force | Out-Null",
        exe.display().to_string().replace('\'', "''"),
        user.replace('\'', "''"),
        TASK_NAME
    );
    let output = crate::win::process::powershell(&script, 12000);
    if task_installed() {
        Ok(())
    } else {
        Err(format!("Could not install the frame trace task. {output}"))
    }
}

fn current_user() -> String {
    let domain = std::env::var("USERDOMAIN").unwrap_or_default();
    let name = std::env::var("USERNAME").unwrap_or_default();
    if domain.is_empty() { name } else { format!("{domain}\\{name}") }
}

fn user_in_perf_group(user: &str) -> bool {
    let output = crate::win::process::run("net", &format!("localgroup \"{GROUP_NAME}\""), 6000);
    let needle = user.rsplit('\\').next().unwrap_or(user).to_ascii_lowercase();
    output.lines().any(|line| line.to_ascii_lowercase().contains(&needle))
}

fn token_has_perf_group() -> bool {
    let output = crate::win::process::run("whoami", "/groups", 4000);
    output.to_ascii_lowercase().contains("performance log users")
}

fn load_record() -> SetupRecord {
    fs::read_to_string(setup_record_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_record(record: &SetupRecord) {
    let _ = fs::create_dir_all(local_root());
    if let Ok(json) = serde_json::to_string_pretty(record) {
        let _ = fs::write(setup_record_path(), json);
    }
}
