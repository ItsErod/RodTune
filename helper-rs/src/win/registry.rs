#![cfg(windows)]

use windows::core::PCWSTR;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_BINARY, REG_DWORD, REG_OPTION_NON_VOLATILE,
    REG_SZ, REG_VALUE_TYPE,
};

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn hive(name: &str) -> HKEY {
    if name.eq_ignore_ascii_case("HKLM") {
        HKEY_LOCAL_MACHINE
    } else {
        HKEY_CURRENT_USER
    }
}

pub fn get_dword(hive_name: &str, path: &str, name: &str) -> Option<u32> {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegOpenKeyExW(hive(hive_name), PCWSTR(path_w.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let name_w = wide(name);
        let mut kind = REG_VALUE_TYPE::default();
        let mut data = [0u8; 4];
        let mut len = 4u32;
        let ok = RegQueryValueExW(key, PCWSTR(name_w.as_ptr()), None, Some(&mut kind), Some(data.as_mut_ptr()), Some(&mut len)).is_ok();
        let _ = RegCloseKey(key);
        if ok && kind == REG_DWORD {
            Some(u32::from_le_bytes(data))
        } else {
            None
        }
    }
}

pub fn get_string(hive_name: &str, path: &str, name: &str) -> Option<String> {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegOpenKeyExW(hive(hive_name), PCWSTR(path_w.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let name_w = wide(name);
        let mut kind = REG_VALUE_TYPE::default();
        let mut len = 0u32;
        let _ = RegQueryValueExW(key, PCWSTR(name_w.as_ptr()), None, Some(&mut kind), None, Some(&mut len));
        if len == 0 {
            let _ = RegCloseKey(key);
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let ok = RegQueryValueExW(key, PCWSTR(name_w.as_ptr()), None, Some(&mut kind), Some(buf.as_mut_ptr()), Some(&mut len)).is_ok();
        let _ = RegCloseKey(key);
        if !ok {
            return None;
        }
        if kind == REG_SZ {
            let u16s: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            let end = u16s.iter().position(|c| *c == 0).unwrap_or(u16s.len());
            Some(String::from_utf16_lossy(&u16s[..end]))
        } else {
            None
        }
    }
}

pub fn value_names(hive_name: &str, path: &str) -> Vec<String> {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegOpenKeyExW(hive(hive_name), PCWSTR(path_w.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return Vec::new();
        }
        let mut names = Vec::new();
        let mut index = 0u32;
        loop {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let status = RegEnumValueW(key, index, windows::core::PWSTR(buf.as_mut_ptr()), &mut len, None, None, None, None);
            if status.is_err() {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
            index += 1;
        }
        let _ = RegCloseKey(key);
        names
    }
}

pub fn subkey_names(hive_name: &str, path: &str) -> Vec<String> {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegOpenKeyExW(hive(hive_name), PCWSTR(path_w.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return Vec::new();
        }
        let mut names = Vec::new();
        let mut index = 0u32;
        loop {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            let status = RegEnumKeyExW(key, index, windows::core::PWSTR(buf.as_mut_ptr()), &mut len, None, windows::core::PWSTR::null(), None, None);
            if status.is_err() {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
            index += 1;
        }
        let _ = RegCloseKey(key);
        names
    }
}

pub fn get_binary(hive_name: &str, path: &str, name: &str) -> Option<Vec<u8>> {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegOpenKeyExW(hive(hive_name), PCWSTR(path_w.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let name_w = wide(name);
        let mut kind = REG_VALUE_TYPE::default();
        let mut len = 0u32;
        let _ = RegQueryValueExW(key, PCWSTR(name_w.as_ptr()), None, Some(&mut kind), None, Some(&mut len));
        if len == 0 {
            let _ = RegCloseKey(key);
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let ok = RegQueryValueExW(key, PCWSTR(name_w.as_ptr()), None, Some(&mut kind), Some(buf.as_mut_ptr()), Some(&mut len)).is_ok();
        let _ = RegCloseKey(key);
        if ok {
            buf.truncate(len as usize);
            Some(buf)
        } else {
            None
        }
    }
}

pub fn set_dword(hive_name: &str, path: &str, name: &str, value: u32) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegCreateKeyExW(
            hive(hive_name),
            PCWSTR(path_w.as_ptr()),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
        .is_err()
        {
            return false;
        }
        let name_w = wide(name);
        let bytes = value.to_le_bytes();
        let ok = RegSetValueExW(key, PCWSTR(name_w.as_ptr()), 0, REG_DWORD, Some(&bytes)).is_ok();
        let _ = RegCloseKey(key);
        ok
    }
}

pub fn set_string(hive_name: &str, path: &str, name: &str, value: &str) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegCreateKeyExW(
            hive(hive_name),
            PCWSTR(path_w.as_ptr()),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
        .is_err()
        {
            return false;
        }
        let name_w = wide(name);
        let mut data = wide(value);
        let bytes = std::slice::from_raw_parts(data.as_mut_ptr() as *const u8, data.len() * 2);
        let ok = RegSetValueExW(key, PCWSTR(name_w.as_ptr()), 0, REG_SZ, Some(bytes)).is_ok();
        let _ = RegCloseKey(key);
        ok
    }
}

pub fn set_binary(hive_name: &str, path: &str, name: &str, value: &[u8]) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegCreateKeyExW(
            hive(hive_name),
            PCWSTR(path_w.as_ptr()),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
        .is_err()
        {
            return false;
        }
        let name_w = wide(name);
        let ok = RegSetValueExW(key, PCWSTR(name_w.as_ptr()), 0, REG_BINARY, Some(value)).is_ok();
        let _ = RegCloseKey(key);
        ok
    }
}

pub fn delete_value(hive_name: &str, path: &str, name: &str) {
    unsafe {
        let mut key = HKEY::default();
        let path_w = wide(path);
        if RegOpenKeyExW(hive(hive_name), PCWSTR(path_w.as_ptr()), 0, KEY_WRITE, &mut key).is_ok() {
            let name_w = wide(name);
            let _ = RegDeleteValueW(key, PCWSTR(name_w.as_ptr()));
            let _ = RegCloseKey(key);
        }
    }
}

pub fn capture(hive_name: &str, path: &str, name: &str) -> crate::models::RegistryBackupEntry {
    if let Some(v) = get_dword(hive_name, path, name) {
        return crate::models::RegistryBackupEntry {
            hive: hive_name.into(),
            path: path.into(),
            name: name.into(),
            kind: "DWord".into(),
            existed: true,
            value: Some(v.to_string()),
        };
    }
    if let Some(v) = get_string(hive_name, path, name) {
        return crate::models::RegistryBackupEntry {
            hive: hive_name.into(),
            path: path.into(),
            name: name.into(),
            kind: "String".into(),
            existed: true,
            value: Some(v),
        };
    }
    crate::models::RegistryBackupEntry {
        hive: hive_name.into(),
        path: path.into(),
        name: name.into(),
        kind: "DWord".into(),
        existed: false,
        value: None,
    }
}

pub fn restore(entry: &crate::models::RegistryBackupEntry) {
    if !entry.existed {
        delete_value(&entry.hive, &entry.path, &entry.name);
        return;
    }
    if entry.kind.eq_ignore_ascii_case("String") {
        if let Some(v) = &entry.value {
            set_string(&entry.hive, &entry.path, &entry.name, v);
        }
    } else if let Some(v) = &entry.value {
        if let Ok(n) = v.parse::<u32>() {
            set_dword(&entry.hive, &entry.path, &entry.name, n);
        }
    }
}
