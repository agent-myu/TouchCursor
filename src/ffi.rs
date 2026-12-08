//! Win32 FFI (定数・構造体・関数宣言)
//!
//! 宣言と定数の出所は windows-sys に寄せ、手書き extern は廃止した。
//! ただし呼び出し側の変更をゼロにするため、このモジュールの公開面
//! (型名・フィールド名・関数シグネチャ) は従来のまま維持する:
//! - ハンドルは従来どおり isize で受け渡しし、windows-sys の
//!   *mut c_void への変換はラッパー内で行う
//! - 構造体はフィールド名が windows-sys と異なるものが多いため
//!   従来の定義を維持し、ポインタのキャストで windows-sys 側へ渡す
//!   (レイアウトは C の定義と一致させてある)。レイアウトの前提は
//!   各構造体の直後に置いた const assert でコンパイル時に検証する
//! - Point / Rect / TextSize だけはフィールド名・レイアウト・derive が
//!   windows-sys と完全一致するため型エイリアスにした

// 関数名・定数名は Win32 の命名をそのまま鏡写しにするモジュールのため
#![allow(non_snake_case)]

use std::ffi::c_void;

use windows_sys::Win32::Foundation;
use windows_sys::Win32::Graphics::{Dwm, Gdi};
use windows_sys::Win32::Security;
use windows_sys::Win32::Storage::FileSystem;
use windows_sys::Win32::System::{Com, LibraryLoader, Registry, SystemInformation, Threading};
use windows_sys::Win32::UI::Controls::{self, Dialogs};
use windows_sys::Win32::UI::Input::{KeyboardAndMouse, Pointer};
use windows_sys::Win32::UI::WindowsAndMessaging as Wam;
use windows_sys::Win32::UI::{HiDpi, Shell};

pub(crate) const CREATE_NO_WINDOW: u32 = Threading::CREATE_NO_WINDOW;

pub(crate) type Hwnd = isize;
pub(crate) type Hinstance = isize;
pub(crate) type Lresult = isize;

pub(crate) const WM_DESTROY: u32 = Wam::WM_DESTROY;
pub(crate) const WM_PAINT: u32 = Wam::WM_PAINT;
pub(crate) const WM_LBUTTONUP: u32 = Wam::WM_LBUTTONUP;
pub(crate) const WM_RBUTTONUP: u32 = Wam::WM_RBUTTONUP;
pub(crate) const WM_CONTEXTMENU: u32 = Wam::WM_CONTEXTMENU;
pub(crate) const WM_POINTERUPDATE: u32 = Wam::WM_POINTERUPDATE;
pub(crate) const WM_POINTERDOWN: u32 = Wam::WM_POINTERDOWN;
pub(crate) const WM_POINTERUP: u32 = Wam::WM_POINTERUP;
pub(crate) const PT_TOUCH: u32 = Wam::PT_TOUCH as u32;
pub(crate) const WM_HOTKEY: u32 = Wam::WM_HOTKEY;
// システムカーソル
pub(crate) const WM_TIMER: u32 = Wam::WM_TIMER;
pub(crate) const WM_TRAYICON: u32 = Wam::WM_USER + 1; // アプリ定義 (トレイ通知)

pub(crate) const WS_POPUP: u32 = Wam::WS_POPUP;
pub(crate) const WS_EX_TOPMOST: u32 = Wam::WS_EX_TOPMOST;
pub(crate) const WS_EX_LAYERED: u32 = Wam::WS_EX_LAYERED;
pub(crate) const WS_EX_NOACTIVATE: u32 = Wam::WS_EX_NOACTIVATE;
pub(crate) const WS_EX_TOOLWINDOW: u32 = Wam::WS_EX_TOOLWINDOW;
pub(crate) const WS_BORDER: u32 = Wam::WS_BORDER;
pub(crate) const ES_AUTOHSCROLL: u32 = Wam::ES_AUTOHSCROLL as u32;

pub(crate) const INPUT_MOUSE: u32 = KeyboardAndMouse::INPUT_MOUSE;
pub(crate) const MOUSEEVENTF_MOVE: u32 = KeyboardAndMouse::MOUSEEVENTF_MOVE;
pub(crate) const MOUSEEVENTF_LEFTDOWN: u32 = KeyboardAndMouse::MOUSEEVENTF_LEFTDOWN;
pub(crate) const MOUSEEVENTF_LEFTUP: u32 = KeyboardAndMouse::MOUSEEVENTF_LEFTUP;
pub(crate) const MOUSEEVENTF_RIGHTDOWN: u32 = KeyboardAndMouse::MOUSEEVENTF_RIGHTDOWN;
pub(crate) const MOUSEEVENTF_RIGHTUP: u32 = KeyboardAndMouse::MOUSEEVENTF_RIGHTUP;
pub(crate) const MOUSEEVENTF_WHEEL: u32 = KeyboardAndMouse::MOUSEEVENTF_WHEEL;
pub(crate) const MOUSEEVENTF_ABSOLUTE: u32 = KeyboardAndMouse::MOUSEEVENTF_ABSOLUTE;
pub(crate) const WHEEL_DELTA: i32 = Wam::WHEEL_DELTA as i32;

pub(crate) const MOD_ALT: u32 = KeyboardAndMouse::MOD_ALT;
pub(crate) const MOD_CONTROL: u32 = KeyboardAndMouse::MOD_CONTROL;
pub(crate) const VK_P: i32 = KeyboardAndMouse::VK_P as i32;
pub(crate) const VK_Q: i32 = KeyboardAndMouse::VK_Q as i32;
pub(crate) const HOTKEY_TOGGLE: i32 = 1;
pub(crate) const HOTKEY_QUIT: i32 = 2;

