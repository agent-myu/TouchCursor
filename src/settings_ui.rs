//! 設定ウィンドウ： 基本／パッド／MCP の3タブと、設定の読み書き・
//! テーマ追随を受け持つ

use std::ffi::c_void;
use crate::ffi::{
    BS_AUTOCHECKBOX,
    BS_AUTORADIOBUTTON,
    CUSTOM_COLORS,
    ChooseColorW,
    ChooseFontW,
    CreateFontW,
    CreateSolidBrush,
    CreateWindowExW,
    DefWindowProcW,
    DeleteObject,
    DestroyWindow,
    EnableWindow,
    FillRect,
    GetClientRect,
    GetDpiForSystem,
    GetModuleHandleW,
    GetWindowTextW,
    Hwnd,
    ICC_TAB_CLASSES,
    IDC_ARROW,
    IDC_AUTOSTART,
    IDC_CLOSE_BTN,
    IDC_COLOR_BTN,
    IDC_COLOR_SWATCH,
    IDC_FONT_BTN,
    IDC_HINT_SHOW,
    IDC_HINT_TEXT,
    IDC_KB_SHOW,
    IDC_MCP_APP_STATUS,
    IDC_MCP_AUTOSTART,
    IDC_MCP_INSTALL,
    IDC_MCP_RESTART,
    IDC_MCP_SHOW,
    IDC_MCP_STATUS,
    IDC_MOVE_HINT,
    IDC_MOVE_KB,
    IDC_MOVE_MCP,
    IDC_SAVE,
    IDC_SCOPE_ADMIN,
    IDC_SCOPE_USER,
    IDC_SETTINGS_TAB,
    IDC_SHORTCUT_CHK,
    IDC_STARTPAD,
    IDC_TASKBAR_SETTINGS,
    IDC_UPDATE_CHECK,
    InitCommonControlsEx,
    InitCommonControlsExArg,
    InvalidateRect,
    LoadCursorW,
    LogFontW,
    Lresult,
    MessageBoxW,
    NmHdr,
    Rect,
    RegisterClassW,
    SPI_GETWORKAREA,
    SW_HIDE,
    SW_SHOW,
    SendMessageW,
    SetBkColor,
    SetForegroundWindow,
    SetTextColor,
    SetWindowTextW,
    SetWindowTheme,
    ShellExecuteW,
    ShowWindow,
    SystemParametersInfoW,
    TCIF_TEXT,
    TCM_GETCURSEL,
    TCM_INSERTITEMW,
    TCN_SELCHANGE,
    TcItemW,
    WM_CLOSE,
    WM_COMMAND,
    WM_MCP_CHILD_EXITED,
    WM_MCP_SYNC_DISPLAY,
    WM_CTLCOLORBTN,
    WM_CTLCOLOREDIT,
    WM_CTLCOLORSTATIC,
    WM_DESTROY,
    WM_ERASEBKGND,
    WM_NOTIFY,
    WM_SETTINGCHANGE,
    WS_CAPTION,
    WS_GROUP,
    WS_SYSMENU,
    WndClassW,

    CC_FULLOPEN,
    CC_RGBINIT,
    CF_INITTOLOGFONTSTRUCT,
    CF_SCREENFONTS,
    ES_AUTOHSCROLL,
    MB_ICONERROR,
    WS_BORDER,
};
use crate::state::{Mode, save_settings, state};
use crate::install::{apply_autostart, create_desktop_shortcut, shortcut_path};
use crate::pad::{render_overlay, set_mode, swap_rb};
use crate::mcp::{install_mcp, refresh_mcp_status, restart_mcp, sync_install_display};
use crate::updater::{check_update, sync_update_button};
use crate::ui::{
    get_check,
    make_control,
    set_check,
    set_dark_titlebar,
    system_dark_mode,
    theme_colors,
    wide,
};
// ---------- 設定ウィンドウ ----------
// 起動まわりの設定だけを扱う小さなウィンドウ (通常のコントロールで作る。
// パッドは止めない: パッド経由のクリックでそのまま操作できる)

static mut SETTINGS_HWND: Hwnd = 0;

/// 設定画面のハンドル (開いていなければ 0)。他のモジュールが
/// 表示の追いつき通知を送るために使う
pub(crate) fn settings_hwnd() -> Hwnd {
    unsafe { SETTINGS_HWND }
}

