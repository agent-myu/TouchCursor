#![windows_subsystem = "windows"]
// touch-cursor v0.2 — 仕様は SPEC.md
// - トレイアイコン常駐、タップでパッド表示/隠す
// - パッド: ドラッグ=相対カーソル移動(自前カーソル描画+実カーソル同期)
//           タップ=左クリック / 長押し=右クリック / 2本指上下=ホイール
// - 右下の緊急停止ボタン / Ctrl+Alt+Q = 完全終了
// - トレイのメニューから手動アップデート確認

use std::collections::HashMap;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

type Hwnd = isize;
type Hinstance = isize;
type Lresult = isize;

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CONTEXTMENU: u32 = 0x007B;
const WM_POINTERUPDATE: u32 = 0x0245;
const WM_POINTERDOWN: u32 = 0x0246;
const WM_POINTERUP: u32 = 0x0247;
const PT_TOUCH: u32 = 2;
const WM_HOTKEY: u32 = 0x0312;
const WM_NCHITTEST: u32 = 0x0084;
const SMTO_ABORTIFHUNG: u32 = 0x0002;
// WM_NCHITTEST の戻り値
const HTCLIENT: isize = 1;
const HTCAPTION: isize = 2;
const HTLEFT: isize = 10;
const HTRIGHT: isize = 11;
const HTTOP: isize = 12;
const HTTOPLEFT: isize = 13;
const HTTOPRIGHT: isize = 14;
const HTBOTTOM: isize = 15;
const HTBOTTOMLEFT: isize = 16;
const HTBOTTOMRIGHT: isize = 17;
// システムカーソル
const IDC_SIZEWE: usize = 32644;
const IDC_SIZENS: usize = 32645;
const IDC_SIZEALL: usize = 32646;
const IDC_SIZENWSE: usize = 32642;
const IDC_SIZENESW: usize = 32643;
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
const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;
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
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 0x0000_0001;
const NIF_ICON: u32 = 0x0000_0002;
const NIF_TIP: u32 = 0x0000_0004;
const TPM_RETURNCMD: u32 = 0x0100;
const TPM_RIGHTALIGN: u32 = 0x0008;
const TPM_BOTTOMALIGN: u32 = 0x0020;
const MENU_TOGGLE: usize = 1001;
const MENU_QUIT: usize = 1002;
const MENU_UPDATE: usize = 1003;
const MENU_CALIB: usize = 1004;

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
#[derive(Clone, Copy, Default)]
struct PointerTouchInfo {
    pointer_info: PointerInfo,
    touch_flags: u32,
    touch_mask: u32,
    rc_contact: Rect,
    rc_contact_raw: Rect,
    orientation: u32,
    pressure: u32,
}

const POINTER_FLAG_INRANGE: u32 = 0x0000_0002;
const POINTER_FLAG_INCONTACT: u32 = 0x0000_0004;
const POINTER_FLAG_PRIMARY: u32 = 0x0000_2000;
const POINTER_FLAG_DOWN: u32 = 0x0001_0000;
const POINTER_FLAG_UP: u32 = 0x0004_0000;
const TOUCH_MASK_CONTACTAREA: u32 = 0x0000_0001;
const TOUCH_MASK_PRESSURE: u32 = 0x0000_0004;
const TOUCH_FEEDBACK_NONE: u32 = 3;

static mut TOUCH_INJ_OK: bool = false;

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
struct PointerInfo {
    pointer_type: u32,
    pointer_id: u32,
    frame_id: u32,
    pointer_flags: u32,
    source_device: isize,
    hwnd_target: Hwnd,
    pt_pixel: Point,
    pt_himetric: Point,
    pt_pixel_raw: Point,
    pt_himetric_raw: Point,
    dw_time: u32,
    history_count: u32,
    input_data: i32,
    dw_key_states: u32,
    performance_count: u64,
    button_change_type: u32,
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
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 1],
}

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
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
    fn GetPointerInfo(pointer_id: u32, info: *mut PointerInfo) -> i32;
    fn InitializeTouchInjection(max_count: u32, mode: u32) -> i32;
    fn InjectTouchInput(count: u32, info: *const PointerTouchInfo) -> i32;
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    fn LoadCursorW(instance: Hinstance, name: usize) -> isize;
    fn LoadIconW(instance: Hinstance, name: usize) -> isize;
    fn CreateIconFromResourceEx(res: *const u8, size: u32, is_icon: i32, version: u32, cx: i32, cy: i32, flags: u32) -> isize;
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
    fn ScreenToClient(hwnd: Hwnd, pt: *mut Point) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn WindowFromPoint(pt: Point) -> Hwnd;
    fn GetDesktopWindow() -> Hwnd;
    fn SendMessageTimeoutW(hwnd: Hwnd, msg: u32, w: usize, l: isize, flags: u32, timeout: u32, result: *mut usize) -> isize;
    fn SetCursor(hcursor: isize) -> isize;
    fn SetWindowRgn(hwnd: Hwnd, rgn: isize, redraw: i32) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, typ: u32) -> i32;
    fn DrawTextW(hdc: isize, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    fn UpdateLayeredWindow(
        hwnd: Hwnd,
        hdc_dst: isize,
        ppt_dst: *const Point,
        psize: *const Point,
        hdc_src: isize,
        ppt_src: *const Point,
        color_key: u32,
        blend: *const BlendFunction,
        flags: u32,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(msg: u32, data: *mut NotifyIconDataW) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> isize;
    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
    fn GetModuleFileNameW(module: isize, buf: *mut u16, size: u32) -> u32;
}

const ERROR_ALREADY_EXISTS: u32 = 183;
static mut MUTEX_HANDLE: isize = 0;

/// 二重起動チェック。アップデートの引き継ぎ直後は旧プロセスが
/// 手放すまで少し待つ（最大約3秒）。
fn acquire_instance_lock() -> bool {
    for _ in 0..6 {
        unsafe {
            let h = CreateMutexW(std::ptr::null_mut(), 0, wide("touch-cursor-single-instance").as_ptr());
            if h != 0 && GetLastError() != ERROR_ALREADY_EXISTS {
                MUTEX_HANDLE = h;
                return true;
            }
            if h != 0 {
                CloseHandle(h);
            }
            Sleep(500);
        }
    }
    false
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
    fn Ellipse(hdc: isize, x1: i32, y1: i32, x2: i32, y2: i32) -> i32;
    fn CreatePen(style: i32, width: i32, color: u32) -> isize;
    fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> isize;
    fn CombineRgn(dst: isize, src1: isize, src2: isize, mode: i32) -> i32;
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn CreateDIBSection(
        hdc: isize,
        bmi: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: isize,
        offset: u32,
    ) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
}

const ULW_ALPHA: u32 = 0x0000_0002;
const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;

const RGN_DIFF: i32 = 3;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ---------- 設定 ----------
const GAIN: f32 = 1.9;
const TAP_MAX_MS: u64 = 600;
const TAP_MAX_MOVE: f32 = 30.0;
const LONGPRESS_MS: u64 = 500; // 長押し = 右クリック

// ---------- 設定ファイル (exe と同じフォルダの <exe名>.ini) ----------
fn settings_path() -> std::path::PathBuf {
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    buf.truncate(n);
    let exe = String::from_utf16_lossy(&buf);
    let mut p = std::path::PathBuf::from(exe);
    p.set_extension("ini");
    p
}

fn load_settings() {
    let Ok(text) = std::fs::read_to_string(settings_path()) else {
        return;
    };
    let st = state();
    for line in text.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "arb_window_ms" => {
                if let Ok(v) = val.trim().parse::<u64>() {
                    st.arb_window = v.clamp(150, 600);
                }
            }
            "longpress_ms" => {
                if let Ok(v) = val.trim().parse::<u64>() {
                    st.longpress_ms = v.clamp(250, 1200);
                }
            }
            "gain" => {
                if let Ok(v) = val.trim().parse::<f32>() {
                    st.gain = v.clamp(0.8, 3.5);
                }
            }
            "tap_max_move_px" => {
                if let Ok(v) = val.trim().parse::<f32>() {
                    st.tap_max_move = v.clamp(10.0, 80.0);
                }
            }
            _ => {}
        }
    }
}