pub(crate) const SW_HIDE: i32 = Wam::SW_HIDE;
pub(crate) const SW_SHOWNOACTIVATE: i32 = Wam::SW_SHOWNOACTIVATE;
pub(crate) const SWP_NOACTIVATE: u32 = Wam::SWP_NOACTIVATE;
// windows-sys 側は HWND (ポインタ) 型で、const 文脈では isize へ変換できないため従来値を維持
pub(crate) const HWND_TOPMOST: Hwnd = -1;
// windows-sys 側は PCWSTR 型で、const 文脈では usize へ変換できないため従来値を維持
pub(crate) const IDC_ARROW: usize = 32512;
pub(crate) const IDI_APPLICATION: usize = 32512;
pub(crate) const DT_CENTER: u32 = Gdi::DT_CENTER;
pub(crate) const DT_VCENTER: u32 = Gdi::DT_VCENTER;
pub(crate) const DT_SINGLELINE: u32 = Gdi::DT_SINGLELINE;
pub(crate) const TRANSPARENT_BK: i32 = Gdi::TRANSPARENT as i32;

pub(crate) const NIM_ADD: u32 = Shell::NIM_ADD;
pub(crate) const NIM_MODIFY: u32 = Shell::NIM_MODIFY;
pub(crate) const NIM_DELETE: u32 = Shell::NIM_DELETE;
pub(crate) const NIF_MESSAGE: u32 = Shell::NIF_MESSAGE;
pub(crate) const NIF_ICON: u32 = Shell::NIF_ICON;
pub(crate) const NIF_TIP: u32 = Shell::NIF_TIP;
pub(crate) const TPM_RETURNCMD: u32 = Wam::TPM_RETURNCMD;
pub(crate) const TPM_RIGHTALIGN: u32 = Wam::TPM_RIGHTALIGN;
pub(crate) const TPM_BOTTOMALIGN: u32 = Wam::TPM_BOTTOMALIGN;
pub(crate) const MF_DISABLED: u32 = Wam::MF_DISABLED;
pub(crate) const MF_GRAYED: u32 = Wam::MF_GRAYED;
pub(crate) const MF_SEPARATOR: u32 = Wam::MF_SEPARATOR;
pub(crate) const DI_NORMAL: u32 = Wam::DI_NORMAL;
pub(crate) const MENU_QUIT: usize = 1002;
pub(crate) const MENU_UPDATE: usize = 1003;
pub(crate) const MENU_CALIB: usize = 1004;
pub(crate) const MENU_SETTINGS: usize = 1005;
pub(crate) const MENU_MCP_STOP: usize = 1006;
pub(crate) const MENU_MCP_START: usize = 1007;

pub(crate) const MB_OK: u32 = Wam::MB_OK;
pub(crate) const MB_OKCANCEL: u32 = Wam::MB_OKCANCEL;
pub(crate) const MB_ICONINFORMATION: u32 = Wam::MB_ICONINFORMATION;
pub(crate) const MB_ICONERROR: u32 = Wam::MB_ICONERROR;
pub(crate) const IDOK: i32 = Wam::IDOK;

pub(crate) const TOKEN_QUERY: u32 = Security::TOKEN_QUERY;
pub(crate) const TOKEN_ELEVATION: u32 = Security::TokenElevation as u32;
pub(crate) const SEE_MASK_NOCLOSEPROCESS: u32 = Shell::SEE_MASK_NOCLOSEPROCESS;
pub(crate) const DUPLICATE_SAME_ACCESS: u32 = Foundation::DUPLICATE_SAME_ACCESS;
pub(crate) const CC_RGBINIT: u32 = Dialogs::CC_RGBINIT;
pub(crate) const CC_FULLOPEN: u32 = Dialogs::CC_FULLOPEN;
pub(crate) const CF_SCREENFONTS: u32 = Dialogs::CF_SCREENFONTS;
pub(crate) const CF_INITTOLOGFONTSTRUCT: u32 = Dialogs::CF_INITTOLOGFONTSTRUCT;

// windows-sys の POINT / RECT とフィールド名・レイアウト・derive が
// 完全一致するため型エイリアスにした
pub(crate) type Point = Foundation::POINT;
pub(crate) type Rect = Foundation::RECT;

#[repr(C)]
pub(crate) struct Msg {
    pub(crate) hwnd: Hwnd,
    pub(crate) message: u32,
    pub(crate) wparam: usize,
    pub(crate) lparam: isize,
    pub(crate) time: u32,
    pub(crate) pt: Point,
    pub(crate) lprivate: u32,
}
const _: () = assert!(std::mem::size_of::<Msg>() == std::mem::size_of::<Wam::MSG>());

#[repr(C)]
pub(crate) struct WndClassW {
    pub(crate) style: u32,
    pub(crate) lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> Lresult>,
    pub(crate) cb_cls_extra: i32,
    pub(crate) cb_wnd_extra: i32,
    pub(crate) h_instance: Hinstance,
    pub(crate) h_icon: isize,
    pub(crate) h_cursor: isize,
    pub(crate) hbr_background: isize,
    pub(crate) lpsz_menu_name: *const u16,
    pub(crate) lpsz_class_name: *const u16,
}
const _: () = assert!(std::mem::size_of::<WndClassW>() == std::mem::size_of::<Wam::WNDCLASSW>());

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct PointerInfo {
    pub(crate) pointer_type: u32,
    pub(crate) pointer_id: u32,
    pub(crate) frame_id: u32,
    pub(crate) pointer_flags: u32,
    pub(crate) source_device: isize,
    pub(crate) hwnd_target: Hwnd,
    pub(crate) pt_pixel: Point,
    pub(crate) pt_himetric: Point,
    pub(crate) pt_pixel_raw: Point,
    pub(crate) pt_himetric_raw: Point,
    pub(crate) dw_time: u32,
    pub(crate) history_count: u32,
    pub(crate) input_data: i32,
    pub(crate) dw_key_states: u32,
    pub(crate) performance_count: u64,
    pub(crate) button_change_type: u32,
}
const _: () = assert!(std::mem::size_of::<PointerInfo>() == std::mem::size_of::<Pointer::POINTER_INFO>());

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct MouseInput {
    pub(crate) dx: i32,
    pub(crate) dy: i32,
    pub(crate) mouse_data: u32,
    pub(crate) dw_flags: u32,
    pub(crate) time: u32,
    pub(crate) dw_extra_info: usize,
}
const _: () = assert!(std::mem::size_of::<MouseInput>() == std::mem::size_of::<KeyboardAndMouse::MOUSEINPUT>());

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Input {
    pub(crate) type_: u32,
    pub(crate) _align: u32,
    pub(crate) mi: MouseInput,
}
const _: () = assert!(std::mem::size_of::<Input>() == std::mem::size_of::<KeyboardAndMouse::INPUT>());

