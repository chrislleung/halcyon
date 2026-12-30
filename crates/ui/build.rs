fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/app.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.set("ProductName", "frame-rust");
        res.set("CompanyName", "frame-rust Contributors");
        res.set("OriginalFilename", "frame-rust.exe");
        res.set("LegalCopyright", "GPL-3.0-only, frame-rust Contributors");
        res.set(
            "FileDescription",
            "frame-rust — Windows Live Wallpaper Engine",
        );
        if let Err(err) = res.compile_for("frame-ui") {
            println!("cargo:warning=winresource skipped: {err}");
        }
        res.set("ProductName", "Halcyon Development");
        res.set("OriginalFilename", "halcyon-dev.exe");
        res.set("FileDescription", "Halcyon development manager");
        if let Err(err) = res.compile_for("halcyon-dev") {
            println!("cargo:warning=development resource skipped: {err}");
        }
    }
}
