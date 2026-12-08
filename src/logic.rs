//! 純粋ロジック (Windows 非依存)。単体テストの対象。
//! ジェスチャの物差しは SPEC.md が正で、ここの定数と計算が実装側の正。
//! main.rs のハンドラは必ずここの関数を通す (テストと実装をズラさない)。

/// タップとみなす接地時間の上限 (固定値。キャリブレーション対象外)
pub const TAP_MAX_MS: u64 = 600;

/// 自動起動の登録先 (なし / ユーザー権限 / 管理者権限)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Autostart {
    Off,
    /// HKCU の Run キー (昇格なし)
    User,
    /// タスクスケジューラ (最上位の特権。Run キーでは昇格起動できないため)
    Admin,
}

/// 設定一式。ini のキーと 1:1 に対応する。
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// 仲裁ウィンドウ (ダブルタップ間隔 = クリックの保留時間)
    pub arb_window_ms: u64,
    /// 長押し = 右クリックの判定時間
    pub longpress_ms: u64,
    /// カーソル移動の倍率
    pub gain: f32,
    /// デッドゾーン量 (タッチ中のブレを移動に使わない距離)
    pub tap_max_move_px: f32,
    /// 自動起動の登録先
    pub autostart: Autostart,
    /// アプリ起動時にパッドを有効にするか
    pub start_pad: bool,
    /// デスクトップにショートカットを置くか
    pub shortcut: bool,
    /// 仮想キーボードボタンを表示するか
    pub kb_show: bool,
    /// 説明文を表示するか
    pub hint_show: bool,
    /// MCPボタンを表示するか
    pub mcp_show: bool,
    /// TC の起動時に TouchCursorMCP を自動で起動するか (既定オフ)
    pub mcp_autostart: bool,
    /// 説明文の文言
    pub hint_text: String,
    /// 説明文の色 (0xRRGGBB)
    pub hint_color: u32,
    /// キーボードボタンの位置 (作業領域に対する左上の比率)
    pub kb_fx: f32,
    pub kb_fy: f32,
    /// 説明文の位置 (作業領域に対する左上の比率。fx が負なら中央)
    pub hint_fx: f32,
    pub hint_fy: f32,
    /// MCPボタンの位置 (作業領域比。fx が負ならキーボードボタンの左隣)
    pub mcp_fx: f32,
    pub mcp_fy: f32,
    /// ヘルプのフォント名
    pub hint_font_face: String,
    /// ヘルプのフォントサイズ (pt)
    pub hint_font_pt: u32,
    /// ヘルプを太字にするか
    pub hint_font_bold: bool,
    /// ヘルプを斜体にするか
    pub hint_font_italic: bool,
    /// インストールした TouchCursorMCP のタグ (空 = 未記録)
    pub mcp_version: String,
    /// 配置済みの自バージョン (bootstrap が読み書きする。空 = 未記録)
    pub version: String,
}

/// 説明文の既定文言
pub const DEFAULT_HINT_TEXT: &str = "タップ=クリック / 長押し=右クリック";

impl Default for Settings {
    fn default() -> Self {
        Settings {
            arb_window_ms: 300,
            longpress_ms: 500,
            gain: 1.9,
            tap_max_move_px: 30.0,
            autostart: Autostart::Off,
            start_pad: false,
            shortcut: true,
            kb_show: true,
            hint_show: true,
            mcp_show: true,
            mcp_autostart: false,
            hint_text: DEFAULT_HINT_TEXT.to_string(),
            hint_color: 0x00B0B0B0,
            kb_fx: 0.97,
            kb_fy: 0.93,
            hint_fx: -1.0,
            hint_fy: 1.0,
            mcp_fx: -1.0,
            mcp_fy: -1.0,
            hint_font_face: "Yu Gothic UI".to_string(),
            hint_font_pt: 12,
            hint_font_bold: false,
            hint_font_italic: false,
            mcp_version: String::new(),
            version: String::new(),
        }
    }
}

/// ini 読み込み時の安全範囲へ丸める
pub fn clamp_settings(s: &mut Settings) {
    s.arb_window_ms = s.arb_window_ms.clamp(150, 600);
    s.longpress_ms = s.longpress_ms.clamp(250, 1200);
    s.gain = s.gain.clamp(0.8, 3.5);
    s.tap_max_move_px = s.tap_max_move_px.clamp(10.0, 80.0);
}

