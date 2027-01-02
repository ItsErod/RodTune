//! PresentMon-style frame tap. Listens for DXGI Present_Start and DxgKrnl Present
//! events and records the gap between presents for the active game process.

#![cfg(windows)]

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use windows::core::{GUID, PCWSTR, PWSTR};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Diagnostics::Etw::{
    CloseTrace, ControlTraceW, EnableTraceEx2, OpenTraceW, ProcessTrace, StartTraceW,
    CONTROLTRACE_HANDLE, EVENT_CONTROL_CODE_ENABLE_PROVIDER, EVENT_RECORD, EVENT_TRACE_CONTROL_STOP,
    EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE, PROCESSTRACE_HANDLE,
    PROCESS_TRACE_MODE_EVENT_RECORD, PROCESS_TRACE_MODE_REAL_TIME, WNODE_FLAG_TRACED_GUID,
};
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

const DXGI_GUID: GUID = GUID::from_u128(0xCA11C036_0102_4A2D_A6AD_F03CFED5D3C9);
const DXGKRNL_GUID: GUID = GUID::from_u128(0x802EC45A_1E99_4B83_9920_87C98277BA9D);
const D3D9_GUID: GUID = GUID::from_u128(0x783ACA0A_790E_4D7F_8451_AA850511C6B9);
const DXGI_PRESENT_START: u16 = 42;
const DXGI_PRESENT_MPO_START: u16 = 55;
const DXGKRNL_PRESENT: u16 = 184;
const D3D9_PRESENT_START: u16 = 1;
const SESSION_NAME: &str = "FPSTuneFrames";

static GAME_PID: AtomicU32 = AtomicU32::new(0);
static QPC_FREQ: std::sync::OnceLock<i64> = std::sync::OnceLock::new();

struct TapState {
    last_qpc: i64,
    frames: Vec<f32>,
}

static STATE: Mutex<Option<TapState>> = Mutex::new(None);

pub struct FrameTap {
    stop: Arc<AtomicBool>,
    handle: CONTROLTRACE_HANDLE,
    started: bool,
    helper: bool,
    read_at: u64,
}

impl FrameTap {
    pub fn start(game_pid: u32) -> Option<Self> {
        GAME_PID.store(game_pid, Ordering::SeqCst);
        if let Ok(mut slot) = STATE.lock() {
            *slot = Some(TapState { last_qpc: 0, frames: Vec::with_capacity(4096) });
        }
        let mut freq = 0i64;
        unsafe {
            let _ = QueryPerformanceFrequency(&mut freq);
        }
        let _ = QPC_FREQ.set(freq.max(1));
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        match start_session() {
            Ok(handle) => {
                let _ = std::thread::Builder::new().name("fpstune-etw".into()).spawn(move || {
                    let _ = consume(stop_t);
                });
                Some(Self { stop, handle, started: true, helper: false, read_at: 0 })
            }
            Err(_) => start_helper(game_pid, stop),
        }
    }

    pub fn drain_frames(&mut self) -> Vec<f32> {
        if self.helper {
            return read_helper_frames(&mut self.read_at);
        }
        STATE
            .lock()
            .ok()
            .and_then(|mut slot| slot.as_mut().map(|state| std::mem::take(&mut state.frames)))
            .unwrap_or_default()
    }

    pub fn stop(&mut self) {
        if !self.started {
            return;
        }
        self.stop.store(true, Ordering::SeqCst);
        if self.helper {
            crate::win::trace_setup::request_helper_stop();
        } else {
            stop_session(self.handle);
        }
        self.started = false;
        GAME_PID.store(0, Ordering::SeqCst);
    }
}

pub fn probe_start() -> bool {
    match start_session() {
        Ok(handle) => {
            stop_session(handle);
            true
        }
        Err(_) => false,
    }
}

