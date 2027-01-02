//! Screens and the main loop.
pub use crate::keys::is_key_pressed;
use crate::audio::Audio;
use crate::bot::Bot;
use crate::data::*;
use crate::outing::*;
use crate::lang::{t, LANGS};
use crate::people;
use crate::place::Place;
use crate::save::Save;
use crate::ui::*;
use crate::view::*;
use macroquad::prelude::{Vec2, Vec3, Mat4, vec2, vec3, *};
use crate::ui::RED;
#[path = "screens.rs"]
mod screens;
#[path = "lesson.rs"]
mod lesson;
#[path = "report.rs"]
mod report;
#[path = "album.rs"]
mod album;
#[path = "people_page.rs"]
mod people_page;
use crate::guide::{self, CLUES, DONE, NEED};
use crate::hab::Hab;
use crate::mission::*;
use screens::HINTS;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scr { Title, Lang, Name, Look, Play, Pause, Quiz, Card(usize, bool), Book, Shop, Places, Settings, Intro(usize), Brief, Map, Missions, Mission, School, Welcome, Ears, Lift, Visit, People, Boats, Card2, Note, About, Remember, Summary, Report }

const TICKET: [i32; crate::place::NP] = [0, 40, 100, 60, 80, 120, 80, 100, 120, 40, 90];

struct Result_ { shot: Shot, names: Vec<usize>, picked: Option<usize>, coins: i32, first: bool, /// best stars before this photo
    old: u8, pic: Texture2D, /// clues used, names that were wrong, the order in which names stay, no price for clues
    help: usize, wrong: Vec<usize>, order: Vec<usize>, free: bool, /// so many clues are given at the start, without a price
    start: usize }

struct App {
    ui: Ui, v: View3, g: Outing, s: Save, au: Audio, scr: Scr, from: Scr, t: f32, st: f32,
    res: Option<Result_>, photos: Vec<Option<Texture2D>>, small: Vec<Option<Texture2D>>, budget: i32, mine: Vec<Option<Texture2D>>, thumbs: Vec<Texture2D>,
    toast: (String, f32), call: Option<(usize, Vec3, f32)>, tab: usize, grabbed: bool, /// when to look at the arrow of the mouse again, and how often; draw our own one
    arrow: (f32, u8), own_arrow: bool, last_m: Vec2, view: crate::outing::View, flash: f32, bot: Option<Bot>, bot_t: f32,
    slow: (f32, u32), keys_t: f32, load: Option<usize>, played: bool, move_t: f32, speed_log: Vec<f32>, clean: bool, good: i32, patience: i32,
    map: crate::map::Map, habs: Vec<Texture2D>, /// habitat now, time in the next one, banner
    zone: (Hab, f32, f32), /// lesson, page, answer
    less: (usize, usize, Option<usize>, u32), done: Option<usize>, back: Scr, stance: u8, hint_t: f32, walked: f32, lain: bool, saw_map: bool, /// shutter, aperture or ISO
    pick: usize, /// film: drives by itself to this z
    auto_z: Option<Vec3>, /// the way to the goal of the mission, and when to look again
    gps: (Vec<Vec3>, f32), test: bool, /// the real save while the test mode is on; letters of the word typed so far, and when
    real: Option<Save>, /// autopilot: name of the goal, get off when it stands
    goal: String, get_off: bool, typed: (usize, f32), /// fingers: walking, turning, on a button; what was touched in this picture
    f_walk: Option<(u64, Vec2, Vec2)>, f_turn: Option<(u64, Vec2, Vec2)>, f_hold: Option<(u64, u8)>, f_new: Vec<u8>, was_locked: bool, asked: bool,
    c: lesson::Class, album: album::Album, /// seconds in the camera without a bird; when the hint came last
    warned: f32, lost: (f32, f32),
}

pub fn icon() -> miniquad::conf::Icon {
    let g = |b: &[u8], n: usize| -> Vec<u8> { b[..n * n * 4].to_vec() };
    let (a, b, c) = (include_bytes!("../assets/icon16.bin"), include_bytes!("../assets/icon32.bin"), include_bytes!("../assets/icon64.bin"));
    miniquad::conf::Icon { small: g(a, 16).try_into().unwrap(), medium: g(b, 32).try_into().unwrap(), big: g(c, 64).try_into().unwrap() }
}

fn jpg(b: &[u8]) -> Option<Texture2D> {
    use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
    let o = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(b), o);
    let px = d.decode().ok()?;
    let i = d.info()?;
    let t = Texture2D::from_rgba8(i.width, i.height, &px);
    t.set_filter(FilterMode::Linear);
    Some(t)
}

fn jpg_small(b: &[u8]) -> Option<Texture2D> {
    use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(b), DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA));
    let px = d.decode().ok()?;
    let i = d.info()?;
    let (w, h) = (i.width as usize / 3, i.height as usize / 3);
    let mut o = vec![255u8; w * h * 4];
    for y in 0..h { for x in 0..w { for c in 0..3 {
        let mut s = 0u32;
        for q in 0..9 { s += px[((y * 3 + q / 3) * i.width as usize + x * 3 + q % 3) * 4 + c] as u32; }
        o[(y * w + x) * 4 + c] = (s / 9) as u8;
    } } }
    let t = Texture2D::from_rgba8(w as u16, h as u16, &o);
    t.set_filter(FilterMode::Linear);
    Some(t)
}

fn hm(h: f32) -> String { format!("{:02}:{:02}", h as i32, ((h.fract()) * 60.0) as i32) }

/// coins of one photo. The first photo of a kind pays for its stars. Later a better photo pays again,
/// more for each new star; the same or fewer stars: a little; with three stars already: one coin for the effort.
fn pay(coin: i32, first: bool, old: u8, stars: u8, right: bool) -> i32 {
    let full = coin as f32 * stars as f32 / 3.0;
    let c = if first { full } else if old >= 3 { return 1; } else if stars > old { coin as f32 * (0.4 + 0.3 * (stars - old) as f32) } else { full * 0.2 };
    ((c * if right { 1.0 } else { 0.4 }).round() as i32).max(1)
}

impl App {
    async fn new() -> App {
        let loaded = Save::load();
        let first = loaded.is_none();
        let s = loaded.unwrap_or_else(Save::new);
        let ui = Ui::new();
        let mut au = Audio::new();
        au.vol_music = if s.mute[0] { 0.0 } else { s.music };
        au.vol_sound = if s.mute[1] { 0.0 } else { s.sound };
        if std::env::var("FILM").is_ok() { au.log = Some(vec![]); }
        Self::wait(&ui, s.lang).await;
        au.start().await;
        let mut v = View3::new();
        v.dress(s.look);
        let map = crate::map::paint(s.place);
        let mut p = Place::build(s.place);
        v.load(&mut p);
        au.place(s.place).await;
        let g = Outing::new(p, (miniquad::date::now() as u64 & 0xffffff) as u32, s.hour, s.month);
        let n = SPECIES.len();
        let mut a = App { ui, v, g, s, au, test: false, real: None, goal: String::new(), get_off: false, typed: (0, 0.0), scr: if first { Scr::Lang } else { Scr::Title }, from: Scr::Title, t: 0.0, st: 0.0, res: None, photos: (0..n).map(|_| None).collect(), small: (0..n).map(|_| None).collect(), budget: 2, mine: (0..n).map(|_| None).collect(),
            thumbs: [&include_bytes!("../assets/place0.jpg")[..], &include_bytes!("../assets/place1.jpg")[..], &include_bytes!("../assets/place2.jpg")[..], &include_bytes!("../assets/place3.jpg")[..], &include_bytes!("../assets/place4.jpg")[..], &include_bytes!("../assets/place5.jpg")[..], &include_bytes!("../assets/place6.jpg")[..], &include_bytes!("../assets/place7.jpg")[..], &include_bytes!("../assets/place8.jpg")[..], &include_bytes!("../assets/place9.jpg")[..], &include_bytes!("../assets/place10.jpg")[..]].iter().filter_map(|b| jpg(b)).collect(),
            toast: (String::new(), 0.0), call: None, tab: 0, grabbed: false, arrow: (0.0, 0), own_arrow: false, last_m: Vec2::ZERO, view: crate::outing::View::Walk, flash: 0.0, bot: None, bot_t: 0.0, slow: (0.0, 0), keys_t: 14.0, load: None, played: false, move_t: 0.0, speed_log: vec![], clean: false, good: 0, patience: 3,
            map, habs: [&include_bytes!("../assets/hab0.jpg")[..], &include_bytes!("../assets/hab1.jpg")[..], &include_bytes!("../assets/hab2.jpg")[..], &include_bytes!("../assets/hab3.jpg")[..], &include_bytes!("../assets/hab4.jpg")[..], &include_bytes!("../assets/hab5.jpg")[..], &include_bytes!("../assets/hab6.jpg")[..], &include_bytes!("../assets/hab7.jpg")[..], &include_bytes!("../assets/hab1.jpg")[..], &include_bytes!("../assets/hab9.jpg")[..], &include_bytes!("../assets/hab10.jpg")[..], &include_bytes!("../assets/hab11.jpg")[..]].iter().filter_map(|b| jpg(b)).collect(),
            zone: (Hab::Sky, 0.0, 0.0), less: (9, 0, None, 0), done: None, back: Scr::Book, stance: 0, hint_t: 0.0, walked: 0.0, lain: false, saw_map: false, pick: 0, auto_z: None, gps: (vec![], 0.0), f_walk: None, f_turn: None, f_hold: None, f_new: vec![], was_locked: false, asked: false, c: lesson::Class::new(), album: Default::default(), lost: (0.0, -99.0), warned: -99.0 };
        a.card_load();
        a.g.dial = a.s.dial;
        a.props();
        a.gear();
        a.quality();
        a
    }
    async fn wait(ui: &Ui, l: usize) {
        for _ in 0..2 {
            clear_background(Color::new(0.80, 0.90, 0.74, 1.0));
            let w = ui.w();
            ui.i_bird(w * 0.5, 470.0, 170.0);
            ui.mid(t(l, "loading"), w * 0.5, 640.0, 44.0, INK, true);
            next_frame().await;
        }
    }
    fn gear(&mut self) { self.g.lens = self.s.lens_i; self.g.bino = self.s.bino_i; self.g.mm = self.g.mm.clamp(self.g.zoom_range().0, self.g.zoom_range().1); }
    fn quality(&mut self) { self.v.gfx.scale = match self.s.quality { 0 => if crate::plat::touch() { 0.75 } else if crate::plat::WEB { 1.0 } else { 1.5 }, 1 => if crate::plat::WEB { 1.5 } else { 2.0 }, _ => if crate::plat::touch() { 0.6 } else if crate::plat::WEB { 0.75 } else { 1.0 } }; self.slow = (0.0, 0); }
    fn tr(&self, k: &str) -> &'static str { t(self.s.lang, k) }
    fn go(&mut self, s: Scr) {
        if matches!(self.scr, Scr::Title | Scr::Pause) { self.from = self.scr; }
        if self.scr != s { self.st = 0.0; self.ui.sel = None; self.ui.auto = true; self.ui.all.take(); self.ui.first.take(); }
        // the teacher stops when the question is left
        if self.scr == Scr::Quiz && !matches!(s, Scr::Quiz | Scr::Report) { self.hush(); }
        self.scr = s;
        if s == Scr::Play { self.played = true; self.view = crate::outing::View::Walk; }
    }
    fn say(&mut self, s: &str) { self.toast = (s.to_string(), 4.5); }
    /// small photo for the lists; at most two new ones per picture, so nothing stops
    fn mini(&mut self, i: usize) -> Option<Texture2D> {
        if self.small[i].is_none() && self.budget > 0 { self.budget -= 1; self.small[i] = jpg_small(SPECIES[i].photo); }
        self.small[i].clone()
    }
    fn photo(&mut self, i: usize) -> Option<Texture2D> {
        if self.photos[i].is_none() { self.photos[i] = jpg(SPECIES[i].photo); }
        self.photos[i].clone()
    }
    fn my(&mut self, i: usize) -> Option<Texture2D> {
        if self.mine[i].is_none() && self.s.seen[i].0 > 0 {
            if crate::plat::WEB { self.mine[i] = crate::plat::read(&crate::person::file(&format!("my_{}", SPECIES[i].id))).and_then(|b| jpg(&b)); }
            else if let Some(b) = crate::plat::read(&crate::person::file(&format!("my_{}.png", SPECIES[i].id))) { if let Ok(m) = Image::from_file_with_format(&b, Some(ImageFormat::Png)) { self.mine[i] = Some(Texture2D::from_image(&m)); } }
        }
        self.mine[i].clone()
    }

