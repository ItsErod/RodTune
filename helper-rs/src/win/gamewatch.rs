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
    let output = crate::win::process::run("tasklist", "/FO CSV /NH", 8000);
    for line in output.lines() {
        let name = line.split(',').next().unwrap_or("").trim_matches('"').to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        if catalog::match_game(&name).is_some() {
            return true;
        }
        if EXTRA_GAMES.iter().any(|token| name.contains(token)) {
            return true;
        }
    }
    false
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
