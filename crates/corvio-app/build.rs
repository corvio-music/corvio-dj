fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon_dj.ico");
    // Some editions of Windows have no Media Foundation: load it at its first
    // use, not at the start, or Corvio would not open there. See `film.rs`.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc") {
        for lib in ["mfplat.dll", "mfreadwrite.dll"] {
            println!("cargo:rustc-link-arg=/DELAYLOAD:{lib}");
        }
        println!("cargo:rustc-link-arg=delayimp.lib");
    }
    // The icon Explorer and the taskbar show for the program file.
    #[cfg(windows)]
    for (program, name, icon) in [
        ("corvio", "Corvio", "assets/icon.ico"),
        ("corvio-dj", "Corvio DJ", "assets/icon_dj.ico"),
    ] {
        winresource::WindowsResource::new()
            .set_icon(icon)
            .set("ProductName", name)
            .set("FileDescription", name)
            .compile_for(program)
            .expect("the icon goes into the program");
    }
}
