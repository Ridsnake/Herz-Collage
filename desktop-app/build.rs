fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        if std::path::Path::new("icon.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("icon.ico");
            res.compile().expect("Fehler beim Einbinden von icon.ico");
        }
    }
}