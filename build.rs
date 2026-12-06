// exe にアイコンを埋め込む (Windows 上でビルドするときだけ)。
// クロス環境 (この VM の cargo check 等) では何もしない。
fn main() {
    let host = std::env::var("HOST").unwrap_or_default();
    let target = std::env::var("TARGET").unwrap_or_default();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if host == target && target_os == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        // 製品名を明示する (未指定だとクレート名 touch-cursor が
        // FileDescription / ProductName に入り、Windows の設定
        // (タスクバーのトレイアイコン一覧等) にそのまま出てしまう)
        res.set("ProductName", "TouchCursor");
        res.set("FileDescription", "TouchCursor");
        res.compile().expect("icon resource compile failed");
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
