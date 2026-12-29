pub const DISCORD_SOURCE: &str = "Discord";
pub const WINDOWS_SOURCE: &str = "Windows account";
pub const PC_SOURCE: &str = "PC name";

pub fn clean_name(value: Option<&str>) -> Option<String> {
    let text = value?.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.chars().take(40).collect())
}

pub fn resolve(discord: Option<&str>, windows_display: Option<&str>, windows_user: Option<&str>, pc: Option<&str>) -> (String, String) {
    if let Some(name) = clean_name(discord) {
        return (name, DISCORD_SOURCE.into());
    }
    if let Some(name) = clean_name(windows_display) {
        return (name, WINDOWS_SOURCE.into());
    }
    if let Some(name) = clean_name(windows_user) {
        return (name, WINDOWS_SOURCE.into());
    }
    (clean_name(pc).unwrap_or_else(|| "this PC".into()), PC_SOURCE.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_discord_then_windows() {
        let (name, source) = resolve(Some("Ethan"), Some("erod"), Some("erod"), Some("PC"));
        assert_eq!(name, "Ethan");
        assert_eq!(source, DISCORD_SOURCE);
        let (name, source) = resolve(None, None, Some("erod"), Some("PC"));
        assert_eq!(name, "erod");
        assert_eq!(source, WINDOWS_SOURCE);
    }
}
