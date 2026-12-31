#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    {
        if let Err(err) = install() {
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
    let payload = dir.join("FPSTune.exe");
    if !payload.exists() {
        return Err("FPSTune.exe must sit next to FPSTune-Setup.exe.".into());
    }
    let dest_dir = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into())).join("FPSTune");
    std::fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
    let dest = dest_dir.join("FPSTune.exe");
    std::fs::copy(&payload, &dest).map_err(|e| e.to_string())?;
    create_shortcut(&dest)?;
    let _ = std::process::Command::new(&dest).spawn();
    Ok(())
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
