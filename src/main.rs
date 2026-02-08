#![windows_subsystem = "windows"]

mod settings;

use std::ptr::null_mut;
use std::mem::zeroed;
use std::cell::UnsafeCell;

use winapi::shared::minwindef::*;
use winapi::shared::windef::*;
use winapi::um::wingdi::*;
use winapi::um::winuser::*;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::commctrl::*;
use winapi::um::shellapi::*;

use crate::settings::AppSettings;

const HOTKEY_TOGGLE_OVERLAY: i32 = 1;
const HOTKEY_EXIT_APP: i32 = 2;
const HOTKEY_TOGGLE_SETTINGS: i32 = 3;

const ID_CROSSHAIR_ENABLE: i32 = 101;
const ID_CROSSHAIR_SIZE: i32 = 102;
const ID_CROSSHAIR_SIZE_EDIT: i32 = 112;
const ID_CROSSHAIR_THICKNESS: i32 = 103;
const ID_CROSSHAIR_THICKNESS_EDIT: i32 = 113;
const ID_FRAME_ENABLE: i32 = 104;
const ID_FRAME_THICKNESS: i32 = 105;
const ID_FRAME_THICKNESS_EDIT: i32 = 115;
const ID_FRAME_OPACITY: i32 = 106;
const ID_FRAME_OPACITY_EDIT: i32 = 116;
const ID_SAVE: i32 = 107;
const ID_CANCEL: i32 = 108;
const ID_COLOR_MAGENTA: i32 = 120;
const ID_COLOR_GREEN: i32 = 121;
const ID_COLOR_CYAN: i32 = 122;

const WM_TRAYICON: UINT = WM_USER + 1;

struct GlobalState {
    settings: UnsafeCell<AppSettings>,
    overlay_visible: UnsafeCell<bool>,
    hwnd_overlay: UnsafeCell<HWND>,
    hwnd_settings: UnsafeCell<HWND>,
}

unsafe impl Sync for GlobalState {}

static STATE: GlobalState = GlobalState {
    settings: UnsafeCell::new(AppSettings::new_const()),
    overlay_visible: UnsafeCell::new(true),
    hwnd_overlay: UnsafeCell::new(null_mut()),
    hwnd_settings: UnsafeCell::new(null_mut()),
};

