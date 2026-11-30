fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let app_icon = "../nsis/graphics/icon.ico";

        let mut res = winresource::WindowsResource::new();
        if std::path::Path::new(app_icon).exists() {
            println!("cargo:rerun-if-changed={app_icon}");
            res.set_icon(app_icon);
        }

        res.set("ProductName", "TwinCAN")
            .set("FileDescription", "TwinCAN DBC Comparer")
            .set("LegalCopyright", "Copyright (c) 2025-2026 JP-Makers. MIT License.")
            .set("OriginalFilename", "twincan.exe")
            .set("InternalName", "twincan");

        if let Err(e) = res.compile() {
            println!("cargo:warning=twincan.exe built without icon resources: {e}");
        }
    }
}