    // ------------------------------------------------ playing
    fn keys(&mut self, dt: f32) -> Input {
        use crate::outing::View as V;
        if crate::plat::touch() { return self.fingers(dt); }
        if self.test { self.test_keys(); }
        let mut i = Input::default();
        let d = |k: KeyCode| is_key_down(k);
        // in the camera the arrows belong to the settings
        let set = self.view == V::Camera && self.s.cam;
        if set {
            if is_key_pressed(KeyCode::G) { self.g.dial.manual = !self.g.dial.manual; self.au.play("click", 0.5); }
            if self.g.dial.manual {
                if is_key_pressed(KeyCode::Right) { self.pick = (self.pick + 1) % 3; self.au.play("click", 0.3); }
                if is_key_pressed(KeyCode::Left) { self.pick = (self.pick + 2) % 3; self.au.play("click", 0.3); }
                let s = is_key_pressed(KeyCode::Up) as i32 - is_key_pressed(KeyCode::Down) as i32;
                if s != 0 { self.dial_step(s); }
            }
            self.s.dial = self.g.dial;
        }
        let d = |k: KeyCode| is_key_down(k) && !(set && matches!(k, KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right));
        if d(KeyCode::W) || d(KeyCode::Up) { i.mv.y += 1.0; }
        if d(KeyCode::S) || d(KeyCode::Down) { i.mv.y -= 1.0; }
        if d(KeyCode::D) || d(KeyCode::Right) { i.mv.x += 1.0; }
        if d(KeyCode::A) || d(KeyCode::Left) { i.mv.x -= 1.0; }
        i.run = d(KeyCode::LeftShift) || d(KeyCode::RightShift);
        // 1 walk, 2 crouch, 3 lie; C goes one step lower
        for (n, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().enumerate() { if is_key_pressed(k) { self.stance = n as u8; } }
        // R: run until R or 1 is pressed; Shift: run while it is held
        if !self.g.driver && (is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Key4)) { self.stance = if self.stance == 3 { 0 } else { 3 }; }
        if is_key_pressed(KeyCode::C) { self.stance = match self.stance { 0 | 3 => 1, 1 => 2, _ => 0 }; }
        if i.run && self.view == V::Walk && i.mv != Vec2::ZERO && self.stance != 3 { self.stance = 0; }
        if self.stance == 3 && self.view == V::Walk { i.run = true; }
        // in a browser Ctrl belongs to the browser (Ctrl + W closes the page)
        i.crouch = !crate::plat::WEB && (d(KeyCode::LeftControl) || d(KeyCode::RightControl)) || self.stance == 1;
        i.flat = self.stance == 2;
        i.enter = is_key_pressed(KeyCode::E);
        i.bike = is_key_pressed(KeyCode::B);
        let m = Vec2::from(mouse_position());
        let mut mv = m - self.last_m;
        self.last_m = m;
        // a jump of the mouse (window change) is not a turn of the head
        if mv.length() > screen_height() * 0.4 || self.st < 0.15 { mv = Vec2::ZERO; }
        let k = 0.0024 * self.s.mouse * (self.g.fov() / 56f32.to_radians()).powf(0.9) * 1080.0 / screen_height();
        i.turn = -mv * k;
        if is_key_pressed(KeyCode::F) { self.view = if self.view == V::Bino { V::Walk } else { V::Bino }; self.keys_t = self.keys_t.max(6.0); }
        if is_key_pressed(KeyCode::Q) { self.view = if self.view == V::Camera { V::Walk } else { V::Camera }; self.keys_t = self.keys_t.max(6.0); }
        if is_mouse_button_pressed(MouseButton::Right) { self.view = V::Camera; self.keys_t = self.keys_t.max(6.0); }
        if is_mouse_button_released(MouseButton::Right) && self.view == V::Camera { self.view = V::Walk; }
        if (self.g.parked() || self.g.guest()) && self.view == V::Walk && is_mouse_button_down(MouseButton::Right) { self.view = V::Camera; }
        self.in_car();
        i.view = self.view;
        let w = mouse_wheel().1;
        if w != 0.0 { i.zoom = w.signum() * 1.3; }
        if d(KeyCode::X) { i.zoom += 5.0 * dt; }
        if d(KeyCode::Z) { i.zoom -= 5.0 * dt; }
        i.jump = is_key_pressed(KeyCode::Space) && self.st > 0.2;
        if i.jump && self.view == V::Walk && self.stance != 3 { self.stance = 0; }
        i.shoot = is_mouse_button_pressed(MouseButton::Left) && self.view == V::Camera && self.g.view == V::Camera && self.st > 0.3;
        i
    }
    /// camera and binoculars from the seat, but only when the scooter or jeep stands still
    fn in_car(&mut self) {
        if self.g.drive.is_none() { return; }
        self.stance = 0;
        if self.g.guest() { return; }
        if self.view != crate::outing::View::Walk && !self.g.parked() { self.view = crate::outing::View::Walk; if self.toast.1 < 1.0 { self.toast = (self.tr("stopfirst").to_string(), 2.5); } }
    }
    /// walking and photographing with two thumbs
    fn fingers(&mut self, dt: f32) -> Input {
        use crate::outing::View as V;
        let mut i = Input::default();
        self.last_m = Vec2::from(mouse_position());
        let s = self.ui.s();
        let w = self.ui.w();
        self.f_new.clear();
        let mut turn = Vec2::ZERO;
        let now = touches();
        for q in &now {
            let p = q.position / s;
            if q.phase == TouchPhase::Started {
                let hit = self.ui.hot.borrow().iter().rev().find(|h| p.x >= h.0 && p.x <= h.0 + h.2 && p.y >= h.1 && p.y <= h.1 + h.3).map(|h| h.4);
                if let Some(h) = hit { self.f_new.push(h); self.f_hold = Some((q.id, h)); }
                else if p.x < w * 0.42 && self.f_walk.is_none() { self.f_walk = Some((q.id, p, p)); }
                else if self.f_turn.is_none() { self.f_turn = Some((q.id, p, p)); }
                continue;
            }
            if let Some(f) = &mut self.f_walk { if f.0 == q.id { f.2 = p; let d = f.2 - f.1; if d.length() > 130.0 { f.1 = f.2 - d.normalize() * 130.0; } } }
            if let Some(f) = &mut self.f_turn { if f.0 == q.id { turn += p - f.2; f.2 = p; } }
        }
        let gone = |id: u64| !now.iter().any(|q| q.id == id && !matches!(q.phase, TouchPhase::Ended | TouchPhase::Cancelled));
        if self.f_walk.map_or(false, |f| gone(f.0)) { self.f_walk = None; }
        if self.f_turn.map_or(false, |f| gone(f.0)) { self.f_turn = None; }
        if self.f_hold.map_or(false, |f| gone(f.0)) { self.f_hold = None; }
        if let Some(f) = self.f_walk { let d = (f.2 - f.1) / 130.0; if d.length() > 0.18 { i.mv = vec2(if d.x.abs() > 0.22 { d.x } else { 0.0 }, if d.y.abs() > 0.22 { -d.y } else { 0.0 }); i.run = d.length() > 0.96 && -d.y > 0.7 && self.stance == 0; } }
        let drive = self.g.drive.is_some();
        for h in self.f_new.clone() {
            match h {
                1 => self.view = if self.view == V::Camera { V::Walk } else { V::Camera },
                2 => self.view = if self.view == V::Bino { V::Walk } else { V::Bino },
                3 => i.shoot = self.view == V::Camera && self.g.view == V::Camera && self.st > 0.3,
                10..=13 => self.stance = if h == 13 && self.stance == 3 { 0 } else { h - 10 },
                20 => i.enter = true,
                21 => { i.jump = true; if self.stance != 3 { self.stance = 0; } }
                25 | 26 => self.mute(h as usize - 25),
                27 => i.bike = true,
                30..=32 => { self.pick = h as usize - 30; self.au.play("click", 0.3); }
                33 | 34 => self.dial_step(if h == 33 { 1 } else { -1 }),
                35 => { self.g.dial.manual = !self.g.dial.manual; self.au.play("click", 0.5); }
                _ => {}
            }
        }
        self.s.dial = self.g.dial;
        if drive { self.in_car(); }
        i.view = self.view;
        i.crouch = self.stance == 1;
        i.flat = self.stance == 2;
        if self.stance == 3 && self.view == V::Walk { i.run = true; }
        // a resting hand holds the camera still
        if self.view == V::Camera { i.run = self.f_turn.is_none() && self.g.breath > 0.03; }
        match self.f_hold { Some((_, 4)) => i.zoom += 5.0 * dt, Some((_, 5)) => i.zoom -= 5.0 * dt, _ => {} }
        i.turn = -turn * 0.0031 * self.s.mouse * (self.g.fov() / 56f32.to_radians()).powf(0.9);
        i
    }
    /// the letters J S M, one after the other, switch the test mode on and off
    fn secret(&mut self) {
        if matches!(self.scr, Scr::Name | Scr::Report) || self.res.is_some() && self.scr == Scr::Quiz { return; }
        let word = [KeyCode::J, KeyCode::S, KeyCode::M];
        if self.t - self.typed.1 > 2.5 { self.typed.0 = 0; }
        let Some(k) = word.iter().copied().find(|k| is_key_pressed(*k)) else { return };
        self.typed = if k == word[self.typed.0] { (self.typed.0 + 1, self.t) } else { ((k == word[0]) as usize, self.t) };
        if self.typed.0 < 3 { return; }
        self.typed.0 = 0;
        if !self.test {
            self.keep();
            self.real = Some(self.s.clone());
            self.test = true;
            self.s.coins = 99999;
            self.s.open = [true; crate::place::NP];
            self.s.lens.iter_mut().chain(self.s.bino.iter_mut()).for_each(|x| *x = true);
            self.s.cam = true;
            self.s.hint = HINTS;
            self.s.tips |= 255;
            self.card_load();
            self.toast = ("TEST MODE ON".into(), 3.0);
        } else {
            self.test = false;
            self.g.fast = false;
            if let Some(r) = self.real.take() { self.s = r; }
            self.g.hour = self.s.hour;
            self.g.month = self.s.month;
            self.g.dial = self.s.dial;
            self.g.fill();
            self.gear();
            self.mine.iter_mut().for_each(|m| *m = None);
            self.props();
            if self.s.place != self.g.place.kind { self.load = Some(self.s.place); }
            self.card_load();
            self.toast = ("TEST MODE OFF".into(), 3.0);
        }
        self.done = None;
        self.played = true;
        self.au.play("bell", 0.5);
        if self.load.is_none() { self.go(Scr::Play); }
    }
    /// test mode: go far, change place, time and mission at once
    fn test_keys(&mut self) {
        let p = |k: KeyCode| is_key_pressed(k);
        if p(KeyCode::T) { self.g.fast = !self.g.fast; self.g.bike = false; if !self.g.fast { self.g.fill(); } self.au.play("click", 0.5); }
        for (i, k) in [KeyCode::F1, KeyCode::F2, KeyCode::F3].into_iter().enumerate() { if p(k) && i != self.g.place.kind { self.load = Some(i); } }
        // [ and ] = the place before, the next place
        let n = crate::place::NP;
        if p(KeyCode::RightBracket) { self.load = Some((self.g.place.kind + 1) % n); }
        if p(KeyCode::LeftBracket) { self.load = Some((self.g.place.kind + n - 1) % n); }
        let h = p(KeyCode::PageUp) as i32 - p(KeyCode::PageDown) as i32;
        if h != 0 { self.g.hour = (self.g.hour + h as f32).rem_euclid(24.0); self.g.fill(); }
        if p(KeyCode::Home) { self.g.month = (self.g.month + 1) % 12; self.g.fill(); }
        if p(KeyCode::F5) && self.mission().is_some() { self.finished(); }
    }
    /// test mode: stand at this spot
    fn jump(&mut self, x: f32, z: f32) {
        let k = self.g.place.kind;
        self.g.drive = None;
        let (x, z) = (x.clamp(8.0 - crate::place::sx(k), crate::place::sx(k) - 8.0), z.clamp(8.0 - crate::place::sz(k), crate::place::sz(k) - 8.0));
        let mut p = vec3(x, self.g.floor(x, z), z);
        // a click into the sea: the nearest way on land
        if crate::place::height(k, x, z) < crate::place::water(k) { p = *self.g.place.path.iter().min_by(|a, b| vec2(a.x - x, a.z - z).length().total_cmp(&vec2(b.x - x, b.z - z).length())).unwrap(); }
        self.g.place.push_out(&mut p, 0.5);
        self.g.pos = vec3(p.x, self.g.floor(p.x, p.z), p.z);
        self.g.fill();
        self.gps.1 = -1.0;
    }
    fn dial_step(&mut self, s: i32) {
        self.au.play("click", 0.4);
        let lim = LENSES[self.g.lens].f;
        let q = &mut self.g.dial;
        let go = |v: usize, s: i32| (v as i32 + s).clamp(0, 8) as usize;
        match self.pick { 0 => q.sh = go(q.sh, s), 1 => { q.ap = go(q.ap, s); while STOPS[q.ap] < lim - 0.01 && q.ap < 8 { q.ap += 1; } } _ => q.iso = go(q.iso, s) }
    }
    fn ears(&self, p: Vec3) -> (f32, f32) {
        let me = self.g.eye();
        let v = p - me;
        let d = v.length();
        let f = Outing::dir(self.g.yaw, 0.0);
        let r = vec3(-f.z, 0.0, f.x);
        let u = vec3(v.x, 0.0, v.z).normalize_or_zero();
        let pan = u.dot(r);
        let vol = (1.0 / (1.0 + (d / 14.0).powi(2) * 0.55)).max(0.06) * (0.82 + 0.18 * u.dot(f));
        (vol * (0.5 - 0.46 * pan).sqrt() * 1.25, vol * (0.5 + 0.46 * pan).sqrt() * 1.25)
    }
    /// the car drives by itself; your own hand on the wheel ends it
    fn autopilot(&mut self, dt: f32, mut i: Input) -> Input {
        if self.g.pilot.is_none() || self.g.drive.is_none() { self.g.pilot = None; return i; }
        if i.mv.length() > 0.3 { self.g.pilot = None; let s = self.tr("ap_off"); self.toast = (s.to_string(), 2.5); return i; }
        // E: stop first, then get off
        if i.enter { if self.g.speed > 0.6 { self.g.pilot.as_mut().unwrap().stop = true; i.enter = false; self.get_off = true; } else { self.g.pilot = None; return i; } }
        let (p, there) = self.g.pilot_step(dt);
        i.mv = p.mv;
        if there { if self.get_off { i.enter = true; } else { let s = self.tr("ap_there"); self.toast = (s.to_string(), 4.0); self.au.play("bell", 0.4); } self.get_off = false; }
        i
    }
    /// start the autopilot to the road point nearest to this spot
    pub fn fly_to(&mut self, x: f32, z: f32) {
        let v = self.g.plan(x, z);
        if v.is_empty() { return; }
        let q = v[0];
        // the name of the place, when it has one
        if self.g.driver { self.c.tour = None; self.g.taxi = true; self.c.hold = false; self.hush(); }
        self.goal = if self.g.place.kind == 0 { crate::land::real().names.iter().min_by(|a, b| a.1.distance(vec2(x, z)).total_cmp(&b.1.distance(vec2(x, z)))).filter(|n| n.1.distance(vec2(x, z)) < 45.0 && n.1.distance(vec2(q.x, q.z)) < 60.0).map(|n| crate::lang::p(self.s.lang, &n.0).split(" (").next().unwrap().to_string()).unwrap_or_default() } else { String::new() };
        self.g.pilot = Some(crate::outing::Pilot::new(v));
        self.get_off = false;
        self.au.play("bell", 0.4);
        self.gps.1 = -1.0;
    }
    fn update(&mut self, dt: f32) -> Option<Shot> {
        let inp = match self.bot.take() {
            Some(mut b) => { let mut i = b.think(&self.g, dt); if self.c.oar.is_some() { i = self.oar_keys(dt); } self.view = i.view; self.bot = Some(b); if i.enter && self.boat_here().is_some() && !self.g.afloat() { self.go(Scr::Boats); return None; } if self.g.driver && self.c.tour.is_some() { self.tour_step(dt, i) } else { i } }
            None if self.auto_z.is_some() => { let mut i = crate::bot::chauffeur(&self.g, self.auto_z.unwrap(), true); if self.g.pos.distance(self.auto_z.unwrap()) < 24.0 && self.g.speed < 0.6 { i.enter = true; } i }
            None => {
                let mut i = if self.c.robot { self.robot_keys(dt) } else { self.keys(dt) };
                if i.enter && self.lift_here().is_some() { i.enter = false; self.go(Scr::Lift); return None; }
                if i.enter { if let Some(b) = self.boat_here() { if !(self.c.rent && self.g.cars[b].kind == 2) { i.enter = false; self.go(Scr::Boats); return None; } } }
                // the box of the bulbuls comes first
                if i.enter && self.s.walk == guide::S_FREE { i.enter = false; }
                if self.g.driver && self.c.tour.is_some() { self.tour_step(dt, i) } else if self.g.driver { self.taxi_step(dt, i) } else { self.autopilot(dt, i) }
            }
        };
        self.move_t += self.g.speed * dt;
        let ev = self.g.update(dt, &inp);
        self.autofocus(dt);
        // with the boat at the palms
        if self.g.afloat() && self.g.pos.z > 205.0 && self.g.place.kind == crate::hoian::K && matches!(self.mission().map(|m| &m.what), Some(Goal::Boat)) { self.finished(); self.go(Scr::Mission); return None; }
        if self.g.drive.is_none() && self.s.walk >= DONE && matches!(self.mission().map(|m| &m.what), Some(Goal::School(LESSON_TIDE))) && self.target().map_or(false, |p| vec2(p.x - self.g.pos.x, p.z - self.g.pos.z).length() < 4.0) && self.g.place.kind == 0 { self.enter_school(); return None; }
        // the strong animals of the Serengeti: nobody walks up to them
        if let Some((i, d)) = self.g.danger() {
            if d < 12.0 && self.g.birds[i].noticed < 50.0 {
                let me = self.g.pos;
                if let Some(c) = (0..self.g.cars.len()).min_by(|a, b| self.g.cars[*a].pos.distance(me).total_cmp(&self.g.cars[*b].pos.distance(me))) {
                    let q = self.g.cars[c].pos; let v = Outing::dir(self.g.cars[c].yaw, 0.0); let p = q + vec3(-v.z, 0.0, v.x) * 2.2;
                    self.g.pos = vec3(p.x, self.g.floor(p.x, p.z), p.z); self.g.view = crate::outing::View::Walk; self.view = self.g.view; self.g.bike = false;
                    self.tell("sf1"); self.toast = (self.two(["Too near on foot. Back at the car.", "Đi bộ như vậy là quá gần. Đã quay lại xe."]).to_string(), 6.0);
                }
            } else if d < 30.0 && self.toast.1 <= 0.0 && self.t - self.warned > 9.0 { self.warned = self.t; self.toast = (self.two(["A strong animal is near. Do not go closer on foot.", "Có thú mạnh ở gần. Đừng đi bộ lại gần hơn."]).to_string(), 4.0); }
        }
        self.class(dt);
        if self.scr != Scr::Play { return None; }
        self.au.engine(if self.g.drive.map_or(false, |i| self.g.cars[i].kind == 2) { 0.0 } else if self.g.drive.is_some() { 0.10 + 0.012 * self.g.speed } else { 0.0 });
        if let Some(b) = &mut self.bot { b.watch(&self.g, &ev); }
        // nothing in the picture for a while: first the binoculars, then the camera
        if self.g.view == crate::outing::View::Camera && self.s.walk >= DONE && self.s.help && !self.c.soft.gt(&0.5) { self.lost.0 += dt; } else { self.lost.0 = 0.0; }
        if self.lost.0 > 3.5 && self.t - self.lost.1 > 40.0 && !(self.g.guest() && self.g.speed > 0.8) { self.lost = (0.0, self.t); self.toast = (self.two(if crate::plat::touch() { ["No bird here? Find it with the binoculars first, then take the camera.", "Không thấy chim? Hãy tìm bằng ống nhòm trước, rồi mới dùng máy ảnh."] } else { ["No bird here? Press F: find it with the binoculars first. Then hold the right mouse button: the camera looks at the same spot.", "Không thấy chim? Bấm F: tìm bằng ống nhòm trước. Rồi giữ chuột phải: máy ảnh nhìn đúng chỗ đó."] }).to_string(), 7.0); }
        let mut shot = None;
        for e in ev {
            match e {
                Ev::Call { sp, pos } => { let (l, r) = self.ears(pos); self.au.call(SPECIES[sp].id, l, r); self.call = Some((sp, pos, 3.6)); }
                Ev::Ride => { self.au.play("bell", 0.4); self.stance = 0; self.keys_t = if self.s.hint >= HINTS { 7.0 } else { 0.0 }; }
                Ev::Leave => { self.au.play("click", 0.5); self.view = crate::outing::View::Walk; }
                Ev::Crash => self.au.play("step", 0.9),
                Ev::Trash => { self.au.play("coin", 0.5); self.s.mcnt += 1; self.count_done(); }
                Ev::Snare => { self.au.play("star", 0.5); self.s.mcnt += 1; let s = self.tr("snare_ok"); self.say(s); self.count_done(); }
                Ev::School => self.enter_school(),
                Ev::Road => { self.from = Scr::Play; self.go(Scr::Places); self.from = Scr::Play; }
                Ev::Spotted(_) => { self.au.play("star", 0.4); if matches!(self.mission().map(|m| &m.what), Some(Goal::Spot(_))) { self.s.mcnt += 1; if self.mission_count() >= need(self.s.mis) { self.view = crate::outing::View::Walk; self.count_done(); } } }
                Ev::Step => self.au.play("step", 0.16),
                Ev::Flew(sp) => { self.au.play("wings", 0.4); if self.g.birds.iter().any(|b| b.sp == sp && b.pos.distance(self.g.pos) < 24.0) && self.g.drive.is_none() && self.toast.1 <= 0.0 { let s = self.tr("flew"); self.say(s); } }
                Ev::Shot(s) => { self.au.play("shutter", 0.7); self.flash = 1.0; if !self.wood_photo() { shot = Some(s); } }
            }
        }
        if let Some((sp, pos, left)) = self.call {
            let (l, r) = self.ears(pos);
            self.au.turn(SPECIES[sp].id, l, r);
            self.call = if left > dt { Some((sp, pos, left - dt)) } else { None };
        }
        // small lessons, each only once
        let tip = |a: &mut App, n: u32, k: &str| if a.s.tips & (1 << n) == 0 { a.s.tips |= 1 << n; let s = a.tr(k); a.toast = (s.to_string(), 8.0); };
        if self.s.walk < DONE { return shot; }
        if self.st > 1.5 && self.toast.1 <= 0.0 { tip(self, 0, "tip1"); }
        if self.g.view == crate::outing::View::Walk && self.g.birds.iter().any(|b| b.noticed > 1.2) && self.toast.1 <= 0.0 { tip(self, 1, "tip2"); }
        if self.g.view == crate::outing::View::Camera && self.toast.1 <= 0.0 { tip(self, 2, "tip3"); }
        if self.g.is_night() && self.toast.1 <= 0.0 { tip(self, 3, "sleep"); }
        shot
    }
    fn count_done(&mut self) { if self.mission_count() >= need(self.s.mis) { self.finished(); self.go(Scr::Mission); } }
    /// autofocus: the bird that can be seen nearest to the middle; the wooden bird; or else whatever stands in the middle
    fn sharp_at(&self) -> (f32, bool) {
        let g = &self.g;
        let (e, l) = (g.eye(), g.look());
        let tall = (g.fov() * 0.5).tan();
        let bird = (0..g.birds.len()).map(|i| g.aim_point(i)).chain(if g.place.kind == 0 { Some(guide::wooden() + Vec3::Y * 0.12) } else { None })
            .filter_map(|p| { let v = p - e; let d = v.dot(l); let off = (v - l * d).length() / d.max(0.01) / tall; if d > 0.5 && d < 350.0 && off < 0.75 && g.place.clear(e, e + v * (1.0 - 0.25 / v.length().max(0.5))) { Some((off, v.length())) } else { None } })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, d)) = bird { return (d, true); }
        // how far is it free in the middle? ground, rocks, trunks and crowns stop the eye
        if g.place.clear(e, e + l * 300.0) { return (300.0, false); }
        let (mut a, mut b) = (0.8f32, 300.0f32);
        for _ in 0..12 { let m = (a * b).sqrt(); if g.place.clear(e, e + l * m) { a = m; } else { b = m; } }
        (b, false)
    }
    /// the lens needs a short moment, like a real one
    fn autofocus(&mut self, dt: f32) {
        if self.g.view == crate::outing::View::Walk { self.c.af = 0.0; return; }
        let (to, bird) = self.sharp_at();
        // without a bird the whole view stays clear enough to search in
        self.c.soft += (if bird { 1.0 } else { 0.0 } - self.c.soft) * (1.0 - (-dt * 7.0).exp());
        self.c.af = if self.c.af <= 0.0 { to } else { (self.c.af.ln() + (to.ln() - self.c.af.ln()) * (1.0 - (-dt * 11.0).exp())).exp() };
    }
    fn cam(&self) -> Cam {
        let g = &self.g;
        if g.view == crate::outing::View::Walk { let (p, d) = g.third(); return Cam { pos: p, dir: d, fov: g.fov(), focus: 12.0, blur: 0.0 }; }
        let (e, l) = (g.eye(), g.look());
        let (f, soft) = if self.c.af > 0.0 { (self.c.af, self.c.soft) } else { let (d, b) = self.sharp_at(); (d, if b { 1.0 } else { 0.0 }) };
        Cam { pos: e, dir: l, fov: g.fov(), focus: f, blur: if g.view == crate::outing::View::Camera { (g.mm / 300.0 * 15.0 * if g.dial.manual { (6.3 / g.stop()).powf(0.8) } else { 1.0 }).clamp(2.0, 28.0) * soft } else { 1.6 * g.near * soft } }
    }
    fn result(&mut self, shot: Shot, pic: Texture2D) {
        let sp = shot.sp;
        let order = self.names_for(sp);
        // chapter 1: only four names and a hint. Later more names, chapter by chapter
        let free = chapter(self.s.mis.min(MISSIONS.len() - 1)) == 0;
        let help = [4, 2, 1, 0][chapter(self.s.mis.min(MISSIONS.len() - 1)).min(3)];
        let mut names = order.clone();
        Self::fewer(&mut names, &order, CLUES[help].0);
        for i in (1..names.len()).rev() { let j = self.g.rng.u() as usize % (i + 1); names.swap(i, j); }
        self.res = Some(Result_ { first: self.s.seen[sp].0 == 0, old: self.s.seen[sp].1, shot, names, picked: None, coins: 0, pic, help, wrong: vec![], order, free, start: help });
        self.bot_t = 0.0;
        self.hush();
        if self.s.tips & (1 << 21) == 0 && !free { self.s.tips |= 1 << 21; self.tell("q1"); }
        self.go(Scr::Quiz);
    }
    /// a bird in flight is hard to catch: extra coins, more for a sharp photo
    fn wing_bonus(s: &Shot) -> i32 { if !s.fly || crate::outing::runs(SPECIES[s.sp].id) { 0 } else if s.ok[1] { 30 } else { 15 } }
    fn answer(&mut self, i: usize) {
        let Some(r) = &mut self.res else { return };
        if r.picked.is_some() { return; }
        if i >= r.names.len() || r.wrong.contains(&r.names[i]) { return; }
        // a wrong name costs nothing: look again, with one clue more
        if r.names[i] != 0 {
            let (n, sp) = (r.names[i], r.shot.sp);
            r.wrong.push(n);
            let first = r.wrong.len() == 1;
            self.au.play("wrong", 0.5);
            if first { let c = self.s.clock; self.s.know[sp].wrong(c); self.hush(); self.tell("q2"); }
            self.clue();
            return;
        }
        r.picked = Some(i);
        self.hush();
        let Some(r) = &mut self.res else { return };
        let right = true;
        let full = pay(SPECIES[r.shot.sp].coin, r.first, r.old, r.shot.stars, true);
        r.coins = ((full as f32 * if r.free { 1.0 } else { CLUES[r.help].1 / CLUES[r.start].1 }).round() as i32).max(1) + Self::wing_bonus(&r.shot);
        let (sp_, clean, alone, first) = (r.shot.sp, r.wrong.is_empty(), r.wrong.is_empty() && r.help == r.start, r.first);
        let clock = self.s.clock;
        let kn = &mut self.s.know[sp_];
        let was = kn.n;
        if clean { kn.right(clock); } else { kn.n = kn.n.max(1); kn.due = clock + 2.0; }
        let v = &mut self.c.visit;
        v.photos += 1;
        if first { v.new.push(sp_); } else if self.s.know[sp_].n > was { v.better.push(sp_); }
        if alone { v.alone += 1; }
        self.s.named += 1;
        if (guide::S_LISTEN..guide::S_CARE).contains(&self.s.walk) { self.walk_to(guide::S_CARE); }
        let r = self.res.as_mut().unwrap();
        self.s.coins += r.coins;
        let e = &mut self.s.seen[r.shot.sp];
        e.0 += 1;
        let better = r.shot.stars >= e.1;
        let (sp1, at) = (r.shot.sp, r.shot.bird.and_then(|b| self.g.birds.get(b)).map_or(self.g.pos, |b| b.pos));
        e.1 = e.1.max(r.shot.stars);
        self.note_spot(sp1, at, better);
        self.au.play(if right { "right" } else { "wrong" }, 0.7);
        self.keep();
        let (sp, st) = { let r = self.res.as_ref().unwrap(); (r.shot.sp, r.shot.stars) };
        self.mission_photo(sp, st);
    }
    fn keep(&mut self) { if self.test { return; } self.s.hour = self.g.hour; self.s.month = self.g.month; self.s.place = self.g.place.kind; self.s.store(); }

    /// how the camera stands for the picture that is kept: a little closer around the bird, as photographers cut it
    fn close_up(&self, mut c: Cam, sp: usize, bird: usize) -> Cam {
        let v = self.g.aim_point(bird) - c.pos;
        let tall = (c.fov * 0.5).tan();
        let size = SPECIES[sp].cm / 100.0 / (2.0 * v.length().max(0.1) * tall);
        let zoom = (0.46 / size).clamp(1.0, 1.9 * WIDE);
        // the bird in the middle when it comes very near, else where it was
        let k = (1.0 - 1.0 / zoom).clamp(0.0, 1.0);
        c.dir = c.dir.lerp(v.normalize_or(c.dir), k).normalize();
        c.fov = 2.0 * (tall / zoom).atan();
        c.blur = (c.blur * zoom.sqrt()).min(28.0);
        c
    }
    /// picture of the scene without words, 3:2, small
    fn grab(&mut self) -> (Image, Texture2D) {
        #[cfg(not(target_arch = "wasm32"))]
        let im = get_screen_data();
        #[cfg(target_arch = "wasm32")]
        let im = { let (w, h) = (screen_width() as usize, screen_height() as usize); Image { width: w as u16, height: h as u16, bytes: crate::plat::pixels(w, h) } };
        let (w, h) = (im.width as usize, im.height as usize);
        let cw = (h as f32 * 1.5).min(w as f32);
        let ch = cw / 1.5;
        let (cx, cy) = ((w as f32 - cw) * 0.5, (h as f32 - ch) * 0.5);
        let (ow, oh) = (720usize, 480usize);
        let mut o = Image::gen_image_color(ow as u16, oh as u16, WHITE);
        let k = cw / ow as f32;
        let n = (k.ceil() as usize).clamp(2, 5);
        for y in 0..oh {
            for x in 0..ow {
                let mut s = [0u32; 3];
                for dy in 0..n { for dx in 0..n {
                    let px = (cx + (x as f32 + (dx as f32 + 0.5) / n as f32) * k) as usize;
                    let py = (cy + (y as f32 + (dy as f32 + 0.5) / n as f32) * k) as usize;
                    let i = (py.min(h - 1) * w + px.min(w - 1)) * 4;
                    for c in 0..3 { s[c] += im.bytes[i + c] as u32; }
                } }
                // the screen is read from the bottom up
                let j = ((oh - 1 - y) * ow + x) * 4;
                for c in 0..3 { o.bytes[j + c] = (s[c] / (n * n) as u32) as u8; }
                o.bytes[j + 3] = 255;
            }
        }
        let tex = Texture2D::from_image(&o);
        tex.set_filter(FilterMode::Linear);
        (o, tex)
    }
    /// the best own photo of each kind stays for the field book
    fn mine_keep(&mut self, sp: usize, o: &Image, tex: &Texture2D) {
        self.mine[sp] = Some(tex.clone());
        // test mode leaves your own photos alone
        if self.test { return; }
        #[cfg(target_arch = "wasm32")]
        crate::plat::photo(&crate::person::file(&format!("my_{}", SPECIES[sp].id)), &o.bytes, o.width as i32, o.height as i32);
        #[cfg(not(target_arch = "wasm32"))]
        album::to_file(o.clone(), crate::person::file(&format!("my_{}.png", SPECIES[sp].id)));
    }

    // ------------------------------------------------ on top of the program
    fn hud(&mut self, cam: &Cam) {
        self.ui.hot.borrow_mut().clear();
        let touch = crate::plat::touch();
        let (w, l) = (self.ui.w(), self.s.lang);
        // the nearest kind that is still missing
        let near = |i: usize| self.g.birds.iter().filter(|b| b.sp == i).map(|b| b.pos.distance(self.g.pos)).fold(9e9, f32::min);
        let want = (0..SPECIES.len()).filter(|i| self.s.seen[*i].0 == 0 && near(*i) < 9e8).min_by(|a, b| near(*a).total_cmp(&near(*b)));
        let want_hab = want.and_then(|i| self.g.birds.iter().filter(|b| b.sp == i).min_by(|a, b| a.pos.distance(self.g.pos).total_cmp(&b.pos.distance(self.g.pos)))).map_or(Hab::Sky, |b| self.g.place.perches[b.perch].hab);
        let want_pic = want.and_then(|i| self.mini(i));
        let g = &self.g;
        let ui = &self.ui;
        let help = self.s.help;
        let aspect = screen_width() / screen_height();
        let vp = Mat4::perspective_rh_gl(cam.fov, aspect, 0.1, 500.0) * Mat4::look_at_rh(cam.pos, cam.pos + cam.dir, Vec3::Y);
        let on = |p: Vec3| -> Option<(f32, f32)> { let q = vp * p.extend(1.0); if q.w < 0.1 { return None; } Some(((q.x / q.w * 0.5 + 0.5) * w, (0.5 - q.y / q.w * 0.5) * 1080.0)) };
        use crate::outing::View as V;
        if g.view == V::Bino {
            // two wide round glasses that melt into one very wide view
            let dark = Color::new(0.07, 0.10, 0.10, 0.98);
            let (r, off) = (508.0f32, (w * 0.5 - 508.0 - 14.0).max(0.0));
            let k = ui.s();
            let mut x = 0.0f32;
            while x < w {
                let d = ((x + 1.0 / k - w * 0.5).abs() - off).max(0.0);
                let dip = 58.0 * (1.0 - ((x + 1.0 / k - w * 0.5) / (off * 0.62 + 1.0)).powi(2)).max(0.0).powi(2);
                let h = if d < r { (r * r - d * d).sqrt() - dip } else { 0.0 };
                for (m, c) in [(0.0f32, dark), (16.0, a(dark, 0.32)), (30.0, a(dark, 0.18))] {
                    let y = (540.0 - h + m).min(540.0);
                    draw_rectangle(x * k, 0.0, 2.0, y * k, c);
                    draw_rectangle(x * k, (1080.0 - y) * k, 2.0, y * k + 1.0, c);
                }
                x += 2.0 / k;
            }
        }
        if g.view == V::Camera {
            // the viewfinder: a frame round the picture, darker outside
            let cw = (1080.0f32 * 1.5).min(w - 40.0) * 0.5 - 30.0;
            let (x0, x1, y0, y1) = (w * 0.5 - cw, w * 0.5 + cw, 34.0, 1046.0);
            let k = ui.s();
            let dark = Color::new(0.04, 0.06, 0.06, 0.62);
            for (x, y, ww, h) in [(0.0, 0.0, w, y0), (0.0, y1, w, 1080.0 - y1), (0.0, y0, x0, y1 - y0), (x1, y0, w - x1, y1 - y0)] { draw_rectangle(x * k, y * k, ww * k + 0.5, h * k + 0.5, dark); }
            let c = a(CREAM, 0.95);
            for (x, y, ww, h) in [(x0 - 5.0, y0 - 5.0, x1 - x0 + 10.0, 5.0), (x0 - 5.0, y1, x1 - x0 + 10.0, 5.0), (x0 - 5.0, y0, 5.0, y1 - y0), (x1, y0, 5.0, y1 - y0)] { draw_rectangle(x * k, y * k, ww * k, h * k, c); }
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let (x, y) = (if sx < 0.0 { x0 + 26.0 } else { x1 - 26.0 }, if sy < 0.0 { y0 + 26.0 } else { y1 - 26.0 });
                ui.rr(if sx > 0.0 { x - 60.0 } else { x }, if sy > 0.0 { y - 5.0 } else { y }, 60.0, 5.0, 2.0, a(CREAM, 0.7));
                ui.rr(if sx > 0.0 { x - 5.0 } else { x }, if sy > 0.0 { y - 60.0 } else { y }, 5.0, 60.0, 2.0, a(CREAM, 0.7));
            }
            // from a boat or a jeep that moves: a wide view is easier
            if g.guest() && g.speed > 0.8 && !touch {
                let wide = self.g.mm > self.g.zoom_range().0 * 1.12;
                let tx = self.two(if wide { ["It moves: turn the wheel back for a wider view", "Đang di chuyển: lăn chuột lùi để nhìn rộng hơn"] } else { ["It moves: keep the bird in the middle.  Space: stop", "Đang di chuyển: giữ chim ở giữa.  Phím cách: dừng"] });
                let bw = ui.width(tx, 28.0, true) + 60.0;
                ui.rr(w * 0.5 - bw * 0.5, 54.0, bw, 56.0, 26.0, if wide { a(SUN, 0.95) } else { a(CREAM, 0.90) });
                ui.mid(tx, w * 0.5, 92.0, 28.0, INK, true);
            }
            // focus square follows the bird
            if help {
                for (i, b) in g.birds.iter().enumerate() {
                    let p = g.aim_point(i);
                    let d = p.distance(cam.pos);
                    let size = SPECIES[b.sp].cm / 100.0 / (2.0 * d * (cam.fov * 0.5).tan());
                    if d > 90.0 || size < 0.012 || !g.place.clear(cam.pos, p) { continue; }
                    if let Some((x, y)) = on(p) {
                        if (x - w * 0.5).abs() > cw || (y - 540.0).abs() > 520.0 { continue; }
                        let r = (size * 640.0).clamp(34.0, 330.0);
                        let c = if size >= BIG { a(LEAF, 0.95) } else { a(SUN, 0.95) };
                        for q in 0..4 { let m = std::f32::consts::FRAC_PI_4 + q as f32 * std::f32::consts::FRAC_PI_2; ui.arc(x, y, r, 6.0, m - 0.32, m + 0.32, c); }
                    }
                }
            }
        }
        if g.view == V::Walk {
            if help {
                for (i, b) in g.birds.iter().enumerate() {
                    if b.noticed < 0.35 { continue; }
                    if let Some((x, y)) = on(g.aim_point(i)) {
                        let al = ((b.noticed - 0.35) * 1.6).min(1.0);
                        let c = if b.alarm > 0.5 { RED } else { CREAM };
                        ui.arc(x, y, 27.0, 5.0, -1.5708, -1.5708 + 6.2832 * al * 0.5, a(c, al * 0.95));
                        ui.arc(x, y, 27.0, 5.0, -1.5708 + 6.2832 * al * 0.5, -1.5708 + 6.2832 * al, a(c, al * 0.95));
                        if b.alarm > 0.5 { ui.rr(x - 3.0, y - 66.0, 6.0, 18.0, 3.0, RED); ui.dot(x, y - 41.0, 4.0, RED); }
                    }
                }
            }
            // time, month, coins
            let when = format!("{}  ·  {}", hm(g.hour), t(l, &format!("m{}", g.month + 1)));
            let cw = ui.width(&when, 30.0, true) + 100.0;
            ui.card(48.0, 44.0, cw, 64.0, 32.0, a(CREAM, 0.94));
            if g.is_night() { ui.dot(82.0, 76.0, 17.0, SUN); ui.dot(90.0, 70.0, 15.0, CREAM); } else { ui.i_sun(82.0, 76.0, 44.0); }
            ui.text(&when, 116.0, 87.0, 30.0, INK, true);
            let c = self.s.coins.to_string();
            let c2 = ui.width(&c, 30.0, true) + 100.0;
            ui.card(48.0 + cw + 18.0, 44.0, c2, 64.0, 32.0, a(CREAM, 0.94));
            ui.i_coin(48.0 + cw + 52.0, 76.0, 46.0);
            ui.text(&c, 48.0 + cw + 84.0, 87.0, 30.0, INK, true);
            // the tide, where the sea is near
            if has_sea(g.place.kind) && (matches!(g.here(), Hab::Sand | Hab::Rocks | Hab::Wet | Hab::Cliff | Hab::River) || matches!(self.mission().map(|m| &m.what), Some(Goal::In(h, _)) if h.contains(&Hab::Sand))) {
                let (now, soon) = (tide(g.month, g.hour), tide(g.month, g.hour + 0.2));
                let tx = if now < -0.75 { self.two(["Low tide", "Triều thấp"]) } else if now > 0.75 { self.two(["High tide", "Triều cao"]) } else if soon < now { self.two(["Water goes away", "Nước đang rút"]) } else { self.two(["Water comes back", "Nước đang lên"]) };
                let x = 48.0 + cw + 18.0 + c2 + 18.0;
                let tw = ui.width(tx, 27.0, true) + 86.0;
                ui.card(x, 44.0, tw, 64.0, 32.0, a(CREAM, 0.94));
                // a glass with the height of the water
                ui.rr(x + 22.0, 56.0, 34.0, 40.0, 8.0, a(INK, 0.14));
                let hh = 6.0 + 32.0 * (now * 0.5 + 0.5);
                ui.rr(x + 22.0, 96.0 - hh, 34.0, hh, 6.0, TURQ);
                let d = if soon > now { -1.0 } else { 1.0 };
                ui.tri([(x + 31.0, 76.0 - 4.0 * d), (x + 47.0, 76.0 - 4.0 * d), (x + 39.0, 76.0 + 9.0 * d)], INK);
                ui.text(tx, x + 68.0, 86.0, 27.0, INK, true);
            }
            // music and sounds: N and K
            if touch {
                for i in 0..3 {
                    let x = 48.0 + i as f32 * 132.0;
                    let on = i == 2 || !self.s.mute[i];
                    ui.card(x, 124.0, 120.0, 84.0, 30.0, a(CREAM, if on { 0.90 } else { 0.70 }));
                    if i == 2 { for q in [-1.0f32, 1.0] { ui.rr(x + 60.0 + q * 13.0 - 6.0, 146.0, 12.0, 40.0, 5.0, INK); } } else { self.i_sound(x + 60.0, 166.0, 46.0, i, on); }
                    ui.hot(x - 5.0, 112.0, 130.0, 104.0, [25, 26, 23][i]);
                }
            } else { for i in 0..2 { let x = 48.0 + i as f32 * 108.0; let on = !self.s.mute[i]; ui.card(x, 122.0, 98.0, 52.0, 25.0, a(CREAM, if on { 0.86 } else { 0.70 })); self.i_sound(x + 32.0, 148.0, 32.0, i, on); ui.text(["N", "K"][i], x + 64.0, 157.0, 24.0, SOFT, true); } }
            if !touch { let tx = format!("Esc  {}", self.two(["menu", "menu"])); let ui = &self.ui; ui.card(264.0, 122.0, ui.width(&tx, 24.0, true) + 36.0, 52.0, 25.0, a(CREAM, 0.86)); ui.text(&tx, 282.0, 157.0, 24.0, INK, true);
                if report::folder().is_some() { let x = 274.0 + ui.width(&tx, 24.0, true) + 36.0; let r = format!("F8  {}", self.two(["report", "báo lỗi"])); ui.card(x, 122.0, ui.width(&r, 24.0, true) + 36.0, 52.0, 25.0, a(SUN, 0.90)); ui.text(&r, x + 18.0, 157.0, 24.0, INK, true); } }
            // what to look for now
            if let Some(i) = want.filter(|_| self.s.walk >= DONE) {
                let s = &SPECIES[i];
                let (bw, x, y) = (420.0, w - 48.0 - 420.0, self.card_end() + 22.0);
                ui.card(x, y, bw, 118.0, 28.0, a(CREAM, 0.90));
                if let Some(p) = &want_pic { ui.picture(p, x + 10.0, y + 10.0, 132.0, 82.0, CREAM); }
                ui.mid(s.credit, x + 76.0, y + 108.0, if ui.width(s.credit, 13.0, false) > 136.0 { 9.5 } else { 13.0 }, SOFT, false);
                ui.text(t(l, "look_for"), x + 158.0, y + 32.0, 21.0, SOFT, true);
                let mut z = 27.0;
                while ui.width(crate::lang::p(l, &s.name), z, true) > bw - 172.0 && z > 17.0 { z -= 1.0; }
                ui.text(crate::lang::p(l, &s.name), x + 158.0, y + 62.0, z, INK, true);
                let hn = crate::lang::p(l, &crate::hab::info(want_hab).name);
                ui.i_pin(x + 168.0, y + 86.0, 22.0);
                ui.text(hn, x + 186.0, y + 94.0, 22.0, TURQ_D, true);
            }
        }
        // where the call comes from
        if let Some((sp, pos, left)) = self.call {
            if help && g.view != V::Bino {
                let v = pos - g.eye();
                let rel = wrap(Outing::yaw_to(v) - g.yaw);
                let al = (left * 2.0).min(1.0) * ((3.6 - left) * 5.0).min(1.0);
                let (x, y) = (w * 0.5 - rel.sin() * w * 0.40, 540.0 - rel.cos() * 385.0);
                let d = v.length();
                let word = format!("{} · {}", t(l, "call"), t(l, if d < 24.0 { "near" } else { "far" }));
                let bw = ui.width(&word, 27.0, true) + 96.0;
                // never over the cards in the corners
                let (l_, r_) = if y < 440.0 { (590.0, 680.0) } else if y > 760.0 { (480.0, 560.0) } else { (60.0, 60.0) };
                let x = x.clamp((bw * 0.5 + l_).min(w * 0.5), (w - bw * 0.5 - r_).max(w * 0.5));
                ui.rr(x - bw * 0.5, y - 30.0, bw, 60.0, 30.0, a(CREAM, 0.93 * al));
                if al > 0.6 { ui.icon(12, x - bw * 0.5 + 38.0, y, 40.0); }
                ui.text(&word, x - bw * 0.5 + 70.0, y + 9.0, 27.0, a(INK, al), true);
                let (dx, dy) = (-rel.sin(), -rel.cos());
                let (px, py) = (x + dx * (bw * 0.5 + 26.0), y + dy * 52.0);
                ui.tri([(px + dx * 16.0, py + dy * 16.0), (px - dy * 13.0, py + dx * 13.0), (px + dy * 13.0, py - dx * 13.0)], a(SUN, al));
            }
            let _ = sp;
        }
        if !touch && self.keys_t > 0.0 && self.toast.1 <= 0.0 && self.c.now.is_none() && (self.s.hint >= HINTS || !help) {
            let ks: &[&str] = match g.view { V::Walk if g.guest() => &["k_seat"], V::Walk if g.afloat() => &["k_park", "k_row"], V::Walk if g.parked() => &["k_park", "k_drive"], V::Walk if g.drive.is_some() => &["k_drive"], V::Walk => &["k_walk", "k_cam"], V::Bino => &["k_bino"], V::Camera => &["k_shoot"] };
            let al = self.keys_t.min(1.0);
            let y0 = if g.view == V::Camera { 880.0 } else if g.view == V::Bino { 975.0 } else { 1034.0 - 42.0 * (ks.len() - 1) as f32 };
            // between the small map and the three figures; smaller letters in a narrow window
            let (x0, x1) = if g.view == V::Camera { (60.0, w - 60.0) } else { (365.0, w - 516.0) };
            let full = ks.iter().map(|k| ui.width(t(l, k), 27.0, true)).fold(0.0, f32::max);
            let z = (27.0 * (x1 - x0 - 50.0) / full).min(27.0);
            let bw = full * z / 27.0 + 50.0;
            let cx = (w * 0.5).clamp(x0 + bw * 0.5, (x1 - bw * 0.5).max(x0 + bw * 0.5));
            ui.rr(cx - bw * 0.5, y0 - 34.0, bw, 42.0 * ks.len() as f32 + 14.0, 24.0, a(CREAM, 0.80 * al));
            for (i, k) in ks.iter().enumerate() { ui.mid(t(l, k), cx, y0 + 42.0 * i as f32, z, a(INK, al), true); }
        }
        if self.toast.1 > 0.0 {
            let al = self.toast.1.min(1.0);
            let tw = ui.width(&self.toast.0, 32.0, true);
            let (bw, lines) = if tw > 1000.0 { (1080.0, 2) } else { (tw + 130.0, 1) };
            let y = if g.view == V::Camera { 770.0 } else { 930.0 } - 20.0 * (lines - 1) as f32;
            let y = if g.view == V::Walk && !touch && w * 0.5 + bw * 0.5 > w - 512.0 { y - 112.0 } else { y };
            ui.card(w * 0.5 - bw * 0.5, y, bw, 40.0 + 41.0 * lines as f32, 34.0, a(CREAM, 0.95 * al));
            ui.i_feather(w * 0.5 - bw * 0.5 + 48.0, y + 20.0 + 20.0 * lines as f32, 48.0, a(TURQ, al));
            ui.para(&self.toast.0, w * 0.5 - bw * 0.5 + 88.0, y + 51.0, bw - 120.0, 32.0, a(INK, al), true, 3);
        }
        if self.flash > 0.0 { draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 1.0, 1.0, self.flash * 0.6)); }
    }

    // ------------------------------------------------ menus
    fn top(&mut self, title: &str, icon: u8) {
        let w = self.ui.w();
        self.ui.veil(0.80);
        if self.ui.pill(60.0, 48.0, 190.0, 76.0, &format!("     {}", self.tr("back")), CREAM, 30.0) || is_key_pressed(KeyCode::Escape) { self.au.play("click", 0.5); let f = self.from; self.go(f); }
        self.ui.icon(11, 94.0, 86.0, 34.0);
        self.ui.icon(icon, 320.0, 86.0, 74.0);
        self.ui.text(title, 372.0, 106.0, 60.0, INK, true);
        let c = self.s.coins.to_string();
        let cw = self.ui.width(&c, 32.0, true) + 104.0;
        self.ui.card(w - 60.0 - cw, 50.0, cw, 68.0, 34.0, CREAM);
        self.ui.i_coin(w - 60.0 - cw + 38.0, 84.0, 50.0);
        self.ui.text(&c, w - 60.0 - cw + 74.0, 95.0, 32.0, INK, true);
    }
    fn title(&mut self) {
        let (mut out, mut ask) = (false, false);
        let w = self.ui.w();
        let l = self.s.lang;
        let pause = self.scr == Scr::Pause;
        for i in 0..24 { self.ui.rr(0.0, 0.0, 760.0 * (1.0 - i as f32 / 24.0), 1080.0, 0.0, Color::new(1.0, 0.98, 0.92, 0.022)); }
        let ui = &self.ui;
        let (x0, y0) = (112.0, 86.0);
        ui.card(x0, y0, 124.0, 124.0, 40.0, Color::new(0.72, 0.88, 0.55, 1.0));
        ui.i_bird(x0 + 58.0, y0 + 64.0, 92.0);
        let ts = 68.0 * ((w - 640.0 - x0 - 150.0) / ui.width("Grand Bird Learning", 68.0, true)).clamp(0.5, 1.0);
        ui.text("Grand Bird Learning", x0 + 150.0, y0 + 60.0, ts, INK, true);
        ui.text(concat!("Papercraft ", env!("CARGO_PKG_VERSION")), x0 + 151.0, y0 + 121.0, 42.0, Color::new(0.03, 0.42, 0.60, 1.0), true);
        let x1 = x0 + 151.0 + ui.width(concat!("Papercraft ", env!("CARGO_PKG_VERSION")), 42.0, true) + 22.0;
        let sub = format!("{} · {}", t(l, &format!("p{}", self.g.place.kind)), t(l, &format!("c{}", self.g.place.kind)));
        ui.rr(x1, y0 + 84.0, ui.width(&sub, 28.0, true) + 68.0, 46.0, 23.0, a(CREAM, 0.80));
        ui.i_pin(x1 + 24.0, y0 + 106.0, 28.0);
        ui.text(&sub, x1 + 44.0, y0 + 116.0, 28.0, SOFT, true);
        ui.text(t(l, "what"), x0 + 6.0, y0 + 168.0, 27.0, INK, true);
        let (bx, bw, bh, gap) = (112.0, 520.0, 98.0, 22.0);
        let mut y = 284.0;
        let mut to = None;
        if ui.button(bx, y, bw, bh * 1.14, t(l, if pause || self.s.found() > 0 { "continue" } else { "play" }), SUN, 0, "") || (is_key_pressed(KeyCode::Enter) && self.st > 0.2) || (pause && is_key_pressed(KeyCode::Escape) && self.st > 0.2) { to = Some(Scr::Play); }
        y += bh * 1.14 + gap;
        let fnd = format!("{} / {} {}", self.s.found(), SPECIES.len(), t(l, "found"));
        ui.i_feather(bx + bw + 44.0, 284.0 + 56.0, 40.0, TURQ);
        ui.rr(bx + bw + 16.0, 284.0 + 28.0, ui.width(&fnd, 28.0, true) + 76.0, 56.0, 28.0, a(CREAM, 0.72));
        ui.i_feather(bx + bw + 44.0, 284.0 + 56.0, 40.0, TURQ);
        ui.text(&fnd, bx + bw + 70.0, 284.0 + 66.0, 28.0, INK, true);
        let (hw, g2) = (352.0, 18.0);
        let bh = 84.0;
        let gap = 18.0;
        let rows: [[(&str, u8, Scr); 2]; 4] = [
            [(t(l, "missions"), 9, Scr::Missions), (t(l, "map"), 3, Scr::Map)],
            [(t(l, "book"), 1, Scr::Book), (self.two(["Notebook", "Sổ tay"]), 7, Scr::Note)],
            [(t(l, "places"), 6, Scr::Places), (self.two(["Memory card", "Thẻ nhớ"]), 0, Scr::Card2)],
            [(t(l, "shop"), 2, Scr::Shop), (t(l, "settings"), 4, Scr::Settings)]];
        for r in rows { for (q, (n, ic, s)) in r.into_iter().enumerate() { if ui.button(bx + q as f32 * (hw + g2), y, hw, bh, n, CREAM, ic, "") { to = Some(s); } } y += bh + gap; }
        let due = self.due().len();
        if ui.button(bx, y, hw, 74.0, &format!("{} ({due})", self.two(["Remember", "Ôn lại"])), if due > 0 { Color::new(0.99, 0.90, 0.62, 1.0) } else { a(CREAM, 0.95) }, 1, "") { ask = true; }
        if ui.button(bx + hw + g2, y, hw, 74.0, self.two(["This visit", "Chuyến đi này"]), a(CREAM, 0.95), 9, "") { to = Some(Scr::Summary); }
        y += 74.0 + gap;
        if ui.button(bx, y, hw, 74.0, self.two(["About", "Giới thiệu"]), Color::new(0.80, 0.92, 0.74, 1.0), 8, "") { to = Some(Scr::About); }
        if ui.button(bx + hw + g2, y, hw, 74.0, t(l, "quit"), a(CREAM, 0.95), 10, "") { out = true; }
        // coins, language
        let c = self.s.coins.to_string();
        let cw = ui.width(&c, 30.0, true) + 100.0;
        ui.card(w - 112.0 - cw, 96.0, cw, 64.0, 32.0, a(CREAM, 0.96));
        ui.i_coin(w - 112.0 - cw + 34.0, 128.0, 46.0);
        ui.text(&c, w - 112.0 - cw + 66.0, 139.0, 30.0, INK, true);
        // five languages: on a narrow screen they go under the two sound buttons
        let (mut x, ly) = if w < 2300.0 { (w - 112.0, 260.0) } else { (w - 112.0 - cw - 24.0, 96.0) };
        let mut lang = None;
        for i in (0..LANGS.len()).rev() {
            let (z, pad, h) = if w < 2300.0 { (22.0, 30.0, 50.0) } else { (28.0, 56.0, 64.0) };
            let lw = ui.width(LANGS[i], z, true) + pad;
            x -= lw;
            if ui.pill(x, ly, lw, h, LANGS[i], if i == l { SUN } else { a(CREAM, 0.96) }, z) { lang = Some(i); }
            x -= if w < 2300.0 { 8.0 } else { 14.0 };
        }
        let mut mu = None;
        for i in 0..2 { let (bx, on) = (w - 112.0 - 262.0 + i as f32 * 136.0, !self.s.mute[i]); if ui.pill(bx, 178.0, 126.0, 64.0, "", if on { a(CREAM, 0.96) } else { Color::new(0.80, 0.82, 0.78, 0.96) }, 26.0) { mu = Some(i); } self.i_sound(bx + 38.0, 210.0, 40.0, i, on); ui.text(["N", "K"][i], bx + 82.0, 221.0, 29.0, SOFT, true); }
        // who uses it, and the way to change
        let nm = format!("{}   {}", self.s.name.trim(), self.two(["change person", "đổi người"]));
        let pw = ui.width(&nm, 27.0, true) + 96.0;
        let py = if w < 2300.0 { 324.0 } else { 260.0 };
        let person = ui.pill(w - 112.0 - pw, py, pw, 64.0, &format!("      {nm}"), Color::new(0.82, 0.93, 0.95, 0.97), 27.0);
        ui.dot(w - 112.0 - pw + 38.0, py + 24.0, 10.0, INK); ui.rr(w - 112.0 - pw + 22.0, py + 36.0, 32.0, 16.0, 8.0, INK);
        // rest: change the hour and the month
        let (rw, rh) = (660.0, 250.0);
        let (rx, ry) = (w - 112.0 - rw, 1080.0 - 72.0 - rh);
        // the mission about time: this card shines
        if matches!(self.mission().map(|m| &m.what), Some(Goal::Clock)) && pause { let g = 9.0 + 4.0 * (self.t * 4.0).sin(); ui.rr(rx - g, ry - g, rw + 2.0 * g, rh + 2.0 * g, 46.0, SUN); }
        ui.card(rx, ry, rw, rh, 38.0, a(CREAM, 0.95));
        ui.i_sun(rx + 52.0, ry + 50.0, 54.0);
        ui.text(&hm(self.g.hour), rx + 92.0, ry + 63.0, 38.0, INK, true);
        ui.text(t(l, "rest"), rx + 30.0, ry + 112.0, 27.0, SOFT, true);
        let mut hour = None;
        let rwid = ui.width(t(l, "rest"), 27.0, true) + 44.0;
        // at the sea also until the water is low, by day
        let sea = has_sea(self.g.place.kind);
        let low = low_at(self.g.month);
        let mut v = vec![(t(l, "morning"), 5.8f32), (t(l, "afternoon"), 15.4), (t(l, "night"), 19.2)];
        if sea { v.push((self.two(["Low tide", "Triều thấp"]), low)); let tx = format!("{} {}", self.two(["Low tide:", "Triều thấp:"]), hm(low)); ui.text(&tx, rx + rw - 30.0 - ui.width(&tx, 24.0, true), ry + 60.0, 24.0, TURQ_D, true); }
        let pw = (rw - 30.0 - rwid - 8.0 * v.len() as f32) / v.len() as f32;
        for (i, (n, h)) in v.iter().enumerate() { if ui.pill(rx + rwid + 6.0 + i as f32 * (pw + 8.0), ry + 80.0, pw, 54.0, n, if i == 3 { Color::new(0.72, 0.90, 0.96, 1.0) } else { SUN }, (26.0 * (pw - 16.0) / ui.width(n, 26.0, true)).min(26.0)) { hour = Some(*h); } }
        ui.text(t(l, "month"), rx + 30.0, ry + 196.0, 27.0, SOFT, true);
        let mut m = self.g.month as i32;
        if ui.pill(rx + 200.0, ry + 160.0, 62.0, 56.0, "<", SUN, 34.0) { m -= 1; }
        if ui.pill(rx + rw - 30.0 - 62.0, ry + 160.0, 62.0, 56.0, ">", SUN, 34.0) { m += 1; }
        ui.mid(t(l, &format!("m{}", self.g.month + 1)), rx + 200.0 + (rw - 230.0) * 0.5, ry + 198.0, 32.0, INK, true);
        if out { self.keep(); crate::plat::quit(); return; }
        if person { self.au.play("click", 0.5); self.keep(); self.from = self.scr; self.go(Scr::People); return; }
        if ask { self.au.play("click", 0.5); self.from = self.scr; self.start_ask(); return; }
        if let Some(i) = mu { self.mute(i); }
        if let Some(i) = lang { self.s.lang = i; self.au.play("click", 0.5); self.keep(); }
        // snow lies at Kushiro from December to March
        if self.g.place.kind == 7 { while !matches!(m.rem_euclid(12), 0 | 1 | 2 | 11) { m += (m - self.g.month as i32).signum().max(-1); if m == self.g.month as i32 { break; } } }
        if m != self.g.month as i32 { self.g.month = m.rem_euclid(12) as usize; self.g.fill(); self.au.play("click", 0.5); self.keep(); self.clock_used(2); if self.scr == Scr::Mission { return; } }
        if let Some(h) = hour { self.s.clock += (h - self.g.hour).rem_euclid(24.0); self.g.hour = h; self.g.fill(); self.au.play("bell", 0.5); self.keep(); self.clock_used(1); if self.scr == Scr::Mission { return; } }
        if pause && to == Some(Scr::Play) { if let Some(r) = self.c.resume.take() { self.au.play("click", 0.5); self.go(r); return; } }
        if let Some(s) = to { self.au.play("click", 0.5); self.from = self.scr; self.go(if s == Scr::Play && !pause { if self.s.walk == 0 || !self.s.met { Scr::Welcome } else if self.s.walk < DONE { Scr::Play } else { Scr::Brief } } else { s }); if s == Scr::Play { self.keys_t = self.keys_t.max(10.0); } }
    }
    fn choose_lang(&mut self) {
        let w = self.ui.w() * 0.72;
        self.ui.veil(0.35);
        self.ui.card(w * 0.5 - 380.0, 250.0, 760.0, 214.0 + 98.0 * LANGS.len() as f32, 54.0, a(CREAM, 0.97));
        self.ui.i_globe(w * 0.5, 330.0, 100.0);
        self.ui.mid(self.tr("lang_q"), w * 0.5, 420.0, 40.0, SOFT, true);
        for i in 0..LANGS.len() {
            if self.ui.pill(w * 0.5 - 260.0, 452.0 + 96.0 * i as f32, 520.0, 82.0, LANGS[i], if i == self.s.lang { SUN } else { Color::new(0.88, 0.94, 0.84, 1.0) }, 40.0) { self.s.lang = i; self.au.play("click", 0.5); self.go(Scr::Name); while get_char_pressed().is_some() {} }
        }
    }
    fn name(&mut self) {
        let w = self.ui.w() * 0.72;
        // on a phone the page shows a line with the keyboard
        if crate::plat::touch() { let tap = self.ui.click && self.ui.hit(w * 0.5 - 300.0, 440.0, 600.0, 110.0); if tap || !self.asked { self.asked = true; let n = self.s.name.clone(); crate::plat::ask(&n); } }
        if let Some(n) = crate::plat::answer() { self.s.name = n.chars().filter(|c| !c.is_control() && *c != '=').take(14).collect(); }
        report::typed(&mut self.s.name, 14, "=");
        self.ui.veil(0.35);
        let ui = &self.ui;
        ui.card(w * 0.5 - 520.0, 230.0, 1040.0, 610.0, 54.0, a(CREAM, 0.97));
        ui.i_bird(w * 0.5, 310.0, 110.0);
        ui.mid(self.tr("name_q"), w * 0.5, 420.0, 52.0, INK, true);
        ui.rr(w * 0.5 - 300.0, 450.0, 600.0, 90.0, 40.0, a(INK, 0.08));
        let cur = if (self.t * 2.0) as i32 % 2 == 0 { "|" } else { " " };
        ui.mid(&format!("{}{}", self.s.name, cur), w * 0.5, 512.0, 50.0, INK, true);
        ui.para(self.tr("hello"), w * 0.5 - 430.0, 600.0, 860.0, 30.0, SOFT, false, 4);
        let ok = !self.s.name.trim().is_empty();
        if (ui.pill(w * 0.5 - 170.0, 730.0, 340.0, 86.0, self.tr("next"), if ok { SUN } else { Color::new(0.86, 0.88, 0.82, 1.0) }, 40.0) || is_key_pressed(KeyCode::Enter)) && ok { self.au.play("click", 0.5); let f = self.from; self.go(Scr::Look); self.from = f; }
    }
    fn look(&mut self) {
        let (l, x) = (self.s.lang, 110.0);
        let old = self.s.look;
        let k = &mut self.s.look;
        let ui = &self.ui;
        ui.card(x - 40.0, 90.0, 830.0, 900.0, 54.0, a(CREAM, 0.96));
        ui.text(t(l, "look_q"), x, 170.0, 58.0, INK, true);
        let c3 = |c: [f32; 3]| Color::new(c[0], c[1], c[2], 1.0);
        ui.text(t(l, "person"), x, 230.0, 30.0, SOFT, true);
        for i in 0..6 {
            let (cx, cy) = (x + 58.0 + i as f32 * 124.0, 300.0);
            let (skin, hair, long) = people::PEOPLE[i];
            if ui.hit(cx - 56.0, cy - 56.0, 112.0, 112.0) && ui.click { k.who = i; }
            ui.dot(cx, cy, 56.0, if k.who == i { SUN } else { a(INK, 0.09) });
            if long { ui.rr(cx - 33.0, cy - 14.0, 66.0, 52.0, 16.0, c3(hair)); }
            ui.dot(cx, cy - 7.0, 32.0, c3(hair));
            ui.dot(cx, cy + 5.0, 26.0, c3(skin));
            ui.dot(cx - 10.0, cy + 4.0, 3.8, INK);
            ui.dot(cx + 10.0, cy + 4.0, 3.8, INK);
        }
        let row = |y: f32, title: &str, n: usize, col: &dyn Fn(usize) -> Color, v: &mut usize| {
            ui.text(title, x, y, 30.0, SOFT, true);
            for i in 0..n {
                let cx = x + 42.0 + i as f32 * 92.0;
                if ui.hit(cx - 42.0, y + 14.0, 84.0, 84.0) && ui.click { *v = i; }
                if *v == i { ui.dot(cx, y + 56.0, 41.0, INK); ui.dot(cx, y + 56.0, 36.0, CREAM); }
                ui.dot(cx, y + 56.0, 31.0, col(i));
            }
        };
        row(400.0, t(l, "shirt"), 8, &|i| c3(people::CLOTH[i]), &mut k.shirt);
        row(530.0, t(l, "pants"), 6, &|i| c3(people::PANTS[i]), &mut k.pants);
        ui.text(t(l, "hat"), x, 660.0, 30.0, SOFT, true);
        for i in 0..4 {
            let (cx, cy) = (x + 60.0 + i as f32 * 132.0, 722.0);
            if ui.hit(cx - 60.0, cy - 46.0, 120.0, 92.0) && ui.click { k.hat = i; }
            ui.rr(cx - 60.0, cy - 46.0, 120.0, 92.0, 28.0, if k.hat == i { SUN } else { a(INK, 0.08) });
            let c = c3(people::CLOTH[k.hatc]);
            match i {
                0 => { ui.rr(cx - 24.0, cy - 4.0, 48.0, 8.0, 4.0, SOFT); }
                1 => { ui.rr(cx - 44.0, cy + 8.0, 88.0, 13.0, 6.0, c); ui.rr(cx - 26.0, cy - 22.0, 52.0, 34.0, 12.0, c); ui.rr(cx - 26.0, cy + 1.0, 52.0, 7.0, 0.0, crate::ui::k(c, 0.65)); }
                2 => ui.tri([(cx - 46.0, cy + 20.0), (cx + 46.0, cy + 20.0), (cx, cy - 26.0)], Color::new(0.90, 0.78, 0.52, 1.0)),
                _ => { ui.arc(cx - 6.0, cy + 12.0, 0.0, 32.0, 3.1416, 6.2832, c); ui.rr(cx + 14.0, cy + 6.0, 36.0, 8.0, 4.0, crate::ui::k(c, 0.75)); }
            }
        }
        if k.hat == 1 || k.hat == 3 { row(806.0, t(l, "hatc"), 8, &|i| c3(people::CLOTH[i]), &mut k.hatc); }
        let w = ui.w();
        let done = ui.pill(w - 112.0 - 380.0, 900.0, 380.0, 100.0, t(l, "go"), SUN, 44.0) || (is_key_pressed(KeyCode::Enter) && self.st > 0.3);
        if self.s.look != old { self.au.play("click", 0.5); self.v.dress(self.s.look); }
        if done { self.au.play("right", 0.5); self.keep(); let f = self.from; if self.played { self.go(f); } else { self.go(Scr::Welcome); } }
    }
    /// small card with photo and names; the author is always there
    fn cell(&mut self, i: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
        let l = self.s.lang;
        let pic = self.mini(i);
        let ui = &self.ui;
        let s = &SPECIES[i];
        let o = ui.hit(x, y, w, h);
        let g = if o { 3.0 } else { 0.0 };
        ui.card(x - g, y - g, w + 2.0 * g, h + 2.0 * g, 26.0, CREAM);
        // words first: one line when it fits, else two
        let split = |t: &str, z: f32, small: f32, b: bool| -> (Vec<String>, f32) {
            let fit = |t: &str, mut z: f32| { while ui.width(t, z, b) > w - 12.0 && z > 8.0 { z -= 0.5; } z };
            if ui.width(t, small, b) <= w - 12.0 || (!t.contains(' ') && ui.width(t, small, b) < (w - 12.0) * 1.3) { return (vec![t.to_string()], fit(t, z)); }
            if !t.contains(' ') { let k_ = t.char_indices().nth(t.chars().count().div_ceil(2)).unwrap().0; let (p, q) = t.split_at(k_); return (vec![p.to_string(), q.to_string()], fit(p, small).min(fit(q, small))); }
            let k_ = t.char_indices().filter(|c| c.1 == ' ').min_by_key(|c| (c.0 as i32 - t.len() as i32 / 2).abs()).unwrap().0;
            let (p, q) = (&t[..k_], t[k_..].trim());
            (vec![p.to_string(), q.to_string()], fit(p, small).min(fit(q, small)))
        };
        let (n1, z1) = split(crate::lang::p(l, &s.name), 23.0, 18.5, true);
        let two = self.second(i);
        let (n2, z2) = if two.is_empty() { (vec![], 0.0) } else { split(two, 18.0, 16.0, false) };
        let th = n1.len() as f32 * z1 * 1.06 + n2.len() as f32 * z2 * 1.06 + 34.0;
        let ph = (h - th).max(h * 0.36);
        if let Some(p) = &pic { ui.picture(p, x + 8.0, y + 8.0, w - 16.0, ph, CREAM); } else { ui.rr(x + 8.0, y + 8.0, w - 16.0, ph, 22.0, a(INK, 0.08)); }
        if self.s.seen[i].0 > 0 { ui.dot(x + w - 28.0, y + 28.0, 19.0, CREAM); ui.i_star(x + w - 28.0, y + 28.0, 32.0, SUN); }
        let mut yy = y + 8.0 + ph + 2.0;
        for t in &n1 { yy += z1 * 1.06; ui.mid(t, x + w * 0.5, yy - 2.0, z1, INK, true); }
        for t in &n2 { yy += z2 * 1.06; ui.mid(t, x + w * 0.5, yy - 2.0, z2, SOFT, false); }
        let mut z = 13.0;
        while ui.width(s.credit, z, false) > w - 12.0 && z > 7.0 { z -= 0.5; }
        ui.mid(s.credit, x + w * 0.5, y + h - 8.0, z, a(SOFT, 0.85), false);
        o && ui.click && self.st > 0.2
    }
    fn intro(&mut self, page: usize) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(if page > 2 { 0.72 } else { 0.25 });
        let next;
        if page < 2 {
            let ui = &self.ui;
            let (cw, ch) = (1360.0, 760.0);
            let (x, y) = ((w - cw) * 0.5, 130.0);
            ui.card(x, y, cw, ch, 54.0, a(CREAM, 0.97));
            if page == 0 {
                if let Some(p) = self.thumbs.get(0) { ui.picture(p, x + 40.0, y + 40.0, 620.0, 540.0, CREAM); }
                ui.text(&format!("{}, {}!", t(l, "i1t"), self.s.name.trim()), x + 710.0, y + 100.0, 50.0, INK, true);
                let y2 = ui.para(t(l, "i1a"), x + 710.0, y + 170.0, 600.0, 31.0, INK, false, 7);
                ui.para(t(l, "i1b"), x + 710.0, y2 + 26.0, 600.0, 31.0, SOFT, false, 7);
            } else {
                ui.text(t(l, "i2t"), x + 60.0, y + 96.0, 54.0, INK, true);
                for i in 0..4 {
                    let bx = x + 40.0 + i as f32 * 324.0;
                    ui.rr(bx, y + 140.0, 308.0, 440.0, 36.0, Color::new(0.90, 0.95, 0.85, 1.0));
                    let (cx, cy) = (bx + 154.0, y + 250.0);
                    ui.dot(cx, cy, 82.0, CREAM);
                    match i { 0 => ui.icon(12, cx - 4.0, cy, 110.0), 1 => ui.i_feather(cx, cy, 104.0, TURQ), 2 => ui.i_camera(cx, cy, 104.0, INK), _ => ui.i_bird(cx - 8.0, cy + 4.0, 112.0) }
                    ui.dot(bx + 44.0, y + 184.0, 26.0, SUN);
                    ui.mid(&(i + 1).to_string(), bx + 44.0, y + 195.0, 32.0, INK, true);
                    ui.mid(t(l, &format!("s{}", i + 1)), cx, y + 392.0, 36.0, INK, true);
                    ui.para(t(l, &format!("s{}x", i + 1)), bx + 28.0, y + 440.0, 256.0, 27.0, SOFT, false, 5);
                }
            }
            next = ui.pill(x + cw - 40.0 - 320.0, y + ch - 130.0, 320.0, 92.0, t(l, "next"), SUN, 42.0);
            if ui.pill(x + 40.0, y + ch - 118.0, 210.0, 70.0, t(l, "skip"), Color::new(0.92, 0.94, 0.88, 1.0), 30.0) { self.au.play("click", 0.5); self.go(if self.s.walk == 0 && !self.played { Scr::Welcome } else { Scr::Brief }); return; }
        } else {
            next = self.intro_more(page);
            if !matches!(self.scr, Scr::Intro(_)) { return; }
        }
        if next || (self.st > 0.4 && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))) || (self.bot.is_some() && self.st > [5.0, 4.5, 5.0, 5.0, 5.0, 4.0, 4.0, 4.0][page]) {
            self.au.play("click", 0.5);
            self.go(if page < 7 { Scr::Intro(page + 1) } else if self.s.walk == 0 && !self.played { Scr::Welcome } else { Scr::Brief });
        }
    }
    fn quiz(&mut self) {
        let real = self.res.as_ref().map(|r| r.shot.sp).and_then(|i| self.photo(i));
        let Some(r) = &self.res else { self.go(Scr::Play); return };
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(0.55);
        let ui = &self.ui;
        let s = &SPECIES[r.shot.sp];
        let (pw, ph) = (900.0, 600.0);
        let x0 = (w - pw - 60.0 - 720.0) * 0.5;
        ui.card(x0 - 18.0, 132.0, pw + 36.0, ph + 210.0, 44.0, CREAM);
        // your picture and the real photo of this species side by side
        let (hw, hh) = (if real.is_some() { 443.0 } else { pw }, if real.is_some() { 512.0 } else { ph });
        ui.picture(&r.pic, x0, 150.0, hw, hh, CREAM);
        if let Some(q) = &real {
            ui.picture(q, x0 + hw + 14.0, 150.0, hw, hh, CREAM);
            ui.text(t(l, "yourphoto"), x0 + 10.0, 694.0, 29.0, INK, true);
            ui.text(t(l, "realphoto2"), x0 + hw + 24.0, 694.0, 29.0, INK, true);
            let z = (22.0 * (hw - 20.0) / ui.width(s.credit, 22.0, false)).min(22.0);
            ui.text(s.credit, x0 + hw + 24.0, 724.0, z, SOFT, false);
        }
        for i in 0..3 {
            let pop = ((self.st - 0.25 - i as f32 * 0.22) * 5.0).clamp(0.0, 1.0);
            let on = i < r.shot.stars as usize;
            ui.i_star(x0 + 82.0 + i as f32 * 112.0, 838.0, 104.0, a(INK, 0.10));
            if on { ui.i_star(x0 + 82.0 + i as f32 * 112.0, 838.0, 104.0 * pop, SUN); }
        }
        for (i, k_) in ["s_size", "s_sharp", "s_open", "s_light"].iter().enumerate().take(if r.shot.manual { 4 } else { 3 }) {
            let y = 798.0 + i as f32 * 42.0 - if r.shot.manual { 14.0 } else { 0.0 };
            let ok = r.shot.ok[i];
            ui.dot(x0 + 432.0, y, 14.0, if ok { LEAF } else { a(INK, 0.16) });
            if ok { ui.tri([(x0 + 425.0, y), (x0 + 431.0, y + 7.0), (x0 + 440.0, y - 7.0)], CREAM); }
            ui.text(t(l, if i == 3 && !ok { if r.shot.over > 0.0 { "bright" } else { "dark" } } else { k_ }), x0 + 460.0, y + 10.0, 30.0, if ok { INK } else { SOFT }, ok);
        }
        let x = x0 + pw + 60.0;
        ui.text(t(l, "which"), x, 190.0, 50.0, INK, true);
        let mut pick = None;
        let many = r.names.len() > 5;
        let (bw, bh, step) = if many { (353.0, 60.0, 68.0) } else { (720.0, 78.0, 85.0) };
        for (i, n) in r.names.iter().enumerate() {
            let q = self.name_of(r.shot.sp, *n);
            let (a_, b_) = (crate::lang::p(l, &q), q[0]);
            let (bx, y) = if many { (x + (i % 2) as f32 * 367.0, 222.0 + (i / 2) as f32 * step) } else { (x, 222.0 + i as f32 * step) };
            let bad = r.wrong.contains(n);
            let c = match r.picked { None => if bad { a(CREAM, 0.45) } else { CREAM }, Some(_) => if *n == 0 { Color::new(0.74, 0.90, 0.60, 1.0) } else { a(CREAM, 0.6) } };
            let o = ui.hit(bx, y, bw, bh) && r.picked.is_none() && !bad;
            let g = if o { 4.0 } else { 0.0 };
            ui.card(bx - g, y - g * 0.5, bw + 2.0 * g, bh + g, if many { 26.0 } else { 34.0 }, c);
            let ink = if bad { a(INK, 0.35) } else { INK };
            if many { let z = (27.0 * (bw - 76.0) / ui.width(a_, 27.0, true)).min(27.0); ui.dot(bx + 32.0, y + 30.0, 19.0, a(TURQ, 0.22)); ui.mid(&(i + 1).to_string(), bx + 32.0, y + 39.0, 24.0, ink, true); ui.text(a_, bx + 62.0, y + 39.0, z, ink, true); }
            else {
                ui.dot(bx + 48.0, y + 39.0, 25.0, a(TURQ, 0.22)); ui.mid(&(i + 1).to_string(), bx + 48.0, y + 50.0, 30.0, ink, true);
                let z = (34.0 * (bw - 120.0) / ui.width(a_, 34.0, true)).min(34.0);
                if l == 0 { ui.text(a_, bx + 92.0, y + 51.0, z, ink, true); } else { ui.text(a_, bx + 92.0, y + 38.0, z * 0.94, ink, true); ui.text(b_, bx + 92.0, y + 65.0, 22.0, if bad { ink } else { SOFT }, false); }
            }
            if bad { ui.rr(bx + 62.0, y + bh * 0.5 - 1.5, (bw - 90.0).min(ui.width(a_, if many { 27.0 } else { 34.0 }, true)), 3.0, 1.0, a(RED, 0.6)); }
            if self.st > 0.4 && (o && ui.click || i < 9 && is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9][i])) { pick = Some(i); }
        }
        let mut clue = false;
        if r.picked.is_none() {
            // clues that were given, and a button for the next one
            let y = 662.0;
            ui.card(x, y - 8.0, 720.0, 222.0, 36.0, CREAM);
            self.face(guide::ANNI, x + 62.0, y + 52.0, 84.0);
            let (from, n) = if r.free { (3 + r.wrong.len().min(1), 1) } else { (1 + r.start, r.help - r.start) };
            if n == 0 { ui.para(crate::lang::p(l, &guide::line("q1").unwrap().t), x + 124.0, y + 42.0, 570.0, 27.0, SOFT, false, 3); }
            for q in 0..n { let t_ = self.clue_text(from + q); let z = (26.0 * 570.0 / ui.width(&t_, 26.0, false)).min(26.0); if n == 1 { ui.para(&t_, x + 124.0, y + 42.0, 570.0, 28.0, INK, false, 3); } else { ui.text(&t_, x + 124.0, y + 34.0 + q as f32 * 36.0, z, INK, false); } }
            if r.help + 1 < CLUES.len() {
                let tx = format!("{}   ({} %)", self.two(["One clue, please", "Cho tôi một gợi ý"]), (CLUES[r.help + 1].1 / CLUES[r.start].1 * 100.0).round() as i32);
                clue = ui.pill(x, 890.0, 720.0, 84.0, &tx, Color::new(0.82, 0.93, 0.95, 1.0), 34.0) || (self.st > 0.4 && is_key_pressed(KeyCode::H));
            }
        }
        let mut next = false;
        if let Some(p) = r.picked {
            let right = r.names[p] == 0;
            let y = 662.0;
            ui.card(x, y - 8.0, 720.0, 222.0, 36.0, CREAM);
            if right {
                ui.text(t(l, "yes"), x + 34.0, y + 56.0, 42.0, LEAF, true);
                ui.para(crate::lang::p(l, &s.look), x + 34.0, y + 100.0, 652.0, 27.0, INK, false, 3);
            } else {
                let q = &s.alt[r.names[p] - 1];
                ui.text(&format!("{} {} {}", t(l, "no"), t(l, "itis"), crate::lang::p(l, &s.name)), x + 34.0, y + 40.0, 31.0, INK, true);
                let y2 = ui.para(&format!("{}: {}", crate::lang::p(l, &[q[0], q[1]]), crate::lang::p(l, &[q[2], q[3]])), x + 34.0, y + 78.0, 652.0, 26.0, SOFT, false, 2);
                ui.para(&format!("{}: {}", crate::lang::p(l, &s.name), crate::lang::p(l, &s.look)), x + 34.0, y2 + 4.0, 652.0, 26.0, INK, false, 2);
            }
            let cw = 200.0;
            ui.card(x, 890.0, cw, 84.0, 40.0, CREAM);
            ui.i_coin(x + 48.0, 932.0, 60.0);
            ui.text(&format!("+{}", r.coins), x + 90.0, 946.0, 40.0, INK, true);
            // why so many coins: a line under the stars
            let wb = Self::wing_bonus(&r.shot);
            if wb > 0 { ui.mid(&format!("{} +{wb}", self.two(["In flight! Bonus", "Chim đang bay! Thưởng thêm"])), x + 360.0, 1016.0, 30.0, SUN, true); }
            else if !r.first { let k = if r.old >= 3 { "pay_3" } else if r.shot.stars > r.old { "pay_up" } else { "pay_same" }; ui.mid(t(l, k), x + 360.0, 1016.0, 28.0, CREAM, true); }
            next = ui.pill(x + cw + 24.0, 890.0, 720.0 - cw - 24.0, 84.0, t(l, "next"), SUN, 38.0) || ((is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) && self.st > 0.6);
        }
        if self.bot.is_some() { self.bot_t += get_frame_time().min(0.1); if r.picked.is_none() && self.bot_t > 2.2 { pick = r.names.iter().position(|n| *n == 0); self.bot_t = 0.0; } else if r.picked.is_some() && self.bot_t > 2.6 { next = true; self.bot_t = 0.0; } }
        let sp = r.shot.sp;
        if clue { self.clue(); } else if let Some(i) = pick { self.answer(i); }
        if next { self.au.play("coin", 0.5); self.go(Scr::Card(sp, true)); }
    }
    fn card(&mut self, sp: usize, after: bool) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let known = self.s.seen[sp].0 > 0;
        let (pic, my) = (self.photo(sp), if known { self.my(sp) } else { None });
        self.ui.veil(0.72);
        let ui = &self.ui;
        let s = &SPECIES[sp];
        let tw = 1690.0f32.min(w - 60.0);
        let x0 = (w - tw) * 0.5;
        ui.card(x0, 56.0, tw, 968.0, 50.0, CREAM);
        let (pw, ph) = (tw * 0.50, tw * 0.50 / 1.5);
        let (px, py) = (x0 + 32.0, 88.0);
        if let Some(p) = &pic { ui.picture(p, px, py, pw, ph, CREAM); } else { ui.rr(px, py, pw, ph, 26.0, a(INK, 0.09)); ui.i_feather(px + pw * 0.5, py + ph * 0.44, 190.0, a(INK, 0.22)); ui.mid(t(l, "notyet"), px + pw * 0.5, py + ph * 0.80, 40.0, SOFT, true); }
        let mut y = py + ph + 36.0;
        if !known { let tx = t(l, "notyet"); let cw = ui.width(tx, 30.0, true) + 56.0; ui.card(px + 24.0, py + 24.0, cw, 56.0, 28.0, CREAM); ui.text(tx, px + 52.0, py + 62.0, 30.0, SOFT, true); }
        {
            y = ui.para(&format!("{}: {}", t(l, "realphoto"), s.credit), px + 6.0, y, pw - 12.0, 23.0, SOFT, false, 2);
            if !s.call_by.is_empty() { y = ui.para(&format!("{}: {}", t(l, "callby"), s.call_by), px + 6.0, y, pw - 12.0, 23.0, SOFT, false, 2); }
        }
        let mut listen = false;
        let by = 900.0;
        if let Some(m) = &my {
            let mh = (by + 92.0 - y - 6.0).min(236.0).max(120.0);
            ui.picture(m, px, by + 92.0 - mh, mh * 1.5, mh, CREAM);
            ui.text(t(l, "yourphoto"), px + mh * 1.5 + 22.0, by + 92.0 - mh + 30.0, 26.0, SOFT, true);
            let st = self.s.seen[sp].1;
            for i in 0..3 { ui.i_star(px + mh * 1.5 + 44.0 + i as f32 * 50.0, by + 92.0 - mh + 66.0, 46.0, if i < st { SUN } else { a(INK, 0.12) }); }
        }
        // right side: facts
        let x = px + pw + 44.0;
        let rw = x0 + tw - 40.0 - x;
        let mut y = 134.0;
        let sz = if ui.width(crate::lang::p(l, &s.name), 50.0, true) > rw { 40.0 } else { 50.0 };
        ui.text(crate::lang::p(l, &s.name), x, y, sz, INK, true);
        y += 42.0;
        let two = if l == 0 { s.sci.to_string() } else { format!("{}  ·  {}", s.name[0], s.sci) };
        ui.text(&two, x, y, if ui.width(&two, 28.0, false) > rw { 23.0 } else { 28.0 }, SOFT, false);
        y += 26.0;
        let fact = |y: f32, k_: &str, v: &str, max: usize| -> f32 {
            if v.is_empty() { return y; }
            ui.text(t(l, k_), x, y + 26.0, 25.0, TURQ_D, true);
            ui.para(v, x + 158.0, y + 26.0, rw - 158.0, 26.0, INK, false, max) - 26.0 + 9.0
        };
        y = fact(y, "looks", crate::lang::p(l, &s.look), 4);
        y = fact(y, "size", crate::lang::p(l, &s.size), 2);
        let lf = crate::hab::life(sp);
        let hn: Vec<&str> = lf.home.iter().map(|h| crate::lang::p(l, &crate::hab::info(*h).name)).collect();
        y = fact(y, "habitat", &hn.join(crate::lang::comma(l)), 2);
        y = fact(y, "home", crate::lang::p(l, &s.find), 3);
        y = fact(y, "eats", crate::lang::p(l, &lf.eats), 2);
        let pl = if s.month[self.g.place.kind].iter().any(|v| *v > 0.0) { self.g.place.kind } else { (0..crate::place::NP).find(|k_| s.month[*k_].iter().any(|v| *v > 0.0)).unwrap_or(0) };
        y = fact(y, "months", crate::lang::p(l, &s.when[pl]), 3);
        y = fact(y, "hours", crate::lang::p(l, &s.hourt), 2);
        let plc: Vec<&str> = (0..crate::place::NP).filter(|k_| s.month[*k_].iter().any(|v| *v > 0.0)).map(|k_| t(l, &format!("c{k_}"))).collect();
        y = fact(y, "places", &plc.join(crate::lang::comma(l)), 2);
        y = fact(y, "status", crate::lang::p(l, &s.iucn), 1);
        let kn = if crate::lang::p(l, &s.fact).is_empty() { crate::lang::p(l, &lf.know) } else { crate::lang::p(l, &s.fact) };
        if !kn.is_empty() && y < 850.0 { let _ = fact(y, "know", kn, ((880.0 - y) / 33.0) as usize); }
        // buttons
        let mut bx = x;
        if !s.call.is_empty() { let lw = 210.0; listen = ui.pill(bx, by, lw, 80.0, &format!("    {}", t(l, "listen")), Color::new(0.82, 0.93, 0.95, 1.0), 31.0); ui.icon(12, bx + 44.0, by + 40.0, 44.0); bx += lw + 16.0; }
        let mw = 200.0;
        let more = ui.pill(bx, by, mw, 80.0, t(l, "more"), Color::new(0.88, 0.94, 0.82, 1.0), 30.0);
        bx += mw + 16.0;
        let mut go = ui.pill(bx, by, x0 + tw - 40.0 - bx, 80.0, t(l, if after { "continue" } else { "back" }), SUN, 34.0) || (self.st > 0.3 && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)));
        if after && self.res.as_ref().map_or(false, |r| r.first) { let tx = t(l, "first"); let cw = ui.width(tx, 34.0, true) + 60.0; ui.card(px + 24.0, py + 24.0, cw, 62.0, 30.0, SUN); ui.text(tx, px + 54.0, py + 66.0, 34.0, INK, true); }
        if self.bot.is_some() { self.bot_t += get_frame_time().min(0.1); if self.bot_t > 5.0 { go = true; self.bot_t = 0.0; } }
        if listen { self.au.play(s.id, 0.8); }
        if more { open_link(s.link); }
        if go { self.au.play("click", 0.5); if after { self.res = None; self.go(if self.done.is_some() { Scr::Mission } else { Scr::Play }); } else { let b = self.back; self.go(b); } }
    }
    fn book(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = format!("{}   {} / {}", self.tr("book"), self.s.found(), SPECIES.len());
        self.top(&title, 1);
        if self.scr != Scr::Book { return; }
        let cols = 8;
        let (gw, gap) = (((w - 120.0) - 7.0 * 18.0) / 8.0, 18.0);
        let gh = 280.0;
        let mut open = None;
        for i in 0..SPECIES.len() {
            let (x, y) = (60.0 + (i % cols) as f32 * (gw + gap), 158.0 + (i / cols) as f32 * (gh + 18.0));
            let known = self.s.seen[i].0 > 0;
            let pic = self.mini(i);
            let ui = &self.ui;
            let o = ui.hit(x, y, gw, gh);
            let g = if o { 4.0 } else { 0.0 };
            ui.card(x - g, y - g, gw + 2.0 * g, gh + 2.0 * g, 30.0, if known { CREAM } else { Color::new(0.93, 0.94, 0.88, 1.0) });
            if let Some(p) = &pic { let bg = if known { CREAM } else { Color::new(0.93, 0.94, 0.88, 1.0) }; ui.picture(p, x + 10.0, y + 10.0, gw - 20.0, 136.0, bg); if !known { ui.rr(x + 10.0, y + 10.0, gw - 20.0, 136.0, 24.0, a(bg, 0.45)); } for s in 0..3 { ui.i_star(x + gw * 0.5 + (s as f32 - 1.0) * 38.0, y + 166.0, 34.0, if s < self.s.seen[i].1 { SUN } else { a(INK, 0.12) }); } }
            else { ui.i_feather(x + gw * 0.5, y + 86.0, 92.0, a(INK, 0.20)); ui.mid("?", x + gw * 0.5 + 34.0, y + 150.0, 44.0, a(INK, 0.35), true); }
            let n = crate::lang::p(l, &SPECIES[i].name);
            let half = n.char_indices().filter(|c| c.1 == ' ').min_by_key(|c| (c.0 as i32 - n.len() as i32 / 2).abs()).map_or(n.len(), |c| c.0);
            let long = ui.width(&n[..half], 24.0, true).max(ui.width(n[half..].trim(), 24.0, true));
            let fs = if ui.width(n, 24.0, true) < gw - 16.0 { 24.0 } else { (24.0 * (gw - 16.0) / long).min(24.0) };
            if ui.width(n, fs, true) < gw - 16.0 { ui.mid(n, x + gw * 0.5, y + 222.0, fs, if known { INK } else { SOFT }, true); } else {
                let k_ = n.char_indices().filter(|c| c.1 == ' ').min_by_key(|c| (c.0 as i32 - n.len() as i32 / 2).abs()).map_or(n.len(), |c| c.0);
                ui.mid(&n[..k_], x + gw * 0.5, y + 214.0, fs, if known { INK } else { SOFT }, true);
                ui.mid(n[k_..].trim(), x + gw * 0.5, y + 242.0, fs, if known { INK } else { SOFT }, true);
            }
            if o && ui.click && self.st > 0.15 { open = Some(i); }
        }
        if let Some(i) = open { self.au.play("click", 0.5); self.res = None; self.back = Scr::Book; self.go(Scr::Card(i, false)); }
    }
    fn shop(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = self.tr("shop");
        self.top(title, 2);
        if self.scr != Scr::Shop { return; }
        let ui = &self.ui;
        for (i, k_) in ["lenses", "binos"].iter().enumerate() { if ui.pill(60.0 + i as f32 * 290.0, 156.0, 270.0, 70.0, t(l, k_), if self.tab == i { SUN } else { CREAM }, 32.0) { self.tab = i; } }
        let nt = t(l, "coinnote");
        ui.text(nt, w - 60.0 - ui.width(nt, 25.0, false), 202.0, 25.0, SOFT, false);
        let n = if self.tab == 0 { LENSES.len() } else { BINOS.len() };
        let gw = (w - 120.0 - 40.0) / 3.0;
        let mut act = None;
        // the 100-400 mm of the shop is not better than the one that everybody has from the start
        for (at, i) in (0..n).filter(|i| self.tab != 0 || *i != 1 || self.s.lens_i == 1).enumerate() {
            let (x, y) = (60.0 + (at % 3) as f32 * (gw + 20.0), 252.0 + (at / 3) as f32 * 160.0);
            let (name, line, usd, own, used) = if self.tab == 0 { let q = &LENSES[i]; (q.name, if q.mm0 == q.mm1 { format!("{} mm · f/{}", q.mm1, q.f) } else { format!("{}-{} mm · f/{}", q.mm0, q.mm1, q.f) }, q.usd, self.s.lens[i], self.s.lens_i == i) }
                else { let q = &BINOS[i]; (q.name, format!("{}x · {} m", q.mag, (q.mag * 40.0).min(430.0)), q.usd, self.s.bino[i], self.s.bino_i == i) };
            let price = (usd / 10.0).ceil() as i32;
            ui.card(x, y, gw, 144.0, 30.0, if used { Color::new(0.88, 0.95, 0.80, 1.0) } else { CREAM });
            let u = 52.0 + if self.tab == 0 { LENSES[i].mm1 / 1200.0 * 34.0 } else { 12.0 };
            if self.tab == 0 { ui.i_lens(x + 58.0, y + 72.0, u); } else { for s in [-1.0f32, 1.0] { ui.rr(x + 58.0 + s * 21.0 - 16.0, y + 42.0, 32.0, 62.0, 12.0, Color::new(0.30, 0.36, 0.42, 1.0)); ui.dot(x + 58.0 + s * 21.0, y + 98.0, 14.0, TURQ); } ui.rr(x + 42.0, y + 58.0, 32.0, 12.0, 4.0, INK); }
            ui.para(name, x + 112.0, y + 42.0, gw - 130.0, 25.0, INK, true, 2);
            ui.text(&line, x + 112.0, y + 122.0, 23.0, SOFT, false);
            let (bx, by, bw) = (x + gw - 172.0, y + 86.0, 156.0);
            if used { ui.mid(t(l, "inuse"), bx + bw * 0.5, by + 32.0, 25.0, LEAF, true); }
            else if own { if ui.pill(bx, by, bw, 46.0, t(l, "use"), Color::new(0.82, 0.93, 0.95, 1.0), 25.0) { act = Some((i, 0)); } }
            else {
                let can = self.s.coins >= price;
                if ui.pill(bx, by, bw, 46.0, &format!("     {price}"), if can { SUN } else { Color::new(0.88, 0.89, 0.84, 1.0) }, 26.0) { act = Some((i, price)); }
                ui.i_coin(bx + 36.0, by + 23.0, 34.0);
            }
        }
        if let Some((i, price)) = act {
            if price > self.s.coins { self.toast = (self.tr("poor").to_string(), 2.5); self.au.play("wrong", 0.4); return; }
            self.s.coins -= price;
            if self.tab == 0 { self.s.lens[i] = true; self.s.lens_i = i; } else { self.s.bino[i] = true; self.s.bino_i = i; }
            self.gear();
            self.g.mm = self.g.zoom_range().1.min(self.g.mm.max(300.0));
            self.au.play(if price > 0 { "coin" } else { "click" }, 0.6);
            self.keep();
        }
    }
    fn places(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = self.tr("places");
        self.top(title, 3);
        if self.scr != Scr::Places { return; }
        let cols = if crate::place::NP <= 10 { 5 } else { 4 };
        let rows = crate::place::NP.div_ceil(cols);
        let (gw, gh) = ((w - 120.0 - 24.0 * (cols - 1) as f32) / cols as f32, (1040.0 - 158.0 - 18.0 * (rows - 1) as f32) / rows as f32);
        let skip = self.next_place();
        // the places of Vietnam first
        const ORDER: [usize; crate::place::NP] = [0, 9, 2, 1, 3, 4, 10, 5, 6, 7, 8];
        let kn = self.known();
        let mut act = None;
        for (q, i) in ORDER.into_iter().enumerate() {
            let left = crate::place::NP - q / cols * cols;
            let gw = if left < cols { (w - 120.0 - 24.0 * (left - 1) as f32) / left as f32 } else { gw };
            let (x, y) = (60.0 + (q % cols) as f32 * (gw + 24.0), 158.0 + (q / cols) as f32 * (gh + 18.0));
            let ui = &self.ui;
            let here = self.g.place.kind == i;
            ui.card(x, y, gw, gh, 36.0, if here { Color::new(0.93, 0.98, 0.86, 1.0) } else { CREAM });
            let small = gh < 320.0;
            let ph = gh - if small { 157.0 } else { 180.0 };
            if let Some(p) = self.thumbs.get(i) { ui.picture(p, x + 12.0, y + 12.0, gw - 24.0, ph, CREAM); }
            let (tx, tw) = (x + 22.0, gw - 44.0);
            let (top, low) = (y, y + gh - if small { 162.0 } else { 190.0 });
            let y = low;
            let name = t(l, &format!("p{i}"));
            let z = (33.0 * tw / ui.width(name, 33.0, true)).min(33.0);
            ui.text(name, tx, y + 48.0, z, INK, true);
            ui.i_pin(tx + 10.0, y + 70.0, 24.0);
            let c = t(l, &format!("c{i}"));
            ui.text(c, tx + 28.0, y + 79.0, (24.0 * (tw - 28.0) / ui.width(c, 24.0, false)).min(24.0), SOFT, false);
            let y = top;
            let all: Vec<usize> = (0..SPECIES.len()).filter(|s| SPECIES[*s].month[i].iter().any(|m| *m > 0.0)).collect();
            let f = all.iter().filter(|s| self.s.seen[**s].0 > 0).count();
            let n_ = format!("{f} / {} {}", all.len(), t(l, "species"));
            // on the picture, so it never meets the name of the land
            let nw = ui.width(&n_, 22.0, true) + 58.0;
            ui.rr(x + 22.0, y + 22.0, nw, 40.0, 19.0, a(CREAM, 0.94));
            ui.i_feather(x + 42.0, y + 42.0, 25.0, TURQ);
            ui.text(&n_, x + 62.0, y + 50.0, 22.0, INK, true);
            let (by, bh) = if small { (y + gh - 62.0, 50.0) } else { (y + gh - 72.0, 56.0) };
            if here { ui.text(t(l, "here"), tx, by + 38.0, 27.0, LEAF, true); }
            else if kn < NEED[i] && !self.s.open[i] {
                // first know enough kinds
                ui.rr(tx, by, tw, bh, 26.0, Color::new(0.88, 0.89, 0.84, 1.0));
                let tk = format!("{} {} / {}", self.two(["Names you know:", "Số loài đã biết:"]), kn, NEED[i]);
                let coin = if self.s.open[i] { String::new() } else { format!("   +          {}", TICKET[i]) };
                let all_ = format!("{tk}{coin}");
                let z = (24.0 * (tw - 24.0) / ui.width(&all_, 24.0, true)).min(24.0);
                let x1 = tx + (tw - ui.width(&all_, z, true)) * 0.5;
                ui.text(&all_, x1, by + 37.0, z, INK, true);
                if !coin.is_empty() { ui.i_coin(x1 + ui.width(&format!("{tk}   +   "), z, true) + 16.0, by + 29.0, 28.0); }
            }
            else if self.s.open[i] { if ui.pill(tx, by, tw, bh, t(l, "travel"), SUN, 27.0) { act = Some((i, 0)); } }
            else {
                let tk = format!("{}          {}", t(l, "ticket"), TICKET[i]);
                if ui.pill(tx, by, tw, bh, &tk, if self.s.coins >= TICKET[i] { SUN } else { Color::new(0.88, 0.89, 0.84, 1.0) }, 27.0) { act = Some((i, TICKET[i])); }
                let wd = ui.width(&tk, 27.0, true);
                ui.i_coin(tx + (tw - wd) * 0.5 + ui.width(t(l, "ticket"), 27.0, true) + 29.0, by + 29.0, 34.0);
            }
        }
        // free: the next place without the tasks that are left here
        if let Some(n) = skip {
            let p = MISSIONS[n].place.unwrap();
            let tx = if self.c.sure == Some(98) { self.two(["Leave the other tasks out? Press again", "Bỏ qua các nhiệm vụ còn lại? Bấm lần nữa"]).to_string() } else { format!("{}: {}", self.two(["Skip to the next place, free", "Bỏ qua, đến nơi tiếp theo, miễn phí"]), t(l, &format!("c{p}"))) };
            let bw = self.ui.width(&tx, 27.0, true) + 60.0;
            if self.ui.pill(w - 300.0 - bw, 52.0, bw, 66.0, &tx, Color::new(0.82, 0.93, 0.95, 1.0), 27.0) && self.st > 0.2 { self.au.play("click", 0.5); if self.c.sure == Some(98) { self.c.sure = None; self.skip_place(); self.load = Some(p); } else { self.c.sure = Some(98); } return; }
        }
        if let Some((i, price)) = act {
            if price > self.s.coins { self.toast = (self.tr("poor").to_string(), 2.5); self.au.play("wrong", 0.4); return; }
            self.s.coins -= price;
            self.s.open[i] = true;
            self.au.play("coin", 0.6);
            self.load = Some(i);
        }
    }
    fn settings(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = self.tr("settings");
        self.top(title, 4);
        if self.scr != Scr::Settings { return; }
        let x = w * 0.5 - 560.0;
        let ui = &self.ui;
        ui.card(x, 170.0, 1120.0, 820.0, 48.0, CREAM);
        let mut ch = false;
        let before = (self.s.music, self.s.sound);
        let s = &mut self.s;
        let row = |i: i32| 240.0 + i as f32 * 98.0;
        let lab = |i: i32, k_: &str| ui.text(t(l, k_), x + 60.0, row(i) + 11.0, 34.0, INK, true);
        lab(0, "music"); if let Some(v) = ui.slider(x + 480.0, row(0), 540.0, s.music) { s.music = v; ch = true; }
        lab(1, "sound"); if let Some(v) = ui.slider(x + 480.0, row(1), 540.0, s.sound) { s.sound = v; ch = true; }
        lab(2, "mouse"); if let Some(v) = ui.slider(x + 480.0, row(2), 540.0, ((s.mouse - 0.2) / 2.3).clamp(0.0, 1.0)) { s.mouse = 0.2 + v * 2.3; ch = true; }
        let mut pick = |i: i32, names: &[&str], v: usize| -> Option<usize> {
            let (x, all) = if names.len() > 3 { (x - 170.0, 730.0) } else { (x, 560.0) };
            let bw = all / names.len() as f32 - 10.0;
            let mut o = None;
            for (k_, n) in names.iter().enumerate() { if ui.pill(x + 470.0 + k_ as f32 * (bw + 10.0), row(i) - 32.0, bw, 64.0, n, if k_ == v { SUN } else { Color::new(0.92, 0.94, 0.88, 1.0) }, if names.len() > 3 { 25.0 } else { 29.0 }) { o = Some(k_); } }
            o
        };
        lab(3, "quality");
        let mut q = false;
        if let Some(v) = pick(3, &[t(l, "auto"), t(l, "high"), t(l, "low")], s.quality) { s.quality = v; q = true; ch = true; }
        lab(4, "help"); if let Some(v) = pick(4, &[t(l, "on"), t(l, "off")], !s.help as usize) { s.help = v == 0; ch = true; }
        lab(5, "full"); if let Some(v) = pick(5, &[t(l, "on"), t(l, "off")], !s.full as usize) { s.full = v == 0; crate::plat::full(s.full); ch = true; }
        lab(6, "language"); if let Some(v) = pick(6, &LANGS, s.lang) { s.lang = v; ch = true; }
        let person = ui.pill(x + 60.0, row(7) - 48.0, 490.0, 68.0, t(l, "person2"), Color::new(0.82, 0.93, 0.95, 1.0), 31.0);
        let intro = ui.pill(x + 570.0, row(7) - 48.0, 490.0, 68.0, t(l, "intro"), Color::new(0.82, 0.93, 0.95, 1.0), 31.0);
        ui.mid(&format!("{}: {}", t(l, "flute"), "Anand Murdeshwar, Ronu Majumdar, ChildOfHH"), x + 560.0, row(7) + 60.0, 25.0, SOFT, false);
        // moving a slider switches that sound on again
        if self.ui.down && self.s.music != before.0 { self.s.mute[0] = false; }
        if self.ui.down && self.s.sound != before.1 { self.s.mute[1] = false; }
        let clicked = ui.click;
        self.volume();
        if q { self.quality(); }
        if ch && clicked { self.au.play("click", 0.5); }
        if ch { self.keep(); }
        if intro { self.go(Scr::Intro(0)); return; }
        if person { let f = self.from; self.go(Scr::Name); self.from = f; while get_char_pressed().is_some() {} self.played = true; }
    }
    /// the bird on the mossy branch behind the first screen
    fn stage(&mut self) -> (Cam, Vec<crate::render::Item>, Mat4) {
        let k_ = self.g.place.kind;
        let z = 44.0;
        let (x, z) = match k_ { 0 => { let p = crate::land::trail("beach").p[24]; let q = p - crate::land::seaward(p.x, p.z) * 1.5; (q.x, q.z) } 1 => (24.0, z), 2 => (crate::place::path_x(z) - 0.8, z), _ => (crate::wild::tx(k_, z) - 0.8, z) };
        let bp = vec3(x, crate::place::height(k_, x, z) + 2.9, z);
        let who = ["wtk", "btbe", "rtrogon", "iroller", "lroller", "quetzal", "puffin", "woodpecker", "paradise", "wtk", "lroller"][k_];
        let sp = SPECIES.iter().position(|s| s.id == who).unwrap();
        let turn = Mat4::from_rotation_y(-1.25);
        let off = turn.transform_vector3(vec3(3.1, 0.22, 1.25));
        let cam = bp + off;
        let side = vec3(off.z, 0.0, -off.x).normalize();
        let aim = bp + vec3(0.0, 0.085, 0.0) - side * 0.24 - Vec3::Y * if who == "wtk" { 0.07 } else { 0.10 };
        let mut items = vec![];
        let t = self.t;
        let hd = -0.15 + 0.35 * ((t * 0.45).sin() * 3.0).clamp(-1.0, 1.0) * ((t * 0.23).sin() * 2.0).clamp(0.0, 1.0);
        let yaw = -1.25 - 1.1;
        self.v.bird(&mut items, sp, true, bp, yaw, hd, 0.0, None);
        (Cam { pos: cam, dir: (aim - cam).normalize(), fov: 12f32.to_radians(), focus: off.length(), blur: 30.0 }, items, Mat4::from_translation(bp) * turn * Mat4::from_rotation_y(-0.5))
    }

    async fn frame(&mut self, dt: f32) {
        self.t += dt;
        self.st += dt;
        self.v.month = self.g.month;
        self.ui.begin();
        if self.st < 0.3 { self.ui.auto = true; }
        // every page also works with the arrow keys and Enter; the album turns its pages with left and right
        if !matches!(self.scr, Scr::Play | Scr::Name | Scr::Report) && self.st > 0.2 { self.ui.choose(!matches!(self.scr, Scr::Book | Scr::Card2 | Scr::Map)); }
        self.ui.lang = self.s.lang;
        self.budget = if std::env::var("SHOTS").is_ok() { 99 } else { 2 };
        self.flash = (self.flash - dt * 4.0).max(0.0);
        self.toast.1 -= dt;
        self.secret();
        if self.scr == Scr::Play { self.keys_t -= dt; }
        // full screen on and off: F11, or Alt and Enter
        if !crate::plat::WEB && (is_key_pressed(KeyCode::F11) || (is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt)) && is_key_pressed(KeyCode::Enter)) { self.s.full = !self.s.full; crate::plat::full(self.s.full); self.keep(); }
        // Esc always opens the menu, with the mouse; "Continue" goes back to this page
        if is_key_pressed(KeyCode::Escape) && self.st > 0.2 && matches!(self.scr, Scr::Quiz | Scr::Brief | Scr::Mission | Scr::Welcome | Scr::Intro(_) | Scr::School | Scr::Ears) {
            if self.played { self.c.resume = Some(self.scr); self.go(Scr::Pause); self.from = Scr::Pause; } else { self.go(Scr::Title); }
            self.au.play("click", 0.5);
        }
        let mut shot = None;
        if self.scr == Scr::Play {
            self.c.resume = None;
            shot = self.update(dt);
            let f = |a: &App, n: u8| a.f_new.contains(&n);
            // the browser gave the mouse back (Esc or another window): make a break
            let lost = crate::plat::WEB && !crate::plat::touch() && self.was_locked && !crate::plat::locked();
            self.was_locked = self.grabbed && crate::plat::locked();
            if (is_key_pressed(KeyCode::Escape) || f(self, 23) || lost) && self.st > 0.2 { self.go(Scr::Pause); self.from = Scr::Pause; self.keep(); }
            if self.scr == Scr::Play && self.st > 0.2 && (is_key_pressed(KeyCode::M) || f(self, 21)) { self.saw_map = true; self.go(Scr::Map); self.from = Scr::Play; }
            if self.scr == Scr::Play && self.s.walk >= DONE && (is_key_pressed(KeyCode::J) || f(self, 22)) { self.go(Scr::Missions); self.from = Scr::Play; }
            if self.s.walk >= DONE { self.hints(dt); }
            if self.scr == Scr::Play && is_key_pressed(KeyCode::Tab) { self.from = Scr::Pause; self.go(Scr::Book); self.from = Scr::Pause; }
        }
        if self.scr != Scr::Play { self.au.engine(0.0); }
        if self.scr == Scr::Quiz { self.talk_step(dt); }
        self.f_new.clear();
        if self.scr != Scr::Name { self.asked = false; }
        if self.scr != Scr::Play { self.f_walk = None; self.f_turn = None; self.f_hold = None; self.was_locked = false; }
        let grab = self.scr == Scr::Play && self.bot.is_none() && !crate::plat::touch();
        // a browser gives the mouse only after a click
        if crate::plat::WEB && grab && self.grabbed && !crate::plat::locked() && is_mouse_button_pressed(MouseButton::Left) { set_cursor_grab(true); }
        if grab != self.grabbed { self.grabbed = grab; set_cursor_grab(grab); show_mouse(!grab); self.last_m = Vec2::from(mouse_position()); self.arrow = (0.0, 0); }
        // the hidden arrow was pushed to the edge of the screen while you looked around: bring it to the middle, and look that it is there
        if !crate::plat::WEB && self.bot.is_none() { self.arrow.0 -= dt; if self.arrow.0 < 0.0 { let n = self.arrow.1; self.own_arrow = n > 0 && !crate::plat::pointer(!grab, n == 1 && self.played); self.arrow = (if n < 2 { 0.05 } else { 0.5 }, (n + 1).min(9)); } }
        if !matches!(self.scr, Scr::Name | Scr::Report) { for (i, k) in [KeyCode::N, KeyCode::K].into_iter().enumerate() { if is_key_pressed(k) { self.mute(i); } } }
        // the world
        let kind = self.g.place.kind;
        let stage = matches!(self.scr, Scr::Title | Scr::Lang | Scr::Name | Scr::Intro(_) | Scr::Welcome) || (!self.played && self.scr != Scr::Look && self.scr != Scr::Play);
        let hour = if stage { self.g.hour.clamp(6.6, 16.8) } else { self.g.hour };
        self.v.expo = 1.0;
        if stage {
            let (c, it, br) = self.stage();
            self.v.draw(kind, if self.g.is_night() { 7.0 } else { hour }, self.t, &c, it, true, Some(br));
        } else if self.scr == Scr::Look {
            let (p, _) = self.g.place.start;
            let p = vec3(p.x, self.g.floor(p.x, p.z), p.z);
            let yaw = self.g.body_yaw;
            let f = Outing::dir(yaw, 0.0);
            let r = vec3(-f.z, 0.0, f.x);
            let pos = p + f * 3.6 + Vec3::Y * 1.15;
            let aim = p + Vec3::Y * 0.78 + r * 0.95;
            let mut it = vec![];
            self.v.hero(&mut it, 0, p, yaw + 0.25 + (self.t * 0.6).sin() * 0.5, 0.0, 0.0, 0.0, 0.0, false, self.t);
            self.v.draw(kind, 7.2, self.t, &Cam { pos, dir: (aim - pos).normalize(), fov: 34f32.to_radians(), focus: 3.6, blur: 9.0 }, it, true, None);
        } else {
            let mut c = self.cam();
            if let Some(Shot { bird: Some(b), sp, .. }) = &shot { c = self.close_up(c, *sp, *b); }
            self.v.expo = if self.g.view == crate::outing::View::Camera { 2f32.powf(self.g.over() * 0.55).clamp(0.16, 3.0) } else { 1.0 };
            let mut it = vec![];
            self.v.birds(&self.g, &c, &mut it);
            if self.g.view == crate::outing::View::Walk && self.g.drive.is_none() { let g = &self.g; self.v.hero(&mut it, 0, g.pos, g.body_yaw, g.walk, g.speed, g.crouch, g.flat, g.bike, self.t); }
            { let f = &self.c.friend; if f.on && self.g.view == crate::outing::View::Walk { self.v.hero(&mut it, guide::ANNI, f.pos, f.yaw, f.walk, f.speed, f.low, 0.0, false, self.t + 1.0); } }
            let busy = self.busy();
            self.v.stuff(&mut it, &self.g, busy);
            self.v.draw(kind, self.g.hour, self.t, &c, it, true, None);
            if let Some(s) = shot {
                let (im, p) = self.grab();
                self.card_add(&im, p.clone(), s.bird.map(|_| s.sp), if s.bird.is_some() { s.stars } else { 0 });
                if s.bird.is_some() { if self.s.seen[s.sp].0 == 0 || s.stars >= self.s.seen[s.sp].1 { self.mine_keep(s.sp, &im, &p); } self.result(s, p); }
                else { let k_ = if s.open < 0.0 { "hidden" } else { "nobird" }; let m = self.tr(k_); self.say(m); }
            }
            if self.scr == Scr::Play && !self.clean {
                self.hud(&c);
                let (w, aspect) = (self.ui.w(), screen_width() / screen_height());
                let vp = Mat4::perspective_rh_gl(c.fov, aspect, 0.1, 500.0) * Mat4::look_at_rh(c.pos, c.pos + c.dir, Vec3::Y);
                let on = move |p: Vec3| -> Option<(f32, f32)> { let q = vp * p.extend(1.0); if q.w < 0.1 { return None; } Some(((q.x / q.w * 0.5 + 0.5) * w, (0.5 - q.y / q.w * 0.5) * 1080.0)) };
                self.hud_camera(&on);
                self.hud_more();
                self.class_hud(&on);
                if crate::plat::touch() { self.hud_fingers(); }
            }
        }
        match self.scr {
            Scr::Title if self.clean => {}
            Scr::Title | Scr::Pause => self.title(),
            Scr::Lang => self.choose_lang(),
            Scr::Name => self.name(),
            Scr::Look => self.look(),
            Scr::Quiz => self.quiz(),
            Scr::Card(i, a_) => self.card(i, a_),
            Scr::Book => self.book(),
            Scr::Shop => self.shop(),
            Scr::Places => self.places(),
            Scr::Settings => self.settings(),
            Scr::Intro(i) => self.intro(i),
            Scr::Brief => self.brief(),
            Scr::Map => self.big_map(),
            Scr::Missions => self.missions(),
            Scr::Mission => self.mission_card(),
            Scr::School => self.school(),
            Scr::Welcome => self.welcome(),
            Scr::Ears => self.wall(),
            Scr::Lift => self.lift(),
            Scr::Visit => self.visit_again(),
            Scr::People => self.people(),
            Scr::Boats => self.boats(),
            Scr::Card2 => self.memory_card(),
            Scr::Note => self.notebook(),
            Scr::About => self.about(),
            Scr::Remember => self.remember(),
            Scr::Summary => self.summary(),
            Scr::Report => self.report(),
            Scr::Play => {}
        }
        if self.scr != Scr::Play && self.toast.1 > 0.0 && matches!(self.scr, Scr::Shop | Scr::Places) { let w = self.ui.w(); let tw = self.ui.width(&self.toast.0, 34.0, true) + 80.0; self.ui.card(w * 0.5 - tw * 0.5, 960.0, tw, 76.0, 36.0, SUN); self.ui.mid(&self.toast.0, w * 0.5, 1010.0, 34.0, INK, true); }
        if self.own_arrow && self.scr != Scr::Play && self.ui.sel.is_none() { let (ui, (x, y)) = (&self.ui, self.ui.m); ui.tri([(x - 3.0, y - 6.0), (x - 3.0, y + 46.0), (x + 36.0, y + 32.0)], INK); ui.tri([(x + 1.0, y + 2.0), (x + 1.0, y + 38.0), (x + 27.0, y + 28.0)], CREAM); }
        self.report_key();
        let play = matches!(self.scr, Scr::Play | Scr::Quiz | Scr::Card(..));
        let nat = if self.g.is_night() && !matches!(kind, 1 | 6 | 7) { "nature3".to_string() } else { format!("nature{}", crate::audio::bed(kind)) };
        let quiet = self.g.view != crate::outing::View::Walk || self.au.live.len() > 0;
        self.au.mood(kind, if self.scr == Scr::Title { None } else { Some(&nat) }, play && quiet, dt);
        self.au.tick(dt);
        // the shortest way to the goal, looked up again every second
        self.gps.1 -= dt;
        if self.gps.1 < 0.0 {
            self.gps.1 = 1.0;
            self.gps.0 = match self.target() { Some(q) if self.g.place.kind == 0 && self.scr == Scr::Play || self.scr == Scr::Map => if self.g.pos.distance(q) > 14.0 { self.g.place.route(self.g.pos, q, self.g.drive.is_some()) } else { vec![] }, _ => vec![] };
            if self.g.place.kind != 0 { self.gps.0.clear(); }
            if let Some(p) = &self.g.pilot { self.gps.0 = p.path.clone(); }
        }
        if let Some(k_) = self.load.take() { self.travel(k_).await; }
    }
    async fn travel(&mut self, k_: usize) {
        self.c.paid = false;
        Self::wait(&self.ui, self.s.lang).await;
        self.map = crate::map::paint(k_);
        let mut p = Place::build(k_);
        self.v.load(&mut p);
        self.au.place(k_).await;
        let hour = if self.g.is_night() { 6.2 } else { self.g.hour };
        let seed = self.g.rng.u();
        // some birds are only there in one season: travel when they are there
        let many = |m: usize| SPECIES.iter().filter(|s| s.month[k_][m % 12] > 0.0).count();
        let best = (0..12).map(many).max().unwrap();
        let mut month = self.g.month;
        // the land at Kushiro is drawn in winter
        if k_ == 7 && !matches!(month, 0 | 1 | 2 | 11) { month = 0; self.toast = (format!("{} {}", self.tr("season"), t(self.s.lang, "m1")), 6.0); }
        else if many(month) * 3 < best * 2 { month = (0..12).map(|d| (self.g.month + d) % 12).find(|m| many(*m) == best).unwrap(); self.toast = (format!("{} {}", self.tr("season"), t(self.s.lang, &format!("m{}", month + 1))), 6.0); }
        self.hush();
        self.c.resume = None;
        self.c.tour = None;
        self.c.rent = false;
        self.c.friend.on = false;
        self.g = Outing::new(p, seed, hour, month);
        self.g.dial = self.s.dial;
        self.gear();
        self.props();
        self.zone = (Hab::Sky, 0.0, 0.0);
        self.stance = 0;
        self.call = None;
        self.keep();
        self.au.change(k_);
        self.played = true;
        if self.c.to_hall { self.enter_hall(); return; }
        self.go(Scr::Brief);
    }
    fn tune(&mut self, real: f32) {
        // automatic quality: if the pictures come too slowly, draw them a little smaller
        if self.s.quality != 0 || self.scr != Scr::Play { return; }
        // count slow pictures; one short stop alone changes nothing
        if real > 0.0205 { self.slow.0 += 1.0; }
        self.slow.1 += 1;
        if self.slow.1 < 120 { return; }
        let part = self.slow.0 / self.slow.1 as f32;
        self.slow = (0.0, 0);
        if part > 0.40 && self.v.gfx.scale > if crate::plat::WEB { 0.51 } else { 0.76 } { self.v.gfx.scale -= 0.25; self.good = -self.patience; self.patience = (self.patience * 2).min(60); }
        else if part < 0.05 { self.good += 1; if self.good >= 3 && self.v.gfx.scale < 1.49 { self.v.gfx.scale += 0.25; self.good = 0; } }
        else { self.good = self.good.min(0); }
    }
}
const TURQ_D: Color = Color::new(0.05, 0.50, 0.62, 1.0);

