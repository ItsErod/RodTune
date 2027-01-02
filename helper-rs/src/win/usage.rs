//! Cheap CPU and GPU load samples for the logger and the GrokKick live API.

#![cfg(windows)]

use std::sync::Mutex;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
};
use windows::Win32::System::Threading::GetSystemTimes;

static CPU_PREV: Mutex<Option<(u64, u64, u64)>> = Mutex::new(None);
static GPU_QUERY: Mutex<Option<(isize, isize, bool)>> = Mutex::new(None);

pub fn cpu_percent() -> Option<f32> {
    unsafe {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
        let idle = filetime(idle);
        let kernel = filetime(kernel);
        let user = filetime(user);
        let mut guard = CPU_PREV.lock().ok()?;
        let percent = if let Some((prev_idle, prev_kernel, prev_user)) = *guard {
            let idle_delta = idle.saturating_sub(prev_idle);
            let total = kernel.saturating_sub(prev_kernel).saturating_add(user.saturating_sub(prev_user));
            if total == 0 {
                None
            } else {
                Some(((total.saturating_sub(idle_delta)) as f32 * 100.0 / total as f32).clamp(0.0, 100.0))
            }
        } else {
            None
        };
        *guard = Some((idle, kernel, user));
        percent
    }
}

pub fn gpu_percent() -> Option<f32> {
    pdh_gpu_percent()
}

pub fn vram_mb() -> Option<(f32, f32)> {
    nvapi_vram_mb()
}

fn nvapi_vram_mb() -> Option<(f32, f32)> {
    unsafe {
        let lib = windows::Win32::System::LibraryLoader::LoadLibraryA(windows::core::PCSTR(b"nvapi64.dll\0".as_ptr())).ok()?;
        let query = windows::Win32::System::LibraryLoader::GetProcAddress(lib, windows::core::PCSTR(b"nvapi_QueryInterface\0".as_ptr()))?;
        let query: unsafe extern "C" fn(u32) -> *mut std::ffi::c_void = std::mem::transmute(query);
        let initialize = query(0x0150E828);
        let enum_gpus = query(0xE5AC921F);
        let memory = query(0x07F9B368);
        if initialize.is_null() || enum_gpus.is_null() || memory.is_null() {
            return None;
        }
        let initialize: unsafe extern "C" fn() -> i32 = std::mem::transmute(initialize);
        if initialize() != 0 {
            return None;
        }
        let enum_gpus: unsafe extern "C" fn(*mut isize, *mut u32) -> i32 = std::mem::transmute(enum_gpus);
        let memory: unsafe extern "C" fn(isize, *mut NvMemoryInfo) -> i32 = std::mem::transmute(memory);
        let mut handles = [0isize; 64];
        let mut count = 0u32;
        if enum_gpus(handles.as_mut_ptr(), &mut count) != 0 || count == 0 {
            return None;
        }
        let mut info = NvMemoryInfo {
            version: (std::mem::size_of::<NvMemoryInfo>() as u32) | (2 << 16),
            dedicated_kb: 0,
            available_dedicated_kb: 0,
            system_kb: 0,
            shared_kb: 0,
            current_available_kb: 0,
        };
        if memory(handles[0], &mut info) != 0 || info.dedicated_kb == 0 {
            return None;
        }
        let total = info.dedicated_kb as f32 / 1024.0;
        let available = info.current_available_kb.min(info.dedicated_kb) as f32 / 1024.0;
        Some(((total - available).max(0.0), total))
    }
}

#[repr(C)]
struct NvMemoryInfo {
    version: u32,
    dedicated_kb: u32,
    available_dedicated_kb: u32,
    system_kb: u32,
    shared_kb: u32,
    current_available_kb: u32,
}

fn pdh_gpu_percent() -> Option<f32> {
    unsafe {
        let mut slot = GPU_QUERY.lock().ok()?;
        if slot.is_none() {
            let mut query = 0isize;
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let mut counter = 0isize;
            let path = wide("\\GPU Engine(*)\\Utilization Percentage");
            if PdhAddEnglishCounterW(query, windows::core::PCWSTR(path.as_ptr()), 0, &mut counter) != 0 {
                let _ = PdhCloseQuery(query);
                return None;
            }
            let _ = PdhCollectQueryData(query);
            *slot = Some((query, counter, false));
            return None;
        }
        let (query, counter, primed) = slot.as_mut().copied()?;
        let _ = PdhCollectQueryData(query);
        if !primed {
            if let Some(state) = slot.as_mut() {
                state.2 = true;
            }
        }
        let counter = counter;
        let mut size = 0u32;
        let mut count = 0u32;
        let _ = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None);
        if size == 0 {
            return None;
        }
        let mut buffer = vec![0u8; size as usize];
        let items = buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        let status = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items));
        let mut best = 0.0f64;
        if status == 0 {
            let slice = std::slice::from_raw_parts(items, count as usize);
            for item in slice {
                let name = item.szName.to_string().unwrap_or_default().to_ascii_lowercase();
                if name.contains("engtype_3d") {
                    best = best.max(item.FmtValue.Anonymous.doubleValue);
                }
            }
        }
        Some(best.clamp(0.0, 100.0) as f32)
    }
}

fn filetime(value: FILETIME) -> u64 {
    ((value.dwHighDateTime as u64) << 32) | value.dwLowDateTime as u64
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