fn save_settings() {
    let st = state();
    let text = format!(
        "arb_window_ms={}\nlongpress_ms={}\ngain={:.2}\ntap_max_move_px={:.0}\n",
        st.arb_window, st.longpress_ms, st.gain, st.tap_max_move
    );
    let _ = std::fs::write(settings_path(), text);
}
const WHEEL_STEP_PX: f32 = 28.0;
const SMOKE_ALPHA: u32 = 18; // 背景のα (ピクセル単位αでほぼ透明に)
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
    pending_click: bool, // 仲裁待ちのクリック (ダブルタップ判定のため保留中)
    pending_deadline: u64,
    post_up_left: u8,
    drag_armed: bool, // ダブルタップの2回目セッション
    arb_window: u64,   // クリック仲裁の保留時間 (ms, 設定)
    longpress_ms: u64, // 長押し = 右クリックの時間 (ms, 設定)
    gain: f32,         // カーソル移動の倍率 (設定)
    tap_max_move: f32, // ドラッグ開始とみなす移動量 (px, 設定)
    deadzone: bool,    // 2回目タッチの微小移動を無視している間

    dragging: bool,    // 左ボタンを押下中 (D&D)
    last_shape_check: u64,
    hole_cx: i32,      // 常駐の穴 (ホバー用) の中心
    hole_cy: i32,
    icon_on: isize,
    icon_off: isize,
    icon_upd: isize,
    main_hwnd: Hwnd,
}

/// カーソル周りに小さな穴を常時開ける。下のアプリへマウス移動
/// (ホバー) とクリックを通すため。数pxの移動では張り替えない。
fn apply_hole(hwnd: Hwnd, force: bool) {
    let st = state();
    let (cx, cy) = (st.cursor_x.round() as i32, st.cursor_y.round() as i32);
    if !force && (cx - st.hole_cx).abs() < 3 && (cy - st.hole_cy).abs() < 3 {
        return;
    }
    st.hole_cx = cx;
    st.hole_cy = cy;
    unsafe {
        let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
        let full = CreateRectRgn(0, 0, sw, sh);
        // 穴は 16x16 に絞る。64x64 だった頃は、カーソル近くへのタッチが
        // 穴から下のアプリへ抜け、OS のタッチ→マウス変換で「指の位置で
        // クリックされ、離すとカーソルが指の位置に出る」事故が起きた。
        // セッション開始時の再同期 (v0.8.5) で自前座標と実カーソルが
        // 一致するようになったので、ホバー用途にはこの大きさで足りる。
        let hole = CreateRectRgn(cx - 8, cy - 8, cx + 8, cy + 8);
        CombineRgn(full, full, hole, RGN_DIFF);
        DeleteObject(hole);
        SetWindowRgn(hwnd, full, 1); // リージョンの所有権は OS へ移る
    }
}

