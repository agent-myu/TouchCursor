#![windows_subsystem = "windows"]
// TouchCursor — 仕様は SPEC.md、純粋ロジックと単体テストは src/logic.rs
// - トレイアイコン常駐、タップでパッド表示/隠す
// - パッド: ドラッグ=相対カーソル移動(自前カーソル描画+実カーソル同期)
//           タップ=左クリック / 長押し=右クリック / 2本指上下=ホイール
// - Ctrl+Alt+Q = 完全終了
// - トレイのメニューから手動アップデート確認

use std::collections::HashMap;
mod ffi;
mod state;
mod install;
mod pad;
mod tray;
mod mcp;
mod updater;
mod ui;
mod settings_ui;
mod calib;
use crate::ffi::{
    BeginPaint,
    CreateWindowExW,
    DefWindowProcW,
    DestroyWindow,
    DispatchMessageW,
    EndPaint,
    GetMessageW,
    GetModuleHandleW,
    GetSystemMetrics,
    HOTKEY_QUIT,
    HOTKEY_TOGGLE,
    Hwnd,
    IDC_ARROW,
    IDI_APPLICATION,
    LoadCursorW,
    LoadIconW,
    Lresult,
    MOD_ALT,
    MOD_CONTROL,
    Msg,
    NIM_ADD,
    NIM_DELETE,
    PaintStruct,
    Point,
    PostQuitMessage,
    Rect,
    RegisterClassW,
    RegisterHotKey,
    SetProcessDpiAwarenessContext,
    SetTimer,
    SetWindowPos,
    Shell_NotifyIconW,
    TranslateMessage,
    UnregisterHotKey,
    VK_P,
    VK_Q,
    HWND_TOPMOST,
    SWP_NOACTIVATE,
    WM_CONTEXTMENU,
    WM_DESTROY,
    WM_DISPLAYCHANGE,
    WM_HOTKEY,
    WM_LBUTTONUP,
    WM_MCP_CHILD_EXITED,
    WM_MCP_INSTALL_CHECKED,
    WM_MCP_INSTALL_DONE,
    WM_PAINT,
    WM_UPDATE_CHECKED,
    WM_UPDATE_DOWNLOADED,
    WM_POINTERDOWN,
    WM_POINTERUP,
    WM_POINTERUPDATE,
    WM_RBUTTONUP,
    WM_TIMER,
    WM_TRAYICON,
    WS_EX_LAYERED,
    WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST,
    WS_POPUP,
    WndClassW,
};
use crate::state::{Mode, STATE, State, load_settings, settings_path, state};
use crate::install::{acquire_instance_lock, bootstrap, run_schtasks};
use crate::pad::{
    on_click_timer,
    on_hole_timer,
    on_pointer,
    on_post_up_timer,
    on_timer,
    render_overlay,
    set_mode,
};
use crate::tray::{
    ICON_OFF,
    ICON_ON,
    ICON_UPD,
    add_shield_badge,
    is_elevated,
    load_ico,
    tray_data,
    tray_menu,
};
use crate::mcp::{launch_mcp, on_install_checked, on_install_done, on_mcp_child_exited, watch_mcp};
use crate::updater::{on_update_checked, on_update_downloaded};
use crate::ui::{wide};
use crate::calib::{open_calibration};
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
        WM_MCP_CHILD_EXITED => {
            // 監視スレッドからの通知。後始末は on_mcp_child_exited が行う
            on_mcp_child_exited(hwnd);
            0
        }
        WM_UPDATE_CHECKED => {
            // アップデート確認ワーカーからの結果受け取り
            on_update_checked(hwnd);
            0
        }
        WM_UPDATE_DOWNLOADED => {
            on_update_downloaded(hwnd);
            0
        }
        WM_MCP_INSTALL_CHECKED => {
            // MCP 導入の確認ワーカーからの結果受け取り
            on_install_checked(hwnd);
            0
        }
        WM_MCP_INSTALL_DONE => {
            // MCP 導入ワーカーからの結果受け取り (版の記録はここ)
            on_install_done(hwnd);
            0
        }
        WM_DISPLAYCHANGE => {
            // 画面回転・解像度変更への追従： パッド表示中なら新しい
            // 画面サイズでオーバーレイ窓を張り直して描き直す
            // (ボタンや説明文の矩形は描画時に作業領域から
            // 計算し直される。穴はタイマ 7 がカーソルへ追従させる)
            if state().mode == Mode::Pad {
                let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
                SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, sw, sh, SWP_NOACTIVATE);
                render_overlay(hwnd);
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
        // MCP中フラグの監視 (1秒ごと)。本命は監視スレッドの通知で、
        // これはスレッドが立てられなかった場合の保険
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
