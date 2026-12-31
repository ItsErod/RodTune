//! Recommended per-game settings and reversible config edits.

pub struct GameProfile {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub const PROFILES: &[GameProfile] = &[
    GameProfile { id: "fortnite", title: "Fortnite", summary: "Fullscreen, VSync off, motion blur off." },
    GameProfile { id: "valorant", title: "Valorant", summary: "Fullscreen, VSync off, low latency friendly defaults." },
    GameProfile { id: "cs2", title: "CS2", summary: "Fullscreen, VSync off, uncapped FPS max." },
    GameProfile { id: "overwatch", title: "Overwatch 2", summary: "Fullscreen, VSync off, reduced buffering." },
];

pub fn apply_ini_keys(text: &str, keys: &[(&str, &str)]) -> String {
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    for (key, value) in keys {
        let mut found = false;
        for line in &mut lines {
            let trimmed = line.trim_start();
            if trimmed.to_ascii_lowercase().starts_with(&format!("{}=", key.to_ascii_lowercase())) {
                *line = format!("{key}={value}");
                found = true;
                break;
            }
        }
        if !found {
            lines.push(format!("{key}={value}"));
        }
    }
    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn apply_cs2_keys(text: &str, keys: &[(&str, &str)]) -> String {
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    for (key, value) in keys {
        let mut found = false;
        for line in &mut lines {
            if line.contains(&format!("\"{key}\"")) {
                *line = format!("\t\"{key}\"\t\t\"{value}\"");
                found = true;
                break;
            }
        }
        if !found {
            lines.push(format!("\t\"{key}\"\t\t\"{value}\""));
        }
    }
    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn fortnite_keys() -> &'static [(&'static str, &'static str)] {
    &[
        ("FullscreenMode", "0"),
        ("PreferredFullscreenMode", "0"),
        ("bUseVSync", "False"),
        ("bMotionBlur", "False"),
    ]
}

pub fn valorant_keys() -> &'static [(&'static str, &'static str)] {
    &[("FullscreenMode", "0"), ("bUseVSync", "False"), ("bUseDynamicResolution", "False")]
}

pub fn overwatch_keys() -> &'static [(&'static str, &'static str)] {
    &[
        ("FullscreenWindow", "0"),
        ("FullscreenWindowEnabled", "0"),
        ("VerticalSync", "0"),
        ("Reflex", "1"),
        ("ReduceBuffering", "1"),
    ]
}

pub fn cs2_keys() -> &'static [(&'static str, &'static str)] {
    &[
        ("setting.fullscreen", "1"),
        ("setting.nowindowborder", "0"),
        ("setting.mat_vsync", "0"),
        ("setting.fps_max", "0"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_edit_replaces_and_adds() {
        let next = apply_ini_keys("bUseVSync=True\n", fortnite_keys());
        assert!(next.contains("bUseVSync=False"));
        assert!(next.contains("FullscreenMode=0"));
        assert!(next.contains("bMotionBlur=False"));
    }

    #[test]
    fn cs2_edit_keeps_quoted_keys() {
        let next = apply_cs2_keys("\"setting.mat_vsync\"\t\t\"1\"\n", cs2_keys());
        assert!(next.contains("\"setting.mat_vsync\""));
        assert!(next.contains("\"0\""));
        assert!(next.contains("setting.fps_max"));
    }
}
