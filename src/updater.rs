//! アップデート確認： TouchCursor 自身の更新チェック・
//! ダウンロード・exe の差し替えと再起動を受け持つ

use std::os::windows::process::CommandExt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::ffi::{
    CREATE_NO_WINDOW,
    CloseHandle,
    DestroyWindow,
    EnableWindow,
    GetDlgItem,
    Hwnd,
    IDC_UPDATE_CHECK,
    IDOK,
    MB_OK,
    MB_OKCANCEL,
    PostMessageW,
    WM_UPDATE_CHECKED,
    WM_UPDATE_DOWNLOADED,
};
use crate::settings_ui::settings_hwnd;
use crate::state::{state};
use crate::install::{MUTEX_HANDLE};
use crate::tray::{refresh_tray_icon, tray_modify_icon};
use crate::ui::{msgbox};
// ---------- アップデート確認 (手動) ----------

pub(crate) fn parse_version(s: &str) -> (u32, u32, u32, u32) {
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

/// アップデート確認の結果受け渡し (MCP のインストールと同じ型)。
/// ワーカーはネットワークとファイルだけを担当し、結果をスロットに
/// 入れて PostMessage で本体窓 (UI スレッド) に知らせる。
/// ダイアログとトレイアイコン、exe の差し替えと再起動は UI 側が行う
enum UpdateMsg {
    CheckFailed(String),
    Latest,
    Available(String),
    Downloaded(Result<std::path::PathBuf, String>),
}

static UPDATE_BUSY: AtomicBool = AtomicBool::new(false);
static UPDATE_RESULT: Mutex<Option<UpdateMsg>> = Mutex::new(None);

fn store_update_result(msg: UpdateMsg) {
    if let Ok(mut slot) = UPDATE_RESULT.lock() {
        *slot = Some(msg);
    }
}

fn take_update_result() -> Option<UpdateMsg> {
    UPDATE_RESULT.lock().ok().and_then(|mut slot| slot.take())
}

/// アップデート確認・ダウンロードの実行中かどうか
/// (トレイアイコンの表示判定用： 実行中は青アイコンを保つ)
pub(crate) fn update_busy() -> bool {
    UPDATE_BUSY.load(Ordering::SeqCst)
}

/// アップデート確認の入口 (UI スレッド)。確認ワーカーを立てて
/// すぐ戻る。結果は WM_UPDATE_CHECKED で on_update_checked が受ける。
/// hwnd は本体窓 (トレイ／設定のどちらの入口でも本体窓が渡される)
pub(crate) fn check_update(hwnd: Hwnd) {
    if UPDATE_BUSY.swap(true, Ordering::SeqCst) {
        return; // 確認中 (トレイアイコンも青のまま)
    }
    let _ = take_update_result();
    tray_modify_icon(hwnd, state().icon_upd); // 確認中は青アイコン
    set_update_button_enabled(false); // 設定画面のボタンも実行中は非活性に
    std::thread::spawn(move || {
        let msg = check_latest();
        store_update_result(msg);
        unsafe { PostMessageW(hwnd, WM_UPDATE_CHECKED, 0, 0) };
    });
}

/// releases/latest の URL。末尾に時刻のクエリを付けて、
/// 経路上のキャッシュが古いリダイレクトを返し続けるのを避ける
/// (DE100 のモバイル回線で rc の公開後もしばらく旧タグを
/// 返した実測あり)。リダイレクト先の URL にはクエリは
/// 引き継がれないので、タグの読み取りには影響しない
pub(crate) fn latest_url(repo: &str) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("https://github.com/agent-myu/{}/releases/latest?t={}", repo, secs)
}

/// 最新版の確認 (ワーカー側。UI と状態には触らない)。
/// GitHub API は使わない (レート制限回避)。
/// releases/latest のリダイレクト先 URL 末尾が最新タグ
fn check_latest() -> UpdateMsg {
    let url = latest_url("TouchCursor");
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
            url.as_str(),
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let final_url = match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => return UpdateMsg::CheckFailed(curl_err("アップデート情報を取得できませんでした", &o)),
        Err(e) => {
            return UpdateMsg::CheckFailed(format!("curl.exe を起動できませんでした: {}", e));
        }
    };
    let tag = match final_url.rsplit("/tag/").next() {
        Some(t) if t.starts_with('v') => t.to_string(),
        _ => return UpdateMsg::CheckFailed("最新版のタグを読み取れませんでした".to_string()),
    };
    if parse_version(&tag) <= parse_version(env!("CARGO_PKG_VERSION")) {
        return UpdateMsg::Latest;
    }
    UpdateMsg::Available(tag)
}

