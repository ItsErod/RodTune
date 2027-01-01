#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    {
        let uninstall = std::env::args().any(|arg| arg == "--uninstall");
        let result = if uninstall { uninstall_trace() } else { install() };
        if let Err(err) = result {
            attach_console();
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

#[cfg(windows)]
fn install() -> Result<(), String> {
    let src = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = src.parent().ok_or("Setup folder missing.")?;
    let dest_dir = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into())).join("FPSTune");
    std::fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
    let dest = dest_dir.join("FPSTune.exe");
    let sibling = dir.join("FPSTune.exe");
    if sibling.exists() {
        std::fs::copy(&sibling, &dest).map_err(|e| e.to_string())?;
    } else {
        download_payload(&dest)?;
    }
    create_shortcut(&dest)?;
    let _ = std::process::Command::new(&dest).arg("--setup-trace").status();
    let _ = std::process::Command::new(&dest).spawn();
    Ok(())
}

#[cfg(windows)]
fn uninstall_trace() -> Result<(), String> {
    let dest = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()))
        .join("FPSTune")
        .join("FPSTune.exe");
    if dest.exists() {
        let status = std::process::Command::new(&dest).arg("--undo-trace").status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Could not undo the frame trace setup.".into());
        }
    }
    Ok(())
}

#[cfg(windows)]
fn download_payload(dest: &std::path::Path) -> Result<(), String> {
    let exe_url = "https://github.com/ItsErod/RodTune/releases/latest/download/FPSTune.exe";
    let hash_url = "https://github.com/ItsErod/RodTune/releases/latest/download/FPSTune.exe.sha256";
    let bytes = download_bytes(exe_url)?;
    let hash_text = String::from_utf8(download_bytes(hash_url)?).map_err(|e| e.to_string())?;
    if !hash_matches(&bytes, &hash_text) {
        return Err("The downloaded FPSTune.exe did not match its published hash.".into());
    }
    std::fs::write(dest, bytes).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(windows)]
fn download_bytes(url: &str) -> Result<Vec<u8>, String> {
    let response = ureq::get(url)
        .set("User-Agent", "FPSTune-Setup")
        .timeout(std::time::Duration::from_secs(60))
        .call()
        .map_err(|e| format!("Could not download FPSTune. {e}"))?;
    let mut bytes = Vec::new();
    use std::io::Read;
    response.into_reader().read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.is_empty() {
        return Err("The FPSTune download was empty.".into());
    }
    Ok(bytes)
}

#[cfg(windows)]
fn hash_matches(bytes: &[u8], expected: &str) -> bool {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    let actual = hex::encode(digest);
    actual.eq_ignore_ascii_case(expected.trim())
}

#[cfg(windows)]
fn create_shortcut(exe: &std::path::Path) -> Result<(), String> {
    let start = std::env::var("APPDATA").unwrap_or_default();
    let link = std::path::PathBuf::from(start).join(r"Microsoft\Windows\Start Menu\Programs\FPSTune.lnk");
    let script = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath = '{}'; $s.WorkingDirectory = '{}'; $s.Save()",
        link.display(),
        exe.display(),
        exe.parent().unwrap_or(exe).display()
    );
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err("Could not create the Start menu shortcut.".into()) }
}

fn attach_console() {
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
}
