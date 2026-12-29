#![cfg(windows)]

use crate::analyzer::AuditInput;
use crate::models::ScanReport;
use crate::win::process::{powershell, run};

pub fn collect(report: &ScanReport) -> AuditInput {
    let mut input = AuditInput::default();
    let explorer = run("tasklist", "/FI IMAGENAME eq explorer.exe /FO CSV /NH", 5000);
    input.taskbar_ok = Some(explorer.to_ascii_lowercase().contains("explorer.exe"));
    input.start_menu_ok = input.taskbar_ok;
    let disabled = powershell("(Get-NetAdapter | Where-Object { $_.Status -eq 'Disabled' } | Measure-Object).Count", 8000);
    input.adapter_disabled = disabled.trim().parse::<i32>().unwrap_or(0) > 0
        && powershell("(Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | Measure-Object).Count", 8000).trim() == "0";
    input.dns_looks_bad = report.network.dns_servers.is_empty();
    let smart = powershell("Get-PhysicalDisk | Select-Object FriendlyName, HealthStatus, OperationalStatus | ConvertTo-Csv -NoTypeInformation", 8000);
    for line in smart.lines().skip(1) {
        let lower = line.to_ascii_lowercase();
        if lower.contains("unhealthy") || lower.contains("warning") || lower.contains("pred fail") {
            input.smart_warning = true;
            input.smart_detail = format!("A drive reported: {}", line.trim_matches('"'));
            break;
        }
    }
    if let Some(system) = report.hardware.drives.iter().find(|d| d.is_system_drive) {
        let _ = system;
    }
    input.vc_redist_ok = Some(vc_present());
    input.directx_ok = Some(std::path::Path::new(r"C:\Windows\System32\d3d11.dll").exists());
    input.dotnet_ok = Some(dotnet_present());
    input.pending_reboot = pending_reboot();
    let audio = powershell("(Get-Service Audiosrv -ErrorAction SilentlyContinue).Status", 5000);
    input.audio_ok = Some(audio.trim().eq_ignore_ascii_case("Running"));
    let time = run("w32tm", "/query /status", 6000);
    input.time_sync_ok = Some(!time.to_ascii_lowercase().contains("error") && !time.trim().is_empty());
    input.system_files_hint = None;
    input
}

fn vc_present() -> bool {
    std::path::Path::new(r"C:\Windows\System32\vcruntime140.dll").exists()
        || std::path::Path::new(r"C:\Windows\SysWOW64\vcruntime140.dll").exists()
}

fn dotnet_present() -> bool {
    let out = run("dotnet", "--list-runtimes", 6000);
    out.contains("Microsoft.NETCore.App") || out.contains("Microsoft.WindowsDesktop.App") || std::path::Path::new(r"C:\Program Files\dotnet").exists()
}

fn pending_reboot() -> bool {
    crate::win::registry::get_dword("HKLM", r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired", "Dummy").is_some()
        || std::path::Path::new(r"C:\Windows\WinSxS\pending.xml").exists()
        || crate::win::registry::get_string("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager", "PendingFileRenameOperations").is_some()
}