struct SettingsUi {
    pub(crate) tab: Hwnd,
    pub(crate) basic: Vec<Hwnd>,
    pub(crate) pad: Vec<Hwnd>,
    pub(crate) mcp: Vec<Hwnd>,
    pub(crate) btn_save: Hwnd,
    pub(crate) btn_close: Hwnd,
    pub(crate) dark: bool,
    pub(crate) bg_color: u32,
    pub(crate) text_color: u32,
    pub(crate) bg_brush: isize,
    pub(crate) chk_shortcut: Hwnd,
    pub(crate) chk_kb_show: Hwnd,
    pub(crate) chk_hint_show: Hwnd,
    pub(crate) chk_mcp_show: Hwnd,
    pub(crate) edit_text: Hwnd,
    pub(crate) swatch: Hwnd,
    pub(crate) color_rgb: u32,
    pub(crate) color_brush: isize,
    pub(crate) font_face: String,
    pub(crate) font_pt: u32,
    pub(crate) font_bold: bool,
    pub(crate) font_italic: bool,
    pub(crate) chk_autostart: Hwnd,
    pub(crate) radio_user: Hwnd,
    pub(crate) radio_admin: Hwnd,
    pub(crate) chk_startpad: Hwnd,
    pub(crate) chk_mcp_autostart: Hwnd,
    pub(crate) font: isize,
}
static mut SETTINGS_UI: Option<SettingsUi> = None;
pub(crate) static mut SETTINGS_MAIN: Hwnd = 0;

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

pub(crate) fn open_settings(main: Hwnd) {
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
        let edit_text = make_control(hwnd, "EDIT", "", WS_BORDER | ES_AUTOHSCROLL, sc(64), sc(cy + 138), sc(436), sc(26), IDC_HINT_TEXT, ui_font);
        pad.push(edit_text);
        pad.push(make_control(hwnd, "BUTTON", "文字の色", 0, sc(16), sc(cy + 172), sc(110), sc(28), IDC_COLOR_BTN, ui_font));
        let swatch = make_control(hwnd, "STATIC", "", 0, sc(134), sc(cy + 172), sc(36), sc(28), IDC_COLOR_SWATCH, ui_font);
        pad.push(swatch);
        pad.push(make_control(hwnd, "BUTTON", "フォント", 0, sc(196), sc(cy + 172), sc(110), sc(28), IDC_FONT_BTN, ui_font));
        // MCP呼び出しパッドはパッドの要素 (キーボードボタン・ヘルプと同列)
        // なので、その設定は MCP タブではなくパッドタブの3番目のグループに置く
        let chk_mcp_show = make_control(hwnd, "BUTTON", "MCP呼び出しパッドを表示する", BS_AUTOCHECKBOX, sc(16), sc(cy + 212), sc(484), sc(24), IDC_MCP_SHOW, ui_font);
        pad.push(chk_mcp_show);
        pad.push(make_control(hwnd, "BUTTON", "表示位置を調整", 0, sc(36), sc(cy + 242), sc(180), sc(28), IDC_MOVE_MCP, ui_font));
        // --- MCPタブ ---
        // ブリッジ連携の設定だけをこのタブに集約する
        mcp.push(make_control(hwnd, "STATIC", "MCP連携", 0, sc(16), sc(cy), sc(460), sc(18), 0, ui_font));
        mcp.push(make_control(hwnd, "STATIC", "", 0, sc(16), sc(cy + 26), sc(300), sc(26), IDC_MCP_STATUS, ui_font));
        mcp.push(make_control(hwnd, "BUTTON", "インストール", 0, sc(332), sc(cy + 22), sc(168), sc(30), IDC_MCP_INSTALL, ui_font));
        mcp.push(make_control(hwnd, "STATIC", "", 0, sc(16), sc(cy + 64), sc(300), sc(26), IDC_MCP_APP_STATUS, ui_font));
        mcp.push(make_control(hwnd, "BUTTON", "起動", 0, sc(332), sc(cy + 60), sc(168), sc(30), IDC_MCP_RESTART, ui_font));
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
        sync_update_button(hwnd);
        // 導入の実行中に開き直した場合は、進捗表示とボタンの
        // 無効化を実態に合わせる
        sync_install_display();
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

/// 設定を実態へ適用する。自動起動の登録に失敗したら false
/// (呼び出し側は、位置調整など保存を前提にする操作を中止する)
fn settings_save(hwnd: Hwnd) -> bool {
    use touch_cursor::logic::Autostart;
    let Some(ui) = (unsafe { SETTINGS_UI.as_ref() }) else {
        return false;
    };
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
            MessageBoxW(hwnd, text.as_ptr(), cap.as_ptr(), MB_ICONERROR);
        }
        return false;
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
    true
}

