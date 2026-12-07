//! TouchCursorMCP 連携 (main.rs から機械的に分割。振る舞い変更なし)

use std::os::windows::process::CommandExt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::ffi::{
    CREATE_NO_WINDOW,
    CloseHandle,
    EnableWindow,
    GetDlgItem,
    Hwnd,
    IDC_MCP_APP_STATUS,
    IDC_MCP_INSTALL,
    IDC_MCP_RESTART,
    IDC_MCP_STATUS,
    IDOK,
    INFINITE,
    MB_OK,
    MB_OKCANCEL,
    MessageBoxW,
    NIM_MODIFY,
    OpenProcess,
    PostMessageW,
    Rect,
    SYNCHRONIZE,
    SetWindowTextW,
    Shell_NotifyIconW,
    WM_MCP_CHILD_EXITED,
    WM_MCP_INSTALL_CHECKED,
    WM_MCP_INSTALL_DONE,
    WaitForSingleObject,
};
use crate::settings_ui::settings_hwnd;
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
            let pid = child.id();
            state().mcp_child = Some(child);
            spawn_mcp_watcher(hwnd, pid);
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

/// 子プロセスの終了を見張る (タイマの定期確認と、監視スレッドからの
/// 通知の両方から呼ばれる。終わっていれば後始末をする)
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

/// 子プロセスの終了を監視スレッドで待つ。スレッドはプロセス
/// ハンドルで待つだけで、状態には触らない。終わったら本体窓へ
/// 通知し、後始末は UI スレッド側 (on_mcp_child_exited) が行う。
/// PID から開くので Child の所有権は状態側に残したままにできる
fn spawn_mcp_watcher(main: Hwnd, pid: u32) {
    std::thread::spawn(move || unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if h == 0 {
            return; // 開けなければタイマの定期確認が拾う
        }
        WaitForSingleObject(h, INFINITE);
        CloseHandle(h);
        PostMessageW(main, WM_MCP_CHILD_EXITED, 0, 0);
    });
}

/// 監視スレッドからの「子が終わった」通知 (本体窓が受ける)。
/// 実態確認と後始末は watch_mcp に任せ、設定画面が開いていれば
/// 表示の追いつき用に同じ通知を転送する
pub(crate) fn on_mcp_child_exited(main: Hwnd) {
    watch_mcp(main);
    let s = settings_hwnd();
    if s != 0 {
        unsafe { PostMessageW(s, WM_MCP_CHILD_EXITED, 0, 0) };
    }
}

// ---------- TouchCursorMCP 連携 ----------
// 起動・監視・停止は launch_mcp / watch_mcp / stop_mcp (MCP ボタン近く) を参照

/// MCP タブの表示を実態に合わせる。行ごとに状況とボタンを対応させる：
/// 導入状況 (exe があるかどうかと記録済みの版) とボタン (インストール／アップデートを確認)、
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
        set(IDC_MCP_INSTALL, if installed { "アップデートを確認" } else { "インストール" });
        set(IDC_MCP_APP_STATUS, app_text);
        set(IDC_MCP_RESTART, if state().mcp_active { "再起動" } else { "起動" });
    }
}

/// インストール／アップデート確認の結果受け渡し。
/// ワーカーはネットワークとファイルだけを担当し、結果をこの
/// スロットに入れて PostMessage で UI スレッドに知らせる。
/// ダイアログと状態 (state) に触るのは UI スレッド側だけ
enum InstallMsg {
    CheckFailed(String),
    Latest(String),
    Available { tag: String, current: String },
    Done(Result<String, String>),
}

static INSTALL_BUSY: AtomicBool = AtomicBool::new(false);
static INSTALL_RESULT: Mutex<Option<InstallMsg>> = Mutex::new(None);

fn store_install_result(msg: InstallMsg) {
    if let Ok(mut slot) = INSTALL_RESULT.lock() {
        *slot = Some(msg);
    }
}

fn take_install_result() -> Option<InstallMsg> {
    INSTALL_RESULT.lock().ok().and_then(|mut slot| slot.take())
}

/// インストール／アップデート確認の入口 (UI スレッド)。
/// 確認ワーカーを立ててすぐ戻る。結果は WM_MCP_INSTALL_CHECKED で
/// on_install_checked が受ける
pub(crate) fn install_mcp(settings_hwnd: Hwnd) {
    if INSTALL_BUSY.swap(true, Ordering::SeqCst) {
        return; // 実行中 (ボタンも無効化されている)
    }
    let _ = take_install_result(); // 前回の残りがあれば掃除
    set_install_busy(settings_hwnd, "導入状況：確認中…");
    // 記録済みの版と比較する (自前アップデートと同じ流儀)
    let installed = if settings_path().with_file_name("TouchCursorMCP.exe").exists() {
        state().mcp_version.clone()
    } else {
        String::new()
    };
    std::thread::spawn(move || {
        let msg = check_latest(&installed);
        store_install_result(msg);
        unsafe { PostMessageW(settings_hwnd, WM_MCP_INSTALL_CHECKED, 0, 0) };
    });
}

