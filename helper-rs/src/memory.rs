//! RAM speed helpers. Windows reports ConfiguredClockSpeed and Speed as MT/s.
//! The real memory clock in MHz is half of the MT/s value because DDR transfers twice per clock.
//! Example: DDR4-3200 runs at 3200 MT/s, which is a 1600 MHz clock.

use crate::rules::classify_ram_type;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XmpState {
    Unknown,
    On,
    Off,
}

impl XmpState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::On => "On",
            Self::Off => "Off",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RamStickInfo {
    pub configured_mts: i32,
    pub rated_mts: i32,
    pub smbios_memory_type: i32,
    pub part_number: String,
}

#[derive(Debug, Clone)]
pub struct RamSpeedSummary {
    pub configured_mts: i32,
    pub rated_mts: i32,
    pub ram_type: String,
    pub xmp: XmpState,
    pub display: String,
}

pub fn rated_from_part_number(part_number: &str, ram_type: &str) -> i32 {
    if part_number.trim().is_empty() {
        return 0;
    }
    let text = part_number.to_ascii_uppercase();
    let ddr5 = ram_type.to_ascii_uppercase().contains("DDR5");
    let candidates: &[i32] = if ddr5 {
        &[4800, 5200, 5600, 6000, 6200, 6400, 6600, 6800, 7000, 7200, 7600, 8000, 8200, 8400, 8800]
    } else {
        &[2133, 2400, 2666, 2800, 2933, 3000, 3200, 3333, 3466, 3600, 3733, 3866, 4000, 4133, 4266, 4400, 4600]
    };
    let mut ordered = candidates.to_vec();
    ordered.sort_by(|a, b| b.cmp(a));
    for rate in ordered {
        let needle = rate.to_string();
        if let Some(idx) = text.find(&needle) {
            let before_ok = idx == 0 || !text.as_bytes()[idx - 1].is_ascii_digit();
            let after = idx + needle.len();
            let after_ok = after >= text.len() || !text.as_bytes()[after].is_ascii_digit();
            if before_ok && after_ok {
                return rate;
            }
        }
    }
    0
}

pub fn clock_mhz(mts: i32) -> i32 {
    if mts <= 0 {
        return 0;
    }
    // Match the previous helper: midpoint values round to even, so 2133 MT/s is a 1066 MHz clock.
    let half = mts as f64 / 2.0;
    let floor = half.floor();
    if (half - floor - 0.5).abs() < f64::EPSILON {
        if (floor as i32) % 2 == 0 {
            floor as i32
        } else {
            floor as i32 + 1
        }
    } else {
        half.round() as i32
    }
}

/// Formats a data rate as "3200 MT/s (1600 MHz clock)". Never labels MT/s as MHz.
pub fn format_speed(mts: i32) -> String {
    if mts <= 0 {
        return "unknown speed".into();
    }
    if mts % 2 == 0 {
        format!("{mts} MT/s ({} MHz clock)", mts / 2)
    } else {
        format!("{mts} MT/s ({:.1} MHz clock)", mts as f64 / 2.0)
    }
}

pub fn jedec_base_mts(ram_type: &str) -> i32 {
    let t = ram_type.to_ascii_uppercase();
    if t.contains("DDR5") {
        4800
    } else if t.contains("DDR4") {
        2133
    } else {
        0
    }
}

pub fn jedec_max_mts(ram_type: &str) -> i32 {
    let t = ram_type.to_ascii_uppercase();
    if t.contains("DDR5") {
        4800
    } else if t.contains("DDR4") {
        3200
    } else {
        0
    }
}

pub fn summarize(sticks: &[RamStickInfo]) -> RamSpeedSummary {
    if sticks.is_empty() {
        return RamSpeedSummary {
            configured_mts: 0,
            rated_mts: 0,
            ram_type: "Unknown".into(),
            xmp: XmpState::Unknown,
            display: "unknown speed".into(),
        };
    }
    let configured: Vec<i32> = sticks.iter().map(|s| s.configured_mts).filter(|v| *v > 0).collect();
    let configured_mts = configured.iter().copied().min().unwrap_or(0);
    let type_code = sticks.iter().map(|s| s.smbios_memory_type).find(|t| *t > 0).unwrap_or(0);
    let ram_type = classify_ram_type(type_code, configured_mts);
    let rated: Vec<i32> = sticks
        .iter()
        .map(|s| {
            if s.rated_mts > 0 {
                s.rated_mts
            } else {
                rated_from_part_number(&s.part_number, &ram_type)
            }
        })
        .filter(|v| *v > 0)
        .collect();
    let rated_mts = rated.iter().copied().min().unwrap_or(0);
    let xmp = evaluate_xmp(&ram_type, configured_mts, rated_mts);
    RamSpeedSummary {
        configured_mts,
        rated_mts,
        ram_type,
        xmp,
        display: format_speed(configured_mts),
    }
}