pub(crate) unsafe extern "system" fn settings_wndproc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> Lresult {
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
                // モーダルダイアログを開く間は SETTINGS_UI の借用を
                // 手放す (ダイアログのメッセージループで wndproc が
                // 再入し、同時借用になり得るため)。必要な値は先に
                // ローカルへコピーし、結果は借り直して書き戻す
                let cur_rgb = match unsafe { SETTINGS_UI.as_ref() } {
                    Some(ui) => ui.color_rgb,
                    None => return 0,
                };
                let mut cc = ChooseColorW {
                    size: std::mem::size_of::<ChooseColorW>() as u32,
                    owner: hwnd,
                    instance: 0,
                    rgb_result: swap_rb(cur_rgb),
                    custom_colors: unsafe { CUSTOM_COLORS.as_mut_ptr() },
                    flags: CC_RGBINIT | CC_FULLOPEN,
                    custom_data: 0,
                    hook: 0,
                    template_name: std::ptr::null(),
                };
                if unsafe { ChooseColorW(&mut cc) } != 0 {
                    if let Some(ui) = unsafe { SETTINGS_UI.as_mut() } {
                        ui.color_rgb = swap_rb(cc.rgb_result);
                        unsafe {
                            if ui.color_brush != 0 {
                                DeleteObject(ui.color_brush);
                            }
                            ui.color_brush = CreateSolidBrush(cc.rgb_result);
                            let swatch = ui.swatch;
                            InvalidateRect(swatch, std::ptr::null(), 1);
                        }
                    }
                }
                return 0;
            }
            if id == IDC_FONT_BTN {
                // 色と同じく、ダイアログの間は借用を手放す
                let (font_pt, font_bold, font_italic, font_face) =
                    match unsafe { SETTINGS_UI.as_ref() } {
                        Some(ui) => (ui.font_pt, ui.font_bold, ui.font_italic, ui.font_face.clone()),
                        None => return 0,
                    };
                let mut lf = LogFontW::default();
                let dpi = unsafe { GetDpiForSystem() } as i32;
                lf.height = -((font_pt as i32 * dpi + 36) / 72);
                lf.weight = if font_bold { 700 } else { 400 };
                lf.italic = if font_italic { 1 } else { 0 };
                for (i, u) in font_face.encode_utf16().take(31).enumerate() {
                    lf.face_name[i] = u;
                }
                let mut cf = ChooseFontW {
                    size: std::mem::size_of::<ChooseFontW>() as u32,
                    owner: hwnd,
                    hdc: 0,
                    logfont: &mut lf,
                    point_size: 0,
                    flags: CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT,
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
                    if let Some(ui) = unsafe { SETTINGS_UI.as_mut() } {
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
                // 非表示の要素は移動と同時に表示をオンにする。
                // 保存に失敗したら (自動起動の登録失敗など) 移動
                // モードへは入らず、設定画面に留まる
                if !settings_save(hwnd) {
                    return 0;
                }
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
                // バックグラウンドで進み、結果は本体窓が
                // WM_MCP_INSTALL_* で受ける (設定画面は表示の
                // 追いつきだけを WM_MCP_SYNC_DISPLAY で受ける)
                let main = unsafe { SETTINGS_MAIN };
                if main != 0 {
                    install_mcp(main);
                }
            }
            if id == IDC_MCP_RESTART {
                let main = unsafe { SETTINGS_MAIN };
                if main != 0 {
                    restart_mcp(main);
                    refresh_mcp_status(hwnd);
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
        WM_MCP_CHILD_EXITED => {
            // 本体窓からの転送：MCP の子が終わったので表示を追いつかせる
            refresh_mcp_status(hwnd);
            0
        }
        WM_MCP_SYNC_DISPLAY => {
            // 本体窓側で導入の進捗や MCP の状態が変わったので、
            // 表示を実態へ合わせる (実処理は本体窓側が持つ)
            sync_install_display();
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            // 導入の実行中に閉じても、処理は本体窓側で続く
            // (版の記録と完了通知は本体窓が受ける)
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
