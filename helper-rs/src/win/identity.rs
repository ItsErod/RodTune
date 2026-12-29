#![cfg(windows)]

use crate::discord;
use crate::names;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

pub static mut LAST_DISCORD_USER_ID: Option<String> = None;

pub fn detect(client_id: Option<&str>) -> (String, String, Option<String>) {
    let mut discord_name = None;
    let mut user_id = None;
    let id = first_client_id(client_id);
    if discord::is_usable_client_id(id.as_deref()) {
        if let Some((name, uid)) = try_discord(id.as_deref().unwrap()) {
            discord_name = name;
            user_id = uid;
        }
    }
    unsafe {
        LAST_DISCORD_USER_ID = user_id.clone();
    }
    let windows_user = std::env::var("USERNAME").ok();
    let pc = std::env::var("COMPUTERNAME").ok();
    let (name, source) = names::resolve(discord_name.as_deref(), None, windows_user.as_deref(), pc.as_deref());
    (name, source, user_id)
}

fn first_client_id(requested: Option<&str>) -> Option<String> {
    for candidate in [requested.map(|s| s.to_string()), std::env::var("RODTUNE_DISCORD_CLIENT_ID").ok(), read_local_config()] {
        if discord::is_usable_client_id(candidate.as_deref()) {
            return candidate.map(|s| s.trim().to_string());
        }
    }
    requested.map(|s| s.to_string())
}

fn read_local_config() -> Option<String> {
    let path = crate::win::local_root().join("config.json");
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value.get("discordClientId")?.as_str().map(|s| s.to_string())
}

fn try_discord(client_id: &str) -> Option<(Option<String>, Option<String>)> {
    let start = Instant::now();
    for i in 0..=9 {
        if start.elapsed() > Duration::from_millis(discord::DEFAULT_TIMEOUT_MS) {
            return None;
        }
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        let Ok(mut pipe) = OpenOptions::new().read(true).write(true).open(&path) else {
            continue;
        };
        let handshake = format!(r#"{{"v":1,"client_id":"{client_id}"}}"#);
        let frame = discord::encode_frame(discord::HANDSHAKE_OPCODE, &handshake);
        if pipe.write_all(&frame).is_err() {
            continue;
        }
        for _ in 0..4 {
            let Some(json) = read_frame(&mut pipe) else { break };
            let name = discord::name_from_ready_json(&json);
            let uid = discord::user_id_from_ready_json(&json);
            if name.is_some() || uid.is_some() {
                return Some((name, uid));
            }
        }
    }
    None
}

fn read_frame(pipe: &mut std::fs::File) -> Option<String> {
    let mut header = [0u8; 8];
    pipe.read_exact(&mut header).ok()?;
    let len = i32::from_le_bytes(header[4..8].try_into().ok()?);
    if !(0..=1_000_000).contains(&len) {
        return None;
    }
    let mut payload = vec![0u8; len as usize];
    if len > 0 {
        pipe.read_exact(&mut payload).ok()?;
    }
    String::from_utf8(payload).ok()
}