fn open_link(u: &str) {
    if !u.starts_with("https://") { return; }
    crate::plat::open(u);
}

/// ESC=1: outside, then the menu; another program looks at the mouse meanwhile
async fn esc_test(a: &mut App) {
    a.s.met = true; a.s.walk = DONE;
    a.go(Scr::Play);
    for (s, name) in [(Scr::Play, "outside"), (Scr::Pause, "menu"), (Scr::Play, "outside again"), (Scr::Pause, "menu again")] {
        a.go(s);
        println!("{name}");
        let mut t = 0.0;
        while t < 2.0 { let r = get_frame_time().min(0.1); t += r; a.st = a.st.min(0.15); a.scr = s; a.frame(r).await; next_frame().await; }
    }
    println!("window {}x{}", screen_width(), screen_height());
}

pub async fn run() {
    crate::plat::look();
    report::watch_breaks();
    crate::person::recall();
    let mut a = App::new().await;
    crate::plat::ready();
    let shots = std::env::var("SHOTS").ok();
    let film = std::env::var("FILM").ok();
    if std::env::var("ESC").is_ok() { esc_test(&mut a).await; return; }
    if std::env::var("REPORT").is_ok() { report::report_test(&mut a).await; return; }
    if std::env::var("WHO").is_ok() { who_test(&mut a).await; return; }
    if std::env::var("SEAT").is_ok() { lesson::seat_test(&mut a).await; return; }
    if std::env::var("OLD").is_ok() { lesson::old_test(&mut a).await; return; }
    if std::env::var("RIDES").is_ok() { lesson::rides_test(&mut a).await; return; }
    if std::env::var("GUIDE").is_ok() { lesson::guide_test(&mut a).await; return; }
    if std::env::var("HUMAN").is_ok() { lesson::human_test(&mut a).await; return; }
    if std::env::var("STORY").is_ok() { story_test(&mut a).await; return; }
    let speed = std::env::args().any(|x| x == "--speed-test");
    if let Some(s) = shots { test_pictures(&mut a, &s).await; return; }
    if let Some(d) = film { make_film(&mut a, &d).await; return; }
    if speed { speed_test(&mut a).await; return; }
    if std::env::args().any(|x| x == "--quick") { quick_test(&mut a).await; return; }
    // for tests in a browser: the computer plays when the page has a note "bot"
    if crate::plat::WEB && crate::plat::read("bot").is_some() { a.bot = Some(Bot::new(3)); a.go(Scr::Play); }
    // for tests: begin on a scooter
    // for tests with real keys: stand at the steps of Hoi An (boat) or beside the jeep
    if let Ok(w) = std::env::var("STAND") { let k = if w == "boat" { 9 } else { 0 }; a.s = Save { name: "Mai".into(), tips: 255 | 1 << 20, walk: DONE, met: true, mis: 12, coins: 300, hint: HINTS, ..Save::new() }; a.travel(k).await; a.g.hour = 8.0; a.g.pos = if k == 9 { crate::hoian::port() } else { let c = a.g.cars.iter().find(|c| c.kind == 1).unwrap(); c.pos + vec3(2.0, 0.0, 0.0) }; a.played = true; a.go(Scr::Play); }
    if std::env::var("DRIVE").is_ok() { a.g.drive = Some(0); a.g.pos = a.g.cars[0].pos; }
    let mut n = 0.0;
    let mut lang_kept = a.s.lang;
    loop {
        let real = get_frame_time();
        let dt = real.min(0.05);
        crate::plat::look();
        a.frame(dt).await;
        a.tune(real);
        // another person: everything is read again from that person's files
        if a.c.swap { a.au.quiet_all(); a = App::new().await; if a.scr == Scr::Lang { a.s.lang = lang_kept; } show_mouse(true); set_cursor_grab(false); n = 0.0; }
        lang_kept = a.s.lang;
        n += real;
        if n > 20.0 { n = 0.0; if a.scr == Scr::Play { a.keep(); } }
        next_frame().await;
    }
}

