#![windows_subsystem = "windows"]
// TouchCursor — 仕様は SPEC.md、純粋ロジックと単体テストは src/logic.rs
// - トレイアイコン常駐、タップでパッド表示/隠す
// - パッド: ドラッグ=相対カーソル移動(自前カーソル描画+実カーソル同期)
//           タップ=左クリック / 長押し=右クリック / 2本指上下=ホイール
// - Ctrl+Alt+Q = 完全終了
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
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CONTEXTMENU: u32 = 0x007B;
const WM_POINTERUPDATE: u32 = 0x0245;
const WM_POINTERDOWN: u32 = 0x0246;
const WM_POINTERUP: u32 = 0x0247;
const PT_TOUCH: u32 = 2;
const WM_HOTKEY: u32 = 0x0312;
// システムカーソル
const WM_TIMER: u32 = 0x0113;
const WM_TRAYICON: u32 = 0x0401;

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;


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
const SWP_NOACTIVATE: u32 = 0x0010;
const HWND_TOPMOST: Hwnd = -1;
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
const MENU_QUIT: usize = 1002;
const MENU_UPDATE: usize = 1003;
const MENU_CALIB: usize = 1004;
const MENU_SETTINGS: usize = 1005;
const MENU_MCP_STOP: usize = 1006;
const MENU_MCP_START: usize = 1007;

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
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn PostQuitMessage(code: i32);
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetSysColor(index: i32) -> u32;
    fn SystemParametersInfoW(action: u32, ui_param: u32, pv: *mut c_void, win_ini: u32) -> i32;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    fn FrameRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    fn GetPointerInfo(pointer_id: u32, info: *mut PointerInfo) -> i32;
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    fn LoadCursorW(instance: Hinstance, name: usize) -> isize;
    fn LoadIconW(instance: Hinstance, name: usize) -> isize;
    fn CreateIconFromResourceEx(res: *const u8, size: u32, is_icon: i32, version: u32, cx: i32, cy: i32, flags: u32) -> isize;
    fn GetIconInfo(icon: isize, info: *mut IconInfo) -> i32;
    fn CreateIconIndirect(info: *const IconInfo) -> isize;
    fn DrawIconEx(hdc: isize, x: i32, y: i32, icon: isize, cx: i32, cy: i32, step: u32, flicker: isize, flags: u32) -> i32;
    fn GetCurrentProcess() -> isize;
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
    fn GetDesktopWindow() -> Hwnd;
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
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn GetExitCodeProcess(handle: isize, code: *mut u32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult;
    fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(obj: i32) -> isize;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(key: isize, sub: *const u16, opts: u32, sam: u32, result: *mut isize) -> i32;
    fn RegSetValueExW(key: isize, name: *const u16, res: u32, typ: u32, data: *const u8, cb: u32) -> i32;
    fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
    fn RegCloseKey(key: isize) -> i32;
    fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32;
    fn GetTokenInformation(token: isize, class: u32, info: *mut c_void, len: u32, ret_len: *mut u32) -> i32;
}

#[repr(C)]
struct ShellExecuteInfoW {
    cb_size: u32,
    f_mask: u32,
    hwnd: Hwnd,
    lp_verb: *const u16,
    lp_file: *const u16,
    lp_parameters: *const u16,
    lp_directory: *const u16,
    n_show: i32,
    h_inst_app: isize,
    lp_id_list: *mut c_void,
    lp_class: *const u16,
    hkey_class: isize,
    dw_hot_key: u32,
    h_icon: isize,
    h_process: isize,
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32;
    fn ShellExecuteW(hwnd: Hwnd, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
    fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: isize, path: *mut *mut u16) -> i32;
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
    fn GetObjectW(obj: isize, size: i32, buf: *mut c_void) -> i32;
    fn SetBkColor(hdc: isize, color: u32) -> u32;
    fn GetTextExtentPoint32W(hdc: isize, text: *const u16, len: i32, size: *mut TextSize) -> i32;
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
// 既定値と物差しは touch_cursor::logic が正 (単体テストの対象)

// ---------- 設定ファイル (exe と同じフォルダの <exe名>.ini) ----------
fn exe_path_string() -> String {
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    buf.truncate(n);
    String::from_utf16_lossy(&buf)
}

fn settings_path() -> std::path::PathBuf {
    let mut p = std::path::PathBuf::from(exe_path_string());
    p.set_extension("ini");
    p
}

fn load_settings() {
    let Ok(text) = std::fs::read_to_string(settings_path()) else {
        return;
    };
    let s = touch_cursor::logic::parse_settings(&text);
    let st = state();
    st.arb_window = s.arb_window_ms;
    st.longpress_ms = s.longpress_ms;
    st.gain = s.gain;
    st.tap_max_move = s.tap_max_move_px;
    st.autostart = s.autostart;
    st.start_pad = s.start_pad;
    st.shortcut = s.shortcut;
    st.mcp_show = s.mcp_show;
    st.mcp_autostart = s.mcp_autostart;
    st.kb_show = s.kb_show;
    st.hint_show = s.hint_show;
    st.hint_text = s.hint_text.clone();
    st.hint_color = s.hint_color;
    st.kb_fx = s.kb_fx;
    st.kb_fy = s.kb_fy;
    st.mcp_fx = s.mcp_fx;
    st.mcp_fy = s.mcp_fy;
    st.hint_fx = s.hint_fx;
    st.hint_fy = s.hint_fy;
    st.hint_font_face = s.hint_font_face.clone();
    st.hint_font_pt = s.hint_font_pt;
    st.hint_font_bold = s.hint_font_bold;
    st.hint_font_italic = s.hint_font_italic;
    st.mcp_version = s.mcp_version.clone();
}

fn save_settings() {
    let st = state();
    let s = touch_cursor::logic::Settings {
        arb_window_ms: st.arb_window,
        longpress_ms: st.longpress_ms,
        gain: st.gain,
        tap_max_move_px: st.tap_max_move,
        autostart: st.autostart,
        start_pad: st.start_pad,
        shortcut: st.shortcut,
        mcp_show: st.mcp_show,
        mcp_autostart: st.mcp_autostart,
        kb_show: st.kb_show,
        hint_show: st.hint_show,
        hint_text: st.hint_text.clone(),
        hint_color: st.hint_color,
        kb_fx: st.kb_fx,
        kb_fy: st.kb_fy,
        mcp_fx: st.mcp_fx,
        mcp_fy: st.mcp_fy,
        hint_fx: st.hint_fx,
        hint_fy: st.hint_fy,
        hint_font_face: st.hint_font_face.clone(),
        hint_font_pt: st.hint_font_pt,
        hint_font_bold: st.hint_font_bold,
        hint_font_italic: st.hint_font_italic,
        mcp_version: st.mcp_version.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    let _ = std::fs::write(settings_path(), touch_cursor::logic::settings_to_string(&s));
}

// ---------- 配置 (AppData への自己展開) とショートカット ----------

fn install_dir() -> std::path::PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(base).join("TouchCursor")
}

const FOLDERID_DESKTOP: Guid = Guid {
    d1: 0xB4BFCC3A,
    d2: 0xDB2C,
    d3: 0x424C,
    d4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
};

fn desktop_dir() -> std::path::PathBuf {
    unsafe {
        let mut ptr: *mut u16 = std::ptr::null_mut();
        let hr = SHGetKnownFolderPath(&FOLDERID_DESKTOP, 0, 0, &mut ptr);
        if hr == 0 && !ptr.is_null() {
            let mut len = 0;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            CoTaskMemFree(ptr as *mut c_void);
            return std::path::PathBuf::from(s);
        }
    }
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    std::path::PathBuf::from(home).join("Desktop")
}

const CLSID_SHELL_LINK: Guid = Guid {
    d1: 0x00021401,
    d2: 0,
    d3: 0,
    d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_ISHELL_LINK_W: Guid = Guid {
    d1: 0x000214F9,
    d2: 0,
    d3: 0,
    d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_IPERSIST_FILE: Guid = Guid {
    d1: 0x0000010B,
    d2: 0,
    d3: 0,
    d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};

/// デスクトップに TouchCursor.lnk を作る (IShellLink)。
/// パッドの COM 利用と同じ素朴な vtable 呼び出しで済ませる
fn create_desktop_shortcut_for(exe: &str) -> bool {
    unsafe {
        let hr = CoInitializeEx(std::ptr::null_mut(), 0x2); // APARTMENTTHREADED
        let should_uninit = hr == 0 || hr == 1;
        let mut obj: *mut c_void = std::ptr::null_mut();
        // CLSCTX_INPROC_SERVER = 0x1
        let created = CoCreateInstance(
            &CLSID_SHELL_LINK,
            std::ptr::null_mut(),
            0x1,
            &IID_ISHELL_LINK_W,
            &mut obj,
        ) == 0
            && !obj.is_null();
        let mut result = false;
        if created {
            let vtbl = *(obj as *const *const usize);
            let set_path: extern "system" fn(*mut c_void, *const u16) -> i32 =
                std::mem::transmute(*vtbl.add(20));
            let set_workdir: extern "system" fn(*mut c_void, *const u16) -> i32 =
                std::mem::transmute(*vtbl.add(9));
            let set_icon: extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                std::mem::transmute(*vtbl.add(17));
            let exe_w = wide(exe);
            set_path(obj, exe_w.as_ptr());
            if let Some(dir) = std::path::Path::new(exe).parent() {
                let d = wide(&dir.to_string_lossy());
                set_workdir(obj, d.as_ptr());
            }
            set_icon(obj, exe_w.as_ptr(), 0);
            let qi: extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
                std::mem::transmute(*vtbl.add(0));
            let mut pf: *mut c_void = std::ptr::null_mut();
            if qi(obj, &IID_IPERSIST_FILE, &mut pf) == 0 && !pf.is_null() {
                let pv = *(pf as *const *const usize);
                // IPersistFile は IPersist (GetClassID=3) を継ぐので
                // IsDirty=4, Load=5, Save=6, SaveCompleted=7, GetCurFile=8
                let save: extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                    std::mem::transmute(*pv.add(6));
                let lnk = desktop_dir().join("TouchCursor.lnk");
                let lnk_w = wide(&lnk.to_string_lossy());
                result = save(pf, lnk_w.as_ptr(), 1) == 0;
                let rel: extern "system" fn(*mut c_void) -> u32 =
                    std::mem::transmute(*pv.add(2));
                rel(pf);
            }
            let release: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*vtbl.add(2));
            release(obj);
        }
        if should_uninit {
            CoUninitialize();
        }
        result
    }
}

fn create_desktop_shortcut() -> bool {
    create_desktop_shortcut_for(&exe_path_string())
}

fn shortcut_path() -> std::path::PathBuf {
    desktop_dir().join("TouchCursor.lnk")
}

/// ini の version= 行だけを書き換える (他の行はそのまま残す)
fn set_ini_version(dir: &std::path::Path, ver: &str) {
    let path = dir.join("TouchCursor.ini");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.starts_with("version=")).collect();
    let owned;
    if lines.is_empty() {
        owned = format!("version={}", ver);
        lines.push(&owned);
        let _ = std::fs::write(&path, lines.join("\n") + "\n");
        return;
    }
    let mut out = lines.join("\n");
    out.push_str(&format!("\nversion={}\n", ver));
    let _ = std::fs::write(&path, out);
}

/// 起動役: 配置先以外から起動されたら、自分を配置先
/// (%LocalAppData%\TouchCursor) へ置いて配置先から起動し直す。
/// true を返したら、このプロセスは役目を終えて終了する
fn bootstrap() -> bool {
    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return false,
    };
    let dir = install_dir();
    let target = dir.join("TouchCursor.exe");
    if cur.to_string_lossy().eq_ignore_ascii_case(&target.to_string_lossy()) {
        return false; // 配置先から起動された = 本体
    }
    let _ = std::fs::create_dir_all(&dir);
    let my_ver = touch_cursor::logic::parse_version(env!("CARGO_PKG_VERSION"));
    // 配置済みバージョンは ini の version= で管理する (専用ファイルは廃止)
    let installed_ver = std::fs::read_to_string(dir.join("TouchCursor.ini"))
        .map(|t| touch_cursor::logic::parse_version(&touch_cursor::logic::parse_settings(&t).version))
        .unwrap_or((0, 0, 0));
    if !target.exists() || my_ver > installed_ver {
        // 配置先が実行中でも入れ替えられるようリネーム方式で差し替える
        let old = dir.join("TouchCursor.old");
        let _ = std::fs::remove_file(&old);
        if target.exists() {
            let _ = std::fs::rename(&target, &old);
        }
        if std::fs::copy(&cur, &target).is_ok() {
            // ini の引き継ぎ (配置先に無ければ、起動役の隣から移す)
            let dst_ini = dir.join("TouchCursor.ini");
            if !dst_ini.exists() {
                if let Some(cur_dir) = cur.parent() {
                    for name in ["TouchCursor.ini", "touch-cursor.ini"] {
                        let src_ini = cur_dir.join(name);
                        if src_ini.exists() {
                            let _ = std::fs::copy(&src_ini, &dst_ini);
                            break;
                        }
                    }
                }
            }
            // 配置した版を ini の version= に記録する
            set_ini_version(&dir, env!("CARGO_PKG_VERSION"));
        } else if old.exists() {
            let _ = std::fs::rename(&old, &target); // 失敗したら元に戻す
        }
    }
    // デスクトップショートカット (設定がオフなら作らない)
    let want_shortcut = std::fs::read_to_string(dir.join("TouchCursor.ini"))
        .map(|t| touch_cursor::logic::parse_settings(&t).shortcut)
        .unwrap_or(true);
    if want_shortcut && !shortcut_path().exists() {
        create_desktop_shortcut_for(&target.to_string_lossy());
    }
    match std::process::Command::new(&target).spawn() {
        Ok(_) => true,
        Err(_) => false, // 配置先を起動できないなら手元の exe で動く
    }
}

