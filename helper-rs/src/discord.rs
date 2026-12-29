use crate::names::clean_name;

pub const HANDSHAKE_OPCODE: i32 = 0;
pub const FRAME_OPCODE: i32 = 1;
pub const DEFAULT_TIMEOUT_MS: u64 = 1000;

pub fn is_usable_client_id(client_id: Option<&str>) -> bool {
    let Some(value) = client_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return false;
    };
    if value.to_ascii_uppercase().contains("YOUR_DISCORD") || value.to_ascii_uppercase().contains("PLACEHOLDER") {
        return false;
    }
    value.chars().all(|c| c.is_ascii_digit()) && (16..=22).contains(&value.len())
}

pub fn encode_frame(opcode: i32, json: &str) -> Vec<u8> {
    let payload = json.as_bytes();
    let mut buffer = vec![0u8; 8 + payload.len()];
    buffer[0..4].copy_from_slice(&opcode.to_le_bytes());
    buffer[4..8].copy_from_slice(&(payload.len() as i32).to_le_bytes());
    buffer[8..].copy_from_slice(payload);
    buffer
}

pub fn name_from_ready_json(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    if value.get("evt")?.as_str()? != "READY" {
        return None;
    }
    let user = value.get("data")?.get("user")?;
    if let Some(global) = user.get("global_name").and_then(|v| v.as_str()) {
        if let Some(clean) = clean_name(Some(global)) {
            return Some(clean);
        }
    }
    clean_name(user.get("username").and_then(|v| v.as_str()))
}

pub fn user_id_from_ready_json(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    if value.get("evt")?.as_str()? != "READY" {
        return None;
    }
    let id = value.get("data")?.get("user")?.get("id")?.as_str()?.trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_id_rules() {
        assert!(is_usable_client_id(Some("1585326949662859286")));
        assert!(!is_usable_client_id(Some("YOUR_DISCORD_CLIENT_ID")));
        assert!(!is_usable_client_id(Some("abc")));
    }

    #[test]
    fn ready_json_prefers_global_name() {
        let json = r#"{"evt":"READY","data":{"user":{"id":"123","username":"rod","global_name":"Ethan"}}}"#;
        assert_eq!(name_from_ready_json(json).as_deref(), Some("Ethan"));
        assert_eq!(user_id_from_ready_json(json).as_deref(), Some("123"));
    }

    #[test]
    fn frame_header_is_little_endian() {
        let frame = encode_frame(0, "{}");
        assert_eq!(&frame[0..4], &0i32.to_le_bytes());
        assert_eq!(&frame[4..8], &2i32.to_le_bytes());
    }
}
