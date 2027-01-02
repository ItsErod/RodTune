//! Hardware temperatures in Celsius.
//! GPU reads try NVAPI, then AMD ADL, then nvidia-smi.
//! CPU and leftover GPU reads try LibreHardwareMonitor-style WMI, PDH thermal zones, and ACPI.

#![cfg(windows)]

use std::ffi::c_void;
use std::sync::Mutex;
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterValue, PdhOpenQueryW,
    PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE,
};

#[derive(Debug, Clone, Default)]
pub struct TempReading {
    pub gpu_c: Option<f64>,
    pub cpu_c: Option<f64>,
    pub gpu_source: String,
    pub cpu_source: String,
}

static CACHE: Mutex<Option<(std::time::Instant, TempReading)>> = Mutex::new(None);

pub fn read() -> TempReading {
    if let Ok(guard) = CACHE.lock() {
        if let Some((at, reading)) = guard.as_ref() {
            if at.elapsed() < std::time::Duration::from_secs(2) {
                return reading.clone();
            }
        }
    }
    let reading = read_uncached();
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((std::time::Instant::now(), reading.clone()));
    }
    reading
}

pub fn gpu_celsius() -> Option<f32> {
    read().gpu_c.map(|v| v as f32)
}

pub fn cpu_celsius() -> Option<f32> {
    read().cpu_c.map(|v| v as f32)
}

fn read_uncached() -> TempReading {
    let mut reading = TempReading {
        gpu_source: "N/A".into(),
        cpu_source: "N/A".into(),
        ..TempReading::default()
    };
    if let Some(temp) = nvapi_gpu_c() {
        reading.gpu_c = Some(temp);
        reading.gpu_source = "NVAPI".into();
    } else if let Some(temp) = adl_gpu_c() {
        reading.gpu_c = Some(temp);
        reading.gpu_source = "AMD ADL".into();
    } else if let Some(temp) = nvidia_smi_gpu_c() {
        reading.gpu_c = Some(temp);
        reading.gpu_source = "nvidia-smi".into();
    }

    let monitors = hardware_monitor_temps();
    if reading.gpu_c.is_none() {
        if let Some(temp) = monitors.gpu {
            reading.gpu_c = Some(temp);
            reading.gpu_source = monitors.gpu_source.clone();
        }
    }
    if let Some(temp) = monitors.cpu {
        reading.cpu_c = Some(temp);
        reading.cpu_source = monitors.cpu_source;
    } else if let Some(temp) = pdh_cpu_c() {
        reading.cpu_c = Some(temp);
        reading.cpu_source = "PDH thermal zone".into();
    } else if let Some(temp) = acpi_cpu_c() {
        reading.cpu_c = Some(temp);
        reading.cpu_source = "ACPI thermal zone".into();
    } else if let Some(temp) = perf_cpu_c() {
        reading.cpu_c = Some(temp);
        reading.cpu_source = "Windows thermal zone".into();
    }
    reading
}

fn plausible_gpu(temp: f64) -> bool {
    (10.0..=115.0).contains(&temp)
}

fn plausible_cpu(temp: f64) -> bool {
    (10.0..=115.0).contains(&temp)
}

fn nvapi_gpu_c() -> Option<f64> {
    unsafe {
        let lib = LoadLibraryA(PCSTR(b"nvapi64.dll\0".as_ptr())).ok()?;
        let query = GetProcAddress(lib, PCSTR(b"nvapi_QueryInterface\0".as_ptr()))?;
        let query: unsafe extern "C" fn(u32) -> *mut c_void = std::mem::transmute(query);
        let initialize = query(0x0150E828);
        let enum_gpus = query(0xE5AC921F);
        let thermal = query(0xE3640A56);
        if initialize.is_null() || enum_gpus.is_null() || thermal.is_null() {
            return None;
        }
        let initialize: unsafe extern "C" fn() -> i32 = std::mem::transmute(initialize);
        if initialize() != 0 {
            return None;
        }
        let enum_gpus: unsafe extern "C" fn(*mut isize, *mut u32) -> i32 = std::mem::transmute(enum_gpus);
        let thermal: unsafe extern "C" fn(isize, u32, *mut NvThermalSettings) -> i32 = std::mem::transmute(thermal);
        let mut handles = [0isize; 64];
        let mut count = 0u32;
        if enum_gpus(handles.as_mut_ptr(), &mut count) != 0 || count == 0 {
            return None;
        }
        for handle in handles.iter().take(count as usize) {
            for version in [2u32, 1u32] {
                let mut settings = NvThermalSettings {
                    version: (std::mem::size_of::<NvThermalSettings>() as u32) | (version << 16),
                    count: 0,
                    sensor: [NvThermalSensor::default(); 3],
                };
                if thermal(*handle, 15, &mut settings) != 0 {
                    continue;
                }
                let mut best = None;
                for sensor in settings.sensor.iter().take(settings.count.min(3) as usize) {
                    let temp = sensor.current_temp as f64;
                    if plausible_gpu(temp) {
                        best = Some(best.map(|prev: f64| prev.max(temp)).unwrap_or(temp));
                    }
                }
                if best.is_some() {
                    return best;
                }
            }
        }
        None
    }
}