#[repr(C)]
pub(crate) struct PaintStruct {
    pub(crate) hdc: isize,
    pub(crate) f_erase: i32,
    pub(crate) rc_paint: Rect,
    pub(crate) f_restore: i32,
    pub(crate) f_inc_update: i32,
    pub(crate) rgb_reserved: [u8; 32],
}
const _: () = assert!(std::mem::size_of::<PaintStruct>() == std::mem::size_of::<Gdi::PAINTSTRUCT>());

#[repr(C)]
pub(crate) struct BitmapInfoHeader {
    pub(crate) bi_size: u32,
    pub(crate) bi_width: i32,
    pub(crate) bi_height: i32,
    pub(crate) bi_planes: u16,
    pub(crate) bi_bit_count: u16,
    pub(crate) bi_compression: u32,
    pub(crate) bi_size_image: u32,
    pub(crate) bi_x_pels_per_meter: i32,
    pub(crate) bi_y_pels_per_meter: i32,
    pub(crate) bi_clr_used: u32,
    pub(crate) bi_clr_important: u32,
}
const _: () = assert!(std::mem::size_of::<BitmapInfoHeader>() == std::mem::size_of::<Gdi::BITMAPINFOHEADER>());

#[repr(C)]
pub(crate) struct BitmapInfo {
    pub(crate) header: BitmapInfoHeader,
    pub(crate) colors: [u32; 1],
}
const _: () = assert!(std::mem::size_of::<BitmapInfo>() == std::mem::size_of::<Gdi::BITMAPINFO>());

#[repr(C)]
pub(crate) struct BlendFunction {
    pub(crate) blend_op: u8,
    pub(crate) blend_flags: u8,
    pub(crate) source_constant_alpha: u8,
    pub(crate) alpha_format: u8,
}
const _: () = assert!(std::mem::size_of::<BlendFunction>() == std::mem::size_of::<Gdi::BLENDFUNCTION>());

#[repr(C)]
pub(crate) struct NotifyIconDataW {
    pub(crate) cb_size: u32,
    pub(crate) _pad0: u32,
    pub(crate) hwnd: Hwnd,
    pub(crate) uid: u32,
    pub(crate) flags: u32,
    pub(crate) callback_message: u32,
    pub(crate) _pad1: u32,
    pub(crate) hicon: isize,
    pub(crate) sz_tip: [u16; 128],
    pub(crate) dw_state: u32,
    pub(crate) dw_state_mask: u32,
    pub(crate) sz_info: [u16; 256],
    pub(crate) u_version: u32,
    pub(crate) _pad2: u32,
    pub(crate) sz_info_title: [u16; 64],
    pub(crate) dw_info_flags: u32,
    pub(crate) _pad3: u32,
    pub(crate) guid_item: [u8; 16],
    pub(crate) h_balloon_icon: isize,
}
// NotifyIconDataW だけは windows-sys 側とサイズが一致しない (自前が
// 984 バイト、windows-sys が 976 バイト)。実 SDK では uVersion は
// uTimeout との union で 4 バイトだが、自前定義は u_version の後に
// _pad2 を置くため、それ以降 (sz_info_title 等) のオフセットと全体
// サイズがずれる。ただしトレイ通知で実際に使うのは cb_size 〜 sz_tip
// の範囲で (バルーン通知系のフラグは立てず、u_version も 0 のまま)、
// cb_size には自前構造体のサイズを入れて渡すので支障はない。
// 使う範囲の前提として、cb_size 〜 u_version のオフセットが両者で
// 一致することだけをコンパイル時に押さえる。
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, cb_size) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, cbSize));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, hwnd) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, hWnd));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, uid) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, uID));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, flags) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, uFlags));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, callback_message) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, uCallbackMessage));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, hicon) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, hIcon));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, sz_tip) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, szTip));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, dw_state) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, dwState));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, dw_state_mask) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, dwStateMask));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, sz_info) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, szInfo));
const _: () = assert!(std::mem::offset_of!(NotifyIconDataW, u_version) == std::mem::offset_of!(Shell::NOTIFYICONDATAW, Anonymous));

// ---------- user32 ----------
// シグネチャが従来と完全一致するものは windows-sys をそのまま再公開する
pub(crate) use Wam::GetSystemMetrics;
pub(crate) use Wam::PostQuitMessage;
pub(crate) use HiDpi::GetDpiForSystem;

pub(crate) unsafe fn GetModuleHandleW(name: *const u16) -> Hinstance {
    LibraryLoader::GetModuleHandleW(name) as Hinstance
}

pub(crate) unsafe fn RegisterClassW(wc: *const WndClassW) -> u16 {
    Wam::RegisterClassW(wc as *const Wam::WNDCLASSW)
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn CreateWindowExW(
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
) -> Hwnd {
    Wam::CreateWindowExW(
        ex_style,
        class_name,
        window_name,
        style,
        x,
        y,
        w,
        h,
        parent as *mut c_void,
        menu as *mut c_void,
        instance as *mut c_void,
        param as *const c_void,
    ) as Hwnd
}

pub(crate) unsafe fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    Wam::DefWindowProcW(hwnd as *mut c_void, msg, w, l)
}

pub(crate) unsafe fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32 {
    Wam::ShowWindow(hwnd as *mut c_void, cmd)
}

pub(crate) unsafe fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32 {
    Wam::GetMessageW(msg as *mut Wam::MSG, hwnd as *mut c_void, min, max)
}

pub(crate) unsafe fn TranslateMessage(msg: *const Msg) -> i32 {
    Wam::TranslateMessage(msg as *const Wam::MSG)
}

pub(crate) unsafe fn DispatchMessageW(msg: *const Msg) -> Lresult {
    Wam::DispatchMessageW(msg as *const Wam::MSG)
}

pub(crate) unsafe fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32 {
    Wam::PostMessageW(hwnd as *mut c_void, msg, w, l)
}