/// the computer plays in the real window and writes down the speed: speed.txt next to the save file
async fn speed_test(a: &mut App) {
    let mut out = String::new();
    let start = Save { lang: a.s.lang, ..Save::new() };
    a.s = start;
    for k_ in 0..crate::place::NP {
        if k_ > 0 { a.travel(k_).await; }
        a.go(Scr::Play);
        a.bot = Some(Bot::new(3));
        let mut v: Vec<f32> = vec![];
        let mut tm = 0.0;
        for _ in 0..30 { a.frame(0.016).await; next_frame().await; }
        while tm < 40.0 {
            let r = get_frame_time();
            tm += r;
            if a.scr == Scr::Play { v.push(r); }
            a.frame(r.min(0.05)).await;
            a.tune(r);
            next_frame().await;
        }
        v.sort_by(|x, y| x.total_cmp(y));
        let avg = v.iter().sum::<f32>() / v.len() as f32;
        let b = a.bot.as_ref().unwrap();
        out += &format!("place {k_}: middle {:.1} ms, {:.1} pictures a second, slowest 1%: {:.1} ms, drawing size x{:.2}, window {}x{}, photos {} hits {}\r\n", v[v.len() / 2] * 1000.0, 1.0 / avg, v[(v.len() as f32 * 0.99) as usize] * 1000.0, a.v.gfx.scale, screen_width(), screen_height(), b.rep.photos, b.rep.hits);
    }
    out += &format!("flute: {}\r\n", a.au.flute());
    let gl = unsafe { get_internal_gl().quad_context.info() };
    out += &format!("graphics: {}\r\n", gl.gl_version_string);
    let p = std::env::current_exe().ok().and_then(|p| p.parent().map(|q| q.join("speed.txt"))).unwrap_or("speed.txt".into());
    let _ = std::fs::write(p, out);
}

