//! 配置・ショートカット・自動起動 (main.rs から機械的に分割。振る舞い変更なし)

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use crate::ffi::{
    CREATE_NO_WINDOW,
    CloseHandle,
    CoCreateInstance,
    CoInitializeEx,
    CoTaskMemFree,
    CoUninitialize,
    CreateMutexW,
    ERROR_ALREADY_EXISTS,
    GetExitCodeProcess,
    GetLastError,
    GetLongPathNameW,
    GetModuleFileNameW,
    Guid,
    HKEY_CURRENT_USER,
    KEY_SET_VALUE,
    REG_SZ,
    RegCloseKey,
    RegDeleteValueW,
    RegOpenKeyExW,
    RegSetValueExW,
    SHGetKnownFolderPath,
    ShellExecuteExW,
    ShellExecuteInfoW,
    Sleep,
    WaitForSingleObject,

    INFINITE,
    SEE_MASK_NOCLOSEPROCESS,
};
use crate::ui::{wide};
pub(crate) static mut MUTEX_HANDLE: isize = 0;

/// 二重起動チェック。アップデートの引き継ぎ直後は旧プロセスが
/// 手放すまで少し待つ（最大約3秒）。
pub(crate) fn acquire_instance_lock() -> bool {
    for _ in 0..6 {
        unsafe {
            let h = CreateMutexW(std::ptr::null_mut(), 0, wide("touch-cursor-single-instance").as_ptr());
            if h != 0 && GetLastError() != ERROR_ALREADY_EXISTS {
                MUTEX_HANDLE = h;
                return true;
            }
            if h != 0 {
                CloseHandle(h);
            }
            Sleep(500);
        }
    }
    false
}

pub(crate) fn exe_path_string() -> String {
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    buf.truncate(n);
    String::from_utf16_lossy(&buf)
}

// ---------- 配置 (AppData への自己展開) とショートカット ----------

fn install_dir() -> std::path::PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(base).join("TouchCursor")
}

const FOLDERID_DESKTOP: Guid = Guid {
    d1: 0xB4BFCC3A,
    d2: 0xDB2C,
    d3: 0x424C,
    d4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
};

fn desktop_dir() -> std::path::PathBuf {
    unsafe {
        let mut ptr: *mut u16 = std::ptr::null_mut();
        let hr = SHGetKnownFolderPath(&FOLDERID_DESKTOP, 0, 0, &mut ptr);
        if hr == 0 && !ptr.is_null() {
            let mut len = 0;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            CoTaskMemFree(ptr as *mut c_void);
            return std::path::PathBuf::from(s);
        }
    }
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    std::path::PathBuf::from(home).join("Desktop")
}

const CLSID_SHELL_LINK: Guid = Guid {
    d1: 0x00021401,
    d2: 0,
    d3: 0,
    d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_ISHELL_LINK_W: Guid = Guid {
    d1: 0x000214F9,
    d2: 0,
    d3: 0,
    d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};
const IID_IPERSIST_FILE: Guid = Guid {
    d1: 0x0000010B,
    d2: 0,
    d3: 0,
    d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46],
};

/// デスクトップに TouchCursor.lnk を作る (IShellLink)。
/// パッドの COM 利用と同じ素朴な vtable 呼び出しで済ませる
fn create_desktop_shortcut_for(exe: &str) -> bool {
    unsafe {
        let hr = CoInitializeEx(std::ptr::null_mut(), 0x2); // APARTMENTTHREADED
        let should_uninit = hr == 0 || hr == 1;
        let mut obj: *mut c_void = std::ptr::null_mut();
        // CLSCTX_INPROC_SERVER = 0x1
        let created = CoCreateInstance(
            &CLSID_SHELL_LINK,
            std::ptr::null_mut(),
            0x1,
            &IID_ISHELL_LINK_W,
            &mut obj,
        ) == 0
            && !obj.is_null();
        let mut result = false;
        if created {
            let vtbl = *(obj as *const *const usize);
            let set_path: extern "system" fn(*mut c_void, *const u16) -> i32 =
                std::mem::transmute(*vtbl.add(20));
            let set_workdir: extern "system" fn(*mut c_void, *const u16) -> i32 =
                std::mem::transmute(*vtbl.add(9));
            let set_icon: extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                std::mem::transmute(*vtbl.add(17));
            let exe_w = wide(exe);
            set_path(obj, exe_w.as_ptr());
            if let Some(dir) = std::path::Path::new(exe).parent() {
                let d = wide(&dir.to_string_lossy());
                set_workdir(obj, d.as_ptr());
            }
            set_icon(obj, exe_w.as_ptr(), 0);
            let qi: extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
                std::mem::transmute(*vtbl.add(0));
            let mut pf: *mut c_void = std::ptr::null_mut();
            if qi(obj, &IID_IPERSIST_FILE, &mut pf) == 0 && !pf.is_null() {
                let pv = *(pf as *const *const usize);
                // IPersistFile は IPersist (GetClassID=3) を継ぐので
                // IsDirty=4, Load=5, Save=6, SaveCompleted=7, GetCurFile=8
                let save: extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                    std::mem::transmute(*pv.add(6));
                let lnk = desktop_dir().join("TouchCursor.lnk");
                let lnk_w = wide(&lnk.to_string_lossy());
                result = save(pf, lnk_w.as_ptr(), 1) == 0;
                let rel: extern "system" fn(*mut c_void) -> u32 =
                    std::mem::transmute(*pv.add(2));
                rel(pf);
            }
            let release: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*vtbl.add(2));
            release(obj);
        }
        if should_uninit {
            CoUninitialize();
        }
        result
    }
}