pub(crate) unsafe fn DestroyWindow(hwnd: Hwnd) -> i32 {
    Wam::DestroyWindow(hwnd as *mut c_void)
}

pub(crate) unsafe fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32 {
    Wam::SetWindowPos(hwnd as *mut c_void, after as *mut c_void, x, y, cx, cy, flags)
}

pub(crate) unsafe fn GetSysColor(index: i32) -> u32 {
    Gdi::GetSysColor(index)
}

pub(crate) unsafe fn SystemParametersInfoW(action: u32, ui_param: u32, pv: *mut c_void, win_ini: u32) -> i32 {
    Wam::SystemParametersInfoW(action, ui_param, pv, win_ini)
}

pub(crate) unsafe fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32 {
    Wam::SetWindowTextW(hwnd as *mut c_void, text)
}

pub(crate) unsafe fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd {
    Wam::GetDlgItem(hwnd as *mut c_void, id) as Hwnd
}

pub(crate) unsafe fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32 {
    Wam::GetWindowTextW(hwnd as *mut c_void, text, max)
}

pub(crate) unsafe fn FrameRect(hdc: isize, rect: *const Rect, brush: isize) -> i32 {
    Gdi::FrameRect(hdc as *mut c_void, rect, brush as *mut c_void)
}

pub(crate) unsafe fn GetPointerInfo(pointer_id: u32, info: *mut PointerInfo) -> i32 {
    Pointer::GetPointerInfo(pointer_id, info as *mut Pointer::POINTER_INFO)
}

pub(crate) unsafe fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32 {
    KeyboardAndMouse::SendInput(count, inputs as *const KeyboardAndMouse::INPUT, size)
}

pub(crate) unsafe fn LoadCursorW(instance: Hinstance, name: usize) -> isize {
    Wam::LoadCursorW(instance as *mut c_void, name as *const u16) as isize
}

pub(crate) unsafe fn LoadIconW(instance: Hinstance, name: usize) -> isize {
    Wam::LoadIconW(instance as *mut c_void, name as *const u16) as isize
}

pub(crate) unsafe fn CreateIconFromResourceEx(res: *const u8, size: u32, is_icon: i32, version: u32, cx: i32, cy: i32, flags: u32) -> isize {
    Wam::CreateIconFromResourceEx(res, size, is_icon, version, cx, cy, flags) as isize
}

pub(crate) unsafe fn GetIconInfo(icon: isize, info: *mut IconInfo) -> i32 {
    Wam::GetIconInfo(icon as *mut c_void, info as *mut Wam::ICONINFO)
}

pub(crate) unsafe fn CreateIconIndirect(info: *const IconInfo) -> isize {
    Wam::CreateIconIndirect(info as *const Wam::ICONINFO) as isize
}

pub(crate) unsafe fn DrawIconEx(hdc: isize, x: i32, y: i32, icon: isize, cx: i32, cy: i32, step: u32, flicker: isize, flags: u32) -> i32 {
    Wam::DrawIconEx(hdc as *mut c_void, x, y, icon as *mut c_void, cx, cy, step, flicker as *mut c_void, flags)
}

pub(crate) unsafe fn RegisterHotKey(hwnd: Hwnd, id: i32, mods: u32, vk: u32) -> i32 {
    KeyboardAndMouse::RegisterHotKey(hwnd as *mut c_void, id, mods, vk)
}

pub(crate) unsafe fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> i32 {
    KeyboardAndMouse::UnregisterHotKey(hwnd as *mut c_void, id)
}

pub(crate) unsafe fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32 {
    Gdi::InvalidateRect(hwnd as *mut c_void, rect, erase)
}

pub(crate) unsafe fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> isize {
    Gdi::BeginPaint(hwnd as *mut c_void, ps as *mut Gdi::PAINTSTRUCT) as isize
}

pub(crate) unsafe fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32 {
    Gdi::EndPaint(hwnd as *mut c_void, ps as *const Gdi::PAINTSTRUCT)
}

pub(crate) unsafe fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32 {
    Wam::GetClientRect(hwnd as *mut c_void, rect)
}

pub(crate) unsafe fn SetProcessDpiAwarenessContext(ctx: isize) -> i32 {
    HiDpi::SetProcessDpiAwarenessContext(ctx as *mut c_void)
}

pub(crate) unsafe fn SetTimer(hwnd: Hwnd, id: usize, elapse: u32, proc: isize) -> usize {
    let proc: Wam::TIMERPROC = std::mem::transmute(proc);
    Wam::SetTimer(hwnd as *mut c_void, id, elapse, proc)
}

pub(crate) unsafe fn KillTimer(hwnd: Hwnd, id: usize) -> i32 {
    Wam::KillTimer(hwnd as *mut c_void, id)
}

pub(crate) unsafe fn CreatePopupMenu() -> isize {
    Wam::CreatePopupMenu() as isize
}

pub(crate) unsafe fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32 {
    Wam::AppendMenuW(menu as *mut c_void, flags, id, text)
}

pub(crate) unsafe fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Hwnd, rect: *const Rect) -> i32 {
    Wam::TrackPopupMenu(menu as *mut c_void, flags, x, y, reserved, hwnd as *mut c_void, rect)
}

pub(crate) unsafe fn DestroyMenu(menu: isize) -> i32 {
    Wam::DestroyMenu(menu as *mut c_void)
}

pub(crate) unsafe fn SetForegroundWindow(hwnd: Hwnd) -> i32 {
    Wam::SetForegroundWindow(hwnd as *mut c_void)
}

pub(crate) unsafe fn GetCursorPos(pt: *mut Point) -> i32 {
    Wam::GetCursorPos(pt)
}

pub(crate) unsafe fn ScreenToClient(hwnd: Hwnd, pt: *mut Point) -> i32 {
    Gdi::ScreenToClient(hwnd as *mut c_void, pt)
}

pub(crate) unsafe fn GetDesktopWindow() -> Hwnd {
    Wam::GetDesktopWindow() as Hwnd
}

pub(crate) unsafe fn SetWindowRgn(hwnd: Hwnd, rgn: isize, redraw: i32) -> i32 {
    Gdi::SetWindowRgn(hwnd as *mut c_void, rgn as *mut c_void, redraw)
}