/// 確認結果の受け取り (本体窓・UI スレッド)。確認ダイアログを出し、
/// OK ならダウンロードワーカーへ進む
pub(crate) fn on_update_checked(hwnd: Hwnd) {
    match take_update_result() {
        Some(UpdateMsg::CheckFailed(m)) => {
            msgbox(hwnd, &m, MB_OK);
            finish_update(hwnd);
        }
        Some(UpdateMsg::Latest) => {
            msgbox(hwnd, &format!("最新版です (v{})", env!("CARGO_PKG_VERSION")), MB_OK);
            finish_update(hwnd);
        }
        Some(UpdateMsg::Available(tag)) => {
            if msgbox(
                hwnd,
                &format!("新しいバージョン {} があります。更新しますか？", tag),
                MB_OKCANCEL,
            ) == IDOK
            {
                std::thread::spawn(move || {
                    let result = download_update(&tag);
                    store_update_result(UpdateMsg::Downloaded(result));
                    unsafe { PostMessageW(hwnd, WM_UPDATE_DOWNLOADED, 0, 0) };
                });
            } else {
                finish_update(hwnd);
            }
        }
        _ => finish_update(hwnd),
    }
}

/// 新版の zip を取得して展開する (ワーカー側)。展開先のフォルダを返す
fn download_update(tag: &str) -> Result<std::path::PathBuf, String> {
    let url = format!(
        "https://github.com/agent-myu/TouchCursor/releases/download/{}/TouchCursor.zip",
        tag
    );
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
        Ok(o) => return Err(curl_err("ダウンロードに失敗しました", &o)),
        Err(e) => return Err(format!("curl.exe を起動できませんでした: {}", e)),
    }
    let ex = std::process::Command::new("tar.exe")
        .args(["-xf", zip.to_str().unwrap_or(""), "-C", dir.to_str().unwrap_or("")])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if !matches!(ex, Ok(s) if s.success()) {
        return Err("展開に失敗しました".to_string());
    }
    Ok(dir)
}

/// ダウンロード結果の受け取り (本体窓・UI スレッド)。
/// exe の差し替えと再起動はここで行う (従来どおり)
pub(crate) fn on_update_downloaded(hwnd: Hwnd) {
    let dir = match take_update_result() {
        Some(UpdateMsg::Downloaded(Ok(dir))) => dir,
        Some(UpdateMsg::Downloaded(Err(m))) => {
            msgbox(hwnd, &m, MB_OK);
            finish_update(hwnd);
            return;
        }
        _ => {
            finish_update(hwnd);
            return;
        }
    };
    let new_exe = dir.join("TouchCursor.exe");
    let cur_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => {
            finish_update(hwnd);
            return;
        }
    };
    let old_exe = cur_exe.with_extension("old");
    let _ = std::fs::remove_file(&old_exe);
    if std::fs::rename(&cur_exe, &old_exe).is_err() {
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        finish_update(hwnd);
        return;
    }
    if std::fs::copy(&new_exe, &cur_exe).is_err() {
        let _ = std::fs::rename(&old_exe, &cur_exe);
        msgbox(hwnd, "exe の差し替えに失敗しました", MB_OK);
        finish_update(hwnd);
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

/// アップデート確認の締め (UI スレッド)：アイコンと実行中フラグを戻す
fn finish_update(hwnd: Hwnd) {
    UPDATE_BUSY.store(false, Ordering::SeqCst);
    set_update_button_enabled(true);
    refresh_tray_icon(hwnd);
}

/// 設定画面の「アップデートを確認」ボタンの有効／無効を切り替える
/// (設定画面が開いていなければ何もしない)
fn set_update_button_enabled(on: bool) {
    let s = settings_hwnd();
    if s != 0 {
        unsafe {
            let h = GetDlgItem(s, IDC_UPDATE_CHECK as i32);
            if h != 0 {
                EnableWindow(h, on as i32);
            }
        }
    }
}

/// 設定画面を開いた時点で確認中なら、ボタンの状態を実態に合わせる
pub(crate) fn sync_update_button(settings_hwnd: Hwnd) {
    unsafe {
        let h = GetDlgItem(settings_hwnd, IDC_UPDATE_CHECK as i32);
        if h != 0 {
            EnableWindow(h, (!UPDATE_BUSY.load(Ordering::SeqCst)) as i32);
        }
    }
}