/// 最新版の確認 (ワーカー側。UI と状態には触らない)。
/// 取得方法は自前アップデートと同じ (curl、GitHub API は使わない)
fn check_latest(installed: &str) -> InstallMsg {
    let url = crate::updater::latest_url("TouchCursorMCP");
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
        Ok(o) => return InstallMsg::CheckFailed(curl_err("MCP の情報を取得できませんでした", &o)),
        Err(e) => {
            return InstallMsg::CheckFailed(format!("curl.exe を起動できませんでした: {}", e));
        }
    };
    let tag = match final_url.rsplit("/tag/").next() {
        Some(t) if t.starts_with('v') => t.to_string(),
        _ => return InstallMsg::CheckFailed("最新版のタグを読み取れませんでした".to_string()),
    };
    if !installed.is_empty() && parse_version(&tag) <= parse_version(installed) {
        return InstallMsg::Latest(installed.to_string());
    }
    InstallMsg::Available { tag, current: installed.to_string() }
}

/// 確認結果の受け取り (UI スレッド)。確認ダイアログを出し、
/// 導入が決まれば導入ワーカーへ進む
pub(crate) fn on_install_checked(settings_hwnd: Hwnd) {
    match take_install_result() {
        Some(InstallMsg::CheckFailed(m)) => {
            msgbox(settings_hwnd, &m, MB_OK);
            finish_install(settings_hwnd);
        }
        Some(InstallMsg::Latest(v)) => {
            msgbox(settings_hwnd, &format!("TouchCursorMCP は最新版です ({})", v), MB_OK);
            finish_install(settings_hwnd);
        }
        Some(InstallMsg::Available { tag, current }) => {
            if current.is_empty() {
                // 新規導入は確認なしでそのまま導入する (従来どおり)
                start_install_apply(settings_hwnd, tag);
            } else if msgbox(
                settings_hwnd,
                &format!("新しいバージョン {} があります（現在 {}）。更新しますか？", tag, current),
                MB_OKCANCEL,
            ) == IDOK
            {
                start_install_apply(settings_hwnd, tag);
            } else {
                finish_install(settings_hwnd);
            }
        }
        _ => finish_install(settings_hwnd),
    }
}

/// 導入ワーカーを立てる (UI スレッドから呼ぶ)。
/// 結果は WM_MCP_INSTALL_DONE で on_install_done が受ける
fn start_install_apply(settings_hwnd: Hwnd, tag: String) {
    set_install_busy(settings_hwnd, "導入状況：導入中…");
    std::thread::spawn(move || {
        let result = apply_install(&tag).map(|_| tag);
        store_install_result(InstallMsg::Done(result));
        unsafe { PostMessageW(settings_hwnd, WM_MCP_INSTALL_DONE, 0, 0) };
    });
}

/// 最新版を取得して自分のフォルダに配置する (ワーカー側。
/// UI と状態には触らない)
fn apply_install(tag: &str) -> Result<(), String> {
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
            return Err("exe の配置に失敗しました".to_string());
        }
        placed += 1;
    }
    if placed == 0 {
        return Err("zip の中に exe が見つかりませんでした".to_string());
    }
    Ok(())
}

/// 導入結果の受け取り (UI スレッド)。版の記録と保存はここで行う
pub(crate) fn on_install_done(settings_hwnd: Hwnd) {
    match take_install_result() {
        Some(InstallMsg::Done(Ok(tag))) => {
            state().mcp_version = tag.clone();
            save_settings();
            msgbox(
                settings_hwnd,
                &format!(
                    "TouchCursorMCP {} をインストールしました。\nパッドの MCP ボタンから起動できます。",
                    tag
                ),
                MB_OK,
            );
        }
        Some(InstallMsg::Done(Err(m))) => {
            msgbox(settings_hwnd, &m, MB_OK);
        }
        _ => {}
    }
    finish_install(settings_hwnd);
}

/// 設定画面が閉じられたときの後始末。実行中フラグと結果スロットを
/// 空けておく (ワーカーが後から書いた結果は次回の入口で掃除される)
pub(crate) fn install_abandon() {
    INSTALL_BUSY.store(false, Ordering::SeqCst);
    let _ = take_install_result();
}

/// 実行中の表示：2つのボタンを無効化し、導入状況の行に進み具合を出す
fn set_install_busy(settings_hwnd: Hwnd, phase: &str) {
    set_install_enabled(settings_hwnd, false);
    unsafe {
        let h = GetDlgItem(settings_hwnd, IDC_MCP_STATUS as i32);
        if h != 0 {
            SetWindowTextW(h, wide(phase).as_ptr());
        }
    }
}

fn set_install_enabled(settings_hwnd: Hwnd, on: bool) {
    unsafe {
        for id in [IDC_MCP_INSTALL, IDC_MCP_RESTART] {
            let h = GetDlgItem(settings_hwnd, id as i32);
            if h != 0 {
                EnableWindow(h, on as i32);
            }
        }
    }
}

/// インストール処理の締め (UI スレッド)：ボタンを戻し、表示を実態へ
fn finish_install(settings_hwnd: Hwnd) {
    INSTALL_BUSY.store(false, Ordering::SeqCst);
    set_install_enabled(settings_hwnd, true);
    refresh_mcp_status(settings_hwnd);
}
