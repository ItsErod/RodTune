use crate::PRODUCTION_ORIGIN;

const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

pub fn origin_allowed(origin: Option<&str>) -> bool {
    let Some(origin) = origin.map(str::trim).filter(|s| !s.is_empty()) else {
        return false;
    };
    if origin.eq_ignore_ascii_case(crate::PRODUCTION_ORIGIN) || origin.eq_ignore_ascii_case(crate::LEGACY_ORIGIN) {
        return true;
    }
    localhost_origin(origin)
}

fn localhost_origin(origin: &str) -> bool {
    let lower = origin.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("http://localhost") {
        r
    } else if let Some(r) = lower.strip_prefix("http://127.0.0.1") {
        r
    } else {
        return false;
    };
    rest.is_empty() || (rest.starts_with(':') && rest[1..].chars().all(|c| c.is_ascii_digit()) && rest.len() > 1)
}

pub fn create_code() -> String {
    let mut bytes = [0u8; 6];
    getrandom::getrandom(&mut bytes).expect("rng");
    bytes.iter().map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char).collect()
}

pub fn create_token() -> String {
    let mut bytes = [0u8; 24];
    getrandom::getrandom(&mut bytes).expect("rng");
    hex::encode(bytes)
}

pub fn create_history_key() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("rng");
    hex::encode(bytes)
}

pub fn history_key_valid(key: &str) -> bool {
    let key = key.trim();
    key.len() == 64 && key.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

pub fn fixed_equals(left: Option<&str>, right: Option<&str>) -> bool {
    match (left, right) {
        (Some(a), Some(b)) => {
            let a = a.as_bytes();
            let b = b.as_bytes();
            if a.len() != b.len() {
                return false;
            }
            let mut diff = 0u8;
            for i in 0..a.len() {
                diff |= a[i] ^ b[i];
            }
            diff == 0
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_allowlist() {
        assert!(origin_allowed(Some("https://fpstune.erod.dev")));
        assert!(origin_allowed(Some("https://rodtune.erod.dev")));
        assert!(origin_allowed(Some("http://localhost:5173")));
        assert!(origin_allowed(Some("http://127.0.0.1:4173")));
        assert!(!origin_allowed(Some("https://evil.example")));
        assert!(!origin_allowed(Some("http://localhost.evil.com")));
        assert!(!origin_allowed(None));
        assert!(!origin_allowed(Some("")));
    }

    #[test]
    fn pairing_code_shape() {
        let code = create_code();
        assert_eq!(code.len(), 6);
        assert!(!code.contains('0'));
        assert!(!code.contains('O'));
        assert!(fixed_equals(Some(&code), Some(&code)));
        assert!(!fixed_equals(Some(&code), Some("XXXXXX")));
    }

    #[test]
    fn history_key_is_64_hex() {
        let key = create_history_key();
        assert!(history_key_valid(&key));
        assert!(!history_key_valid("abc"));
    }
}
