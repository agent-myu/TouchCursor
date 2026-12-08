//! TouchCursorMCP 連携： 子プロセスの起動・監視・停止と、
//! MCP の導入 (インストール／アップデート確認) を受け持つ

use std::os::windows::process::CommandExt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::ffi::{
    CREATE_NO_WINDOW,
    CloseHandle,
    DuplicateHandle,
    EnableWindow,
    GetCurrentProcess,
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
    PostMessageW,
    Rect,
    SetWindowTextW,
    Shell_NotifyIconW,
    WM_MCP_CHILD_EXITED,
    WM_MCP_INSTALL_CHECKED,
    WM_MCP_INSTALL_DONE,
    WM_MCP_SYNC_DISPLAY,
    WaitForSingleObject,

    DUPLICATE_SAME_ACCESS,
    GetFileVersionInfoSizeW,
    GetFileVersionInfoW,
    VS_FFI_SIGNATURE,
    VS_FIXEDFILEINFO,
    VerQueryValueW,
};
use crate::settings_ui::settings_hwnd;
use crate::state::{Mode, save_settings, settings_path, state};
use crate::pad::{BTN_SIZE, kb_rect, set_mode, work_area};
use crate::tray::{tray_data};
use crate::updater::{curl_err, parse_version};
use crate::ui::{msgbox, wide};
/// MCP呼び出しパッド (キーボードボタンの左隣)。押すとブリッジを起動するだけ。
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
            // 監視スレッドへは Child のプロセスハンドルを複製して渡す。
            // PID から開き直すと、起動直後に stop_mcp が走った場合や
            // PID の再利用と競合し得るので、ハンドル経由に統一する
            let watch = duplicate_process_handle(&child);
            state().mcp_child = Some(child);
            spawn_mcp_watcher(hwnd, watch);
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

/// MCP の開始／終了を、開いている設定画面の表示にも伝える
/// (トレイ／パッド／監視など、どの経路で状態が変わっても
/// 「動作状況」が実態に追いつくように)
fn notify_mcp_state_changed() {
    let s = settings_hwnd();
    if s != 0 {
        unsafe { PostMessageW(s, WM_MCP_SYNC_DISPLAY, 0, 0) };
    }
}

/// MCP中 に入る (パッドを退かせ、トレイに状態を出す)。
/// 状態の借用は短く区切り、set_mode (内部で state() を取り直す)
/// とは重ねない
pub(crate) fn enter_mcp(hwnd: Hwnd) {
    let was_pad = {
        let st = state();
        if st.mcp_active {
            return;
        }
        st.mcp_active = true;
        st.mcp_prev_pad = st.mode == Mode::Pad;
        st.mcp_prev_pad
    };
    if was_pad {
        set_mode(hwnd, Mode::Hidden);
    }
    let mut d = tray_data(hwnd);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut d) };
    notify_mcp_state_changed();
}

/// MCP中 を終える (パッドを元に戻す)
fn exit_mcp(hwnd: Hwnd) {
    let restore_pad = {
        let st = state();
        if !st.mcp_active {
            return;
        }
        st.mcp_active = false;
        let prev = st.mcp_prev_pad;
        st.mcp_prev_pad = false;
        prev
    };
    let mut d = tray_data(hwnd);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut d) };
    if restore_pad {
        set_mode(hwnd, Mode::Pad);
    }
    notify_mcp_state_changed();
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
    let done = {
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
        }
        done
    };
    if done {
        exit_mcp(hwnd);
    }
}

/// Child のプロセスハンドルを複製する (監視スレッドへ渡す用)。
/// Child の所有権は状態側に残したままにできる。失敗したら 0
fn duplicate_process_handle(child: &std::process::Child) -> isize {
    use std::os::windows::io::AsRawHandle;
    unsafe {
        let me = GetCurrentProcess();
        let mut dup: isize = 0;
        if DuplicateHandle(me, child.as_raw_handle() as isize, me, &mut dup, 0, 0, DUPLICATE_SAME_ACCESS) == 0 {
            return 0;
        }
        dup
    }
}

