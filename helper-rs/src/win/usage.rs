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

fn pdh_gpu_percent() -> Option<f32> {
    unsafe {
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
        std::thread::sleep(std::time::Duration::from_millis(80));
        let _ = PdhCollectQueryData(query);
        let mut size = 0u32;
        let mut count = 0u32;
        let _ = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None);
        if size == 0 {
            let _ = PdhCloseQuery(query);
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
        let _ = PdhCloseQuery(query);
        if best > 0.0 { Some(best.clamp(0.0, 100.0) as f32) } else { None }
    }
}

fn filetime(value: FILETIME) -> u64 {
    ((value.dwHighDateTime as u64) << 32) | value.dwLowDateTime as u64
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
