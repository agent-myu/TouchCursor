//! トレイアイコン (main.rs から機械的に分割。振る舞い変更なし)

use std::ffi::c_void;
use crate::ffi::{
    AppendMenuW,
    BitmapHdr,
    CloseHandle,
    CreateCompatibleDC,
    CreateIconFromResourceEx,
    CreateIconIndirect,
    CreatePopupMenu,
    DeleteDC,
    DeleteObject,
    DestroyMenu,
    DestroyWindow,
    DrawIconEx,
    GetCurrentProcess,
    GetCursorPos,
    GetIconInfo,
    GetObjectW,
    GetTokenInformation,
    Hwnd,
    IDI_APPLICATION,
    IconInfo,
    LoadIconW,
    MENU_CALIB,
    MENU_MCP_START,
    MENU_MCP_STOP,
    MENU_QUIT,
    MENU_SETTINGS,
    MENU_UPDATE,
    NIF_ICON,
    NIF_MESSAGE,
    NIF_TIP,
    NIM_MODIFY,
    NotifyIconDataW,
    OpenProcessToken,
    Point,
    SelectObject,
    SetForegroundWindow,
    Shell_NotifyIconW,
    TPM_BOTTOMALIGN,
    TPM_RETURNCMD,
    TPM_RIGHTALIGN,
    TrackPopupMenu,
    WM_TRAYICON,

    DI_NORMAL,
    MF_DISABLED,
    MF_GRAYED,
    MF_SEPARATOR,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
};
use crate::state::{Mode, STATE, state};
use crate::mcp::{launch_mcp, stop_mcp};
use crate::updater::{check_update};
use crate::ui::{wide};
use crate::settings_ui::{open_settings};
use crate::calib::{open_calibration};
// ---------- アイコン ----------
// 状態別アイコン (オン=オレンジ / オフ=グレー / 更新中=青)
pub(crate) static ICON_ON: &[u8] = include_bytes!("../assets/icon.ico");
pub(crate) static ICON_OFF: &[u8] = include_bytes!("../assets/icon-off.ico");
pub(crate) static ICON_UPD: &[u8] = include_bytes!("../assets/icon-updating.ico");

/// .ico バイト列から一番大きいエントリを選んで HICON 化する。
pub(crate) fn load_ico(data: &[u8]) -> isize {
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

/// このプロセスが管理者権限で動いているか (TokenElevation)
pub(crate) fn is_elevated() -> bool {
    unsafe {
        let mut token: isize = 0;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elev: u32 = 0;
        let mut ret: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION,
            &mut elev as *mut u32 as *mut c_void,
            4,
            &mut ret,
        );
        CloseHandle(token);
        ok != 0 && elev != 0
    }
}

/// アイコンの右下に UAC シールドを重ねた複製を作る (管理者で起動中用)
pub(crate) fn add_shield_badge(icon: isize) -> isize {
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
        DrawIconEx(dc, w - sz, h - sz, shield, sz, sz, 0, 0, DI_NORMAL);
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
/// アップデート確認・ダウンロードの実行中は、パッド切替や
/// MCP の開始／終了で差し替えられても青アイコンのままにする
fn tray_icon_handle() -> isize {
    unsafe {
        if STATE.is_some() {
            let st = state();
            if crate::updater::update_busy() {
                return st.icon_upd;
            }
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
pub(crate) fn tray_modify_icon(hwnd: Hwnd, hicon: isize) {
    if hicon == 0 {
        return;
    }
    let mut nid = tray_data(hwnd);
    nid.flags = NIF_ICON;
    nid.hicon = hicon;
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut nid) };
}

/// 現在のモードに合ったトレイアイコンへ戻す。
pub(crate) fn refresh_tray_icon(hwnd: Hwnd) {
    tray_modify_icon(hwnd, tray_icon_handle());
}

// ---------- トレイアイコン ----------
pub(crate) fn tray_data(hwnd: Hwnd) -> NotifyIconDataW {
    let mut tip = [0u16; 128];
    let label = if state().mcp_active {
        "TouchCursor (MCP Companion)"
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

pub(crate) fn tray_menu(hwnd: Hwnd) {
    unsafe {
        let menu = CreatePopupMenu();
        // 先頭に現行バージョンを表示する (押せない項目)。
        // パッドの表示/非表示はメニューから外した (ホットキーと
        // トレイアイコンの左クリックで足りるため)
        let ver_label = wide(&format!("TouchCursor v{}", env!("CARGO_PKG_VERSION")));
        AppendMenuW(menu, MF_DISABLED | MF_GRAYED, 0, ver_label.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null()); // セパレータ
        if state().mcp_active {
            AppendMenuW(menu, 0, MENU_MCP_STOP, wide("MCPを終了").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        } else {
            AppendMenuW(menu, 0, MENU_MCP_START, wide("MCPを開始").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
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
