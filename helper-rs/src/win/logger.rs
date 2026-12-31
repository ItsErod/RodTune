//! Tiny in-game logger. Records frame times, ping, and system pressure.
//! It never applies fixes and never starts heavy scans while a game is open.

#![cfg(windows)]

use crate::session::{self, Sample, SessionReport};
use crate::win::etw_frames::FrameTap;
use crate::win::gamewatch;
use crate::win::store;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterValue, PdhOpenQueryW,
    PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    GetProcessIoCounters, OpenProcess, IO_COUNTERS, PROCESS_QUERY_LIMITED_INFORMATION,
};

static RUNNING: AtomicBool = AtomicBool::new(false);

pub fn spawn() {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| loop {
        if let Some((pid, name)) = gamewatch::active_game() {
            let report = record_session(pid, &name);
            save_report(&report);
            if store::load_settings().notifications {
                launch_report();
            }
        }
        std::thread::sleep(Duration::from_millis(1000));
    });
}

pub fn last_report_path() -> std::path::PathBuf {
    crate::win::local_root().join("last-session.json")
}

pub fn load_last_report() -> Option<SessionReport> {
    let text = std::fs::read_to_string(last_report_path()).ok()?;
    serde_json::from_str(&text).ok()
}

fn record_session(pid: u32, game: &str) -> SessionReport {
    let started = utc_now();
    let start = Instant::now();
    let mut samples = Vec::new();
    let mut frames = Vec::new();
    let mut last_ping = Instant::now() - Duration::from_secs(3);
    let mut last_temp = Instant::now() - Duration::from_secs(6);
    let mut gpu_c = None;
    let mut tap = FrameTap::start(pid);
    let frame_source = if tap.is_some() { "etw present" } else { "system samples" };
    let mut io_prev = process_io(pid);
    let mut counters = Counters::open();
    while gamewatch::active_game().is_some() {
        if let Some(active) = tap.as_mut() {
            let batch = active.drain_frames();
            frames.extend(batch);
        }
        let (ping_ms, packet_loss) = if last_ping.elapsed() >= Duration::from_secs(2) {
            last_ping = Instant::now();
            ping_once("1.1.1.1")
        } else {
            (None, false)
        };
        if last_temp.elapsed() >= Duration::from_secs(5) {
            last_temp = Instant::now();
            gpu_c = gpu_temp_c();
        }
        let io_now = process_io(pid);
        let disk_busy = match (io_prev, io_now) {
            (Some(prev), Some(now)) => now.saturating_sub(prev) > 8 * 1024 * 1024,
            _ => false,
        };
        io_prev = io_now;
        let worst = frames.iter().rev().take(240).copied().fold(0.0f32, f32::max);
        samples.push(Sample {
            t_ms: start.elapsed().as_millis() as u64,
            frame_ms: if worst > 0.0 { Some(worst) } else { None },
            ping_ms,
            packet_loss,
            cpu_percent: 0.0,
            other_cpu_percent: 0.0,
            disk_busy,
            avail_ram_mb: avail_ram_mb(),
            gpu_c,
            cpu_c: None,
            dpc_hint: counters.as_mut().map(|c| c.dpc_high()).unwrap_or(false),
        });
        if samples.len() > 14_400 {
            samples.remove(0);
        }
        std::thread::sleep(Duration::from_millis(1000));
    }
    if let Some(active) = tap.as_mut() {
        frames.extend(active.drain_frames());
        active.stop();
    }
    let ended = utc_now();
    let mut report = session::summarize_with_frames(game, &started, &ended, frame_source, samples, &frames);
    fill_end_temps(&mut report);
    report
}

fn fill_end_temps(report: &mut SessionReport) {
    if report.gpu_c.is_none() {
        report.gpu_c = gpu_temp_c();
    }
    if report.cpu_c.is_none() {
        report.cpu_c = cpu_temp_c();
    }
}

fn save_report(report: &SessionReport) {
    let _ = std::fs::create_dir_all(crate::win::local_root());
    if let Ok(json) = serde_json::to_string_pretty(report) {
        let _ = std::fs::write(last_report_path(), &json);
        let stamp = report.ended_utc.replace([':', '-'], "");
        let dir = crate::win::local_root().join("sessions");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(format!("{stamp}.json")), json);
    }
    append_week(report);
}

