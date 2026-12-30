use std::cell::Cell;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

use winapi::shared::minwindef::*;
use winapi::shared::windef::*;
use winapi::um::commctrl::*;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::wingdi::*;
use winapi::um::winuser::*;

use crate::overlay;
use crate::settings::{AppSettings, FrameStyle, FRAME_SLIDERS, SLIDERS};
use crate::{tr, wide_string};

const CLIENT_WIDTH: i32 = 420;
const ROW: i32 = 32;

const ID_TRACK: i32 = 100; // + index into SLIDERS
const ID_EDIT: i32 = 200; // + index into SLIDERS
const ID_STYLE: i32 = 300; // + index into STYLES
const ID_COLOR: i32 = 310; // + index into COLORS
const ID_ONLY_IN_GAME: i32 = 320;
const ID_CROSSHAIR: i32 = 321;
const ID_WHITE_DOTS: i32 = 322;
const ID_PUBLISHED: i32 = 323;

const STYLES: [(FrameStyle, &str, &str); 3] = [
    (FrameStyle::Dots, "점", "Dots"),
    (FrameStyle::Horizon, "수평선", "Horizon"),
    (FrameStyle::Vignette, "비네트", "Vignette"),
];

const COLORS: [([u8; 4], &str); 3] = [
    ([255, 0, 255, 255], "Magenta"),
    ([0, 255, 0, 255], "Green"),
    ([0, 255, 255, 255], "Cyan"),
];

thread_local! {
    /// What Cancel goes back to.
    static ORIGINAL: Cell<AppSettings> = const { Cell::new(AppSettings::DEFAULT) };
    static FONT: Cell<HFONT> = const { Cell::new(null_mut()) };
    /// The window that was active before, normally the game.
    static PREVIOUS: Cell<HWND> = const { Cell::new(null_mut()) };
}

/// Opens the settings window, or brings the open one to the front.
pub unsafe fn open(owner: HWND) {
    let existing = overlay::settings_window();
    if !existing.is_null() {
        SetForegroundWindow(existing);
        return;
    }

    let h_instance = GetModuleHandleW(null_mut());
    let class_name = wide_string("MotionSettings");
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: h_instance,
        hIcon: null_mut(),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpszMenuName: null_mut(),
        lpszClassName: class_name.as_ptr(),
        hIconSm: null_mut(),
    };
    RegisterClassExW(&wc);

    let settings = overlay::settings();
    ORIGINAL.with(|o| o.set(settings));
    PREVIOUS.with(|p| p.set(GetForegroundWindow()));

    let monitor = overlay::monitor();
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    let hwnd = CreateWindowExW(
        WS_EX_DLGMODALFRAME,
        class_name.as_ptr(),
        wide_string(tr("멀미 방지 오버레이 설정", "Motion Overlay Settings")).as_ptr(),
        style,
        monitor.left + 100, monitor.top + 100, 0, 0,
        owner, null_mut(), h_instance, null_mut(),
    );
    overlay::set_settings_window(hwnd);

    let dpi = GetDpiForWindow(hwnd);
    FONT.with(|f| f.set(create_font(dpi)));
    let height = add_controls(&Layout { hwnd, dpi: dpi as i32 }, &settings);

    let mut rect = RECT { left: 0, top: 0, right: scale(CLIENT_WIDTH, dpi as i32), bottom: scale(height, dpi as i32) };
    AdjustWindowRectExForDpi(&mut rect, style, FALSE, WS_EX_DLGMODALFRAME, dpi);
    SetWindowPos(hwnd, null_mut(), 0, 0, rect.right - rect.left, rect.bottom - rect.top, SWP_NOMOVE | SWP_NOZORDER);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
}

fn scale(value: i32, dpi: i32) -> i32 {
    value * dpi / 96
}

struct Layout {
    hwnd: HWND,
    dpi: i32,
}