pub fn run_helper() {
    let pid = std::fs::read_to_string(crate::win::trace_setup::pid_path())
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok())
        .unwrap_or(0);
    if pid == 0 {
        return;
    }
    let Some(mut tap) = FrameTap::start_local(pid) else { return };
    let path = crate::win::trace_setup::frames_path();
    let _ = std::fs::write(&path, []);
    loop {
        if crate::win::trace_setup::stop_path().exists() {
            break;
        }
        if crate::win::gamewatch::active_game().map(|g| g.0) != Some(pid) {
            break;
        }
        let frames = tap.drain_frames();
        if !frames.is_empty() {
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                use std::io::Write;
                for frame in frames {
                    let _ = file.write_all(&frame.to_le_bytes());
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    tap.stop();
}

impl FrameTap {
    fn start_local(game_pid: u32) -> Option<FrameTap> {
        GAME_PID.store(game_pid, Ordering::SeqCst);
        if let Ok(mut slot) = STATE.lock() {
            *slot = Some(TapState { last_qpc: 0, frames: Vec::with_capacity(4096) });
        }
        let mut freq = 0i64;
        unsafe {
            let _ = QueryPerformanceFrequency(&mut freq);
        }
        let _ = QPC_FREQ.set(freq.max(1));
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let handle = start_session().ok()?;
        let _ = std::thread::Builder::new().name("fpstune-etw".into()).spawn(move || {
            let _ = consume(stop_t);
        });
        Some(FrameTap { stop, handle, started: true, helper: false, read_at: 0 })
    }
}

fn start_helper(game_pid: u32, stop: Arc<AtomicBool>) -> Option<FrameTap> {
    let _ = std::fs::create_dir_all(crate::win::local_root());
    let _ = std::fs::write(crate::win::trace_setup::pid_path(), game_pid.to_string());
    if !crate::win::trace_setup::start_helper_task() {
        return None;
    }
    std::thread::sleep(std::time::Duration::from_millis(400));
    Some(FrameTap {
        stop,
        handle: CONTROLTRACE_HANDLE::default(),
        started: true,
        helper: true,
        read_at: 0,
    })
}

fn read_helper_frames(read_at: &mut u64) -> Vec<f32> {
    let Ok(bytes) = std::fs::read(crate::win::trace_setup::frames_path()) else { return Vec::new() };
    let start = (*read_at as usize).min(bytes.len());
    let mut frames = Vec::new();
    let mut i = start;
    while i + 4 <= bytes.len() {
        frames.push(f32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]));
        i += 4;
    }
    *read_at = i as u64;
    frames
}

impl Drop for FrameTap {
    fn drop(&mut self) {
        self.stop();
    }
}

fn start_session() -> Result<CONTROLTRACE_HANDLE, String> {
    unsafe {
        let mut buf = props_buf();
        let name = wide(SESSION_NAME);
        let mut handle = CONTROLTRACE_HANDLE::default();
        let mut status = StartTraceW(&mut handle, PCWSTR(name.as_ptr()), &mut buf.props);
        if status == ERROR_ALREADY_EXISTS {
            let _ = ControlTraceW(CONTROLTRACE_HANDLE::default(), PCWSTR(name.as_ptr()), &mut buf.props, EVENT_TRACE_CONTROL_STOP);
            buf = props_buf();
            status = StartTraceW(&mut handle, PCWSTR(name.as_ptr()), &mut buf.props);
        }
        if status != ERROR_SUCCESS {
            return Err(format!("StartTrace failed: {}", status.0));
        }
        enable(handle, &DXGI_GUID)?;
        let _ = enable(handle, &DXGKRNL_GUID);
        let _ = enable(handle, &D3D9_GUID);
        Ok(handle)
    }
}

fn enable(handle: CONTROLTRACE_HANDLE, provider: &GUID) -> Result<(), String> {
    unsafe {
        let status = EnableTraceEx2(
            handle,
            provider,
            EVENT_CONTROL_CODE_ENABLE_PROVIDER.0,
            5,
            u64::MAX,
            0,
            0,
            None,
        );
        if status != ERROR_SUCCESS {
            return Err(format!("EnableTrace failed: {}", status.0));
        }
        Ok(())
    }
}