// ---------- 自動起動 ----------
// ユーザー権限: HKCU の Run キー (昇格なし)
// 管理者権限: タスクスケジューラ (Run キーからは昇格起動できないため)。
//   登録・解除は UAC で自分自身を昇格実行して行う (--autostart-admin)
const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_NAME: &str = "touch-cursor";
const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;

fn set_user_run(on: bool) -> bool {
    let sub = wide(RUN_KEY_PATH);
    let name = wide(AUTOSTART_NAME);
    unsafe {
        let mut hkey: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) != 0 {
            return false;
        }
        let ok = if on {
            let data = wide(&format!("\"{}\"", exe_path_string()));
            RegSetValueExW(
                hkey,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            ) == 0
        } else {
            RegDeleteValueW(hkey, name.as_ptr());
            true // 無いものを消すのも成功扱い
        };
        RegCloseKey(hkey);
        ok
    }
}

/// schtasks を実行する (昇格済みヘルパーの中身と、通常時の両方から使う)
fn run_schtasks(on: bool, exe: &str) -> i32 {
    let mut cmd = std::process::Command::new("schtasks");
    if on {
        let tr = format!("\"{}\"", exe);
        cmd.args(["/Create", "/SC", "ONLOGON", "/TN", AUTOSTART_NAME, "/TR", &tr, "/RL", "HIGHEST", "/F"]);
    } else {
        cmd.args(["/Delete", "/TN", AUTOSTART_NAME, "/F"]);
    }
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(_) => 1,
    }
}

/// 自分自身を UAC 昇格で起動し、タスクスケジューラ登録/解除をやらせて待つ
fn elevate_autostart(on: bool) -> bool {
    let exe = exe_path_string();
    let file = wide(&exe);
    let verb = wide("runas");
    let params = wide(&format!(
        "--autostart-admin {} \"{}\"",
        if on { "on" } else { "off" },
        exe
    ));
    let mut sei = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: 0x0000_0040, // SEE_MASK_NOCLOSEPROCESS
        hwnd: 0,
        lp_verb: verb.as_ptr(),
        lp_file: file.as_ptr(),
        lp_parameters: params.as_ptr(),
        lp_directory: std::ptr::null(),
        n_show: 0, // SW_HIDE
        h_inst_app: 0,
        lp_id_list: std::ptr::null_mut(),
        lp_class: std::ptr::null(),
        hkey_class: 0,
        dw_hot_key: 0,
        h_icon: 0,
        h_process: 0,
    };
    unsafe {
        if ShellExecuteExW(&mut sei) == 0 || sei.h_process == 0 {
            return false; // UAC でキャンセルされた等
        }
        WaitForSingleObject(sei.h_process, 0xFFFF_FFFF);
        let mut code: u32 = 1;
        GetExitCodeProcess(sei.h_process, &mut code);
        CloseHandle(sei.h_process);
        code == 0
    }
}

/// 自動起動の登録状態を old から new へ移す。失敗したら false
fn apply_autostart(old: touch_cursor::logic::Autostart, new: touch_cursor::logic::Autostart) -> bool {
    use touch_cursor::logic::Autostart;
    if old == new {
        return true; // 登録先は配置先で固定なので、書き直しは不要
    }
    match old {
        Autostart::User => {
            set_user_run(false);
        }
        Autostart::Admin => {
            if !elevate_autostart(false) {
                return false;
            }
        }
        Autostart::Off => {}
    }
    match new {
        Autostart::User => set_user_run(true),
        Autostart::Admin => elevate_autostart(true),
        Autostart::Off => true,
    }
}
const WHEEL_STEP_PX: f32 = 28.0;
const SMOKE_ALPHA: u32 = 18; // 背景のα (ピクセル単位αでほぼ透明に)
const BTN_SIZE: i32 = 64;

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
    autostart: touch_cursor::logic::Autostart, // 自動起動の登録先 (設定)
    start_pad: bool,   // アプリ起動時にパッドを有効にするか (設定)
    shortcut: bool,    // デスクトップにショートカットを置くか (設定)
    kb_show: bool,     // 仮想キーボードボタンを表示するか (設定)
    hint_show: bool,   // 説明文を表示するか (設定)
    mcp_show: bool,    // MCPボタンを表示するか (設定)
    mcp_autostart: bool, // TC の起動時にブリッジを起動するか (設定)
    hint_text: String, // 説明文の文言 (設定)
    hint_color: u32,   // 説明文の色 0xRRGGBB (設定)
    kb_fx: f32,        // キーボードボタンの位置 (作業領域比)
    kb_fy: f32,
    hint_fx: f32,      // 説明文の位置 (作業領域比、負なら中央)
    hint_fy: f32,
    mcp_fx: f32,       // MCPボタンの位置 (作業領域比、負ならキーボードボタンの左隣)
    mcp_fy: f32,
    hint_font_face: String, // ヘルプのフォント名 (設定)
    hint_font_pt: u32,      // ヘルプのフォントサイズ pt (設定)
    hint_font_bold: bool,
    hint_font_italic: bool,
    mcp_active: bool,  // TouchCursorMCP が操作中 (パッドは譲る)
    mcp_prev_pad: bool, // MCP が始まる前にパッドが出ていたか
    mcp_child: Option<std::process::Child>, // 起動したブリッジ (終了監視と kill に使う)
    mcp_version: String, // インストールした TouchCursorMCP のタグ (空 = 未記録)
    edit_target: u8,   // 移動中の要素 (0 なし, 1 キーボードボタン, 2 説明文, 3 MCPボタン)
    move_last_x: f32,  // 移動モード中の直前の指位置
    move_last_y: f32,
    move_acc: f32,     // このタッチで動いた量 (タップ判定用)
    edit_last_render: u64,
    deadzone: bool,    // 2回目タッチの微小移動を無視している間

    dragging: bool,    // 左ボタンを押下中 (D&D)
    hole_cx: i32,      // 常駐の穴 (ホバー用) の中心
    hole_cy: i32,
    icon_on: isize,
    icon_off: isize,
    icon_upd: isize,
}

/// カーソル周りに小さな穴を常時開ける。下のアプリへマウス移動
/// (ホバー) とクリックを通すため。数pxの移動では張り替えない。
/// State は引数で受け取る (呼び出し側が借用を持ったまま state() を
/// 取り直す形にしないため)
fn apply_hole(st: &mut State, hwnd: Hwnd, force: bool) {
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

/// 物理タッチパッド等で実カーソルだけが動いたとき、穴を実カーソルへ
/// 追従させる。穴は自前座標にしか付いてこない作りだったので、物理
/// クリックがオーバーレイに吸われて死ぬ問題への対処
fn on_hole_timer(hwnd: Hwnd) {
    let st = state();
    if st.mode != Mode::Pad {
        return;
    }
    let mut pt = Point::default();
    unsafe { GetCursorPos(&mut pt) };
    if (pt.x - st.cursor_x.round() as i32).abs() >= 3
        || (pt.y - st.cursor_y.round() as i32).abs() >= 3
    {
        st.cursor_x = pt.x as f32;
        st.cursor_y = pt.y as f32;
        apply_hole(st, hwnd, false);
    }
}

/// ボタンエリア (画面右下)。オーバーレイ内蔵。
/// 作業領域 (タスクバーを除いた使える範囲)
fn work_area() -> Rect {
    let mut rc = Rect::default();
    unsafe { SystemParametersInfoW(0x0030, 0, &mut rc as *mut Rect as *mut c_void, 0) };
    if rc.right <= rc.left || rc.bottom <= rc.top {
        rc = Rect {
            left: 0,
            top: 0,
            right: unsafe { GetSystemMetrics(0) },
            bottom: unsafe { GetSystemMetrics(1) },
        };
    }
    rc
}

/// 画面全体の矩形
fn screen_rect() -> Rect {
    Rect {
        left: 0,
        top: 0,
        right: unsafe { GetSystemMetrics(0) },
        bottom: unsafe { GetSystemMetrics(1) },
    }
}

/// 0xRRGGBB と COLORREF (0x00BBGGRR) の相互変換 (R と B を入れ替える)
fn swap_rb(c: u32) -> u32 {
    ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)
}

fn btn_rect() -> Rect {
    // 位置は作業領域に対する比率で持ち、画面内に収まるよう丸める
    let st = state();
    let wa = work_area();
    let (waw, wah) = (wa.right - wa.left, wa.bottom - wa.top);
    let mut left = wa.left + (st.kb_fx * waw as f32).round() as i32;
    let mut top = wa.top + (st.kb_fy * wah as f32).round() as i32;
    // 作業領域がボタンより小さい異常時でも clamp が min > max で
    // パニックしないよう、hint_box と同じガードを入れる
    left = left.clamp(wa.left, (wa.right - BTN_SIZE).max(wa.left));
    top = top.clamp(wa.top, (wa.bottom - BTN_SIZE).max(wa.top));
    Rect {
        left,
        top,
        right: left + BTN_SIZE,
        bottom: top + BTN_SIZE,
    }
}

/// ヘルプのフォントの高さ (pt から DPI 連動で px 化)
fn hint_font_height() -> i32 {
    let dpi = unsafe { GetDpiForSystem() } as i32;
    ((state().hint_font_pt as i32 * dpi + 36) / 72).max(10)
}

/// ヘルプ用フォントを作る (高さ px と太さを指定)
fn make_hint_font(height_px: i32, weight: i32) -> isize {
    let st = state();
    unsafe {
        CreateFontW(
            -height_px, 0, 0, 0, weight,
            if st.hint_font_italic { 1 } else { 0 },
            0, 0, 1, 0, 0, 3, 0,
            wide(&st.hint_font_face).as_ptr(),
        )
    }
}

fn measure_hint_text(text: &str, fh: i32, weight: i32) -> i32 {
    unsafe {
        let dc = CreateCompatibleDC(0);
        let font = make_hint_font(fh, weight);
        let old = SelectObject(dc, font);
        let w = wide(text);
        let mut sz = TextSize::default();
        GetTextExtentPoint32W(dc, w.as_ptr(), (w.len() - 1) as i32, &mut sz);
        SelectObject(dc, old);
        DeleteObject(font);
        DeleteDC(dc);
        sz.cx
    }
}