/// f32 のパース。`"NaN"` / `"inf"` は f32 として解釈できてしまうが、
/// 設定値としては受理しない (NaN は clamp を素通りして状態を汚すため)
fn parse_finite_f32(s: &str) -> Option<f32> {
    s.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// ini テキストを解釈する。既定値から始め、知っているキーだけ上書きし、
/// 解釈できない行・値は黙って無視する (手書き編集で壊れないように)。
pub fn parse_settings(text: &str) -> Settings {
    let mut s = Settings::default();
    for line in text.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let val = val.trim();
        match key.trim() {
            "arb_window_ms" => {
                if let Ok(v) = val.parse() {
                    s.arb_window_ms = v;
                }
            }
            "longpress_ms" => {
                if let Ok(v) = val.parse() {
                    s.longpress_ms = v;
                }
            }
            "gain" => {
                if let Some(v) = parse_finite_f32(val) {
                    s.gain = v;
                }
            }
            "tap_max_move_px" => {
                if let Some(v) = parse_finite_f32(val) {
                    s.tap_max_move_px = v;
                }
            }
            "autostart" => {
                s.autostart = match val {
                    "user" => Autostart::User,
                    "admin" => Autostart::Admin,
                    _ => Autostart::Off,
                };
            }
            "start_pad" => {
                s.start_pad = val == "1";
            }
            "shortcut" => {
                s.shortcut = val == "1";
            }
            "kb_show" => {
                s.kb_show = val == "1";
            }
            "hint_show" => {
                s.hint_show = val == "1";
            }
            "mcp_show" => {
                s.mcp_show = val == "1";
            }
            "mcp_autostart" => {
                s.mcp_autostart = val == "1";
            }
            "version" => {
                s.version = val.to_string();
            }
            "mcp_version" => {
                s.mcp_version = val.to_string();
            }
            "hint_text" => {
                if !val.is_empty() {
                    s.hint_text = val.to_string();
                }
            }
            "hint_color" => {
                if let Ok(v) = u32::from_str_radix(val, 16) {
                    s.hint_color = v & 0x00FF_FFFF;
                }
            }
            "kb_pos" => {
                if let Some((a, b)) = val.split_once(',') {
                    if let (Some(x), Some(y)) = (parse_finite_f32(a), parse_finite_f32(b)) {
                        s.kb_fx = x;
                        s.kb_fy = y;
                    }
                }
            }
            "mcp_pos" => {
                if let Some((a, b)) = val.split_once(',') {
                    if let (Some(x), Some(y)) = (parse_finite_f32(a), parse_finite_f32(b)) {
                        s.mcp_fx = x;
                        s.mcp_fy = y;
                    }
                }
            }
            "hint_pos" => {
                if let Some((a, b)) = val.split_once(',') {
                    if let (Some(x), Some(y)) = (parse_finite_f32(a), parse_finite_f32(b)) {
                        s.hint_fx = x;
                        s.hint_fy = y;
                    }
                }
            }
            "hint_font" => {
                if !val.is_empty() {
                    s.hint_font_face = val.to_string();
                }
            }
            "hint_font_pt" => {
                if let Ok(v) = val.parse::<u32>() {
                    if (6..=72).contains(&v) {
                        s.hint_font_pt = v;
                    }
                }
            }
            "hint_font_bold" => {
                s.hint_font_bold = val == "1";
            }
            "hint_font_italic" => {
                s.hint_font_italic = val == "1";
            }
            _ => {}
        }
    }
    clamp_settings(&mut s);
    s
}

