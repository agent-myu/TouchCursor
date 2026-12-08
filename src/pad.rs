//! パッドと入力処理 (main.rs から機械的に分割。振る舞い変更なし)

use std::ffi::c_void;
use crate::ffi::{
    AC_SRC_ALPHA,
    AC_SRC_OVER,
    BitmapInfo,
    BitmapInfoHeader,
    BlendFunction,
    CoCreateInstance,
    CoInitializeEx,
    CoUninitialize,
    CombineRgn,
    CreateCompatibleDC,
    CreateDIBSection,
    CreateFontW,
    CreateRectRgn,
    CreateSolidBrush,
    DT_CENTER,
    DT_SINGLELINE,
    DT_VCENTER,
    DeleteDC,
    DeleteObject,
    DrawTextW,
    FillRect,
    FrameRect,
    GetCursorPos,
    GetDesktopWindow,
    GetDpiForSystem,
    GetPointerInfo,
    GetSystemMetrics,
    GetTextExtentPoint32W,
    GetTickCount64,
    Guid,
    HWND_TOPMOST,
    Hwnd,
    INPUT_MOUSE,
    Input,
    KillTimer,
    MOUSEEVENTF_ABSOLUTE,
    MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MOVE,
    MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_WHEEL,
    MouseInput,
    PT_TOUCH,
    Point,
    PointerInfo,
    RGN_DIFF,
    Rect,
    SWP_NOACTIVATE,
    SW_HIDE,
    SW_SHOWNOACTIVATE,
    SelectObject,
    SendInput,
    SetBkMode,
    SetTextColor,
    SetTimer,
    SetWindowPos,
    SetWindowRgn,
    ShowWindow,
    Sleep,
    SystemParametersInfoW,
    SPI_GETWORKAREA,
    TRANSPARENT_BK,
    TextSize,
    ULW_ALPHA,
    UpdateLayeredWindow,
    WHEEL_DELTA,
    WM_POINTERDOWN,
    WM_POINTERUP,
    WM_POINTERUPDATE,
};
use crate::state::{Contact, Mode, State, save_settings, state};
use crate::tray::{refresh_tray_icon};
use crate::mcp::{launch_mcp, mcp_rect};
use crate::ui::{wide};
use crate::settings_ui::{SETTINGS_MAIN, open_settings};
const WHEEL_STEP_PX: f32 = 28.0;
const SMOKE_ALPHA: u32 = 18; // 背景のα (ピクセル単位αでほぼ透明に)
pub(crate) const BTN_SIZE: i32 = 64;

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
pub(crate) fn on_hole_timer(hwnd: Hwnd) {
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
pub(crate) fn work_area() -> Rect {
    let mut rc = Rect::default();
    unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut Rect as *mut c_void, 0) };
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
pub(crate) fn swap_rb(c: u32) -> u32 {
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
pub(crate) fn kb_rect() -> Rect {
    btn_rect()
}

// ---------- モード切替 ----------
pub(crate) fn set_mode(hwnd: Hwnd, mode: Mode) {
    // 状態の借用は短く区切る (render_overlay など内部で state() を
    // 取り直す関数と借用を重ねない)
    {
        let st = state();
        // MCP中はパッドを出さない (操作権はブリッジ側)
        if mode == Mode::Pad && st.mcp_active {
            return;
        }
        st.mode = mode;
        st.contacts.clear();
        st.session_max_contacts = 0;
        if mode == Mode::Hidden {
            // 移動モードの対象も畳む (残すと次回表示時に移動モードの
            // ままになってしまう)
            st.edit_target = 0;
        }
    }
    unsafe {
        match mode {
            Mode::Pad => {
                let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
                let mut pt = Point::default();
                GetCursorPos(&mut pt);
                {
                    let st = state();
                    st.cursor_x = pt.x as f32;
                    st.cursor_y = pt.y as f32;
                }
                SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, sw, sh, SWP_NOACTIVATE);
                render_overlay(hwnd);
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                {
                    let st = state();
                    st.hole_cx = -10000;
                    st.hole_cy = -10000;
                }
                apply_hole(state(), hwnd, true);
                // 物理タッチパッド等で実カーソルだけが動いても、穴が
                // 追従するよう見張る (タイマ 7)
                SetTimer(hwnd, 7, 50, 0);
            }
            Mode::Hidden => {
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
pub(crate) fn on_pointer(hwnd: Hwnd, msg: u32, w: usize) {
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
    // 状態の借用は短く区切る (mcp_rect / hint_box / render_overlay /
    // save_settings は内部で state() を取り直すため、値を出し入れ
    // するたびに借り直す)
    match msg {
        WM_POINTERDOWN => {
            let st = state();
            st.move_last_x = x;
            st.move_last_y = y;
            st.move_acc = 0.0;
        }
        WM_POINTERUPDATE => {
            let (dx, dy, target, gain) = {
                let st = state();
                let d = (x - st.move_last_x, y - st.move_last_y);
                st.move_last_x = x;
                st.move_last_y = y;
                st.move_acc += d.0.abs() + d.1.abs();
                (d.0, d.1, st.edit_target, st.gain)
            };
            if target == 1 {
                let wa = work_area();
                let st = state();
                st.kb_fx = (st.kb_fx + dx * gain / (wa.right - wa.left) as f32).clamp(0.0, 1.0);
                st.kb_fy = (st.kb_fy + dy * gain / (wa.bottom - wa.top) as f32).clamp(0.0, 1.0);
            } else if target == 3 {
                // 未設定 (負) のままなら、今のアンカー位置を実数化してから動かす
                if state().mcp_fx < 0.0 {
                    let mr = mcp_rect();
                    let wa0 = work_area();
                    let st = state();
                    st.mcp_fx = (mr.left - wa0.left) as f32 / (wa0.right - wa0.left) as f32;
                    st.mcp_fy = (mr.top - wa0.top) as f32 / (wa0.bottom - wa0.top) as f32;
                }
                let wa = work_area();
                let st = state();
                st.mcp_fx = (st.mcp_fx + dx * gain / (wa.right - wa.left) as f32).clamp(0.0, 1.0);
                st.mcp_fy = (st.mcp_fy + dy * gain / (wa.bottom - wa.top) as f32).clamp(0.0, 1.0);
            } else {
                // 中央寄せ (fx が負) のままなら、現在位置を実数化してから動かす
                if state().hint_fx < 0.0 {
                    let hb = hint_box();
                    let sr0 = screen_rect();
                    let st = state();
                    st.hint_fx = (hb.left - sr0.left) as f32 / (sr0.right - sr0.left) as f32;
                    st.hint_fy = (hb.top - sr0.top) as f32 / (sr0.bottom - sr0.top) as f32;
                }
                let sr = screen_rect();
                let st = state();
                st.hint_fx = (st.hint_fx + dx * gain / (sr.right - sr.left) as f32).clamp(0.0, 1.0);
                st.hint_fy = (st.hint_fy + dy * gain / (sr.bottom - sr.top) as f32).clamp(0.0, 1.0);
            }
            let due = {
                let st = state();
                if now.saturating_sub(st.edit_last_render) >= 16 {
                    st.edit_last_render = now;
                    true
                } else {
                    false
                }
            };
            if due {
                render_overlay(hwnd);
            }
        }
        WM_POINTERUP => {
            let tap = {
                let st = state();
                let tap = st.move_acc < 12.0;
                if tap {
                    st.edit_target = 0;
                }
                tap
            };
            if tap {
                // タップ = 決定。保存して設定画面へ戻る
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
        // MCP呼び出しパッド: ブリッジを起動する (範囲の選択はブリッジ側)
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

pub(crate) fn on_post_up_timer(hwnd: Hwnd) {
    // reassert_cursor は内部で state() を取り直すので借用を重ねない
    {
        let st = state();
        if !st.contacts.is_empty() || st.post_up_left == 0 {
            st.post_up_left = 0;
            unsafe { KillTimer(hwnd, 5) };
            return;
        }
    }
    reassert_cursor();
    let st = state();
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

pub(crate) fn on_click_timer(hwnd: Hwnd) {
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
pub(crate) fn on_timer(hwnd: Hwnd) {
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
pub(crate) fn render_overlay(hwnd: Hwnd) {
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

        // MCP呼び出しパッド: 濃いグレー地に "MCP" の文字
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
                "MCP呼び出しパッドを移動中: スワイプで移動、タップで決定"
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
