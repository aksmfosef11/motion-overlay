//! The overlay windows and the state that drives them.
//!
//! Everything runs on the UI thread. Between mouse movements no timer is running,
//! so an idle overlay costs no CPU.

use std::cell::Cell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::Instant;

use winapi::shared::minwindef::*;
use winapi::shared::windef::*;
use winapi::um::wingdi::*;
use winapi::um::winuser::*;

use crate::settings::AppSettings;
use crate::motion::Fader;
use crate::pattern::{self, View};

pub const FADE_TIMER: usize = 1;
/// Every opacity change makes Windows compose the whole screen again while the game
/// is busy, so changes are kept few: about 30 a second, and none too small to see.
const FADE_INTERVAL_MS: u32 = 33;
const MIN_ALPHA_STEP: u8 = 3;

struct State {
    settings: Cell<AppSettings>,
    enabled: Cell<bool>,
    frame: Cell<HWND>,
    crosshair: Cell<HWND>,
    settings_window: Cell<HWND>,
    /// The monitor the game is on.
    monitor: Cell<RECT>,
    pixels_per_cm: Cell<f32>,
    fader: Cell<Fader>,
    /// The opacity the frame window has now; trails `fader` by less than a step.
    shown_alpha: Cell<u8>,
    crosshair_shown: Cell<bool>,
    /// Mouse travel since the last tick.
    mouse_counts: Cell<f32>,
    /// None while the fade timer is stopped.
    last_tick: Cell<Option<Instant>>,
}

thread_local! {
    static STATE: State = const { State {
        settings: Cell::new(AppSettings::DEFAULT),
        enabled: Cell::new(true),
        frame: Cell::new(null_mut()),
        crosshair: Cell::new(null_mut()),
        settings_window: Cell::new(null_mut()),
        monitor: Cell::new(RECT { left: 0, top: 0, right: 0, bottom: 0 }),
        pixels_per_cm: Cell::new(1.0),
        fader: Cell::new(Fader::HIDDEN),
        shown_alpha: Cell::new(0),
        crosshair_shown: Cell::new(false),
        mouse_counts: Cell::new(0.0),
        last_tick: Cell::new(None),
    } };
}

pub unsafe fn init(frame: HWND, crosshair: HWND, settings: AppSettings) {
    STATE.with(|s| {
        s.frame.set(frame);
        s.crosshair.set(crosshair);
        s.settings.set(settings);
        listen_to_mouse(frame, true);
        use_monitor(s, monitor_of(GetForegroundWindow()));
    });
    repaint();
}

pub fn settings() -> AppSettings {
    STATE.with(|s| s.settings.get())
}

pub unsafe fn apply_settings(settings: AppSettings) {
    STATE.with(|s| s.settings.set(settings));
    repaint();
}

pub fn monitor() -> RECT {
    STATE.with(|s| s.monitor.get())
}

pub fn settings_window() -> HWND {
    STATE.with(|s| s.settings_window.get())
}

pub fn set_settings_window(hwnd: HWND) {
    STATE.with(|s| s.settings_window.set(hwnd));
}

pub unsafe fn toggle() {
    STATE.with(|s| {
        let enabled = !s.enabled.get();
        s.enabled.set(enabled);
        s.mouse_counts.set(0.0);
        s.fader.set(Fader::HIDDEN);
        listen_to_mouse(s.frame.get(), enabled);
        if !enabled {
            stop_timer(s);
            ShowWindow(s.frame.get(), SW_HIDE);
            ShowWindow(s.crosshair.get(), SW_HIDE);
        }
    });
    repaint();
}

