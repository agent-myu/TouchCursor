#![windows_subsystem = "windows"]
// touch-cursor v0.2 — 仕様は SPEC.md
// - トレイアイコン常駐、タップでパッド表示/隠す
// - パッド: ドラッグ=相対カーソル移動(自前カーソル描画+実カーソル同期)
//           タップ=左クリック / 長押し=右クリック / 2本指上下=ホイール
// - 右下の緊急停止ボタン / Ctrl+Alt+Q = 完全終了
// - トレイのメニューから手動アップデート確認

use std::collections::HashMap;
use std::ffi::c_void;

type Hwnd = isize;
type Hinstance = isize;
type Lresult = isize;

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CONTEXTMENU: u32 = 0x007B;
const WM_TOUCH: u32 = 0x0240;
const WM_HOTKEY: u32 = 0x0312;
const WM_TIMER: u32 = 0x0113;
const WM_TRAYICON: u32 = 0x0401;

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

const TOUCHEVENTF_MOVE: u32 = 0x0001;
const TOUCHEVENTF_DOWN: u32 = 0x0002;
const TOUCHEVENTF_UP: u32 = 0x0004;

const INPUT_MOUSE: u32 = 0;
const MOUSEEVENTF_MOVE: u32 = 0x0001;
const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
const MOUSEEVENTF_WHEEL: u32 = 0x0800;
const WHEEL_DELTA: i32 = 120;

const MOD_ALT: u32 = 0x0001;
const MOD_CONTROL: u32 = 0x0002;
const VK_P: i32 = 0x50;
const VK_Q: i32 = 0x51;
const HOTKEY_TOGGLE: i32 = 1;
const HOTKEY_QUIT: i32 = 2;

const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOACTIVATE: u32 = 0x0010;
const HWND_TOPMOST: Hwnd = -1;
const LWA_ALPHA: u32 = 0x0000_0002;
const IDC_ARROW: usize = 32512;
const IDI_APPLICATION: usize = 32512;
const DT_CENTER: u32 = 0x0000_0001;
const DT_VCENTER: u32 = 0x0000_0004;
const DT_SINGLELINE: u32 = 0x0000_0020;
const TRANSPARENT_BK: i32 = 1;

const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 0x0000_0001;
const NIF_ICON: u32 = 0x0000_0002;
const NIF_TIP: u32 = 0x0000_0004;
const TPM_RETURNCMD: u32 = 0x0100;
const MENU_TOGGLE: usize = 1001;
const MENU_QUIT: usize = 1002;
const MENU_UPDATE: usize = 1003;

const MB_OK: u32 = 0x0000_0000;
const MB_OKCANCEL: u32 = 0x0000_0001;
const MB_ICONINFORMATION: u32 = 0x0000_0040;
const IDOK: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
    lprivate: u32,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> Lresult>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct TouchInput {
    x: i32,
    y: i32,
    h_source: isize,
    dw_id: u32,
    dw_flags: u32,
    dw_mask: u32,
    dw_time: u32,
    dw_extra_info: usize,
    cx_contact: u32,
    cy_contact: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    type_: u32,
    _align: u32,
    mi: MouseInput,
}

