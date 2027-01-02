//! What is different between the program for the computer and the page in the browser: saving, links, flute, fingers.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
/// fingers instead of a mouse (only the browser version)
static TOUCH: AtomicBool = AtomicBool::new(false);
pub fn touch() -> bool { TOUCH.load(Relaxed) }
pub fn set_touch(v: bool) { TOUCH.store(v, Relaxed) }
pub const WEB: bool = cfg!(target_arch = "wasm32");

#[cfg(not(target_arch = "wasm32"))]
mod os {
    use crate::save::Save;
    pub fn read(n: &str) -> Option<Vec<u8>> { std::fs::read(Save::dir().join(n)).ok() }
    /// first a new file, then change the name: a power cut cannot destroy the old one
    pub fn write(n: &str, b: &[u8]) {
        let d = Save::dir();
        let _ = std::fs::create_dir_all(&d);
        let t = d.join(format!("{n}.new"));
        if std::fs::write(&t, b).is_ok() { let _ = std::fs::rename(&t, d.join(n)); }
    }
    pub fn quit() { std::process::exit(0) }
    pub fn open(u: &str) {
        #[cfg(windows)]
        { let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", u]).spawn(); }
        #[cfg(target_os = "macos")]
        { let _ = std::process::Command::new("open").arg(u).spawn(); }
        #[cfg(not(any(windows, target_os = "macos")))]
        { let _ = std::process::Command::new("xdg-open").arg(u).spawn(); }
    }
    pub fn full(on: bool) { macroquad::window::set_fullscreen(on) }
    /// the arrow of the mouse: into the middle when a page opens, and really there. False: the page draws its own
    #[cfg(windows)]
    pub fn pointer(show: bool, middle: bool) -> bool {
        #[repr(C)] #[derive(Default)] struct Info { size: u32, flags: u32, cursor: usize, x: i32, y: i32 }
        #[repr(C)] #[derive(Default)] struct Rect { l: i32, t: i32, r: i32, b: i32 }
        #[link(name = "user32")]
        unsafe extern "system" {
            fn ShowCursor(b: i32) -> i32; fn GetCursorInfo(i: *mut Info) -> i32; fn SetCursorPos(x: i32, y: i32) -> i32;
            fn GetActiveWindow() -> usize; fn GetForegroundWindow() -> usize; fn GetWindowRect(w: usize, r: *mut Rect) -> i32; fn LoadCursorW(h: usize, n: usize) -> usize; fn SetCursor(c: usize) -> usize;
        }
        unsafe {
            // another program is in front: nothing to do
            let w = GetActiveWindow();
            if w == 0 || w != GetForegroundWindow() { return true; }
            let want = if show { 0 } else { -1 };
            let mut i = Info { size: std::mem::size_of::<Info>() as u32, ..Default::default() };
            let seen = GetCursorInfo(&mut i) == 0 || i.flags != 0;
            if seen != show { for _ in 0..40 { ShowCursor(0); let n = ShowCursor(1); if n == want { break; } ShowCursor((n < want) as i32); } }
            if !show { return true; }
            if middle { let mut r = Rect::default(); if GetWindowRect(w, &mut r) != 0 { SetCursorPos((r.l + r.r) / 2, (r.t + r.b) / 2); } SetCursor(LoadCursorW(0, 32512)); }
            GetCursorInfo(&mut i) == 0 || i.flags != 0
        }
    }
    #[cfg(not(windows))]
    pub fn pointer(_: bool, _: bool) -> bool { true }
    pub fn ready() {}
    pub fn look() {}
    pub fn locked() -> bool { true }
    pub fn ask(_: &str) {}
    pub fn answer() -> Option<String> { None }
}

#[cfg(target_arch = "wasm32")]
mod os {
    unsafe extern "C" {
        fn gbf_get(k: *const u8, kn: usize, o: *mut u8, max: usize) -> i32;
        fn gbf_put(k: *const u8, kn: usize, v: *const u8, vn: usize);
        fn gbf_photo(k: *const u8, kn: usize, v: *const u8, w: i32, h: i32);
        fn gbf_pixels(o: *mut u8, w: i32, h: i32);
        fn gbf_info() -> i32;
        fn gbf_open(k: *const u8, kn: usize);
        fn gbf_full(on: i32);
        fn gbf_do(what: i32);
        fn gbf_ask(k: *const u8, kn: usize);
        fn gbf_answer(o: *mut u8, max: usize) -> i32;
        fn gbf_flute(n: i32, vol: f32) -> i32;
        fn gbf_voice(k: *const u8, kn: usize, vol: f32);
        fn gbf_voice_len() -> f32;
    }
    pub fn read(n: &str) -> Option<Vec<u8>> {
        unsafe {
            let len = gbf_get(n.as_ptr(), n.len(), std::ptr::null_mut(), 0);
            if len < 0 { return None; }
            let mut v = vec![0u8; len as usize];
            gbf_get(n.as_ptr(), n.len(), v.as_mut_ptr(), v.len());
            Some(v)
        }
    }
    pub fn write(n: &str, b: &[u8]) { unsafe { gbf_put(n.as_ptr(), n.len(), b.as_ptr(), b.len()) } }
    pub fn photo(n: &str, px: &[u8], w: i32, h: i32) { unsafe { gbf_photo(n.as_ptr(), n.len(), px.as_ptr(), w, h) } }
    /// the picture on the screen, from the bottom up
    pub fn pixels(w: usize, h: usize) -> Vec<u8> { let mut v = vec![0u8; w * h * 4]; unsafe { gbf_pixels(v.as_mut_ptr(), w as i32, h as i32) }; v }
    pub fn quit() { unsafe { gbf_do(1) } }
    pub fn ready() { unsafe { gbf_do(0) } }
    pub fn open(u: &str) { unsafe { gbf_open(u.as_ptr(), u.len()) } }
    pub fn full(on: bool) { unsafe { gbf_full(on as i32) } }
    pub fn pointer(_: bool, _: bool) -> bool { true }
    /// 1 fingers, 4 the mouse belongs to the program, 8 and more: the language
    fn info() -> i32 { unsafe { gbf_info() } }
    pub fn look() { super::set_touch(info() & 1 > 0) }
    pub fn lang() -> usize { (info() >> 3) as usize }
    pub fn locked() -> bool { info() & 4 > 0 }
    pub fn ask(s: &str) { unsafe { gbf_ask(s.as_ptr(), s.len()) } }
    pub fn answer() -> Option<String> {
        let mut b = [0u8; 200];
        let n = unsafe { gbf_answer(b.as_mut_ptr(), b.len()) };
        if n < 0 { None } else { Some(String::from_utf8_lossy(&b[..n as usize]).into_owned()) }
    }
    /// plays this flute piece from the website; true when it has ended
    pub fn flute(n: usize, vol: f32) -> bool { unsafe { gbf_flute(n as i32, vol) == 1 } }
    /// a voice from the website ("en/b1"), or "" for silence; its seconds, 0 while it is not known yet
    pub fn voice(id: &str, vol: f32) { unsafe { gbf_voice(id.as_ptr(), id.len(), vol) } }
    pub fn voice_len() -> f32 { unsafe { gbf_voice_len() } }
}
pub use os::*;
