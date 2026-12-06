//! キャリブレーション (main.rs から機械的に分割。振る舞い変更なし)
use crate::ffi::{
    BeginPaint,
    CreateFontW,
    CreateSolidBrush,
    CreateWindowExW,
    DT_LEFT,
    DT_WORDBREAK,
    DefWindowProcW,
    DeleteObject,
    DestroyWindow,
    DrawTextW,
    EndPaint,
    FillRect,
    GetClientRect,
    GetDpiForSystem,
    GetModuleHandleW,
    GetPointerInfo,
    GetSysColor,
    GetSystemMetrics,
    GetTickCount64,
    Hwnd,
    IDC_ARROW,
    IDC_CALIB_SAVE,
    InvalidateRect,
    LoadCursorW,
    Lresult,
    PT_MOUSE,
    PT_TOUCH,
    PaintStruct,
    PointerInfo,
    Rect,
    RegisterClassW,
    SW_SHOW,
    ScreenToClient,
    SelectObject,
    SetBkMode,
    SetForegroundWindow,
    SetTextColor,
    SetWindowPos,
    ShowWindow,
    WM_CLOSE,
    WM_COMMAND,
    WM_DESTROY,
    WM_PAINT,
    WM_POINTERDOWN,
    WM_POINTERUP,
    WM_POINTERUPDATE,
    WS_CAPTION,
    WS_SYSMENU,
    WndClassW,
};
use crate::state::{Mode, save_settings, state};
use crate::pad::{set_mode};
use crate::ui::{make_control, wide};
// ---------- キャリブレーション ----------
// 実際にタップ/ダブルタップ/長押し/ドラッグをやってもらい、指の実測で
// 仲裁ウィンドウ・長押し時間・ドラッグ開始量を決める。結果は TouchCursor.ini。

struct Calib {
    pub(crate) main_hwnd: Hwnd,
    pub(crate) resume_pad: bool, // 開く前にパッドが出ていたか (閉じたら戻す)
    pub(crate) scale: f32,       // DPI 倍率 (描画と部品の拡大用)
    pub(crate) font: isize,      // スケール済みフォント (保存ボタン用、閉じるとき破棄)
    pub(crate) save_btn: Hwnd,   // 結果画面の「保存して閉じる」(本物のボタン)
    pub(crate) step: u32, // 0 intro, 1 tap, 2 double-tap, 3 hold, 4 drag, 5 result
    pub(crate) count: usize,
    pub(crate) tracking: bool,
    pub(crate) ignore_up: bool,
    pub(crate) down_at: u64,
    pub(crate) down_x: f32,
    pub(crate) down_y: f32,
    pub(crate) last_x: f32,
    pub(crate) last_y: f32,
    pub(crate) max_move: f32,  // 開始点からの最大変位 (直線距離)
    pub(crate) accum: f32,     // |dx|+|dy| の積算 (本体の moved と同じ物差し)
    pub(crate) tap_durs: Vec<u64>,
    pub(crate) tap_moves: Vec<f32>, // タップ中のブレ (積算移動量)
    pub(crate) expect_second: bool,
    pub(crate) first_up: u64,
    pub(crate) skip_first: bool,
    pub(crate) intervals: Vec<u64>,
    pub(crate) holds: Vec<u64>,
    // ドラッグ計測 (step 4): タップ→2回目保持ドラッグ
    pub(crate) drag_phase: u32, // 0 = 1回目のタップ待ち, 1 = 2回目の保持中
    pub(crate) drag_first_up: u64,
    pub(crate) drag_intervals: Vec<u64>,
    pub(crate) drag_drifts: Vec<f32>, // 2回目で「意図した移動」が始まるまでの積算移動量
    pub(crate) drift_marked: bool,
    pub(crate) new_arb: u64,
    pub(crate) new_longpress: u64,
    pub(crate) new_tap_move: f32,
}

static mut CALIB: Option<Calib> = None;
static mut CALIB_HWND: Hwnd = 0;
static mut CALIB_CLASS_DONE: bool = false;

fn calib() -> &'static mut Calib {
    unsafe { CALIB.as_mut().expect("calib") }
}

pub(crate) fn open_calibration(main: Hwnd) {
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