#[repr(C)]
struct PaintStruct {
    hdc: isize,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct NotifyIconDataW {
    cb_size: u32,
    _pad0: u32,
    hwnd: Hwnd,
    uid: u32,
    flags: u32,
    callback_message: u32,
    _pad1: u32,
    hicon: isize,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_version: u32,
    _pad2: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    _pad3: u32,
    guid_item: [u8; 16],
    h_balloon_icon: isize,
}

#[link(name = "user32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn RegisterClassW(wc: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Hwnd,
        menu: isize,
        instance: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn PostQuitMessage(code: i32);
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetLayeredWindowAttributes(hwnd: Hwnd, key: u32, alpha: u8, flags: u32) -> i32;
    fn RegisterTouchWindow(hwnd: Hwnd, flags: u32) -> i32;
    fn GetTouchInputInfo(handle: isize, count: u32, inputs: *mut TouchInput, size: i32) -> i32;
    fn CloseTouchInputHandle(handle: isize) -> i32;
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    fn LoadCursorW(instance: Hinstance, name: usize) -> isize;
    fn LoadIconW(instance: Hinstance, name: usize) -> isize;
    fn RegisterHotKey(hwnd: Hwnd, id: i32, mods: u32, vk: u32) -> i32;
    fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> isize;
    fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
    fn GetTickCount64() -> u64;
    fn Sleep(ms: u32);
    fn SetTimer(hwnd: Hwnd, id: usize, elapse: u32, proc: isize) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Hwnd, rect: *const Rect) -> i32;
    fn DestroyMenu(menu: isize) -> i32;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn GetCursorPos(pt: *mut Point) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, typ: u32) -> i32;
    fn DrawTextW(hdc: isize, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(msg: u32, data: *mut NotifyIconDataW) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> isize;
    fn FillRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    fn DeleteObject(obj: isize) -> i32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn CreateFontW(
        h: i32, w: i32, esc: i32, ori: i32, weight: i32,
        italic: u32, underline: u32, strike: u32, charset: u32,
        out_prec: u32, clip_prec: u32, quality: u32, pitch: u32,
        face: *const u16,
    ) -> isize;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
    fn Polygon(hdc: isize, points: *const Point, count: i32) -> i32;
    fn CreatePen(style: i32, width: i32, color: u32) -> isize;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ---------- 設定 ----------
const GAIN: f32 = 1.9;
const TAP_MAX_MS: u64 = 600;
const TAP_MAX_MOVE: f32 = 30.0;
const LONGPRESS_MS: u64 = 500; // 長押し = 右クリック
const WHEEL_STEP_PX: f32 = 28.0;
const ALPHA_PAD: u8 = 46;
const STOP_SIZE: i32 = 64;

// ---------- 状態 ----------
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Hidden,
    Pad,
}

struct Contact {
    x: f32,
    y: f32,
    moved: f32,
}

struct State {
    mode: Mode,
    contacts: HashMap<u32, Contact>,
    session_max_contacts: usize,
    session_start: u64,
    session_moved: bool,
    session_consumed: bool,
    wheel_acc: f32,
    cursor_x: f32,
    cursor_y: f32,
    main_hwnd: Hwnd,
    stop_hwnd: Hwnd,
}

static mut STATE: Option<State> = None;

fn state() -> &'static mut State {
    unsafe { STATE.as_mut().expect("state") }
}

// ---------- マウス注入 ----------
fn send_mouse(dx: i32, dy: i32, data: i32, flags: u32) {
    let input = Input {
        type_: INPUT_MOUSE,
        _align: 0,
        mi: MouseInput {
            dx,
            dy,
            mouse_data: data as u32,
            dw_flags: flags,
            time: 0,
            dw_extra_info: 0,
        },
    };
    unsafe {
        SendInput(1, &input, std::mem::size_of::<Input>() as i32);
    }
}

