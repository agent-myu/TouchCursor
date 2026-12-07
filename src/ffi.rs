//! Win32 FFI (定数・構造体・extern 宣言) (main.rs から機械的に分割。振る舞い変更なし)

use std::ffi::c_void;


pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub(crate) type Hwnd = isize;
pub(crate) type Hinstance = isize;
pub(crate) type Lresult = isize;

pub(crate) const WM_DESTROY: u32 = 0x0002;
pub(crate) const WM_PAINT: u32 = 0x000F;
pub(crate) const WM_LBUTTONUP: u32 = 0x0202;
pub(crate) const WM_RBUTTONUP: u32 = 0x0205;
pub(crate) const WM_CONTEXTMENU: u32 = 0x007B;
pub(crate) const WM_POINTERUPDATE: u32 = 0x0245;
pub(crate) const WM_POINTERDOWN: u32 = 0x0246;
pub(crate) const WM_POINTERUP: u32 = 0x0247;
pub(crate) const PT_TOUCH: u32 = 2;
pub(crate) const WM_HOTKEY: u32 = 0x0312;
// システムカーソル
pub(crate) const WM_TIMER: u32 = 0x0113;
pub(crate) const WM_TRAYICON: u32 = 0x0401;

pub(crate) const WS_POPUP: u32 = 0x8000_0000;
pub(crate) const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub(crate) const WS_EX_LAYERED: u32 = 0x0008_0000;
pub(crate) const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
pub(crate) const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;


pub(crate) const INPUT_MOUSE: u32 = 0;
pub(crate) const MOUSEEVENTF_MOVE: u32 = 0x0001;
pub(crate) const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
pub(crate) const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
pub(crate) const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
pub(crate) const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
pub(crate) const MOUSEEVENTF_WHEEL: u32 = 0x0800;
pub(crate) const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;
pub(crate) const WHEEL_DELTA: i32 = 120;

pub(crate) const MOD_ALT: u32 = 0x0001;
pub(crate) const MOD_CONTROL: u32 = 0x0002;
pub(crate) const VK_P: i32 = 0x50;
pub(crate) const VK_Q: i32 = 0x51;
pub(crate) const HOTKEY_TOGGLE: i32 = 1;
pub(crate) const HOTKEY_QUIT: i32 = 2;

pub(crate) const SW_HIDE: i32 = 0;
pub(crate) const SW_SHOWNOACTIVATE: i32 = 4;
pub(crate) const SWP_NOACTIVATE: u32 = 0x0010;
pub(crate) const HWND_TOPMOST: Hwnd = -1;
pub(crate) const IDC_ARROW: usize = 32512;
pub(crate) const IDI_APPLICATION: usize = 32512;
pub(crate) const DT_CENTER: u32 = 0x0000_0001;
pub(crate) const DT_VCENTER: u32 = 0x0000_0004;
pub(crate) const DT_SINGLELINE: u32 = 0x0000_0020;
pub(crate) const TRANSPARENT_BK: i32 = 1;

pub(crate) const NIM_ADD: u32 = 0;
pub(crate) const NIM_MODIFY: u32 = 1;
pub(crate) const NIM_DELETE: u32 = 2;
pub(crate) const NIF_MESSAGE: u32 = 0x0000_0001;
pub(crate) const NIF_ICON: u32 = 0x0000_0002;
pub(crate) const NIF_TIP: u32 = 0x0000_0004;
pub(crate) const TPM_RETURNCMD: u32 = 0x0100;
pub(crate) const TPM_RIGHTALIGN: u32 = 0x0008;
pub(crate) const TPM_BOTTOMALIGN: u32 = 0x0020;
pub(crate) const MENU_QUIT: usize = 1002;
pub(crate) const MENU_UPDATE: usize = 1003;
pub(crate) const MENU_CALIB: usize = 1004;
pub(crate) const MENU_SETTINGS: usize = 1005;
pub(crate) const MENU_MCP_STOP: usize = 1006;
pub(crate) const MENU_MCP_START: usize = 1007;

pub(crate) const MB_OK: u32 = 0x0000_0000;
pub(crate) const MB_OKCANCEL: u32 = 0x0000_0001;
pub(crate) const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub(crate) const IDOK: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Point {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Rect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}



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

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Input {
    pub(crate) type_: u32,
    pub(crate) _align: u32,
    pub(crate) mi: MouseInput,
}

