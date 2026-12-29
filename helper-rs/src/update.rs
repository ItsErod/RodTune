pub const LATEST_RELEASE_API: &str = "https://api.github.com/repos/ItsErod/RodTune/releases/latest";

pub fn parse_version(value: &str) -> Option<(u32, u32, u32)> {
    let trimmed = value.trim().trim_start_matches(['v', 'V']);
    let mut parts = trimmed.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch_raw = parts.next().unwrap_or("0");
    let patch: String = patch_raw.chars().take_while(|c| c.is_ascii_digit()).collect();
    let patch = patch.parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(now), Some(next)) => next > now,
        _ => false,
    }
}

pub fn is_allowed_download_url(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        // Avoid extra crate: do a simple prefix check.
        return simple_allowed(url);
    };
    let _ = parsed;
    simple_allowed(url)
}

fn simple_allowed(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    if !lower.starts_with("https://") {
        return false;
    }
    lower.starts_with("https://api.github.com/repos/itserod/rodtune/releases/")
        || lower.starts_with("https://github.com/itserod/rodtune/releases/")
        || lower.contains("://objects.githubusercontent.com/")
        || lower.contains("://release-assets.githubusercontent.com/")
}

pub fn extract_hash(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 64 <= bytes.len() {
        if bytes[i..i + 64].iter().all(|b| b.is_ascii_hexdigit()) {
            let before_ok = i == 0 || !bytes[i - 1].is_ascii_hexdigit();
            let after_ok = i + 64 == bytes.len() || !bytes[i + 64].is_ascii_hexdigit();
            if before_ok && after_ok {
                return Some(text[i..i + 64].to_ascii_uppercase());
            }
        }
        i += 1;
    }
    None
}

pub fn hash_matches(file_bytes: &[u8], sha256_file_text: &str) -> bool {
    let Some(expected) = extract_hash(sha256_file_text) else {
        return false;
    };
    use sha2::{Digest, Sha256};
    let actual = hex::encode(Sha256::digest(file_bytes)).to_ascii_uppercase();
    actual == expected
}

// Dummy module path so we do not need the url crate.
mod url {
    pub struct Url;
    impl Url {
        pub fn parse(_url: &str) -> Result<Self, ()> {
            Err(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("1.4.1", "2.0.0"));
        assert!(!is_newer("2.0.0", "2.0.0"));
        assert!(!is_newer("2.0.0", "1.4.1"));
    }

    #[test]
    fn download_urls() {
        assert!(is_allowed_download_url("https://github.com/ItsErod/RodTune/releases/download/v2.0.0/RodTune-Helper.exe"));
        assert!(!is_allowed_download_url("https://evil.example/RodTune-Helper.exe"));
        assert!(!is_allowed_download_url("http://github.com/ItsErod/RodTune/releases/download/v2.0.0/RodTune-Helper.exe"));
    }

    #[test]
    fn hash_extract() {
        let hash = "A".repeat(64);
        assert_eq!(extract_hash(&hash).as_deref(), Some(hash.as_str()));
        assert!(extract_hash("nope").is_none());
    }
}