/// 20 seconds in the hall with Anni and 20 seconds outside, in a real window: how fast are the pictures?
async fn quick_test(a: &mut App) {
    a.s = Save { lang: a.s.lang, tips: 255, name: "Test".into(), ..Save::new() };
    for part in 0..2 {
        if part == 0 { a.enter_hall(); a.c.robot = true; } else { a.hush(); a.c.robot = false; a.s.walk = DONE; a.bot = Some(Bot::new(3)); a.go(Scr::Play); }
        let (mut v, mut tm) = (vec![], 0.0);
        for _ in 0..30 { a.frame(0.016).await; next_frame().await; }
        while tm < 20.0 { let r = get_frame_time(); tm += r; v.push(r); if a.scr != Scr::Play && part == 0 { a.go(Scr::Play); } a.frame(r.min(0.05)).await; a.tune(r); next_frame().await; }
        v.sort_by(|x: &f32, y| x.total_cmp(y));
        println!("{}: {:.1} pictures a second, slowest 1% {:.1} ms, drawing size x{:.2}, window {}x{}", ["hall with Anni", "outside"][part], v.len() as f32 / tm, v[v.len() * 99 / 100] * 1000.0, a.v.gfx.scale, screen_width(), screen_height());
    }
    println!("voices inside: {}", a.au.voices());
    println!("graphics: {}", unsafe { get_internal_gl().quad_context.info() }.gl_version_string);
}

