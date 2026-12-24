// The windows-gnu toolchain ships without libimm32.a, which the window library asks the
// linker for. Its functions already come from winapi's own import library, so an empty
// archive under that name is enough to satisfy the request.
fn main() {
    sounds();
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

/// List the sounds in assets/sounds (not those in assets/sounds/unused) for src/audio.rs to build in.
fn sounds() {
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets").join("sounds");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().map_or(false, |e| e == "mp3")).collect();
    files.sort();
    let mut code = format!("static FILES: [(&str, &[u8]); {}] = [\n", files.len());
    for f in &files {
        code += &format!("    ({:?}, include_bytes!({:?})),\n", f.file_stem().unwrap().to_str().unwrap(), f);
    }
    code += "];\n";
    std::fs::write(std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("sounds.rs"), code).unwrap();
}