fn adl_gpu_c() -> Option<f64> {
    unsafe {
        let lib = LoadLibraryA(PCSTR(b"atiadlxx.dll\0".as_ptr()))
            .or_else(|_| LoadLibraryA(PCSTR(b"atiadlxy.dll\0".as_ptr())))
            .ok()?;
        let create = GetProcAddress(lib, PCSTR(b"ADL_Main_Control_Create\0".as_ptr()))?;
        let count_get = GetProcAddress(lib, PCSTR(b"ADL_Adapter_NumberOfAdapters_Get\0".as_ptr()))?;
        let temp_get = GetProcAddress(lib, PCSTR(b"ADL_Overdrive5_Temperature_Get\0".as_ptr()));
        let destroy = GetProcAddress(lib, PCSTR(b"ADL_Main_Control_Destroy\0".as_ptr()));
        let create: unsafe extern "C" fn(unsafe extern "C" fn(i32) -> *mut c_void, i32) -> i32 = std::mem::transmute(create);
        let count_get: unsafe extern "C" fn(*mut i32) -> i32 = std::mem::transmute(count_get);
        if create(adl_malloc, 1) != 0 {
            return None;
        }
        let mut count = 0i32;
        let mut found = None;
        if count_get(&mut count) == 0 {
            if let Some(temp_get) = temp_get {
                let temp_get: unsafe extern "C" fn(i32, i32, *mut AdlTemperature) -> i32 = std::mem::transmute(temp_get);
                for index in 0..count.clamp(0, 16) {
                    let mut sample = AdlTemperature { size: std::mem::size_of::<AdlTemperature>() as i32, temperature: 0 };
                    if temp_get(index, 0, &mut sample) == 0 {
                        let temp = sample.temperature as f64 / 1000.0;
                        if plausible_gpu(temp) {
                            found = Some(temp);
                            break;
                        }
                    }
                }
            }
            if found.is_none() {
                found = adl2_gpu_c(lib, count);
            }
        }
        if let Some(destroy) = destroy {
            let destroy: unsafe extern "C" fn() -> i32 = std::mem::transmute(destroy);
            let _ = destroy();
        }
        found
    }
}

