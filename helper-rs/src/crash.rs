//! Crash history costs less as it ages. Events from the last 2 days count fully,
//! then the cost fades in a straight line to 0 at 14 days.

pub const FULL_DAYS: f64 = 2.0;
pub const ZERO_DAYS: f64 = 14.0;

pub fn factor(age_days: f64) -> f64 {
    if age_days <= FULL_DAYS {
        1.0
    } else if age_days >= ZERO_DAYS {
        0.0
    } else {
        (ZERO_DAYS - age_days) / (ZERO_DAYS - FULL_DAYS)
    }
}

pub fn weight(base_weight: i32, age_days: Option<f64>) -> i32 {
    match age_days {
        Some(days) => (base_weight as f64 * factor(days)).round() as i32,
        None => base_weight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_crashes_count_fully() {
        assert_eq!(factor(0.5), 1.0);
        assert_eq!(weight(4, Some(1.0)), 4);
    }

    #[test]
    fn fades_to_zero_at_14_days() {
        assert_eq!(factor(14.0), 0.0);
        assert_eq!(weight(4, Some(14.0)), 0);
        let mid = factor(8.0);
        assert!(mid > 0.4 && mid < 0.6);
    }
}