/// 緊急停止エリア (画面右下)。オーバーレイ内蔵。
fn stop_rect() -> Rect {
    let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
    Rect {
        left: sw - STOP_SIZE - 12,
        top: sh - STOP_SIZE - 60,
        right: sw - 12,
        bottom: sh - 60,
    }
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

/// 左ボタンの押下/解放だけを送る (D&D 用)。
/// 配送はカーソル周りの常駐の穴 (apply_hole) 経由。
fn mouse_left(hwnd: Hwnd, down: bool) {
    apply_hole(hwnd, true);
    send_mouse(0, 0, 0, if down { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP });
    unsafe { Sleep(10) };
}

/// タップは「タッチ」として注入する。OS が本物のタップと見なせば
/// テキスト欄で仮想キーボードが立ち上がる。注入点はカーソル位置で、
/// 常駐の穴を通して下のアプリへ届く。失敗時はマウスクリックに落とす。
fn touch_tap(hwnd: Hwnd) {
    if !unsafe { TOUCH_INJ_OK } {
        click(hwnd, false);
        return;
    }
    apply_hole(hwnd, true);
    let st = state();
    let pt = Point {
        x: st.cursor_x.round() as i32,
        y: st.cursor_y.round() as i32,
    };
    let mk = |flags: u32| PointerTouchInfo {
        pointer_info: PointerInfo {
            pointer_type: PT_TOUCH,
            pointer_id: 777,
            pointer_flags: flags,
            pt_pixel: pt,
            ..Default::default()
        },
        touch_flags: 0,
        touch_mask: TOUCH_MASK_CONTACTAREA | TOUCH_MASK_PRESSURE,
        rc_contact: Rect { left: pt.x - 4, top: pt.y - 4, right: pt.x + 4, bottom: pt.y + 4 },
        rc_contact_raw: Rect { left: pt.x - 4, top: pt.y - 4, right: pt.x + 4, bottom: pt.y + 4 },
        orientation: 90,
        pressure: 512,
    };
    let down = mk(POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_PRIMARY | POINTER_FLAG_DOWN);
    let ok = unsafe { InjectTouchInput(1, &down) };
    if ok == 0 {
        click(hwnd, false);
        return;
    }
    unsafe { Sleep(40) };
    let up = mk(POINTER_FLAG_PRIMARY | POINTER_FLAG_UP);
    unsafe { InjectTouchInput(1, &up) };
}

/// クリックはカーソル周りの常駐の穴を通して下のアプリへ届ける。
/// オーバーレイ自体は表示したままなのでチラつかない。
fn click(hwnd: Hwnd, right: bool) {
    let (down, up) = if right {
        (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
    } else {
        (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
    };
    apply_hole(hwnd, true);
    send_mouse(0, 0, 0, down);
    unsafe { Sleep(10) };
    send_mouse(0, 0, 0, up);
}

// ---------- アイコン ----------
// 状態別アイコン (オン=オレンジ / オフ=グレー / 更新中=青)
static ICON_ON: &[u8] = include_bytes!("../assets/icon.ico");
static ICON_OFF: &[u8] = include_bytes!("../assets/icon-off.ico");
static ICON_UPD: &[u8] = include_bytes!("../assets/icon-updating.ico");

/// .ico バイト列から一番大きいエントリを選んで HICON 化する。
fn load_ico(data: &[u8]) -> isize {
    if data.len() < 6 {
        return 0;
    }
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    let mut best: Option<(u32, usize, usize)> = None;
    for i in 0..count {
        let e = 6 + i * 16;
        if e + 16 > data.len() {
            break;
        }
        let w = if data[e] == 0 { 256 } else { data[e] as u32 };
        let size = u32::from_le_bytes([data[e + 8], data[e + 9], data[e + 10], data[e + 11]]) as usize;
        let off = u32::from_le_bytes([data[e + 12], data[e + 13], data[e + 14], data[e + 15]]) as usize;
        if off + size <= data.len() && best.map_or(true, |(bw, _, _)| w > bw) {
            best = Some((w, off, size));
        }
    }
    let Some((_, off, size)) = best else { return 0 };
    unsafe { CreateIconFromResourceEx(data.as_ptr().add(off), size as u32, 1, 0x0003_0000, 0, 0, 0) }
}

/// 現在のモードに合ったトレイアイコンのハンドル。
fn tray_icon_handle() -> isize {
    unsafe {
        if STATE.is_some() {
            let st = state();
            match st.mode {
                Mode::Pad => st.icon_on,
                Mode::Hidden => st.icon_off,
            }
        } else {
            LoadIconW(0, IDI_APPLICATION)
        }
    }
}

/// トレイアイコンの絵だけ差し替える。
fn tray_modify_icon(hwnd: Hwnd, hicon: isize) {
    if hicon == 0 {
        return;
    }
    let mut nid = tray_data(hwnd);
    nid.flags = NIF_ICON;
    nid.hicon = hicon;
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut nid) };
}

/// 現在のモードに合ったトレイアイコンへ戻す。
fn refresh_tray_icon(hwnd: Hwnd) {
    tray_modify_icon(hwnd, tray_icon_handle());
}

// ---------- 枠の判定とカーソル形状 ----------
// カーソル下のウィンドウに WM_NCHITTEST を直接問い合わせる。
// (カーソル形状が変わらない = 通常のマウス経路では枠判定が届いていない
//  可能性が高いので、問い合わせはこちらから行く)
fn nc_hit_at_cursor() -> isize {
    let st = state();
    let pt = Point {
        x: st.cursor_x.round() as i32,
        y: st.cursor_y.round() as i32,
    };
    unsafe {
        let hwnd = WindowFromPoint(pt);
        if hwnd == 0 || hwnd == st.main_hwnd {
            return 0;
        }
        let lparam = ((pt.y as isize & 0xFFFF) << 16) | (pt.x as isize & 0xFFFF);
        let mut res: usize = 0;
        let ok = SendMessageTimeoutW(hwnd, WM_NCHITTEST, 0, lparam, SMTO_ABORTIFHUNG, 50, &mut res);
        if ok == 0 {
            0
        } else {
            res as isize
        }
    }
}

fn is_grab_ht(ht: isize) -> bool {
    ht == HTCAPTION || (HTLEFT..=HTBOTTOMRIGHT).contains(&ht)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

// タッチキーボード表示用の COM (UIHostNoLaunch / ITipInvocation)
const CLSID_UIHOST_NO_LAUNCH: Guid = Guid {
    d1: 0x4CE576FA,
    d2: 0x83DC,
    d3: 0x4F88,
    d4: [0x95, 0x1C, 0x9D, 0x07, 0x82, 0xB4, 0xE3, 0x76],
};
const IID_ITIP_INVOCATION: Guid = Guid {
    d1: 0x37C994E7,
    d2: 0x432B,
    d3: 0x4834,
    d4: [0xA2, 0xF7, 0xDC, 0xE1, 0xF1, 0x3B, 0x83, 0x4B],
};

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    fn CoCreateInstance(clsid: *const Guid, outer: *mut c_void, ctx: u32, iid: *const Guid, out: *mut *mut c_void) -> i32;
    fn CoUninitialize();
}

/// 仮想キーボードを開く。TabTip.exe を起動するだけでは Windows 11 で
/// 表示されないことがあるため、ITipInvocation::Toggle で表示させる。
/// COM は TabTip プロセスが居ないと「クラス未登録」になるので先に起動する。
fn toggle_touch_keyboard() {
    let _ = std::process::Command::new(
        "C:\\Program Files\\Common Files\\microsoft shared\\ink\\TabTip.exe",
    )
    .spawn();
    unsafe {
        Sleep(300);
        let hr = CoInitializeEx(std::ptr::null_mut(), 0x2); // APARTMENTTHREADED
        let should_uninit = hr == 0 || hr == 1;
        let mut obj: *mut c_void = std::ptr::null_mut();
        // CLSCTX_LOCAL_SERVER | CLSCTX_INPROC_HANDLER
        let hr2 = CoCreateInstance(&CLSID_UIHOST_NO_LAUNCH, std::ptr::null_mut(), 0x4 | 0x10, &IID_ITIP_INVOCATION, &mut obj);
        if hr2 == 0 && !obj.is_null() {
            let vtbl = *(obj as *const *const usize);
            let toggle: extern "system" fn(*mut c_void, Hwnd) -> i32 =
                std::mem::transmute(*vtbl.add(3));
            toggle(obj, GetDesktopWindow());
            let release: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*vtbl.add(2));
            release(obj);
        }
        if should_uninit {
            CoUninitialize();
        }
    }
}