/// Follows the game to whichever monitor it is on.
pub unsafe fn on_foreground_changed() {
    STATE.with(|s| {
        let foreground = GetForegroundWindow();
        if foreground.is_null() {
            return;
        }
        if foreground != s.settings_window.get() {
            let (old, new) = (s.monitor.get(), monitor_of(foreground));
            if EqualRect(&old, &new) == 0 {
                use_monitor(s, new);
                repaint();
            }
        }
        // Borderless games may have just put themselves on top.
        for hwnd in [s.crosshair.get(), s.frame.get()] {
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        wake(s);
    });
}

pub unsafe fn on_display_changed() {
    STATE.with(|s| use_monitor(s, monitor_of(GetForegroundWindow())));
    repaint();
}

pub unsafe fn on_raw_input(input: HRAWINPUT) {
    let mut raw: RAWINPUT = zeroed();
    let mut size = size_of::<RAWINPUT>() as UINT;
    let header_size = size_of::<RAWINPUTHEADER>() as UINT;
    let read = GetRawInputData(input, RID_INPUT, &mut raw as *mut _ as *mut _, &mut size, header_size);
    if read == UINT::MAX || raw.header.dwType != RIM_TYPEMOUSE {
        return;
    }
    let mouse = raw.data.mouse();
    // Absolute positions come from tablets and remote desktops, not from mouse-look.
    if mouse.usFlags & MOUSE_MOVE_ABSOLUTE != 0 || (mouse.lLastX == 0 && mouse.lLastY == 0) {
        return;
    }
    let counts = (mouse.lLastX as f32).hypot(mouse.lLastY as f32);
    STATE.with(|s| {
        s.mouse_counts.set(s.mouse_counts.get() + counts);
        wake(s);
    });
}

/// Advances the fade by one step and stops the timer once nothing changes.
pub unsafe fn on_tick() {
    STATE.with(|s| {
        let Some(last) = s.last_tick.get() else { return };
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().max(0.001);
        s.last_tick.set(Some(now));

        let counts = s.mouse_counts.replace(0.0);
        let frame = s.settings.get().rest_frame;
        let settings_window = s.settings_window.get();
        let preview = !settings_window.is_null() && GetForegroundWindow() == settings_window;
        let in_game = !frame.only_in_game || cursor_hidden();

        let mut fader = s.fader.get();
        let settled = if preview {
            // Preview at full strength while the user is adjusting it.
            fader.fade_to(frame.rest_opacity.max(frame.turn_opacity) as f32 / 100.0, dt)
        } else if in_game {
            fader.follow_mouse(&frame, counts / dt, dt)
        } else {
            fader.fade_to(0.0, dt)
        };
        s.fader.set(fader);

        let new = alpha(fader.opacity);
        let change = new.abs_diff(s.shown_alpha.get());
        if change >= MIN_ALPHA_STEP || (settled && change > 0) {
            set_opacity(s.frame.get(), new);
            s.shown_alpha.set(new);
        }
        if s.crosshair_shown.replace(preview || in_game) != (preview || in_game) {
            set_opacity(s.crosshair.get(), crosshair_alpha(s));
        }
        if settled {
            stop_timer(s);
        }
    });
}

unsafe fn wake(s: &State) {
    if s.enabled.get() && s.last_tick.get().is_none() {
        s.last_tick.set(Some(Instant::now()));
        SetTimer(s.frame.get(), FADE_TIMER, FADE_INTERVAL_MS, None);
    }
}

unsafe fn stop_timer(s: &State) {
    s.last_tick.set(None);
    KillTimer(s.frame.get(), FADE_TIMER);
}

/// Mouse-look games hide the cursor; menus and the desktop show it.
unsafe fn cursor_hidden() -> bool {
    let mut info: CURSORINFO = zeroed();
    info.cbSize = size_of::<CURSORINFO>() as DWORD;
    GetCursorInfo(&mut info) != 0 && (info.flags & CURSOR_SHOWING == 0 || info.hCursor.is_null())
}

/// Raw input only observes the mouse. Unlike a low-level hook it sits outside the
/// input path, so it cannot delay the game's own input.
unsafe fn listen_to_mouse(hwnd: HWND, listen: bool) {
    let device = RAWINPUTDEVICE {
        usUsagePage: 1, // generic desktop
        usUsage: 2,     // mouse
        dwFlags: if listen { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if listen { hwnd } else { null_mut() },
    };
    RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as UINT);
}

unsafe fn monitor_of(hwnd: HWND) -> RECT {
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as DWORD;
    GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY), &mut info);
    info.rcMonitor
}

unsafe fn use_monitor(s: &State, monitor: RECT) {
    s.monitor.set(monitor);
    s.pixels_per_cm.set(pixels_per_cm(&monitor));
}