/// ini へ書き出す形式 (save_settings と同じ並び・書式)
pub fn settings_to_string(s: &Settings) -> String {
    let autostart = match s.autostart {
        Autostart::Off => "off",
        Autostart::User => "user",
        Autostart::Admin => "admin",
    };
    format!(
        "arb_window_ms={}\nlongpress_ms={}\ngain={:.2}\ntap_max_move_px={:.0}\nautostart={}\nstart_pad={}\nshortcut={}\nkb_show={}\nhint_show={}\nmcp_show={}\nmcp_autostart={}\nhint_text={}\nhint_color={:06X}\nkb_pos={:.3},{:.3}\nhint_pos={:.3},{:.3}\nmcp_pos={:.3},{:.3}\nhint_font={}\nhint_font_pt={}\nhint_font_bold={}\nhint_font_italic={}\nmcp_version={}\nversion={}\n",
        s.arb_window_ms,
        s.longpress_ms,
        s.gain,
        s.tap_max_move_px,
        autostart,
        if s.start_pad { 1 } else { 0 },
        if s.shortcut { 1 } else { 0 },
        if s.kb_show { 1 } else { 0 },
        if s.hint_show { 1 } else { 0 },
        if s.mcp_show { 1 } else { 0 },
        if s.mcp_autostart { 1 } else { 0 },
        s.hint_text.replace(['\n', '\r'], " "),
        s.hint_color,
        s.kb_fx,
        s.kb_fy,
        s.hint_fx,
        s.hint_fy,
        s.mcp_fx,
        s.mcp_fy,
        s.hint_font_face.replace(['\n', '\r'], " "),
        s.hint_font_pt,
        if s.hint_font_bold { 1 } else { 0 },
        if s.hint_font_italic { 1 } else { 0 },
        s.mcp_version.replace(['\n', '\r'], " "),
        s.version.replace(['\n', '\r'], " ")
    )
}

// ---------- キャリブレーションの集計 ----------

/// 仲裁ウィンドウ = ダブルタップ間隔の最大値 + 余裕60ms (200〜500ms)
pub fn arb_from_interval(max_interval_ms: u64) -> u64 {
    (max_interval_ms + 60).clamp(200, 500)
}

/// 長押し判定 = 実測した最短ホールドの 0.9 倍 (300〜900ms)
pub fn longpress_from_hold(min_hold_ms: u64) -> u64 {
    ((min_hold_ms as f32 * 0.9) as u64).clamp(300, 900)
}

/// デッドゾーン = タップ中のブレとドラッグ開始前のブレの大きい方 + 12px
/// (15〜70px)。タッチ中の自然なブレをカーソル移動に使わないための量
pub fn deadzone_from_jitter(tap_max_px: f32, drag_max_px: f32) -> f32 {
    (tap_max_px.max(drag_max_px) + 12.0).clamp(15.0, 70.0)
}

// ---------- バージョン ----------

/// "v0.10.0" のような文字列を (major, minor, patch, pre) に
/// する。解釈できない部分は 0。pre はプレリリース接尾辞
/// ("-rc.3" 等) の末尾の数字で、接尾辞なし (正式版) は
/// どのプレリリースよりも大きくなる値にする。これがないと
/// 0.12.0-rc.1 と 0.12.0-rc.2 が同じ版に見えて、RC 同士の
/// 更新を検出できない (2026-12-07 の実害)
pub fn parse_version(s: &str) -> (u32, u32, u32, u32) {
    let s = s.trim_start_matches('v');
    let (core, suffix) = match s.split_once('-') {
        Some((c, suf)) => (c, Some(suf)),
        None => (s, None),
    };
    let mut it = core.split('.');
    let a = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let b = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let c = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let pre = match suffix {
        None => u32::MAX,
        Some(suf) => {
            // 接尾辞の末尾の数字列 ("rc.3" → 3、"rc1" → 1)。
            // 数字が無ければ 0
            let digits: String = suf
                .chars()
                .rev()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            digits.parse().unwrap_or(0)
        }
    };
    (a, b, c, pre)
}

/// exe のバージョンリソースで StringFileInfo を引くための
/// サブブロック名 (言語・コードページを4桁16進でつなぐ)
pub fn version_sub_block(lang: u16, cp: u16) -> String {
    format!("\\StringFileInfo\\{:04x}{:04x}\\FileVersion", lang, cp)
}

/// 版文字列の表記をタグ形式 ("vX.Y.Z") にそろえる。
/// 空文字はそのまま返し、大文字の "V" も接頭辞として扱う
pub fn with_v_prefix(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() || t.starts_with(['v', 'V']) {
        t.to_string()
    } else {
        format!("v{}", t)
    }
}

// ---------- ジェスチャ分類 ----------

/// タップ成立: 接地が TAP_MAX_MS 以内・動いていない・1本指だけ
pub fn is_tap(held_ms: u64, session_moved: bool, max_contacts: usize) -> bool {
    held_ms <= TAP_MAX_MS && !session_moved && max_contacts == 1
}

