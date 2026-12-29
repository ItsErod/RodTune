#![cfg(windows)]

use crate::win::http::ServerState;
use crate::win::process::open_url;
use crate::win::registry;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, InsertMenuW,
    LoadIconW, PostQuitMessage, RegisterClassW, SetForegroundWindow, TrackPopupMenu, TranslateMessage, CS_HREDRAW,
    CS_VREDRAW, CW_USEDEFAULT, HMENU, IDC_ARROW, IDI_APPLICATION, MF_CHECKED, MF_STRING, MF_UNCHECKED, MSG, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, WM_COMMAND, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_USER, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};

const TRAY_MSG: u32 = WM_USER + 1;
const ID_OPEN: usize = 1001;
const ID_SCAN: usize = 1002;
const ID_STARTUP: usize = 1003;
const ID_UPDATE: usize = 1004;
const ID_QUIT: usize = 1005;

static mut STATE_PTR: *const ServerState = std::ptr::null();

pub fn run(state: Arc<ServerState>) {
    unsafe {
        STATE_PTR = Arc::as_ptr(&state);
        let class_name = wide("RodTuneTray");
        let wnd = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hCursor: windows::Win32::UI::WindowsAndMessaging::LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wnd);
        let hwnd = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(wide(crate::brand::PRODUCT_NAME).as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            None,
            None,
            None,
            None,
        ).unwrap_or(HWND::default());
        add_icon(hwnd, &state.session.pairing_code);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            if state.quit.load(Ordering::SeqCst) {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        remove_icon(hwnd);
        let _ = DestroyWindow(hwnd);
    }
}

unsafe fn add_icon(hwnd: HWND, code: &str) {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: TRAY_MSG,
        hIcon: load_tray_icon(),
        ..Default::default()
    };
    let tip = format!("{}  code {code}", crate::brand::PRODUCT_NAME);
    for (i, ch) in tip.encode_utf16().take(127).enumerate() {
        data.szTip[i] = ch;
    }
    let _ = Shell_NotifyIconW(NIM_ADD, &data);
}

unsafe fn remove_icon(hwnd: HWND) {
    let data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    };
    let _ = Shell_NotifyIconW(NIM_DELETE, &data);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == TRAY_MSG {
        let mouse = lparam.0 as u32;
        if mouse == WM_LBUTTONUP {
            open_dashboard();
        } else if mouse == WM_RBUTTONUP {
            show_menu(hwnd);
        }
        return LRESULT(0);
    }
    if msg == WM_COMMAND {
        match wparam.0 & 0xffff {
            ID_OPEN | ID_SCAN => open_dashboard(),
            ID_STARTUP => toggle_startup(),
            ID_UPDATE => {
                let _ = crate::win::update::check(true, false);
            }
            ID_QUIT => {
                if !STATE_PTR.is_null() {
                    (*STATE_PTR).quit.store(true, Ordering::SeqCst);
                }
                PostQuitMessage(0);
            }
            _ => {}
        }
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn show_menu(hwnd: HWND) {
    let menu = CreatePopupMenu().unwrap_or(HMENU::default());
    let open_label = format!("Open {}", crate::brand::PRODUCT_NAME);
    let _ = InsertMenuW(menu, 0, MF_STRING, ID_OPEN, PCWSTR(wide(&open_label).as_ptr()));
    let _ = InsertMenuW(menu, 1, MF_STRING, ID_SCAN, PCWSTR(wide("Scan now").as_ptr()));
    let checked = if startup_enabled() { MF_CHECKED } else { MF_UNCHECKED };
    let _ = InsertMenuW(menu, 2, MF_STRING | checked, ID_STARTUP, PCWSTR(wide("Start with Windows").as_ptr()));
    let _ = InsertMenuW(menu, 3, MF_STRING, ID_UPDATE, PCWSTR(wide("Check for updates").as_ptr()));
    let _ = InsertMenuW(menu, 4, MF_STRING, ID_QUIT, PCWSTR(wide("Quit").as_ptr()));
    let _ = SetForegroundWindow(hwnd);
    let mut point = windows::Win32::Foundation::POINT::default();
    let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut point);
    let _ = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, point.x, point.y, 0, hwnd, None);
}

fn open_dashboard() {
    unsafe {
        if STATE_PTR.is_null() {
            return;
        }
        let state = &*STATE_PTR;
        let root = state.session.local_url.clone().unwrap_or_else(|| format!("{}/", crate::brand::SITE_ORIGIN));
        let root = if root.ends_with('/') { root } else { format!("{root}/") };
        let url = format!("{root}?port={}&token={}&scan=1", state.session.port, state.session.token);
        open_url(&url);
    }
}

fn startup_enabled() -> bool {
    registry::get_string("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "RodTune").is_some()
}

fn toggle_startup() {
    if startup_enabled() {
        registry::delete_value("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "RodTune");
    } else if let Ok(exe) = std::env::current_exe() {
        registry::set_string("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", "RodTune", &format!("\"{}\" --no-browser", exe.display()));
    }
}

fn load_tray_icon() -> windows::Win32::UI::WindowsAndMessaging::HICON {
    let bytes = include_bytes!("../../assets/app.ico");
    let path = std::env::temp_dir().join("fpstune-tray.ico");
    let _ = std::fs::write(&path, bytes);
    let wide_path: Vec<u16> = path.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::LoadImageW(
            None,
            PCWSTR(wide_path.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::IMAGE_ICON,
            16,
            16,
            windows::Win32::UI::WindowsAndMessaging::LR_LOADFROMFILE,
        )
        .ok()
        .map(|handle| windows::Win32::UI::WindowsAndMessaging::HICON(handle.0))
        .unwrap_or_else(|| LoadIconW(None, IDI_APPLICATION).unwrap_or_default())
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
