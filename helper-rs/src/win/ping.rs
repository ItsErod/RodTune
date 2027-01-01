//! Ping sample that still works when ICMP is blocked.
//! Order: ICMP echo, TCP connect to port 443, then an HTTPS timing request.

#![cfg(windows)]

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::NetworkManagement::IpHelper::{IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY};

#[derive(Debug, Clone)]
pub struct PingSample {
    pub ms: Option<f32>,
    pub method: &'static str,
    pub packet_loss: bool,
}

static LAST_PING: Mutex<Option<(Instant, String)>> = Mutex::new(None);
static PING_BUSY: AtomicBool = AtomicBool::new(false);

pub fn sample() -> PingSample {
    sample_host("1.1.1.1")
}

pub fn cached_plain() -> String {
    if let Ok(guard) = LAST_PING.lock() {
        if let Some((at, text)) = guard.as_ref() {
            if at.elapsed() < Duration::from_secs(4) {
                return text.clone();
            }
        }
    }
    if !PING_BUSY.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            let text = plain(&sample());
            if let Ok(mut guard) = LAST_PING.lock() {
                *guard = Some((Instant::now(), text));
            }
            PING_BUSY.store(false, Ordering::SeqCst);
        });
    }
    LAST_PING
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(|(_, text)| text.clone()))
        .unwrap_or_else(|| "Checking ping".into())
}

pub fn sample_host(host: &str) -> PingSample {
    if let Some(ms) = icmp_ms(host) {
        return PingSample { ms: Some(ms), method: "icmp", packet_loss: false };
    }
    if let Some(ms) = tcp_ms(host, 443) {
        return PingSample { ms: Some(ms), method: "tcp", packet_loss: false };
    }
    if let Some(ms) = https_ms() {
        return PingSample { ms: Some(ms), method: "https", packet_loss: false };
    }
    if host != "8.8.8.8" {
        if let Some(ms) = tcp_ms("8.8.8.8", 443) {
            return PingSample { ms: Some(ms), method: "tcp", packet_loss: false };
        }
    }
    PingSample { ms: None, method: "none", packet_loss: true }
}

pub fn plain(sample: &PingSample) -> String {
    match sample.ms {
        Some(ms) if ms < 10.0 => format!("Ping {:.1} ms ({})", ms, sample.method.to_ascii_uppercase()),
        Some(ms) => format!("Ping {:.0} ms ({})", ms, sample.method.to_ascii_uppercase()),
        None => "Ping unavailable".into(),
    }
}

fn icmp_ms(host: &str) -> Option<f32> {
    let ip = resolve_ipv4(host)?;
    unsafe {
        let handle = IcmpCreateFile().ok()?;
        let reply_size = std::mem::size_of::<ICMP_ECHO_REPLY>() + 16;
        let mut reply = vec![0u8; reply_size];
        let sent = IcmpSendEcho(handle, ip, std::ptr::null(), 0, None, reply.as_mut_ptr() as *mut _, reply_size as u32, 700);
        let _ = IcmpCloseHandle(handle);
        if sent == 0 {
            return None;
        }
        let echo = &*(reply.as_ptr() as *const ICMP_ECHO_REPLY);
        if echo.Status != 0 {
            return None;
        }
        Some(echo.RoundTripTime as f32)
    }
}

fn tcp_ms(host: &str, port: u16) -> Option<f32> {
    let addr = resolve_socket(host, port)?;
    let start = Instant::now();
    TcpStream::connect_timeout(&addr, Duration::from_millis(900)).ok()?;
    Some(start.elapsed().as_secs_f32() * 1000.0)
}

fn https_ms() -> Option<f32> {
    let start = Instant::now();
    let response = ureq::get("https://www.google.com/generate_204")
        .timeout(Duration::from_millis(1500))
        .call()
        .ok()?;
    if response.status() >= 200 && response.status() < 400 {
        Some(start.elapsed().as_secs_f32() * 1000.0)
    } else {
        None
    }
}

fn resolve_ipv4(host: &str) -> Option<u32> {
    let addr = resolve_socket(host, 0)?;
    match addr {
        SocketAddr::V4(v4) => Some(u32::from_ne_bytes(v4.ip().octets())),
        SocketAddr::V6(_) => None,
    }
}

fn resolve_socket(host: &str, port: u16) -> Option<SocketAddr> {
    (host, port).to_socket_addrs().ok()?.find(|addr| addr.is_ipv4())
}

#[allow(dead_code)]
fn _handle_type(_: HANDLE) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ping_names_the_method() {
        let text = plain(&PingSample { ms: Some(18.2), method: "tcp", packet_loss: false });
        assert!(text.contains("18"));
        assert!(text.contains("TCP"));
    }
}
