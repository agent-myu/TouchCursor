//! TouchCursorMCP 連携 (main.rs から機械的に分割。振る舞い変更なし)

use std::os::windows::process::CommandExt;
use crate::ffi::{
    CREATE_NO_WINDOW,
    GetDlgItem,
    Hwnd,
    IDC_MCP_APP_STATUS,
    IDC_MCP_INSTALL,
    IDC_MCP_RESTART,
    IDC_MCP_STATUS,
    IDOK,
    MB_OK,
    MB_OKCANCEL,
    MessageBoxW,
    NIM_MODIFY,
    Rect,
    SetWindowTextW,
    Shell_NotifyIconW,
};
use crate::state::{Mode, save_settings, settings_path, state};
use crate::pad::{BTN_SIZE, kb_rect, set_mode, work_area};
use crate::tray::{tray_data};
use crate::updater::{curl_err, parse_version};
use crate::ui::{msgbox, wide};
/// MCP ボタン (キーボードボタンの左隣)。押すとブリッジを起動するだけ。
/// 範囲の選択や窓の制御はブリッジ側の窓で行う (TC 側は最小限)
pub(crate) fn mcp_rect() -> Rect {
    let st = state();
    if st.mcp_fx >= 0.0 {
        let wa = work_area();
        let (waw, wah) = (wa.right - wa.left, wa.bottom - wa.top);
        let mut left = wa.left + (st.mcp_fx * waw as f32).round() as i32;
        let mut top = wa.top + (st.mcp_fy * wah as f32).round() as i32;
        left = left.clamp(wa.left, (wa.right - BTN_SIZE).max(wa.left));
        top = top.clamp(wa.top, (wa.bottom - BTN_SIZE).max(wa.top));
        return Rect { left, top, right: left + BTN_SIZE, bottom: top + BTN_SIZE };
    }
    let kr = kb_rect();
    let wa = work_area();
    let mut left = kr.left - BTN_SIZE - 8;
    if left < wa.left {
        left = wa.left;
    }
    Rect {
        left,
        top: kr.top,
        right: left + BTN_SIZE,
        bottom: kr.top + BTN_SIZE,
    }
}

/// TouchCursorMCP.exe を同じフォルダから起動する。
/// 子プロセスを保持し、生きている間を「MCP中」とする (ファイルは使わない)
pub(crate) fn launch_mcp(hwnd: Hwnd) {
    if state().mcp_active {
        return;
    }
    let path = settings_path().with_file_name("TouchCursorMCP.exe");
    if !path.exists() {
        unsafe {
            MessageBoxW(
                0,
                wide("TouchCursorMCP.exe が同じフォルダにありません。\nTouchCursorMCP.exe を TouchCursor と同じ場所に置いてください。").as_ptr(),
                wide("TouchCursor").as_ptr(),
                0x40, // MB_ICONINFORMATION
            );
        }
        return;
    }
    match std::process::Command::new(&path).spawn() {
        Ok(child) => {
            state().mcp_child = Some(child);
            enter_mcp(hwnd);
        }
        Err(_) => unsafe {
            MessageBoxW(
                0,
                wide("TouchCursorMCP.exe を起動できませんでした。").as_ptr(),
                wide("TouchCursor").as_ptr(),
                0x40,
            );
        },
    }
}

/// MCP中 に入る (パッドを退かせ、トレイに状態を出す)
pub(crate) fn enter_mcp(hwnd: Hwnd) {
    let st = state();
    if st.mcp_active {
        return;
    }
    st.mcp_active = true;
    st.mcp_prev_pad = st.mode == Mode::Pad;
    if st.mode == Mode::Pad {
        set_mode(hwnd, Mode::Hidden);
    }
    let mut d = tray_data(hwnd);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut d) };
}

/// MCP中 を終える (パッドを元に戻す)
fn exit_mcp(hwnd: Hwnd) {
    let st = state();
    if !st.mcp_active {
        return;
    }
    st.mcp_active = false;
    let mut d = tray_data(hwnd);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut d) };
    if st.mcp_prev_pad {
        st.mcp_prev_pad = false;
        set_mode(hwnd, Mode::Pad);
    }
}

/// ブリッジを止める (手元の人が常に勝つ)
pub(crate) fn stop_mcp(hwnd: Hwnd) {
    if let Some(mut child) = state().mcp_child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    exit_mcp(hwnd);
}

/// MCP を起動／再起動する (設定画面の起動／再起動ボタン用)。
/// 動いていれば通常の停止経路で落としてから、通常の起動経路で
/// 上げ直す。止まっていれば起動だけする。落とすのは自分が起動
/// した子プロセスだけ (stop_mcp が保持分しか触らない)。
/// MCP 側の「前回の範囲で共有を開始する」が入っていれば、
/// 再起動だけで共有まで戻るのが狙い。
/// 表示の更新は呼び出し側が refresh_mcp_status で行う
pub(crate) fn restart_mcp(main: Hwnd) {
    stop_mcp(main);
    launch_mcp(main);
}

/// タイマから子プロセスの終了を見張る
pub(crate) fn watch_mcp(hwnd: Hwnd) {
    let st = state();
    if !st.mcp_active {
        return;
    }
    let done = match st.mcp_child.as_mut() {
        Some(child) => matches!(child.try_wait(), Ok(Some(_)) | Err(_)),
        None => true,
    };
    if done {
        st.mcp_child = None;
        exit_mcp(hwnd);
    }
}