/// 説明文の表示枠 (画面全体に対する比率で配置。fx が負なら中央)
fn hint_box() -> Rect {
    let st = state();
    let wa = screen_rect();
    let fh = hint_font_height();
    // 幅の計測は描画時 (render_overlay) と同じ太さで測る
    let bw = measure_hint_text(&st.hint_text, fh, if st.hint_font_bold { 700 } else { 400 }) + fh * 2;
    let bh = fh * 2;
    let (waw, wah) = (wa.right - wa.left, wa.bottom - wa.top);
    let mut left = if st.hint_fx < 0.0 {
        wa.left + (waw - bw) / 2
    } else {
        wa.left + (st.hint_fx * waw as f32).round() as i32
    };
    let mut top = wa.top + (st.hint_fy * wah as f32).round() as i32;
    left = left.clamp(wa.left, (wa.right - bw).max(wa.left));
    top = top.clamp(wa.top, (wa.bottom - bh).max(wa.top));
    Rect {
        left,
        top,
        right: left + bw,
        bottom: top + bh,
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
fn mouse_left(st: &mut State, hwnd: Hwnd, down: bool) {
    apply_hole(st, hwnd, true);
    send_mouse(0, 0, 0, if down { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP });
    unsafe { Sleep(10) };
}


/// クリックはカーソル周りの常駐の穴を通して下のアプリへ届ける。
/// オーバーレイ自体は表示したままなのでチラつかない。
fn click(st: &mut State, hwnd: Hwnd, right: bool) {
    let (down, up) = if right {
        (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
    } else {
        (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
    };
    apply_hole(st, hwnd, true);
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

#[repr(C)]
#[derive(Default)]
struct TextSize {
    cx: i32,
    cy: i32,
}

#[repr(C)]
struct ChooseColorW {
    size: u32,
    owner: Hwnd,
    instance: isize,
    rgb_result: u32,
    custom_colors: *mut u32,
    flags: u32,
    custom_data: isize,
    hook: isize,
    template_name: *const u16,
}

#[link(name = "comdlg32")]
extern "system" {
    fn ChooseColorW(cc: *mut ChooseColorW) -> i32;
    fn ChooseFontW(cf: *mut ChooseFontW) -> i32;
}

#[repr(C)]
#[derive(Clone)]
struct LogFontW {
    height: i32,
    width: i32,
    escapement: i32,
    orientation: i32,
    weight: i32,
    italic: u8,
    underline: u8,
    strike_out: u8,
    char_set: u8,
    out_precision: u8,
    clip_precision: u8,
    quality: u8,
    pitch_and_family: u8,
    face_name: [u16; 32],
}

impl Default for LogFontW {
    fn default() -> Self {
        LogFontW {
            height: 0,
            width: 0,
            escapement: 0,
            orientation: 0,
            weight: 400,
            italic: 0,
            underline: 0,
            strike_out: 0,
            char_set: 1,
            out_precision: 0,
            clip_precision: 0,
            quality: 0,
            pitch_and_family: 0,
            face_name: [0; 32],
        }
    }
}

#[repr(C)]
struct ChooseFontW {
    size: u32,
    owner: Hwnd,
    hdc: isize,
    logfont: *mut LogFontW,
    point_size: i32,
    flags: u32,
    rgb_colors: u32,
    custom_data: isize,
    hook: isize,
    template_name: *const u16,
    instance: isize,
    style: *mut u16,
    font_type: u16,
    _pad: u16,
    size_min: i32,
    size_max: i32,
}

static mut CUSTOM_COLORS: [u32; 16] = [0; 16];

#[repr(C)]
#[derive(Default)]
struct IconInfo {
    f_icon: i32,
    x_hotspot: u32,
    y_hotspot: u32,
    mask: isize,
    color: isize,
}

#[repr(C)]
#[derive(Default)]
struct BitmapHdr {
    typ: i32,
    width: i32,
    height: i32,
    width_bytes: i32,
    planes: u16,
    bits_pixel: u16,
    bits: *mut c_void,
}

/// このプロセスが管理者権限で動いているか (TokenElevation)
fn is_elevated() -> bool {
    unsafe {
        let mut token: isize = 0;
        // TOKEN_QUERY = 0x0008, TokenElevation = 20
        if OpenProcessToken(GetCurrentProcess(), 0x0008, &mut token) == 0 {
            return false;
        }
        let mut elev: u32 = 0;
        let mut ret: u32 = 0;
        let ok = GetTokenInformation(
            token,
            20,
            &mut elev as *mut u32 as *mut c_void,
            4,
            &mut ret,
        );
        CloseHandle(token);
        ok != 0 && elev != 0
    }
}

/// アイコンの右下に UAC シールドを重ねた複製を作る (管理者で起動中用)
fn add_shield_badge(icon: isize) -> isize {
    if icon == 0 {
        return icon;
    }
    unsafe {
        let mut ii = IconInfo::default();
        if GetIconInfo(icon, &mut ii) == 0 {
            return icon;
        }
        let mut bm = BitmapHdr::default();
        GetObjectW(ii.color, std::mem::size_of::<BitmapHdr>() as i32, &mut bm as *mut BitmapHdr as *mut c_void);
        let (w, h) = (bm.width, bm.height);
        let dc = CreateCompatibleDC(0);
        let old = SelectObject(dc, ii.color);
        let shield = LoadIconW(0, 32518); // IDI_SHIELD
        let sz = (w / 2).max(8);
        // DI_NORMAL = 0x0003
        DrawIconEx(dc, w - sz, h - sz, shield, sz, sz, 0, 0, 0x0003);
        SelectObject(dc, old);
        DeleteDC(dc);
        let out = CreateIconIndirect(&ii);
        DeleteObject(ii.color);
        DeleteObject(ii.mask);
        if out != 0 {
            out
        } else {
            icon
        }
    }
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
    fn CoTaskMemFree(ptr: *mut c_void);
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

/// キーボードボタン (画面右下)。オーバーレイ内蔵。
fn kb_rect() -> Rect {
    btn_rect()
}

/// MCP ボタン (キーボードボタンの左隣)。押すとブリッジを起動するだけ。
/// 範囲の選択や窓の制御はブリッジ側の窓で行う (TC 側は最小限)
fn mcp_rect() -> Rect {
    let st = state();
    if st.mcp_fx >= 0.0 {
        let wa = work_area();
        let (waw, wah) = (wa.right - wa.left, wa.bottom - wa.top);
        let mut left = wa.left + (st.mcp_fx * waw as f32).round() as i32;
        let mut top = wa.top + (st.mcp_fy * wah as f32).round() as i32;
        left = left.clamp(wa.left, (wa.right - BTN_SIZE).max(wa.left));
        top = top.clamp(wa.top, (wa.bottom - BTN_SIZE).max(wa.top));
        return Rect { left, top, right: left + BTN_SIZE, bottom: top + BTN_SIZE };
    }
    let kr = kb_rect();
    let wa = work_area();
    let mut left = kr.left - BTN_SIZE - 8;
    if left < wa.left {
        left = wa.left;
    }
    Rect {
        left,
        top: kr.top,
        right: left + BTN_SIZE,
        bottom: kr.top + BTN_SIZE,
    }
}

/// TouchCursorMCP.exe を同じフォルダから起動する。
/// 子プロセスを保持し、生きている間を「MCP中」とする (ファイルは使わない)
fn launch_mcp(hwnd: Hwnd) {
    if state().mcp_active {
        return;
    }
    let path = settings_path().with_file_name("TouchCursorMCP.exe");
    if !path.exists() {
        unsafe {
            MessageBoxW(
                0,
                wide("TouchCursorMCP.exe が同じフォルダにありません。\nブリッジの exe を TouchCursor と同じ場所に置いてください。").as_ptr(),
                wide("TouchCursor").as_ptr(),
                0x40, // MB_ICONINFORMATION
            );
        }
        return;
    }
    match std::process::Command::new(&path).spawn() {
        Ok(child) => {
            state().mcp_child = Some(child);
            enter_mcp(hwnd);
        }
        Err(_) => unsafe {
            MessageBoxW(
                0,
                wide("TouchCursorMCP.exe を起動できませんでした。").as_ptr(),
                wide("TouchCursor").as_ptr(),
                0x40,
            );
        },
    }
}

/// MCP中 に入る (パッドを退かせ、トレイに状態を出す)
fn enter_mcp(hwnd: Hwnd) {
    let st = state();
    if st.mcp_active {
        return;
    }
    st.mcp_active = true;
    st.mcp_prev_pad = st.mode == Mode::Pad;
    if st.mode == Mode::Pad {
        set_mode(hwnd, Mode::Hidden);
    }
    let mut d = tray_data(hwnd);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut d) };
}

/// MCP中 を終える (パッドを元に戻す)
fn exit_mcp(hwnd: Hwnd) {
    let st = state();
    if !st.mcp_active {
        return;
    }
    st.mcp_active = false;
    let mut d = tray_data(hwnd);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut d) };
    if st.mcp_prev_pad {
        st.mcp_prev_pad = false;
        set_mode(hwnd, Mode::Pad);
    }
}

/// ブリッジを止める (手元の人が常に勝つ)
fn stop_mcp(hwnd: Hwnd) {
    if let Some(mut child) = state().mcp_child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    exit_mcp(hwnd);
}

/// ブリッジを再起動する (設定画面の「MCP を再起動」用)。
/// 動いていれば通常の停止経路で落としてから、通常の起動経路で
/// 上げ直す。止まっていれば起動だけする。落とすのは自分が起動
/// した子プロセスだけ (stop_mcp が保持分しか触らない)。
/// ブリッジ側の「前回の範囲で共有を開始する」が入っていれば、
/// 再起動だけで共有まで戻るのが狙い
fn restart_mcp(main: Hwnd, settings_hwnd: Hwnd) {
    let was_active = state().mcp_active;
    stop_mcp(main);
    launch_mcp(main);
    if state().mcp_active {
        let text = if was_active {
            "状態：再起動しました"
        } else {
            "状態：起動しました"
        };
        unsafe {
            let h = GetDlgItem(settings_hwnd, IDC_MCP_STATUS as i32);
            if h != 0 {
                SetWindowTextW(h, wide(text).as_ptr());
            }
        }
    }
}

/// タイマから子プロセスの終了を見張る
fn watch_mcp(hwnd: Hwnd) {
    let st = state();
    if !st.mcp_active {
        return;
    }
    let done = match st.mcp_child.as_mut() {
        Some(child) => matches!(child.try_wait(), Ok(Some(_)) | Err(_)),
        None => true,
    };
    if done {
        st.mcp_child = None;
        exit_mcp(hwnd);
    }
}

// ---------- トレイアイコン ----------
fn tray_data(hwnd: Hwnd) -> NotifyIconDataW {
    let mut tip = [0u16; 128];
    let label = if state().mcp_active {
        "TouchCursor（MCP中）"
    } else if is_elevated() {
        "TouchCursor（管理者）"
    } else {
        "TouchCursor"
    };
    for (i, c) in label.encode_utf16().enumerate() {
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
        // 先頭に現行バージョンを表示する (押せない項目)。
        // パッドの表示/非表示はメニューから外した (ホットキーと
        // トレイアイコンの左クリックで足りるため)
        let ver_label = wide(&format!("TouchCursor v{}", env!("CARGO_PKG_VERSION")));
        AppendMenuW(menu, 0x0003, 0, ver_label.as_ptr()); // MF_DISABLED | MF_GRAYED
        AppendMenuW(menu, 0x0800, 0, std::ptr::null()); // セパレータ
        if state().mcp_active {
            AppendMenuW(menu, 0, MENU_MCP_STOP, wide("MCPを終了").as_ptr());
            AppendMenuW(menu, 0x0800, 0, std::ptr::null());
        } else {
            AppendMenuW(menu, 0, MENU_MCP_START, wide("MCPを開始").as_ptr());
            AppendMenuW(menu, 0x0800, 0, std::ptr::null());
        }
        AppendMenuW(menu, 0, MENU_CALIB, wide("キャリブレーション").as_ptr());
        AppendMenuW(menu, 0, MENU_SETTINGS, wide("設定").as_ptr());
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
            MENU_MCP_START => launch_mcp(hwnd),
            MENU_MCP_STOP => stop_mcp(hwnd),
            MENU_CALIB => open_calibration(hwnd),
            MENU_SETTINGS => open_settings(hwnd),
            MENU_UPDATE => check_update(hwnd),
            MENU_QUIT => {
                DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

// ---------- TouchCursorMCP 連携 ----------
// 起動・監視・停止は launch_mcp / watch_mcp / stop_mcp (MCP ボタン近く) を参照

// ---------- モード切替 ----------
fn set_mode(hwnd: Hwnd, mode: Mode) {
    let st = state();
    // MCP中はパッドを出さない (操作権はブリッジ側)
    if mode == Mode::Pad && st.mcp_active {
        return;
    }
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
                apply_hole(st, hwnd, true);
                // 物理タッチパッド等で実カーソルだけが動いても、穴が
                // 追従するよう見張る (タイマ 7)
                SetTimer(hwnd, 7, 50, 0);
            }
            Mode::Hidden => {
                // 移動モードの対象も畳む (残すと次回表示時に移動モードの
                // ままになってしまう)
                st.edit_target = 0;
                KillTimer(hwnd, 7);
                SetWindowRgn(hwnd, 0, 1);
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
    if state().edit_target != 0 {
        move_pointer(hwnd, msg, x, y, now);
        return;
    }
    match msg {
        WM_POINTERDOWN => contact_down(hwnd, pointer_id, x, y, now),
        WM_POINTERUPDATE => contact_move(hwnd, pointer_id, x, y),
        WM_POINTERUP => contact_up(hwnd, pointer_id, now),
        _ => {}
    }
}

/// 移動モード中のポインタ処理: パッド全体が操作面で、対象の要素が
/// カーソルと同じ相対移動 (指の移動量 x 倍率) で動く。タップで決定して
/// 設定画面へ戻る
fn move_pointer(hwnd: Hwnd, msg: u32, x: f32, y: f32, now: u64) {
    let st = state();
    match msg {
        WM_POINTERDOWN => {
            st.move_last_x = x;
            st.move_last_y = y;
            st.move_acc = 0.0;
        }
        WM_POINTERUPDATE => {
            let (dx, dy) = (x - st.move_last_x, y - st.move_last_y);
            st.move_last_x = x;
            st.move_last_y = y;
            st.move_acc += dx.abs() + dy.abs();
            let gain = st.gain;
            if st.edit_target == 1 {
                let wa = work_area();
                st.kb_fx = (st.kb_fx + dx * gain / (wa.right - wa.left) as f32).clamp(0.0, 1.0);
                st.kb_fy = (st.kb_fy + dy * gain / (wa.bottom - wa.top) as f32).clamp(0.0, 1.0);
            } else if st.edit_target == 3 {
                // 未設定 (負) のままなら、今のアンカー位置を実数化してから動かす
                if st.mcp_fx < 0.0 {
                    let mr = mcp_rect();
                    let wa0 = work_area();
                    st.mcp_fx = (mr.left - wa0.left) as f32 / (wa0.right - wa0.left) as f32;
                    st.mcp_fy = (mr.top - wa0.top) as f32 / (wa0.bottom - wa0.top) as f32;
                }
                let wa = work_area();
                st.mcp_fx = (st.mcp_fx + dx * gain / (wa.right - wa.left) as f32).clamp(0.0, 1.0);
                st.mcp_fy = (st.mcp_fy + dy * gain / (wa.bottom - wa.top) as f32).clamp(0.0, 1.0);
            } else {
                // 中央寄せ (fx が負) のままなら、現在位置を実数化してから動かす
                if st.hint_fx < 0.0 {
                    let hb = hint_box();
                    let sr0 = screen_rect();
                    st.hint_fx = (hb.left - sr0.left) as f32 / (sr0.right - sr0.left) as f32;
                    st.hint_fy = (hb.top - sr0.top) as f32 / (sr0.bottom - sr0.top) as f32;
                }
                let sr = screen_rect();
                st.hint_fx = (st.hint_fx + dx * gain / (sr.right - sr.left) as f32).clamp(0.0, 1.0);
                st.hint_fy = (st.hint_fy + dy * gain / (sr.bottom - sr.top) as f32).clamp(0.0, 1.0);
            }
            if now.saturating_sub(st.edit_last_render) >= 16 {
                st.edit_last_render = now;
                render_overlay(hwnd);
            }
        }
        WM_POINTERUP => {
            if st.move_acc < 12.0 {
                // タップ = 決定。保存して設定画面へ戻る
                st.edit_target = 0;
                save_settings();
                render_overlay(hwnd);
                let main = unsafe { SETTINGS_MAIN };
                if main != 0 {
                    open_settings(main);
                }
            } else {
                render_overlay(hwnd);
            }
        }
        _ => {}
    }
}

fn contact_down(hwnd: Hwnd, id: u32, x: f32, y: f32, now: u64) {
    if state().mode == Mode::Pad && state().mcp_show {
        // MCPボタン: ブリッジを起動する (範囲の選択はブリッジ側)
        let mr = mcp_rect();
        if x >= mr.left as f32 && x < mr.right as f32 && y >= mr.top as f32 && y < mr.bottom as f32 {
            launch_mcp(hwnd);
            return;
        }
    }
    if state().mode == Mode::Pad && state().kb_show {
        // キーボードボタン: 仮想キーボードを開く。タッチキーボードは
        // オーバーレイより上に表示されるので、パッドは出したままでよい
        let kr = kb_rect();
        if x >= kr.left as f32 && x < kr.right as f32 && y >= kr.top as f32 && y < kr.bottom as f32 {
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
        // 枠・タイトルバーでも特別扱いはしない (旧「方式A」の即押下は廃止)。
        // デッドゾーンを超えた時点で「狙った点」のまま押下する一般経路で
        // 枠も掴める。即押下は、押下位置がずれる問題への対症療法だった
    }
    st.contacts.insert(id, Contact { x, y, moved: 0.0 });
    // 2本指になったらスクロール操作なので、保留中のクリックは確定させる。
    // 本数の記録を先に済ませ、flush へは st をそのまま渡す (借用を持った
    // まま state() を取り直す呼び出しにしないため)
    let two_fingers = st.contacts.len() == 2;
    if two_fingers {
        st.deadzone = false;
    }
    let n = st.contacts.len();
    if n > st.session_max_contacts {
        st.session_max_contacts = n;
    }
    if two_fingers {
        flush_pending_click(st, hwnd);
    }
}

fn contact_move(hwnd: Hwnd, id: u32, x: f32, y: f32) {
    let st = state();
    let n = st.contacts.len();
    // 接触の更新はここで終え、get_mut の借用を手放してから先へ進む。
    // 以後のヘルパ (apply_hole 等) へは st を引数で渡すので、借用を
    // 持ったまま state() を取り直す呼び出しは無い
    let Some((dx, dy, moved)) = st.contacts.get_mut(&id).map(|c| {
        let dx = x - c.x;
        let dy = y - c.y;
        c.moved += dx.abs() + dy.abs();
        let moved = c.moved;
        c.x = x;
        c.y = y;
        (dx, dy, moved)
    }) else {
        return;
    };
    if touch_cursor::logic::exceeds_deadzone(moved, st.tap_max_move) {
        st.session_moved = true;
    }
    if st.mode == Mode::Pad && !st.session_consumed {
        if n == 1 {
            // デッドゾーン: キャリブレーションで決めた閾値までは
            // タッチ中のブレを無視してカーソルを動かさない。超えたら
            // 「狙った点」のまま (2回目なら押下してドラッグ開始)。
            // 溜めた移動は捨てる (先に動かしてから掴むと狙いがズレる)
            if st.deadzone {
                if touch_cursor::logic::exceeds_deadzone(moved, st.tap_max_move) {
                    st.deadzone = false;
                    if !st.dragging && st.drag_armed {
                        st.dragging = true;
                        clear_pending(st, hwnd); // ドラッグ確定: 保留中のクリックは捨てる
                        mouse_left(st, hwnd, true);
                    }
                }
            } else {
                // 位置は自前で小数部まで積算し、SendInput の絶対座標で注入する。
                // - 相対 SendInput はポインタ加速+丸めで感触が崩れた
                // - SetCursorPos はタッチ中にカーソルが隠れて見えなかった
                // 絶対座標ならマウス入力扱いでカーソルが表示され続け、加速もない。
                let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
                if sw <= 1 || sh <= 1 {
                    return; // 画面サイズが取れない異常時は座標計算をしない
                }
                st.cursor_x = (st.cursor_x + dx * st.gain).clamp(0.0, (sw - 1) as f32);
                st.cursor_y = (st.cursor_y + dy * st.gain).clamp(0.0, (sh - 1) as f32);
                let nx = (st.cursor_x * 65535.0 / (sw - 1) as f32).round() as i32;
                let ny = (st.cursor_y * 65535.0 / (sh - 1) as f32).round() as i32;
                send_mouse(nx, ny, 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE);
                apply_hole(st, hwnd, false); // 穴をカーソルに追随させる (ホバー/ホイール用)
                // ドラッグ開始は (a) ダブルタップの2回目を保持して動かす方式のみ
                // ((b)「止めてから動く」は v0.7.4 で廃止。右クリックとの競合と
                // 枠掴みのクセの原因だったため)
                if !st.dragging && touch_cursor::logic::exceeds_deadzone(moved, st.tap_max_move) && st.drag_armed {
                    st.dragging = true;
                    clear_pending(st, hwnd); // ドラッグ確定: 保留中のクリックは捨てる
                    mouse_left(st, hwnd, true);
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

/// 自前で管理している座標へ実カーソルを置き直す (絶対座標 SendInput)
fn reassert_cursor() {
    let st = state();
    let (sw, sh) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) };
    if sw <= 1 || sh <= 1 {
        return; // 画面サイズが取れない異常時は座標計算をしない
    }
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
        mouse_left(st, hwnd, false);
        return;
    }
    if st.session_consumed {
        return;
    }
    let held = now.saturating_sub(st.session_start);
    if st.mode == Mode::Pad
        && touch_cursor::logic::is_tap(held, st.session_moved, st.session_max_contacts)
    {
        if st.drag_armed {
            // 2回目もタップだった = ダブルクリックとして2回まとめて送る
            // (1回目を保留していたので、ここで初めて両方届く)
            clear_pending(st, hwnd);
            click(st, hwnd, false);
            click(st, hwnd, false);
        } else {
            // クリックは即送らず保留し、ダブルタップ (ドラッグ/ダブル
            // クリック) か単独クリックかを仲裁する (タッチパッドと同じ方式)。
            // 即送りすると2回目の押下がダブルクリックに化けるため
            st.pending_click = true;
            st.pending_deadline = now + st.arb_window;
            unsafe { SetTimer(hwnd, 2, 40, 0) };
        }
    } else if st.pending_click {
        // 2回目を長く押して離した等、タップにもドラッグにもならなかった
        // 場合は、保留中の1回目を単独クリックとして確定させる
        flush_pending_click(st, hwnd);
    }
}

// ---------- クリック仲裁 ----------
fn clear_pending(st: &mut State, hwnd: Hwnd) {
    st.pending_click = false;
    unsafe { KillTimer(hwnd, 2) };
}

fn flush_pending_click(st: &mut State, hwnd: Hwnd) {
    if st.pending_click {
        clear_pending(st, hwnd);
        click(st, hwnd, false);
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
        flush_pending_click(st, hwnd);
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
        if now.saturating_sub(st.session_start) >= st.longpress_ms {
            let c = st.contacts.values().next().unwrap();
            if !touch_cursor::logic::exceeds_deadzone(c.moved, st.tap_max_move) {
                st.session_consumed = true;
                click(st, hwnd, true);
            }
        }
    }
}

// ---------- 描画 (ピクセル単位α) ----------
// 背景はほぼ透明、ヒントとキーボードボタンだけ不透明に描く。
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

        // ヒント (位置・文言・色は設定で変更できる)
        if state().hint_show {
            SetBkMode(mem_dc, TRANSPARENT_BK);
            SetTextColor(mem_dc, swap_rb(state().hint_color));
            let fh = hint_font_height();
            let font = make_hint_font(fh, if state().hint_font_bold { 700 } else { 400 });
            let old_font = SelectObject(mem_dc, font);
            let text = wide(&state().hint_text);
            let mut trc = hint_box();
            DrawTextW(mem_dc, text.as_ptr(), (text.len() - 1) as i32, &mut trc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(mem_dc, old_font);
            DeleteObject(font);
        }

        // キーボードボタン: 濃いグレー地にキーの絵
        let kr = kb_rect();
        if state().kb_show {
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
        }

        // MCPボタン: 濃いグレー地に "MCP" の文字
        if state().mcp_show {
            let mr = mcp_rect();
            let mgray = CreateSolidBrush(0x00404040);
            FillRect(mem_dc, &mr, mgray);
            DeleteObject(mgray);
            SetBkMode(mem_dc, TRANSPARENT_BK);
            SetTextColor(mem_dc, 0x00FFFFFF);
            let mfont = CreateFontW(-(BTN_SIZE / 3), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3, 0, wide("Yu Gothic UI").as_ptr());
            let old_mfont = SelectObject(mem_dc, mfont);
            let mtext = wide("MCP");
            let mut mrc = mr;
            DrawTextW(mem_dc, mtext.as_ptr(), (mtext.len() - 1) as i32, &mut mrc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(mem_dc, old_mfont);
            DeleteObject(mfont);
        }

        // 移動モード中は、対象の要素に枠を付けて案内を出す
        if state().edit_target != 0 {
            let brush = CreateSolidBrush(swap_rb(state().hint_color));
            if state().edit_target == 1 {
                FrameRect(mem_dc, &kr, brush);
            } else if state().edit_target == 3 {
                let mr = mcp_rect();
                FrameRect(mem_dc, &mr, brush);
            } else {
                let hb = hint_box();
                FrameRect(mem_dc, &hb, brush);
            }
            DeleteObject(brush);
            // 案内は薄い文字だと背景に埋もれるので、不透明な帯+白太字で出す
            let gtext = if state().edit_target == 1 {
                "仮想キーボード呼び出しパッドを移動中: スワイプで移動、タップで決定"
            } else if state().edit_target == 3 {
                "MCPボタンを移動中: スワイプで移動、タップで決定"
            } else {
                "ヘルプを移動中: スワイプで移動、タップで決定"
            };
            let fh = (hint_font_height() as f32 * 1.4).round() as i32;
            let bw = measure_hint_text(gtext, fh, 600) + fh * 2;
            let bh = fh * 2;
            let wa = work_area();
            let bx = wa.left + (wa.right - wa.left - bw) / 2;
            let by = wa.top + fh / 2;
            let plate = CreateSolidBrush(0x00202020);
            let prc = Rect { left: bx, top: by, right: bx + bw, bottom: by + bh };
            FillRect(mem_dc, &prc, plate);
            DeleteObject(plate);
            SetBkMode(mem_dc, TRANSPARENT_BK);
            SetTextColor(mem_dc, 0x00FF_FFFF);
            let font = make_hint_font(fh, 600);
            let old_font = SelectObject(mem_dc, font);
            let text = wide(gtext);
            let mut trc = prc;
            DrawTextW(mem_dc, text.as_ptr(), (text.len() - 1) as i32, &mut trc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(mem_dc, old_font);
            DeleteObject(font);
        }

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
        MessageBoxW(hwnd, wide(text).as_ptr(), wide("TouchCursor").as_ptr(), typ | MB_ICONINFORMATION)
    }
}

fn parse_version(s: &str) -> (u32, u32, u32) {
    touch_cursor::logic::parse_version(s)
}

fn curl_err(prefix: &str, out: &std::process::Output) -> String {
    let e = String::from_utf8_lossy(&out.stderr);
    let e = e.trim();
    if e.is_empty() {
        format!("{} (curl 終了コード: {:?})", prefix, out.status.code())
    } else {
        // バイト単位で切るとマルチバイト文字の途中でパニックするため文字数で切る
        let head: String = e.chars().take(200).collect();
        format!("{}\n{}", prefix, head)
    }
}

/// MCP ブリッジの状態表示 (exe があるかどうかだけを見る)
fn refresh_mcp_status(settings_hwnd: Hwnd) {
    let text = if !settings_path().with_file_name("TouchCursorMCP.exe").exists() {
        "状態：未インストール".to_string()
    } else if state().mcp_version.is_empty() {
        "状態：インストール済み".to_string()
    } else {
        format!("状態：インストール済み ({})", state().mcp_version)
    };
    unsafe {
        let h = GetDlgItem(settings_hwnd, IDC_MCP_STATUS as i32);
        if h != 0 {
            SetWindowTextW(h, wide(&text).as_ptr());
        }
    }
}

/// TouchCursorMCP の最新版を取得して自分のフォルダに配置する。
/// 取得方法は自前アップデートと同じ (curl + tar、GitHub API は使わない)
fn install_mcp(hwnd: Hwnd) {
    let out = std::process::Command::new("curl.exe")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "60",
            "-o",
            "NUL",
            "-w",
            "%{url_effective}",
            "https://github.com/agent-myu/TouchCursorMCP/releases/latest",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let final_url = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => {
            msgbox(hwnd, &curl_err("MCP の情報を取得できませんでした", &o), MB_OK);
            return;
        }
        Err(e) => {
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    };
    let tag = match final_url.rsplit("/tag/").next() {
        Some(t) if t.starts_with('v') => t.to_string(),
        _ => {
            msgbox(hwnd, "最新版のタグを読み取れませんでした", MB_OK);
            return;
        }
    };
    // 記録済みの版と比較する (自前アップデートと同じ流儀)
    let installed = if settings_path().with_file_name("TouchCursorMCP.exe").exists() {
        state().mcp_version.clone()
    } else {
        String::new()
    };
    if !installed.is_empty() {
        if parse_version(&tag) <= parse_version(&installed) {
            msgbox(hwnd, &format!("TouchCursorMCP は最新版です ({})", installed), MB_OK);
            return;
        }
        if msgbox(
            hwnd,
            &format!("新しいバージョン {} があります（現在 {}）。更新しますか？", tag, installed),
            MB_OKCANCEL,
        ) != IDOK
        {
            return;
        }
    }
    let url = format!(
        "https://github.com/agent-myu/TouchCursorMCP/releases/download/{}/TouchCursorMCP.zip",
        tag
    );
    let dir = std::env::temp_dir().join("TouchCursorMCP-install");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let zip = dir.join("TouchCursorMCP.zip");
    let dl = std::process::Command::new("curl.exe")
        .args(["-fsSL", "--connect-timeout", "10", "--max-time", "60", "-o", zip.to_str().unwrap_or(""), &url])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match dl {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            msgbox(hwnd, &curl_err("ダウンロードに失敗しました", &o), MB_OK);
            return;
        }
        Err(e) => {
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    }
    let ex = std::process::Command::new("tar.exe")
        .args(["-xf", zip.to_str().unwrap_or(""), "-C", dir.to_str().unwrap_or("")])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if !matches!(ex, Ok(s) if s.success()) {
        msgbox(hwnd, "展開に失敗しました", MB_OK);
        return;
    }
    // 実行中でも差し替えられるよう、既存の exe はリネームで退ける
    let mut placed = 0;
    for name in ["TouchCursorMCP.exe", "mcp-call.exe"] {
        let srcf = dir.join(name);
        if !srcf.exists() {
            continue;
        }
        let dst = settings_path().with_file_name(name);
        if dst.exists() {
            let old = dst.with_extension("old");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&dst, &old);
        }
        if std::fs::copy(&srcf, &dst).is_err() {
            msgbox(hwnd, "exe の配置に失敗しました", MB_OK);
            return;
        }
        placed += 1;
    }
    if placed == 0 {
        msgbox(hwnd, "zip の中に exe が見つかりませんでした", MB_OK);
        return;
    }
    state().mcp_version = tag.clone();
    save_settings();
    msgbox(
        hwnd,
        &format!(
            "TouchCursorMCP {} をインストールしました。\nパッドの MCP ボタンから起動できます。",
            tag
        ),
        MB_OK,
    );
}

fn check_update(hwnd: Hwnd) {
    tray_modify_icon(hwnd, state().icon_upd); // 確認中は青アイコン
    let current = env!("CARGO_PKG_VERSION");
    // GitHub API は使わない (レート制限回避)。
    // releases/latest のリダイレクト先 URL 末尾が最新タグ。
    let out = std::process::Command::new("curl.exe")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "60",
            "-o",
            "NUL",
            "-w",
            "%{url_effective}",
            "https://github.com/agent-myu/TouchCursor/releases/latest",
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
        "https://github.com/agent-myu/TouchCursor/releases/download/{}/TouchCursor.zip",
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
    let dir = std::env::temp_dir().join("TouchCursor-update");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let zip = dir.join("TouchCursor.zip");
    let dl = std::process::Command::new("curl.exe")
        .args(["-fsSL", "--connect-timeout", "10", "--max-time", "60", "-o", zip.to_str().unwrap_or(""), &url])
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
    let new_exe = dir.join("TouchCursor.exe");
    let cur_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => {
            refresh_tray_icon(hwnd);
            return;
        }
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
    // PostQuitMessage を直接呼ばず DestroyWindow 経由で終える
    // (WM_DESTROY 側のトレイアイコン削除とホットキー解除を通すため)
    unsafe { DestroyWindow(hwnd) };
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
            } else if w == 7 {
                on_hole_timer(hwnd);
            } else if w == 9 {
                watch_mcp(hwnd);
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

// ---------- 設定ウィンドウ用の追加 FFI (タブ / テーマ / DWM) ----------
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_NOTIFY: u32 = 0x004E;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORBTN: u32 = 0x0135;
const TCM_INSERTITEMW: u32 = 0x133E;
const TCM_GETCURSEL: u32 = 0x130B;
const TCIF_TEXT: u32 = 0x0001;
const TCN_SELCHANGE: i32 = -551;
const ICC_TAB_CLASSES: u32 = 0x0000_0008;
const SPI_GETWORKAREA: u32 = 0x0030;
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const COLOR_WINDOW: i32 = 5;
const COLOR_WINDOWTEXT: i32 = 8;
const KEY_READ: u32 = 0x0002_0019;

#[repr(C)]
struct TcItemW {
    mask: u32,
    state: u32,
    state_mask: u32,
    text: *mut u16,
    cch_text_max: i32,
    image: i32,
    lparam: isize,
}

#[repr(C)]
struct NmHdr {
    hwnd_from: Hwnd,
    id_from: usize,
    code: u32,
}

#[repr(C)]
struct InitCommonControlsExArg {
    size: u32,
    icc: u32,
}

#[link(name = "comctl32")]
extern "system" {
    fn InitCommonControlsEx(arg: *const InitCommonControlsExArg) -> i32;
}

#[link(name = "uxtheme")]
extern "system" {
    fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id: *const u16) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegQueryValueExW(key: isize, name: *const u16, res: *mut u32, typ: *mut u32, data: *mut u8, len: *mut u32) -> i32;
}

/// Windows のアプリテーマがダークかどうか
/// (HKCU\...\Themes\Personalize の AppsUseLightTheme、0 = ダーク)。
/// 読めなければライト扱い
fn system_dark_mode() -> bool {
    unsafe {
        let mut key: isize = 0;
        let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return false;
        }
        let name = wide("AppsUseLightTheme");
        let mut typ: u32 = 0;
        let mut data: u32 = 1;
        let mut len: u32 = 4;
        let rc = RegQueryValueExW(key, name.as_ptr(), std::ptr::null_mut(), &mut typ, &mut data as *mut u32 as *mut u8, &mut len);
        RegCloseKey(key);
        rc == 0 && data == 0
    }
}

/// テーマ色 (COLORREF)。背景はラベル・窓地・入力欄で共用する単一色にし、
/// コントロール種別ごとの色帯が出ないようにするのが要
fn theme_colors(dark: bool) -> (u32, u32) {
    if dark {
        (0x0020_2020, 0x00FF_FFFF) // 背景 #202020 / 文字 白
    } else {
        unsafe { (GetSysColor(COLOR_WINDOW), GetSysColor(COLOR_WINDOWTEXT)) }
    }
}

/// タイトルバーを OS テーマに合わせる (古い Windows では失敗するが無視)
fn set_dark_titlebar(hwnd: Hwnd, dark: bool) {
    let v: i32 = if dark { 1 } else { 0 };
    unsafe {
        DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &v as *const i32 as *const c_void, 4);
    }
}

// ---------- 設定ウィンドウ ----------
// 起動まわりの設定だけを扱う小さなウィンドウ (通常のコントロールで作る。
// パッドは止めない: パッド経由のクリックでそのまま操作できる)
const IDC_AUTOSTART: usize = 2001;
const IDC_SCOPE_USER: usize = 2002;
const IDC_SCOPE_ADMIN: usize = 2003;
const IDC_STARTPAD: usize = 2004;
const IDC_SAVE: usize = 2005;
const IDC_TASKBAR_SETTINGS: usize = 2007;
const IDC_CALIB_SAVE: usize = 3001;
const IDC_CLOSE_BTN: usize = 2009;
const IDC_SHORTCUT_CHK: usize = 2011;
const IDC_MOVE_KB: usize = 2012;
const IDC_MOVE_HINT: usize = 2018;
const IDC_FONT_BTN: usize = 2019;
const IDC_MCP_INSTALL: usize = 2020;
const IDC_MCP_STATUS: usize = 2021;
const IDC_MCP_RESTART: usize = 2024;
const IDC_MCP_AUTOSTART: usize = 2025;
const IDC_UPDATE_CHECK: usize = 2026;
const IDC_MOVE_MCP: usize = 2022;
const IDC_MCP_SHOW: usize = 2023;
const IDC_SETTINGS_TAB: usize = 2030;
const IDC_KB_SHOW: usize = 2013;
const IDC_HINT_SHOW: usize = 2014;
const IDC_HINT_TEXT: usize = 2015;
const IDC_COLOR_BTN: usize = 2016;
const IDC_COLOR_SWATCH: usize = 2017;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_COMMAND: u32 = 0x0111;
const WM_SETFONT: u32 = 0x0030;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_GROUP: u32 = 0x0002_0000;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;

static mut SETTINGS_HWND: Hwnd = 0;

struct SettingsUi {
    tab: Hwnd,
    basic: Vec<Hwnd>,
    pad: Vec<Hwnd>,
    mcp: Vec<Hwnd>,
    btn_save: Hwnd,
    btn_close: Hwnd,
    dark: bool,
    bg_color: u32,
    text_color: u32,
    bg_brush: isize,
    chk_shortcut: Hwnd,
    chk_kb_show: Hwnd,
    chk_hint_show: Hwnd,
    chk_mcp_show: Hwnd,
    edit_text: Hwnd,
    swatch: Hwnd,
    color_rgb: u32,
    color_brush: isize,
    font_face: String,
    font_pt: u32,
    font_bold: bool,
    font_italic: bool,
    chk_autostart: Hwnd,
    radio_user: Hwnd,
    radio_admin: Hwnd,
    chk_startpad: Hwnd,
    chk_mcp_autostart: Hwnd,
    font: isize,
}
static mut SETTINGS_UI: Option<SettingsUi> = None;
static mut SETTINGS_MAIN: Hwnd = 0;

/// コントロールを作る。font は呼び出し側 (設定/キャリブレーション) が
/// DPI スケールして作ったフォントで、窓ごとに所有する (共有グローバルは
/// 両窓の同時開閉で干渉するため廃止)。0 ならシステム既定を使う
fn make_control(parent: Hwnd, class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32, id: usize, font: isize) -> Hwnd {
    let class_w = wide(class);
    let text_w = wide(text);
    unsafe {
        let c = CreateWindowExW(
            0,
            class_w.as_ptr(),
            text_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            x,
            y,
            w,
            h,
            parent,
            id as isize,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null_mut(),
        );
        // DEFAULT_GUI_FONT は DPI で伸びないので、スケール済みフォントが
        // 用意されていればそちらを使う
        let font = if font != 0 { font } else { GetStockObject(17) };
        SendMessageW(c, WM_SETFONT, font as usize, 1);
        c
    }
}

fn set_check(hwnd: Hwnd, on: bool) {
    unsafe {
        SendMessageW(hwnd, BM_SETCHECK, if on { 1 } else { 0 }, 0);
    }
}

fn get_check(hwnd: Hwnd) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, 0, 0) == 1 }
}

/// 設定ウィンドウ全体へ現在のテーマを適用する (生成直後と OS の
/// テーマ変更時)。背景ブラシ・タイトルバー・各コントロールのテーマを
/// まとめて差し替える
fn settings_apply_theme(hwnd: Hwnd) {
    unsafe {
        let dark = system_dark_mode();
        let (bg, text) = theme_colors(dark);
        set_dark_titlebar(hwnd, dark);
        if let Some(ui) = SETTINGS_UI.as_mut() {
            ui.dark = dark;
            ui.bg_color = bg;
            ui.text_color = text;
            let new_brush = CreateSolidBrush(bg);
            if ui.bg_brush != 0 {
                DeleteObject(ui.bg_brush);
            }
            ui.bg_brush = new_brush;
            let theme_name = if dark { wide("DarkMode_Explorer") } else { wide("") };
            let mut all: Vec<Hwnd> = Vec::new();
            all.push(ui.tab);
            all.extend_from_slice(&ui.basic);
            all.extend_from_slice(&ui.pad);
            all.extend_from_slice(&ui.mcp);
            all.push(ui.btn_save);
            all.push(ui.btn_close);
            for h in all {
                SetWindowTheme(h, theme_name.as_ptr(), std::ptr::null());
                InvalidateRect(h, std::ptr::null(), 1);
            }
        }
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

/// タブの出し分け (idx: 0 = 基本, 1 = パッド, 2 = MCP)。隠れた側の
/// コントロールも値は保持されるので、保存は従来どおり全項目を読む
fn settings_show_tab(idx: usize) {
    if let Some(ui) = unsafe { SETTINGS_UI.as_ref() } {
        for &h in &ui.basic {
            unsafe { ShowWindow(h, if idx == 0 { SW_SHOW } else { SW_HIDE }) };
        }
        for &h in &ui.pad {
            unsafe { ShowWindow(h, if idx == 1 { SW_SHOW } else { SW_HIDE }) };
        }
        for &h in &ui.mcp {
            unsafe { ShowWindow(h, if idx == 2 { SW_SHOW } else { SW_HIDE }) };
        }
    }
}

fn open_settings(main: Hwnd) {
    use touch_cursor::logic::Autostart;
    unsafe {
        if SETTINGS_HWND != 0 {
            SetForegroundWindow(SETTINGS_HWND);
            return;
        }
        let hinst = GetModuleHandleW(std::ptr::null());
        let class_name = wide("TouchCursorSettings");
        let wc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(settings_wndproc),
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
        // 高 DPI では物理ピクセル固定だと小さくて切れるので、DPI 倍率で
        // 窓・部品・フォントを丸ごと拡大する
        let dpi_scale = GetDpiForSystem() as f32 / 96.0;
        let sc = |v: i32| (v as f32 * dpi_scale).round() as i32;
        let (w, h) = (sc(520), sc(414));
        // ワークエリアの中央に出し、端を超える場合は内側へ寄せる
        let mut wa = Rect::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut Rect as *mut c_void, 0);
        let mut x = wa.left + (wa.right - wa.left - w) / 2;
        let mut y = wa.top + (wa.bottom - wa.top - h) / 2;
        if x + w > wa.right {
            x = wa.right - w;
        }
        if x < wa.left {
            x = wa.left;
        }
        if y + h > wa.bottom {
            y = wa.bottom - h;
        }
        if y < wa.top {
            y = wa.top;
        }
        let title = wide("TouchCursor 設定");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU,
            x,
            y,
            w,
            h,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            return;
        }
        SETTINGS_HWND = hwnd;
        SETTINGS_MAIN = main;
        let ui_font = CreateFontW(-sc(12), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
        // タブはツマミの帯だけを本物のタブコントロールにし、中身は窓の
        // 地の上に直接置く (タブのページ色とラベル色がずれて帯になるのを
        // 避け、背景を窓の単一色で統一するため)
        InitCommonControlsEx(&InitCommonControlsExArg { size: std::mem::size_of::<InitCommonControlsExArg>() as u32, icc: ICC_TAB_CLASSES });
        let tab = make_control(hwnd, "SysTabControl32", "", 0, sc(8), sc(8), sc(488), sc(34), IDC_SETTINGS_TAB, ui_font);
        for (i, label) in ["基本", "パッド", "MCP"].iter().enumerate() {
            let text = wide(label);
            let item = TcItemW { mask: TCIF_TEXT, state: 0, state_mask: 0, text: text.as_ptr() as *mut u16, cch_text_max: 0, image: -1, lparam: 0 };
            SendMessageW(tab, TCM_INSERTITEMW, i, &item as *const TcItemW as isize);
        }
        let cy = 48; // タブの帯の下が中身の原点
        let mut basic: Vec<Hwnd> = Vec::new();
        let mut pad: Vec<Hwnd> = Vec::new();
        let mut mcp: Vec<Hwnd> = Vec::new();
        // --- 基本タブ ---
        let chk_shortcut = make_control(hwnd, "BUTTON", "デスクトップにショートカットを作成する", BS_AUTOCHECKBOX, sc(16), sc(cy), sc(460), sc(24), IDC_SHORTCUT_CHK, ui_font);
        basic.push(chk_shortcut);
        let chk_autostart = make_control(hwnd, "BUTTON", "Windows の起動時に自動で立ち上げる", BS_AUTOCHECKBOX, sc(16), sc(cy + 32), sc(460), sc(24), IDC_AUTOSTART, ui_font);
        basic.push(chk_autostart);
        let radio_user = make_control(hwnd, "BUTTON", "ユーザー権限で起動する", BS_AUTORADIOBUTTON | WS_GROUP, sc(36), sc(cy + 62), sc(440), sc(24), IDC_SCOPE_USER, ui_font);
        basic.push(radio_user);
        let radio_admin = make_control(hwnd, "BUTTON", "管理者権限で起動する", BS_AUTORADIOBUTTON, sc(36), sc(cy + 90), sc(440), sc(24), IDC_SCOPE_ADMIN, ui_font);
        basic.push(radio_admin);
        basic.push(make_control(hwnd, "STATIC", "管理者権限はタスクスケジューラへの登録です（登録・解除のときに UAC が出ます）", 0, sc(36), sc(cy + 118), sc(460), sc(18), 0, ui_font));
        let chk_startpad = make_control(hwnd, "BUTTON", "アプリ起動時にパッドを有効にする", BS_AUTOCHECKBOX, sc(16), sc(cy + 148), sc(460), sc(24), IDC_STARTPAD, ui_font);
        basic.push(chk_startpad);
        basic.push(make_control(hwnd, "BUTTON", "Windows のタスクバー設定を開く", 0, sc(16), sc(cy + 178), sc(300), sc(30), IDC_TASKBAR_SETTINGS, ui_font));
        basic.push(make_control(hwnd, "BUTTON", "アップデートを確認", 0, sc(332), sc(cy + 178), sc(168), sc(30), IDC_UPDATE_CHECK, ui_font));
        // --- パッドタブ ---
        let chk_kb_show = make_control(hwnd, "BUTTON", "仮想キーボード呼び出しパッドを表示する", BS_AUTOCHECKBOX, sc(16), sc(cy), sc(484), sc(24), IDC_KB_SHOW, ui_font);
        pad.push(chk_kb_show);
        pad.push(make_control(hwnd, "BUTTON", "表示位置を調整", 0, sc(36), sc(cy + 30), sc(180), sc(28), IDC_MOVE_KB, ui_font));
        let chk_hint_show = make_control(hwnd, "BUTTON", "有効時にヘルプを表示する", BS_AUTOCHECKBOX, sc(16), sc(cy + 70), sc(484), sc(24), IDC_HINT_SHOW, ui_font);
        pad.push(chk_hint_show);
        pad.push(make_control(hwnd, "BUTTON", "表示位置を調整", 0, sc(36), sc(cy + 100), sc(180), sc(28), IDC_MOVE_HINT, ui_font));
        pad.push(make_control(hwnd, "STATIC", "文言", 0, sc(16), sc(cy + 142), sc(44), sc(22), 0, ui_font));
        let edit_text = make_control(hwnd, "EDIT", "", 0x0080_0000 | 0x0000_0080, sc(64), sc(cy + 138), sc(436), sc(26), IDC_HINT_TEXT, ui_font);
        pad.push(edit_text);
        pad.push(make_control(hwnd, "BUTTON", "文字の色", 0, sc(16), sc(cy + 172), sc(110), sc(28), IDC_COLOR_BTN, ui_font));
        let swatch = make_control(hwnd, "STATIC", "", 0, sc(134), sc(cy + 172), sc(36), sc(28), IDC_COLOR_SWATCH, ui_font);
        pad.push(swatch);
        pad.push(make_control(hwnd, "BUTTON", "フォント", 0, sc(196), sc(cy + 172), sc(110), sc(28), IDC_FONT_BTN, ui_font));
        // MCP ボタンはパッドの要素 (キーボードボタン・ヘルプと同列) なので、
        // その設定は MCP タブではなくパッドタブの3番目のグループに置く
        let chk_mcp_show = make_control(hwnd, "BUTTON", "MCP呼び出しパッドを表示する", BS_AUTOCHECKBOX, sc(16), sc(cy + 212), sc(484), sc(24), IDC_MCP_SHOW, ui_font);
        pad.push(chk_mcp_show);
        pad.push(make_control(hwnd, "BUTTON", "表示位置を調整", 0, sc(36), sc(cy + 242), sc(180), sc(28), IDC_MOVE_MCP, ui_font));
        // --- MCPタブ ---
        // ブリッジ連携の設定だけをこのタブに集約する
        mcp.push(make_control(hwnd, "STATIC", "MCP 連携", 0, sc(16), sc(cy), sc(460), sc(18), 0, ui_font));
        mcp.push(make_control(hwnd, "STATIC", "", 0, sc(16), sc(cy + 26), sc(300), sc(26), IDC_MCP_STATUS, ui_font));
        mcp.push(make_control(hwnd, "BUTTON", "インストール / 更新", 0, sc(332), sc(cy + 22), sc(168), sc(30), IDC_MCP_INSTALL, ui_font));
        mcp.push(make_control(hwnd, "STATIC", "ブリッジを起動し直します", 0, sc(16), sc(cy + 64), sc(300), sc(26), 0, ui_font));
        mcp.push(make_control(hwnd, "BUTTON", "MCP を再起動", 0, sc(332), sc(cy + 60), sc(168), sc(30), IDC_MCP_RESTART, ui_font));
        let chk_mcp_autostart = make_control(hwnd, "BUTTON", "起動時に MCP を起動する", BS_AUTOCHECKBOX, sc(16), sc(cy + 100), sc(460), sc(24), IDC_MCP_AUTOSTART, ui_font);
        mcp.push(chk_mcp_autostart);
        // --- タブ外 (下部固定) ---
        let btn_save = make_control(hwnd, "BUTTON", "保存", 0, sc(332), sc(342), sc(80), sc(32), IDC_SAVE, ui_font);
        let btn_close = make_control(hwnd, "BUTTON", "閉じる", 0, sc(420), sc(342), sc(80), sc(32), IDC_CLOSE_BTN, ui_font);
        let st = state();
        set_check(chk_shortcut, shortcut_path().exists());
        set_check(chk_autostart, st.autostart != Autostart::Off);
        set_check(radio_user, st.autostart != Autostart::Admin);
        set_check(radio_admin, st.autostart == Autostart::Admin);
        set_check(chk_startpad, st.start_pad);
        set_check(chk_mcp_autostart, st.mcp_autostart);
        let radios_on = st.autostart != Autostart::Off;
        EnableWindow(radio_user, radios_on as i32);
        EnableWindow(radio_admin, radios_on as i32);
        set_check(chk_kb_show, st.kb_show);
        set_check(chk_hint_show, st.hint_show);
        set_check(chk_mcp_show, st.mcp_show);
        SetWindowTextW(edit_text, wide(&st.hint_text).as_ptr());
        refresh_mcp_status(hwnd);
        let color_brush = CreateSolidBrush(swap_rb(st.hint_color));
        let dark0 = system_dark_mode();
        let (bg0, text0) = theme_colors(dark0);
        SETTINGS_UI = Some(SettingsUi {
            tab,
            basic,
            pad,
            mcp,
            btn_save,
            btn_close,
            dark: dark0,
            bg_color: bg0,
            text_color: text0,
            // 背景ブラシは直後の settings_apply_theme が作るので 0 で始める
            // (ここで作ると即破棄・再作成になるため)
            bg_brush: 0,
            chk_shortcut,
            chk_kb_show,
            chk_hint_show,
            chk_mcp_show,
            edit_text,
            swatch,
            color_rgb: st.hint_color,
            color_brush,
            font_face: st.hint_font_face.clone(),
            font_pt: st.hint_font_pt,
            font_bold: st.hint_font_bold,
            font_italic: st.hint_font_italic,
            chk_autostart,
            radio_user,
            radio_admin,
            chk_startpad,
            chk_mcp_autostart,
            font: ui_font,
        });
        settings_apply_theme(hwnd);
        settings_show_tab(0);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

fn settings_save(hwnd: Hwnd) {
    use touch_cursor::logic::Autostart;
    let ui = unsafe { SETTINGS_UI.as_ref() }.unwrap();
    let target = if !get_check(ui.chk_autostart) {
        Autostart::Off
    } else if get_check(ui.radio_admin) {
        Autostart::Admin
    } else {
        Autostart::User
    };
    let start_pad = get_check(ui.chk_startpad);
    let mcp_autostart = get_check(ui.chk_mcp_autostart);
    let want_shortcut = get_check(ui.chk_shortcut);
    let kb_show = get_check(ui.chk_kb_show);
    let hint_show = get_check(ui.chk_hint_show);
    let mcp_show = get_check(ui.chk_mcp_show);
    let hint_color = ui.color_rgb;
    let (font_face, font_pt, font_bold, font_italic) = (
        ui.font_face.clone(),
        ui.font_pt,
        ui.font_bold,
        ui.font_italic,
    );
    let mut tbuf = [0u16; 128];
    let tlen = unsafe { GetWindowTextW(ui.edit_text, tbuf.as_mut_ptr(), 128) };
    let hint_text = {
        let t = String::from_utf16_lossy(&tbuf[..tlen.max(0) as usize]);
        let t = t.trim().to_string();
        if t.is_empty() {
            touch_cursor::logic::DEFAULT_HINT_TEXT.to_string()
        } else {
            t
        }
    };
    let st = state();
    if !apply_autostart(st.autostart, target) {
        let text = wide("自動起動の登録に失敗しました。UAC がキャンセルされた可能性があります。");
        let cap = wide("TouchCursor 設定");
        unsafe {
            MessageBoxW(hwnd, text.as_ptr(), cap.as_ptr(), 0x0000_0010); // MB_ICONERROR
        }
        return;
    }
    // ショートカットはチェックありで無ければ作るだけ (消すことはしない)
    if want_shortcut && !shortcut_path().exists() {
        create_desktop_shortcut();
    }
    let st = state();
    st.autostart = target;
    st.start_pad = start_pad;
    st.mcp_autostart = mcp_autostart;
    st.shortcut = want_shortcut;
    st.kb_show = kb_show;
    st.hint_show = hint_show;
    st.mcp_show = mcp_show;
    st.hint_text = hint_text;
    st.hint_color = hint_color;
    st.hint_font_face = font_face;
    st.hint_font_pt = font_pt;
    st.hint_font_bold = font_bold;
    st.hint_font_italic = font_italic;
    save_settings();
    // パッド表示中なら見た目へ即反映する
    if state().mode == Mode::Pad && unsafe { SETTINGS_MAIN } != 0 {
        render_overlay(unsafe { SETTINGS_MAIN });
    }
    // 「保存」は適用だけ (閉じるのは「閉じる」ボタンと ×)
}

unsafe extern "system" fn settings_wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    match msg {
        WM_ERASEBKGND => {
            // 窓の地はテーマ背景の単一色で塗る (クラスブラシは持たない作り)
            if let Some(ui) = unsafe { SETTINGS_UI.as_ref() } {
                let mut rc = Rect::default();
                unsafe {
                    GetClientRect(hwnd, &mut rc);
                    FillRect(w as isize, &rc, ui.bg_brush);
                }
                return 1;
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT => {
            if let Some(ui) = unsafe { SETTINGS_UI.as_ref() } {
                if msg == WM_CTLCOLORSTATIC && l == ui.swatch {
                    unsafe { SetBkColor(w as isize, swap_rb(ui.color_rgb)) };
                    return ui.color_brush as Lresult;
                }
                // ラベル類の背景はすべて窓の地と同じ色・ブラシで答え、
                // コントロール種別ごとの色帯が出ないようにする
                unsafe {
                    SetTextColor(w as isize, ui.text_color);
                    SetBkColor(w as isize, ui.bg_color);
                }
                return ui.bg_brush as Lresult;
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        WM_NOTIFY => {
            if l != 0 {
                let hdr = unsafe { &*(l as *const NmHdr) };
                if let Some(ui) = unsafe { SETTINGS_UI.as_ref() } {
                    if hdr.hwnd_from == ui.tab && hdr.code as i32 == TCN_SELCHANGE {
                        let sel = unsafe { SendMessageW(ui.tab, TCM_GETCURSEL, 0, 0) };
                        settings_show_tab(sel as usize);
                        return 0;
                    }
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        WM_SETTINGCHANGE => {
            // OS のテーマ変更に再起動なしで追随する
            if l != 0 {
                let mut s = Vec::new();
                let mut p = l as *const u16;
                unsafe {
                    while *p != 0 && s.len() < 64 {
                        s.push(*p);
                        p = p.add(1);
                    }
                }
                if String::from_utf16_lossy(&s) == "ImmersiveColorSet" {
                    settings_apply_theme(hwnd);
                    return 0;
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        WM_COMMAND => {
            let id = w & 0xFFFF;
            let code = (w >> 16) & 0xFFFF;
            // この窓のコマンドはボタン/チェックの押下通知 (BN_CLICKED = 0)
            // だけが対象。通知コード違いの同 ID 通知では分岐しない
            if code != 0 {
                return 0;
            }
            if id == IDC_CLOSE_BTN {
                unsafe { DestroyWindow(hwnd) };
                return 0;
            }
            if id == IDC_COLOR_BTN {
                if let Some(ui) = unsafe { SETTINGS_UI.as_mut() } {
                    let mut cc = ChooseColorW {
                        size: std::mem::size_of::<ChooseColorW>() as u32,
                        owner: hwnd,
                        instance: 0,
                        rgb_result: swap_rb(ui.color_rgb),
                        custom_colors: unsafe { CUSTOM_COLORS.as_mut_ptr() },
                        flags: 0x0000_0001 | 0x0000_0002, // CC_RGBINIT | CC_FULLOPEN
                        custom_data: 0,
                        hook: 0,
                        template_name: std::ptr::null(),
                    };
                    if unsafe { ChooseColorW(&mut cc) } != 0 {
                        ui.color_rgb = swap_rb(cc.rgb_result);
                        unsafe {
                            if ui.color_brush != 0 {
                                DeleteObject(ui.color_brush);
                            }
                            ui.color_brush = CreateSolidBrush(cc.rgb_result);
                            InvalidateRect(ui.swatch, std::ptr::null(), 1);
                        }
                    }
                }
                return 0;
            }
            if id == IDC_FONT_BTN {
                if let Some(ui) = unsafe { SETTINGS_UI.as_mut() } {
                    let mut lf = LogFontW::default();
                    let dpi = unsafe { GetDpiForSystem() } as i32;
                    lf.height = -((ui.font_pt as i32 * dpi + 36) / 72);
                    lf.weight = if ui.font_bold { 700 } else { 400 };
                    lf.italic = if ui.font_italic { 1 } else { 0 };
                    for (i, u) in ui.font_face.encode_utf16().take(31).enumerate() {
                        lf.face_name[i] = u;
                    }
                    let mut cf = ChooseFontW {
                        size: std::mem::size_of::<ChooseFontW>() as u32,
                        owner: hwnd,
                        hdc: 0,
                        logfont: &mut lf,
                        point_size: 0,
                        flags: 0x0000_0001 | 0x0000_0040, // CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT
                        rgb_colors: 0,
                        custom_data: 0,
                        hook: 0,
                        template_name: std::ptr::null(),
                        instance: 0,
                        style: std::ptr::null_mut(),
                        font_type: 0,
                        _pad: 0,
                        size_min: 0,
                        size_max: 0,
                    };
                    if unsafe { ChooseFontW(&mut cf) } != 0 {
                        let end = lf.face_name.iter().position(|&c| c == 0).unwrap_or(32);
                        let face = String::from_utf16_lossy(&lf.face_name[..end]);
                        if !face.is_empty() {
                            ui.font_face = face;
                        }
                        if cf.point_size > 0 {
                            ui.font_pt = (((cf.point_size + 5) / 10) as u32).clamp(6, 72);
                        }
                        ui.font_bold = lf.weight >= 600;
                        ui.font_italic = lf.italic != 0;
                    }
                }
                return 0;
            }
            if id == IDC_MOVE_KB || id == IDC_MOVE_HINT || id == IDC_MOVE_MCP {
                // MCP中はパッドを出せないので位置調整は開始しない
                // (edit_target だけが立って、MCP 終了後に意図せず移動
                // モードへ入る事故を防ぐ)
                if state().mcp_active {
                    return 0;
                }
                // 編集中の項目を反映してから、対象の移動モードへ。
                // 非表示の要素は移動と同時に表示をオンにする
                settings_save(hwnd);
                let main = unsafe { SETTINGS_MAIN };
                if id == IDC_MOVE_KB {
                    state().kb_show = true;
                    state().edit_target = 1;
                } else if id == IDC_MOVE_MCP {
                    state().mcp_show = true;
                    state().edit_target = 3;
                } else {
                    state().hint_show = true;
                    state().edit_target = 2;
                }
                unsafe { DestroyWindow(hwnd) };
                if main != 0 {
                    if state().mode != Mode::Pad {
                        set_mode(main, Mode::Pad);
                    } else {
                        render_overlay(main);
                    }
                }
                return 0;
            }
            if id == IDC_MCP_INSTALL {
                install_mcp(hwnd);
                refresh_mcp_status(hwnd);
            }
            if id == IDC_MCP_RESTART {
                let main = unsafe { SETTINGS_MAIN };
                if main != 0 {
                    restart_mcp(main, hwnd);
                }
            }
            if id == IDC_UPDATE_CHECK {
                // トレイの「アップデートを確認」と同じ自前更新の流れ。
                // check_update はトレイアイコンの付け替えと終了まで
                // 本体窓を前提にするので、渡すのは設定窓でなく本体窓
                let main = unsafe { SETTINGS_MAIN };
                if main != 0 {
                    check_update(main);
                }
            }
            if id == IDC_TASKBAR_SETTINGS {
                // Windows 設定の「個人用設定 → タスク バー」を直接開く
                let uri = wide("ms-settings:taskbar");
                let op = wide("open");
                ShellExecuteW(hwnd, op.as_ptr(), uri.as_ptr(), std::ptr::null(), std::ptr::null(), 5);
                return 0;
            }
            if id == IDC_SAVE {
                settings_save(hwnd);
            } else if id == IDC_AUTOSTART {
                if let Some(ui) = unsafe { SETTINGS_UI.as_ref() } {
                    let on = get_check(ui.chk_autostart);
                    unsafe {
                        EnableWindow(ui.radio_user, on as i32);
                        EnableWindow(ui.radio_admin, on as i32);
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                SETTINGS_HWND = 0;
                if let Some(ui) = SETTINGS_UI.take() {
                    if ui.font != 0 {
                        DeleteObject(ui.font);
                    }
                    if ui.color_brush != 0 {
                        DeleteObject(ui.color_brush);
                    }
                    if ui.bg_brush != 0 {
                        DeleteObject(ui.bg_brush);
                    }
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

// ---------- キャリブレーション ----------
// 実際にタップ/ダブルタップ/長押し/ドラッグをやってもらい、指の実測で
// 仲裁ウィンドウ・長押し時間・ドラッグ開始量を決める。結果は TouchCursor.ini。
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const SW_SHOW: i32 = 5;
const WM_CLOSE: u32 = 0x0010;
const PT_MOUSE: u32 = 4;
const DT_LEFT: u32 = 0x0000;
const DT_WORDBREAK: u32 = 0x0010;

struct Calib {
    main_hwnd: Hwnd,
    resume_pad: bool, // 開く前にパッドが出ていたか (閉じたら戻す)
    scale: f32,       // DPI 倍率 (描画と部品の拡大用)
    font: isize,      // スケール済みフォント (保存ボタン用、閉じるとき破棄)
    save_btn: Hwnd,   // 結果画面の「保存して閉じる」(本物のボタン)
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
        let resume_pad = state().mode == Mode::Pad;
        set_mode(main, Mode::Hidden);
        CALIB = Some(Calib {
            main_hwnd: main,
            resume_pad,
            scale: 1.0,
            font: 0,
            save_btn: 0,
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
            // クラス名は変数に束ねて RegisterClassW まで生かす
            // (一時 Vec のポインタを渡すと解放済みメモリを指すため)
            let class_name = wide("TouchCursorCalib");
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
                lpsz_class_name: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
        }
        let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
        // 設定画面と同じく DPI 倍率で拡大する
        let dpi_scale = GetDpiForSystem() as f32 / 96.0;
        if let Some(c) = CALIB.as_mut() {
            c.scale = dpi_scale;
        }
        let sc = |v: i32| (v as f32 * dpi_scale).round() as i32;
        let (w, h) = (sc(820), sc(580));
        let hwnd = CreateWindowExW(
            0,
            wide("TouchCursorCalib").as_ptr(),
            wide("TouchCursor キャリブレーション").as_ptr(),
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
            let resume = CALIB.as_ref().map(|c| c.resume_pad).unwrap_or(false);
            CALIB = None;
            if resume {
                set_mode(main, Mode::Pad);
            }
            return;
        }
        CALIB_HWND = hwnd;
        // 結果画面用の保存ボタン (本物のボタン部品。最初は隠しておき、
        // 結果のステップで出す)
        let calib_font = CreateFontW(-sc(13), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
        let btn = make_control(hwnd, "BUTTON", "保存して閉じる", 0, 0, 0, sc(260), sc(44), IDC_CALIB_SAVE, calib_font);
        let mut crc = Rect::default();
        GetClientRect(hwnd, &mut crc);
        SetWindowPos(
            btn,
            0,
            (crc.right - sc(260)) / 2,
            crc.bottom - sc(44) - sc(24),
            sc(260),
            sc(44),
            0,
        );
        ShowWindow(btn, 0); // SW_HIDE
        if let Some(c) = CALIB.as_mut() {
            c.font = calib_font;
            c.save_btn = btn;
        }
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

fn calib_finish_step(c: &mut Calib) {
    // ステップ完了時の集計
    match c.step {
        2 => {
            let mx = c.intervals.iter().max().copied().unwrap_or(300);
            c.new_arb = touch_cursor::logic::arb_from_interval(mx);
        }
        3 => {
            let mn = c.holds.iter().min().copied().unwrap_or(500);
            c.new_longpress = touch_cursor::logic::longpress_from_hold(mn);
        }
        4 => {
            // 仲裁ウィンドウはダブルタップとドラッグの間隔の大きい方に合わせる
            if let Some(mx) = c.drag_intervals.iter().max().copied() {
                c.new_arb = c.new_arb.max(touch_cursor::logic::arb_from_interval(mx));
            }
            // デッドゾーン量は「タップ中のブレ」と「ドラッグ開始前のブレ」の
            // 大きい方 + 余裕で決める (タッチ中の小さな移動は使わない)
            let tap_mx = c.tap_moves.iter().copied().fold(0.0f32, f32::max);
            let drag_mx = c.drag_drifts.iter().copied().fold(0.0f32, f32::max);
            c.new_tap_move = touch_cursor::logic::deadzone_from_jitter(tap_mx, drag_mx);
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
            } else if c.step == 4 && c.drag_phase == 0 && c.drag_first_up != 0 && now.saturating_sub(c.drag_first_up) <= 800 {
                // ドラッグ計測の2回目タッチ開始
                c.drag_intervals.push(now.saturating_sub(c.drag_first_up));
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
                if c.step == 2 && c.expect_second && now.saturating_sub(c.first_up) <= 700 {
                    c.intervals.push(now.saturating_sub(c.first_up));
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
            let dur = now.saturating_sub(c.down_at);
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
    if c.step == 5 && c.save_btn != 0 {
        unsafe { ShowWindow(c.save_btn, SW_SHOW) };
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
        // 設定画面と揃えた標準ダイアログの色 (システム色) と DPI 倍率
        let scale = calib().scale;
        let sc = |v: i32| (v as f32 * scale).round() as i32;
        let bg = CreateSolidBrush(GetSysColor(5)); // COLOR_WINDOW
        FillRect(hdc, &rc, bg);
        DeleteObject(bg);
        SetBkMode(hdc, 1); // TRANSPARENT
        SetTextColor(hdc, GetSysColor(8)); // COLOR_WINDOWTEXT
        let font_big = CreateFontW(-sc(24), 0, 0, 0, 600, 0, 0, 0, 0, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
        let font_mid = CreateFontW(-sc(14), 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 0, 0, wide("Yu Gothic UI").as_ptr());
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
        let mut r1 = Rect { left: sc(44), top: sc(36), right: rc.right - sc(44), bottom: sc(110) };
        calib_text(hdc, &title, &mut r1);
        SelectObject(hdc, font_mid);
        let mut r2 = Rect { left: sc(44), top: sc(120), right: rc.right - sc(44), bottom: rc.bottom - sc(96) };
        calib_text(hdc, &body, &mut r2);
        SelectObject(hdc, old);
        DeleteObject(font_big);
        DeleteObject(font_mid);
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
        WM_COMMAND => {
            if (w & 0xFFFF) == IDC_CALIB_SAVE {
                let c = calib();
                let st = state();
                st.arb_window = c.new_arb;
                st.longpress_ms = c.new_longpress;
                st.tap_max_move = c.new_tap_move;
                save_settings();
                unsafe { DestroyWindow(hwnd) };
            }
            0
        }
        WM_CLOSE => {
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
            let (main, resume) = unsafe {
                CALIB
                    .as_ref()
                    .map(|c| (c.main_hwnd, c.resume_pad))
                    .unwrap_or((0, false))
            };
            unsafe {
                if let Some(c) = CALIB.take() {
                    if c.font != 0 {
                        DeleteObject(c.font);
                    }
                }
                CALIB_HWND = 0;
            }
            if main != 0 && resume {
                set_mode(main, Mode::Pad);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

fn main() {
    // 昇格ヘルパーモード: タスクスケジューラへの自動起動登録/解除だけを行い、
    // 結果を終了コードで返す。UAC 昇格した自分自身がここを通る。
    // (二重起動チェックより前に処理すること)
    {
        let argv: Vec<String> = std::env::args().collect();
        if argv.len() >= 4 && argv[1] == "--autostart-admin" {
            std::process::exit(run_schtasks(argv[2] == "on", &argv[3]));
        }
    }
    // 配置先以外から起動されたら、配置して配置先から起動し直す (起動役)
    if bootstrap() {
        return;
    }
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
            wide("TouchCursor").as_ptr(),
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
            arb_window: touch_cursor::logic::Settings::default().arb_window_ms,
            longpress_ms: touch_cursor::logic::Settings::default().longpress_ms,
            gain: touch_cursor::logic::Settings::default().gain,
            tap_max_move: touch_cursor::logic::Settings::default().tap_max_move_px,
            autostart: touch_cursor::logic::Autostart::Off,
            start_pad: false,
            shortcut: true,
            kb_show: true,
            hint_show: true,
            mcp_show: true,
            mcp_autostart: false,
            hint_text: touch_cursor::logic::DEFAULT_HINT_TEXT.to_string(),
            hint_color: 0x00B0B0B0,
            kb_fx: 0.97,
            kb_fy: 0.93,
            mcp_fx: -1.0,
            mcp_fy: -1.0,
            hint_fx: -1.0,
            hint_fy: 1.0,
            hint_font_face: "Yu Gothic UI".to_string(),
            hint_font_pt: 12,
            hint_font_bold: false,
            hint_font_italic: false,
            mcp_active: false,
            mcp_prev_pad: false,
            mcp_child: None,
            mcp_version: String::new(),
            edit_target: 0,
            move_last_x: 0.0,
            move_last_y: 0.0,
            move_acc: 0.0,
            edit_last_render: 0,
            deadzone: false,

            dragging: false,
            hole_cx: -10000,
            hole_cy: -10000,
            icon_on: 0,
            icon_off: 0,
            icon_upd: 0,
        });
        {
            let st = state();
            st.icon_on = load_ico(ICON_ON);
            st.icon_off = load_ico(ICON_OFF);
            st.icon_upd = load_ico(ICON_UPD);
            if st.icon_on == 0 {
                st.icon_on = LoadIconW(0, IDI_APPLICATION);
            }
            if st.icon_off == 0 {
                st.icon_off = st.icon_on;
            }
            if st.icon_upd == 0 {
                st.icon_upd = st.icon_on;
            }
            // 管理者で起動しているときは、アイコン右下にシールドの
            // バッジを付けて見分けられるようにする (同じハンドルは1回だけ)
            if is_elevated() {
                st.icon_on = add_shield_badge(st.icon_on);
                if st.icon_off != st.icon_on {
                    st.icon_off = add_shield_badge(st.icon_off);
                }
                if st.icon_upd != st.icon_on && st.icon_upd != st.icon_off {
                    st.icon_upd = add_shield_badge(st.icon_upd);
                }
            }
        }
        load_settings();
        RegisterHotKey(hwnd, HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT, VK_P as u32);
        RegisterHotKey(hwnd, HOTKEY_QUIT, MOD_CONTROL | MOD_ALT, VK_Q as u32);
        let mut d = tray_data(hwnd);
        Shell_NotifyIconW(NIM_ADD, &mut d);
        // MCP中フラグの監視 (1秒ごと)
        SetTimer(hwnd, 9, 1000, 0);
        // 起動時はトレイ常駐が既定。パッドは設定 (start_pad) がオンの
        // ときだけ最初から出す
        if state().start_pad {
            set_mode(hwnd, Mode::Pad);
        }
        // 起動時に MCP も起動する (設定 mcp_autostart がオンのときだけ)。
        // パッドの MCP ボタンと同じ起動経路 (launch_mcp) を使う。
        // start_pad の後なので、パッドが出ていれば enter_mcp が
        // mcp_prev_pad に控えて譲り、ブリッジが終わればパッドが戻る
        if state().mcp_autostart {
            launch_mcp(hwnd);
        }
        // 初回起動 (TouchCursor.ini が無い) はキャリブレーションを
        // 自動で開く。「保存して閉じる」で ini ができれば次回は出ない
        if !settings_path().exists() {
            open_calibration(hwnd);
        }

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