/// plays all missions with the real rules: goes to the things, presses E, takes photos, answers the questions
async fn story_test(a: &mut App) {
    a.s = Save { lang: 0, name: "Mai".into(), tips: 255, hint: HINTS, walk: DONE, ..Save::new() };
    a.played = true;
    a.scr = Scr::Play;
    a.props();
    let mut last = 999;
    let mut steps = 0;
    while a.s.mis < MISSIONS.len() && steps < 4000 {
        steps += 1;
        let m = &MISSIONS[a.s.mis];
        if a.s.mis != last { last = a.s.mis; println!("mission {:2} {:32} coins {}", a.s.mis + 1, m.name[0], a.s.coins); }
        if let Some(p) = m.place { if p != a.g.place.kind { if !a.s.open[p] { println!("  PLACE CLOSED"); a.s.open[p] = true; } a.travel(p).await; a.scr = Scr::Play; } }
        if matches!(m.what, Goal::Flight(_)) && a.g.place.kind != 0 { a.travel(0).await; a.scr = Scr::Play; }
        let mut use_ = |a: &mut App, p: Vec3| { a.g.pos = vec3(p.x + 0.8, p.y, p.z); let ev = a.g.update(0.03, &Input { enter: true, ..Default::default() }); for e in ev { match e { Ev::Trash | Ev::Snare => { a.s.mcnt += 1; a.count_done(); } Ev::School => a.enter_school(), Ev::Ride => { a.g.drive = None; } _ => {} } } };
        match m.what {
            Goal::Trash(_) if a.g.place.kind == crate::hoian::K => { a.g.drive = a.g.cars.iter().position(|c| c.kind == 2); a.g.speed = 0.0; let p = a.g.trash[0]; use_(a, p); a.g.drive = None; }
            Goal::Trash(_) => { let p = a.g.trash[0]; use_(a, p); }
            Goal::Snare(_) => { let p = a.g.snares[0]; use_(a, p); }
            Goal::School(2) if a.s.found() < 15 => { for i in 0..SPECIES.len() { if a.s.found() < 15 { a.s.seen[i].0 = a.s.seen[i].0.max(1); } } }
            Goal::Clock => { a.clock_used(1); a.clock_used(2); }
            Goal::School(q) => {
                if q == LESSON_TIDE { a.enter_school(); } else { use_(a, Outing::door()); }
                if a.scr != Scr::School { println!("  NO SCHOOL"); break; }
                a.bot = Some(Bot::new(1));
                for _ in 0..200 { if a.scr != Scr::School { break; } a.st = 6.0; a.frame(0.05).await; next_frame().await; }
                a.bot = None;
            }
            Goal::Spot(_) => { a.s.mcnt += 1; a.count_done(); }
            Goal::Boat => { a.finished(); }
            _ => {
                if matches!(m.what, Goal::Afloat(_)) { a.g.drive = a.g.cars.iter().position(|c| c.kind == 2); }
                // one honest photo of a bird that is really there
                a.g.dial = Dial { manual: matches!(m.what, Goal::Manual(_) | Goal::Flight(_)), sh: 5, ap: 3, iso: 2 };
                a.g.hour = if matches!(m.what, Goal::One(l) if l[0] == "loris") { 21.0 } else if matches!(m.what, Goal::Flight(_)) { 10.0 } else if matches!(m.what, Goal::In(h, _) if h.contains(&Hab::Sand)) { 8.0 } else { 6.6 };
                a.g.month = if a.g.place.kind == 6 { 4 } else { 0 };
                a.g.fill();
                let l: Vec<usize> = (0..a.g.birds.len()).filter(|i| { let b = &a.g.birds[*i]; let h = a.g.place.perches[b.perch].hab; match m.what { Goal::In(q, _) => q.contains(&h) && !a.s.mgot.contains(&b.sp), Goal::One(q) => q.contains(&SPECIES[b.sp].id), Goal::Flight(_) => SPECIES[b.sp].per[0] == "soar", Goal::Book(_) => a.s.seen[b.sp].0 == 0, _ => !a.s.mgot.contains(&b.sp) } }).collect();
                if l.is_empty() { if let Goal::Book(_) = m.what { for s in &mut a.s.seen { s.0 = s.0.max(1); } a.mission_photo(0, 3); if a.done.is_some() { a.done = None; continue; } let k = (a.g.place.kind + 1) % crate::place::NP; if steps % 6 == 0 { a.s.open = [true; crate::place::NP]; a.travel(k).await; a.scr = Scr::Play; } a.g.hour = [6.6, 21.0, 11.0][steps % 3]; a.g.month = steps % 12; a.g.fill(); if let Some(b) = a.g.birds.iter().position(|b| a.s.seen[b.sp].0 == 0) { let sp = a.g.birds[b].sp; a.s.seen[sp].0 = 1; } if a.s.found() >= 24 { a.mission_photo(0, 3); } } continue; }
                let i = l[0];
                let sp = a.g.birds[i].sp;
                let fly = !matches!(a.g.birds[i].state, State::Sit);
                a.g.pos = a.g.birds[i].pos;
                if matches!(m.what, Goal::Low) { a.g.flat = 1.0; }
                let manual = a.g.dial.manual;
                let shot = Shot { bird: Some(i), sp, size: 0.4, sharp: 0.9, open: 1.0, ok: [true; 4], stars: 3, dist: 9.0, fly, over: 0.0, manual };
                a.result(shot, Texture2D::from_rgba8(1, 1, &[0, 0, 0, 255]));
                let r = a.res.as_ref().unwrap().names.iter().position(|n| *n == 0).unwrap();
                a.answer(r);
                a.hush();
                a.g.drive = None;
                a.g.flat = 0.0;
                a.scr = Scr::Play;
            }
        }
        if a.done.is_some() { a.scr = Scr::Mission; a.frame(0.02).await; next_frame().await; a.done = None; a.scr = Scr::Play; }
    }
    println!("missions finished: {} of {}, coins {}, found {}", a.s.mis, MISSIONS.len(), a.s.coins, a.s.found());
    // saving and loading keep everything
    a.keep();
    let s = Save::load().unwrap();
    println!("saved: mission {} camera lesson {} found {} coins {}", s.mis, s.cam, s.found(), s.coins);
}

