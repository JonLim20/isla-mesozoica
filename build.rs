// The windows-gnu toolchain ships without libimm32.a, which the window library asks the
// linker for. Its functions already come from winapi's own import library, so an empty
// archive under that name is enough to satisfy the request.
fn main() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && env == "gnu" {
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let lib = out.join("libimm32.a");
        if !lib.exists() {
            std::fs::write(&lib, b"!<arch>\n").unwrap();
        }
        println!("cargo:rustc-link-search=native={}", out.display());
    }
    println!("cargo:rerun-if-changed=build.rs");
}
