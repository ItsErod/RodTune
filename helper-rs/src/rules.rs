pub fn classify_ram_type(smbios_memory_type: i32, configured_mts: i32) -> String {
    match smbios_memory_type {
        26 => "DDR4".into(),
        34 => "DDR5".into(),
        24 => "DDR3".into(),
        20 => "DDR".into(),
        21 => "DDR2".into(),
        _ if configured_mts >= 4800 => "DDR5".into(),
        _ if configured_mts > 0 => "DDR4".into(),
        _ => "Unknown".into(),
    }
}

pub fn monitor_stuck_below_max(current_hz: i32, max_hz: i32) -> bool {
    current_hz > 0 && max_hz > 0 && current_hz + 1 < max_hz
}

pub fn is_low_free_space(free_percent: f64) -> bool {
    free_percent < 15.0
}

pub fn is_power_plan_weak_for_desktop(plan_name: &str, plan_guid: &str, is_desktop: bool) -> bool {
    if !is_desktop {
        return false;
    }
    let guid = plan_guid.trim().to_ascii_lowercase();
    let name = plan_name.to_ascii_lowercase();
    if guid == "381b4222-f694-41f0-9685-ff5bb260df2e" || guid == "a1841308-3541-4fab-bc81-f71556f20b4a" {
        return true;
    }
    name.contains("balanced") || name.contains("power saver")
}

pub fn driver_looks_old(driver_date: Option<&str>, utc_now_ymd: &str) -> bool {
    let Some(date) = driver_date else { return false };
    if date.len() < 10 || utc_now_ymd.len() < 10 {
        return false;
    }
    // 18 months is about 548 days. Compare YYYY-MM-DD strings after subtracting roughly.
    let parse = |s: &str| -> Option<(i32, i32, i32)> {
        let y = s.get(0..4)?.parse().ok()?;
        let m = s.get(5..7)?.parse().ok()?;
        let d = s.get(8..10)?.parse().ok()?;
        Some((y, m, d))
    };
    let Some((y1, m1, d1)) = parse(date) else { return false };
    let Some((y2, m2, d2)) = parse(utc_now_ymd) else { return false };
    let months = (y2 - y1) * 12 + (m2 - m1) - if d2 < d1 { 1 } else { 0 };
    months >= 18
}

pub const CACHE_WARNING_BYTES: i64 = 25 * 1024 * 1024 * 1024;

pub fn cache_bloat(total_bytes: i64) -> bool {
    total_bytes > CACHE_WARNING_BYTES
}

pub fn format_bytes(bytes: i64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    loop {
        value /= 1024.0;
        if value < 1024.0 || unit == units.len() - 1 {
            break;
        }
        unit += 1;
    }
    let text = if (value - value.round()).abs() < 0.005 {
        format!("{:.0}", value)
    } else {
        format!("{:.2}", value).trim_end_matches('0').trim_end_matches('.').to_string()
    };
    format!("{text} {}", units[unit])
}

pub fn round_vram_gb(gib: f64) -> f64 {
    const TIERS: [f64; 11] = [4.0, 6.0, 8.0, 10.0, 11.0, 12.0, 16.0, 20.0, 24.0, 32.0, 48.0];
    for tier in TIERS {
        if (gib - tier).abs() <= 0.5 {
            return tier;
        }
    }
    (gib * 10.0).round() / 10.0
}

pub fn parse_bar1_total_mib(nvidia_smi_query: &str) -> Option<f64> {
    let lower = nvidia_smi_query.to_ascii_lowercase();
    let haystack = if let Some(idx) = lower.find("bar1 memory usage") {
        &nvidia_smi_query[idx..]
    } else {
        nvidia_smi_query
    };
    let lower_h = haystack.to_ascii_lowercase();
    let total_idx = lower_h.find("total")?;
    let after = &haystack[total_idx..];
    let colon = after.find(':')?;
    let rest = after[colon + 1..].trim();
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    num.parse().ok()
}

pub fn classify_rebar_from_bar1_mib(bar1_mib: f64, vram_mib: f64) -> Option<bool> {
    if bar1_mib <= 0.0 {
        return None;
    }
    if bar1_mib >= 1024.0 || (vram_mib > 0.0 && bar1_mib >= vram_mib / 2.0) {
        return Some(true);
    }
    if bar1_mib <= 512.0 {
        return Some(false);
    }
    None
}

pub fn normalize_hz(hz: i32) -> i32 {
    if hz > 1 {
        hz
    } else {
        0
    }
}

pub fn nvidia_friendly_driver(wmi_version: &str) -> String {
    let parts: Vec<&str> = wmi_version.split('.').collect();
    if parts.len() == 4 && !parts[2].is_empty() && parts[3].len() >= 2 {
        let combined = format!("{}{}", parts[2], parts[3]);
        if combined.len() >= 5 {
            let tail = &combined[combined.len() - 5..];
            return format!("{}.{}", &tail[..3], &tail[3..]);
        }
    }
    wmi_version.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_plan_balanced_is_weak_on_desktop() {
        assert!(is_power_plan_weak_for_desktop("Balanced", "381b4222-f694-41f0-9685-ff5bb260df2e", true));
        assert!(!is_power_plan_weak_for_desktop("Balanced", "381b4222-f694-41f0-9685-ff5bb260df2e", false));
        assert!(!is_power_plan_weak_for_desktop("High performance", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", true));
    }

    #[test]
    fn nvidia_driver_display() {
        assert_eq!(nvidia_friendly_driver("32.0.15.6094"), "560.94");
    }

    #[test]
    fn monitor_refresh_gap() {
        assert!(monitor_stuck_below_max(60, 240));
        assert!(!monitor_stuck_below_max(144, 144));
    }
}
