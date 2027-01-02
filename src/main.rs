#![allow(dead_code, clippy::all)]
#![cfg_attr(windows, windows_subsystem = "windows")]
//! Grand Bird Learning - Papercraft.
mod guide; mod keys; mod animals; mod app; mod audio; mod bird; mod bot; mod data; mod outing; mod hab; mod land; mod lang; mod map; mod mesh; mod mission; mod people; mod place; mod plat; mod render; mod save; mod species;
mod world_birds; mod person; mod hoian; mod isle; mod vibe; mod beasts; mod more;
mod wild; mod things; mod ui; mod view; mod world;

/// on laptops with two graphics cards: ask for the strong one
#[cfg(windows)]
mod strong {
    #[unsafe(no_mangle)]
    #[used]
    pub static NvOptimusEnablement: u32 = 1;
    #[unsafe(no_mangle)]
    #[used]
    pub static AmdPowerXpressRequestHighPerformance: u32 = 1;
    #[unsafe(link_section = ".drectve")]
    #[used]
    static EXPORTS: [u8; 83] = *b" -export:NvOptimusEnablement,data -export:AmdPowerXpressRequestHighPerformance,data";
}

fn conf() -> macroquad::window::Conf {
    let s = save::Save::load();
    let (w, h) = std::env::var("WIN").ok().and_then(|v| { let (a, b) = v.split_once('x')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((1600, 900));
    macroquad::window::Conf { window_title: "Grand Bird Learning - Papercraft".into(), window_width: w, window_height: h, sample_count: 4, high_dpi: false, fullscreen: std::env::var("WIN").is_err() && s.map_or(true, |s| s.full), icon: Some(app::icon()), platform: macroquad::miniquad::conf::Platform { webgl_version: macroquad::miniquad::conf::WebGLVersion::WebGL2, ..Default::default() }, ..Default::default() }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(|s| s == "rounds").unwrap_or(false) { bot::rounds(3, a.get(2).and_then(|x| x.parse().ok()).unwrap_or(12.0)); return; }
    if a.get(1).map(|s| s == "checks").unwrap_or(false) { bot::checks(); return; }
    if a.get(1).map(|s| s == "pilots").unwrap_or(false) { bot::pilots(); return; }
    if a.get(1).map(|s| s == "script").unwrap_or(false) { guide::script(); return; }
    macroquad::Window::from_config(conf(), app::run());
}