/// Pixel density from the size the monitor reports about itself.
unsafe fn pixels_per_cm(monitor: &RECT) -> f32 {
    let mut info: MONITORINFOEXW = zeroed();
    info.cbSize = size_of::<MONITORINFOEXW>() as DWORD;
    let handle = MonitorFromRect(monitor, MONITOR_DEFAULTTOPRIMARY);
    GetMonitorInfoW(handle, &mut info as *mut _ as *mut MONITORINFO);
    let dc = CreateDCW(null(), info.szDevice.as_ptr(), null(), null());
    let millimetres = GetDeviceCaps(dc, HORZSIZE);
    DeleteDC(dc);

    let width = (monitor.right - monitor.left) as f32;
    // Projectors and virtual displays report nothing useful; assume a 27" monitor.
    let centimetres = if (150..=2500).contains(&millimetres) { millimetres as f32 / 10.0 } else { 59.7 };
    width / centimetres
}

fn alpha(opacity: f32) -> u8 {
    (opacity * 255.0).round() as u8
}

fn crosshair_alpha(s: &State) -> u8 {
    if s.crosshair_shown.get() { 255 } else { 0 }
}

/// Redraws both windows after a change of settings, monitor or visibility.
unsafe fn repaint() {
    STATE.with(|s| {
        if !s.enabled.get() {
            return;
        }
        let settings = s.settings.get();
        let monitor = s.monitor.get();
        let (w, h) = (monitor.right - monitor.left, monitor.bottom - monitor.top);
        if w <= 0 || h <= 0 {
            return;
        }

        let distance = settings.rest_frame.viewing_distance as f32 * s.pixels_per_cm.get();
        let view = View { width: w, height: h, distance };
        s.shown_alpha.set(alpha(s.fader.get().opacity));
        paint(s.frame.get(), monitor.left, monitor.top, w, h, s.shown_alpha.get(), |buf| {
            pattern::draw_rest_frame(buf, view, &settings.rest_frame)
        });
        ShowWindow(s.frame.get(), SW_SHOWNOACTIVATE);
        wake(s);

        if settings.crosshair.enabled {
            let side = settings.crosshair.size as i32;
            let (x, y) = (monitor.left + (w - side) / 2, monitor.top + (h - side) / 2);
            paint(s.crosshair.get(), x, y, side, side, crosshair_alpha(s), |buf| {
                pattern::draw_crosshair(buf, side, &settings.crosshair)
            });
            ShowWindow(s.crosshair.get(), SW_SHOWNOACTIVATE);
        } else {
            ShowWindow(s.crosshair.get(), SW_HIDE);
        }
    });
}

fn blend(alpha: u8) -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: AC_SRC_OVER,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: AC_SRC_ALPHA,
    }
}

/// Changes only the window's opacity; the compositor keeps the image.
/// The window stays up even at zero: hiding it whenever a menu opens could make
/// Windows switch how it presents the game, which some displays show as a flicker.
unsafe fn set_opacity(hwnd: HWND, alpha: u8) {
    let (none, no_size) = (null_mut(), null_mut());
    UpdateLayeredWindow(hwnd, null_mut(), none, no_size, null_mut(), none, 0, &mut blend(alpha), ULW_ALPHA);
}

/// Replaces the image of a layered window and moves it into place.
unsafe fn paint(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, alpha: u8, draw: impl FnOnce(&mut [u32])) {
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as DWORD;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h; // top-down
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;

    let mut bits = null_mut();
    let bitmap = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bitmap.is_null() {
        return;
    }
    draw(std::slice::from_raw_parts_mut(bits as *mut u32, w as usize * h as usize));

    let dc = CreateCompatibleDC(null_mut());
    let old = SelectObject(dc, bitmap as HGDIOBJ);
    let (mut position, mut size, mut origin) = (POINT { x, y }, SIZE { cx: w, cy: h }, POINT { x: 0, y: 0 });
    UpdateLayeredWindow(hwnd, null_mut(), &mut position, &mut size, dc, &mut origin, 0, &mut blend(alpha), ULW_ALPHA);
    SelectObject(dc, old);
    DeleteDC(dc);
    DeleteObject(bitmap as HGDIOBJ);
}