pub(crate) fn create_desktop_shortcut() -> bool {
    create_desktop_shortcut_for(&exe_path_string())
}

pub(crate) fn shortcut_path() -> std::path::PathBuf {
    desktop_dir().join("TouchCursor.lnk")
}

/// ini の version= 行だけを書き換える (他の行はそのまま残す)
fn set_ini_version(dir: &std::path::Path, ver: &str) {
    let path = dir.join("TouchCursor.ini");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.starts_with("version=")).collect();
    let owned;
    if lines.is_empty() {
        owned = format!("version={}", ver);
        lines.push(&owned);
        let _ = std::fs::write(&path, lines.join("\n") + "\n");
        return;
    }
    let mut out = lines.join("\n");
    out.push_str(&format!("\nversion={}\n", ver));
    let _ = std::fs::write(&path, out);
}

/// パス比較用の正規化: `\\?\` プレフィックスを外し、
/// GetLongPathNameW で 8.3 短縮名を長い名前に直してから小文字化する。
/// 正規化できない (対象が存在しない等) ときはプレフィックス除去までで比べる
fn normalize_path(p: &std::path::Path) -> String {
    let s = p.to_string_lossy().into_owned();
    let stripped = match s.strip_prefix(r"\\?\") {
        Some(rest) => match rest.strip_prefix("UNC\\") {
            Some(unc) => format!(r"\\{}", unc),
            None => rest.to_string(),
        },
        None => s,
    };
    let w = wide(&stripped);
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetLongPathNameW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) };
    if n > 0 && (n as usize) <= buf.len() {
        String::from_utf16_lossy(&buf[..n as usize]).to_lowercase()
    } else {
        stripped.to_lowercase()
    }
}

/// 起動役: 配置先以外から起動されたら、自分を配置先
/// (%LocalAppData%\TouchCursor) へ置いて配置先から起動し直す。
/// true を返したら、このプロセスは役目を終えて終了する
pub(crate) fn bootstrap() -> bool {
    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return false,
    };
    let dir = install_dir();
    let target = dir.join("TouchCursor.exe");
    if normalize_path(&cur) == normalize_path(&target) {
        return false; // 配置先から起動された = 本体
    }
    let _ = std::fs::create_dir_all(&dir);
    let my_ver = touch_cursor::logic::parse_version(env!("CARGO_PKG_VERSION"));
    // 配置済みバージョンは ini の version= で管理する (専用ファイルは廃止)
    let installed_ver = std::fs::read_to_string(dir.join("TouchCursor.ini"))
        .map(|t| touch_cursor::logic::parse_version(&touch_cursor::logic::parse_settings(&t).version))
        .unwrap_or((0, 0, 0, 0));
    if !target.exists() || my_ver > installed_ver {
        // 配置先が実行中でも入れ替えられるようリネーム方式で差し替える
        let old = dir.join("TouchCursor.old");
        let _ = std::fs::remove_file(&old);
        if target.exists() {
            let _ = std::fs::rename(&target, &old);
        }
        if std::fs::copy(&cur, &target).is_ok() {
            // ini の引き継ぎ (配置先に無ければ、起動役の隣から移す)
            let dst_ini = dir.join("TouchCursor.ini");
            if !dst_ini.exists() {
                if let Some(cur_dir) = cur.parent() {
                    for name in ["TouchCursor.ini", "touch-cursor.ini"] {
                        let src_ini = cur_dir.join(name);
                        if src_ini.exists() {
                            let _ = std::fs::copy(&src_ini, &dst_ini);
                            break;
                        }
                    }
                }
            }
            // 配置した版を ini の version= に記録する
            set_ini_version(&dir, env!("CARGO_PKG_VERSION"));
        } else if old.exists() {
            let _ = std::fs::rename(&old, &target); // 失敗したら元に戻す
        }
    }
    // デスクトップショートカット (設定がオフなら作らない)
    let want_shortcut = std::fs::read_to_string(dir.join("TouchCursor.ini"))
        .map(|t| touch_cursor::logic::parse_settings(&t).shortcut)
        .unwrap_or(true);
    if want_shortcut && !shortcut_path().exists() {
        create_desktop_shortcut_for(&target.to_string_lossy());
    }
    match std::process::Command::new(&target).spawn() {
        Ok(_) => true,
        Err(_) => false, // 配置先を起動できないなら手元の exe で動く
    }
}