/// SHOTS="name:setup;..." for checking pictures
async fn test_pictures(a: &mut App, list: &str) {
    let out = std::env::var("OUT").unwrap_or("out".into());
    for item in list.split(';') {
        let p: Vec<&str> = item.split(',').collect();
        let get = |k_: &str| p.iter().find_map(|x| x.strip_prefix(k_).and_then(|x| x.strip_prefix('=')));
        if let Some(v) = get("lang") { a.s.lang = v.parse().unwrap(); }
        if let Some(v) = get("place") { let k_: usize = v.parse().unwrap(); if a.g.place.kind != k_ { a.travel(k_).await; } }
        if let Some(v) = get("month") { a.g.month = v.parse::<usize>().unwrap() - 1; }
        if let Some(v) = get("hour") { a.g.hour = v.parse().unwrap(); }
        a.g.rng.0 = 12345;
        a.g.fill();
        a.s.tips = 255;
        a.toast.1 = 0.0;
        if get("found").is_some() { for i in 0..SPECIES.len() { if i % 3 != 2 { a.s.seen[i] = (2, (i % 3) as u8 + 1); } } a.s.coins = 187; a.s.open = std::array::from_fn(|i| i < 5); }
        if let Some(v) = get("z") { let z: f32 = v.parse().unwrap(); let q = *a.g.place.path.iter().min_by(|x, y| (x.z - z).abs().total_cmp(&(y.z - z).abs())).unwrap(); let q = if let Some(x) = get("x") { vec3(x.parse().unwrap(), 0.0, z) } else { q }; a.g.pos = vec3(q.x, a.g.floor(q.x, q.z), q.z); }
        if let Some(v) = get("yaw") { a.g.yaw = v.parse::<f32>().unwrap().to_radians(); a.g.body_yaw = a.g.yaw; }
        if let Some(v) = get("pitch") { a.g.pitch = v.parse::<f32>().unwrap().to_radians(); }
        a.g.bike = get("bike").is_some();
        a.g.crouch = if get("crouch").is_some() { 1.0 } else { 0.0 };
        a.view = crate::outing::View::Walk;
        a.g.view = a.view;
        let sp_of = |s: &str| SPECIES.iter().position(|x| x.id == s).unwrap();
        // look at one bird through the camera
        if let Some(v) = get("bird") {
            let sp = sp_of(v);
            a.g.birds.retain(|b| b.sp != sp);
            let me = a.g.pos;
            if let Some(q) = a.g.free_perch(sp, 0.0, 999.0, me) {
                let pos = a.g.place.perches[q].pos;
                let open = a.g.place.perches[q].open;
                a.g.birds.clear();
                a.g.fill();
                let mut b = a.g.birds.remove(0);
                a.g.birds.retain(|o| o.pos.distance(pos) > 2.0);
                b.sp = sp; b.perch = q; b.pos = a.g.seat(sp, q); b.state = State::Sit; b.yaw = Outing::yaw_to(open) + 0.8; b.head = -0.2; b.alarm = 0.0;
                a.g.birds.insert(0, b);
                a.g.settle(0);
                if sp_of("eagle") == sp { a.g.birds[0].state = State::Soar { a: 1.0 }; a.g.birds[0].yaw = 2.2; }
                let want = (SPECIES[sp].cm / 100.0 / (0.34 * 0.08)).clamp(3.0, 24.0);
                let from = a.g.place.path.iter().copied().chain(crate::land::ways(a.g.place.kind).iter().filter(|_| a.g.place.kind > 2).flat_map(|w| w.p.iter().copied())).filter(|e| a.g.place.clear(*e + Vec3::Y * 1.0, pos + Vec3::Y * 0.1)).min_by(|x, y| (x.distance(pos) - want).abs().total_cmp(&(y.distance(pos) - want).abs())).unwrap_or(pos + open * 6.0);
                a.g.pos = vec3(from.x, a.g.floor(from.x, from.z), from.z);
                a.g.crouch = 1.0;
                a.view = crate::outing::View::Camera;
                a.g.view = a.view;
                let d = (a.g.aim_point(0) - a.g.eye()).normalize();
                a.g.yaw = Outing::yaw_to(d);
                a.g.pitch = d.y.asin();
                let dist = a.g.aim_point(0).distance(a.g.eye());
                a.g.mm = (30.0 / (SPECIES[sp].cm / 100.0 / (2.0 * dist * 0.42))).clamp(70.0, 900.0);
            } else { println!("no seat for {v}"); }
        }
        if let Some(v) = get("porch") { let d: f32 = v.parse().unwrap(); let p = crate::view::porch(); let q = p + vec3(d, 0.0, d * 0.3); a.g.pos = vec3(q.x, a.g.floor(q.x, q.z), q.z); a.g.yaw = Outing::yaw_to(p - q); a.g.body_yaw = a.g.yaw; }
        if let Some(v) = get("off") { a.g.yaw += v.parse::<f32>().unwrap().to_radians(); }
        if get("wood").is_some() {
            let p = guide::wooden(); let q = p + vec3(2.5, 0.0, 9.0);
            a.g.pos = vec3(q.x, a.g.floor(q.x, q.z), q.z);
            a.view = crate::outing::View::Camera; a.g.view = a.view;
            let d = (p + Vec3::Y * 0.12 - a.g.eye()).normalize(); a.g.yaw = Outing::yaw_to(d); a.g.pitch = d.y.asin(); a.g.mm = 300.0;
        }
        if let Some(v) = get("mm") { a.g.mm = v.parse().unwrap(); }
        a.clean = get("clean").is_some();
        a.c.af = 0.0;
        a.s.hint = get("hint").and_then(|v| v.parse().ok()).unwrap_or(HINTS);
        a.s.help = true;
        a.g.flat = if get("flat").is_some() { a.g.crouch = 1.0; 1.0 } else { 0.0 };
        if let Some(v) = get("mis") { a.s.mis = v.parse().unwrap(); a.props(); }
        if get("hall").is_some() { a.enter_hall(); a.c.step = 0; a.c.part = 9; a.hush(); }
        if let Some(v) = get("anni") { let d: f32 = v.parse().unwrap(); let (c, l) = a.g.third(); let p = c + vec3(l.x, 0.0, l.z).normalize() * d; a.c.friend.on = true; a.c.friend.pos = vec3(p.x, a.g.floor(p.x, p.z), p.z); a.c.friend.yaw = Outing::yaw_to(c - p) + 0.35; }
        a.s.walk = get("walk").and_then(|v| v.parse().ok()).unwrap_or(DONE);
        a.done = get("done").map(|v| v.parse().unwrap());
        a.zone = (a.g.here(), 0.0, if get("zone").is_some() { 4.0 } else { 0.0 });
        a.g.drive = get("drive").map(|v| v.parse().unwrap());
        if let Some(v) = get("dial") { let q: Vec<usize> = v.split(':').map(|x| x.parse().unwrap()).collect(); a.s.cam = true; a.g.dial = Dial { manual: true, sh: q[0], ap: q[1], iso: q[2] }; }
        if get("spot").is_some() { for b in &mut a.g.birds { b.spotted = 99.0; } }
        if let Some(v) = get("tour") { a.take_boat(true); a.hush(); let q = match v.split_once(':') { Some((x, z)) => crate::isle::ring(crate::isle::on_ring(x.parse().unwrap(), z.parse().unwrap()) as f32).0, None => crate::isle::ring(9.0).0 }; let i = a.g.drive.unwrap(); a.g.cars[i].pos = q; a.g.pos = q; a.g.yaw = a.g.cars[i].yaw; }
        else if let Some(i) = a.g.drive { let p = a.g.pos; a.g.cars[i].pos = p; a.g.cars[i].yaw = a.g.body_yaw; if get("parked").is_none() { a.g.speed = 11.0; a.g.cars[i].speed = 11.0; } }
        a.res = None;
        a.played = true;
        a.scr = match get("scr").unwrap_or("play") {
            "title" => { a.played = false; Scr::Title } "welcome" => { a.played = false; Scr::Welcome } "ears" => Scr::Ears, "visit" => Scr::Visit, "people" => Scr::People, "boats" => Scr::Boats, "memory" => { let (im, p) = a.grab(); a.album.snaps.clear(); for i in 0..14 { a.card_add(&im, p.clone(), if i % 4 == 3 { None } else { Some(i * 3) }, (i % 4) as u8); } a.album.snaps[4].star = true; if get("open").is_some() { a.album.open = Some(4); } Scr::Card2 } "note" => { for i in 0..SPECIES.len() { a.s.spot[i] = if i % 5 == 4 { None } else { Some((if i % 2 == 0 { a.g.place.kind } else { 9 }, a.g.pos.x + 30.0, a.g.pos.z + 20.0, 7.5, 0)) }; } a.album.bird = get("sp").map(sp_of); Scr::Note } "about" => Scr::About, "lift" => Scr::Lift, "remember" => { a.start_ask(); Scr::Remember } "summary" => { a.c.visit = lesson::Visit { photos: 7, new: vec![0, 1, 2, 9], alone: 2, better: vec![5] }; Scr::Summary }
            "report_" => { a.c.report = Some(report::Report { back: Scr::Play, pic: Texture2D::from_image(&get_screen_data()), im: get_screen_data(), kind: 0, note: "Anni đứng sau cột, tôi không thấy cô ấy. The sign is missing.".into() }); let n = a.c.report.take().unwrap(); println!("report {:?}", a.keep_report(&n)); a.c.report = Some(n); Scr::Report }
            "pause" => Scr::Pause, "lang" => { a.played = false; Scr::Lang } "name" => { a.played = false; a.s.name = ["Mai", "Mai", "张伟", "鈴木さくら", "김민지"][a.s.lang].into(); Scr::Name }
            "look" => Scr::Look, "i0" => { a.played = false; Scr::Intro(0) } "i1" => { a.played = false; Scr::Intro(1) } "i2" => { a.played = false; Scr::Intro(2) } "i3" => { a.played = false; Scr::Intro(3) } "i4" => { a.played = false; Scr::Intro(4) } "i5" => { a.played = false; Scr::Intro(5) } "i6" => { a.played = false; Scr::Intro(6) } "i7" => { a.played = false; Scr::Intro(7) } "map" => Scr::Map, "missions" => Scr::Missions, "mission" => Scr::Mission, "school" => { let v: Vec<usize> = get("less").unwrap_or("9:0").split(':').map(|q| q.parse().unwrap()).collect(); a.less = (v[0], v[1], v.get(2).copied(), 0); Scr::School } "brief" => Scr::Brief, "book" => Scr::Book, "shop" => Scr::Shop, "places" => Scr::Places, "settings" => Scr::Settings,
            
            "card" => Scr::Card(sp_of(get("sp").unwrap()), get("after").is_some()), _ => Scr::Play,
        };
        a.st = 3.0;
        a.keys_t = if get("keys").is_some() { 9.0 } else { 0.0 };
        a.t = 2.0;
        a.g.t = 4.0;
        if let Some(v) = get("view") { if v == "cam" { a.view = crate::outing::View::Camera; a.g.view = a.view; } if v == "bino" { a.view = crate::outing::View::Bino; a.g.view = a.view; } }
        // draw without moving time
        a.gps.1 = -1.0;
        a.stance = get("stance").map_or(0, |v| v.parse().unwrap());
        if let Some(v) = get("near") { a.g.near = v.parse().unwrap(); }
        if let Some(v) = get("old") { for s in &mut a.s.seen { *s = (2, v.parse().unwrap()); } }
        let quiz = get("quiz");
        a.g.sway = Vec2::ZERO;
        if quiz.is_some() { let c = a.cam(); let mut it = vec![]; a.v.birds(&a.g, &c, &mut it); let (k_, h) = (a.g.place.kind, a.g.hour); a.v.draw(k_, h, 2.0, &c, it, true, None);
            let sp = a.g.birds[0].sp; let (_, pic) = a.grab(); let shot = Shot { bird: Some(0), sp, size: 0.3, sharp: 0.9, open: 1.0, ok: [true, true, false, true], stars: 2, dist: 9.0, fly: false, over: 0.0, manual: false }; a.result(shot, pic); a.st = 3.0; a.res.as_mut().unwrap().names = vec![1, 0, 2, 3]; if let Some(v) = get("clue") { let n: usize = v.parse().unwrap(); let r = a.res.as_mut().unwrap(); r.help = 0; r.free = false; r.names = r.order.clone(); let m = r.names.len(); r.names.swap(0, m - 1); r.names.swap(3, 7.min(m - 1)); for _ in 0..n { a.clue(); } }
            if quiz == Some("wrong") { a.answer(0); } if quiz == Some("right") { a.answer(1); } }
        if get("shoot").is_some() {
            // a real photo, as with the mouse: the next pictures show the question and the memory card
            a.scr = Scr::Play; a.album = Default::default();
            let sp = get("shoot").filter(|v| *v != "0").map(sp_of);
            let b = sp.and_then(|sp| a.g.birds.iter().position(|b| b.sp == sp));
            if let Some(b) = b { let v = (a.g.aim_point(b) - a.g.eye()).normalize(); a.g.yaw = Outing::yaw_to(v) + 0.02; a.g.pitch = v.y.asin(); }
            a.view = crate::outing::View::Camera; a.g.view = a.view; a.g.speed = 0.0;
            a.g.sway = Vec2::ZERO;
            let c = a.cam(); let s = a.g.shoot(); println!("shot {:?} size {:.2} stars {} {:?} open {:.1}", s.bird, s.size, s.stars, s.ok, s.open);
            let c = if let Some(b) = s.bird { a.close_up(c, s.sp, b) } else { c };
            let mut it = vec![]; a.v.birds(&a.g, &c, &mut it); let (k_, h) = (a.g.place.kind, a.g.hour); a.v.draw(k_, h, 2.0, &c, it, true, None);
            let (im, t_) = a.grab(); im.export_png(&format!("{out}/{}_own.png", p[0])); a.card_add(&im, t_, s.bird.map(|_| s.sp), s.stars);
        }
        let tm = a.st;
        next_frame().await;
        for _ in 0..2 { a.st = tm; let s = a.scr; a.frame(0.0).await; if a.scr != s { a.scr = s; } if get("call").is_some() { a.call = Some((0, a.g.pos + vec3(8.0, 3.0, -6.0), 2.0)); }
            get_screen_data().export_png(&format!("{out}/{}.png", p[0])); next_frame().await; }
        println!("{} items {}", p[0], a.v.tris);
        a.bot = None;
    }
}

