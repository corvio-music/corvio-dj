// For every program in this folder.
fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    // Some editions of Windows have no Media Foundation: load it at its first
    // use, not at the start, or Corvio would not open there. See `film.rs`.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc") {
        for lib in ["mfplat.dll", "mfreadwrite.dll"] {
            println!("cargo:rustc-link-arg=/DELAYLOAD:{lib}");
        }
        println!("cargo:rustc-link-arg=delayimp.lib");
    }
    // The icon and name Explorer and the taskbar show for the program file.
    #[cfg(windows)]
    {
        let dj = std::env::var("CARGO_PKG_NAME").is_ok_and(|n| n == "corvio-dj");
        let name = if dj { "Corvio DJ" } else { "Corvio" };
        winresource::WindowsResource::new()
            .set_icon("icon.ico")
            .set("ProductName", name)
            .set("FileDescription", name)
            .compile()
            .expect("the icon goes into the program");
    }
}