/// 子プロセスの終了を監視スレッドで待つ。スレッドはプロセス
/// ハンドルで待つだけで、状態には触らない。終わったら本体窓へ
/// 通知し、後始末は UI スレッド側 (on_mcp_child_exited) が行う。
/// 待つのは launch 時に複製したハンドルで、PID から開き直さない
fn spawn_mcp_watcher(main: Hwnd, handle: isize) {
    if handle == 0 {
        return; // 複製できなければタイマの定期確認が拾う
    }
    std::thread::spawn(move || unsafe {
        WaitForSingleObject(handle, INFINITE);
        CloseHandle(handle);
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

/// exe のバージョンリソースから FileVersion を取り出す。
/// 数値フィールド (VS_FIXEDFILEINFO) には "-rc.N" が入らないため
/// 文字列を正とし、文字列が引けないときだけ数値から組み立てる。
/// 言語／コードページは Translation から引き、引けなければ
/// 代表的な組 (en-US / ja) を試す
fn exe_file_version(path: &std::path::Path) -> Option<String> {
    use std::ffi::c_void;
    use touch_cursor::logic::{version_sub_block, with_v_prefix};
    let wpath = wide(&path.to_string_lossy());
    unsafe {
        let mut handle: u32 = 0;
        let size = GetFileVersionInfoSizeW(wpath.as_ptr(), &mut handle);
        // 破損した exe で極端なサイズが返った場合の OOM 防止に上限を置く
        if size == 0 || size > 4 * 1024 * 1024 {
            return None;
        }
        // u32 の Vec で確保して先頭の 4 バイト境界を保証する。
        // 内部の読み取りはアラインメントを仮定せず read_unaligned で行う
        let mut block = vec![0u32; (size as usize).div_ceil(4)];
        if GetFileVersionInfoW(wpath.as_ptr(), 0, size, block.as_mut_ptr() as *mut c_void) == 0 {
            return None;
        }
        let base = block.as_ptr() as *const c_void;
        let query = |sub: &str| -> Option<(*const c_void, u32)> {
            let wsub = wide(sub);
            let mut ptr: *mut c_void = std::ptr::null_mut();
            let mut len: u32 = 0;
            if VerQueryValueW(base, wsub.as_ptr(), &mut ptr, &mut len) != 0 && !ptr.is_null() && len > 0 {
                Some((ptr, len))
            } else {
                None
            }
        };
        // 言語／コードページの候補： Translation の全エントリを
        // 筆頭に、代表組 (en-US / ja / 言語ニュートラル) を試す
        let mut pairs: Vec<(u16, u16)> = Vec::new();
        if let Some((ptr, len)) = query("\\VarFileInfo\\Translation") {
            for i in 0..(len as usize / 4) {
                let v = std::ptr::read_unaligned((ptr as *const u32).add(i));
                let pair = ((v & 0xFFFF) as u16, (v >> 16) as u16);
                if !pairs.contains(&pair) {
                    pairs.push(pair);
                }
            }
        }
        for p in [
            (0x0409u16, 0x04b0u16),
            (0x0411, 0x04b0),
            (0x0000, 0x04b0),
            (0x0409, 0x0000),
        ] {
            if !pairs.contains(&p) {
                pairs.push(p);
            }
        }
        for (lang, cp) in pairs {
            if let Some((ptr, len)) = query(&version_sub_block(lang, cp)) {
                let up = ptr as *const u16;
                let units: Vec<u16> = (0..len as usize)
                    .map(|i| std::ptr::read_unaligned(up.add(i)))
                    .collect();
                let s = String::from_utf16_lossy(&units);
                let s = s.trim_end_matches('\0').trim();
                if !s.is_empty() {
                    return Some(with_v_prefix(s));
                }
            }
        }
        // 数値フォールバック： VS_FIXEDFILEINFO を型で読む
        if let Some((ptr, len)) = query("\\") {
            if len as usize >= std::mem::size_of::<VS_FIXEDFILEINFO>() {
                let info = std::ptr::read_unaligned(ptr as *const VS_FIXEDFILEINFO);
                if info.dwSignature == VS_FFI_SIGNATURE as u32 {
                    let ms = info.dwFileVersionMS;
                    let ls = info.dwFileVersionLS;
                    return Some(format!("v{}.{}.{}", ms >> 16, ms & 0xFFFF, ls >> 16));
                }
            }
        }
        None
    }
}

/// 表示と比較に使う「現在の MCP の版」。exe のバージョン
/// リソースが正で、単体更新や手動差し替えにも追随する。
/// 取れないときだけ ini の記録 (TC 自身が導入したときの版) へ落とす
fn current_mcp_version() -> String {
    let path = settings_path().with_file_name("TouchCursorMCP.exe");
    if path.exists() {
        if let Some(v) = exe_file_version(&path) {
            return v;
        }
    }
    state().mcp_version.clone()
}

/// MCP タブの表示を実態に合わせる。行ごとに状況とボタンを対応させる：
/// 導入状況 (exe があるかどうかと exe の版) とボタン (インストール／アップデートを確認)、
/// 動作状況 (自分の子として動いているかどうか) とボタン (起動／再起動)。
/// 動作状況は TC から見た状態で、別に単独で動いている MCP は見えない
pub(crate) fn refresh_mcp_status(settings_hwnd: Hwnd) {
    let installed = settings_path().with_file_name("TouchCursorMCP.exe").exists();
    unsafe {
        let set = |id: usize, s: &str| {
            let h = GetDlgItem(settings_hwnd, id as i32);
            if h != 0 {
                SetWindowTextW(h, wide(s).as_ptr());
            }
        };
        // 導入の実行中は導入状況の行を進捗表示が握っているので、
        // 実態表示で上書きしない (子の終了通知などで呼ばれる)
        if !INSTALL_BUSY.load(Ordering::SeqCst) {
            let ver = if installed { current_mcp_version() } else { String::new() };
            let text = if !installed {
                "導入状況：未導入".to_string()
            } else if ver.is_empty() {
                "導入状況：済み".to_string()
            } else {
                format!("導入状況：済み ({})", ver)
            };
            set(IDC_MCP_STATUS, &text);
            set(IDC_MCP_INSTALL, if installed { "アップデートを確認" } else { "インストール" });
        }
    }
    refresh_mcp_app_status(settings_hwnd);
}

/// 動作状況の行と起動／再起動ボタンだけを実態に合わせる
/// (導入の実行中でもこちらは進捗表示と競合しない)
fn refresh_mcp_app_status(settings_hwnd: Hwnd) {
    let active = state().mcp_active;
    unsafe {
        let set = |id: usize, s: &str| {
            let h = GetDlgItem(settings_hwnd, id as i32);
            if h != 0 {
                SetWindowTextW(h, wide(s).as_ptr());
            }
        };
        set(IDC_MCP_APP_STATUS, if active { "動作状況：起動中" } else { "動作状況：停止中" });
        set(IDC_MCP_RESTART, if active { "再起動" } else { "起動" });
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
/// 導入の進み具合の文言 (設定画面の導入状況行に出す)。差し替えるのは
/// 本体窓側の節目だけで、ワーカーは触らない
static INSTALL_PHASE: Mutex<String> = Mutex::new(String::new());
/// 進行中の導入が「更新」かどうか (進捗文言と完了メッセージの
/// 出し分け用)。本体窓側だけで読み書きする
static INSTALL_IS_UPDATE: AtomicBool = AtomicBool::new(false);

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
/// 本体窓の on_install_checked が受ける (自前アップデートと同じ流儀：
/// 通知先は本体窓に統一し、版の記録と実行中フラグの解除は本体窓側で
/// 行う。設定画面へは表示の追いつきだけを送るので、途中で設定画面を
/// 閉じても導入は最後まで進み、開き直しても二重に走らない)
pub(crate) fn install_mcp(main: Hwnd) {
    if INSTALL_BUSY.swap(true, Ordering::SeqCst) {
        return; // 実行中 (ボタンも無効化されている)
    }
    let _ = take_install_result(); // 前回の残りがあれば掃除
    set_install_phase("導入状況：確認中…");
    // exe の版と比較する (自前アップデートと同じ流儀)
    let installed = if settings_path().with_file_name("TouchCursorMCP.exe").exists() {
        current_mcp_version()
    } else {
        String::new()
    };
    std::thread::spawn(move || {
        let msg = check_latest(&installed);
        store_install_result(msg);
        unsafe { PostMessageW(main, WM_MCP_INSTALL_CHECKED, 0, 0) };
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

/// 確認結果の受け取り (本体窓・UI スレッド)。確認ダイアログを出し、
/// 導入が決まれば導入ワーカーへ進む
pub(crate) fn on_install_checked(main: Hwnd) {
    match take_install_result() {
        Some(InstallMsg::CheckFailed(m)) => {
            msgbox(main, &m, MB_OK);
            finish_install();
        }
        Some(InstallMsg::Latest(v)) => {
            msgbox(main, &format!("TouchCursorMCP は最新版です ({})", v), MB_OK);
            finish_install();
        }
        Some(InstallMsg::Available { tag, current }) => {
            if current.is_empty() {
                // 新規導入は確認なしでそのまま導入する (従来どおり)
                start_install_apply(main, tag, false);
            } else if msgbox(
                main,
                &format!("新しいバージョン {} があります（現在 {}）。更新しますか？", tag, current),
                MB_OKCANCEL,
            ) == IDOK
            {
                start_install_apply(main, tag, true);
            } else {
                finish_install();
            }
        }
        _ => finish_install(),
    }
}

/// 導入ワーカーを立てる (本体窓側から呼ぶ)。
/// 結果は WM_MCP_INSTALL_DONE で on_install_done が受ける
fn start_install_apply(main: Hwnd, tag: String, update: bool) {
    INSTALL_IS_UPDATE.store(update, Ordering::SeqCst);
    set_install_phase(if update {
        "導入状況：更新中…"
    } else {
        "導入状況：インストール中…"
    });
    std::thread::spawn(move || {
        let result = apply_install(&tag).map(|_| tag);
        store_install_result(InstallMsg::Done(result));
        unsafe { PostMessageW(main, WM_MCP_INSTALL_DONE, 0, 0) };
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
    // 実行中でも差し替えられるよう、既存の exe はリネームで退ける。
    // 配置に失敗したら退避分を元へ戻す (自前アップデートと同じ流儀)
    let mut replaced: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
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
            if std::fs::rename(&dst, &old).is_err() {
                rollback_install(&replaced);
                return Err("exe の配置に失敗しました".to_string());
            }
            replaced.push((dst.clone(), old));
        }
        if std::fs::copy(&srcf, &dst).is_err() {
            rollback_install(&replaced);
            return Err("exe の配置に失敗しました".to_string());
        }
        placed += 1;
    }
    if placed == 0 {
        rollback_install(&replaced);
        return Err("zip の中に exe が見つかりませんでした".to_string());
    }
    // 成功したら退避した .old と一時フォルダを掃除する
    // (.old は実行中だと消せないことがある。その場合は次回の
    // 導入時に退避前の掃除で消える)
    for (_, old) in &replaced {
        let _ = std::fs::remove_file(old);
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

/// 配置に失敗したとき、リネームで退避した exe を元の場所へ戻す
fn rollback_install(replaced: &[(std::path::PathBuf, std::path::PathBuf)]) {
    for (dst, old) in replaced {
        if old.exists() {
            let _ = std::fs::remove_file(dst);
            let _ = std::fs::rename(old, dst);
        }
    }
}

/// 導入結果の受け取り (本体窓・UI スレッド)。版の記録と保存は
/// ここで行うので、設定画面が閉じられていても漏れない
pub(crate) fn on_install_done(main: Hwnd) {
    match take_install_result() {
        Some(InstallMsg::Done(Ok(tag))) => {
            let update = INSTALL_IS_UPDATE.load(Ordering::SeqCst);
            state().mcp_version = tag.clone();
            save_settings();
            if update {
                msgbox(
                    main,
                    &format!(
                        "TouchCursorMCP {} に更新しました。起動中の場合は「再起動」で反映されます。",
                        tag
                    ),
                    MB_OK,
                );
            } else {
                msgbox(
                    main,
                    &format!(
                        "TouchCursorMCP {} をインストールしました。\n画面のMCP呼び出しパッドから起動できます。",
                        tag
                    ),
                    MB_OK,
                );
            }
        }
        Some(InstallMsg::Done(Err(m))) => {
            msgbox(main, &m, MB_OK);
        }
        _ => {}
    }
    finish_install();
}

/// 進捗文言を差し替えて、開いている設定画面の表示へ反映する
fn set_install_phase(phase: &str) {
    if let Ok(mut p) = INSTALL_PHASE.lock() {
        *p = phase.to_string();
    }
    sync_install_display();
}

/// 設定画面が開いていれば、導入まわりの表示 (進捗文言・ボタンの
/// 有効状態・各状況行) を実態に合わせる。本体窓側の節目と、
/// 設定画面を開いた直後・本体窓からの通知 (WM_MCP_SYNC_DISPLAY)
/// で呼ばれる
pub(crate) fn sync_install_display() {
    let s = settings_hwnd();
    if s == 0 {
        return;
    }
    if INSTALL_BUSY.load(Ordering::SeqCst) {
        set_install_enabled(s, false);
        let phase = INSTALL_PHASE.lock().map(|p| p.clone()).unwrap_or_default();
        if !phase.is_empty() {
            unsafe {
                let h = GetDlgItem(s, IDC_MCP_STATUS as i32);
                if h != 0 {
                    SetWindowTextW(h, wide(&phase).as_ptr());
                }
            }
        }
        refresh_mcp_app_status(s);
    } else {
        set_install_enabled(s, true);
        refresh_mcp_status(s);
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

/// インストール処理の締め (本体窓・UI スレッド)：実行中フラグを
/// 戻し、設定画面の表示を実態へ合わせる
fn finish_install() {
    INSTALL_BUSY.store(false, Ordering::SeqCst);
    sync_install_display();
}
