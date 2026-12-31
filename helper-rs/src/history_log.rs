use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub backup_id: Option<String>,
    pub timestamp_utc: String,
    pub title: String,
    pub detail: String,
    pub safe: bool,
    pub auto: bool,
    pub undone: bool,
}

pub fn day_label(timestamp_utc: &str) -> String {
    if timestamp_utc.len() >= 10 {
        timestamp_utc[..10].to_string()
    } else {
        timestamp_utc.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_label_uses_date_prefix() {
        assert_eq!(day_label("2026-12-30T10:24:00Z"), "2026-12-30");
    }
}