/// a film of the computer playing: 30 pictures a second as raw video on standard output, sounds in a list
async fn make_film(a: &mut App, dir: &str) {
    use std::io::Write;
    let plan = std::env::var("PLAN").unwrap_or("0,40".into());
    let mut o = std::io::stdout().lock();
    let dt = 1.0 / 30.0;
    a.s = Save { lang: std::env::var("FL").ok().and_then(|x| x.parse().ok()).unwrap_or(0), name: "Mai".into(), tips: 255, look: people::Look { who: 1, shirt: 0, pants: 1, hat: 2, hatc: 5 }, ..Save::new() };
    a.v.dress(a.s.look);
    if let Some(k) = std::env::var("FILMSCALE").ok().and_then(|x| x.parse().ok()) { a.v.gfx.scale = k; }
    let mut marks = vec![];
    for part in plan.split(';') {
        let q: Vec<f32> = part.split(',').map(|x| x.parse().unwrap()).collect();
        let k_ = q[0] as usize;
        if q[0] < 0.0 { a.scr = if q[0] < -1.5 { a.bot = Some(Bot::new(4)); Scr::Intro(0) } else { Scr::Title }; a.played = false; a.g.hour = 6.9; a.st = 0.6; }
        else {
            a.g.month = q.get(3).map_or(2, |m| *m as usize - 1);
            if a.g.place.kind != k_ { a.travel(k_).await; }
            a.g.hour = q.get(2).copied().unwrap_or(6.5);
            a.g.rng.0 = q.get(4).map_or(77, |x| *x as u32 + 1);
            if let (Some(x), Some(z)) = (q.get(5), q.get(6)) { a.g.pos = vec3(*x, a.g.floor(*x, *z), *z); }
            a.g.fill();
            a.scr = if q.len() > 5 { Scr::Play } else { Scr::Brief };
            a.auto_z = None;
            a.st = 0.5;
            a.played = true;
            a.bot = Some(Bot::new(4));
            a.keys_t = 0.0;
            a.s.hint = HINTS;
            // a ride on the scooter to the school
            if let Some(z) = q.get(7) { a.bot = None; let _ = z; a.auto_z = Some(Outing::door() + vec3(14.0, 0.0, 0.0)); a.s.mis = 1; a.props(); let i = 2; a.g.cars[i].pos = a.g.pos; a.g.cars[i].yaw = 1.5708; a.g.drive = Some(i); a.g.yaw = 1.5708; a.g.pitch = -0.1; }
            // a sandpiper close by for the crawling scene
            if q.len() == 7 { if let Some(b) = a.g.birds.iter().find(|b| SPECIES[b.sp].id == "sandp") { let o = a.g.place.perches[b.perch].open; let p = b.pos + o * 19.0; a.g.pos = vec3(p.x, a.g.floor(p.x, p.z), p.z); a.g.yaw = Outing::yaw_to(-o); a.g.body_yaw = a.g.yaw; } a.s.mis = 6; }
            if let Some(m) = q.get(8) { a.s.mis = *m as usize; a.props(); }
        }
        marks.push((a.au.now, k_));
        for _ in 0..(q[1] * 30.0) as i32 {
            // frame() reads the real clock only for the robot's reading time
            a.bot_t += (dt - get_frame_time().min(0.1)).max(-0.1);
            a.frame(dt).await;
            if a.auto_z.is_some() && a.g.drive.is_none() && a.scr == Scr::Play { a.auto_z = None; a.g.pos = Outing::door() + vec3(1.6, 0.0, 0.0); a.enter_school(); a.bot = Some(Bot::new(4)); }
            let im = get_screen_data();
            let (w, h) = (im.width as usize, im.height as usize);
            for y in (0..h).rev() { o.write_all(&im.bytes[y * w * 4..(y + 1) * w * 4]).unwrap(); }
            next_frame().await;
        }
    }
    let log: Vec<String> = a.au.log.take().unwrap_or_default().iter().map(|e| format!("{:.3} {} {:.3} {:.3}", e.0, e.1, e.2, e.3)).collect();
    std::fs::write(format!("{dir}/sounds.txt"), log.join("\n")).unwrap();
    std::fs::write(format!("{dir}/marks.txt"), marks.iter().map(|m| format!("{:.3} {}", m.0, m.1)).collect::<Vec<_>>().join("\n")).unwrap();
    std::fs::write(format!("{dir}/size.txt"), format!("{}x{}", screen_width(), screen_height())).unwrap();
}

/// WHO=1: two people on one computer, nobody gets the progress of the other
async fn who_test(a: &mut App) {
    a.s = Save { name: "Mai".into(), coins: 77, mis: 4, met: true, walk: DONE, ..Save::new() }; a.s.seen[2] = (1, 3); a.keep();
    crate::person::take(1);
    let mut b = App::new().await;
    println!("second person: screen {:?}, coins {}, mission {}, found {}", b.scr, b.s.coins, b.s.mis + 1, b.s.found());
    b.s.name = "Nam".into(); b.s.coins = 5; b.keep();
    crate::person::take(0);
    let c = App::new().await;
    println!("back to the first: {} coins {} mission {} found {}", c.s.name, c.s.coins, c.s.mis + 1, c.s.found());
    println!("the second has: {:?}", Save::of(1).map(|s| (s.name, s.coins)));
    *a = c; a.from = Scr::Title; a.scr = Scr::People; a.st = 1.0;
    for _ in 0..3 { a.frame(0.05).await; next_frame().await; }
    a.frame(0.0).await; get_screen_data().export_png(&std::env::temp_dir().join("who.png").to_string_lossy());
    crate::person::empty(1);
    println!("taken away: {}", Save::of(1).is_none());
}