/// クリックはオーバーレイの下のアプリへ届けるため、一瞬だけ隠して注入する。
fn click(hwnd: Hwnd, right: bool) {
    let (down, up) = if right {
        (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
    } else {
        (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
    };
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
        Sleep(15);
        send_mouse(0, 0, 0, down);
        send_mouse(0, 0, 0, up);
        Sleep(15);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

// ---------- トレイアイコン ----------
fn tray_data(hwnd: Hwnd) -> NotifyIconDataW {
    let mut tip = [0u16; 128];
    for (i, c) in "touch-cursor".encode_utf16().enumerate() {
        tip[i] = c;
    }
    NotifyIconDataW {
        cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
        _pad0: 0,
        hwnd,
        uid: 1,
        flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        callback_message: WM_TRAYICON,
        _pad1: 0,
        hicon: unsafe { LoadIconW(0, IDI_APPLICATION) },
        sz_tip: tip,
        dw_state: 0,
        dw_state_mask: 0,
        sz_info: [0; 256],
        u_version: 0,
        _pad2: 0,
        sz_info_title: [0; 64],
        dw_info_flags: 0,
        _pad3: 0,
        guid_item: [0; 16],
        h_balloon_icon: 0,
    }
}

fn tray_menu(hwnd: Hwnd) {
    unsafe {
        let menu = CreatePopupMenu();
        let toggle_label = match state().mode {
            Mode::Pad => wide("パッドを隠す"),
            Mode::Hidden => wide("パッドを表示"),
        };
        AppendMenuW(menu, 0, MENU_TOGGLE, toggle_label.as_ptr());
        AppendMenuW(menu, 0, MENU_UPDATE, wide("アップデートを確認").as_ptr());
        AppendMenuW(menu, 0, MENU_QUIT, wide("終了").as_ptr());
        let mut pt = Point::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, std::ptr::null());
        DestroyMenu(menu);
        match cmd as usize {
            MENU_TOGGLE => {
                let next = match state().mode {
                    Mode::Pad => Mode::Hidden,
                    Mode::Hidden => Mode::Pad,
                };
                set_mode(hwnd, next);
            }
            MENU_UPDATE => check_update(hwnd),
            MENU_QUIT => {
                DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

// ---------- モード切替 ----------
fn set_mode(hwnd: Hwnd, mode: Mode) {
    let st = state();
    st.mode = mode;
    st.contacts.clear();
    st.session_max_contacts = 0;
    unsafe {
        match mode {
            Mode::Pad => {
                let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
                let mut pt = Point::default();
                GetCursorPos(&mut pt);
                st.cursor_x = pt.x as f32;
                st.cursor_y = pt.y as f32;
                SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, sw, sh, SWP_NOACTIVATE);
                SetLayeredWindowAttributes(hwnd, 0, ALPHA_PAD, LWA_ALPHA);
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                // 緊急停止ボタン (右下)
                SetWindowPos(
                    st.stop_hwnd,
                    HWND_TOPMOST,
                    sw - STOP_SIZE - 12,
                    sh - STOP_SIZE - 60,
                    STOP_SIZE,
                    STOP_SIZE,
                    SWP_NOACTIVATE,
                );
                ShowWindow(st.stop_hwnd, SW_SHOWNOACTIVATE);
            }
            Mode::Hidden => {
                ShowWindow(hwnd, SW_HIDE);
                ShowWindow(st.stop_hwnd, SW_HIDE);
            }
        }
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

// ---------- タッチ処理 (パッド) ----------
fn on_touch(hwnd: Hwnd, count: usize, handle: isize) {
    let mut inputs = vec![TouchInput::default(); count];
    let ok = unsafe {
        GetTouchInputInfo(
            handle,
            count as u32,
            inputs.as_mut_ptr(),
            std::mem::size_of::<TouchInput>() as i32,
        )
    };
    unsafe { CloseTouchInputHandle(handle) };
    if ok == 0 {
        return;
    }
    let now = unsafe { GetTickCount64() };

    for ti in &inputs {
        let x = ti.x as f32 / 100.0;
        let y = ti.y as f32 / 100.0;
        if ti.dw_flags & TOUCHEVENTF_DOWN != 0 {
            let st = state();
            if st.contacts.is_empty() {
                st.session_start = now;
                st.session_max_contacts = 0;
                st.session_moved = false;
                st.session_consumed = false;
                st.wheel_acc = 0.0;
                unsafe { SetTimer(hwnd, 1, 80, 0) };
            }
            st.contacts.insert(ti.dw_id, Contact { x, y, moved: 0.0 });
            let n = st.contacts.len();
            if n > st.session_max_contacts {
                st.session_max_contacts = n;
            }
        } else if ti.dw_flags & TOUCHEVENTF_MOVE != 0 {
            let st = state();
            let n = st.contacts.len();
            let mut redraw = false;
            if let Some(c) = st.contacts.get_mut(&ti.dw_id) {
                let dx = x - c.x;
                let dy = y - c.y;
                c.moved += dx.abs() + dy.abs();
                if c.moved > TAP_MAX_MOVE {
                    st.session_moved = true;
                }
                c.x = x;
                c.y = y;
                if st.mode == Mode::Pad && !st.session_consumed {
                    if n == 1 {
                        // 自前カーソルを相対移動し、実カーソルも同期
                        let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
                        st.cursor_x = (st.cursor_x + dx * GAIN).clamp(0.0, (sw - 1) as f32);
                        st.cursor_y = (st.cursor_y + dy * GAIN).clamp(0.0, (sh - 1) as f32);
                        unsafe { SetCursorPos(st.cursor_x as i32, st.cursor_y as i32) };
                        redraw = true;
                    } else if n == 2 {
                        st.wheel_acc += dy / 2.0;
                        while st.wheel_acc <= -WHEEL_STEP_PX {
                            send_mouse(0, 0, WHEEL_DELTA, MOUSEEVENTF_WHEEL);
                            st.wheel_acc += WHEEL_STEP_PX;
                        }
                        while st.wheel_acc >= WHEEL_STEP_PX {
                            send_mouse(0, 0, -WHEEL_DELTA, MOUSEEVENTF_WHEEL);
                            st.wheel_acc -= WHEEL_STEP_PX;
                        }
                    }
                }
            }
            if redraw {
                unsafe { InvalidateRect(hwnd, std::ptr::null(), 1) };
            }
        } else if ti.dw_flags & TOUCHEVENTF_UP != 0 {
            let st = state();
            st.contacts.remove(&ti.dw_id);
            if !st.contacts.is_empty() {
                continue;
            }
            unsafe { KillTimer(hwnd, 1) };
            if st.session_consumed {
                continue;
            }
            let held = now - st.session_start;
            if st.mode == Mode::Pad
                && held <= TAP_MAX_MS
                && !st.session_moved
                && st.session_max_contacts == 1
            {
                click(hwnd, false);
            }
        }
    }
}

// ---------- 長押し = 右クリック ----------
fn on_timer(hwnd: Hwnd) {
    let now = unsafe { GetTickCount64() };
    let st = state();
    if st.mode != Mode::Pad || st.session_consumed {
        return;
    }
    if st.contacts.len() == 1 && now - st.session_start >= LONGPRESS_MS {
        let c = st.contacts.values().next().unwrap();
        if c.moved <= TAP_MAX_MOVE {
            st.session_consumed = true;
            click(hwnd, true);
        }
    }
}

// ---------- 描画 ----------
fn draw_cursor_arrow(hdc: isize, x: i32, y: i32) {
    // 標準的な矢印カーソルの輪郭 (少し大きめ)
    let pts = [
        Point { x, y },
        Point { x, y: y + 24 },
        Point { x: x + 6, y: y + 19 },
        Point { x: x + 10, y: y + 27 },
        Point { x: x + 13, y: y + 25 },
        Point { x: x + 10, y: y + 17 },
        Point { x: x + 16, y: y + 17 },
    ];
    unsafe {
        let brush = CreateSolidBrush(0x00FFFFFF);
        let pen = CreatePen(0, 2, 0x00000000);
        let old_brush = SelectObject(hdc, brush);
        let old_pen = SelectObject(hdc, pen);
        Polygon(hdc, pts.as_ptr(), pts.len() as i32);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        DeleteObject(brush);
        DeleteObject(pen);
    }
}

fn on_paint(hwnd: Hwnd) {
    let mut ps = PaintStruct {
        hdc: 0,
        f_erase: 0,
        rc_paint: Rect::default(),
        f_restore: 0,
        f_inc_update: 0,
        rgb_reserved: [0; 32],
    };
    unsafe {
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = Rect::default();
        GetClientRect(hwnd, &mut rc);
        let brush = CreateSolidBrush(0x00202020);
        FillRect(hdc, &rc, brush);
        DeleteObject(brush);
        // 下端ヒント
        SetBkMode(hdc, TRANSPARENT_BK);
        SetTextColor(hdc, 0x00909090);
        let font = CreateFontW(16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, wide("Segoe UI").as_ptr());
        let old = SelectObject(hdc, font);
        let text = wide("タップ=クリック / 長押し=右クリック / 右下の赤ボタン=終了");
        let mut trc = Rect {
            left: rc.left,
            top: rc.bottom - 44,
            right: rc.right,
            bottom: rc.bottom - 8,
        };
        DrawTextW(hdc, text.as_ptr(), (text.len() - 1) as i32, &mut trc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(hdc, old);
        DeleteObject(font);
        // 自前カーソル
        let st = state();
        draw_cursor_arrow(hdc, st.cursor_x as i32, st.cursor_y as i32);
        EndPaint(hwnd, &ps);
    }
}

fn on_paint_stop(hwnd: Hwnd) {
    let mut ps = PaintStruct {
        hdc: 0,
        f_erase: 0,
        rc_paint: Rect::default(),
        f_restore: 0,
        f_inc_update: 0,
        rgb_reserved: [0; 32],
    };
    unsafe {
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = Rect::default();
        GetClientRect(hwnd, &mut rc);
        let brush = CreateSolidBrush(0x000000C8); // 赤 (BGR)
        FillRect(hdc, &rc, brush);
        DeleteObject(brush);
        SetBkMode(hdc, TRANSPARENT_BK);
        SetTextColor(hdc, 0x00FFFFFF);
        let font = CreateFontW(26, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 0, 0, wide("Segoe UI").as_ptr());
        let old = SelectObject(hdc, font);
        let text = wide("X");
        DrawTextW(hdc, text.as_ptr(), (text.len() - 1) as i32, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(hdc, old);
        DeleteObject(font);
        EndPaint(hwnd, &ps);
    }
}

// ---------- アップデート確認 (手動) ----------
fn msgbox(hwnd: Hwnd, text: &str, typ: u32) -> i32 {
    unsafe {
        MessageBoxW(hwnd, wide(text).as_ptr(), wide("touch-cursor").as_ptr(), typ | MB_ICONINFORMATION)
    }
}

fn parse_version(s: &str) -> (u32, u32, u32) {
    let mut it = s.trim_start_matches('v').split('.');
    let a = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let c = it.next()
        .and_then(|v| v.split(|ch: char| !ch.is_ascii_digit()).next())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    (a, b, c)
}

fn extract_json_str(json: &str, key: &str, after: usize) -> Option<String> {
    let pat = format!("\"{}\": \"", key);
    let start = json[after..].find(&pat)? + after + pat.len();
    let end = json[start..].find('"')? + start;
    Some(json[start..end].to_string())
}

fn check_update(hwnd: Hwnd) {
    let current = env!("CARGO_PKG_VERSION");
    let out = std::process::Command::new("curl.exe")
        .args([
            "-fsSL",
            "-H",
            "User-Agent: touch-cursor",
            "https://api.github.com/repos/agent-myu/touch-cursor/releases/latest",
        ])
        .output();
    let json = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => {
            msgbox(hwnd, "アップデート情報を取得できませんでした", MB_OK);
            return;
        }
    };
    let tag = match extract_json_str(&json, "tag_name", 0) {
        Some(t) => t,
        None => {
            msgbox(hwnd, "アップデート情報を取得できませんでした", MB_OK);
            return;
        }
    };
    if parse_version(&tag) <= parse_version(current) {
        msgbox(hwnd, &format!("最新版です (v{})", current), MB_OK);
        return;
    }
    // zip アセットの URL を探す
    let name_pos = match json.find("\"name\": \"touch-cursor.zip\"") {
        Some(p) => p,
        None => {
            msgbox(hwnd, "リリースに zip が見つかりませんでした", MB_OK);
            return;
        }
    };
    let url = match extract_json_str(&json, "browser_download_url", name_pos) {
        Some(u) => u,
        None => return,
    };
    if msgbox(
        hwnd,
        &format!("新しいバージョン {} があります。更新しますか？", tag),
        MB_OKCANCEL,
    ) != IDOK
    {
        return;
    }
    let dir = std::env::temp_dir().join("touch-cursor-update");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let zip = dir.join("touch-cursor.zip");
    let dl = std::process::Command::new("curl.exe")
        .args(["-fsSL", "-o", zip.to_str().unwrap_or(""), &url])
        .status();
    if !matches!(dl, Ok(s) if s.success()) {
        msgbox(hwnd, "ダウンロードに失敗しました", MB_OK);
        return;
    }
    let ex = std::process::Command::new("tar.exe")
        .args(["-xf", zip.to_str().unwrap_or(""), "-C", dir.to_str().unwrap_or("")])
        .status();
    if !matches!(ex, Ok(s) if s.success()) {
        msgbox(hwnd, "展開に失敗しました", MB_OK);
        return;
    }
    let new_exe = dir.join("touch-cursor.exe");
    let cur_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let old_exe = cur_exe.with_extension("old");
    let _ = std::fs::remove_file(&old_exe);
    if std::fs::rename(&cur_exe, &old_exe).is_err() {
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        return;
    }
    if std::fs::copy(&new_exe, &cur_exe).is_err() {
        let _ = std::fs::rename(&old_exe, &cur_exe);
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        return;
    }
    let _ = std::process::Command::new(&cur_exe).spawn();
    unsafe { PostQuitMessage(0) };
}

// ---------- ウィンドウプロシージャ ----------
unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    match msg {
        WM_TOUCH => {
            on_touch(hwnd, (w & 0xFFFF) as usize, l);
            0
        }
        WM_PAINT => {
            on_paint(hwnd);
            0
        }
        WM_TRAYICON => {
            match l as u32 {
                WM_LBUTTONUP => {
                    let next = match state().mode {
                        Mode::Pad => Mode::Hidden,
                        Mode::Hidden => Mode::Pad,
                    };
                    set_mode(hwnd, next);
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => tray_menu(hwnd),
                _ => {}
            }
            0
        }
        WM_HOTKEY => {
            match w as i32 {
                HOTKEY_TOGGLE => {
                    let next = match state().mode {
                        Mode::Pad => Mode::Hidden,
                        Mode::Hidden => Mode::Pad,
                    };
                    set_mode(hwnd, next);
                }
                HOTKEY_QUIT => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_TIMER => {
            on_timer(hwnd);
            0
        }
        WM_DESTROY => {
            let mut d = tray_data(hwnd);
            Shell_NotifyIconW(NIM_DELETE, &mut d);
            UnregisterHotKey(hwnd, HOTKEY_TOGGLE);
            UnregisterHotKey(hwnd, HOTKEY_QUIT);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

unsafe extern "system" fn stop_wnd_proc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    match msg {
        WM_TOUCH => {
            // 緊急停止: 触れたら即終了
            let _ = (w, l);
            PostQuitMessage(0);
            0
        }
        WM_LBUTTONDOWN => {
            PostQuitMessage(0);
            0
        }
        WM_PAINT => {
            on_paint_stop(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

fn main() {
    // 前回アップデートで残った .old を掃除
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("old");
        if old.exists() {
            let _ = std::fs::remove_file(old);
        }
    }
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let hinst = GetModuleHandleW(std::ptr::null());

        let class_name = wide("TouchCursorWnd");
        let wc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let stop_class = wide("TouchCursorStopWnd");
        let wc2 = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(stop_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: stop_class.as_ptr(),
        };
        RegisterClassW(&wc2);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            wide("touch-cursor").as_ptr(),
            WS_POPUP,
            0,
            0,
            100,
            100,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            return;
        }
        let stop_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            stop_class.as_ptr(),
            wide("touch-cursor-stop").as_ptr(),
            WS_POPUP,
            0,
            0,
            STOP_SIZE,
            STOP_SIZE,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        SetLayeredWindowAttributes(stop_hwnd, 0, 210, LWA_ALPHA);

        STATE = Some(State {
            mode: Mode::Hidden,
            contacts: HashMap::new(),
            session_max_contacts: 0,
            session_start: 0,
            session_moved: false,
            session_consumed: false,
            wheel_acc: 0.0,
            cursor_x: 0.0,
            cursor_y: 0.0,
            main_hwnd: hwnd,
            stop_hwnd,
        });
        RegisterTouchWindow(hwnd, 0);
        RegisterTouchWindow(stop_hwnd, 0);
        RegisterHotKey(hwnd, HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT, VK_P as u32);
        RegisterHotKey(hwnd, HOTKEY_QUIT, MOD_CONTROL | MOD_ALT, VK_Q as u32);
        let mut d = tray_data(hwnd);
        Shell_NotifyIconW(NIM_ADD, &mut d);
        // 初期状態はトレイのみ (ウィンドウは隠したまま)

        let mut msg = Msg {
            hwnd: 0,
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            pt: Point::default(),
            lprivate: 0,
        };
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