/// キーボードボタン (画面右下、終了ボタンの左隣)。オーバーレイ内蔵。
fn kb_rect() -> Rect {
    let sr = stop_rect();
    Rect {
        left: sr.left - STOP_SIZE - 12,
        top: sr.top,
        right: sr.left - 12,
        bottom: sr.bottom,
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
        hicon: tray_icon_handle(),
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
        AppendMenuW(menu, 0, MENU_CALIB, wide("キャリブレーション").as_ptr());
        AppendMenuW(menu, 0, MENU_UPDATE, wide("アップデートを確認").as_ptr());
        AppendMenuW(menu, 0, MENU_QUIT, wide("終了").as_ptr());
        let mut pt = Point::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        // メニューの右下をタップ位置に合わせ、上方向に開く。
        // 既定の左上基準だとタスクバーの下に潜ってしまう。
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        match cmd as usize {
            MENU_TOGGLE => {
                let next = match state().mode {
                    Mode::Pad => Mode::Hidden,
                    Mode::Hidden => Mode::Pad,
                };
                set_mode(hwnd, next);
            }
            MENU_CALIB => open_calibration(hwnd),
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
                render_overlay(hwnd);
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                st.hole_cx = -10000;
                st.hole_cy = -10000;
                apply_hole(hwnd, true);
            }
            Mode::Hidden => {
                unsafe { SetWindowRgn(hwnd, 0, 1) };
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
    refresh_tray_icon(hwnd);
}

// ---------- ポインタ処理 (パッド) ----------
// WM_TOUCH ではなく WM_POINTER で受ける。WM_TOUCH だと指を離したときに
// OS が実カーソルを指の位置へ戻してしまう (マウスへのプロモーション)。
fn on_pointer(hwnd: Hwnd, msg: u32, w: usize) {
    let pointer_id = (w & 0xFFFF) as u32;
    let mut info = PointerInfo::default();
    if unsafe { GetPointerInfo(pointer_id, &mut info) } == 0 {
        return;
    }
    if info.pointer_type != PT_TOUCH {
        return;
    }
    let x = info.pt_pixel.x as f32;
    let y = info.pt_pixel.y as f32;
    let now = unsafe { GetTickCount64() };
    match msg {
        WM_POINTERDOWN => contact_down(hwnd, pointer_id, x, y, now),
        WM_POINTERUPDATE => contact_move(hwnd, pointer_id, x, y),
        WM_POINTERUP => contact_up(hwnd, pointer_id, now),
        _ => {}
    }
}

fn contact_down(hwnd: Hwnd, id: u32, x: f32, y: f32, now: u64) {
    // 緊急停止エリアに触れたら即終了
    if state().mode == Mode::Pad {
        let sr = stop_rect();
        if x >= sr.left as f32 && x < sr.right as f32 && y >= sr.top as f32 && y < sr.bottom as f32 {
            unsafe { PostQuitMessage(0) };
            return;
        }
        // キーボードボタン: 仮想キーボードを開いてパッドを隠す
        // (パッドが出たままだとキーへのタッチも横取りしてしまうため)
        let kr = kb_rect();
        if x >= kr.left as f32 && x < kr.right as f32 && y >= kr.top as f32 && y < kr.bottom as f32 {
            set_mode(hwnd, Mode::Hidden);
            toggle_touch_keyboard();
            return;
        }
    }
    let st = state();
    if st.contacts.is_empty() {
        // 実カーソル位置で自前座標を再同期する。何か (OS のタッチ→マウス
        // 変換など) が実カーソルだけ動かしていた場合、古い座標から絶対移動
        // するとカーソルが昔の位置へ吸い戻されるため
        let mut pt = Point::default();
        unsafe { GetCursorPos(&mut pt) };
        st.cursor_x = pt.x as f32;
        st.cursor_y = pt.y as f32;
        st.session_start = now;
        st.session_max_contacts = 0;
        st.session_moved = false;
        st.session_consumed = false;
        st.wheel_acc = 0.0;
        st.drag_armed = st.mode == Mode::Pad && st.pending_click;
        st.dragging = false;
        // すべてのタッチにデッドゾーンを付ける: タッチ中の自然なブレは
        // カーソル移動に使わない。キャリブレーションで測った量を超えたら
        // 「意図した移動」とみなす (1回目=カーソル移動、2回目=ドラッグ)
        st.deadzone = st.mode == Mode::Pad;
        unsafe { SetTimer(hwnd, 1, 80, 0) };
        // 枠・タイトルバーの上での (a) 2回目タッチは、その場で即押下して掴む
        // (動き出してから押下すると位置がずれて細い枠を外すため)。
        // 保留中のクリックは送らずに捨てる (送るとダブルクリックになる)
        if st.drag_armed && is_grab_ht(nc_hit_at_cursor()) {
            st.dragging = true;
            clear_pending(hwnd);
            mouse_left(hwnd, true);
        }
    }
    st.contacts.insert(id, Contact { x, y, moved: 0.0 });
    // 2本指になったらスクロール操作なので、保留中のクリックは確定させる
    if st.contacts.len() == 2 {
        st.deadzone = false;
        flush_pending_click(hwnd);
    }
    let n = st.contacts.len();
    if n > st.session_max_contacts {
        st.session_max_contacts = n;
    }
}

fn contact_move(hwnd: Hwnd, id: u32, x: f32, y: f32) {
    let st = state();
    let n = st.contacts.len();
    if let Some(c) = st.contacts.get_mut(&id) {
        let dx = x - c.x;
        let dy = y - c.y;
        c.moved += dx.abs() + dy.abs();
        if c.moved > st.tap_max_move {
            st.session_moved = true;
        }
        c.x = x;
        c.y = y;
        if st.mode == Mode::Pad && !st.session_consumed {
            if n == 1 {
                // デッドゾーン: キャリブレーションで決めた閾値までは
                // タッチ中のブレを無視してカーソルを動かさない。超えたら
                // 「狙った点」のまま (2回目なら押下してドラッグ開始)。
                // 溜めた移動は捨てる (先に動かしてから掴むと狙いがズレる)
                if st.deadzone {
                    if c.moved > st.tap_max_move {
                        st.deadzone = false;
                        if !st.dragging && st.drag_armed {
                            st.dragging = true;
                            clear_pending(hwnd); // ドラッグ確定: 保留中のクリックは捨てる
                            mouse_left(hwnd, true);
                        }
                    }
                } else {
                    // 位置は自前で小数部まで積算し、SendInput の絶対座標で注入する。
                    // - 相対 SendInput はポインタ加速+丸めで感触が崩れた
                    // - SetCursorPos はタッチ中にカーソルが隠れて見えなかった
                    // 絶対座標ならマウス入力扱いでカーソルが表示され続け、加速もない。
                    let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
                    st.cursor_x = (st.cursor_x + dx * st.gain).clamp(0.0, (sw - 1) as f32);
                    st.cursor_y = (st.cursor_y + dy * st.gain).clamp(0.0, (sh - 1) as f32);
                    let nx = (st.cursor_x * 65535.0 / (sw - 1) as f32).round() as i32;
                    let ny = (st.cursor_y * 65535.0 / (sh - 1) as f32).round() as i32;
                    send_mouse(nx, ny, 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE);
                    apply_hole(hwnd, false); // 穴をカーソルに追随させる (ホバー/ホイール用)
                    // ドラッグ開始は (a) ダブルタップの2回目を保持して動かす方式のみ
                    // ((b)「止めてから動く」は v0.7.4 で廃止。右クリックとの競合と
                    // 枠掴みのクセの原因だったため)
                    if !st.dragging && c.moved > st.tap_max_move && st.drag_armed {
                        st.dragging = true;
                        clear_pending(hwnd); // ドラッグ確定: 保留中のクリックは捨てる
                        mouse_left(hwnd, true);
                    }
                }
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
}

/// 自前で管理している座標へ実カーソルを置き直す (絶対座標 SendInput)
fn reassert_cursor() {
    let st = state();
    let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
    let nx = (st.cursor_x * 65535.0 / (sw - 1) as f32).round() as i32;
    let ny = (st.cursor_y * 65535.0 / (sh - 1) as f32).round() as i32;
    send_mouse(nx, ny, 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE);
}

fn on_post_up_timer(hwnd: Hwnd) {
    let st = state();
    if !st.contacts.is_empty() || st.post_up_left == 0 {
        st.post_up_left = 0;
        unsafe { KillTimer(hwnd, 5) };
        return;
    }
    reassert_cursor();
    st.post_up_left -= 1;
    if st.post_up_left == 0 {
        unsafe { KillTimer(hwnd, 5) };
    }
}

fn contact_up(hwnd: Hwnd, id: u32, now: u64) {
    let st = state();
    st.contacts.remove(&id);
    if !st.contacts.is_empty() || st.session_max_contacts == 0 {
        return;
    }
    unsafe { KillTimer(hwnd, 1) };
    // 離した瞬間、OS が標準のタッチリリースとして実カーソルを指の位置へ
    // 戻すことがある (ユーザー指摘)。少し置いてから自前座標へ置き直して
    // ワープに勝つ (タイマー5、50ms x 2回)。新しいタッチが始まって
    // いたら置き直しはしない (セッション開始時の再同期が面倒を見る)。
    st.post_up_left = 2;
    unsafe { SetTimer(hwnd, 5, 50, 0) };
    st.deadzone = false;
    if st.dragging {
        // D&D 終了: 左ボタンを解放
        st.dragging = false;
        mouse_left(hwnd, false);
        return;
    }
    if st.session_consumed {
        return;
    }
    let held = now - st.session_start;
    if st.mode == Mode::Pad
        && held <= TAP_MAX_MS
        && !st.session_moved
        && st.session_max_contacts == 1
    {
        if st.drag_armed {
            // 2回目もタップだった = ダブルクリックとして2回まとめて送る
            // (1回目を保留していたので、ここで初めて両方届く)
            clear_pending(hwnd);
            click(hwnd, false);
            click(hwnd, false);
        } else {
            // クリックは即送らず保留し、ダブルタップ (ドラッグ/ダブル
            // クリック) か単独クリックかを仲裁する (タッチパッドと同じ方式)。
            // 即送りすると2回目の押下がダブルクリックに化けるため
            let st = state();
            st.pending_click = true;
            st.pending_deadline = now + st.arb_window;
            unsafe { SetTimer(hwnd, 2, 40, 0) };
        }
    } else if st.pending_click {
        // 2回目を長く押して離した等、タップにもドラッグにもならなかった
        // 場合は、保留中の1回目を単独クリックとして確定させる
        flush_pending_click(hwnd);
    }
}

// ---------- クリック仲裁 ----------
fn clear_pending(hwnd: Hwnd) {
    let st = state();
    st.pending_click = false;
    unsafe { KillTimer(hwnd, 2) };
}

fn flush_pending_click(hwnd: Hwnd) {
    if state().pending_click {
        clear_pending(hwnd);
        click(hwnd, false);
    }
}

fn on_click_timer(hwnd: Hwnd) {
    let now = unsafe { GetTickCount64() };
    let st = state();
    // セッション中 (2回目タッチの最中) は確定しない。そのセッションの
    // 結末 (ダブルクリック/ドラッグ/ただの保持) で解決する
    if !st.contacts.is_empty() {
        return;
    }
    if st.pending_click && now >= st.pending_deadline {
        flush_pending_click(hwnd);
    } else if !st.pending_click {
        unsafe { KillTimer(hwnd, 2) };
    }
}

// ---------- 長押し = 右クリック ----------
fn on_timer(hwnd: Hwnd) {
    let now = unsafe { GetTickCount64() };
    let st = state();
    if st.mode != Mode::Pad || st.session_consumed || st.dragging {
        return;
    }
    // 2回目タッチ (drag_armed) は「左ボタンを押している」状態なので、
    // 止まっていても右クリックにはしない (ただ押しているだけ)
    if st.drag_armed {
        return;
    }
    if st.contacts.len() == 1 {
        if now - st.session_start >= st.longpress_ms {
            let c = st.contacts.values().next().unwrap();
            if c.moved <= st.tap_max_move {
                st.session_consumed = true;
                click(hwnd, true);
            }
        }
    }
}

// ---------- 描画 (ピクセル単位α) ----------
// 背景はほぼ透明、ヒントと緊急停止ボタンだけ不透明に描く。
// 定数αの全面スモークだと画面全体が暗くなるため、この方式にする。
fn render_overlay(hwnd: Hwnd) {
    unsafe {
        let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
        if sw <= 0 || sh <= 0 {
            return;
        }
        let bmi = BitmapInfo {
            header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: sw,
                bi_height: -sh, // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            colors: [0],
        };
        let mem_dc = CreateCompatibleDC(0);
        let mut bits: *mut c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(mem_dc, &bmi, 0, &mut bits, 0, 0);
        if dib == 0 || bits.is_null() {
            DeleteDC(mem_dc);
            return;
        }
        let old_bmp = SelectObject(mem_dc, dib);
        let npix = (sw * sh) as usize;
        let px = std::slice::from_raw_parts_mut(bits as *mut u32, npix);
        // プリマルチプライド済みスモークで全面を埋める (RGB 0x20 × α)
        let a = SMOKE_ALPHA;
        let ch = (0x20 * a / 255) as u32;
        let smoke = (a << 24) | (ch << 16) | (ch << 8) | ch;
        px.fill(smoke);

        // ヒント (下端中央)
        SetBkMode(mem_dc, TRANSPARENT_BK);
        SetTextColor(mem_dc, 0x00B0B0B0);
        let font = CreateFontW(16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 3, 0, wide("Segoe UI").as_ptr());
        let old_font = SelectObject(mem_dc, font);
        let text = wide("タップ=クリック / 長押し=右クリック / 右下: キーボード・終了ボタン");
        let mut trc = Rect { left: 0, top: sh - 44, right: sw, bottom: sh - 8 };
        DrawTextW(mem_dc, text.as_ptr(), (text.len() - 1) as i32, &mut trc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(mem_dc, old_font);
        DeleteObject(font);

        // 緊急停止ボタン (右下)
        let mut sr = stop_rect();
        let red = CreateSolidBrush(0x000000C8); // 赤 (BGR)
        FillRect(mem_dc, &sr, red);
        DeleteObject(red);
        SetTextColor(mem_dc, 0x00FFFFFF);
        let font2 = CreateFontW(26, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3, 0, wide("Segoe UI").as_ptr());
        let old_font2 = SelectObject(mem_dc, font2);
        let xtext = wide("X");
        DrawTextW(mem_dc, xtext.as_ptr(), (xtext.len() - 1) as i32, &mut sr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(mem_dc, old_font2);
        DeleteObject(font2);

        // キーボードボタン (終了ボタンの左隣): 濃いグレー地にキーの絵
        let kr = kb_rect();
        let kgray = CreateSolidBrush(0x00404040);
        FillRect(mem_dc, &kr, kgray);
        DeleteObject(kgray);
        let kwhite = CreateSolidBrush(0x00FFFFFF);
        for row in 0..2 {
            for col in 0..4 {
                let kx = kr.left + 10 + col * 12;
                let ky = kr.top + 12 + row * 12;
                let key = Rect { left: kx, top: ky, right: kx + 8, bottom: ky + 8 };
                FillRect(mem_dc, &key, kwhite);
            }
        }
        let space = Rect { left: kr.left + 16, top: kr.top + 40, right: kr.right - 16, bottom: kr.top + 48 };
        FillRect(mem_dc, &space, kwhite);
        DeleteObject(kwhite);

        // α修正: GDI が描いたピクセルはα=0になっているので不透明に直す
        // (スモーク部分は SMOKE_ALPHA で埋めてあるので対象外)
        for p in px.iter_mut() {
            if *p >> 24 == 0 {
                *p |= 0xFF00_0000;
            }
        }

        let dst = Point { x: 0, y: 0 };
        let size = Point { x: sw, y: sh };
        let src = Point { x: 0, y: 0 };
        let blend = BlendFunction {
            blend_op: AC_SRC_OVER,
            blend_flags: 0,
            source_constant_alpha: 255,
            alpha_format: AC_SRC_ALPHA,
        };
        UpdateLayeredWindow(hwnd, 0, &dst, &size, mem_dc, &src, 0, &blend, ULW_ALPHA);
        SelectObject(mem_dc, old_bmp);
        DeleteObject(dib);
        DeleteDC(mem_dc);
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

fn curl_err(prefix: &str, out: &std::process::Output) -> String {
    let e = String::from_utf8_lossy(&out.stderr);
    let e = e.trim();
    if e.is_empty() {
        format!("{} (curl 終了コード: {:?})", prefix, out.status.code())
    } else {
        format!("{}\n{}", prefix, &e[..e.len().min(200)])
    }
}

fn check_update(hwnd: Hwnd) {
    tray_modify_icon(hwnd, state().icon_upd); // 確認中は青アイコン
    let current = env!("CARGO_PKG_VERSION");
    // GitHub API は使わない (レート制限回避)。
    // releases/latest のリダイレクト先 URL 末尾が最新タグ。
    let out = std::process::Command::new("curl.exe")
        .args([
            "-fsSL",
            "-o",
            "NUL",
            "-w",
            "%{url_effective}",
            "https://github.com/agent-myu/touch-cursor/releases/latest",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let final_url = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &curl_err("アップデート情報を取得できませんでした", &o), MB_OK);
            return;
        }
        Err(e) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    };
    let tag = match final_url.rsplit("/tag/").next() {
        Some(t) if t.starts_with('v') => t.to_string(),
        _ => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, "最新版のタグを読み取れませんでした", MB_OK);
            return;
        }
    };
    if parse_version(&tag) <= parse_version(current) {
        refresh_tray_icon(hwnd);
        msgbox(hwnd, &format!("最新版です (v{})", current), MB_OK);
        return;
    }
    let url = format!(
        "https://github.com/agent-myu/touch-cursor/releases/download/{}/touch-cursor.zip",
        tag
    );
    if msgbox(
        hwnd,
        &format!("新しいバージョン {} があります。更新しますか？", tag),
        MB_OKCANCEL,
    ) != IDOK
    {
        refresh_tray_icon(hwnd);
        return;
    }
    let dir = std::env::temp_dir().join("touch-cursor-update");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let zip = dir.join("touch-cursor.zip");
    let dl = std::process::Command::new("curl.exe")
        .args(["-fsSL", "-o", zip.to_str().unwrap_or(""), &url])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match dl {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &curl_err("ダウンロードに失敗しました", &o), MB_OK);
            return;
        }
        Err(e) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    }
    let ex = std::process::Command::new("tar.exe")
        .args(["-xf", zip.to_str().unwrap_or(""), "-C", dir.to_str().unwrap_or("")])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if !matches!(ex, Ok(s) if s.success()) {
        refresh_tray_icon(hwnd);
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
        refresh_tray_icon(hwnd);
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        return;
    }
    if std::fs::copy(&new_exe, &cur_exe).is_err() {
        let _ = std::fs::rename(&old_exe, &cur_exe);
        refresh_tray_icon(hwnd);
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        return;
    }
    // 新版が二重起動チェックに引っかからないよう、先にミューテックスを手放す
    unsafe {
        if MUTEX_HANDLE != 0 {
            CloseHandle(MUTEX_HANDLE);
            MUTEX_HANDLE = 0;
        }
    }
    let _ = std::process::Command::new(&cur_exe).spawn();
    unsafe { PostQuitMessage(0) };
}

// ---------- ウィンドウプロシージャ ----------
unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    match msg {
        WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP => {
            on_pointer(hwnd, msg, w);
            0
        }
        WM_PAINT => {
            // 描画は render_overlay (UpdateLayeredWindow) が担う
            let mut ps = PaintStruct {
                hdc: 0,
                f_erase: 0,
                rc_paint: Rect::default(),
                f_restore: 0,
                f_inc_update: 0,
                rgb_reserved: [0; 32],
            };
            BeginPaint(hwnd, &mut ps);
            EndPaint(hwnd, &ps);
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
            if w == 2 {
                on_click_timer(hwnd);
            } else if w == 5 {
                on_post_up_timer(hwnd);
            } else {
                on_timer(hwnd);
            }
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

// ---------- キャリブレーション ----------
// 実際にタップ/ダブルタップ/長押し/ドラッグをやってもらい、指の実測で
// 仲裁ウィンドウ・長押し時間・ドラッグ開始量を決める。結果は touch-cursor.ini。
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const SW_SHOW: i32 = 5;
const WM_CLOSE: u32 = 0x0010;
const PT_MOUSE: u32 = 4;
const DT_LEFT: u32 = 0x0000;
const DT_WORDBREAK: u32 = 0x0010;

struct Calib {
    main_hwnd: Hwnd,
    step: u32, // 0 intro, 1 tap, 2 double-tap, 3 hold, 4 drag, 5 result
    count: usize,
    tracking: bool,
    ignore_up: bool,
    down_at: u64,
    down_x: f32,
    down_y: f32,
    last_x: f32,
    last_y: f32,
    max_move: f32,  // 開始点からの最大変位 (直線距離)
    accum: f32,     // |dx|+|dy| の積算 (本体の moved と同じ物差し)
    tap_durs: Vec<u64>,
    tap_moves: Vec<f32>, // タップ中のブレ (積算移動量)
    expect_second: bool,
    first_up: u64,
    skip_first: bool,
    intervals: Vec<u64>,
    holds: Vec<u64>,
    // ドラッグ計測 (step 4): タップ→2回目保持ドラッグ
    drag_phase: u32, // 0 = 1回目のタップ待ち, 1 = 2回目の保持中
    drag_first_up: u64,
    drag_intervals: Vec<u64>,
    drag_drifts: Vec<f32>, // 2回目で「意図した移動」が始まるまでの積算移動量
    drift_marked: bool,
    new_arb: u64,
    new_longpress: u64,
    new_tap_move: f32,
}

static mut CALIB: Option<Calib> = None;
static mut CALIB_HWND: Hwnd = 0;
static mut CALIB_CLASS_DONE: bool = false;

fn calib() -> &'static mut Calib {
    unsafe { CALIB.as_mut().expect("calib") }
}

fn open_calibration(main: Hwnd) {
    unsafe {
        if CALIB_HWND != 0 {
            SetForegroundWindow(CALIB_HWND);
            return;
        }
        set_mode(main, Mode::Hidden);
        CALIB = Some(Calib {
            main_hwnd: main,
            step: 0,
            count: 0,
            tracking: false,
            ignore_up: false,
            down_at: 0,
            down_x: 0.0,
            down_y: 0.0,
            last_x: 0.0,
            last_y: 0.0,
            max_move: 0.0,
            accum: 0.0,
            tap_durs: Vec::new(),
            tap_moves: Vec::new(),
            expect_second: false,
            first_up: 0,
            skip_first: false,
            intervals: Vec::new(),
            holds: Vec::new(),
            drag_phase: 0,
            drag_first_up: 0,
            drag_intervals: Vec::new(),
            drag_drifts: Vec::new(),
            drift_marked: false,
            new_arb: state().arb_window,
            new_longpress: state().longpress_ms,
            new_tap_move: state().tap_max_move,
        });
        let hinst = GetModuleHandleW(std::ptr::null());
        if !CALIB_CLASS_DONE {
            CALIB_CLASS_DONE = true;
            let wc = WndClassW {
                style: 0,
                lpfn_wnd_proc: Some(calib_wndproc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: 0,
                h_cursor: LoadCursorW(0, IDC_ARROW),
                hbr_background: 0,
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: wide("TouchCursorCalib").as_ptr(),
            };
            RegisterClassW(&wc);
        }
        let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
        let (w, h) = (820, 580);
        let hwnd = CreateWindowExW(
            0,
            wide("TouchCursorCalib").as_ptr(),
            wide("touch-cursor キャリブレーション").as_ptr(),
            WS_CAPTION | WS_SYSMENU,
            (sw - w) / 2,
            (sh - h) / 2,
            w,
            h,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            CALIB = None;
            set_mode(main, Mode::Pad);
            return;
        }
        CALIB_HWND = hwnd;
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

fn calib_finish_step(c: &mut Calib) {
    // ステップ完了時の集計
    match c.step {
        2 => {
            let mx = c.intervals.iter().max().copied().unwrap_or(300);
            c.new_arb = (mx + 60).clamp(200, 500);
        }
        3 => {
            let mn = c.holds.iter().min().copied().unwrap_or(500) as f32;
            c.new_longpress = ((mn * 0.9) as u64).clamp(300, 900);
        }
        4 => {
            // 仲裁ウィンドウはダブルタップとドラッグの間隔の大きい方に合わせる
            if let Some(mx) = c.drag_intervals.iter().max().copied() {
                c.new_arb = c.new_arb.max((mx + 60).clamp(200, 500));
            }
            // デッドゾーン量は「タップ中のブレ」と「ドラッグ開始前のブレ」の
            // 大きい方 + 余裕で決める (タッチ中の小さな移動は使わない)
            let tap_mx = c.tap_moves.iter().copied().fold(0.0f32, f32::max);
            let drag_mx = c.drag_drifts.iter().copied().fold(0.0f32, f32::max);
            c.new_tap_move = (tap_mx.max(drag_mx) + 12.0).clamp(15.0, 70.0);
        }
        _ => {}
    }
}

fn calib_pointer(hwnd: Hwnd, msg: u32, w: usize) {
    let pointer_id = (w & 0xFFFF) as u32;
    let mut info = PointerInfo::default();
    if unsafe { GetPointerInfo(pointer_id, &mut info) } == 0 {
        return;
    }
    if info.pointer_type != PT_TOUCH && info.pointer_type != PT_MOUSE {
        return;
    }
    let mut pt = info.pt_pixel;
    unsafe { ScreenToClient(hwnd, &mut pt) };
    let (x, y) = (pt.x as f32, pt.y as f32);
    let now = unsafe { GetTickCount64() };
    let c = calib();
    match msg {
        WM_POINTERDOWN => {
            if c.step == 0 {
                c.step = 1;
                c.ignore_up = true;
            } else if c.step == 5 {
                // 保存ボタン
                let mut rc = Rect::default();
                unsafe { GetClientRect(hwnd, &mut rc) };
                let (bw, bh) = (260, 64);
                let (bx, by) = ((rc.right - bw) / 2, rc.bottom - bh - 28);
                if (x as i32) >= bx && (x as i32) < bx + bw && (y as i32) >= by && (y as i32) < by + bh {
                    let st = state();
                    st.arb_window = c.new_arb;
                    st.longpress_ms = c.new_longpress;
                    st.tap_max_move = c.new_tap_move;
                    save_settings();
                    unsafe { DestroyWindow(hwnd) };
                    return;
                }
            } else if c.step == 4 && c.drag_phase == 0 && c.drag_first_up != 0 && now - c.drag_first_up <= 800 {
                // ドラッグ計測の2回目タッチ開始
                c.drag_intervals.push(now - c.drag_first_up);
                c.drag_phase = 1;
                c.tracking = true;
                c.down_at = now;
                c.down_x = x;
                c.down_y = y;
                c.last_x = x;
                c.last_y = y;
                c.accum = 0.0;
                c.drift_marked = false;
            } else {
                if c.step == 2 && c.expect_second && now - c.first_up <= 700 {
                    c.intervals.push(now - c.first_up);
                    c.count += 1;
                    c.expect_second = false;
                    c.skip_first = true;
                    if c.count >= 3 {
                        calib_finish_step(c);
                        c.step = 3;
                        c.count = 0;
                    }
                }
                c.tracking = true;
                c.down_at = now;
                c.down_x = x;
                c.down_y = y;
                c.last_x = x;
                c.last_y = y;
                c.max_move = 0.0;
                c.accum = 0.0;
            }
        }
        WM_POINTERUPDATE => {
            if c.tracking {
                let dx = x - c.last_x;
                let dy = y - c.last_y;
                c.accum += dx.abs() + dy.abs();
                c.last_x = x;
                c.last_y = y;
                let disp = ((x - c.down_x).powi(2) + (y - c.down_y).powi(2)).sqrt();
                if disp > c.max_move {
                    c.max_move = disp;
                }
                // ドラッグ計測: 直線で 60px 動いた時点の積算量 = 意図前のブレ
                if c.step == 4 && c.drag_phase == 1 && !c.drift_marked && disp >= 60.0 {
                    c.drift_marked = true;
                    c.drag_drifts.push(c.accum);
                }
            }
        }
        WM_POINTERUP => {
            if c.ignore_up {
                c.ignore_up = false;
                unsafe { InvalidateRect(hwnd, std::ptr::null(), 1) };
                return;
            }
            if !c.tracking {
                return;
            }
            c.tracking = false;
            let dur = now - c.down_at;
            let is_tap = dur <= 800 && c.max_move <= 80.0;
            match c.step {
                1 => {
                    if is_tap {
                        c.tap_durs.push(dur);
                        c.tap_moves.push(c.accum);
                        c.count += 1;
                        if c.count >= 3 {
                            c.step = 2;
                            c.count = 0;
                            c.expect_second = false;
                        }
                    }
                }
                2 => {
                    if is_tap {
                        if c.skip_first {
                            c.skip_first = false;
                        } else {
                            c.first_up = now;
                            c.expect_second = true;
                        }
                    }
                }
                3 => {
                    if (200..=2500).contains(&dur) && c.max_move <= 80.0 {
                        c.holds.push(dur);
                        c.count += 1;
                        if c.count >= 3 {
                            calib_finish_step(c);
                            c.step = 4;
                            c.count = 0;
                            c.drag_phase = 0;
                            c.drag_first_up = 0;
                        }
                    }
                }
                4 => {
                    if c.drag_phase == 0 {
                        if is_tap {
                            c.drag_first_up = now;
                        }
                    } else {
                        // 2回目を離した = 1回分完了 (ドラッグとして成立した分だけ)
                        if c.drift_marked {
                            c.count += 1;
                            if c.count >= 3 {
                                calib_finish_step(c);
                                c.step = 5;
                                c.count = 0;
                            }
                        }
                        c.drag_phase = 0;
                        c.drag_first_up = 0;
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    unsafe { InvalidateRect(hwnd, std::ptr::null(), 1) };
}

fn calib_text(hdc: isize, text: &str, rect: &mut Rect) {
    let w = wide(text);
    unsafe { DrawTextW(hdc, w.as_ptr(), (w.len() - 1) as i32, rect, DT_LEFT | DT_WORDBREAK) };
}

fn calib_paint(hwnd: Hwnd) {
    unsafe {
        let mut ps = PaintStruct {
            hdc: 0,
            f_erase: 0,
            rc_paint: Rect::default(),
            f_restore: 0,
            f_inc_update: 0,
            rgb_reserved: [0; 32],
        };
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = Rect::default();
        GetClientRect(hwnd, &mut rc);
        let bg = CreateSolidBrush(0x002E2A28);
        FillRect(hdc, &rc, bg);
        DeleteObject(bg);
        SetBkMode(hdc, 1); // TRANSPARENT
        SetTextColor(hdc, 0x00F2F2F2);
        let font_big = CreateFontW(34, 0, 0, 0, 600, 0, 0, 0, 0, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
        let font_mid = CreateFontW(22, 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
        let c = calib();
        let dots = |n: usize| -> String {
            let mut s = String::new();
            for i in 0..3 {
                s.push(if i < n { '●' } else { '○' });
            }
            s
        };
        let (title, body): (String, String) = match c.step {
            0 => (
                "タッチのキャリブレーション".to_string(),
                "これから、ふだん通りの操作を実際にやってもらいます。\nタップ / ダブルタップ / 長押し / ドラッグ（タップ→2回目を保持して動かす）の実測から、あなたの指に合うタイミングを決めます。\n\n画面をタップして開始。やめるときは右上の × 。".to_string(),
            ),
            1 => (
                "1. タップしてください".to_string(),
                format!("ふだん通りに 3 回タップ。\n\n{}", dots(c.count)),
            ),
            2 => (
                "2. ダブルタップしてください".to_string(),
                format!("ふだん通りの速さで 3 回。間隔を測って、クリックの仲裁ウィンドウを決めます。\n\n{}", dots(c.count)),
            ),
            3 => (
                "3. 長押ししてください".to_string(),
                format!("「右クリックしたい」と思ったところで離してください。3 回。\n\n{}", dots(c.count)),
            ),
            4 => (
                "4. ドラッグしてください".to_string(),
                format!("タップ → 2回目を押さえたまま横にドラッグ、を 3 回。\n2回目までの間隔と、掴み始めるまでの指のブレを測ります。\n\n{}", dots(c.count)),
            ),
            _ => {
                let tap_avg = if c.tap_durs.is_empty() { 0 } else { c.tap_durs.iter().sum::<u64>() / c.tap_durs.len() as u64 };
                let iv_max = c.intervals.iter().max().copied().unwrap_or(0);
                let div_max = c.drag_intervals.iter().max().copied().unwrap_or(0);
                let hold_min = c.holds.iter().min().copied().unwrap_or(0);
                (
                    "結果".to_string(),
                    format!(
                        "ダブルタップ間隔: 最大 {iv_max}ms / ドラッグの2回目まで: 最大 {div_max}ms\n→ クリック仲裁ウィンドウ: {}ms\n\n長押し: 最短 {hold_min}ms\n→ 長押し判定: {}ms\n\nタッチ中のブレ実測 → 無視する量 (デッドゾーン): {:.0}px\n\n（参考）タップ時間: 平均 {tap_avg}ms",
                        c.new_arb, c.new_longpress, c.new_tap_move
                    ),
                )
            }
        };
        let old = SelectObject(hdc, font_big);
        let mut r1 = Rect { left: 44, top: 36, right: rc.right - 44, bottom: 110 };
        calib_text(hdc, &title, &mut r1);
        SelectObject(hdc, font_mid);
        let mut r2 = Rect { left: 44, top: 120, right: rc.right - 44, bottom: rc.bottom - 120 };
        calib_text(hdc, &body, &mut r2);
        SelectObject(hdc, old);
        DeleteObject(font_big);
        DeleteObject(font_mid);
        if c.step == 5 {
            let (bw, bh) = (260, 64);
            let (bx, by) = ((rc.right - bw) / 2, rc.bottom - bh - 28);
            let btn = Rect { left: bx, top: by, right: bx + bw, bottom: by + bh };
            let brush = CreateSolidBrush(0x000080FF);
            FillRect(hdc, &btn, brush);
            DeleteObject(brush);
            let f = CreateFontW(24, 0, 0, 0, 600, 0, 0, 0, 0, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
            let o2 = SelectObject(hdc, f);
            SetTextColor(hdc, 0x00FFFFFF);
            let mut rb = btn;
            calib_text(hdc, "      保存して閉じる", &mut rb);
            SelectObject(hdc, o2);
            DeleteObject(f);
        }
        EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn calib_wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    match msg {
        WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP => {
            calib_pointer(hwnd, msg, w);
            0
        }
        WM_PAINT => {
            calib_paint(hwnd);
            0
        }
        WM_CLOSE => {
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
            let main = unsafe { CALIB.as_ref().map(|c| c.main_hwnd).unwrap_or(0) };
            unsafe {
                CALIB_HWND = 0;
                CALIB = None;
            }
            if main != 0 {
                set_mode(main, Mode::Pad);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

fn main() {
    if !acquire_instance_lock() {
        return; // 既に起動している
    }
    // 合成タッチ注入 (InjectTouchInput) は仮想キーボードを起動できなかった
    // (v0.5.0 で実験し不採用)。タップはマウス注入に戻してある。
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
            h_icon: load_ico(ICON_ON),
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
            mode: Mode::Hidden,
            contacts: HashMap::new(),
            session_max_contacts: 0,
            session_start: 0,
            session_moved: false,
            session_consumed: false,
            wheel_acc: 0.0,
            cursor_x: 0.0,
            cursor_y: 0.0,
            pending_click: false,
            pending_deadline: 0,
            post_up_left: 0,
            drag_armed: false,
            arb_window: 300,
            longpress_ms: LONGPRESS_MS,
            gain: GAIN,
            tap_max_move: TAP_MAX_MOVE,
            deadzone: false,

            dragging: false,
            last_shape_check: 0,
            hole_cx: -10000,
            hole_cy: -10000,
            icon_on: 0,
            icon_off: 0,
            icon_upd: 0,
            main_hwnd: hwnd,
        });
        {
            let st = state();
            st.icon_on = load_ico(ICON_ON);
            st.icon_off = load_ico(ICON_OFF);
            st.icon_upd = load_ico(ICON_UPD);
            if st.icon_on == 0 {
                st.icon_on = unsafe { LoadIconW(0, IDI_APPLICATION) };
            }
            if st.icon_off == 0 {
                st.icon_off = st.icon_on;
            }
            if st.icon_upd == 0 {
                st.icon_upd = st.icon_on;
            }
        }
        load_settings();
        RegisterHotKey(hwnd, HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT, VK_P as u32);
        RegisterHotKey(hwnd, HOTKEY_QUIT, MOD_CONTROL | MOD_ALT, VK_Q as u32);
        let mut d = tray_data(hwnd);
        Shell_NotifyIconW(NIM_ADD, &mut d);
        // 起動したらすぐパッドモードで開始する
        set_mode(hwnd, Mode::Pad);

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
