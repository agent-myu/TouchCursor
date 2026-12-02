#![windows_subsystem = "windows"]
// touch-cursor: 画面タッチを相対カーソル操作に変換する小さな常駐ツール
// - フルスクリーンモード: 画面全体がタッチパッドになる
// - 1本指ドラッグ: カーソル移動 / タップ: 左クリック
// - 2本指タップ: 右クリック / 2本指上下: ホイール
// - 3本指タップ: ボタンモードに戻る
// - ボタンモード: 右下の小さいボタン。タップで開始、長押し(0.8秒)で終了
// - ホットキー: Ctrl+Alt+P = モード切替, Ctrl+Alt+Q = 終了

use std::collections::HashMap;
use std::ffi::c_void;

// ---------- Win32 FFI (user32 / gdi32 / kernel32) ----------
type Hwnd = isize;
type Hinstance = isize;
type Lresult = isize;

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_TOUCH: u32 = 0x0240;
const WM_HOTKEY: u32 = 0x0312;
const WM_TIMER: u32 = 0x0113;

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
const DT_CENTER: u32 = 0x0000_0001;
const DT_VCENTER: u32 = 0x0000_0004;
const DT_SINGLELINE: u32 = 0x0000_0020;
const TRANSPARENT_BK: i32 = 1;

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
    x: i32, // 1/100 pixel, screen coords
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
    mi: MouseInput, // union を MOUSEINPUT で代表させた簡易表現 (合計40バイト)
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
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> isize;
    fn FillRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    fn DeleteObject(obj: isize) -> i32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn CreateFontW(
        h: i32,
        w: i32,
        esc: i32,
        ori: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_prec: u32,
        clip_prec: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> isize;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn DrawTextW(hdc: isize, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ---------- 設定 ----------
const GAIN: f32 = 1.9; // カーソル移動の倍率
const TAP_MAX_MS: u64 = 600; // タップとみなす最大の接触時間
const TAP_MAX_MOVE: f32 = 30.0; // タップとみなす最大の移動量(px)
const LONGPRESS_MS: u64 = 800; // パッドモードで長押し→ボタンモードに戻る
const WHEEL_STEP_PX: f32 = 28.0; // 2本指スクロール: この移動量で1ノッチ
const BUTTON_SIZE: i32 = 76;
const ALPHA_PAD: u8 = 46; // フルスクリーン時の濃さ (薄いスモーク)
const ALPHA_BUTTON: u8 = 170;

// ---------- 状態 ----------
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Button,
    Pad,
}

struct Contact {
    x: f32,
    y: f32,
    start_x: f32,
    start_y: f32,
    moved: f32,
}

struct State {
    mode: Mode,
    contacts: HashMap<u32, Contact>,
    session_max_contacts: usize,
    session_start: u64,
    session_moved: bool,
    session_consumed: bool, // 長押し発火済みのセッションはタップ判定しない
    wheel_acc: f32,
    button_down_since: u64,
    hwnd: Hwnd,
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

/// クリックはオーバーレイの下のアプリに届ける必要があるので、
/// 一瞬だけ自ウィンドウを隠してから注入する。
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

// ---------- モード切替 ----------
fn set_mode(hwnd: Hwnd, mode: Mode) {
    let st = state();
    st.mode = mode;
    st.contacts.clear();
    st.session_max_contacts = 0;
    unsafe {
        let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
        match mode {
            Mode::Pad => {
                SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, sw, sh, SWP_NOACTIVATE);
                SetLayeredWindowAttributes(hwnd, 0, ALPHA_PAD, LWA_ALPHA);
            }
            Mode::Button => {
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    sw - BUTTON_SIZE - 16,
                    sh - BUTTON_SIZE - 64,
                    BUTTON_SIZE,
                    BUTTON_SIZE,
                    SWP_NOACTIVATE,
                );
                SetLayeredWindowAttributes(hwnd, 0, ALPHA_BUTTON, LWA_ALPHA);
            }
        }
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

// ---------- タッチ処理 ----------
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
                if st.mode == Mode::Button {
                    st.button_down_since = now;
                } else {
                    unsafe { SetTimer(hwnd, 1, 100, 0) };
                }
            }
            st.contacts.insert(
                ti.dw_id,
                Contact { x, y, start_x: x, start_y: y, moved: 0.0 },
            );
            let n = st.contacts.len();
            if n > st.session_max_contacts {
                st.session_max_contacts = n;
            }
        } else if ti.dw_flags & TOUCHEVENTF_MOVE != 0 {
            let st = state();
            let n = st.contacts.len();
            if let Some(c) = st.contacts.get_mut(&ti.dw_id) {
                let dx = x - c.x;
                let dy = y - c.y;
                c.moved += dx.abs() + dy.abs();
                if c.moved > TAP_MAX_MOVE {
                    st.session_moved = true;
                }
                c.x = x;
                c.y = y;
                if st.mode == Mode::Pad {
                    if n == 1 {
                        let mdx = (dx * GAIN).round() as i32;
                        let mdy = (dy * GAIN).round() as i32;
                        if mdx != 0 || mdy != 0 {
                            send_mouse(mdx, mdy, 0, MOUSEEVENTF_MOVE);
                        }
                    } else if n == 2 {
                        // 2本指: 平均の縦移動をホイールにする (片方の指の dy/2 で近似)
                        // 指を上へ = ホイール上 (タッチパッド式)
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
            // セッション終了 → タップ判定
            let held = now - st.session_start;
            let maxc = st.session_max_contacts;
            let moved = st.session_moved;
            match st.mode {
                Mode::Button => {
                    if held >= 800 {
                        unsafe { PostQuitMessage(0) };
                    } else {
                        set_mode(hwnd, Mode::Pad);
                    }
                }
                Mode::Pad => {
                    if held <= TAP_MAX_MS && !moved {
                        match maxc {
                            1 => click(hwnd, false),
                            2 => click(hwnd, true),
                            3 => set_mode(hwnd, Mode::Button),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}

// ---------- 長押し検出 (タイマー) ----------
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
            set_mode(hwnd, Mode::Button);
        }
    }
}

// ---------- 描画 ----------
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
        let (color, label): (u32, &str) = match state().mode {
            Mode::Pad => (0x00202020, "長押し or 3本指タップで戻る"),
            Mode::Button => (0x00B85C38, "PAD"), // 濃いオレンジ系 (BGR)
        };
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &rc, brush);
        DeleteObject(brush);
        if state().mode == Mode::Pad {
            // パッドモード: 下端中央に薄くヒントを出す
            SetBkMode(hdc, TRANSPARENT_BK);
            SetTextColor(hdc, 0x00909090);
            let font = CreateFontW(
                16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, wide("Segoe UI").as_ptr(),
            );
            let old = SelectObject(hdc, font);
            let text = wide(label);
            let mut trc = Rect {
                left: rc.left,
                top: rc.bottom - 44,
                right: rc.right,
                bottom: rc.bottom - 8,
            };
            DrawTextW(
                hdc,
                text.as_ptr(),
                (text.len() - 1) as i32,
                &mut trc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(hdc, old);
            DeleteObject(font);
        }
        if state().mode == Mode::Button {
            SetBkMode(hdc, TRANSPARENT_BK);
            SetTextColor(hdc, 0x00FFFFFF);
            let font = CreateFontW(
                20, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 0, 0, wide("Segoe UI").as_ptr(),
            );
            let old = SelectObject(hdc, font);
            let text = wide(label);
            DrawTextW(
                hdc,
                text.as_ptr(),
                (text.len() - 1) as i32,
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(hdc, old);
            DeleteObject(font);
        }
        EndPaint(hwnd, &ps);
    }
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
        WM_HOTKEY => {
            match w as i32 {
                HOTKEY_TOGGLE => {
                    let next = match state().mode {
                        Mode::Pad => Mode::Button,
                        Mode::Button => Mode::Pad,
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
            UnregisterHotKey(hwnd, HOTKEY_TOGGLE);
            UnregisterHotKey(hwnd, HOTKEY_QUIT);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

fn main() {
    unsafe {
        // Per-Monitor V2 DPI awareness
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
        STATE = Some(State {
            mode: Mode::Button,
            contacts: HashMap::new(),
            session_max_contacts: 0,
            session_start: 0,
            session_moved: false,
            session_consumed: false,
            wheel_acc: 0.0,
            button_down_since: 0,
            hwnd,
        });
        RegisterTouchWindow(hwnd, 0);
        RegisterHotKey(hwnd, HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT, VK_P as u32);
        RegisterHotKey(hwnd, HOTKEY_QUIT, MOD_CONTROL | MOD_ALT, VK_Q as u32);
        set_mode(hwnd, Mode::Button);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        UpdateWindow(hwnd);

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