#[repr(C)]
pub(crate) struct PaintStruct {
    pub(crate) hdc: isize,
    pub(crate) f_erase: i32,
    pub(crate) rc_paint: Rect,
    pub(crate) f_restore: i32,
    pub(crate) f_inc_update: i32,
    pub(crate) rgb_reserved: [u8; 32],
}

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

#[repr(C)]
pub(crate) struct BitmapInfo {
    pub(crate) header: BitmapInfoHeader,
    pub(crate) colors: [u32; 1],
}

#[repr(C)]
pub(crate) struct BlendFunction {
    pub(crate) blend_op: u8,
    pub(crate) blend_flags: u8,
    pub(crate) source_constant_alpha: u8,
    pub(crate) alpha_format: u8,
}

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

#[link(name = "user32")]
extern "system" {
    pub(crate) fn GetModuleHandleW(name: *const u16) -> Hinstance;
    pub(crate) fn RegisterClassW(wc: *const WndClassW) -> u16;
    pub(crate) fn CreateWindowExW(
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
    pub(crate) fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult;
    pub(crate) fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    pub(crate) fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    pub(crate) fn TranslateMessage(msg: *const Msg) -> i32;
    pub(crate) fn DispatchMessageW(msg: *const Msg) -> Lresult;
    pub(crate) fn PostQuitMessage(code: i32);
    pub(crate) fn PostMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> i32;
    pub(crate) fn DestroyWindow(hwnd: Hwnd) -> i32;
    pub(crate) fn SetWindowPos(hwnd: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub(crate) fn GetSystemMetrics(index: i32) -> i32;
    pub(crate) fn GetDpiForSystem() -> u32;
    pub(crate) fn GetSysColor(index: i32) -> u32;
    pub(crate) fn SystemParametersInfoW(action: u32, ui_param: u32, pv: *mut c_void, win_ini: u32) -> i32;
    pub(crate) fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    pub(crate) fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
    pub(crate) fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    pub(crate) fn FrameRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    pub(crate) fn GetPointerInfo(pointer_id: u32, info: *mut PointerInfo) -> i32;
    pub(crate) fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    pub(crate) fn LoadCursorW(instance: Hinstance, name: usize) -> isize;
    pub(crate) fn LoadIconW(instance: Hinstance, name: usize) -> isize;
    pub(crate) fn CreateIconFromResourceEx(res: *const u8, size: u32, is_icon: i32, version: u32, cx: i32, cy: i32, flags: u32) -> isize;
    pub(crate) fn GetIconInfo(icon: isize, info: *mut IconInfo) -> i32;
    pub(crate) fn CreateIconIndirect(info: *const IconInfo) -> isize;
    pub(crate) fn DrawIconEx(hdc: isize, x: i32, y: i32, icon: isize, cx: i32, cy: i32, step: u32, flicker: isize, flags: u32) -> i32;
    pub(crate) fn GetCurrentProcess() -> isize;
    pub(crate) fn RegisterHotKey(hwnd: Hwnd, id: i32, mods: u32, vk: u32) -> i32;
    pub(crate) fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> i32;
    pub(crate) fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    pub(crate) fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> isize;
    pub(crate) fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
    pub(crate) fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    pub(crate) fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
    pub(crate) fn GetTickCount64() -> u64;
    pub(crate) fn Sleep(ms: u32);
    pub(crate) fn SetTimer(hwnd: Hwnd, id: usize, elapse: u32, proc: isize) -> usize;
    pub(crate) fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    pub(crate) fn CreatePopupMenu() -> isize;
    pub(crate) fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    pub(crate) fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Hwnd, rect: *const Rect) -> i32;
    pub(crate) fn DestroyMenu(menu: isize) -> i32;
    pub(crate) fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    pub(crate) fn GetCursorPos(pt: *mut Point) -> i32;
    pub(crate) fn ScreenToClient(hwnd: Hwnd, pt: *mut Point) -> i32;
    pub(crate) fn GetDesktopWindow() -> Hwnd;
    pub(crate) fn SetWindowRgn(hwnd: Hwnd, rgn: isize, redraw: i32) -> i32;
    pub(crate) fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, typ: u32) -> i32;
    pub(crate) fn DrawTextW(hdc: isize, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    pub(crate) fn UpdateLayeredWindow(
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
    pub(crate) fn Shell_NotifyIconW(msg: u32, data: *mut NotifyIconDataW) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub(crate) fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> isize;
    pub(crate) fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    pub(crate) fn CloseHandle(handle: isize) -> i32;
    pub(crate) fn GetLastError() -> u32;
    pub(crate) fn GetModuleFileNameW(module: isize, buf: *mut u16, size: u32) -> u32;
    pub(crate) fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    pub(crate) fn GetExitCodeProcess(handle: isize, code: *mut u32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub(crate) fn SendMessageW(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult;
    pub(crate) fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub(crate) fn GetStockObject(obj: i32) -> isize;
}

#[link(name = "advapi32")]
extern "system" {
    pub(crate) fn RegOpenKeyExW(key: isize, sub: *const u16, opts: u32, sam: u32, result: *mut isize) -> i32;
    pub(crate) fn RegSetValueExW(key: isize, name: *const u16, res: u32, typ: u32, data: *const u8, cb: u32) -> i32;
    pub(crate) fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
    pub(crate) fn RegCloseKey(key: isize) -> i32;
    pub(crate) fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32;
    pub(crate) fn GetTokenInformation(token: isize, class: u32, info: *mut c_void, len: u32, ret_len: *mut u32) -> i32;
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

#[link(name = "shell32")]
extern "system" {
    pub(crate) fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32;
    pub(crate) fn ShellExecuteW(hwnd: Hwnd, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
    pub(crate) fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: isize, path: *mut *mut u16) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub(crate) fn GetObjectW(obj: isize, size: i32, buf: *mut c_void) -> i32;
    pub(crate) fn SetBkColor(hdc: isize, color: u32) -> u32;
    pub(crate) fn GetTextExtentPoint32W(hdc: isize, text: *const u16, len: i32, size: *mut TextSize) -> i32;
    pub(crate) fn CreateSolidBrush(color: u32) -> isize;
    pub(crate) fn FillRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    pub(crate) fn DeleteObject(obj: isize) -> i32;
    pub(crate) fn SetBkMode(hdc: isize, mode: i32) -> i32;
    pub(crate) fn SetTextColor(hdc: isize, color: u32) -> u32;
    pub(crate) fn CreateFontW(
        h: i32, w: i32, esc: i32, ori: i32, weight: i32,
        italic: u32, underline: u32, strike: u32, charset: u32,
        out_prec: u32, clip_prec: u32, quality: u32, pitch: u32,
        face: *const u16,
    ) -> isize;
    pub(crate) fn SelectObject(hdc: isize, obj: isize) -> isize;
    pub(crate) fn CreateRectRgn(x1: i32, y1: i32, x2: i32, y2: i32) -> isize;
    pub(crate) fn CombineRgn(dst: isize, src1: isize, src2: isize, mode: i32) -> i32;
    pub(crate) fn CreateCompatibleDC(hdc: isize) -> isize;
    pub(crate) fn CreateDIBSection(
        hdc: isize,
        bmi: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: isize,
        offset: u32,
    ) -> isize;
    pub(crate) fn DeleteDC(hdc: isize) -> i32;
}

pub(crate) const ULW_ALPHA: u32 = 0x0000_0002;
pub(crate) const AC_SRC_OVER: u8 = 0;
pub(crate) const AC_SRC_ALPHA: u8 = 1;

pub(crate) const RGN_DIFF: i32 = 3;

#[repr(C)]
#[derive(Default)]
pub(crate) struct TextSize {
    pub(crate) cx: i32,
    pub(crate) cy: i32,
}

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

#[link(name = "comdlg32")]
extern "system" {
    pub(crate) fn ChooseColorW(cc: *mut ChooseColorW) -> i32;
    pub(crate) fn ChooseFontW(cf: *mut ChooseFontW) -> i32;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Guid {
    pub(crate) d1: u32,
    pub(crate) d2: u16,
    pub(crate) d3: u16,
    pub(crate) d4: [u8; 8],
}

// タッチキーボード表示用の COM (UIHostNoLaunch / ITipInvocation)

#[link(name = "ole32")]
extern "system" {
    pub(crate) fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    pub(crate) fn CoCreateInstance(clsid: *const Guid, outer: *mut c_void, ctx: u32, iid: *const Guid, out: *mut *mut c_void) -> i32;
    pub(crate) fn CoUninitialize();
    pub(crate) fn CoTaskMemFree(ptr: *mut c_void);
}

// ---------- 設定ウィンドウ用の追加 FFI (タブ / テーマ / DWM) ----------
pub(crate) const WM_ERASEBKGND: u32 = 0x0014;
pub(crate) const WM_SETTINGCHANGE: u32 = 0x001A;
pub(crate) const WM_DISPLAYCHANGE: u32 = 0x007E;
pub(crate) const WM_NOTIFY: u32 = 0x004E;
pub(crate) const WM_CTLCOLOREDIT: u32 = 0x0133;
pub(crate) const WM_CTLCOLORBTN: u32 = 0x0135;
pub(crate) const TCM_INSERTITEMW: u32 = 0x133E;
pub(crate) const TCM_GETCURSEL: u32 = 0x130B;
pub(crate) const TCIF_TEXT: u32 = 0x0001;
pub(crate) const TCN_SELCHANGE: i32 = -551;
pub(crate) const ICC_TAB_CLASSES: u32 = 0x0000_0008;
pub(crate) const SPI_GETWORKAREA: u32 = 0x0030;
pub(crate) const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
pub(crate) const COLOR_WINDOW: i32 = 5;
pub(crate) const COLOR_WINDOWTEXT: i32 = 8;
pub(crate) const KEY_READ: u32 = 0x0002_0019;
pub(crate) const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
pub(crate) const KEY_SET_VALUE: u32 = 0x0002;
pub(crate) const REG_SZ: u32 = 1;
pub(crate) const ERROR_ALREADY_EXISTS: u32 = 183;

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

#[repr(C)]
pub(crate) struct NmHdr {
    pub(crate) hwnd_from: Hwnd,
    pub(crate) id_from: usize,
    pub(crate) code: u32,
}

#[repr(C)]
pub(crate) struct InitCommonControlsExArg {
    pub(crate) size: u32,
    pub(crate) icc: u32,
}

#[link(name = "comctl32")]
extern "system" {
    pub(crate) fn InitCommonControlsEx(arg: *const InitCommonControlsExArg) -> i32;
}

#[link(name = "uxtheme")]
extern "system" {
    pub(crate) fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id: *const u16) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub(crate) fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub(crate) fn RegQueryValueExW(key: isize, name: *const u16, res: *mut u32, typ: *mut u32, data: *mut u8, len: *mut u32) -> i32;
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
pub(crate) const SYNCHRONIZE: u32 = 0x0010_0000;
pub(crate) const INFINITE: u32 = 0xFFFF_FFFF;
// MCP 連携のアプリ内メッセージ (WM_APP + 0x50〜)。ワーカー／監視
// スレッドから UI スレッドへ結果や状態変化を伝えるのに使う
pub(crate) const WM_MCP_CHILD_EXITED: u32 = 0x8050;
pub(crate) const WM_MCP_INSTALL_CHECKED: u32 = 0x8051;
pub(crate) const WM_MCP_INSTALL_DONE: u32 = 0x8052;
pub(crate) const WM_MCP_SYNC_DISPLAY: u32 = 0x8055;
pub(crate) const WM_UPDATE_CHECKED: u32 = 0x8053;
pub(crate) const WM_UPDATE_DOWNLOADED: u32 = 0x8054;
pub(crate) const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub(crate) const WM_COMMAND: u32 = 0x0111;
pub(crate) const WM_SETFONT: u32 = 0x0030;
pub(crate) const BM_GETCHECK: u32 = 0x00F0;
pub(crate) const BM_SETCHECK: u32 = 0x00F1;
pub(crate) const WS_CHILD: u32 = 0x4000_0000;
pub(crate) const WS_VISIBLE: u32 = 0x1000_0000;
pub(crate) const WS_GROUP: u32 = 0x0002_0000;
pub(crate) const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
pub(crate) const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;

pub(crate) const WS_CAPTION: u32 = 0x00C0_0000;
pub(crate) const WS_SYSMENU: u32 = 0x0008_0000;
pub(crate) const SW_SHOW: i32 = 5;
pub(crate) const WM_CLOSE: u32 = 0x0010;
pub(crate) const PT_MOUSE: u32 = 4;
pub(crate) const DT_LEFT: u32 = 0x0000;
pub(crate) const DT_WORDBREAK: u32 = 0x0010;