fn adl2_gpu_c(lib: windows::Win32::Foundation::HMODULE, count: i32) -> Option<f64> {
    unsafe {
        let create = GetProcAddress(lib, PCSTR(b"ADL2_Main_Control_Create\0".as_ptr()))?;
        let temp_get = GetProcAddress(lib, PCSTR(b"ADL2_OverdriveN_Temperature_Get\0".as_ptr()))?;
        let destroy = GetProcAddress(lib, PCSTR(b"ADL2_Main_Control_Destroy\0".as_ptr()));
        let create: unsafe extern "C" fn(unsafe extern "C" fn(i32) -> *mut c_void, i32, *mut *mut c_void) -> i32 = std::mem::transmute(create);
        let temp_get: unsafe extern "C" fn(*mut c_void, i32, i32, *mut i32) -> i32 = std::mem::transmute(temp_get);
        let mut ctx = std::ptr::null_mut();
        if create(adl_malloc, 1, &mut ctx) != 0 || ctx.is_null() {
            return None;
        }
        let mut found = None;
        for index in 0..count.clamp(0, 16) {
            for kind in [1i32, 2, 3] {
                let mut temp_raw = 0i32;
                if temp_get(ctx, index, kind, &mut temp_raw) == 0 {
                    let temp = if temp_raw > 1000 { temp_raw as f64 / 1000.0 } else { temp_raw as f64 };
                    if plausible_gpu(temp) {
                        found = Some(temp);
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        if let Some(destroy) = destroy {
            let destroy: unsafe extern "C" fn(*mut c_void) -> i32 = std::mem::transmute(destroy);
            let _ = destroy(ctx);
        }
        found
    }
}

unsafe extern "C" fn adl_malloc(size: i32) -> *mut c_void {
    if size <= 0 {
        return std::ptr::null_mut();
    }
    let layout = std::alloc::Layout::from_size_align(size as usize, 8).ok();
    match layout {
        Some(layout) => std::alloc::alloc(layout) as *mut c_void,
        None => std::ptr::null_mut(),
    }
}

fn nvidia_smi_gpu_c() -> Option<f64> {
    let candidates = [
        "nvidia-smi",
        r"C:\Windows\System32\nvidia-smi.exe",
        r"C:\Program Files\NVIDIA Corporation\NVSMI\nvidia-smi.exe",
    ];
    for exe in candidates {
        let output = crate::win::process::run(exe, "--query-gpu=temperature.gpu --format=csv,noheader,nounits", 2500);
        if let Some(temp) = output.lines().next().and_then(|line| line.trim().parse::<f64>().ok()) {
            if plausible_gpu(temp) {
                return Some(temp);
            }
        }
    }
    None
}

struct MonitorTemps {
    gpu: Option<f64>,
    cpu: Option<f64>,
    gpu_source: String,
    cpu_source: String,
}

fn hardware_monitor_temps() -> MonitorTemps {
    for (namespace, label) in [("root/LibreHardwareMonitor", "LibreHardwareMonitor"), ("root/OpenHardwareMonitor", "OpenHardwareMonitor")] {
        let rows = crate::win::wmi::query_namespace(namespace, "SELECT Name, Value, SensorType FROM Sensor WHERE SensorType = 'Temperature'");
        if rows.is_empty() {
            continue;
        }
        let output = rows.iter().filter_map(|row| {
            let name = row.get("Name").and_then(|v| v.as_str())?;
            let value = row.get("Value").and_then(|v| v.as_f64()).or_else(|| row.get("Value").and_then(|v| v.as_str()).and_then(|s| s.parse().ok()))?;
            Some(format!("{name}|{value}"))
        }).collect::<Vec<_>>().join("\n");
        if output.trim().is_empty() {
            continue;
        }
        let mut gpu = None;
        let mut cpu = None;
        for line in output.lines() {
            let mut parts = line.split('|');
            let name = parts.next().unwrap_or("").to_ascii_lowercase();
            let Some(temp) = parts.next().and_then(|v| v.trim().parse::<f64>().ok()) else { continue };
            if gpu.is_none() && plausible_gpu(temp) && (name.contains("gpu") || name.contains("graphics")) && !name.contains("memory") {
                gpu = Some(temp);
            }
            if cpu.is_none() && plausible_cpu(temp) && (name.contains("cpu package") || name.contains("core max") || name.contains("cpu")) {
                cpu = Some(temp);
            }
        }
        if gpu.is_some() || cpu.is_some() {
            return MonitorTemps {
                gpu,
                cpu,
                gpu_source: label.into(),
                cpu_source: label.into(),
            };
        }
    }
    MonitorTemps { gpu: None, cpu: None, gpu_source: String::new(), cpu_source: String::new() }
}

fn pdh_cpu_c() -> Option<f64> {
    unsafe {
        let mut query = 0isize;
        if PdhOpenQueryW(None, 0, &mut query) != 0 {
            return None;
        }
        let mut counter = 0isize;
        let high = wide("\\Thermal Zone Information(*)\\High Precision Temperature");
        let plain = wide("\\Thermal Zone Information(*)\\Temperature");
        let added = PdhAddEnglishCounterW(query, PCWSTR(high.as_ptr()), 0, &mut counter);
        if added != 0 && PdhAddEnglishCounterW(query, PCWSTR(plain.as_ptr()), 0, &mut counter) != 0 {
            let _ = PdhCloseQuery(query);
            return None;
        }
        let _ = PdhCollectQueryData(query);
        let mut value = PDH_FMT_COUNTERVALUE::default();
        let ok = PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut value) == 0;
        let _ = PdhCloseQuery(query);
        if !ok {
            return None;
        }
        kelvin_tenths_to_c(value.Anonymous.doubleValue)
    }
}

fn acpi_cpu_c() -> Option<f64> {
    crate::win::wmi::query_namespace("root/wmi", "SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature")
        .into_iter()
        .find_map(|row| {
            let raw = row.get("CurrentTemperature").and_then(|v| v.as_f64()).or_else(|| row.get("CurrentTemperature").and_then(|v| v.as_u64()).map(|v| v as f64))?;
            let celsius = raw / 10.0 - 273.15;
            plausible_cpu(celsius).then_some((celsius * 10.0).round() / 10.0)
        })
}

fn perf_cpu_c() -> Option<f64> {
    crate::win::wmi::query("SELECT HighPrecisionTemperature FROM Win32_PerfFormattedData_Counters_ThermalZoneInformation")
        .into_iter()
        .find_map(|row| {
            let raw = row.get("HighPrecisionTemperature").and_then(|v| v.as_f64()).or_else(|| row.get("HighPrecisionTemperature").and_then(|v| v.as_u64()).map(|v| v as f64))?;
            kelvin_tenths_to_c(raw)
        })
}

fn kelvin_tenths_to_c(raw: f64) -> Option<f64> {
    let celsius = if raw > 200.0 { raw / 10.0 - 273.15 } else { raw - 273.15 };
    plausible_cpu(celsius).then_some((celsius * 10.0).round() / 10.0)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NvThermalSensor {
    controller: u32,
    default_min_temp: i32,
    default_max_temp: i32,
    current_temp: i32,
    target: u32,
}

#[repr(C)]
struct NvThermalSettings {
    version: u32,
    count: u32,
    sensor: [NvThermalSensor; 3],
}

#[repr(C)]
struct AdlTemperature {
    size: i32,
    temperature: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kelvin_tenths_convert_to_celsius() {
        let temp = kelvin_tenths_to_c(3232.0).unwrap();
        assert!((temp - 50.1).abs() < 0.2);
    }

    #[test]
    fn implausible_temps_are_rejected() {
        assert!(!plausible_gpu(2.0));
        assert!(!plausible_cpu(140.0));
        assert!(plausible_gpu(64.0));
    }
}