pub fn evaluate_xmp(ram_type: &str, configured_mts: i32, rated_mts: i32) -> XmpState {
    if configured_mts <= 0 {
        return XmpState::Unknown;
    }
    if rated_mts > 0 {
        if configured_mts >= rated_mts {
            return XmpState::On;
        }
        return if configured_mts <= jedec_max_mts(ram_type) || jedec_max_mts(ram_type) == 0 {
            XmpState::Off
        } else {
            XmpState::Unknown
        };
    }
    let upper = ram_type.to_ascii_uppercase();
    if upper.contains("DDR5") && configured_mts <= 4800 {
        return XmpState::Off;
    }
    if upper.contains("DDR4") && configured_mts <= 2666 {
        return XmpState::Off;
    }
    let jedec_base = jedec_base_mts(ram_type);
    if jedec_base > 0 && configured_mts > jedec_base && upper.contains("DDR5") {
        return XmpState::On;
    }
    if upper.contains("DDR4") && configured_mts > 2666 {
        return XmpState::On;
    }
    XmpState::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stick(configured: i32, rated: i32, ty: i32, part: &str) -> RamStickInfo {
        RamStickInfo {
            configured_mts: configured,
            rated_mts: rated,
            smbios_memory_type: ty,
            part_number: part.into(),
        }
    }

    #[test]
    fn ddr4_3200_xmp_on_reads_configured_equals_rated() {
        let summary = summarize(&[
            stick(3200, 3200, 26, "TEAMGROUP-UD4-3200"),
            stick(3200, 3200, 26, "LD4U16G32C16LG"),
        ]);
        assert_eq!(summary.configured_mts, 3200);
        assert_eq!(summary.ram_type, "DDR4");
        assert_eq!(summary.xmp, XmpState::On);
        assert_eq!(summary.display, "3200 MT/s (1600 MHz clock)");
    }

    #[test]
    fn ddr4_jedec_is_off() {
        let summary = summarize(&[stick(2133, 3200, 26, "")]);
        assert_eq!(summary.xmp, XmpState::Off);
        assert_eq!(summary.display, "2133 MT/s (1066.5 MHz clock)");
        let summary = summarize(&[stick(2400, 3200, 26, "")]);
        assert_eq!(summary.display, "2400 MT/s (1200 MHz clock)");
    }

    #[test]
    fn ddr5_6000_on_and_4800_off() {
        let on = summarize(&[stick(6000, 6000, 34, "")]);
        assert_eq!(on.ram_type, "DDR5");
        assert_eq!(on.xmp, XmpState::On);
        assert_eq!(on.display, "6000 MT/s (3000 MHz clock)");
        let off = summarize(&[stick(4800, 6000, 34, "")]);
        assert_eq!(off.xmp, XmpState::Off);
        assert_eq!(off.display, "4800 MT/s (2400 MHz clock)");
    }

    #[test]
    fn mixed_sticks_use_lowest_configured() {
        let summary = summarize(&[stick(3200, 3200, 26, ""), stick(2400, 3200, 26, "")]);
        assert_eq!(summary.configured_mts, 2400);
        assert_eq!(summary.xmp, XmpState::Off);
    }

    #[test]
    fn missing_configured_is_unknown() {
        let summary = summarize(&[stick(0, 3200, 26, "")]);
        assert_eq!(summary.configured_mts, 0);
        assert_eq!(summary.xmp, XmpState::Unknown);
        assert_eq!(summary.display, "unknown speed");
        assert_eq!(summarize(&[]).xmp, XmpState::Unknown);
    }

    #[test]
    fn part_number_gives_rating_when_smbios_missing() {
        assert_eq!(rated_from_part_number("TEAMGROUP-UD4-3200", "DDR4"), 3200);
        assert_eq!(rated_from_part_number("LD4U16G32C16LG", "DDR4"), 0);
        let summary = summarize(&[stick(2400, 0, 26, "TEAMGROUP-UD4-3200")]);
        assert_eq!(summary.rated_mts, 3200);
        assert_eq!(summary.xmp, XmpState::Off);
    }

    #[test]
    fn clock_is_half_the_data_rate() {
        assert_eq!(clock_mhz(3200), 1600);
        assert_eq!(clock_mhz(2133), 1066);
    }

    #[test]
    fn format_never_labels_mts_as_mhz_alone() {
        let text = format_speed(3200);
        assert!(text.contains("MT/s"));
        assert!(text.contains("MHz clock"));
        assert!(!text.starts_with("3200 MHz"));
    }
}
