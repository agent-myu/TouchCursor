//! テーマと共通部品 (main.rs から機械的に分割。振る舞い変更なし)

use std::ffi::c_void;
use crate::ffi::{
    BM_GETCHECK,
    BM_SETCHECK,
    COLOR_WINDOW,
    COLOR_WINDOWTEXT,
    CreateWindowExW,
    DWMWA_USE_IMMERSIVE_DARK_MODE,
    DwmSetWindowAttribute,
    GetModuleHandleW,
    GetStockObject,
    GetSysColor,
    HKEY_CURRENT_USER,
    Hwnd,
    KEY_READ,
    MB_ICONINFORMATION,
    MessageBoxW,
    RegCloseKey,
    RegOpenKeyExW,
    RegQueryValueExW,
    SendMessageW,
    WM_SETFONT,
    WS_CHILD,
    WS_VISIBLE,
};
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(crate) fn msgbox(hwnd: Hwnd, text: &str, typ: u32) -> i32 {
    unsafe {
        MessageBoxW(hwnd, wide(text).as_ptr(), wide("TouchCursor").as_ptr(), typ | MB_ICONINFORMATION)
    }
}

/// Windows のアプリテーマがダークかどうか
/// (HKCU\...\Themes\Personalize の AppsUseLightTheme、0 = ダーク)。
/// 読めなければライト扱い
pub(crate) fn system_dark_mode() -> bool {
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
pub(crate) fn theme_colors(dark: bool) -> (u32, u32) {
    if dark {
        (0x0020_2020, 0x00FF_FFFF) // 背景 #202020 / 文字 白
    } else {
        unsafe { (GetSysColor(COLOR_WINDOW), GetSysColor(COLOR_WINDOWTEXT)) }
    }
}

/// タイトルバーを OS テーマに合わせる (古い Windows では失敗するが無視)
pub(crate) fn set_dark_titlebar(hwnd: Hwnd, dark: bool) {
    let v: i32 = if dark { 1 } else { 0 };
    unsafe {
        DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &v as *const i32 as *const c_void, 4);
    }
}

/// コントロールを作る。font は呼び出し側 (設定/キャリブレーション) が
/// DPI スケールして作ったフォントで、窓ごとに所有する (共有グローバルは
/// 両窓の同時開閉で干渉するため廃止)。0 ならシステム既定を使う
pub(crate) fn make_control(parent: Hwnd, class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32, id: usize, font: isize) -> Hwnd {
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

pub(crate) fn set_check(hwnd: Hwnd, on: bool) {
    unsafe {
        SendMessageW(hwnd, BM_SETCHECK, if on { 1 } else { 0 }, 0);
    }
}

pub(crate) fn get_check(hwnd: Hwnd) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, 0, 0) == 1 }
}