impl Layout {
    /// Adds a child control; position and size are in 96-DPI units.
    #[allow(clippy::too_many_arguments)]
    unsafe fn add(&self, class: &str, text: &str, style: DWORD, id: i32, x: i32, y: i32, w: i32, h: i32) -> HWND {
        let ex_style = if class == "EDIT" { WS_EX_CLIENTEDGE } else { 0 };
        let control = CreateWindowExW(
            ex_style,
            wide_string(class).as_ptr(),
            wide_string(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            scale(x, self.dpi), scale(y, self.dpi), scale(w, self.dpi), scale(h, self.dpi),
            self.hwnd, id as usize as HMENU, GetModuleHandleW(null_mut()), null_mut(),
        );
        SendMessageW(control, WM_SETFONT, FONT.with(|f| f.get()) as WPARAM, TRUE as LPARAM);
        control
    }

    unsafe fn label(&self, text: &str, x: i32, y: i32, w: i32, h: i32) {
        self.add("STATIC", text, 0, -1, x, y, w, h);
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn check(&self, text: &str, style: DWORD, id: i32, x: i32, y: i32, w: i32, checked: bool) {
        let control = self.add("BUTTON", text, style | WS_TABSTOP, id, x, y, w, 24);
        SendMessageW(control, BM_SETCHECK, if checked { BST_CHECKED } else { BST_UNCHECKED } as WPARAM, 0);
    }

    unsafe fn slider(&self, index: usize, y: i32, settings: &AppSettings) {
        let slider = &SLIDERS[index];
        let value = (slider.get)(settings);
        self.label(tr(slider.ko, slider.en), 12, y + 5, 128, 20);
        let track = self.add("msctls_trackbar32", "", TBS_HORZ | WS_TABSTOP, ID_TRACK + index as i32, 140, y, 210, 28);
        SendMessageW(track, TBM_SETRANGE, TRUE as WPARAM, MAKELONG(slider.min as u16, slider.max as u16) as LPARAM);
        SendMessageW(track, TBM_SETPOS, TRUE as WPARAM, value as LPARAM);
        let edit = self.add("EDIT", &value.to_string(), ES_NUMBER | WS_TABSTOP, ID_EDIT + index as i32, 356, y + 2, 50, 22);
        SendMessageW(edit, EM_SETLIMITTEXT as UINT, 3, 0);
    }
}

/// Returns the height the controls need.
unsafe fn add_controls(ui: &Layout, settings: &AppSettings) -> i32 {
    let mut y = 12;
    ui.label(
        tr(
            "게임에서 시점을 돌리면 화면 양옆에 나타납니다. (°는 시야각)\n이 창을 쓰는 동안은 '회전 시 농도'로 미리 보여줍니다.",
            "Appears at the sides when you turn the view. (° = visual angle)\nWhile this window is active, it shows the turning opacity.",
        ),
        12, y, CLIENT_WIDTH - 24, 36,
    );
    y += 44;

    ui.label(tr("모양", "Style"), 12, y + 4, 120, 20);
    for (i, (style, ko, en)) in STYLES.iter().enumerate() {
        let group = if i == 0 { WS_GROUP } else { 0 };
        let x = 146 + i as i32 * 88;
        ui.check(tr(ko, en), BS_AUTORADIOBUTTON | group, ID_STYLE + i as i32, x, y, 86, settings.rest_frame.style == *style);
    }
    y += ROW;

    for i in 0..FRAME_SLIDERS {
        ui.slider(i, y, settings);
        y += ROW;
    }
    ui.check(
        tr("점의 절반을 흰색으로 (어두운 게임용)", "Make half of the dots white (for dark games)"),
        BS_AUTOCHECKBOX | WS_GROUP, ID_WHITE_DOTS, 12, y, CLIENT_WIDTH - 24, settings.rest_frame.white_dots,
    );
    y += 26;
    ui.check(
        tr("게임 조작 중(마우스 커서가 숨겨진 상태)에만 표시", "Show only in-game (while the mouse cursor is hidden)"),
        BS_AUTOCHECKBOX, ID_ONLY_IN_GAME, 12, y, CLIENT_WIDTH - 24, settings.rest_frame.only_in_game,
    );
    y += ROW;
    ui.add(
        "BUTTON", tr("논문에서 쓴 값으로 되돌리기", "Reset to the values used in the studies"),
        BS_PUSHBUTTON | WS_TABSTOP, ID_PUBLISHED, 12, y, CLIENT_WIDTH - 24, 28,
    );
    y += ROW + 14;

    ui.check(
        tr("중앙 조준점 표시 (금지하는 게임에서는 끄세요)", "Centre cross (turn off where a game forbids it)"),
        BS_AUTOCHECKBOX, ID_CROSSHAIR, 12, y, CLIENT_WIDTH - 24, settings.crosshair.enabled,
    );
    y += ROW;
    for i in FRAME_SLIDERS..SLIDERS.len() {
        ui.slider(i, y, settings);
        y += ROW;
    }
    ui.label(tr("조준점 색상", "Cross colour"), 12, y + 4, 128, 20);
    for (i, (_, name)) in COLORS.iter().enumerate() {
        ui.add("BUTTON", name, BS_PUSHBUTTON | WS_TABSTOP, ID_COLOR + i as i32, 146 + i as i32 * 88, y, 82, 25);
    }
    y += ROW + 10;

    ui.label(
        tr(
            "Ctrl+Alt+O 켜기/끄기   Ctrl+Alt+S 설정   Ctrl+Alt+Q 종료",
            "Ctrl+Alt+O on/off   Ctrl+Alt+S settings   Ctrl+Alt+Q quit",
        ),
        12, y, CLIENT_WIDTH - 24, 20,
    );
    y += 30;
    ui.add("BUTTON", tr("저장", "Save"), BS_DEFPUSHBUTTON | WS_TABSTOP, IDOK, 120, y, 84, 30);
    ui.add("BUTTON", tr("취소", "Cancel"), BS_PUSHBUTTON | WS_TABSTOP, IDCANCEL, 216, y, 84, 30);
    y + 42
}

unsafe fn create_font(dpi: UINT) -> HFONT {
    let mut metrics: NONCLIENTMETRICSW = zeroed();
    metrics.cbSize = size_of::<NONCLIENTMETRICSW>() as UINT;
    SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS, metrics.cbSize, &mut metrics as *mut _ as *mut _, 0, dpi);
    CreateFontIndirectW(&metrics.lfMessageFont)
}

/// Applies one change to the current settings, live.
unsafe fn change(edit: impl FnOnce(&mut AppSettings)) {
    let mut settings = overlay::settings();
    edit(&mut settings);
    if settings != overlay::settings() {
        overlay::apply_settings(settings);
    }
}

unsafe fn set_edit_text(hwnd: HWND, index: i32, value: i32) {
    SetDlgItemTextW(hwnd, ID_EDIT + index, wide_string(&value.to_string()).as_ptr());
}

/// Loads the published values of a style and shows them in the controls.
unsafe fn use_published_values(hwnd: HWND, style: FrameStyle) {
    change(|s| s.rest_frame.use_published_values(style));
    let settings = overlay::settings();
    for (index, slider) in SLIDERS.iter().enumerate() {
        let (index, value) = (index as i32, (slider.get)(&settings));
        SendDlgItemMessageW(hwnd, ID_TRACK + index, TBM_SETPOS, TRUE as WPARAM, value as LPARAM);
        set_edit_text(hwnd, index, value);
    }
    CheckDlgButton(hwnd, ID_WHITE_DOTS, if settings.rest_frame.white_dots { BST_CHECKED } else { BST_UNCHECKED } as UINT);
}

/// Takes over a typed number, limited to the slider's range.
unsafe fn commit_edit(hwnd: HWND, index: i32) {
    let slider = &SLIDERS[index as usize];
    let typed = GetDlgItemInt(hwnd, ID_EDIT + index, null_mut(), FALSE) as i32;
    let value = typed.clamp(slider.min, slider.max);
    SendDlgItemMessageW(hwnd, ID_TRACK + index, TBM_SETPOS, TRUE as WPARAM, value as LPARAM);
    set_edit_text(hwnd, index, value);
    change(|s| (slider.set)(s, value));
}

/// Closes the window and hands the focus back to the game. Left to itself, Windows
/// would activate the owner: the overlay, which would then swallow the keyboard.
unsafe fn close(hwnd: HWND) {
    if GetForegroundWindow() == hwnd {
        SetForegroundWindow(PREVIOUS.with(|p| p.get()));
    }
    DestroyWindow(hwnd);
}

unsafe fn save(hwnd: HWND) {
    for index in 0..SLIDERS.len() as i32 {
        commit_edit(hwnd, index);
    }
    if let Err(error) = overlay::settings().save() {
        let text = format!("{}\n{error}", tr("설정을 저장하지 못했습니다.", "Could not save the settings."));
        MessageBoxW(hwnd, wide_string(&text).as_ptr(), null_mut(), MB_ICONERROR);
        return;
    }
    close(hwnd);
}

unsafe fn cancel(hwnd: HWND) {
    // Closing first: losing focus can still commit an edit field.
    close(hwnd);
    change(|s| *s = ORIGINAL.with(|o| o.get()));
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HSCROLL => {
            let index = GetDlgCtrlID(lparam as HWND) - ID_TRACK;
            if let Some(slider) = SLIDERS.get(index as usize) {
                let value = SendMessageW(lparam as HWND, TBM_GETPOS, 0, 0) as i32;
                set_edit_text(hwnd, index, value);
                change(|s| (slider.set)(s, value));
            }
            0
        }
        WM_COMMAND => {
            let id = LOWORD(wparam as u32) as i32;
            let checked = || IsDlgButtonChecked(hwnd, id) == BST_CHECKED as UINT;
            match (id, HIWORD(wparam as u32)) {
                (IDOK, BN_CLICKED) => save(hwnd),
                (IDCANCEL, BN_CLICKED) => cancel(hwnd),
                (ID_ONLY_IN_GAME, BN_CLICKED) => change(|s| s.rest_frame.only_in_game = checked()),
                (ID_WHITE_DOTS, BN_CLICKED) => change(|s| s.rest_frame.white_dots = checked()),
                (ID_PUBLISHED, BN_CLICKED) => use_published_values(hwnd, overlay::settings().rest_frame.style),
                (ID_CROSSHAIR, BN_CLICKED) => change(|s| s.crosshair.enabled = checked()),
                (_, BN_CLICKED) => {
                    if let Some((style, ..)) = STYLES.get((id - ID_STYLE) as usize) {
                        use_published_values(hwnd, *style);
                    } else if let Some((color, _)) = COLORS.get((id - ID_COLOR) as usize) {
                        change(|s| s.crosshair.color = *color);
                    }
                }
                (_, EN_KILLFOCUS) if SLIDERS.get((id - ID_EDIT) as usize).is_some() => commit_edit(hwnd, id - ID_EDIT),
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            cancel(hwnd);
            0
        }
        WM_DESTROY => {
            overlay::set_settings_window(null_mut());
            0
        }
        WM_NCDESTROY => {
            DeleteObject(FONT.with(|f| f.replace(null_mut())) as HGDIOBJ);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