fn append_week(report: &SessionReport) {
    let path = crate::win::local_root().join("week-sessions.json");
    let mut items: Vec<SessionReport> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let mut slim = report.clone();
    slim.samples.clear();
    items.insert(0, slim);
    items.truncate(40);
    if let Ok(json) = serde_json::to_string_pretty(&items) {
        let _ = std::fs::write(path, json);
    }
}

fn launch_report() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--report").spawn();
    }
}

fn avail_ram_mb() -> f32 {
    unsafe {
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut status).is_ok() {
            (status.ullAvailPhys / (1024 * 1024)) as f32
        } else {
            0.0
        }
    }
}

fn process_io(pid: u32) -> Option<u64> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut counters = IO_COUNTERS::default();
        let ok = GetProcessIoCounters(handle, &mut counters).is_ok();
        let _ = CloseHandle(handle);
        if ok {
            Some(counters.ReadTransferCount.saturating_add(counters.WriteTransferCount))
        } else {
            None
        }
    }
}

fn gpu_temp_c() -> Option<f32> {
    let output = crate::win::process::run("nvidia-smi", "--query-gpu=temperature.gpu --format=csv,noheader,nounits", 2500);
    let temp = output.lines().next()?.trim().parse::<f32>().ok()?;
    if (10.0..=110.0).contains(&temp) { Some(temp) } else { None }
}

fn cpu_temp_c() -> Option<f32> {
    let output = crate::win::process::powershell(
        "Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature | Select-Object -First 1 -ExpandProperty CurrentTemperature",
        4000,
    );
    let raw = output.lines().next()?.trim().parse::<f64>().ok()?;
    let celsius = raw / 10.0 - 273.15;
    if (10.0..=115.0).contains(&celsius) { Some(celsius as f32) } else { None }
}

fn ping_once(host: &str) -> (Option<f32>, bool) {
    let output = crate::win::process::run("ping", &format!("-n 1 -w 700 {host}"), 1500);
    for token in output.split_whitespace() {
        if let Some(num) = token.strip_prefix("time=").or_else(|| token.strip_prefix("time<")) {
            let digits: String = num.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(ms) = digits.parse::<f32>() {
                return (Some(ms), false);
            }
        }
    }
    if let Some(ms) = tcp_ms(host, 443) {
        return (Some(ms), false);
    }
    (None, true)
}

fn tcp_ms(host: &str, port: u16) -> Option<f32> {
    let start = Instant::now();
    let addr = format!("{host}:{port}");
    std::net::TcpStream::connect_timeout(&addr.parse().ok()?, Duration::from_millis(800)).ok()?;
    Some(start.elapsed().as_secs_f32() * 1000.0)
}

fn utc_now() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("{secs}")
}

struct Counters {
    query: isize,
    disk: isize,
    dpc: isize,
}

impl Counters {
    fn open() -> Option<Self> {
        unsafe {
            let mut query = 0isize;
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let mut disk = 0isize;
            let mut dpc = 0isize;
            let disk_path = wide("\\PhysicalDisk(_Total)\\% Disk Time");
            let dpc_path = wide("\\Processor(_Total)\\% DPC Time");
            let _ = PdhAddEnglishCounterW(query, windows::core::PCWSTR(disk_path.as_ptr()), 0, &mut disk);
            let _ = PdhAddEnglishCounterW(query, windows::core::PCWSTR(dpc_path.as_ptr()), 0, &mut dpc);
            let _ = PdhCollectQueryData(query);
            Some(Self { query, disk, dpc })
        }
    }

    fn dpc_high(&mut self) -> bool {
        unsafe {
            let _ = PdhCollectQueryData(self.query);
            counter_value(self.dpc).unwrap_or(0.0) >= 8.0 || counter_value(self.disk).unwrap_or(0.0) >= 80.0
        }
    }
}

impl Drop for Counters {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.query);
        }
    }
}

fn counter_value(counter: isize) -> Option<f64> {
    if counter == 0 {
        return None;
    }
    unsafe {
        let mut value = PDH_FMT_COUNTERVALUE::default();
        if PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut value) != 0 {
            return None;
        }
        Some(value.Anonymous.doubleValue)
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn week_reports() -> Vec<SessionReport> {
    let path = crate::win::local_root().join("week-sessions.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}
