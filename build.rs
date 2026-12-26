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

/// List the sounds in assets/sounds (not those in assets/sounds/unused) for src/audio.rs to build in. The music is left out of
/// the browser's game, which would grow too big with it: build_web.sh puts it beside the game, in web/music, and the page fetches
/// it when it may be wanted. `SECONDS` says how long each piece lasts, so that the game knows without it.
fn sounds() {
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets").join("sounds");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().map_or(false, |e| e == "mp3")).collect();
    files.sort();
    let web = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");
    let music = |f: &std::path::Path| f.file_stem().unwrap().to_str().unwrap().starts_with("music_");
    let mut code = format!("static FILES: [(&str, &[u8]); {}] = [\n", files.len());
    for f in &files {
        let bytes = if web && music(f) { "&[]".to_string() } else { format!("include_bytes!({f:?})") };
        code += &format!("    ({:?}, {bytes}),\n", f.file_stem().unwrap().to_str().unwrap());
    }
    code += "];\n#[allow(dead_code)]\npub static SECONDS: &[(&str, f32)] = &[\n";
    for f in files.iter().filter(|f| music(f)) {
        println!("cargo:rerun-if-changed={}", f.display());
        let bytes = std::fs::read(f).unwrap();
        let rate = bits_a_second(&bytes).unwrap_or_else(|| panic!("{} should be an MP3 of a constant bit rate (tools/prepare_sounds.py)", f.display()));
        code += &format!("    ({:?}, {:.2}),\n", f.file_stem().unwrap().to_str().unwrap(), bytes.len() as f32 * 8.0 / rate as f32);
    }
    code += "];\n";
    std::fs::write(std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("sounds.rs"), code).unwrap();
}

/// The bit rate of an MP3's first frame.
fn bits_a_second(mp3: &[u8]) -> Option<u32> {
    const KBITS: [u32; 15] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
    // (after the tags at its head, if there are any)
    let tags = if mp3.starts_with(b"ID3") { mp3[6..10].iter().fold(0, |n, b| n << 7 | *b as usize) + 10 } else { 0 };
    let head = mp3.get(tags..tags + 4)?;
    (head[0] == 0xff && head[1] & 0xfe == 0xfa).then(|| KBITS.get(head[2] as usize >> 4).copied().unwrap_or(0) * 1000).filter(|r| *r > 0)
}
