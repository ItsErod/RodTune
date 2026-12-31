//! GPU driver watch, known-issues notes, and a rollback attempt.

#![cfg(windows)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DriverWatch {
    pub vendor: String,
    pub installed: String,
    pub latest: String,
    pub update_available: bool,
    pub known_issues: String,
    pub summary: String,
}

pub fn check() -> DriverWatch {
    let report = crate::win::scan::scan();
    let vendor = report.hardware.gpu_vendor.clone();
    let installed = if report.hardware.gpu_driver_display.is_empty() {
        report.hardware.gpu_driver_version.clone()
    } else {
        report.hardware.gpu_driver_display.clone()
    };
    let latest = latest_driver(&vendor).unwrap_or_else(|| "Could not check the vendor site".into());
    let update_available = !latest.starts_with("Could not") && !installed.is_empty() && !latest.contains(&installed) && installed != "Unknown";
    let known_issues = known_issues(&vendor, &installed);
    let summary = if update_available {
        format!("Installed {installed}. A newer {vendor} driver looks available: {latest}.")
    } else {
        format!("Installed {installed}. {known_issues}")
    };
    DriverWatch { vendor, installed, latest, update_available, known_issues, summary }
}

pub fn rollback() -> Result<String, String> {
    let current = check();
    let _ = std::fs::create_dir_all(crate::win::local_root());
    let _ = std::fs::write(
        crate::win::local_root().join("driver-backup.txt"),
        format!("{}|{}", current.vendor, current.installed),
    );
    let output = crate::win::process::run("pnputil", "/enum-drivers", 12000);
    let previous = output
        .lines()
        .filter(|l| l.to_ascii_lowercase().contains("oem") && l.to_ascii_lowercase().contains(".inf"))
        .filter_map(|l| l.split_whitespace().find(|p| p.to_ascii_lowercase().ends_with(".inf")))
        .last()
        .map(|s| s.to_string());
    let Some(inf) = previous else {
        return Err("FPSTune could not find a previous driver package to roll back to. Use Device Manager, Display adapters, Properties, Driver, Roll Back Driver.".into());
    };
    let result = crate::win::process::run("pnputil", &format!("/add-driver {inf} /install"), 20000);
    if result.to_ascii_lowercase().contains("success") || result.to_ascii_lowercase().contains("installed") {
        Ok(format!("Asked Windows to reinstall {inf}. Restart if the display driver asks for it."))
    } else {
        Err(format!("Rollback needs administrator rights or Device Manager. {result}"))
    }
}

fn latest_driver(vendor: &str) -> Option<String> {
    let url = if vendor.eq_ignore_ascii_case("NVIDIA") {
        "https://www.nvidia.com/Download/API/lookupValueSearch.aspx?TypeID=3"
    } else if vendor.eq_ignore_ascii_case("AMD") {
        "https://www.amd.com/en/support/download/drivers.html"
    } else {
        "https://www.intel.com/content/www/us/en/download-center/home.html"
    };
    let body = ureq::get(url).timeout(std::time::Duration::from_secs(8)).call().ok()?.into_string().ok()?;
    extract_version(&body)
}

fn extract_version(body: &str) -> Option<String> {
    let mut best = None;
    for token in body.split(|c: char| !c.is_ascii_digit() && c != '.') {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() >= 2 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) {
            if token.len() >= 5 && token.len() <= 16 {
                best = Some(token.to_string());
            }
        }
    }
    best
}

fn known_issues(vendor: &str, installed: &str) -> String {
    if vendor.eq_ignore_ascii_case("NVIDIA") {
        format!("NVIDIA driver {installed}: if a new branch adds stutter, roll back and wait for the next hotfix. Game Ready notes list per-title issues.")
    } else if vendor.eq_ignore_ascii_case("AMD") {
        format!("AMD driver {installed}: Adrenalin updates can reset Anti-Lag or Radeon Chill. Recheck those after an update.")
    } else {
        format!("Intel driver {installed}: Arc updates sometimes need a reboot before PresentMon-style frame times settle.")
    }
}