fn consume(stop: Arc<AtomicBool>) -> Result<(), String> {
    unsafe {
        let mut name = wide(SESSION_NAME);
        let mut logfile = EVENT_TRACE_LOGFILEW::default();
        logfile.LoggerName = PWSTR(name.as_mut_ptr());
        logfile.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
        logfile.Anonymous2.EventRecordCallback = Some(on_event);
        let trace = OpenTraceW(&mut logfile);
        if trace.Value == u64::MAX {
            return Err("OpenTrace failed".into());
        }
        let handles = [trace];
        while !stop.load(Ordering::SeqCst) {
            let started = std::time::Instant::now();
            let status = ProcessTrace(&handles, None, None);
            if status != ERROR_SUCCESS && status != WIN32_ERROR(6) {
                break;
            }
            if stop.load(Ordering::SeqCst) {
                break;
            }
            if started.elapsed() < std::time::Duration::from_millis(50) {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
        let _ = CloseTrace(trace);
        Ok(())
    }
}

fn stop_session(handle: CONTROLTRACE_HANDLE) {
    unsafe {
        let mut buf = props_buf();
        let name = wide(SESSION_NAME);
        let _ = ControlTraceW(handle, PCWSTR(name.as_ptr()), &mut buf.props, EVENT_TRACE_CONTROL_STOP);
        let _ = PROCESSTRACE_HANDLE::default();
    }
}

unsafe extern "system" fn on_event(record: *mut EVENT_RECORD) {
    if record.is_null() {
        return;
    }
    let rec = &*record;
    let pid = GAME_PID.load(Ordering::SeqCst);
    if pid == 0 || rec.EventHeader.ProcessId != pid {
        return;
    }
    let id = rec.EventHeader.EventDescriptor.Id;
    let provider = rec.EventHeader.ProviderId;
    let present = (provider == DXGI_GUID && (id == DXGI_PRESENT_START || id == DXGI_PRESENT_MPO_START))
        || (provider == DXGKRNL_GUID && id == DXGKRNL_PRESENT)
        || (provider == D3D9_GUID && id == D3D9_PRESENT_START);
    if !present {
        return;
    }
    let mut now = 0i64;
    let _ = QueryPerformanceCounter(&mut now);
    let freq = *QPC_FREQ.get().unwrap_or(&10_000_000) as f32;
    if let Ok(mut slot) = STATE.lock() {
        if let Some(state) = slot.as_mut() {
            if state.last_qpc > 0 && now > state.last_qpc {
                let ms = ((now - state.last_qpc) as f32) * 1000.0 / freq;
                if ms > 0.05 && ms < 1000.0 {
                    if state.frames.len() == state.frames.capacity() {
                        state.frames.reserve(4096);
                    }
                    state.frames.push(ms);
                }
            }
            state.last_qpc = now;
        }
    }
}

#[repr(C)]
struct PropsBuf {
    props: EVENT_TRACE_PROPERTIES,
    name: [u16; 64],
}

fn props_buf() -> PropsBuf {
    let mut buf = PropsBuf {
        props: EVENT_TRACE_PROPERTIES::default(),
        name: [0; 64],
    };
    let size = std::mem::size_of::<PropsBuf>() as u32;
    buf.props.Wnode.BufferSize = size;
    buf.props.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    buf.props.Wnode.ClientContext = 1;
    buf.props.BufferSize = 64;
    buf.props.MinimumBuffers = 4;
    buf.props.MaximumBuffers = 16;
    buf.props.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
    buf.props.FlushTimer = 1;
    buf.props.LoggerNameOffset = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    let name = wide(SESSION_NAME);
    for (i, ch) in name.iter().enumerate().take(63) {
        buf.name[i] = *ch;
    }
    buf
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
