// The flute recordings are not part of the open source files. When they are here, they go into the program; without them the program has no music.
// The voices of Anni and Nam: assets/voice/en/*.ogg and assets/voice/vi/*.ogg. Missing files are no problem: then only the words are shown.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(flute)");
    println!("cargo:rerun-if-changed=assets/flute");
    println!("cargo:rerun-if-changed=assets/voice");
    let web = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");
    if std::path::Path::new("assets/flute/4.ogg").exists() && !web { println!("cargo:rustc-cfg=flute"); }
    let mut v = vec![];
    if !web { for g in ["en", "vi"] { for f in std::fs::read_dir(format!("assets/voice/{g}")).into_iter().flatten().flatten() { let n = f.file_name().into_string().unwrap(); if let Some(k) = n.strip_suffix(".ogg") { v.push((format!("{g}/{k}"), f.path().canonicalize().unwrap())); } } } }
    v.sort();
    let s: String = v.iter().map(|(k, p)| format!("({k:?}, include_bytes!({:?})),\n", p.to_str().unwrap())).collect();
    std::fs::write(format!("{}/voices.rs", std::env::var("OUT_DIR").unwrap()), format!("pub static VOICES: &[(&str, &[u8])] = &[\n{s}];\n")).unwrap();
}
