//! 状態 (State / 設定ファイルの読み書き) (main.rs から機械的に分割。振る舞い変更なし)

use std::collections::HashMap;
use crate::install::{exe_path_string};
// ---------- 設定 ----------
// 既定値と物差しは touch_cursor::logic が正 (単体テストの対象)

// ---------- 設定ファイル (exe と同じフォルダの <exe名>.ini) ----------

pub(crate) fn settings_path() -> std::path::PathBuf {
    let mut p = std::path::PathBuf::from(exe_path_string());
    p.set_extension("ini");
    p
}

pub(crate) fn load_settings() {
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

pub(crate) fn save_settings() {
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

// ---------- 状態 ----------
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Mode {
    Hidden,
    Pad,
}

pub(crate) struct Contact {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) moved: f32,
}

pub(crate) struct State {
    pub(crate) mode: Mode,
    pub(crate) contacts: HashMap<u32, Contact>,
    pub(crate) session_max_contacts: usize,
    pub(crate) session_start: u64,
    pub(crate) session_moved: bool,
    pub(crate) session_consumed: bool,
    pub(crate) wheel_acc: f32,
    pub(crate) cursor_x: f32,
    pub(crate) cursor_y: f32,
    pub(crate) pending_click: bool, // 仲裁待ちのクリック (ダブルタップ判定のため保留中)
    pub(crate) pending_deadline: u64,
    pub(crate) post_up_left: u8,
    pub(crate) drag_armed: bool, // ダブルタップの2回目セッション
    pub(crate) arb_window: u64,   // クリック仲裁の保留時間 (ms, 設定)
    pub(crate) longpress_ms: u64, // 長押し = 右クリックの時間 (ms, 設定)
    pub(crate) gain: f32,         // カーソル移動の倍率 (設定)
    pub(crate) tap_max_move: f32, // ドラッグ開始とみなす移動量 (px, 設定)
    pub(crate) autostart: touch_cursor::logic::Autostart, // 自動起動の登録先 (設定)
    pub(crate) start_pad: bool,   // アプリ起動時にパッドを有効にするか (設定)
    pub(crate) shortcut: bool,    // デスクトップにショートカットを置くか (設定)
    pub(crate) kb_show: bool,     // 仮想キーボードボタンを表示するか (設定)
    pub(crate) hint_show: bool,   // 説明文を表示するか (設定)
    pub(crate) mcp_show: bool,    // MCPボタンを表示するか (設定)
    pub(crate) mcp_autostart: bool, // TC の起動時にブリッジを起動するか (設定)
    pub(crate) hint_text: String, // 説明文の文言 (設定)
    pub(crate) hint_color: u32,   // 説明文の色 0xRRGGBB (設定)
    pub(crate) kb_fx: f32,        // キーボードボタンの位置 (作業領域比)
    pub(crate) kb_fy: f32,
    pub(crate) hint_fx: f32,      // 説明文の位置 (作業領域比、負なら中央)
    pub(crate) hint_fy: f32,
    pub(crate) mcp_fx: f32,       // MCPボタンの位置 (作業領域比、負ならキーボードボタンの左隣)
    pub(crate) mcp_fy: f32,
    pub(crate) hint_font_face: String, // ヘルプのフォント名 (設定)
    pub(crate) hint_font_pt: u32,      // ヘルプのフォントサイズ pt (設定)
    pub(crate) hint_font_bold: bool,
    pub(crate) hint_font_italic: bool,
    pub(crate) mcp_active: bool,  // TouchCursorMCP が操作中 (パッドは譲る)
    pub(crate) mcp_prev_pad: bool, // MCP が始まる前にパッドが出ていたか
    pub(crate) mcp_child: Option<std::process::Child>, // 起動したブリッジ (終了監視と kill に使う)
    pub(crate) mcp_version: String, // インストールした TouchCursorMCP のタグ (空 = 未記録)
    pub(crate) edit_target: u8,   // 移動中の要素 (0 なし, 1 キーボードボタン, 2 説明文, 3 MCPボタン)
    pub(crate) move_last_x: f32,  // 移動モード中の直前の指位置
    pub(crate) move_last_y: f32,
    pub(crate) move_acc: f32,     // このタッチで動いた量 (タップ判定用)
    pub(crate) edit_last_render: u64,
    pub(crate) deadzone: bool,    // 2回目タッチの微小移動を無視している間

    pub(crate) dragging: bool,    // 左ボタンを押下中 (D&D)
    pub(crate) hole_cx: i32,      // 常駐の穴 (ホバー用) の中心
    pub(crate) hole_cy: i32,
    pub(crate) icon_on: isize,
    pub(crate) icon_off: isize,
    pub(crate) icon_upd: isize,
}

pub(crate) static mut STATE: Option<State> = None;

pub(crate) fn state() -> &'static mut State {
    unsafe { STATE.as_mut().expect("state") }
}