// ---------- TouchCursorMCP 連携 ----------
// 起動・監視・停止は launch_mcp / watch_mcp / stop_mcp (MCP ボタン近く) を参照

/// MCP タブの表示を実態に合わせる。行ごとに状況とボタンを対応させる：
/// 導入状況 (exe があるかどうかと記録済みの版) とボタン (インストール／更新)、
/// 動作状況 (自分の子として動いているかどうか) とボタン (起動／再起動)。
/// 動作状況は TC から見た状態で、別に単独で動いている MCP は見えない
pub(crate) fn refresh_mcp_status(settings_hwnd: Hwnd) {
    let installed = settings_path().with_file_name("TouchCursorMCP.exe").exists();
    let text = if !installed {
        "導入状況：未導入".to_string()
    } else if state().mcp_version.is_empty() {
        "導入状況：済み".to_string()
    } else {
        format!("導入状況：済み ({})", state().mcp_version)
    };
    let app_text = if state().mcp_active {
        "動作状況：起動中"
    } else {
        "動作状況：停止中"
    };
    unsafe {
        let set = |id: usize, s: &str| {
            let h = GetDlgItem(settings_hwnd, id as i32);
            if h != 0 {
                SetWindowTextW(h, wide(s).as_ptr());
            }
        };
        set(IDC_MCP_STATUS, &text);
        set(IDC_MCP_INSTALL, if installed { "更新" } else { "インストール" });
        set(IDC_MCP_APP_STATUS, app_text);
        set(IDC_MCP_RESTART, if state().mcp_active { "再起動" } else { "起動" });
    }
}

/// TouchCursorMCP の最新版を取得して自分のフォルダに配置する。
/// 取得方法は自前アップデートと同じ (curl + tar、GitHub API は使わない)
pub(crate) fn install_mcp(hwnd: Hwnd) {
    let out = std::process::Command::new("curl.exe")
        .args([
            "-fsSL",
            "--connect-timeout",
            "10",
            "--max-time",
            "60",
            "-o",
            "NUL",
            "-w",
            "%{url_effective}",
            "https://github.com/agent-myu/TouchCursorMCP/releases/latest",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let final_url = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => {
            msgbox(hwnd, &curl_err("MCP の情報を取得できませんでした", &o), MB_OK);
            return;
        }
        Err(e) => {
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    };
    let tag = match final_url.rsplit("/tag/").next() {
        Some(t) if t.starts_with('v') => t.to_string(),
        _ => {
            msgbox(hwnd, "最新版のタグを読み取れませんでした", MB_OK);
            return;
        }
    };
    // 記録済みの版と比較する (自前アップデートと同じ流儀)
    let installed = if settings_path().with_file_name("TouchCursorMCP.exe").exists() {
        state().mcp_version.clone()
    } else {
        String::new()
    };
    if !installed.is_empty() {
        if parse_version(&tag) <= parse_version(&installed) {
            msgbox(hwnd, &format!("TouchCursorMCP は最新版です ({})", installed), MB_OK);
            return;
        }
        if msgbox(
            hwnd,
            &format!("新しいバージョン {} があります（現在 {}）。更新しますか？", tag, installed),
            MB_OKCANCEL,
        ) != IDOK
        {
            return;
        }
    }
    let url = format!(
        "https://github.com/agent-myu/TouchCursorMCP/releases/download/{}/TouchCursorMCP.zip",
        tag
    );
    let dir = std::env::temp_dir().join("TouchCursorMCP-install");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let zip = dir.join("TouchCursorMCP.zip");
    let dl = std::process::Command::new("curl.exe")
        .args(["-fsSL", "--connect-timeout", "10", "--max-time", "60", "-o", zip.to_str().unwrap_or(""), &url])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match dl {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            msgbox(hwnd, &curl_err("ダウンロードに失敗しました", &o), MB_OK);
            return;
        }
        Err(e) => {
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    }
    let ex = std::process::Command::new("tar.exe")
        .args(["-xf", zip.to_str().unwrap_or(""), "-C", dir.to_str().unwrap_or("")])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if !matches!(ex, Ok(s) if s.success()) {
        msgbox(hwnd, "展開に失敗しました", MB_OK);
        return;
    }
    // 実行中でも差し替えられるよう、既存の exe はリネームで退ける
    let mut placed = 0;
    for name in ["TouchCursorMCP.exe", "mcp-call.exe"] {
        let srcf = dir.join(name);
        if !srcf.exists() {
            continue;
        }
        let dst = settings_path().with_file_name(name);
        if dst.exists() {
            let old = dst.with_extension("old");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&dst, &old);
        }
        if std::fs::copy(&srcf, &dst).is_err() {
            msgbox(hwnd, "exe の配置に失敗しました", MB_OK);
            return;
        }
        placed += 1;
    }
    if placed == 0 {
        msgbox(hwnd, "zip の中に exe が見つかりませんでした", MB_OK);
        return;
    }
    state().mcp_version = tag.clone();
    save_settings();
    msgbox(
        hwnd,
        &format!(
            "TouchCursorMCP {} をインストールしました。\nパッドの MCP ボタンから起動できます。",
            tag
        ),
        MB_OK,
    );
}
