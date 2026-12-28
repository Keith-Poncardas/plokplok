//! Build script embedding the official PlokPlok `.ico` and PE version metadata on Windows.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icons/windows/plokplok.ico");
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("../../assets/icons/windows/plokplok.ico");
            res.set("ProductName", "PlokPlok");
            res.set("CompanyName", "PlokPlok Contributors");
            res.set("LegalCopyright", "Dual-licensed under MIT OR Apache-2.0");
            res.set("FileDescription", "PlokPlok Screensaver Settings");
            res.set("OriginalFilename", "plokplok.exe");
            res.compile()
                .expect("failed to compile Windows PE icon and version resources");
        }
    }
}
