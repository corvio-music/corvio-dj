fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The tests need this too; the programs have it in `apps/build.rs`.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc") {
        for lib in ["mfplat.dll", "mfreadwrite.dll"] {
            println!("cargo:rustc-link-arg=/DELAYLOAD:{lib}");
        }
        println!("cargo:rustc-link-arg=delayimp.lib");
    }
}
