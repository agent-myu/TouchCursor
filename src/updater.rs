//! アップデート確認 (main.rs から機械的に分割。振る舞い変更なし)

use std::os::windows::process::CommandExt;
use crate::ffi::{
    CREATE_NO_WINDOW,
    CloseHandle,
    DestroyWindow,
    Hwnd,
    IDOK,
    MB_OK,
    MB_OKCANCEL,
};
use crate::state::{state};
use crate::install::{MUTEX_HANDLE};
use crate::tray::{refresh_tray_icon, tray_modify_icon};
use crate::ui::{msgbox};
// ---------- アップデート確認 (手動) ----------

pub(crate) fn parse_version(s: &str) -> (u32, u32, u32) {
    touch_cursor::logic::parse_version(s)
}

pub(crate) fn curl_err(prefix: &str, out: &std::process::Output) -> String {
    let e = String::from_utf8_lossy(&out.stderr);
    let e = e.trim();
    if e.is_empty() {
        format!("{} (curl 終了コード: {:?})", prefix, out.status.code())
    } else {
        // バイト単位で切るとマルチバイト文字の途中でパニックするため文字数で切る
        let head: String = e.chars().take(200).collect();
        format!("{}\n{}", prefix, head)
    }
}

pub(crate) fn check_update(hwnd: Hwnd) {
    tray_modify_icon(hwnd, state().icon_upd); // 確認中は青アイコン
    let current = env!("CARGO_PKG_VERSION");
    // GitHub API は使わない (レート制限回避)。
    // releases/latest のリダイレクト先 URL 末尾が最新タグ。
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
            "https://github.com/agent-myu/TouchCursor/releases/latest",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let final_url = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &curl_err("アップデート情報を取得できませんでした", &o), MB_OK);
            return;
        }
        Err(e) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    };
    let tag = match final_url.rsplit("/tag/").next() {
        Some(t) if t.starts_with('v') => t.to_string(),
        _ => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, "最新版のタグを読み取れませんでした", MB_OK);
            return;
        }
    };
    if parse_version(&tag) <= parse_version(current) {
        refresh_tray_icon(hwnd);
        msgbox(hwnd, &format!("最新版です (v{})", current), MB_OK);
        return;
    }
    let url = format!(
        "https://github.com/agent-myu/TouchCursor/releases/download/{}/TouchCursor.zip",
        tag
    );
    if msgbox(
        hwnd,
        &format!("新しいバージョン {} があります。更新しますか？", tag),
        MB_OKCANCEL,
    ) != IDOK
    {
        refresh_tray_icon(hwnd);
        return;
    }
    let dir = std::env::temp_dir().join("TouchCursor-update");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let zip = dir.join("TouchCursor.zip");
    let dl = std::process::Command::new("curl.exe")
        .args(["-fsSL", "--connect-timeout", "10", "--max-time", "60", "-o", zip.to_str().unwrap_or(""), &url])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match dl {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &curl_err("ダウンロードに失敗しました", &o), MB_OK);
            return;
        }
        Err(e) => {
            refresh_tray_icon(hwnd);
            msgbox(hwnd, &format!("curl.exe を起動できませんでした: {}", e), MB_OK);
            return;
        }
    }
    let ex = std::process::Command::new("tar.exe")
        .args(["-xf", zip.to_str().unwrap_or(""), "-C", dir.to_str().unwrap_or("")])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if !matches!(ex, Ok(s) if s.success()) {
        refresh_tray_icon(hwnd);
        msgbox(hwnd, "展開に失敗しました", MB_OK);
        return;
    }
    let new_exe = dir.join("TouchCursor.exe");
    let cur_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => {
            refresh_tray_icon(hwnd);
            return;
        }
    };
    let old_exe = cur_exe.with_extension("old");
    let _ = std::fs::remove_file(&old_exe);
    if std::fs::rename(&cur_exe, &old_exe).is_err() {
        refresh_tray_icon(hwnd);
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        return;
    }
    if std::fs::copy(&new_exe, &cur_exe).is_err() {
        let _ = std::fs::rename(&old_exe, &cur_exe);
        refresh_tray_icon(hwnd);
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        return;
    }
    // 新版が二重起動チェックに引っかからないよう、先にミューテックスを手放す
    unsafe {
        if MUTEX_HANDLE != 0 {
            CloseHandle(MUTEX_HANDLE);
            MUTEX_HANDLE = 0;
        }
    }
    let _ = std::process::Command::new(&cur_exe).spawn();
    // PostQuitMessage を直接呼ばず DestroyWindow 経由で終える
    // (WM_DESTROY 側のトレイアイコン削除とホットキー解除を通すため)
    unsafe { DestroyWindow(hwnd) };
}
