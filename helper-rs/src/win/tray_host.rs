//! Tiny tray host. The GUI process starts only when the window is open.

#![cfg(windows)]

use crate::win::engine;
use crate::win::gamewatch;
use crate::win::store;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE};

static QUIT: AtomicBool = AtomicBool::new(false);

pub fn run(start_ui: bool) {
    if !claim_tray() {
        signal_show_ui();
        return;
    }
    let _ = std::thread::spawn(|| {
        let _ = crate::win::update::check(true, false);
    });
    spawn_background();
    crate::win::trace_setup::ensure_from_tray();
    crate::win::logger::spawn();
    crate::win::grok_api::start();
    if start_ui {
        launch_ui();
    }
    run_tray_loop();
}

pub fn launch_ui() {
    if focus_ui() {
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--ui").spawn();
    }
}

fn launch_flyout() {
    unsafe {
        if FindWindowW(None, w!("FPSTune tray")).is_ok() {
            return;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--flyout").spawn();
    }
}

fn claim_tray() -> bool {
    unsafe {
        let handle = CreateMutexW(None, true, w!("Local\\FPSTuneTray"));
        match handle {
            Ok(_handle) => {
                windows::Win32::Foundation::GetLastError() != windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            }
            Err(_) => false,
        }
    }
}

fn signal_show_ui() {
    unsafe {
        if let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, w!("Local\\FPSTuneShowUi")) {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}

fn show_event() -> HANDLE {
    unsafe { CreateEventW(None, false, false, w!("Local\\FPSTuneShowUi")).unwrap_or(HANDLE::default()) }
}

fn run_tray_loop() {
    let icon = load_icon();
    let menu = Menu::new();
    let open = MenuItem::new("Open FPSTune", true, None);
    let scan = MenuItem::new("Optimize", true, None);
    let quit = MenuItem::new("Quit", true, None);
    let _ = menu.append(&open);
    let _ = menu.append(&scan);
    let _ = menu.append(&quit);
    let tray = TrayIconBuilder::new()
        .with_tooltip("FPSTune")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .build();
    let Ok(_tray) = tray else { return };
    let event = show_event();
    loop {
        if QUIT.load(Ordering::SeqCst) {
            break;
        }
        unsafe {
            if WaitForSingleObject(event, 80) == WAIT_OBJECT_0 {
                launch_ui();
            }
        }
        if let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if matches!(ev, TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }) {
                launch_flyout();
            }
        }
        if let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == open.id() || ev.id == scan.id() {
                launch_ui();
            } else if ev.id == quit.id() {
                QUIT.store(true, Ordering::SeqCst);
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    unsafe {
        let _ = CloseHandle(event);
    }
}

fn focus_ui() -> bool {
    unsafe {
        let Ok(hwnd) = FindWindowW(None, w!("FPSTune")) else {
            return false;
        };
        if hwnd.0.is_null() {
            return false;
        }
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
        true
    }
}

fn spawn_background() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(45));
        if QUIT.load(Ordering::SeqCst) {
            break;
        }
        let settings = store::load_settings();
        if !settings.auto_fix_background {
            continue;
        }
        if settings.never_run_in_game && gamewatch::game_running() {
            continue;
        }
        if let Some(outcome) = engine::background_safe_pass() {
            if settings.notifications {
                let count = outcome.applied.iter().filter(|f| f.ok).count();
                if count > 0 {
                    notify(&format!("Fixed {count} things slowing your games down"));
                }
            }
        }
    });
}

fn notify(text: &str) {
    let _ = crate::win::process::powershell(
        &format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; $xml = New-Object Windows.Data.Xml.Dom.XmlDocument; $xml.LoadXml('<toast><visual><binding template=\"ToastGeneric\"><text>FPSTune</text><text>{}</text></binding></visual></toast>'); $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('FPSTune').Show($toast)",
            text.replace('\'', "")
        ),
        8000,
    );
}

fn load_icon() -> Icon {
    let bytes = include_bytes!("../../assets/app.ico");
    if let Ok(img) = image::load_from_memory(bytes) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if let Ok(icon) = Icon::from_rgba(rgba.into_raw(), w, h) {
            return icon;
        }
    }
    Icon::from_rgba(vec![62, 203, 255, 255], 1, 1).unwrap_or_else(|_| {
        Icon::from_rgba(vec![0, 0, 0, 255], 1, 1).expect("tray icon")
    })
}