pub(crate) unsafe fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, typ: u32) -> i32 {
    Wam::MessageBoxW(hwnd as *mut c_void, text, caption, typ)
}

pub(crate) unsafe fn DrawTextW(hdc: isize, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32 {
    Gdi::DrawTextW(hdc as *mut c_void, text, count, rect, format)
}

pub(crate) unsafe fn UpdateLayeredWindow(
    hwnd: Hwnd,
    hdc_dst: isize,
    ppt_dst: *const Point,
    psize: *const Point,
    hdc_src: isize,
    ppt_src: *const Point,
    color_key: u32,
    blend: *const BlendFunction,
    flags: u32,
) -> i32 {
    Wam::UpdateLayeredWindow(
        hwnd as *mut c_void,
        hdc_dst as *mut c_void,
        ppt_dst,
        psize as *const Foundation::SIZE,
        hdc_src as *mut c_void,
        ppt_src,
        color_key,
        blend as *const Gdi::BLENDFUNCTION,
        flags,
    )
}

pub(crate) unsafe fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
    Wam::SendMessageW(hwnd as *mut c_void, msg, w, l)
}

pub(crate) unsafe fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32 {
    KeyboardAndMouse::EnableWindow(hwnd as *mut c_void, enable)
}

// ---------- shell32 ----------

pub(crate) unsafe fn Shell_NotifyIconW(msg: u32, data: *mut NotifyIconDataW) -> i32 {
    Shell::Shell_NotifyIconW(msg, data as *const Shell::NOTIFYICONDATAW)
}

pub(crate) unsafe fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32 {
    Shell::ShellExecuteExW(info as *mut Shell::SHELLEXECUTEINFOW)
}

pub(crate) unsafe fn ShellExecuteW(hwnd: Hwnd, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize {
    Shell::ShellExecuteW(hwnd as *mut c_void, op, file, params, dir, show) as isize
}

pub(crate) unsafe fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: isize, path: *mut *mut u16) -> i32 {
    Shell::SHGetKnownFolderPath(id as *const windows_sys::core::GUID, flags, token as *mut c_void, path)
}

// ---------- kernel32 ----------

pub(crate) use Foundation::GetLastError;
pub(crate) use Threading::Sleep;
pub(crate) use SystemInformation::GetTickCount64;

pub(crate) unsafe fn GetCurrentProcess() -> isize {
    Threading::GetCurrentProcess() as isize
}

pub(crate) unsafe fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> isize {
    Threading::CreateMutexW(attrs as *const Security::SECURITY_ATTRIBUTES, initial_owner, name) as isize
}

pub(crate) unsafe fn CloseHandle(handle: isize) -> i32 {
    Foundation::CloseHandle(handle as *mut c_void)
}

pub(crate) unsafe fn GetModuleFileNameW(module: isize, buf: *mut u16, size: u32) -> u32 {
    LibraryLoader::GetModuleFileNameW(module as *mut c_void, buf, size)
}

pub(crate) unsafe fn WaitForSingleObject(handle: isize, ms: u32) -> u32 {
    Threading::WaitForSingleObject(handle as *mut c_void, ms)
}

pub(crate) unsafe fn GetExitCodeProcess(handle: isize, code: *mut u32) -> i32 {
    Threading::GetExitCodeProcess(handle as *mut c_void, code)
}

pub(crate) unsafe fn DuplicateHandle(src_proc: isize, src: isize, dst_proc: isize, dst: *mut isize, access: u32, inherit: i32, opts: u32) -> i32 {
    Foundation::DuplicateHandle(
        src_proc as *mut c_void,
        src as *mut c_void,
        dst_proc as *mut c_void,
        dst as *mut *mut c_void,
        access,
        inherit,
        opts,
    )
}

pub(crate) unsafe fn GetLongPathNameW(short_path: *const u16, long_path: *mut u16, buf_len: u32) -> u32 {
    FileSystem::GetLongPathNameW(short_path, long_path, buf_len)
}

// ---------- version.dll (exe のバージョンリソース読み取り) ----------

pub(crate) unsafe fn GetFileVersionInfoSizeW(filename: *const u16, handle: *mut u32) -> u32 {
    FileSystem::GetFileVersionInfoSizeW(filename, handle)
}

pub(crate) unsafe fn GetFileVersionInfoW(filename: *const u16, handle: u32, len: u32, data: *mut c_void) -> i32 {
    FileSystem::GetFileVersionInfoW(filename, handle, len, data)
}

pub(crate) unsafe fn VerQueryValueW(block: *const c_void, sub_block: *const u16, buffer: *mut *mut c_void, len: *mut u32) -> i32 {
    FileSystem::VerQueryValueW(block, sub_block, buffer, len)
}

pub(crate) use FileSystem::{VS_FFI_SIGNATURE, VS_FIXEDFILEINFO};

// ---------- gdi32 ----------

pub(crate) unsafe fn GetStockObject(obj: i32) -> isize {
    Gdi::GetStockObject(obj) as isize
}

pub(crate) unsafe fn GetObjectW(obj: isize, size: i32, buf: *mut c_void) -> i32 {
    Gdi::GetObjectW(obj as *mut c_void, size, buf)
}

pub(crate) unsafe fn SetBkColor(hdc: isize, color: u32) -> u32 {
    Gdi::SetBkColor(hdc as *mut c_void, color)
}

pub(crate) unsafe fn GetTextExtentPoint32W(hdc: isize, text: *const u16, len: i32, size: *mut TextSize) -> i32 {
    Gdi::GetTextExtentPoint32W(hdc as *mut c_void, text, len, size)
}

pub(crate) unsafe fn CreateSolidBrush(color: u32) -> isize {
    Gdi::CreateSolidBrush(color) as isize
}

pub(crate) unsafe fn FillRect(hdc: isize, rect: *const Rect, brush: isize) -> i32 {
    Gdi::FillRect(hdc as *mut c_void, rect, brush as *mut c_void)
}

pub(crate) unsafe fn DeleteObject(obj: isize) -> i32 {
    Gdi::DeleteObject(obj as *mut c_void)
}

