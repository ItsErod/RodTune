#![cfg(windows)]

use crate::update;
use crate::VERSION;
use serde::Serialize;
use std::sync::Mutex;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub state: String,
    pub message: String,
}

static LAST: Mutex<Option<UpdateStatus>> = Mutex::new(None);

pub fn last_status() -> UpdateStatus {
    LAST.lock().ok().and_then(|g| g.clone()).unwrap_or(UpdateStatus {
        current_version: VERSION.into(),
        latest_version: None,
        state: "unknown".into(),
        message: "FPSTune has not checked for an update yet.".into(),
    })
}

pub fn check(allow_install: bool, busy: bool) -> UpdateStatus {
    let mut status = UpdateStatus {
        current_version: VERSION.into(),
        latest_version: None,
        state: "unknown".into(),
        message: String::new(),
    };
    let response = ureq::get(update::LATEST_RELEASE_API)
        .set("User-Agent", "FPSTune")
        .set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(4))
        .call();
    let Ok(response) = response else {
        status.state = "unavailable".into();
        status.message = "Could not check for an update.".into();
        store(status.clone());
        return status;
    };
    let Ok(text) = response.into_string() else {
        status.state = "unavailable".into();
        status.message = "Could not check for an update.".into();
        store(status.clone());
        return status;
    };
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(&text) else {
        status.state = "unavailable".into();
        status.message = "Could not read the update info.".into();
        store(status.clone());
        return status;
    };
    let tag = doc.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    status.latest_version = Some(tag.trim_start_matches(['v', 'V']).to_string());
    if !update::is_newer(VERSION, status.latest_version.as_deref().unwrap_or("")) {
        status.state = "current".into();
        status.message = "FPSTune is up to date.".into();
        store(status.clone());
        return status;
    }
    status.state = "available".into();
    status.message = format!("A newer FPSTune ({}) is ready.", status.latest_version.clone().unwrap_or_default());
    if !allow_install || busy {
        if busy {
            status.message = "A newer FPSTune is ready after the current scan or fix finishes.".into();
        }
        store(status.clone());
        return status;
    }
    let exe_url = find_asset(&doc, crate::brand::EXE_FILE_NAME).or_else(|| find_asset(&doc, "RodTune-Helper.exe"));
    let hash_url = find_asset(&doc, crate::brand::EXE_HASH_FILE_NAME).or_else(|| find_asset(&doc, "RodTune-Helper.exe.sha256"));
    let (Some(exe_url), Some(hash_url)) = (exe_url, hash_url) else {
        status.state = "failed".into();
        status.message = "The latest release is missing a helper download or hash file.".into();
        store(status.clone());
        return status;
    };
    if !update::is_allowed_download_url(&exe_url) || !update::is_allowed_download_url(&hash_url) {
        status.state = "failed".into();
        status.message = "The update download address was not allowed.".into();
        store(status.clone());
        return status;
    }
    if download_and_swap(&exe_url, &hash_url) {
        status.state = "restarting".into();
        status.message = format!("Updating FPSTune to {}.", status.latest_version.clone().unwrap_or_default());
    } else {
        status.state = "failed".into();
        status.message = "The update failed. Still running the current version.".into();
    }
    store(status.clone());
    status
}

fn store(status: UpdateStatus) {
    if let Ok(mut guard) = LAST.lock() {
        *guard = Some(status);
    }
}

fn find_asset(doc: &serde_json::Value, name: &str) -> Option<String> {
    doc.get("assets")?.as_array()?.iter().find_map(|asset| {
        if asset.get("name")?.as_str()? == name {
            asset.get("browser_download_url")?.as_str().map(|s| s.to_string())
        } else {
            None
        }
    })
}

fn download_and_swap(exe_url: &str, hash_url: &str) -> bool {
    let Ok(current) = std::env::current_exe() else { return false };
    let hash_text = download_text(hash_url);
    let Some(bytes) = download_bytes(exe_url) else { return false };
    let Some(hash_text) = hash_text else { return false };
    if !update::hash_matches(&bytes, &hash_text) {
        return false;
    }
    let temp = current.with_extension("exe.new");
    let old = current.with_extension("exe.old");
    if std::fs::write(&temp, bytes).is_err() {
        return false;
    }
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(&current, &old).is_err() {
        let _ = std::fs::remove_file(&temp);
        return false;
    }
    if std::fs::rename(&temp, &current).is_err() {
        let _ = std::fs::rename(&old, &current);
        return false;
    }
    let _ = std::process::Command::new(&current).arg("--no-browser").spawn();
    std::process::exit(0);
}

fn download_bytes(url: &str) -> Option<Vec<u8>> {
    if !update::is_allowed_download_url(url) {
        return None;
    }
    let response = ureq::get(url).set("User-Agent", "FPSTune").timeout(std::time::Duration::from_secs(30)).call().ok()?;
    let mut bytes = Vec::new();
    response.into_reader().read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

fn download_text(url: &str) -> Option<String> {
    let bytes = download_bytes(url)?;
    String::from_utf8(bytes).ok()
}

use std::io::Read;
