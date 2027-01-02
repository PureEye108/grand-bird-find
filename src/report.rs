//! Reports while testing: F8 keeps a picture, your words and where you are. Only when the folder "bug reports" stands beside the program.
use crate::keys::is_key_pressed;
use super::*;
pub struct Report { pub back: Scr, pub im: Image, pub pic: Texture2D, pub kind: usize, pub note: String }
const KINDS: [[&str; 2]; 3] = [["Something is wrong", "Bị lỗi"], ["Hard to understand", "Khó hiểu"], ["Idea", "Ý tưởng"]];

pub fn folder() -> Option<std::path::PathBuf> {
    if crate::plat::WEB { return None; }
    static D: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    D.get_or_init(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("bug reports"))).filter(|p| p.is_dir())).clone()
}
fn next(d: &std::path::Path) -> u32 {
    std::fs::read_dir(d).map(|l| l.flatten().filter_map(|e| e.file_name().to_string_lossy().strip_prefix("report ").and_then(|s| s.get(..3).and_then(|s| s.parse::<u32>().ok()))).max().unwrap_or(0)).unwrap_or(0) + 1
}
/// when the program breaks, the reason is kept too
pub fn watch_breaks() {
    let Some(d) = folder() else { return };
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| { let _ = std::fs::write(d.join(format!("stopped {}.txt", macroquad::miniquad::date::now() as u64)), format!("version {}\n{i}\n", env!("CARGO_PKG_VERSION"))); old(i); }));
}
impl App {
    /// after everything is drawn: does somebody want to report?
    pub fn report_key(&mut self) {
        if folder().is_none() || self.scr == Scr::Report || self.scr == Scr::Name || !(is_key_pressed(KeyCode::F8) || self.c.ask_report) { return; }
        self.c.ask_report = false;
        let im = get_screen_data();
        // the picture from the screen stands on its head
        let row = im.width as usize * 4;
        let flip = Image { bytes: im.bytes.chunks(row).rev().flatten().copied().collect(), width: im.width, height: im.height };
        let pic = Texture2D::from_image(&flip);
        while get_char_pressed().is_some() {}
        self.c.report = Some(Report { back: self.scr, im, pic, kind: 0, note: String::new() });
        self.au.play("click", 0.5);
        self.scr = Scr::Report;
        self.st = 0.0;
    }
    pub fn report(&mut self) {
        let Some(mut r) = self.c.report.take() else { self.scr = Scr::Play; return };
        typed(&mut r.note, 400, "");
        let (w, ui) = (self.ui.w(), &self.ui);
        ui.veil(0.55);
        let x = w * 0.5 - 760.0;
        ui.card(x, 130.0, 1520.0, 820.0, 54.0, CREAM);
        ui.text(self.two(["Report", "Báo lỗi"]), x + 60.0, 215.0, 50.0, INK, true);
        ui.text(self.two(["The picture and the place are kept by themselves.", "Ảnh màn hình và vị trí được lưu tự động."]), x + 60.0, 258.0, 27.0, SOFT, false);
        let ph = 560.0 * r.im.height as f32 / r.im.width as f32;
        ui.picture(&r.pic, x + 60.0, 300.0, 560.0, ph, CREAM);
        for i in 0..3 { if ui.pill(x + 660.0, 300.0 + 86.0 * i as f32, 440.0, 74.0, self.two(KINDS[i]), if r.kind == i { SUN } else { Color::new(0.90, 0.93, 0.86, 1.0) }, 29.0) { r.kind = i; } }
        ui.text(self.two(["Write what you saw or what you want:", "Viết điều bạn thấy hoặc điều bạn muốn:"]), x + 60.0, 660.0, 29.0, INK, true);
        ui.rr(x + 60.0, 680.0, 1400.0, 150.0, 28.0, a(INK, 0.08));
        // the end of a long text stays visible
        let cur = if (self.t * 2.0) as i32 % 2 == 0 { "|" } else { " " };
        let n = r.note.chars().count();
        let tail: String = r.note.chars().skip(n.saturating_sub(260)).collect();
        ui.para(&format!("{tail}{cur}"), x + 86.0, 724.0, 1350.0, 30.0, INK, false, 4);
        let ok = ui.pill(x + 60.0, 852.0, 520.0, 76.0, self.two(["Enter   save", "Enter   lưu"]), SUN, 33.0) || is_key_pressed(KeyCode::Enter) && self.st > 0.3;
        let no = ui.pill(x + 610.0, 852.0, 380.0, 76.0, self.two(["Esc   back", "Esc   quay lại"]), Color::new(0.90, 0.93, 0.86, 1.0), 33.0) || is_key_pressed(KeyCode::Escape) && self.st > 0.2;
        if !ok && !no { self.c.report = Some(r); return; }
        if ok {
            let s = match self.keep_report(&r) {
                Ok(n) => format!("{} {n}", self.two(["Thank you. Saved: report", "Cảm ơn bạn. Đã lưu: báo cáo số"])),
                Err(e) => format!("{}: {e}", self.two(["It could not be saved", "Không lưu được"])),
            };
            self.toast = (s, 4.0);
            self.au.play("star", 0.5);
        }
        self.scr = r.back;
        self.st = 0.0;
    }
    pub fn keep_report(&self, r: &Report) -> std::io::Result<u32> {
        let Some(d) = folder() else { return Err(std::io::Error::other("no folder")) };
        let n = next(&d);
        let d = d.join(format!("report {n:03}"));
        std::fs::create_dir_all(&d)?;
        let g = &self.g;
        let said = self.c.now.as_ref().map_or(String::new(), |x| x.0.text.clone());
        let task = match self.mission() { Some(m) if self.s.walk >= DONE => m.goal[0], _ => "first visit" };
        let t = format!("kind: {}\nnote: {}\n\nversion: {}\nscreen: {:?}\nlanguage: {}\nplace: {}   at {:.1} {:.1} {:.1}\nlook: {:.1} {:.1} degrees\nview: {:?}   lens {:.0} mm   sharp at {:.1} m\nhour: {:.2}   month: {}\nriding: {}   speed {:.1}   autopilot {}\nfirst visit: step {} part {}\nmission: {} ({task}), count {}\nAnni: {} at {:.1} {:.1}\nsaying: {said}\nanimals near: {}\nwindow: {}x{}   quality {}   {} pictures a second\ntest mode: {}\n",
            KINDS[r.kind][0], r.note, env!("CARGO_PKG_VERSION"), r.back, self.s.lang, g.place.kind, g.pos.x, g.pos.y, g.pos.z, g.yaw.to_degrees(), g.pitch.to_degrees(), g.view, g.mm, self.c.af, g.hour, g.month + 1,
            g.drive.map_or("no".into(), |i| format!("vehicle {i} kind {}", g.cars[i].kind)), g.speed, g.pilot.is_some(), self.s.walk, self.c.part, self.s.mis + 1, self.mission_count(), self.c.friend.on, self.c.friend.pos.x, self.c.friend.pos.z,
            g.birds.iter().filter(|b| b.pos.distance(g.pos) < 40.0).map(|b| format!("{} {:.0} m", SPECIES[b.sp].id, b.pos.distance(g.pos))).collect::<Vec<_>>().join(", "), screen_width(), screen_height(), self.s.quality, get_fps(), self.test);
        std::fs::write(d.join("report.txt"), t)?;
        r.im.export_png(&d.join("picture.png").to_string_lossy());
        let _ = std::fs::copy(Save::dir().join(crate::person::file("save.txt")), d.join("progress.txt"));
        Ok(n)
    }
}
/// letters from the keyboard; Vietnamese keyboards take letters back with the erase sign, so its order matters
pub fn typed(s: &mut String, max: usize, bad: &str) {
    while let Some(c) = get_char_pressed() {
        if c == '\u{8}' { if cfg!(windows) { s.pop(); } }
        else if !c.is_control() && !bad.contains(c) && s.chars().count() < max { s.push(c); }
    }
    if !cfg!(windows) && is_key_pressed(KeyCode::Backspace) { s.pop(); }
}
/// REPORT=1: one real report from beginning to end
pub async fn report_test(a: &mut App) {
    a.s = Save { lang: 1, name: "Mai".into(), tips: 255, hint: HINTS, walk: DONE, mis: 3, ..Save::new() };
    a.go(Scr::Play);
    for _ in 0..5 { a.frame(0.05).await; next_frame().await; }
    a.c.ask_report = true;
    a.frame(0.05).await; next_frame().await;
    println!("screen {:?}", a.scr);
    let Some(mut r) = a.c.report.take() else { println!("NO REPORT: is the folder there?"); return };
    r.note = "Thử: tiếng Việt có dấu, this is only a test".into();
    let px = r.im.bytes.chunks(4).step_by(997).map(|p| p[0] as u32 + p[1] as u32 + p[2] as u32).max();
    println!("saved {:?}, brightest point {px:?}", a.keep_report(&r).map_err(|e| e.to_string()));
    a.c.report = Some(r);
    for _ in 0..3 { a.frame(0.05).await; next_frame().await; }
    a.frame(0.0).await;
    get_screen_data().export_png(&report_shot());
    println!("screen {:?}", a.scr);
}
fn report_shot() -> String { std::env::temp_dir().join("gbl_report.png").to_string_lossy().into_owned() }
