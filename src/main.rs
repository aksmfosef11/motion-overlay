#![windows_subsystem = "windows"]

mod motion;
mod overlay;
mod pattern;
mod settings;
mod settings_window;

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use winapi::shared::minwindef::*;
use winapi::shared::windef::*;
use winapi::shared::winerror::ERROR_ALREADY_EXISTS;
use winapi::um::commctrl::*;
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::processthreadsapi::{GetCurrentProcess, SetPriorityClass};
use winapi::um::shellapi::*;
use winapi::um::synchapi::CreateMutexW;
use winapi::um::winbase::BELOW_NORMAL_PRIORITY_CLASS;
use winapi::um::winnls::GetUserDefaultLangID;
use winapi::um::winnt::LONG;
use winapi::um::winuser::*;

use crate::settings::AppSettings;

const HOTKEY_TOGGLE_OVERLAY: i32 = 1;
const HOTKEY_EXIT_APP: i32 = 2;
const HOTKEY_TOGGLE_SETTINGS: i32 = 3;

const WM_TRAYICON: UINT = WM_USER + 1;

fn main() {
    unsafe {
        // The overlay is invisible on the desktop, so it is easy to start it twice.
        CreateMutexW(null_mut(), FALSE, wide_string("MotionOverlaySingleInstance").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let text = tr(
                "이미 실행 중입니다. Ctrl+Alt+S로 설정을 여세요.",
                "Already running. Press Ctrl+Alt+S to open the settings.",
            );
            MessageBoxW(null_mut(), wide_string(text).as_ptr(), wide_string("Motion Overlay").as_ptr(), MB_ICONINFORMATION);
            return;
        }

        // Never take processor time the game is waiting for.
        SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);

        // Real pixels, so the frame lines up with the monitor at any scaling.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let icc = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        };
        InitCommonControlsEx(&icc);

        let class_name = wide_string("MotionOverlay");
        let h_instance = GetModuleHandleW(null_mut());
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: h_instance,
            hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);

        // The crosshair gets its own small window: it stays put while the frame fades.
        let create_layer = || {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                null(),
                WS_POPUP,
                0, 0, 0, 0,
                null_mut(), null_mut(), h_instance, null_mut(),
            )
        };
        let hwnd = create_layer();
        let (settings, first_run) = AppSettings::load();
        overlay::init(hwnd, create_layer(), settings);

        RegisterHotKey(hwnd, HOTKEY_TOGGLE_OVERLAY, (MOD_CONTROL | MOD_ALT) as u32, 'O' as u32);
        RegisterHotKey(hwnd, HOTKEY_EXIT_APP, (MOD_CONTROL | MOD_ALT) as u32, 'Q' as u32);
        RegisterHotKey(hwnd, HOTKEY_TOGGLE_SETTINGS, (MOD_CONTROL | MOD_ALT) as u32, 'S' as u32);
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND,
            null_mut(), Some(foreground_changed), 0, 0, WINEVENT_OUTOFCONTEXT,
        );
        add_tray_icon(hwnd);

        if first_run {
            let _ = settings.save();
            settings_window::open(hwnd);
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            let settings_hwnd = overlay::settings_window();
            if !settings_hwnd.is_null() && IsDialogMessageW(settings_hwnd, &mut msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
    let tip = wide_string("Motion Overlay (Ctrl+Alt+S)");
    nid.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(NIM_ADD, &mut nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    Shell_NotifyIconW(NIM_DELETE, &mut nid);
}

unsafe extern "system" fn foreground_changed(
    _hook: HWINEVENTHOOK, _event: DWORD, _hwnd: HWND, _object: LONG, _child: LONG, _thread: DWORD, _time: DWORD,
) {
    overlay::on_foreground_changed();
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            overlay::on_raw_input(lparam as HRAWINPUT);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_TIMER if wparam == overlay::FADE_TIMER => {
            overlay::on_tick();
            0
        }
        WM_DISPLAYCHANGE => {
            overlay::on_display_changed();
            0
        }
        WM_TRAYICON => {
            if lparam as UINT == WM_LBUTTONDOWN || lparam as UINT == WM_RBUTTONDOWN {
                settings_window::open(hwnd);
            }
            0
        }
        WM_HOTKEY => {
            match wparam as i32 {
                HOTKEY_TOGGLE_OVERLAY => overlay::toggle(),
                HOTKEY_EXIT_APP => {
                    DestroyWindow(hwnd);
                }
                HOTKEY_TOGGLE_SETTINGS => settings_window::open(hwnd),
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            remove_tray_icon(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Picks the text for the user's language.
fn tr<'a>(ko: &'a str, en: &'a str) -> &'a str {
    const LANG_KOREAN: u16 = 0x12;
    if unsafe { GetUserDefaultLangID() } & 0x3ff == LANG_KOREAN { ko } else { en }
}

fn wide_string(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
