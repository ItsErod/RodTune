use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub onboarding_done: bool,
    pub auto_fix_background: bool,
    pub never_run_in_game: bool,
    pub notifications: bool,
    pub start_with_windows: bool,
    pub advanced_fixes: bool,
    pub temperature_unit: String,
    pub discord_webhook: String,
    pub discord_channel_label: String,
    pub last_before_fps: Option<f32>,
    pub last_after_fps: Option<f32>,
    pub last_before_score: Option<i32>,
    pub last_after_score: Option<i32>,
    #[serde(default)]
    pub leaderboard_opt_in: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            onboarding_done: false,
            auto_fix_background: true,
            never_run_in_game: true,
            notifications: true,
            start_with_windows: true,
            advanced_fixes: false,
            temperature_unit: "C".into(),
            discord_webhook: String::new(),
            discord_channel_label: String::new(),
            last_before_fps: None,
            last_after_fps: None,
            last_before_score: None,
            last_after_score: None,
            leaderboard_opt_in: false,
        }
    }
}

impl AppSettings {
    pub fn sanitize(mut self) -> Self {
        self.temperature_unit = "C".into();
        if !self.never_run_in_game {
            self.never_run_in_game = true;
        }
        self
    }
}

pub fn webhook_ok(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://discord.com/api/webhooks/")
        || lower.starts_with("https://discordapp.com/api/webhooks/")
        || lower.starts_with("https://canary.discord.com/api/webhooks/")
        || lower.starts_with("https://ptb.discord.com/api/webhooks/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperature_stays_celsius() {
        let mut settings = AppSettings::default();
        settings.temperature_unit = "F".into();
        settings.never_run_in_game = false;
        let clean = settings.sanitize();
        assert_eq!(clean.temperature_unit, "C");
        assert!(clean.never_run_in_game);
    }

    #[test]
    fn webhook_allowlist() {
        assert!(webhook_ok("https://discord.com/api/webhooks/1/abc"));
        assert!(!webhook_ok("https://evil.example/api/webhooks/1/abc"));
        assert!(!webhook_ok("http://discord.com/api/webhooks/1/abc"));
    }
}
