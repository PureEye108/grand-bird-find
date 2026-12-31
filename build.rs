// The flute recordings are not part of the open source files. When they are here, they go into the program; without them the program has no music.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(flute)");
    println!("cargo:rerun-if-changed=assets/flute");
    if std::path::Path::new("assets/flute/4.ogg").exists() && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") { println!("cargo:rustc-cfg=flute"); }
}