// ---------- 自動起動 ----------
// ユーザー権限: HKCU の Run キー (昇格なし)
// 管理者権限: タスクスケジューラ (Run キーからは昇格起動できないため)。
//   登録・解除は UAC で自分自身を昇格実行して行う (--autostart-admin)
const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_NAME: &str = "touch-cursor";

fn set_user_run(on: bool) -> bool {
    let sub = wide(RUN_KEY_PATH);
    let name = wide(AUTOSTART_NAME);
    unsafe {
        let mut hkey: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) != 0 {
            return false;
        }
        let ok = if on {
            let data = wide(&format!("\"{}\"", exe_path_string()));
            RegSetValueExW(
                hkey,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            ) == 0
        } else {
            RegDeleteValueW(hkey, name.as_ptr());
            true // 無いものを消すのも成功扱い
        };
        RegCloseKey(hkey);
        ok
    }
}

/// schtasks を実行する (昇格済みヘルパーの中身と、通常時の両方から使う)
pub(crate) fn run_schtasks(on: bool, exe: &str) -> i32 {
    let mut cmd = std::process::Command::new("schtasks");
    if on {
        let tr = format!("\"{}\"", exe);
        cmd.args(["/Create", "/SC", "ONLOGON", "/TN", AUTOSTART_NAME, "/TR", &tr, "/RL", "HIGHEST", "/F"]);
    } else {
        cmd.args(["/Delete", "/TN", AUTOSTART_NAME, "/F"]);
    }
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(_) => 1,
    }
}

/// 自分自身を UAC 昇格で起動し、タスクスケジューラ登録/解除をやらせて待つ
fn elevate_autostart(on: bool) -> bool {
    let exe = exe_path_string();
    let file = wide(&exe);
    let verb = wide("runas");
    let params = wide(&format!(
        "--autostart-admin {} \"{}\"",
        if on { "on" } else { "off" },
        exe
    ));
    let mut sei = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: 0,
        lp_verb: verb.as_ptr(),
        lp_file: file.as_ptr(),
        lp_parameters: params.as_ptr(),
        lp_directory: std::ptr::null(),
        n_show: 0, // SW_HIDE
        h_inst_app: 0,
        lp_id_list: std::ptr::null_mut(),
        lp_class: std::ptr::null(),
        hkey_class: 0,
        dw_hot_key: 0,
        h_icon: 0,
        h_process: 0,
    };
    unsafe {
        if ShellExecuteExW(&mut sei) == 0 || sei.h_process == 0 {
            return false; // UAC でキャンセルされた等
        }
        WaitForSingleObject(sei.h_process, INFINITE);
        let mut code: u32 = 1;
        GetExitCodeProcess(sei.h_process, &mut code);
        CloseHandle(sei.h_process);
        code == 0
    }
}

/// 自動起動の登録状態を old から new へ移す。失敗したら false。
/// 先に新しい登録を作ってから古い登録を消す： 途中で失敗したら
/// (UAC キャンセル等) 古い登録がそのまま残り、設定と実態が
/// 食い違わない。古い登録を消す段で失敗したら、新しい登録だけ
/// 戻して旧状態へ復旧する
pub(crate) fn apply_autostart(old: touch_cursor::logic::Autostart, new: touch_cursor::logic::Autostart) -> bool {
    use touch_cursor::logic::Autostart;
    if old == new {
        return true; // 登録先は配置先で固定なので、書き直しは不要
    }
    let added = match new {
        Autostart::User => set_user_run(true),
        Autostart::Admin => elevate_autostart(true),
        Autostart::Off => true,
    };
    if !added {
        return false; // 古い登録はまだ生きている
    }
    let removed = match old {
        Autostart::User => {
            set_user_run(false);
            true
        }
        Autostart::Admin => elevate_autostart(false),
        Autostart::Off => true,
    };
    if !removed {
        // 新旧の二重登録を避けるため、新しい登録だけ戻す
        match new {
            Autostart::User => {
                set_user_run(false);
            }
            Autostart::Admin => {
                let _ = elevate_autostart(false);
            }
            Autostart::Off => {}
        }
        return false;
    }
    true
}
