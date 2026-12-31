//! Ping spike log from the last session, plus a DNS resolver benchmark.

#![cfg(windows)]

use crate::session::SessionReport;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsResult {
    pub name: String,
    pub server: String,
    pub ms: Option<f32>,
}

pub fn last_session_network() -> Option<SessionReport> {
    crate::win::logger::load_last_report()
}

pub fn benchmark_dns() -> Vec<DnsResult> {
    let servers = [
        ("Cloudflare", "1.1.1.1"),
        ("Google", "8.8.8.8"),
        ("Quad9", "9.9.9.9"),
        ("OpenDNS", "208.67.222.222"),
    ];
    let mut out = Vec::new();
    for (name, server) in servers {
        out.push(DnsResult {
            name: name.into(),
            server: server.into(),
            ms: lookup_ms(server),
        });
    }
    out.sort_by(|a, b| a.ms.partial_cmp(&b.ms).unwrap_or(std::cmp::Ordering::Equal));
    out
}

pub fn best_dns(results: &[DnsResult]) -> Option<&DnsResult> {
    results.iter().find(|r| r.ms.is_some())
}

pub fn apply_dns(server: &str) -> Result<String, String> {
    let current = crate::win::process::powershell(
        "Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object { $_.ServerAddresses } | Select-Object -First 1 | ForEach-Object { $_.InterfaceAlias + '|' + ($_.ServerAddresses -join ',') }",
        6000,
    );
    let line = current.lines().next().unwrap_or("").trim();
    let _ = std::fs::create_dir_all(crate::win::local_root());
    let _ = std::fs::write(crate::win::local_root().join("dns-backup.txt"), line);
    let alias = line.split('|').next().unwrap_or("").trim();
    if alias.is_empty() {
        return Err("FPSTune could not read the current DNS adapter.".into());
    }
    let cmd = format!("netsh interface ip set dns name=\"{alias}\" static {server}");
    let output = crate::win::process::run("cmd", &format!("/C {cmd}"), 8000);
    Ok(format!("Set DNS on {alias} to {server}. Undo restores the previous servers. {output}"))
}

pub fn undo_dns() -> Result<String, String> {
    let text = std::fs::read_to_string(crate::win::local_root().join("dns-backup.txt"))
        .map_err(|_| "No DNS backup is saved.".to_string())?;
    let mut parts = text.trim().split('|');
    let alias = parts.next().unwrap_or("").trim();
    let servers = parts.next().unwrap_or("").trim();
    if alias.is_empty() || servers.is_empty() {
        return Err("The DNS backup is incomplete.".into());
    }
    let first = servers.split(',').next().unwrap_or(servers);
    let _ = crate::win::process::run("cmd", &format!("/C netsh interface ip set dns name=\"{alias}\" static {first}"), 8000);
    Ok(format!("Restored DNS on {alias} to {servers}."))
}

fn lookup_ms(server: &str) -> Option<f32> {
    let start = std::time::Instant::now();
    let output = crate::win::process::run("nslookup", &format!("example.com {server}"), 2500);
    if output.to_ascii_lowercase().contains("can't find") || output.trim().is_empty() {
        return None;
    }
    Some(start.elapsed().as_secs_f32() * 1000.0)
}