pub(crate) unsafe fn SetBkMode(hdc: isize, mode: i32) -> i32 {
    Gdi::SetBkMode(hdc as *mut c_void, mode)
}

pub(crate) unsafe fn SetTextColor(hdc: isize, color: u32) -> u32 {
    Gdi::SetTextColor(hdc as *mut c_void, color)
}

pub(crate) unsafe fn CreateFontW(
    h: i32, w: i32, esc: i32, ori: i32, weight: i32,
    italic: u32, underline: u32, strike: u32, charset: u32,
    out_prec: u32, clip_prec: u32, quality: u32, pitch: u32,
    face: *const u16,
) -> isize {
    Gdi::CreateFontW(h, w, esc, ori, weight, italic, underline, strike, charset, out_prec, clip_prec, quality, pitch, face) as isize
}

pub(crate) unsafe fn SelectObject(hdc: isize, obj: isize) -> isize {
    Gdi::SelectObject(hdc as *mut c_void, obj as *mut c_void) as isize
}

pub(crate) unsafe fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> isize {
    Gdi::CreateRectRgn(x1, y1, x2, y2) as isize
}

pub(crate) unsafe fn CombineRgn(dst: isize, src1: isize, src2: isize, mode: i32) -> i32 {
    Gdi::CombineRgn(dst as *mut c_void, src1 as *mut c_void, src2 as *mut c_void, mode)
}

pub(crate) unsafe fn CreateCompatibleDC(hdc: isize) -> isize {
    Gdi::CreateCompatibleDC(hdc as *mut c_void) as isize
}

pub(crate) unsafe fn CreateDIBSection(
    hdc: isize,
    bmi: *const BitmapInfo,
    usage: u32,
    bits: *mut *mut c_void,
    section: isize,
    offset: u32,
) -> isize {
    Gdi::CreateDIBSection(hdc as *mut c_void, bmi as *const Gdi::BITMAPINFO, usage, bits, section as *mut c_void, offset) as isize
}

pub(crate) unsafe fn DeleteDC(hdc: isize) -> i32 {
    Gdi::DeleteDC(hdc as *mut c_void)
}

// ---------- advapi32 ----------

pub(crate) unsafe fn RegOpenKeyExW(key: isize, sub: *const u16, opts: u32, sam: u32, result: *mut isize) -> i32 {
    Registry::RegOpenKeyExW(key as *mut c_void, sub, opts, sam, result as *mut Registry::HKEY) as i32
}

pub(crate) unsafe fn RegSetValueExW(key: isize, name: *const u16, res: u32, typ: u32, data: *const u8, cb: u32) -> i32 {
    Registry::RegSetValueExW(key as *mut c_void, name, res, typ, data, cb) as i32
}

pub(crate) unsafe fn RegDeleteValueW(key: isize, name: *const u16) -> i32 {
    Registry::RegDeleteValueW(key as *mut c_void, name) as i32
}

pub(crate) unsafe fn RegCloseKey(key: isize) -> i32 {
    Registry::RegCloseKey(key as *mut c_void) as i32
}

pub(crate) unsafe fn RegQueryValueExW(key: isize, name: *const u16, res: *mut u32, typ: *mut u32, data: *mut u8, len: *mut u32) -> i32 {
    Registry::RegQueryValueExW(key as *mut c_void, name, res as *const u32, typ, data, len) as i32
}

pub(crate) unsafe fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32 {
    Threading::OpenProcessToken(process as *mut c_void, access, token as *mut *mut c_void)
}

pub(crate) unsafe fn GetTokenInformation(token: isize, class: u32, info: *mut c_void, len: u32, ret_len: *mut u32) -> i32 {
    Security::GetTokenInformation(token as *mut c_void, class as i32, info, len, ret_len)
}

#[repr(C)]
pub(crate) struct ShellExecuteInfoW {
    pub(crate) cb_size: u32,
    pub(crate) f_mask: u32,
    pub(crate) hwnd: Hwnd,
    pub(crate) lp_verb: *const u16,
    pub(crate) lp_file: *const u16,
    pub(crate) lp_parameters: *const u16,
    pub(crate) lp_directory: *const u16,
    pub(crate) n_show: i32,
    pub(crate) h_inst_app: isize,
    pub(crate) lp_id_list: *mut c_void,
    pub(crate) lp_class: *const u16,
    pub(crate) hkey_class: isize,
    pub(crate) dw_hot_key: u32,
    pub(crate) h_icon: isize,
    pub(crate) h_process: isize,
}
const _: () = assert!(std::mem::size_of::<ShellExecuteInfoW>() == std::mem::size_of::<Shell::SHELLEXECUTEINFOW>());

pub(crate) const ULW_ALPHA: u32 = Wam::ULW_ALPHA;
pub(crate) const AC_SRC_OVER: u8 = Gdi::AC_SRC_OVER as u8;
pub(crate) const AC_SRC_ALPHA: u8 = Gdi::AC_SRC_ALPHA as u8;

// RGN_DIFF は windows-sys の値 (4) を使う。従来の手書き値は 3 で、
// これは本来 RGN_XOR の値だった (バグ)。パッドのリージョン合成
// (画面全体からカーソル周りの穴を引く) の意図は DIFF が正解で、
// XOR でも穴が画面内に収まる間は同結果だったため実害は出ていなかった。
// windows-sys 移行 (rc.4) では振る舞いを変えないため 3 を維持し、
// agy レビュー (2026-12-08) の指摘を受けて本コミットで修正した。
pub(crate) const RGN_DIFF: i32 = Gdi::RGN_DIFF;

// windows-sys の SIZE とフィールド名・レイアウト・derive が完全一致するため型エイリアスにした
pub(crate) type TextSize = Foundation::SIZE;

#[repr(C)]
pub(crate) struct ChooseColorW {
    pub(crate) size: u32,
    pub(crate) owner: Hwnd,
    pub(crate) instance: isize,
    pub(crate) rgb_result: u32,
    pub(crate) custom_colors: *mut u32,
    pub(crate) flags: u32,
    pub(crate) custom_data: isize,
    pub(crate) hook: isize,
    pub(crate) template_name: *const u16,
}
const _: () = assert!(std::mem::size_of::<ChooseColorW>() == std::mem::size_of::<Dialogs::CHOOSECOLORW>());