fn main() {
    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        };
        InitCommonControlsEx(&icc);

        *STATE.settings.get() = AppSettings::load();
        
        let class_name = wide_string("MotionOverlay");
        let h_instance = GetModuleHandleW(null_mut());

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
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

        let sw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let sh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let sx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let sy = GetSystemMetrics(SM_YVIRTUALSCREEN);

        *STATE.hwnd_overlay.get() = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            wide_string("").as_ptr(),
            WS_POPUP | WS_VISIBLE,
            sx, sy, sw, sh,
            null_mut(), null_mut(), h_instance, null_mut(),
        );

        let hwnd = *STATE.hwnd_overlay.get();
        SetLayeredWindowAttributes(hwnd, RGB(1, 1, 1), 0, LWA_COLORKEY);
        draw_overlay(hwnd);

        RegisterHotKey(hwnd, HOTKEY_TOGGLE_OVERLAY, (MOD_CONTROL | MOD_ALT) as u32, 'O' as u32);
        RegisterHotKey(hwnd, HOTKEY_EXIT_APP, (MOD_CONTROL | MOD_ALT) as u32, 'Q' as u32);
        RegisterHotKey(hwnd, HOTKEY_TOGGLE_SETTINGS, (MOD_CONTROL | MOD_ALT) as u32, 'S' as u32);

        add_tray_icon(hwnd);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            let settings_hwnd = *STATE.hwnd_settings.get();
            if settings_hwnd != null_mut() && IsDialogMessageW(settings_hwnd, &mut msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
    let tip = wide_string("Motion Overlay Settings");
    for (i, &c) in tip.iter().enumerate().take(128) {
        nid.szTip[i] = c;
    }
    Shell_NotifyIconW(NIM_ADD, &mut nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    Shell_NotifyIconW(NIM_DELETE, &mut nid);
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TRAYICON => {
            if lparam as UINT == WM_LBUTTONDOWN || lparam as UINT == WM_RBUTTONDOWN {
                if (*STATE.hwnd_settings.get()).is_null() {
                    show_settings_dialog();
                } else {
                    SetForegroundWindow(*STATE.hwnd_settings.get());
                }
            }
            0
        }
        WM_HOTKEY => {
            match wparam as i32 {
                HOTKEY_TOGGLE_OVERLAY => {
                    let vis = &mut *STATE.overlay_visible.get();
                    *vis = !*vis;
                    ShowWindow(*STATE.hwnd_overlay.get(), if *vis { SW_SHOW } else { SW_HIDE });
                    if *vis { draw_overlay(*STATE.hwnd_overlay.get()); }
                }
                HOTKEY_EXIT_APP => PostQuitMessage(0),
                HOTKEY_TOGGLE_SETTINGS => {
                    if (*STATE.hwnd_settings.get()).is_null() {
                        show_settings_dialog();
                    } else {
                        SetForegroundWindow(*STATE.hwnd_settings.get());
                    }
                }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            remove_tray_icon(hwnd);
            UnregisterHotKey(hwnd, HOTKEY_TOGGLE_OVERLAY);
            UnregisterHotKey(hwnd, HOTKEY_EXIT_APP);
            UnregisterHotKey(hwnd, HOTKEY_TOGGLE_SETTINGS);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn draw_overlay(hwnd: HWND) {
    let settings = &*STATE.settings.get();
    let hdc = GetDC(hwnd);
    let mut rect: RECT = zeroed();
    GetClientRect(hwnd, &mut rect);
    let w = rect.right;
    let h = rect.bottom;

    let mem_dc = CreateCompatibleDC(hdc);
    let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
    let old = SelectObject(mem_dc, mem_bmp as *mut _);

    let brush = CreateSolidBrush(RGB(1, 1, 1));
    FillRect(mem_dc, &rect, brush);
    DeleteObject(brush as *mut _);

    if settings.frame.enabled {
        let fb = CreateSolidBrush(RGB(settings.frame.color[0], settings.frame.color[1], settings.frame.color[2]));
        let bs = ((w.min(h) as f32) * settings.frame.thickness_percent / 100.0) as i32;
        FillRect(mem_dc, &RECT { left: 0, top: 0, right: w, bottom: bs }, fb);
        FillRect(mem_dc, &RECT { left: 0, top: h - bs, right: w, bottom: h }, fb);
        FillRect(mem_dc, &RECT { left: 0, top: bs, right: bs, bottom: h - bs }, fb);
        FillRect(mem_dc, &RECT { left: w - bs, top: bs, right: w, bottom: h - bs }, fb);
        DeleteObject(fb as *mut _);
    }

    if settings.crosshair.enabled {
        let cx = w / 2;
        let cy = h / 2;
        let sz = (settings.crosshair.size / 2.0) as i32;
        let pen = CreatePen(PS_SOLID as i32, settings.crosshair.thickness as i32,
            RGB(settings.crosshair.color[0], settings.crosshair.color[1], settings.crosshair.color[2]));
        let oldp = SelectObject(mem_dc, pen as *mut _);
        MoveToEx(mem_dc, cx - sz, cy, null_mut()); LineTo(mem_dc, cx + sz, cy);
        MoveToEx(mem_dc, cx, cy - sz, null_mut()); LineTo(mem_dc, cx, cy + sz);
        SelectObject(mem_dc, oldp);
        DeleteObject(pen as *mut _);
    }

    BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old);
    DeleteObject(mem_bmp as *mut _);
    DeleteDC(mem_dc);
    ReleaseDC(hwnd, hdc);
}

unsafe fn show_settings_dialog() {
    let h_instance = GetModuleHandleW(null_mut());
    let class_name = wide_string("MotionSettings");

    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(settings_proc),
        cbClsExtra: 0, cbWndExtra: 0,
        hInstance: h_instance,
        hIcon: null_mut(),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpszMenuName: null_mut(),
        lpszClassName: class_name.as_ptr(),
        hIconSm: null_mut(),
    };
    RegisterClassExW(&wc);

    *STATE.hwnd_settings.get() = CreateWindowExW(
        WS_EX_DLGMODALFRAME,
        class_name.as_ptr(),
        wide_string("Settings").as_ptr(),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        100, 100, 400, 440,
        *STATE.hwnd_overlay.get(), null_mut(), h_instance, null_mut(),
    );

    let settings = &*STATE.settings.get();
    let dlg = *STATE.hwnd_settings.get();
    let y = |row: i32| 10 + row * 32;

    create_label_wide(dlg, "Ctrl+Alt+O : Toggle Overlay", 10, y(0), 370);
    create_label_wide(dlg, "Ctrl+Alt+S : Open Settings", 10, y(1), 370);
    create_label_wide(dlg, "Ctrl+Alt+Q : Exit Program", 10, y(1) + 18, 370);

    create_checkbox(dlg, "Crosshair Enable", 10, y(3), 150, ID_CROSSHAIR_ENABLE, settings.crosshair.enabled);
    create_label(dlg, "Size:", 10, y(4));
    create_trackbar(dlg, 70, y(4), 180, ID_CROSSHAIR_SIZE, 10, 100, settings.crosshair.size as i32);
    create_edit(dlg, 260, y(4), 50, ID_CROSSHAIR_SIZE_EDIT, settings.crosshair.size as i32);
    create_label(dlg, "Thick:", 10, y(5));
    create_trackbar(dlg, 70, y(5), 180, ID_CROSSHAIR_THICKNESS, 1, 10, settings.crosshair.thickness as i32);
    create_edit(dlg, 260, y(5), 50, ID_CROSSHAIR_THICKNESS_EDIT, settings.crosshair.thickness as i32);
    create_label(dlg, "Color:", 10, y(6));
    create_color_button(dlg, "Magenta", 70, y(6), 70, ID_COLOR_MAGENTA, RGB(255, 0, 255));
    create_color_button(dlg, "Green", 150, y(6), 60, ID_COLOR_GREEN, RGB(0, 255, 0));
    create_color_button(dlg, "Cyan", 220, y(6), 60, ID_COLOR_CYAN, RGB(0, 255, 255));
    create_checkbox(dlg, "Frame Enable", 10, y(7) + 10, 150, ID_FRAME_ENABLE, settings.frame.enabled);
    create_label(dlg, "Thick%:", 10, y(8) + 10);
    create_trackbar(dlg, 70, y(8) + 10, 180, ID_FRAME_THICKNESS, 1, 10, settings.frame.thickness_percent as i32);
    create_edit(dlg, 260, y(8) + 10, 50, ID_FRAME_THICKNESS_EDIT, settings.frame.thickness_percent as i32);
    create_label(dlg, "Opacity:", 10, y(9) + 10);
    create_trackbar(dlg, 70, y(9) + 10, 180, ID_FRAME_OPACITY, 0, 100, settings.frame.opacity as i32);
    create_edit(dlg, 260, y(9) + 10, 50, ID_FRAME_OPACITY_EDIT, settings.frame.opacity as i32);
    create_button(dlg, "Save", 100, y(11) + 10, 80, ID_SAVE);
    create_button(dlg, "Cancel", 200, y(11) + 10, 80, ID_CANCEL);
}

unsafe fn create_label(p: HWND, t: &str, x: i32, y: i32) {
    CreateWindowExW(0, wide_string("STATIC").as_ptr(), wide_string(t).as_ptr(),
        WS_CHILD | WS_VISIBLE, x, y + 5, 55, 20, p, null_mut(), GetModuleHandleW(null_mut()), null_mut());
}

unsafe fn create_label_wide(p: HWND, t: &str, x: i32, y: i32, w: i32) {
    CreateWindowExW(0, wide_string("STATIC").as_ptr(), wide_string(t).as_ptr(),
        WS_CHILD | WS_VISIBLE, x, y, w, 18, p, null_mut(), GetModuleHandleW(null_mut()), null_mut());
}

unsafe fn create_checkbox(p: HWND, t: &str, x: i32, y: i32, w: i32, id: i32, c: bool) {
    let h = CreateWindowExW(0, wide_string("BUTTON").as_ptr(), wide_string(t).as_ptr(),
        WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX as u32, x, y, w, 25, p, id as HMENU, GetModuleHandleW(null_mut()), null_mut());
    if c { SendMessageW(h, BM_SETCHECK, BST_CHECKED as WPARAM, 0); }
}

unsafe fn create_trackbar(p: HWND, x: i32, y: i32, w: i32, id: i32, min: i32, max: i32, val: i32) {
    let h = CreateWindowExW(0, wide_string("msctls_trackbar32").as_ptr(), null_mut(),
        WS_CHILD | WS_VISIBLE | TBS_HORZ as u32, x, y, w, 28, p, id as HMENU, GetModuleHandleW(null_mut()), null_mut());
    SendMessageW(h, TBM_SETRANGE, TRUE as WPARAM, makelong(min as u16, max as u16) as LPARAM);
    SendMessageW(h, TBM_SETPOS, TRUE as WPARAM, val as LPARAM);
}

unsafe fn create_edit(p: HWND, x: i32, y: i32, w: i32, id: i32, val: i32) {
    let h = CreateWindowExW(WS_EX_CLIENTEDGE, wide_string("EDIT").as_ptr(), wide_string(&val.to_string()).as_ptr(),
        WS_CHILD | WS_VISIBLE | ES_NUMBER as u32, x, y + 2, w, 22, p, id as HMENU, GetModuleHandleW(null_mut()), null_mut());
    SendMessageW(h, EM_SETLIMITTEXT as u32, 3, 0);
}

unsafe fn create_button(p: HWND, t: &str, x: i32, y: i32, w: i32, id: i32) {
    CreateWindowExW(0, wide_string("BUTTON").as_ptr(), wide_string(t).as_ptr(),
        WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32, x, y, w, 30, p, id as HMENU, GetModuleHandleW(null_mut()), null_mut());
}

unsafe fn create_color_button(p: HWND, t: &str, x: i32, y: i32, w: i32, id: i32, _color: u32) {
    CreateWindowExW(0, wide_string("BUTTON").as_ptr(), wide_string(t).as_ptr(),
        WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32, x, y, w, 25, p, id as HMENU, GetModuleHandleW(null_mut()), null_mut());
}

unsafe fn get_edit_value(hwnd: HWND, id: i32) -> i32 {
    let mut buf = [0u16; 16];
    GetDlgItemTextW(hwnd, id, buf.as_mut_ptr(), 16);
    let s: String = String::from_utf16_lossy(&buf);
    s.trim_matches('\0').parse().unwrap_or(0)
}

unsafe fn apply_settings_live(hwnd: HWND) {
    let s = &mut *STATE.settings.get();
    s.crosshair.enabled = SendMessageW(GetDlgItem(hwnd, ID_CROSSHAIR_ENABLE), BM_GETCHECK, 0, 0) != 0;
    s.crosshair.size = SendMessageW(GetDlgItem(hwnd, ID_CROSSHAIR_SIZE), TBM_GETPOS, 0, 0) as f32;
    s.crosshair.thickness = SendMessageW(GetDlgItem(hwnd, ID_CROSSHAIR_THICKNESS), TBM_GETPOS, 0, 0) as f32;
    s.frame.enabled = SendMessageW(GetDlgItem(hwnd, ID_FRAME_ENABLE), BM_GETCHECK, 0, 0) != 0;
    s.frame.thickness_percent = SendMessageW(GetDlgItem(hwnd, ID_FRAME_THICKNESS), TBM_GETPOS, 0, 0) as f32;
    s.frame.opacity = SendMessageW(GetDlgItem(hwnd, ID_FRAME_OPACITY), TBM_GETPOS, 0, 0) as f32;
    draw_overlay(*STATE.hwnd_overlay.get());
}

unsafe fn set_crosshair_color(r: u8, g: u8, b: u8) {
    let s = &mut *STATE.settings.get();
    s.crosshair.color = [r, g, b, 255];
    draw_overlay(*STATE.hwnd_overlay.get());
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HSCROLL => {
            let trackbar = lparam as HWND;
            let val = SendMessageW(trackbar, TBM_GETPOS, 0, 0) as i32;
            let id = GetDlgCtrlID(trackbar);
            let edit_id = match id {
                ID_CROSSHAIR_SIZE => ID_CROSSHAIR_SIZE_EDIT,
                ID_CROSSHAIR_THICKNESS => ID_CROSSHAIR_THICKNESS_EDIT,
                ID_FRAME_THICKNESS => ID_FRAME_THICKNESS_EDIT,
                ID_FRAME_OPACITY => ID_FRAME_OPACITY_EDIT,
                _ => 0,
            };
            if edit_id != 0 {
                SetDlgItemTextW(hwnd, edit_id, wide_string(&val.to_string()).as_ptr());
            }
            apply_settings_live(hwnd);
            0
        }
        WM_COMMAND => {
            let code = HIWORD(wparam as u32) as u32;
            let id = LOWORD(wparam as u32) as i32;
            if code == BN_CLICKED as u32 && (id == ID_CROSSHAIR_ENABLE || id == ID_FRAME_ENABLE) {
                apply_settings_live(hwnd);
            }
            if code == BN_CLICKED as u32 {
                match id {
                    ID_COLOR_MAGENTA => set_crosshair_color(255, 0, 255),
                    ID_COLOR_GREEN => set_crosshair_color(0, 255, 0),
                    ID_COLOR_CYAN => set_crosshair_color(0, 255, 255),
                    _ => {}
                }
            }
            if code == EN_KILLFOCUS as u32 {
                let (track_id, min, max) = match id {
                    ID_CROSSHAIR_SIZE_EDIT => (ID_CROSSHAIR_SIZE, 10, 100),
                    ID_CROSSHAIR_THICKNESS_EDIT => (ID_CROSSHAIR_THICKNESS, 1, 10),
                    ID_FRAME_THICKNESS_EDIT => (ID_FRAME_THICKNESS, 1, 10),
                    ID_FRAME_OPACITY_EDIT => (ID_FRAME_OPACITY, 0, 100),
                    _ => (0, 0, 0),
                };
                if track_id != 0 {
                    let val = get_edit_value(hwnd, id).clamp(min, max);
                    SendMessageW(GetDlgItem(hwnd, track_id), TBM_SETPOS, TRUE as WPARAM, val as LPARAM);
                    SetDlgItemTextW(hwnd, id, wide_string(&val.to_string()).as_ptr());
                    apply_settings_live(hwnd);
                }
            }
            match id {
                ID_SAVE => {
                    apply_settings_live(hwnd);
                    let s = &*STATE.settings.get();
                    let _ = s.save();
                    DestroyWindow(hwnd);
                }
                ID_CANCEL => { DestroyWindow(hwnd); }
                _ => {}
            }
            0
        }
        WM_DESTROY => { *STATE.hwnd_settings.get() = null_mut(); 0 }
        WM_CLOSE => { DestroyWindow(hwnd); 0 }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn wide_string(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
fn makelong(lo: u16, hi: u16) -> i32 { ((lo as u32) | ((hi as u32) << 16)) as i32 }