/// 移動量がデッドゾーンを超えたか (超えたら「意図した移動」)
pub fn exceeds_deadzone(moved_px: f32, tap_max_move_px: f32) -> bool {
    moved_px > tap_max_move_px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_ini() {
        let s = parse_settings(
            "arb_window_ms=350\nlongpress_ms=450\ngain=2.40\ntap_max_move_px=42\n",
        );
        assert_eq!(s.arb_window_ms, 350);
        assert_eq!(s.longpress_ms, 450);
        assert_eq!(s.gain, 2.40);
        assert_eq!(s.tap_max_move_px, 42.0);
    }

    #[test]
    fn parse_empty_is_default() {
        assert_eq!(parse_settings(""), Settings::default());
    }

    #[test]
    fn parse_ignores_junk_and_unknown_keys() {
        let s = parse_settings("hello\nfoo=bar\ngain=abc\narb_window_ms = 280\n");
        assert_eq!(s.arb_window_ms, 280);
        assert_eq!(s.gain, Settings::default().gain);
    }

    #[test]
    fn parse_clamps_out_of_range() {
        let s = parse_settings(
            "arb_window_ms=9999\nlongpress_ms=10\ngain=0.1\ntap_max_move_px=500\n",
        );
        assert_eq!(s.arb_window_ms, 600);
        assert_eq!(s.longpress_ms, 250);
        assert_eq!(s.gain, 0.8);
        assert_eq!(s.tap_max_move_px, 80.0);
    }

    #[test]
    fn settings_roundtrip() {
        let s = Settings {
            arb_window_ms: 333,
            longpress_ms: 480,
            gain: 2.25,
            tap_max_move_px: 37.0,
            autostart: Autostart::Admin,
            start_pad: true,
            shortcut: false,
            kb_show: false,
            hint_show: false,
            mcp_show: false,
            mcp_autostart: true,
            hint_text: "テスト文言".to_string(),
            hint_color: 0x00112233,
            kb_fx: 0.5,
            kb_fy: 0.25,
            hint_fx: 0.1,
            hint_fy: 0.9,
            mcp_fx: 0.3,
            mcp_fy: 0.7,
            hint_font_face: "Meiryo UI".to_string(),
            hint_font_pt: 14,
            hint_font_bold: true,
            hint_font_italic: true,
            mcp_version: "v0.1.6".to_string(),
            version: "0.23.1".to_string(),
        };
        assert_eq!(parse_settings(&settings_to_string(&s)), s);
    }

    #[test]
    fn parse_autostart_variants() {
        assert_eq!(parse_settings("autostart=user\n").autostart, Autostart::User);
        assert_eq!(parse_settings("autostart=admin\n").autostart, Autostart::Admin);
        assert_eq!(parse_settings("autostart=off\n").autostart, Autostart::Off);
        // 変な値はオフ扱い (勝手に登録しない)
        assert_eq!(parse_settings("autostart=yes\n").autostart, Autostart::Off);
        assert!(parse_settings("start_pad=1\n").start_pad);
        assert!(!parse_settings("start_pad=0\n").start_pad);
        assert!(!parse_settings("").start_pad);
    }

    #[test]
    fn parse_rejects_non_finite_floats() {
        // "NaN" / "inf" は f32 として解釈できてしまうが、設定値としては
        // 受理せず既定値のままにする (NaN は clamp を素通りするため)
        let d = Settings::default();
        let s = parse_settings("gain=NaN\ntap_max_move_px=inf\n");
        assert_eq!(s.gain, d.gain);
        assert_eq!(s.tap_max_move_px, d.tap_max_move_px);
        let s = parse_settings("gain=-inf\ntap_max_move_px=NaN\n");
        assert_eq!(s.gain, d.gain);
        assert_eq!(s.tap_max_move_px, d.tap_max_move_px);
        // 座標は片方でも非有限なら組ごと無視する
        let s = parse_settings("kb_pos=NaN,0.5\nmcp_pos=0.5,inf\nhint_pos=-inf,0.5\n");
        assert_eq!((s.kb_fx, s.kb_fy), (d.kb_fx, d.kb_fy));
        assert_eq!((s.mcp_fx, s.mcp_fy), (d.mcp_fx, d.mcp_fy));
        assert_eq!((s.hint_fx, s.hint_fy), (d.hint_fx, d.hint_fy));
        // 有限値は従来どおり通る
        let s = parse_settings("gain=2.0\nkb_pos=0.25,0.75\n");
        assert_eq!(s.gain, 2.0);
        assert_eq!((s.kb_fx, s.kb_fy), (0.25, 0.75));
    }

    #[test]
    fn parse_mcp_autostart() {
        assert!(parse_settings("mcp_autostart=1\n").mcp_autostart);
        assert!(!parse_settings("mcp_autostart=0\n").mcp_autostart);
        // 既定はオフ (勝手にブリッジを起動しない)
        assert!(!parse_settings("").mcp_autostart);
    }

    #[test]
    fn arb_window_from_intervals() {
        assert_eq!(arb_from_interval(240), 300); // 240+60
        assert_eq!(arb_from_interval(100), 200); // 下限クランプ
        assert_eq!(arb_from_interval(600), 500); // 上限クランプ
    }

    #[test]
    fn longpress_from_holds() {
        assert_eq!(longpress_from_hold(500), 450); // 0.9倍
        assert_eq!(longpress_from_hold(200), 300); // 下限クランプ
        assert_eq!(longpress_from_hold(2000), 900); // 上限クランプ
    }

    #[test]
    fn deadzone_from_jitter_cases() {
        assert_eq!(deadzone_from_jitter(5.0, 9.0), 21.0); // 大きい方+12
        assert_eq!(deadzone_from_jitter(0.0, 0.0), 15.0); // 下限クランプ
        assert_eq!(deadzone_from_jitter(100.0, 0.0), 70.0); // 上限クランプ
    }

    #[test]
    fn version_parsing() {
        assert_eq!(parse_version("v0.10.0"), (0, 10, 0, u32::MAX));
        assert_eq!(parse_version("0.9.1"), (0, 9, 1, u32::MAX));
        assert!(parse_version("v0.10.0") > parse_version("v0.9.9"));
        assert_eq!(parse_version(""), (0, 0, 0, u32::MAX));
        assert_eq!(parse_version("v1.2.3-beta"), (1, 2, 3, 0));
        // RC 同士は rc の番号で順序が付く
        assert!(parse_version("v0.12.0-rc.2") > parse_version("v0.12.0-rc.1"));
        assert!(parse_version("v0.12.0-rc.10") > parse_version("v0.12.0-rc.9"));
        // 正式版は同じ番号の RC より大きい。前の版の正式版より
        // 次の版の RC が大きい
        assert!(parse_version("v0.12.0") > parse_version("v0.12.0-rc.3"));
        assert!(parse_version("v0.12.0-rc.1") > parse_version("v0.11.7"));
    }

    #[test]
    fn version_resource_helpers() {
        assert_eq!(version_sub_block(0x0409, 0x04b0), "\\StringFileInfo\\040904b0\\FileVersion");
        assert_eq!(version_sub_block(0x0411, 0x04b0), "\\StringFileInfo\\041104b0\\FileVersion");
        assert_eq!(with_v_prefix("0.15.0"), "v0.15.0");
        assert_eq!(with_v_prefix("v0.15.0"), "v0.15.0");
        assert_eq!(with_v_prefix(" 0.15.0-rc.1 "), "v0.15.0-rc.1");
        assert_eq!(with_v_prefix(""), "");
        assert_eq!(with_v_prefix("V0.15.0"), "V0.15.0");
        // exe から読んだ版もタグと同じ物差しで比較できる
        assert!(parse_version(&with_v_prefix("0.15.0")) > parse_version("v0.14.2"));
    }

    #[test]
    fn tap_classification() {
        assert!(is_tap(600, false, 1)); // 境界ちょうどは成立
        assert!(!is_tap(601, false, 1)); // 時間超過
        assert!(!is_tap(100, true, 1)); // 動いた
        assert!(!is_tap(100, false, 2)); // 2本指はタップでない
    }

    #[test]
    fn deadzone_boundary() {
        assert!(!exceeds_deadzone(30.0, 30.0)); // ちょうどは超えていない
        assert!(exceeds_deadzone(30.1, 30.0));
    }
}