// ---------- comdlg32 ----------

pub(crate) unsafe fn ChooseColorW(cc: *mut ChooseColorW) -> i32 {
    Dialogs::ChooseColorW(cc as *mut Dialogs::CHOOSECOLORW)
}

pub(crate) unsafe fn ChooseFontW(cf: *mut ChooseFontW) -> i32 {
    Dialogs::ChooseFontW(cf as *mut Dialogs::CHOOSEFONTW)
}

#[repr(C)]
#[derive(Clone)]
pub(crate) struct LogFontW {
    pub(crate) height: i32,
    pub(crate) width: i32,
    pub(crate) escapement: i32,
    pub(crate) orientation: i32,
    pub(crate) weight: i32,
    pub(crate) italic: u8,
    pub(crate) underline: u8,
    pub(crate) strike_out: u8,
    pub(crate) char_set: u8,
    pub(crate) out_precision: u8,
    pub(crate) clip_precision: u8,
    pub(crate) quality: u8,
    pub(crate) pitch_and_family: u8,
    pub(crate) face_name: [u16; 32],
}
const _: () = assert!(std::mem::size_of::<LogFontW>() == std::mem::size_of::<Gdi::LOGFONTW>());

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
pub(crate) struct ChooseFontW {
    pub(crate) size: u32,
    pub(crate) owner: Hwnd,
    pub(crate) hdc: isize,
    pub(crate) logfont: *mut LogFontW,
    pub(crate) point_size: i32,
    pub(crate) flags: u32,
    pub(crate) rgb_colors: u32,
    pub(crate) custom_data: isize,
    pub(crate) hook: isize,
    pub(crate) template_name: *const u16,
    pub(crate) instance: isize,
    pub(crate) style: *mut u16,
    pub(crate) font_type: u16,
    pub(crate) _pad: u16,
    pub(crate) size_min: i32,
    pub(crate) size_max: i32,
}
const _: () = assert!(std::mem::size_of::<ChooseFontW>() == std::mem::size_of::<Dialogs::CHOOSEFONTW>());

pub(crate) static mut CUSTOM_COLORS: [u32; 16] = [0; 16];

#[repr(C)]
#[derive(Default)]
pub(crate) struct IconInfo {
    pub(crate) f_icon: i32,
    pub(crate) x_hotspot: u32,
    pub(crate) y_hotspot: u32,
    pub(crate) mask: isize,
    pub(crate) color: isize,
}
const _: () = assert!(std::mem::size_of::<IconInfo>() == std::mem::size_of::<Wam::ICONINFO>());

#[repr(C)]
#[derive(Default)]
pub(crate) struct BitmapHdr {
    pub(crate) typ: i32,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) width_bytes: i32,
    pub(crate) planes: u16,
    pub(crate) bits_pixel: u16,
    pub(crate) bits: *mut c_void,
}
const _: () = assert!(std::mem::size_of::<BitmapHdr>() == std::mem::size_of::<Gdi::BITMAP>());

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Guid {
    pub(crate) d1: u32,
    pub(crate) d2: u16,
    pub(crate) d3: u16,
    pub(crate) d4: [u8; 8],
}
const _: () = assert!(std::mem::size_of::<Guid>() == std::mem::size_of::<windows_sys::core::GUID>());

// タッチキーボード表示用の COM (UIHostNoLaunch / ITipInvocation)

// ---------- ole32 ----------

pub(crate) use Com::CoUninitialize;

pub(crate) unsafe fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32 {
    Com::CoInitializeEx(reserved as *const c_void, coinit)
}

pub(crate) unsafe fn CoCreateInstance(clsid: *const Guid, outer: *mut c_void, ctx: u32, iid: *const Guid, out: *mut *mut c_void) -> i32 {
    Com::CoCreateInstance(clsid as *const windows_sys::core::GUID, outer, ctx, iid as *const windows_sys::core::GUID, out)
}

pub(crate) unsafe fn CoTaskMemFree(ptr: *mut c_void) {
    Com::CoTaskMemFree(ptr as *const c_void)
}

// ---------- 設定ウィンドウ用の追加 FFI (タブ / テーマ / DWM) ----------
pub(crate) const WM_ERASEBKGND: u32 = Wam::WM_ERASEBKGND;
pub(crate) const WM_SETTINGCHANGE: u32 = Wam::WM_SETTINGCHANGE;
pub(crate) const WM_DISPLAYCHANGE: u32 = Wam::WM_DISPLAYCHANGE;
pub(crate) const WM_NOTIFY: u32 = Wam::WM_NOTIFY;
pub(crate) const WM_CTLCOLOREDIT: u32 = Wam::WM_CTLCOLOREDIT;
pub(crate) const WM_CTLCOLORBTN: u32 = Wam::WM_CTLCOLORBTN;
pub(crate) const TCM_INSERTITEMW: u32 = Controls::TCM_INSERTITEMW;
pub(crate) const TCM_GETCURSEL: u32 = Controls::TCM_GETCURSEL;
pub(crate) const TCIF_TEXT: u32 = Controls::TCIF_TEXT;
pub(crate) const TCN_SELCHANGE: i32 = Controls::TCN_SELCHANGE as i32;
pub(crate) const ICC_TAB_CLASSES: u32 = Controls::ICC_TAB_CLASSES;
pub(crate) const SPI_GETWORKAREA: u32 = Wam::SPI_GETWORKAREA;
pub(crate) const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = Dwm::DWMWA_USE_IMMERSIVE_DARK_MODE as u32;
pub(crate) const COLOR_WINDOW: i32 = Gdi::COLOR_WINDOW;
pub(crate) const COLOR_WINDOWTEXT: i32 = Gdi::COLOR_WINDOWTEXT;
pub(crate) const KEY_READ: u32 = Registry::KEY_READ;
pub(crate) const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
pub(crate) const KEY_SET_VALUE: u32 = Registry::KEY_SET_VALUE;
pub(crate) const REG_SZ: u32 = Registry::REG_SZ;
pub(crate) const ERROR_ALREADY_EXISTS: u32 = Foundation::ERROR_ALREADY_EXISTS;

