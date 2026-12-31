#![cfg(windows)]

use crate::catalog;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible,
};

const EXTRA_GAMES: &[&str] = &[
    "valorant-win64-shipping",
    "cs2",
    "r5apex",
    "fortniteclient-win64-shipping",
    "cod",
    "modernwarfare",
    "overwatch",
    "destiny2",
    "eldenring",
    "bg3",
    "minecraft",
    "robloxplayerbeta",
    "league of legends",
    "leagueoflegends",
];

pub fn game_running() -> bool {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static CACHE: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    if let Ok(guard) = CACHE.lock() {
        if let Some((when, value)) = *guard {
            if when.elapsed() < Duration::from_millis(800) {
                return value;
            }
        }
    }
    let value = fullscreen_app() || known_game_process();
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((Instant::now(), value));
    }
    value
}

pub fn fullscreen_app() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == HWND::default() || !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == std::process::id() {
            return false;
        }
        let mut rect = windows::Win32::Foundation::RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let screen_w = windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
            windows::Win32::UI::WindowsAndMessaging::SM_CXSCREEN,
        );
        let screen_h = windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
            windows::Win32::UI::WindowsAndMessaging::SM_CYSCREEN,
        );
        width >= screen_w - 4 && height >= screen_h - 4 && screen_w > 0
    }
}

pub fn known_game_process() -> bool {
    active_game().is_some()
}

pub fn active_game() -> Option<(u32, String)> {
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_err() {
            let _ = windows::Win32::Foundation::CloseHandle(snap);
            return None;
        }
        loop {
            let name = String::from_utf16_lossy(&entry.szExeFile)
                .trim_end_matches('\0')
                .to_ascii_lowercase();
            if catalog::match_game(&name).is_some() || EXTRA_GAMES.iter().any(|token| name.contains(token)) {
                let pid = entry.th32ProcessID;
                let _ = windows::Win32::Foundation::CloseHandle(snap);
                return Some((pid, name));
            }
            if Process32NextW(snap, &mut entry).is_err() {
                break;
            }
        }
        let _ = windows::Win32::Foundation::CloseHandle(snap);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_tokens_cover_common_exes() {
        assert!(EXTRA_GAMES.iter().any(|t| "cs2.exe".contains(t)));
        assert!(EXTRA_GAMES.iter().any(|t| "r5apex.exe".contains(t)));
    }
}