#[repr(C)]
pub(crate) struct TcItemW {
    pub(crate) mask: u32,
    pub(crate) state: u32,
    pub(crate) state_mask: u32,
    pub(crate) text: *mut u16,
    pub(crate) cch_text_max: i32,
    pub(crate) image: i32,
    pub(crate) lparam: isize,
}
const _: () = assert!(std::mem::size_of::<TcItemW>() == std::mem::size_of::<Controls::TCITEMW>());

#[repr(C)]
pub(crate) struct NmHdr {
    pub(crate) hwnd_from: Hwnd,
    pub(crate) id_from: usize,
    pub(crate) code: u32,
}
const _: () = assert!(std::mem::size_of::<NmHdr>() == std::mem::size_of::<Controls::NMHDR>());

#[repr(C)]
pub(crate) struct InitCommonControlsExArg {
    pub(crate) size: u32,
    pub(crate) icc: u32,
}
const _: () = assert!(std::mem::size_of::<InitCommonControlsExArg>() == std::mem::size_of::<Controls::INITCOMMONCONTROLSEX>());

// ---------- comctl32 / uxtheme / dwmapi ----------

pub(crate) unsafe fn InitCommonControlsEx(arg: *const InitCommonControlsExArg) -> i32 {
    Controls::InitCommonControlsEx(arg as *const Controls::INITCOMMONCONTROLSEX)
}

pub(crate) unsafe fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id: *const u16) -> i32 {
    Controls::SetWindowTheme(hwnd as *mut c_void, sub_app, sub_id)
}

pub(crate) unsafe fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32 {
    Dwm::DwmSetWindowAttribute(hwnd as *mut c_void, attr, value, size)
}

pub(crate) const IDC_AUTOSTART: usize = 2001;
pub(crate) const IDC_SCOPE_USER: usize = 2002;
pub(crate) const IDC_SCOPE_ADMIN: usize = 2003;
pub(crate) const IDC_STARTPAD: usize = 2004;
pub(crate) const IDC_SAVE: usize = 2005;
pub(crate) const IDC_TASKBAR_SETTINGS: usize = 2007;
pub(crate) const IDC_CALIB_SAVE: usize = 3001;
pub(crate) const IDC_CLOSE_BTN: usize = 2009;
pub(crate) const IDC_SHORTCUT_CHK: usize = 2011;
pub(crate) const IDC_MOVE_KB: usize = 2012;
pub(crate) const IDC_MOVE_HINT: usize = 2018;
pub(crate) const IDC_FONT_BTN: usize = 2019;
pub(crate) const IDC_MCP_INSTALL: usize = 2020;
pub(crate) const IDC_MCP_STATUS: usize = 2021;
pub(crate) const IDC_MCP_RESTART: usize = 2024;
pub(crate) const IDC_MCP_AUTOSTART: usize = 2025;
pub(crate) const IDC_MCP_APP_STATUS: usize = 2027;
pub(crate) const IDC_UPDATE_CHECK: usize = 2026;
pub(crate) const IDC_MOVE_MCP: usize = 2022;
pub(crate) const IDC_MCP_SHOW: usize = 2023;
pub(crate) const IDC_SETTINGS_TAB: usize = 2030;
pub(crate) const IDC_KB_SHOW: usize = 2013;
pub(crate) const IDC_HINT_SHOW: usize = 2014;
pub(crate) const IDC_HINT_TEXT: usize = 2015;
pub(crate) const IDC_COLOR_BTN: usize = 2016;
pub(crate) const IDC_COLOR_SWATCH: usize = 2017;
pub(crate) const INFINITE: u32 = Threading::INFINITE;
// MCP 連携のアプリ内メッセージ (WM_APP + 0x50〜)。ワーカー／監視
// スレッドから UI スレッドへ結果や状態変化を伝えるのに使う
pub(crate) const WM_MCP_CHILD_EXITED: u32 = Wam::WM_APP + 0x50;
pub(crate) const WM_MCP_INSTALL_CHECKED: u32 = Wam::WM_APP + 0x51;
pub(crate) const WM_MCP_INSTALL_DONE: u32 = Wam::WM_APP + 0x52;
pub(crate) const WM_MCP_SYNC_DISPLAY: u32 = Wam::WM_APP + 0x55;
pub(crate) const WM_UPDATE_CHECKED: u32 = Wam::WM_APP + 0x53;
pub(crate) const WM_UPDATE_DOWNLOADED: u32 = Wam::WM_APP + 0x54;
pub(crate) const WM_CTLCOLORSTATIC: u32 = Wam::WM_CTLCOLORSTATIC;
pub(crate) const WM_COMMAND: u32 = Wam::WM_COMMAND;
pub(crate) const WM_SETFONT: u32 = Wam::WM_SETFONT;
pub(crate) const BM_GETCHECK: u32 = Wam::BM_GETCHECK;
pub(crate) const BM_SETCHECK: u32 = Wam::BM_SETCHECK;
pub(crate) const WS_CHILD: u32 = Wam::WS_CHILD;
pub(crate) const WS_VISIBLE: u32 = Wam::WS_VISIBLE;
pub(crate) const WS_GROUP: u32 = Wam::WS_GROUP;
pub(crate) const BS_AUTOCHECKBOX: u32 = Wam::BS_AUTOCHECKBOX as u32;
pub(crate) const BS_AUTORADIOBUTTON: u32 = Wam::BS_AUTORADIOBUTTON as u32;

pub(crate) const WS_CAPTION: u32 = Wam::WS_CAPTION;
pub(crate) const WS_SYSMENU: u32 = Wam::WS_SYSMENU;
pub(crate) const SW_SHOW: i32 = Wam::SW_SHOW;
pub(crate) const WM_CLOSE: u32 = Wam::WM_CLOSE;
pub(crate) const PT_MOUSE: u32 = Wam::PT_MOUSE as u32;
pub(crate) const DT_LEFT: u32 = Gdi::DT_LEFT;
pub(crate) const DT_WORDBREAK: u32 = Gdi::DT_WORDBREAK;
