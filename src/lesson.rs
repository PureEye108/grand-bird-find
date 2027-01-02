//! The first visit with Anni, the ride with Nam, clues for the names, questions to remember, and the end of a visit.
use crate::keys::is_key_pressed;
use super::*;
use crate::guide::*;
use crate::outing::View as V;

/// what happened since the software was opened
#[derive(Default)]
pub struct Visit { pub photos: u32, pub new: Vec<usize>, pub alone: u32, pub better: Vec<usize> }
/// old friends that are asked again
pub struct Ask { pub list: Vec<usize>, pub i: usize, pub names: Vec<usize>, pub pick: Option<usize>, pub right: u32 }

pub struct Class {
    /// asked by a test: 1 back to the start, 2 to the bank
    pub wish: u8,
    /// you got off on the way: the guide waits, and the trip is already paid
    pub paid: bool,
    pub now: Option<(Talk, f32)>, pub more: std::collections::VecDeque<Talk>, pub friend: Friend, pub tour: Option<Tour>,
    pub visit: Visit, pub ask: Option<Ask>, /// part of a step, seconds in it
    pub part: u32, pub t: f32, pub step: u32, /// the bird of the walk: kind and seat; where to go
    pub bird: Option<(usize, usize)>, pub goal: Option<Vec3>, /// listening wall: heard, the voice asked, wrong answer
    pub ears: ([bool; 3], usize, Option<usize>), pub gap: f32, pub robot: bool, /// a bird that could not be reached: look for another one
    pub skip: Option<(usize, usize)>, /// after the journey: into the hall
    pub to_hall: bool, /// Esc opened the menu here: "Continue" leads back
    pub resume: Option<Scr>, /// the distance that is sharp now (0: not looking through a lens)
    pub af: f32, pub soft: f32, /// Anni goes in front: her way (the next point is the last one), where it ends, time without getting on
    pub lead: Vec<Vec3>, pub lead_to: Vec3, pub stuck: f32, pub report: Option<crate::app::report::Report>, pub ask_report: bool, /// where you were before the visit was done once more: place, position, direction, hour; the step that waits during a ride; Nam stands still
    pub before: Option<(usize, Vec3, f32, f32)>, pub paused: Option<u32>, pub hold: bool, /// only for the long test: where the boat goes, and the bird to photograph
    pub oar: Option<(Vec3, Option<usize>)>, pub oar_t: f32, pub land: bool, /// another person begins; which card asks before taking away
    pub swap: bool, pub sure: Option<usize>, /// the basket boat is paid for this visit
    pub rent: bool, /// the chapter that is open in the list
    pub chap: Option<usize>,
}
impl Class { pub fn new() -> Class { Class { wish: 0, paid: false, now: None, more: Default::default(), friend: Friend::new(), tour: None, visit: Visit::default(), ask: None, part: 0, t: 0.0, step: 999, bird: None, goal: None, ears: ([false; 3], 0, None), gap: 0.0, robot: false, skip: None, to_hall: false, resume: None, af: 0.0, soft: 1.0, lead: vec![], lead_to: Vec3::ZERO, stuck: 0.0, report: None, ask_report: false, before: None, paused: None, hold: false, oar: None, oar_t: 0.0, land: false, swap: false, sure: None, rent: false, chap: None } } }

/// prices at Hoi An
const FARE_BOAT: i32 = 25;
const FARE_BASKET: i32 = 15;
/// the jeep, everywhere: with the guide at the wheel, and alone. The very first ride is a gift
const FARE_JEEP: i32 = 100;
const FARE_SELF: i32 = 50;
const WALL: [&str; 3] = ["magpie", "wtk", "crimson"];
pub const PINE: Color = Color::new(0.20, 0.42, 0.30, 1.0);

impl App {
    pub fn two(&self, x: [&'static str; 2]) -> &'static str { crate::lang::p(self.s.lang, &x) }
    fn tongue(&self) -> usize { (self.s.lang == 1) as usize }
    fn quiet(&self) -> bool { self.c.now.is_none() && self.c.more.is_empty() }
    // ------------------------------------------------ speaking
    pub fn tell(&mut self, id: &'static str) {
        // on a phone some sentences are different, because there is no keyboard
        let tid = match id { "p1" => "p1t", "f7" => "f7t", "n1" => "n1t", _ => id };
        let x = line(if crate::plat::touch() { tid } else { id }).unwrap();
        let text = crate::lang::p(self.s.lang, &x.t).to_string();
        self.speak(x.who, text, x.id.to_string());
    }
    pub fn speak(&mut self, who: u8, text: String, voice: String) { let len = 1.6 + text.chars().count() as f32 * 0.062; self.c.more.push_back(Talk { who, text, voice, len }); }
    pub fn hush(&mut self) { self.c.more.clear(); self.c.now = None; self.au.stop_voice(); }
    pub fn talk_step(&mut self, dt: f32) {
        if let Some((t, s)) = &mut self.c.now {
            *s += dt;
            if let Some(n) = self.au.voice_len() { t.len = n + 0.5; }
            if *s > t.len { self.c.now = None; self.c.gap = 0.25; }
        }
        self.c.gap -= dt;
        if self.c.now.is_none() && self.c.gap <= 0.0 {
            // during a photo everybody is quiet
            if self.g.view == V::Camera && self.s.walk >= S_NEAR && self.scr == Scr::Play { return; }
            if let Some(t) = self.c.more.pop_front() { let g = ["en", "vi"][self.tongue()]; if self.s.lang < 2 { let v = self.s.voice; self.au.voice(&format!("{g}/{}", t.voice), v); } self.c.now = Some((t, 0.0)); }
        }
    }
    /// little round portrait
    pub fn face(&self, who: u8, x: f32, y: f32, u: f32) {
        let ui = &self.ui;
        let c = |r: f32, g: f32, b: f32| Color::new(r, g, b, 1.0);
        ui.dot(x, y, u * 0.5, if who == ANNI { c(0.80, 0.90, 0.76) } else { c(0.94, 0.86, 0.66) });
        if who == ANNI {
            let h = c(0.42, 0.24, 0.13);
            ui.dot(x, y - u * 0.05, u * 0.33, h);
            for i in 0..3 { ui.dot(x + u * 0.27 + i as f32 * u * 0.01, y + u * (0.10 + 0.11 * i as f32), u * (0.085 - 0.008 * i as f32), h); }
            ui.dot(x, y + u * 0.02, u * 0.25, c(0.99, 0.85, 0.75));
            ui.dot(x - u * 0.24, y - u * 0.24, u * 0.06, RED);
            ui.dot(x - u * 0.24, y - u * 0.24, u * 0.025, SUN);
        } else {
            let (sk, hr) = if who == NAM { guide::face_of(self.g.place.kind) } else { ([0.76, 0.54, 0.39], [0.66, 0.64, 0.62]) };
            ui.dot(x, y + u * 0.02, u * 0.26, c(sk[0], sk[1], sk[2]));
            if who == RAU {
                ui.tri([(x - u * 0.44, y - u * 0.08), (x + u * 0.44, y - u * 0.08), (x, y - u * 0.45)], c(0.93, 0.83, 0.60));
                ui.rr(x - u * 0.12, y + u * 0.095, u * 0.24, u * 0.045, u * 0.02, c(0.66, 0.64, 0.62));
            } else {
                ui.rr(x - u * 0.38, y - u * 0.17, u * 0.76, u * 0.09, u * 0.04, c(0.72, 0.64, 0.44));
                ui.rr(x - u * 0.22, y - u * 0.35, u * 0.44, u * 0.22, u * 0.08, c(0.78, 0.70, 0.50));
                ui.rr(x - u * 0.09, y + u * 0.10, u * 0.18, u * 0.035, u * 0.015, c(hr[0], hr[1], hr[2]));
            }
        }
        for s in [-1.0f32, 1.0] { ui.dot(x + s * u * 0.095, y + u * 0.02, u * 0.030, INK); }
        ui.rr(x - u * 0.05, y + u * 0.155, u * 0.10, u * 0.026, u * 0.012, RED);
    }
    pub fn who(&self, w: u8) -> &'static str { if w == ANNI { self.two(["Anni, teacher", "Anni, giáo viên"]) } else if w == RAU { self.two(["Rau, boatman", "Chú Rau, lái thuyền"]) } else { crate::lang::p(self.s.lang, &guide::driver(self.g.place.kind).0) } }
    /// a text with the name of the guide of this country in it
    pub fn drv(&self, x: [&'static str; 2]) -> String { { let (t, n) = (self.two(x), crate::lang::p(self.s.lang, &guide::driver(self.g.place.kind).0)); if t.starts_with("{}") { t.replace("{}", n) } else { t.replace("{}", &n.replace("Chú", "chú")) } }.replace("{k}", guide::driver(self.g.place.kind).1) }
    /// the words on the screen; gives back whether there is a panel
    pub fn panel(&mut self) -> bool {
        let Some((t, s)) = &self.c.now else { return false };
        let (w, ui) = (self.ui.w(), &self.ui);
        let touch = crate::plat::touch();
        let (x0, x1) = if self.scr != Scr::Play { (w * 0.5 - 620.0, w * 0.5 + 620.0) } else if touch { (w * 0.5 - 480.0, w * 0.5 + 250.0) } else { (365.0, w - 516.0) };
        let (bw, al) = ((x1 - x0).min(1240.0), (s * 5.0).min(1.0));
        let x = (x0 + x1 - bw) * 0.5;
        let z = 28.0;
        // count the lines first
        let mut n = 1; let mut run = 0.0;
        for q in t.text.split(' ') { let l = ui.width(q, z, false) + 8.0; if run + l > bw - 190.0 { n += 1; run = 0.0; } run += l; }
        let hh = 84.0 + n as f32 * z * 1.34;
        let y = if touch && self.scr == Scr::Play { 270.0 } else if self.scr == Scr::Play { 1050.0 - hh } else { 1062.0 - hh };
        ui.card(x, y, bw, hh, 34.0, a(CREAM, 0.97 * al));
        self.face(t.who, x + 76.0, y + hh * 0.5, 112.0);
        let nm = if t.who == NAM { format!("{}, {}", self.who(NAM), self.two(["guide", "hướng dẫn viên"])) } else { self.who(t.who).to_string() };
        ui.text(&nm, x + 150.0, y + 42.0, 23.0, if t.who == ANNI { PINE } else { Color::new(0.56, 0.38, 0.14, 1.0) }, true);
        let k = self.two(["Enter: go on", "Enter: tiếp"]);
        if !touch { ui.text(k, x + bw - ui.width(k, 19.0, false) - 26.0, y + 40.0, 19.0, SOFT, false); }
        ui.hot(x, y, bw, hh, 43);
        ui.para(&t.text, x + 150.0, y + 80.0, bw - 180.0, z, INK, false, 9);
        // how much is left
        ui.rr(x + 150.0, y + hh - 12.0, (bw - 190.0) * (s / t.len).clamp(0.0, 1.0), 4.0, 2.0, a(TURQ, 0.8));
        true
    }
    /// H: Anni (or Nam in the jeep) tells about the animal you look at, or about this kind of place
    pub fn explain(&mut self) {
        let who = if self.g.driver { self.guide() } else { ANNI };
        self.hush();
        match self.g.looked() { Some(i) => { let sp = self.g.birds[i].sp; self.g.birds[i].spotted = 60.0; self.g.hold(i, 40.0); self.about_bird(who, sp); } None => self.about_hab(who, self.g.here()) }
    }
    fn about_bird(&mut self, who: u8, sp: usize) {
        let l = self.s.lang;
        let s = &SPECIES[sp];
        let text = if l < 2 { about(sp, l) } else { format!("{}. {} {}", crate::lang::p(l, &s.name), crate::lang::p(l, &s.look), crate::lang::p(l, &s.find)) };
        self.speak(who, text, format!("{}_{}", ["", "sp", "sn", "sb"][who as usize], s.id));
    }
    fn about_hab(&mut self, who: u8, h: Hab) {
        let i = crate::hab::info(h);
        let l = self.s.lang;
        self.speak(who, format!("{}. {}", crate::lang::p(l, &i.name), crate::lang::p(l, &i.text)), format!("{}_{}", ["", "ha", "hn", "hb"][who as usize], h as usize));
    }

    // ------------------------------------------------ everything that runs while you are outside
    pub fn class(&mut self, dt: f32) {
        self.s.clock += dt / 120.0;
        self.c.t += dt;
        if is_key_pressed(KeyCode::Enter) || self.f_new.contains(&43) { self.c.now = None; self.au.stop_voice(); self.c.gap = 0.1; }
        if is_key_pressed(KeyCode::H) || self.f_new.contains(&42) { if self.s.walk >= DONE || self.s.walk == 0 { self.explain(); } else if self.quiet() { self.c.step = 999; } }
        if (is_key_pressed(KeyCode::Backspace) || self.f_new.contains(&40)) && self.s.walk < DONE { self.hush(); let n = self.s.walk; self.walk_to(if n >= S_CARE { S_BYE } else { n + 1 }); }
        self.talk_step(dt);
        // a ride in the middle of the visit: Anni waits, and goes on when you come back into the hall
        let me = self.g.pos;
        if self.g.drive.is_some() && self.s.walk < DONE { self.c.paused = Some(self.s.walk); self.s.walk = DONE; self.c.friend.on = false; self.c.goal = None; if !self.g.driver { self.hush(); } self.toast = (self.two(["The visit waits. Come back into the hall to go on with Anni.", "Chuyến thăm tạm dừng. Hãy quay lại nhà mở để tiếp tục cùng Anni."]).to_string(), 5.0); }
        else if let (Some(n), None, 0) = (self.c.paused, self.g.drive, self.g.place.kind) { let h = hall(); if vec2(me.x - h.x, me.z - h.z).length() < 9.0 && self.s.walk >= DONE { self.c.paused = None; self.hush(); self.c.step = 999; self.walk_to(n); self.c.friend = Friend { pos: on_floor(SIDE[(n.clamp(1, 5) - 1) as usize]), on: true, ..Friend::new() }; } }
        if self.s.walk < DONE && self.g.place.kind == 0 && self.bot.is_none() { self.lesson(dt); }
        self.friend(dt);
    }
    pub fn walk_to(&mut self, n: u32) { self.s.walk = n; self.c.part = 0; self.c.t = 0.0; self.c.bird = None; self.c.goal = None; self.keep(); }
    fn part(&mut self, n: u32) { self.c.part = n; self.c.t = 0.0; }
    /// the first visit once more, for somebody who is already on the way: nothing is lost, and afterwards you are back
    pub fn visit_again(&mut self) {
        let (w, ui) = (self.ui.w(), &self.ui);
        ui.veil(0.45);
        let (cw, x) = (1180.0, w * 0.5 - 590.0);
        ui.card(x, 270.0, cw, 500.0, 54.0, CREAM);
        self.face(ANNI, x + 130.0, 400.0, 170.0);
        ui.text(self.two(["The first visit once more?", "Đi lại chuyến đầu tiên?"]), x + 250.0, 365.0, 42.0, INK, true);
        ui.para(self.two(["Anni shows you the wildlife centre again, about 8 minutes. Your mission, coins and photos stay. Afterwards you are back at the place where you are now. To stop earlier: Esc, then the green button.", "Anni sẽ giới thiệu lại trung tâm, khoảng 8 phút. Nhiệm vụ, xu và ảnh của bạn vẫn còn. Sau đó bạn trở lại đúng chỗ đang đứng bây giờ. Muốn dừng sớm: bấm Esc, rồi nút màu xanh lá."]), x + 250.0, 420.0, cw - 310.0, 31.0, INK, false, 6);
        let yes = ui.pill(x + 60.0, 650.0, 640.0, 84.0, self.two(["Yes, go to Anni", "Có, đến chỗ Anni"]), SUN, 36.0);
        let no = ui.pill(x + 720.0, 650.0, cw - 780.0, 84.0, self.tr("back"), Color::new(0.92, 0.94, 0.88, 1.0), 34.0) || is_key_pressed(KeyCode::Escape) && self.st > 0.2;
        if yes { self.au.play("right", 0.5); let b = (self.g.place.kind, self.g.pos, self.g.yaw, self.g.hour); self.c.paused = None; self.enter_hall(); self.c.before = Some(b); }
        else if no { self.au.play("click", 0.5); let f = self.from; self.scr = f; self.st = 0.0; }
    }
    /// the visit is over, or was stopped: back to where you were
    pub fn end_visit(&mut self) {
        self.hush();
        self.c.paused = None;
        if self.s.walk != DONE { self.walk_to(DONE); }
        self.c.friend.on = false;
        let Some((k, p, yaw, hour)) = self.c.before.take() else { return };
        self.g.drive = None; self.g.driver = false; self.g.pilot = None;
        self.g.view = V::Walk; self.view = V::Walk; self.g.crouch = 0.0; self.g.flat = 0.0; self.stance = 0;
        if k == self.g.place.kind { self.g.pos = vec3(p.x, self.g.floor(p.x, p.z), p.z); self.g.yaw = yaw; self.g.body_yaw = yaw; self.g.hour = hour; self.g.fill(); self.toast = (self.two(["Back where you were.", "Bạn đã trở lại chỗ cũ."]).to_string(), 4.0); }
        else { self.load = Some(k); }
    }
    /// begin the first visit in the hall
    pub fn enter_hall(&mut self) {
        self.s.met = true;
        self.hush();
        // the centre stands on Son Tra: go there first
        if self.g.place.kind != 0 { self.c.to_hall = true; self.load = Some(0); return; }
        self.c.to_hall = false;
        self.c.resume = None;
        self.c.tour = None;
        self.g.drive = None; self.g.driver = false; self.g.pilot = None; self.g.bike = false; self.g.view = V::Walk; self.g.crouch = 0.0; self.g.flat = 0.0;
        self.view = V::Walk;
        self.stance = 0;
        self.c.part = 0;
        self.c.t = 0.0;
        self.s.walk = 0;
        self.c.step = 999;
        self.g.pos = entry();
        self.g.yaw = std::f32::consts::FRAC_PI_2;
        self.g.body_yaw = self.g.yaw;
        self.g.pitch = -0.08;
        self.g.hour = self.g.hour.clamp(6.5, 9.0);
        self.g.fill();
        self.c.friend = Friend { pos: on_floor(vec3(-1.2, 0.0, 4.7)), yaw: -1.0, walk: 0.0, speed: 0.0, low: 0.0, on: true };
        self.played = true;
        self.go(Scr::Play);
    }
    fn lesson(&mut self, dt: f32) {
        let fresh = self.c.step != self.s.walk;
        self.c.step = self.s.walk;
        let me = self.g.pos;
        let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
        self.c.friend.on = true;
        let w = self.s.walk;
        // the things in the hall
        if (S_MODEL..=S_FREE).contains(&w) {
            let i = w as usize - 1;
            let f = on_floor(FRONT[i]);
            let here = flat(me, f) < if w == S_CAM { 2.2 } else { 1.5 };
            self.c.goal = if self.c.part == 0 && !here { Some(f) } else { None };
            if self.c.part == 0 && here && self.quiet() {
                for id in [&["m1", "m2"][..], &["l1"], &["c1", "c2"], &["p1"], &["r1"]][i] { self.tell(id); }
                self.part(1);
                return;
            }
        }
        match (w, self.c.part) {
            (0, 0) if fresh || self.c.t < 0.1 => { self.c.friend.on = true; if self.c.friend.pos == Vec3::ZERO { self.enter_hall(); self.c.step = 0; } self.tell("w1"); self.tell("w2"); self.part(1); }
            (0, 1) if self.quiet() => self.walk_to(S_MODEL),
            (S_MODEL | S_CAGE, 1) if self.quiet() => self.walk_to(w + 1),
            (S_EARS, 1) if self.quiet() => { self.c.ears = ([false; 3], self.g.rng.u() as usize % 3, None); self.part(2); self.go(Scr::Ears); }
            (S_EARS, 2) => self.walk_to(S_CAGE),
            (S_CAM, 1) => self.c.goal = Some(wooden()),
            (S_CAM, 2) if self.quiet() && self.c.t > 1.0 => self.walk_to(S_FREE),
            (S_FREE, 1) => {
                let near = flat(me, on_floor(THING[4])) < 2.4;
                self.c.goal = Some(on_floor(THING[4]));
                if near && (is_key_pressed(KeyCode::E) || self.f_new.contains(&20) || self.c.robot) {
                    self.hush();
                    let sp = SPECIES.iter().position(|s| s.id == "bulbul").unwrap();
                    self.g.release(sp, on_floor(THING[4]) + Vec3::Y * 0.95, 4);
                    self.au.play("wings", 0.6);
                    self.au.play("star", 0.5);
                    self.tell("r2");
                    self.part(2);
                }
            }
            (S_FREE, 2) if self.quiet() && self.c.t > 3.0 => { self.c.goal = None; self.walk_to(S_LISTEN); }
            // outside: which way does the voice come from?
            (S_LISTEN, 0) => { self.tell("f1"); self.part(1); }
            (S_LISTEN, 1) if self.quiet() => {
                let pick = (0..self.g.birds.len()).filter(|i| { let b = &self.g.birds[*i]; let d = b.pos.distance(me); b.state == State::Sit && !SPECIES[b.sp].call.is_empty() && d > 9.0 && d < 90.0 && wrap(Outing::yaw_to(b.pos - me) - self.g.yaw).abs() > 0.6 }).min_by(|a, b| self.g.birds[*a].pos.distance(me).total_cmp(&self.g.birds[*b].pos.distance(me)))
                    .or_else(|| { let sp = SPECIES.iter().position(|s| s.id == "bulbul").unwrap(); self.g.bring(sp, 10.0, 90.0) });
                if let Some(i) = pick { self.g.hold(i, 60.0); let b = &self.g.birds[i]; self.c.bird = Some((b.sp, b.perch)); self.part(2); } else { self.part(3); }
            }
            (S_LISTEN, 2) => {
                let Some(i) = self.walk_bird() else { self.part(1); return };
                let (sp, pos) = (self.g.birds[i].sp, self.g.birds[i].pos);
                self.hint_t += dt;
                if self.hint_t > 5.0 { self.hint_t = 0.0; let (l, r) = self.ears(pos); self.au.call(SPECIES[sp].id, l.max(0.25), r.max(0.25)); self.call = Some((sp, pos, 3.6)); }
                let ok = self.c.t > 1.5 && wrap(Outing::yaw_to(pos - self.g.eye()) - self.g.yaw).abs() < 0.30;
                self.walked = if ok { self.walked + dt } else { 0.0 };
                if self.walked > 0.7 { self.au.play("star", 0.5); self.tell("f1b"); self.part(3); } else if self.c.t > 32.0 { self.tell("f1c"); self.part(3); }
            }
            (S_LISTEN, 3) if self.quiet() => self.walk_to(S_GO),
            // walk to a bird that is really there
            (S_GO, 0) => {
                let g = &self.g;
                let pick = |far: f32, hard: bool| (0..g.birds.len()).filter(|i| { let b = &g.birds[*i]; let s = &SPECIES[b.sp]; let d = b.pos.distance(me); b.state == State::Sit && self.c.skip != Some((b.sp, b.perch)) && !s.animal && s.cm > 13.0 && d > 16.0 && d < far && g.chance(b.sp) > 0.0 && (!hard || s.away < 13.0 && b.pos.y - g.floor(b.pos.x, b.pos.z) < 7.0) }).min_by(|a, b| { let k = |i: &usize| { let b = &g.birds[*i]; b.pos.distance(me) + SPECIES[b.sp].away * 3.0 }; k(a).total_cmp(&k(b)) });
                let p = pick(110.0, true).or_else(|| pick(160.0, false));
                let p = p.or_else(|| { let sp = SPECIES.iter().position(|s| s.id == "bulbul").unwrap(); self.g.bring(sp, 18.0, 150.0) });
                if let Some(i) = p { self.g.hold(i, 240.0); let b = &self.g.birds[i]; self.c.bird = Some((b.sp, b.perch)); self.tell("f2"); self.part(1); }
            }
            (S_GO | S_NEAR, 1) => {
                let Some(i) = self.walk_bird() else { self.c.bird = None; self.c.goal = None; if w == S_NEAR { self.tell("f3b"); } self.walk_to(S_GO); return };
                let (pos, aw) = (self.g.birds[i].pos, SPECIES[self.g.birds[i].sp].away);
                self.g.hold(i, 120.0);
                self.c.goal = Some(pos);
                let d = pos.distance(me);
                if w == S_GO && d < (aw * 1.6).max(13.0) + 5.0 { self.s.walk = S_NEAR; self.c.step = S_NEAR; self.c.t = 0.0; self.hush(); self.tell("f3"); self.tell("f3t"); }
                else if w == S_NEAR && self.c.t > 80.0 { self.c.skip = self.c.bird; self.walk_to(S_GO); }
                else if w == S_NEAR && d > 70.0 { self.s.walk = S_GO; self.c.step = S_GO; }
            }
            (S_NEAR, _) => self.part(1),
            (S_CARE, 0) => { self.tell("f4"); self.tell("f5"); self.part(1); }
            (S_CARE, 1) if self.quiet() => self.walk_to(S_DOUC),
            (S_DOUC, 0) => {
                let sp = SPECIES.iter().position(|s| s.id == "douc").unwrap();
                let v = if self.g.chance(sp) > 0.0 { self.g.view_of(sp, 260.0) } else { None };
                if self.c.robot { println!("  douc: chance {:.2}, place {:?}", self.g.chance(sp), v.map(|v| v.0.distance(me))); }
                match v { Some((p, seat)) => { self.c.goal = Some(p); self.c.bird = Some((sp, seat)); self.tell("f6a"); self.part(3); } None => self.walk_to(S_BYE) }
            }
            // go to the place from where one can look into the trees
            (S_DOUC, 3) => if let (Some(p), Some((sp, seat))) = (self.c.goal, self.c.bird) {
                if flat(p, me) < 3.0 && self.quiet() {
                    self.g.birds.retain(|b| b.perch != seat);
                    let i = self.g.sit(sp, seat);
                    self.g.birds[i].spotted = 90.0;
                    self.g.hold(i, 200.0);
                    self.tell("f6");
                    self.part(1);
                }
            }
            (S_DOUC, 1) => {
                let Some(i) = self.walk_bird() else { self.walk_to(S_BYE); return };
                let p = self.g.aim_point(i);
                self.c.goal = Some(p);
                let v = (p - self.g.eye()).normalize();
                if self.quiet() && (self.g.view != V::Walk && v.dot(self.g.look()) > 0.995 || self.c.t > 40.0) { self.hint_t += dt; } else { self.hint_t = 0.0; }
                if self.hint_t > 1.2 { self.hint_t = 0.0; let sp = self.g.birds[i].sp; self.about_bird(ANNI, sp); self.part(2); }
            }
            (S_DOUC, 2) if self.quiet() => self.walk_to(S_BYE),
            (S_BYE, 0) => { self.tell("f7"); self.part(1); }
            (S_BYE, 1) if self.quiet() => { self.s.coins += 30; self.au.play("coin", 0.6); self.s.hint = self.s.hint.max(4).min(HINTS); self.hint_t = 0.0; self.walk_to(DONE); self.toast = (self.two(["+30 coins. Your first visit is complete.", "+30 xu. Bạn đã hoàn thành chuyến thăm đầu tiên."]).to_string(), 5.0); if self.c.before.is_some() { self.end_visit(); } }
            _ => {}
        }
    }
    fn walk_bird(&self) -> Option<usize> { let (sp, p) = self.c.bird?; self.g.birds.iter().position(|b| b.sp == sp && b.perch == p && b.state == State::Sit) }
    /// a photo of the wooden bird
    pub fn wood_photo(&mut self) -> bool {
        if self.s.walk != S_CAM || self.g.place.kind != 0 { return false; }
        let v = wooden() + Vec3::Y * 0.12 - self.g.eye();
        let off = v.normalize().dot(self.g.look()).clamp(-1.0, 1.0).acos();
        if off < self.g.fov() * 0.45 { self.au.play("star", 0.6); self.hush(); self.view = V::Walk; self.c.goal = None; self.tell("p2"); self.part(2); }
        else { self.toast = (self.two(["Bring the wooden bird into the middle of the picture.", "Hãy đưa con chim gỗ vào giữa ảnh."]).to_string(), 3.0); }
        true
    }
    /// Anni walks beside you; she is slow and low when you are
    /// does Anni show the way now? then this is where she goes
    pub fn leads(&self) -> Option<Vec3> {
        if !self.c.friend.on || self.g.place.kind != 0 || self.g.fast || self.g.drive.is_some() { return None; }
        match (self.s.walk, self.c.part) { (S_GO, 1) | (S_DOUC, 3) => self.c.goal, _ => None }
    }
    /// she walks a few metres in front, and waits and looks back when the person is far behind
    fn lead(&mut self, f: &mut Friend, to: Vec3, dt: f32) {
        let me = self.g.pos;
        let fl = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
        if fl(self.c.lead_to, to) > 1.0 || self.c.lead.is_empty() && fl(f.pos, to) > 14.0 {
            self.c.lead_to = to;
            self.c.stuck = 0.0;
            let mut v = self.g.place.route(f.pos, to, false);
            // not back to a point that is already behind her
            while v.len() > 1 && { let (a, b) = (v[v.len() - 1], v[v.len() - 2]); fl(f.pos, b) <= fl(a, b) + 0.5 } { v.pop(); }
            let long: f32 = fl(f.pos, v[v.len() - 1]) + v.windows(2).map(|w| fl(w[0], w[1])).sum::<f32>();
            if fl(f.pos, to) < 40.0 && long > fl(f.pos, to) * 2.2 { v = vec![to]; }
            self.c.lead = v;
        }
        while self.c.lead.last().map_or(false, |p| fl(*p, f.pos) < if self.c.lead.len() > 1 { 1.2 } else { 0.5 }) { self.c.lead.pop(); self.c.stuck = 0.0; }
        // a bird must not be frightened: she stops before it
        let end = self.s.walk == S_GO && fl(f.pos, to) < 12.0;
        let gap = fl(f.pos, me);
        // is the person in front of her? then she has to hurry
        let ahead = self.c.lead.last().map_or(false, |p| fl(*p, me) + 0.5 < fl(*p, f.pos)) || fl(me, to) + 1.5 < fl(f.pos, to);
        let top = if end || self.c.lead.is_empty() { 0.0 }
            else if ahead { (self.g.speed * 1.35).max(3.2) }
            else if gap > 9.0 { 0.0 }
            else if gap < 4.5 { (self.g.speed * 1.3).max(2.2) }
            else { (self.g.speed * 1.02).max(1.1) };
        f.speed += (top - f.speed) * (dt * 5.0).min(1.0);
        if let (Some(p), true) = (self.c.lead.last().copied(), f.speed > 0.05) {
            let v = vec3(p.x - f.pos.x, 0.0, p.z - f.pos.z);
            let mut q = f.pos + v.normalize_or_zero() * (f.speed * dt).min(v.length());
            // round trees and rocks; if that does not help for two seconds she goes straight on
            if self.c.stuck < 2.0 { if self.g.place.push_out(&mut q, 0.30) { let side = vec3(-v.z, 0.0, v.x).normalize_or_zero(); q += side * f.speed * dt * 0.7; } }
            let w = vec3(q.x - me.x, 0.0, q.z - me.z);
            if w.length() < 0.75 { q += w.normalize_or_zero() * (0.75 - w.length()); }
            let on = fl(f.pos, p) - fl(q, p);
            self.c.stuck = if on < f.speed * dt * 0.3 { self.c.stuck + dt } else if self.c.stuck >= 2.0 { self.c.stuck + dt } else { 0.0 };
            if self.c.stuck > 3.5 { self.c.stuck = 0.0; }
            f.walk += fl(q, f.pos) * 2.6;
            f.pos = vec3(q.x, f.pos.y, q.z);
            f.yaw += wrap(Outing::yaw_to(v) - f.yaw) * (dt * 7.0).min(1.0);
        }
    }
    fn friend(&mut self, dt: f32) {
        let me = self.g.pos;
        let w = self.s.walk;
        if self.g.place.kind != 0 || self.g.drive.is_some() && w >= DONE { self.c.friend.on = false; return; }
        let mut f = std::mem::replace(&mut self.c.friend, Friend { on: true, ..Friend::new() });
        if f.on {
            let side = if (S_MODEL..=S_FREE).contains(&w) { Some(on_floor(SIDE[w as usize - 1])) } else if w == 0 { Some(on_floor(vec3(-1.2, 0.0, 4.7))) } else { None };
            let d = Outing::dir(self.g.body_yaw, 0.0);
            let r = vec3(-d.z, 0.0, d.x);
            let want = side.unwrap_or(me + r * 1.5 - d * 0.9);
            let v = vec3(want.x - f.pos.x, 0.0, want.z - f.pos.z);
            let l = v.length();
            // after the first visit she stays where she is until nobody sees her
            let way = self.leads().filter(|_| f.pos.distance(me) < 32.0);
            if way.is_none() { self.c.lead.clear(); self.c.lead_to = Vec3::ZERO; }
            if let Some(to) = way { self.lead(&mut f, to, dt); }
            else if w >= DONE { f.speed *= 1.0 - (dt * 6.0).min(1.0); if f.pos.distance(me) > 26.0 { f.on = false; } }
            else if l > 24.0 || self.g.fast || self.g.drive.is_some() { f.pos = vec3(want.x, self.g.floor(want.x, want.z), want.z); f.speed = 0.0; }
            else {
                let go = if side.is_some() { l > 0.15 } else { l > 1.1 || f.speed > 0.3 && l > 0.45 };
                let top = if side.is_some() { 1.7f32.min(l * 2.5 + 0.2) } else { (self.g.speed * 1.05).max(1.0) + (l - 2.5).max(0.0) * 1.2 };
                f.speed += (if go { top } else { 0.0 } - f.speed) * (dt * 7.0).min(1.0);
                if f.speed > 0.05 && l > 0.05 {
                    let mut p = f.pos + v / l * (f.speed * dt).min(l);
                    self.g.place.push_out(&mut p, 0.30);
                    // not into the person
                    let q = vec3(p.x - me.x, 0.0, p.z - me.z);
                    if q.length() < 0.75 { p += q.normalize_or_zero() * (0.75 - q.length()); }
                    f.walk += vec2(p.x - f.pos.x, p.z - f.pos.z).length() * 2.6;
                    f.pos = p;
                    f.yaw += wrap(Outing::yaw_to(v) - f.yaw) * (dt * 8.0).min(1.0);
                }
            }
            if f.speed < 0.3 { let look = if self.g.crouch > 0.5 || self.g.view != V::Walk { self.c.goal.unwrap_or(me) } else { me }; f.yaw += wrap(Outing::yaw_to(look - f.pos) - f.yaw) * (dt * 4.0).min(1.0); }
            let y = self.g.floor(f.pos.x, f.pos.z);
            f.pos.y += (y - f.pos.y) * (dt * 12.0).min(1.0);
            f.low += (if side.is_none() && w < DONE { self.g.crouch.max(self.g.flat) } else { 0.0 } - f.low) * (dt * 5.0).min(1.0);
        }
        self.c.friend = f;
    }
    pub fn busy(&self) -> bool { self.c.friend.on }

    // ------------------------------------------------ the ride with Nam
    /// E at Nam's jeep asks first
    pub fn lift_here(&self) -> Option<usize> {
        let first = self.g.cars.iter().position(|c| c.kind == 1)?;
        if !self.g.is_night() && self.g.drive.is_none() && self.g.with_nam(first) && self.g.usable() == Some(Use::Ride(first)) { Some(first) } else { None }
    }
    pub fn lift(&mut self) {
        let (w, ui) = (self.ui.w(), &self.ui);
        ui.veil(0.45);
        let (cw, x) = (1180.0, w * 0.5 - 590.0);
        ui.card(x, 240.0, cw, 660.0, 54.0, CREAM);
        self.face(NAM, x + 130.0, 360.0, 170.0);
        ui.text(self.who(NAM), x + 250.0, 335.0, 30.0, Color::new(0.56, 0.38, 0.14, 1.0), true);
        ui.para(self.two(["I drive, and you have time to look. I stop at good places, tell you about the animals that are there, and you take photos from your seat.", "Chú lái xe, còn bạn có thời gian để nhìn. Chú dừng ở những chỗ tốt, kể về các con vật đang ở đó, còn bạn chụp ảnh ngay từ ghế."]), x + 250.0, 385.0, cw - 320.0, 31.0, INK, false, 4);
        let k = |c| is_key_pressed(c) && self.st > 0.3;
        // the first ride costs nothing, so everybody knows what it is like
        let gift = self.s.tips & (1 << 20) == 0;
        let paid = self.c.paid && !gift;
        let (with, alone) = if gift || paid { (0, 0) } else { (FARE_JEEP, FARE_SELF) };
        ui.i_coin(x + 284.0, 520.0, 40.0);
        let have = if paid { self.two(["Already paid: we go on.", "Đã trả xu rồi: mình đi tiếp."]).to_string() } else if gift { self.two(["Your first ride is a gift.", "Chuyến đi đầu tiên là quà tặng."]).to_string() } else { format!("{}   {}", self.s.coins, if self.s.coins < alone { self.two(["Too few coins. Scooter and bicycle (B) cost nothing.", "Chưa đủ xu. Xe máy và xe đạp (B) không mất tiền."]) } else { self.two(["your coins", "xu của bạn"]) }) };
        ui.text(&have, x + 316.0, 531.0, 29.0, INK, true);
        let price = |p: i32| if p > 0 { format!("   ·   {p} {}", self.two(["coins", "xu"])) } else { String::new() };
        let grey = Color::new(0.88, 0.89, 0.84, 1.0);
        let ok = |p: i32, c: Color| if self.s.coins >= p { c } else { grey };
        let a_ = ui.pill(x + 60.0, 560.0, cw - 120.0, 92.0, &format!("{}{}", self.drv(["{} drives and shows me good places", "{} lái và chỉ cho tôi những chỗ hay"]), price(with)), ok(with, SUN), 36.0) || k(KeyCode::Enter);
        let t_ = ui.pill(x + 60.0, 668.0, cw - 120.0, 88.0, &format!("{}{}", self.drv(["{} drives me to a place on the map", "{} chở tôi đến một nơi trên bản đồ"]), price(with)), ok(with, Color::new(0.99, 0.90, 0.62, 1.0)), 34.0);
        let b_ = ui.pill(x + 60.0, 776.0, 740.0, 84.0, &format!("{}{}", self.drv(["I drive, {} waits", "Tôi tự lái, {} chờ"]), price(alone)), ok(alone, Color::new(0.82, 0.93, 0.95, 1.0)), 33.0);
        let c_ = ui.pill(x + 820.0, 776.0, cw - 880.0, 84.0, self.tr("back"), Color::new(0.92, 0.94, 0.88, 1.0), 33.0) || k(KeyCode::Escape);
        ui.first.set(Some((w * 0.5, 606.0)));
        self.how_line();
        if !(a_ || b_ || c_ || t_) { return; }
        self.au.play("click", 0.5);
        if !c_ { if !self.pay_for(if b_ { alone } else { with }) { return; } self.s.tips |= 1 << 20; self.c.paid = !b_; self.keep(); }
        self.go(Scr::Play);
        if c_ { return; }
        let Some(i) = self.g.cars.iter().position(|c| c.kind == 1) else { return };
        self.g.drive = Some(i);
        self.g.bike = false;
        self.g.yaw = self.g.cars[i].yaw;
        self.g.pos = self.g.cars[i].pos;
        self.au.play("bell", 0.4);
        self.g.taxi = t_;
        if t_ { self.g.driver = true; self.g.pilot = None; self.c.hold = false; self.saw_map = true; self.go(Scr::Map); self.from = Scr::Play; }
        if a_ { self.board(i); }
    }
    /// who drives now
    fn guide(&self) -> u8 { if self.g.afloat() { RAU } else { NAM } }
    fn say_line(&mut self, n: &'static str, b: &'static str) {
        let k = self.g.place.kind;
        let n = match n { "n1" => match k { 1 | 9 => "n1_1", 3 => "n1_3", 4 => "n1_4", 5 => "n1_5", 6 => "n1_6", 7 => "n1_7", 8 => "n1_8", 10 => "n1_10", _ => "n1" }, _ if guide::wood(k) => n, "n3" => "n3g", "n4" => "n4g", "n5" => "n5g", "n8" => "n8g", _ => n };
        self.tell(if self.g.afloat() { b } else { n });
    }
    pub fn board(&mut self, i: usize) {
        let k = self.g.place.kind;
        let me = self.g.cars[i].pos;
        let home = if self.g.afloat() { crate::hoian::berth(1) } else { me };
        let mut stops: Vec<Vec3> = match k {
            0 => [(-140.0, 258.0), (-8.0, 70.0), (60.0, 72.0), (275.0, 28.0), (105.0, 243.0)].into_iter().map(|(x, z)| vec3(x, 0.0, z)).collect(),
            _ if self.g.afloat() => { let n = crate::isle::isle().ring.len() as f32; [0.09f32, 0.19, 0.28, 0.38, 0.50, 0.62, 0.74, 0.86, 0.95].iter().map(|f| crate::isle::ring(f * n).0).collect() },
            _ => { let s = if me.z > 0.0 { -1.0 } else { 1.0 }; (1..6).map(|n| vec3(if k == 1 { 12.0 } else { me.x }, 0.0, me.z + s * 105.0 * n as f32)).filter(|p| p.z.abs() < 420.0).collect() }
        };
        stops.push(home);
        self.g.driver = true;
        self.g.pilot = None;
        self.c.tour = Some(Tour { stops, at: 0, halt: false, told: 0, wait: 0.0, ask: 0, seen: vec![], habs: vec![] });
        self.hush();
        self.say_line("n1", "b1");
        self.say_line("n2", "b2");
    }
    /// how to choose on a card: always written below it
    fn how_line(&self) {
        if crate::plat::touch() { return; }
        let (ui, tx) = (&self.ui, self.two(["Mouse: click     or     arrow keys: choose,  Enter: take it,  Esc: back", "Chuột: bấm     hoặc     phím mũi tên: chọn,  Enter: lấy,  Esc: quay lại"]));
        let tw = ui.width(tx, 26.0, true) + 60.0;
        ui.card(ui.w() * 0.5 - tw * 0.5, 940.0, tw, 60.0, 28.0, a(CREAM, 0.95));
        ui.mid(tx, ui.w() * 0.5, 979.0, 26.0, INK, true);
    }
    fn pay_for(&mut self, price: i32) -> bool {
        if price > self.s.coins { self.toast = (self.two(["Not enough coins. Every bird you name gives some.", "Chưa đủ xu. Mỗi con chim bạn gọi đúng tên đều cho xu."]).to_string(), 4.0); self.au.play("wrong", 0.4); self.go(Scr::Play); return false; }
        if price > 0 { self.s.coins -= price; self.au.play("coin", 0.6); self.keep(); }
        true
    }
    /// E at the steps of Hoi An: which boat is near?
    pub fn boat_here(&self) -> Option<usize> { match self.g.usable() { Some(Use::Ride(i)) if self.g.drive.is_none() && self.g.cars[i].kind > 1 => Some(i), _ => None } }
    /// the steps at the river: Rau's boat, or a basket boat to borrow
    pub fn boats(&mut self) {
        let (w, ui) = (self.ui.w(), &self.ui);
        ui.veil(0.45);
        let (cw, x) = (1180.0, w * 0.5 - 590.0);
        ui.card(x, 230.0, cw, 680.0, 54.0, CREAM);
        self.face(RAU, x + 130.0, 360.0, 170.0);
        ui.text(self.who(RAU), x + 250.0, 320.0, 30.0, Color::new(0.16, 0.42, 0.60, 1.0), true);
        ui.para(self.two(["Good morning! From the water you come close to the kingfishers and herons. I take you along in my boat and stop at good places, or you borrow a round basket boat and paddle yourself.", "Chào bạn! Từ mặt nước, bạn đến gần được bồng chanh và cò. Chú chở bạn bằng thuyền và dừng ở những chỗ tốt, hoặc bạn mượn một chiếc thuyền thúng rồi tự chèo."]), x + 250.0, 368.0, cw - 320.0, 30.0, INK, false, 5);
        ui.i_coin(x + 284.0, 530.0, 42.0);
        ui.text(&format!("{}", self.s.coins), x + 316.0, 541.0, 30.0, INK, true);
        // nobody stands at the river without a boat: who has too few coins works for it
        let poor = self.s.coins < FARE_BASKET;
        let k = |c| is_key_pressed(c) && self.st > 0.3;
        let price = |p: i32| format!("   ·   {p} {}", self.two(["coins", "xu"]));
        let a_ = ui.pill(x + 60.0, 570.0, cw - 120.0, 90.0, &if self.rau_waits() { self.two(["Go on with Rau   ·   already paid", "Đi tiếp với chú Rau   ·   đã trả xu"]).to_string() } else { format!("{}{}", self.two(["Rau takes me along the river", "Chú Rau chở tôi đi dọc sông"]), price(FARE_BOAT)) }, if self.rau_waits() || self.s.coins >= FARE_BOAT { SUN } else { Color::new(0.88, 0.89, 0.84, 1.0) }, 37.0) || k(KeyCode::Enter) || k(KeyCode::Key1);
        let b_ = ui.pill(x + 60.0, 676.0, cw - 120.0, 90.0, &if poor { self.two(["Borrow a basket boat today for nothing, and bring rubbish back", "Hôm nay mượn thuyền thúng miễn phí, nhớ vớt rác mang về"]).to_string() } else { format!("{}{}", self.two(["I borrow a basket boat and paddle", "Tôi mượn thuyền thúng và tự chèo"]), price(FARE_BASKET)) }, Color::new(0.99, 0.90, 0.62, 1.0), 35.0) || k(KeyCode::Key2);
        let c_ = ui.pill(x + 60.0, 782.0, cw - 120.0, 76.0, self.tr("back"), Color::new(0.92, 0.94, 0.88, 1.0), 32.0) || k(KeyCode::Escape);
        ui.first.set(Some((w * 0.5, 615.0)));
        self.how_line();
        if !(a_ || b_ || c_) { return; }
        self.au.play("click", 0.5);
        if c_ { self.go(Scr::Play); return; }
        self.take_boat(a_);
    }
    /// Rau brought you to the bank and waits there: the trip is already paid
    fn rau_waits(&self) -> bool { self.g.cars.iter().any(|c| c.kind == 3 && c.pos.distance(crate::hoian::berth(1)) > 12.0 && c.pos.distance(self.g.pos) < 14.0) }
    pub fn take_boat(&mut self, rau: bool) {
        let price = if rau && self.rau_waits() { 0 } else if rau { FARE_BOAT } else if self.s.coins < FARE_BASKET { 0 } else { FARE_BASKET };
        if !self.pay_for(price) { return; }
        self.go(Scr::Play);
        let Some(i) = self.g.cars.iter().position(|c| c.kind == if rau { 3 } else { 2 }) else { return };
        let b = crate::hoian::berth(rau as usize);
        if self.g.cars[i].pos.distance(self.g.pos) > 14.0 { self.g.cars[i].pos = b; self.g.cars[i].yaw = -1.6; }
        self.g.drive = Some(i);
        self.g.bike = false;
        self.g.view = V::Walk;
        self.g.yaw = self.g.cars[i].yaw;
        self.g.pos = self.g.cars[i].pos;
        self.keys_t = 10.0;
        if rau { self.board(i); } else { self.c.rent = true; self.toast = (self.two(["W: paddle.  A D: turn.  S: back.  E at the bank: get off.", "W: chèo tới.  A D: quay.  S: lùi.  E ở gần bờ: lên bờ."]).to_string(), 8.0); }
    }
    /// Nam drives to the place that was chosen on the map. Space: wait here, drive on
    pub fn taxi_step(&mut self, dt: f32, mut i: Input) -> Input {
        if self.g.drive.is_none() { self.g.driver = false; return i; }
        let v = self.g.speed;
        if (i.jump || self.f_new.contains(&41)) && self.g.pilot.is_some() { self.c.hold = !self.c.hold; self.au.play("click", 0.5); if !self.c.hold { self.view = V::Walk; } }
        i.jump = false;
        i.mv = Vec2::ZERO;
        if i.enter && v > 0.6 { i.enter = false; self.get_off = true; }
        if self.get_off && v < 0.5 { self.get_off = false; i.enter = true; }
        if i.enter { return i; }
        if self.c.hold || self.get_off || self.g.pilot.is_none() {
            i.mv.y = if v > 0.4 { -1.0 } else { 0.0 };
            if v <= 0.4 { let c = self.g.drive.unwrap(); self.g.cars[c].speed = 0.0; }
            return i;
        }
        let (p, there) = self.g.pilot_step(dt);
        i.mv = p.mv;
        if there { self.c.paid = false; self.g.pilot = None; self.toast = (self.two(["We are there. E: get off.  M: another place.", "Đến nơi rồi. E: xuống xe.  M: nơi khác."]).to_string(), 6.0); self.au.play("bell", 0.4); }
        i
    }
    pub fn tour_step(&mut self, dt: f32, mut i: Input) -> Input {
        let Some(mut t) = self.c.tour.take() else { return i };
        if self.g.drive.is_none() || !self.g.driver { self.g.driver = false; self.g.pilot = None; return i; }
        let v = self.g.speed;
        let space = i.jump || self.f_new.contains(&41);
        i.jump = false;
        i.mv = Vec2::ZERO;
        t.wait += dt;
        let over = t.at >= t.stops.len();
        // R: back to the start, from everywhere
        if (is_key_pressed(KeyCode::R) || self.f_new.contains(&44) || self.c.wish == 1) && !over && t.ask != 1 {
            let home = *t.stops.last().unwrap();
            t.ask = 1; t.stops = vec![home]; t.at = 0; t.halt = false; t.wait = 0.0; t.told |= 7; self.get_off = false; self.g.pilot = None; self.view = V::Walk;
            self.au.play("click", 0.5); self.hush();
            if self.g.afloat() { self.tell("b10"); } else { self.toast = (self.two(["We drive back to the start.", "Mình quay về chỗ xuất phát."]).to_string(), 4.0); }
        }
        // E in the boat: he brings you to the nearest bank; on the road he stops
        if (i.enter || self.f_new.contains(&45) || self.c.wish == 2) && self.g.afloat() && !over && t.ask != 2 && !matches!(self.g.usable(), Some(Use::Leave)) {
            match self.g.to_bank() {
                Some(p) => { t.ask = 2; t.halt = false; self.view = V::Walk; self.g.pilot = Some(Pilot::new(p)); self.au.play("click", 0.5); self.hush(); self.tell("b11"); }
                None => self.toast = (self.two(["No good place to step out here. Try again a little later.", "Chỗ này khó lên bờ. Lát nữa thử lại nhé."]).to_string(), 4.0),
            }
            i.enter = false;
        }
        self.c.wish = 0;
        if t.ask == 2 {
            i.enter = false;
            if space { t.ask = 0; t.halt = true; self.g.pilot = None; self.hush(); self.au.play("click", 0.5); }
            else if self.g.pilot.is_some() { let (p, there) = self.g.pilot_step(dt); i.mv = p.mv; if there { self.g.pilot = None; } }
            else if v > 0.5 { i.mv.y = -1.0; }
            else if matches!(self.g.usable(), Some(Use::Leave)) { self.g.pilot = None; i.enter = true; return i; }
            // a piece of rubbish floats here: take it along first
            else if matches!(self.g.usable(), Some(Use::Trash(_))) { i.enter = true; }
            else { t.ask = 0; t.halt = true; }
            self.c.tour = Some(t);
            return i;
        }
        // get off: first stop
        if i.enter && v > 0.6 { i.enter = false; self.get_off = true; t.halt = true; }
        if self.get_off && v < 0.5 { self.get_off = false; i.enter = true; }
        if i.enter { self.hush(); self.g.pilot = None; return i; }
        if space && !over { t.halt = !t.halt; t.wait = 0.0; self.g.pilot = None; self.au.play("click", 0.5); if !t.halt { self.hush(); self.view = V::Walk; } }
        if t.halt || over {
            i.mv.y = if v > 0.4 { -1.0 } else { 0.0 };
            if v <= 0.4 { let c = self.g.drive.unwrap(); self.g.cars[c].speed = 0.0; }
            if over { if self.quiet() && v < 0.4 { if t.told < 99 { t.told = 99; self.say_line("n9", "b9"); } else { self.c.paid = false; self.s.coins += 10; self.toast = (self.two(["+10 coins for a quiet ride", "+10 xu cho chuyến đi yên lặng"]).to_string(), 4.0); self.au.play("coin", 0.5); i.enter = true; self.g.pilot = None; return i; } } }
            else if v < 0.4 && self.quiet() && t.wait > 1.5 && self.view == V::Walk {
                // first the kind of place, then an animal that is really here
                let h = self.g.here();
                if !t.habs.contains(&h) { t.habs.push(h); self.about_hab(self.guide(), h); }
                else if t.wait > 2.5 && t.seen.len() < 40 {
                    let e = self.g.eye();
                    let b = (0..self.g.birds.len()).filter(|i| { let b = &self.g.birds[*i]; let d = b.pos.distance(e); b.state == State::Sit && d < 60.0 && !t.seen.contains(&b.sp) && self.g.place.clear(e, b.pos) }).min_by(|a, b| self.g.birds[*a].pos.distance(e).total_cmp(&self.g.birds[*b].pos.distance(e)));
                    match b {
                        Some(n) => { let sp = self.g.birds[n].sp; self.g.birds[n].spotted = 90.0; self.g.hold(n, 60.0); t.seen.push(sp); self.say_line("n7", "b7"); self.about_bird(self.guide(), sp); t.wait = -14.0; }
                        None => if t.told & 64 == 0 { t.told |= 64; self.say_line("n8", "b8"); t.wait = -20.0; },
                    }
                }
            }
        } else {
            if self.g.pilot.is_none() { let q = t.stops[t.at]; let p = self.g.plan(q.x, q.z); if p.len() < 2 { t.at += 1; } else { self.g.pilot = Some(Pilot::new(p)); } }
            if self.g.pilot.is_some() {
                let (p, there) = self.g.pilot_step(dt);
                i.mv = p.mv;
                if there { self.g.pilot = None; t.at += 1; t.halt = true; t.wait = 0.0; t.told &= !64; if t.at < t.stops.len() && t.told & 32 == 0 { t.told |= 32; self.say_line("n6", "b6"); } }
                // on the way: one thought after the other
                else if self.quiet() && t.wait > 9.0 { for (b, id) in [(1, ["n3", "b3"]), (2, ["n4", "b4"]), (4, ["n5", "b5"])] { if t.told & b == 0 { t.told |= b; self.say_line(id[0], id[1]); t.wait = 0.0; break; } } }
            }
        }
        self.c.tour = Some(t);
        i
    }

    // ------------------------------------------------ on the screen while you are outside
    /// the task of the first visit, where the mission is later
    pub fn task(&self) {
        let (w, ui) = (self.ui.w(), &self.ui);
        let k = self.s.walk;
        let tx = match (k, self.c.part) {
            (0, _) => ["Welcome to the wildlife centre", "Chào mừng đến trung tâm động vật hoang dã"],
            (S_MODEL, _) => ["Go to the small forest", "Đi đến khu rừng nhỏ"],
            (S_EARS, _) => ["Go to the listening wall", "Đi đến bức tường lắng nghe"],
            (S_CAGE, _) => ["Look at the empty cage", "Xem chiếc lồng trống"],
            (S_CAM, 0) => ["Go to the camera desk", "Đi đến bàn máy ảnh"],
            (S_CAM, _) => ["Take a photo of the wooden bird outside", "Chụp ảnh con chim gỗ ở bên ngoài"],
            (S_FREE, 0) => ["Go to the box of the bulbuls", "Đi đến hộp chim chào mào"],
            (S_FREE, _) => ["Open the box and let the birds fly", "Mở hộp cho chim bay đi"],
            (S_LISTEN, _) => ["Listen, and turn to the voice", "Lắng nghe và quay về phía tiếng chim"],
            (S_GO, _) => ["Follow Anni quietly to the bird", "Đi nhẹ nhàng theo Anni đến gần con chim"],
            (S_NEAR, _) => ["Go low, wait, and take a photo", "Cúi thấp, chờ, rồi chụp ảnh"],
            (S_DOUC, 3 | 0) => ["Follow Anni to the tall trees", "Đi theo Anni đến chỗ cây cao"],
            (S_DOUC, _) => ["Look up at the douc with the binoculars", "Nhìn lên con voọc bằng ống nhòm"],
            _ => ["Listen to Anni", "Nghe Anni nói"],
        };
        let (bw, x) = (560.0, w - 48.0 - 560.0);
        ui.card(x, 44.0, bw, 152.0, 30.0, a(CREAM, 0.95));
        self.face(ANNI, x + 54.0, 102.0, 84.0);
        let head = match self.c.goal { Some(p) if p.distance(self.g.pos) > 4.0 => format!("{}   {} m", self.two(["First visit", "Chuyến thăm đầu tiên"]), p.distance(self.g.pos).round()), _ => self.two(["First visit", "Chuyến thăm đầu tiên"]).to_string() };
        ui.text(&head, x + 112.0, 78.0, 23.0, PINE, true);
        ui.para(self.two(tx), x + 112.0, 110.0, bw - 130.0, 27.0, INK, true, 2);
        for i in 0..11 { ui.dot(x + 118.0 + i as f32 * 21.0, 177.0, if i + 1 == k { 7.5 } else { 5.0 }, if i < k { LEAF } else { a(INK, 0.16) }); }
        let s = self.two(if crate::plat::touch() { ["Touch: skip", "Chạm: bỏ qua"] } else { ["Backspace: skip", "Backspace: bỏ qua"] });
        ui.text(s, x + bw - ui.width(s, 19.0, false) - 22.0, 183.0, 19.0, SOFT, false);
        ui.hot(x, 34.0, bw, 172.0, 40);
    }
    /// sign over the goal, prompts for the box and for the jeep
    pub fn class_hud(&mut self, on: &dyn Fn(Vec3) -> Option<(f32, f32)>) {
        let w = self.ui.w();
        let touch = crate::plat::touch();
        if self.g.view == V::Walk {
            let ui = &self.ui;
            if self.s.walk < DONE { if let Some(p) = self.c.goal {
                // when she leads, the sign is over her head: just follow
                let p = if self.leads().is_some() { self.c.friend.pos } else { p };
                let up = if self.s.walk == S_DOUC && self.c.part != 3 { 0.7 } else if self.s.walk == S_GO && self.leads().is_some() { 1.9 } else if matches!(self.s.walk, S_GO | S_NEAR) { 0.6 } else if self.s.walk == S_CAM && self.c.part == 1 { 0.75 } else { 1.9 };
                if let Some((x, y)) = on(p + Vec3::Y * up) {
                    let (x, y) = (x.clamp(60.0, w - 60.0), y.clamp(240.0, 860.0) + (self.t * 3.0).sin() * 7.0);
                    ui.tri([(x - 28.0, y - 32.0), (x + 28.0, y - 32.0), (x, y + 8.0)], INK);
                    ui.tri([(x - 21.0, y - 28.0), (x + 21.0, y - 28.0), (x, y + 1.0)], SUN);
                } else {
                    // it is behind you
                    let rel = wrap(Outing::yaw_to(p - self.g.eye()) - self.g.yaw);
                    let (x, s) = if rel > 0.0 { (90.0, -1.0) } else { (w - 90.0, 1.0) };
                    ui.tri([(x - 20.0 * s, 480.0), (x - 20.0 * s, 560.0), (x + 34.0 * s, 520.0)], INK);
                    ui.tri([(x - 15.0 * s, 490.0), (x - 15.0 * s, 550.0), (x + 26.0 * s, 520.0)], SUN);
                }
            } }
            // later she waits at the school: the same sign, with her name
            if self.s.walk >= DONE && self.g.place.kind == 0 && !self.g.is_night() && !self.g.driver {
                if let Some(Goal::School(n)) = self.mission().map(|m| &m.what) { if *n != LESSON_TIDE && (*n != 2 || self.s.found() >= 15) {
                    let p = crate::view::porch();
                    let d = p.distance(self.g.pos);
                    if let (Some((x, y)), true) = (on(p + Vec3::Y * 1.75), d < 70.0) {
                        let (x, y) = (x.clamp(160.0, w - 160.0), y.clamp(330.0, 820.0) + (self.t * 3.0).sin() * 7.0);
                        let tx = if d < 12.0 && self.g.drive.is_some() { self.two(["Anni: get off and come to me", "Anni: xuống xe và lại đây nhé"]) } else if d < 12.0 { self.two(["Anni: come to me", "Anni: lại đây nhé"]) } else { self.two(["Your teacher Anni", "Cô giáo Anni"]) };
                        let bw = ui.width(tx, 28.0, true) + 110.0;
                        let bx = (x - bw * 0.5).clamp(30.0, w - bw - 30.0);
                        ui.card(bx, y - 118.0, bw, 72.0, 32.0, SUN);
                        self.face(ANNI, bx + 42.0, y - 82.0, 56.0);
                        ui.text(tx, bx + 84.0, y - 72.0, 28.0, INK, true);
                        ui.tri([(x - 28.0, y - 38.0), (x + 28.0, y - 38.0), (x, y + 2.0)], INK);
                        ui.tri([(x - 21.0, y - 34.0), (x + 21.0, y - 34.0), (x, y - 5.0)], SUN);
                        // a ring round her that grows and fades
                        if let (Some((cx, cy)), Some((_, fy))) = (on(p + Vec3::Y * 0.8), on(p)) { let k = (self.t * 0.8).fract(); let r = ((fy - cy).abs() * 1.35).clamp(24.0, 260.0); ui.arc(cx, cy, r * (0.9 + 0.35 * k), 7.0, 0.0, 6.2832, a(SUN, 1.0 - k)); ui.arc(cx, cy, r * 0.9, 6.0, 0.0, 6.2832, a(SUN, 0.9)); }
                    } else if d < 70.0 {
                        let rel = wrap(Outing::yaw_to(p - self.g.eye()) - self.g.yaw);
                        let (x, s) = if rel > 0.0 { (90.0, -1.0) } else { (w - 90.0, 1.0) };
                        ui.tri([(x - 20.0 * s, 480.0), (x - 20.0 * s, 560.0), (x + 34.0 * s, 520.0)], INK);
                        ui.tri([(x - 15.0 * s, 490.0), (x - 15.0 * s, 550.0), (x + 26.0 * s, 520.0)], SUN);
                    }
                } }
            }
            let prompt = if self.s.walk == S_FREE && self.c.part == 1 && self.g.pos.distance(on_floor(THING[4])) < 2.6 { Some((self.two(["Open the box", "Mở hộp"]), 20, "E")) }
                else if self.g.driver && self.c.tour.is_none() && self.g.pilot.is_some() { Some((self.two(if self.c.hold { ["Drive on", "Đi tiếp"] } else { ["Stop here", "Dừng ở đây"] }), 41, "")) }
                else if let Some(t) = &self.c.tour { if t.at < t.stops.len() { Some((self.two(if t.halt { ["Drive on", "Đi tiếp"] } else { ["Stop here", "Dừng ở đây"] }), 41, "")) } else { None } } else { None };
            if let Some((tx, hot, key)) = prompt {
                let kw = if key.is_empty() { 140.0 } else { 54.0 };
                let bw = ui.width(tx, 33.0, true) + kw + 78.0;
                let (x, y) = if hot == 41 && !touch { (w - 48.0 - bw, if self.c.tour.is_some() { 972.0 } else { 808.0 }) } else { (w * 0.5 - bw * 0.5, 610.0) };
                ui.card(x, y, bw, 78.0, 34.0, a(CREAM, 0.97));
                ui.rr(x + 16.0, y + 13.0, kw, 52.0, 14.0, SUN);
                ui.mid(if touch { "!" } else if key.is_empty() { self.two(["Space", "Cách"]) } else { key }, x + 16.0 + kw * 0.5, y + 51.0, 31.0, INK, true);
                ui.text(tx, x + kw + 38.0, y + 51.0, 33.0, INK, true);
                ui.hot(x - 20.0, y - 20.0, bw + 40.0, 118.0, hot);
                // more to ask the guide for: back to the start, or out here
                if let (41, Some(t)) = (hot, &self.c.tour) {
                    let boat = self.g.afloat();
                    let more = [("E", if boat { ["Drop me at the bank", "Cho tôi lên bờ"] } else { ["Get off here", "Cho tôi xuống đây"] }, 45, t.ask == 2), ("R", if boat { ["Back to the steps", "Quay về bến"] } else { ["Back to the start", "Quay về chỗ đầu"] }, 44, t.ask == 1)];
                    for (n, (key, tx, hot, on)) in more.into_iter().enumerate() {
                        let tx = self.two(tx);
                        let bw = ui.width(tx, 29.0, true) + 104.0;
                        let (x, y) = if touch { (w - 48.0 - bw, 250.0 + n as f32 * 92.0) } else { (w - 48.0 - bw, 888.0 - n as f32 * 80.0) };
                        ui.card(x, y, bw, 68.0, 30.0, if on { SUN } else { a(CREAM, 0.95) });
                        ui.rr(x + 14.0, y + 11.0, 48.0, 46.0, 13.0, if on { CREAM } else { SUN });
                        ui.mid(key, x + 38.0, y + 44.0, 28.0, INK, true);
                        ui.text(tx, x + 78.0, y + 44.0, 29.0, INK, true);
                        ui.hot(x - 10.0, y - 8.0, bw + 20.0, 84.0, hot);
                    }
                }
            }
            // Anni is always there to ask
            if self.s.walk >= DONE && self.c.now.is_none() && self.s.help {
                let (x, y) = if touch { (w - 110.0, 470.0) } else { (96.0, 228.0) };
                let who = if self.g.driver { self.guide() } else { ANNI };
                self.face(who, x, y, 74.0);
                ui.hot(x - 60.0, y - 60.0, 120.0, 120.0, 42);
                if !touch { let tx = self.two(["H: what is this?", "H: đây là gì?"]); ui.rr(x + 44.0, y - 21.0, ui.width(tx, 23.0, true) + 30.0, 42.0, 20.0, a(CREAM, 0.88)); ui.text(tx, x + 59.0, y + 8.0, 23.0, INK, true); }
            }
        }
        if !(self.g.view == V::Camera && self.s.walk != S_CAM) { self.panel(); }
    }

    // ------------------------------------------------ screens
    /// before the first visit: with Anni, or alone
    pub fn welcome(&mut self) {
        let w = self.ui.w();
        self.ui.veil(0.20);
        let ui = &self.ui;
        let (cw, x) = (1300.0, w * 0.5 - 650.0);
        ui.card(x, 150.0, cw, 760.0, 54.0, a(CREAM, 0.97));
        if let Some(p) = self.thumbs.first() { ui.picture(p, x + 40.0, 190.0, 470.0, 420.0, CREAM); }
        self.face(ANNI, x + 470.0, 590.0, 170.0);
        ui.text(&format!("{}, {}!", self.tr("i1t"), self.s.name.trim()), x + 570.0, 250.0, 46.0, INK, true);
        let y = ui.para(self.two(["Your visit begins at a wildlife centre on Son Tra. Anni, the teacher, shows you five small things: how a forest is built, how to listen, why we only take photos, how the camera works, and four birds that may fly home today.", "Chuyến thăm bắt đầu ở một trung tâm động vật hoang dã tại Sơn Trà. Cô giáo Anni cho bạn xem năm thứ nhỏ: khu rừng có những tầng nào, lắng nghe ra sao, vì sao chúng ta chỉ chụp ảnh, máy ảnh hoạt động thế nào, và bốn con chim hôm nay được bay về rừng."]), x + 570.0, 315.0, 680.0, 29.0, INK, false, 8);
        ui.para(self.two(["Then she walks with you to your first wild bird. About 8 minutes. You can skip every part.", "Sau đó cô cùng bạn đi tìm con chim hoang dã đầu tiên. Khoảng 8 phút. Bạn có thể bỏ qua từng phần."]), x + 570.0, y + 22.0, 680.0, 29.0, SOFT, false, 4);
        let a_ = ui.pill(x + 40.0, 700.0, cw - 80.0, 92.0, self.two(["Start with Anni", "Bắt đầu cùng Anni"]), SUN, 42.0) || (self.st > 0.4 && is_key_pressed(KeyCode::Enter));
        let b_ = ui.pill(x + 40.0, 812.0, 600.0, 72.0, self.two(["Go outside alone", "Tự đi một mình"]), Color::new(0.92, 0.94, 0.88, 1.0), 30.0);
        let c_ = ui.pill(x + 660.0, 812.0, cw - 700.0, 72.0, self.two(["How it works", "Cách sử dụng"]), Color::new(0.82, 0.93, 0.95, 1.0), 30.0);
        if a_ { self.au.play("right", 0.5); self.enter_hall(); }
        else if b_ { self.au.play("click", 0.5); self.s.met = true; self.s.walk = DONE; self.keep(); self.go(Scr::Brief); }
        else if c_ { self.au.play("click", 0.5); self.go(Scr::Intro(0)); }
    }
    pub fn wall(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(0.70);
        let ids: Vec<usize> = WALL.iter().map(|id| SPECIES.iter().position(|s| s.id == *id).unwrap()).collect();
        let pics: Vec<_> = ids.iter().map(|i| self.photo(*i)).collect();
        let ui = &self.ui;
        let (heard, asked, pick) = self.c.ears;
        let all = heard.iter().all(|h| *h);
        ui.mid(self.two(["The listening wall", "Bức tường lắng nghe"]), w * 0.5, 120.0, 56.0, INK, true);
        ui.mid(self.two(if all { ["Who is calling now? Touch the picture.", "Ai đang kêu đây? Hãy chọn hình."] } else { ["Touch each picture and listen", "Chạm vào từng hình và lắng nghe"] }), w * 0.5, 176.0, 32.0, SOFT, true);
        let (gw, gap) = (500.0f32.min((w - 160.0) / 3.0), 30.0);
        let x0 = w * 0.5 - (gw * 3.0 + gap * 2.0) * 0.5;
        let mut hit = None;
        for (q, i) in ids.iter().enumerate() {
            let x = x0 + q as f32 * (gw + gap);
            let o = ui.hit(x, 220.0, gw, 560.0);
            let col = match pick { Some(p) if p == q => if q == asked { Color::new(0.74, 0.90, 0.60, 1.0) } else { Color::new(0.98, 0.80, 0.70, 1.0) }, _ => CREAM };
            ui.card(x - o as u8 as f32 * 5.0, 220.0, gw + o as u8 as f32 * 10.0, 560.0, 40.0, col);
            if let Some(p) = &pics[q] { ui.picture(p, x + 16.0, 236.0, gw - 32.0, 370.0, col); }
            let n = crate::lang::p(l, &SPECIES[*i].name);
            ui.mid(n, x + gw * 0.5, 660.0, (36.0 * (gw - 30.0) / ui.width(n, 36.0, true)).min(36.0), INK, true);
            ui.mid(SPECIES[*i].credit, x + gw * 0.5, 690.0, 18.0, SOFT, false);
            ui.icon(12, x + gw * 0.5, 735.0, 54.0);
            if heard[q] { ui.dot(x + gw - 40.0, 262.0, 20.0, LEAF); ui.tri([(x + gw - 49.0, 262.0), (x + gw - 41.0, 271.0), (x + gw - 29.0, 253.0)], CREAM); }
            if (o && ui.click || is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][q]) || self.c.robot && self.st > 1.0 && if all { q == asked && pick.is_none() } else { !heard[q] }) && self.st > 0.3 && hit.is_none() { hit = Some(q); }
        }
        let won = pick == Some(asked);
        let again = all && !won && ui.pill(w * 0.5 - 220.0, 810.0, 440.0, 76.0, self.two(["Listen again", "Nghe lại"]), Color::new(0.82, 0.93, 0.95, 1.0), 32.0);
        let next = won && (self.st > 1.6 || self.ui.click);
        ui.para(&SPECIES[ids[asked]].call_by.to_string(), w * 0.5 - 400.0, 1050.0, 800.0, 18.0, SOFT, false, 1);
        if is_key_pressed(KeyCode::Backspace) { self.part(2); self.go(Scr::Play); return; }
        if let Some(q) = hit { if !won {
            self.st = 0.31;
            if !all { self.c.ears.0[q] = true; for i in &ids { self.au.turn(SPECIES[*i].id, 0.0, 0.0); } self.au.play(WALL[q], 0.8); if self.c.ears.0.iter().all(|h| *h) { self.hint_t = -3.5; } }
            else { self.c.ears.2 = Some(q); self.au.play(if q == asked { "right" } else { "wrong" }, 0.6); if q == asked { self.st = 0.31; self.hush(); self.tell("l2"); } else { self.hint_t = -1.2; } }
        } }
        // the question plays by itself after the last voice
        if all && !won { let old = self.hint_t; self.hint_t += get_frame_time().min(0.1); if old < 0.0 && self.hint_t >= 0.0 || again { self.au.play(WALL[asked], 0.8); } }
        if next { self.part(2); self.go(Scr::Play); }
    }
    /// animals that should be asked again now
    pub fn due(&self) -> Vec<usize> { let mut v: Vec<usize> = (0..SPECIES.len()).filter(|i| self.s.know[*i].n > 0 && self.s.know[*i].due <= self.s.clock).collect(); v.sort_by(|a, b| self.s.know[*a].due.total_cmp(&self.s.know[*b].due)); v }
    pub fn known(&self) -> usize { self.s.know.iter().filter(|k| k.n >= 2).count() }
    pub fn start_ask(&mut self) {
        let mut v = self.due();
        v.truncate(5);
        self.c.ask = Some(Ask { list: v, i: 0, names: vec![], pick: None, right: 0 });
        self.go(Scr::Remember);
    }
    pub fn remember(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = self.two(["Remember", "Ôn lại"]);
        self.top(title, 1);
        if self.scr != Scr::Remember { self.c.ask = None; return; }
        let Some(mut k) = self.c.ask.take() else { self.go(Scr::Pause); return };
        let ui = &self.ui;
        if k.i >= k.list.len() {
            ui.card(w * 0.5 - 560.0, 260.0, 1120.0, 440.0, 50.0, CREAM);
            self.face(ANNI, w * 0.5, 370.0, 150.0);
            let tx = if k.list.is_empty() { if self.s.know.iter().any(|q| q.n > 0) { self.two(["Nothing to ask right now. Go outside, and come back later: what you ask again after some time stays in your mind.", "Bây giờ chưa có gì để hỏi. Hãy ra ngoài và quay lại sau: điều được hỏi lại sau một thời gian sẽ ở lại trong đầu bạn."]) } else { self.two(["Take your first photos. After some time I will ask you their names here.", "Hãy chụp những bức ảnh đầu tiên. Sau một thời gian, mình sẽ hỏi tên chúng ở đây."]) }.to_string() }
                else { format!("{} / {}   +{}", k.right, k.list.len(), k.right * 2) };
            if k.list.is_empty() { ui.para(&tx, w * 0.5 - 480.0, 500.0, 960.0, 33.0, INK, true, 4); } else { ui.mid(&tx, w * 0.5, 530.0, 60.0, INK, true); ui.mid(self.two(["I ask the others again soon.", "Những loài còn lại mình sẽ hỏi lại sớm."]), w * 0.5, 590.0, 30.0, SOFT, false); }
            self.c.ask = Some(k);
            return;
        }
        let sp = k.list[k.i];
        if k.names.is_empty() { k.names = vec![0, 1, 2, 3]; for i in (1..4).rev() { let j = self.g.rng.u() as usize % (i + 1); k.names.swap(i, j); } }
        let pic = self.photo(sp);
        let ui = &self.ui;
        let s = &SPECIES[sp];
        let x0 = w * 0.5 - 840.0f32.min(w * 0.5 - 40.0);
        ui.card(x0, 170.0, 900.0, 700.0, 44.0, CREAM);
        if let Some(p) = &pic { ui.picture(p, x0 + 18.0, 188.0, 864.0, 576.0, CREAM); }
        ui.text(s.credit, x0 + 30.0, 800.0, 21.0, SOFT, false);
        ui.text(&format!("{} / {}", k.i + 1, k.list.len()), x0 + 30.0, 846.0, 30.0, INK, true);
        let x = x0 + 940.0;
        let bw = (w - 40.0 - x).min(740.0);
        ui.text(self.tr("which"), x, 220.0, 46.0, INK, true);
        let mut pick = None;
        for (i, n) in k.names.iter().enumerate() {
            let t_ = if *n == 0 { crate::lang::p(l, &s.name) } else { let q = &s.alt[*n - 1]; crate::lang::p(l, &[q[0], q[1]]) };
            let c = match k.pick { None => CREAM, Some(p) => if *n == 0 { Color::new(0.74, 0.90, 0.60, 1.0) } else if p == i { Color::new(0.98, 0.80, 0.70, 1.0) } else { a(CREAM, 0.7) } };
            let y = 256.0 + i as f32 * 104.0;
            let z = (36.0 * (bw - 130.0) / ui.width(t_, 36.0, true)).min(36.0);
            if ui.pill(x, y, bw, 90.0, "", c, 36.0) || is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4][i]) && self.st > 0.3 { pick = Some(i); }
            ui.dot(x + 50.0, y + 45.0, 27.0, a(TURQ, 0.22)); ui.mid(&(i + 1).to_string(), x + 50.0, y + 57.0, 32.0, INK, true);
            ui.text(t_, x + 96.0, y + 57.0, z, INK, true);
        }
        let mut next = false;
        if let Some(p) = k.pick {
            let ok = k.names[p] == 0;
            ui.card(x, 680.0, bw, 190.0, 36.0, CREAM);
            ui.text(if ok { self.tr("yes") } else { crate::lang::p(l, &s.name) }, x + 30.0, 728.0, 36.0, if ok { LEAF } else { INK }, true);
            ui.para(crate::lang::p(l, &s.look), x + 30.0, 768.0, bw - 60.0, 26.0, INK, false, 3);
            next = ui.pill(x, 890.0, bw, 84.0, self.tr("next"), SUN, 38.0) || self.st > 0.4 && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space));
        } else if let Some(p) = pick {
            k.pick = Some(p);
            self.st = 0.31;
            let now = self.s.clock;
            if k.names[p] == 0 { let old = self.s.know[sp].n; self.s.know[sp].right(now); if self.s.know[sp].n > old { self.c.visit.better.push(sp); } self.s.coins += 2; k.right += 1; self.au.play("right", 0.6); } else { self.s.know[sp].wrong(now); self.au.play("wrong", 0.5); }
            self.keep();
        }
        if next { k.i += 1; k.pick = None; k.names.clear(); self.st = 0.0; self.au.play("click", 0.4); }
        self.c.ask = Some(k);
    }
    /// what this visit brought
    pub fn summary(&mut self) {
        let w = self.ui.w();
        let title = self.two(["This visit", "Chuyến đi này"]);
        self.top(title, 1);
        if self.scr != Scr::Summary { return; }
        let ui = &self.ui;
        let v = &self.c.visit;
        let n = self.due().len();
        let (new, better) = (v.new.clone(), v.better.clone());
        let cells = [(v.photos.to_string(), ["photos with a name", "ảnh có tên"]), (new.len().to_string(), ["new animals", "loài mới"]), (v.alone.to_string(), ["named without help", "gọi tên không cần giúp"]), (format!("{} / {}", self.known(), SPECIES.len()), ["known so far", "đã biết"]), (self.s.know.iter().filter(|k| k.n == 3).count().to_string(), ["known well", "biết rõ"])];
        let bw = (w - 120.0 - 4.0 * 20.0) / 5.0;
        for (i, (a_, b_)) in cells.iter().enumerate() {
            let x = 60.0 + i as f32 * (bw + 20.0);
            ui.card(x, 170.0, bw, 190.0, 36.0, CREAM);
            ui.mid(a_, x + bw * 0.5, 265.0, 64.0, TURQ_D, true);
            let t_ = self.two(*b_);
            ui.mid(t_, x + bw * 0.5, 320.0, (28.0 * (bw - 30.0) / ui.width(t_, 28.0, true)).min(28.0), SOFT, true);
        }
        let mut show = new; for b in better { if !show.contains(&b) { show.push(b); } }
        let mut open = None;
        let gw = (w - 120.0 - 7.0 * 16.0) / 8.0;
        for (q, i) in show.iter().take(8).enumerate() { if self.cell(*i, 60.0 + q as f32 * (gw + 16.0), 390.0, gw, 280.0) { open = Some(*i); } }
        let ui = &self.ui;
        if show.is_empty() { ui.mid(self.two(["No new name yet. Listening and waiting is part of it.", "Chưa có tên mới. Lắng nghe và chờ đợi cũng là một phần của chuyến đi."]), w * 0.5, 540.0, 34.0, SOFT, true); }
        ui.card(60.0, 700.0, w - 120.0, 190.0, 40.0, CREAM);
        self.face(ANNI, 165.0, 795.0, 140.0);
        ui.text(self.who(ANNI), 265.0, 752.0, 26.0, PINE, true);
        ui.para(crate::lang::p(self.s.lang, &line("s1").unwrap().t), 265.0, 800.0, w - 400.0, 32.0, INK, false, 3);
        let lab = format!("{} ({n})", self.two(["Remember", "Ôn lại"]));
        let r = ui.pill(60.0, 920.0, 520.0, 90.0, &lab, if n > 0 { SUN } else { Color::new(0.92, 0.94, 0.88, 1.0) }, 36.0);
        if let Some(i) = open { self.au.play("click", 0.5); self.back = Scr::Summary; self.res = None; self.go(Scr::Card(i, false)); }
        if r { self.au.play("click", 0.5); self.start_ask(); }
    }

    // ------------------------------------------------ the name of a photo, with clues
    /// names to choose from: the right one, its three doubles, and others of this place (number + 4)
    pub fn names_for(&mut self, sp: usize) -> Vec<usize> {
        let k = self.g.place.kind;
        let home = crate::hab::life(sp).home;
        let taken: Vec<&str> = SPECIES[sp].alt.iter().map(|q| q[0]).collect();
        let mut o: Vec<(f32, usize)> = (0..SPECIES.len()).filter(|i| *i != sp && SPECIES[*i].animal == SPECIES[sp].animal && SPECIES[*i].month[k].iter().any(|m| *m > 0.0) && !taken.contains(&SPECIES[*i].name[0])).map(|i| (if crate::hab::life(i).home.iter().any(|h| home.contains(h)) { 0.0 } else { 1.0 } + self.g.rng.f() * 0.5, i)).collect();
        o.sort_by(|a, b| a.0.total_cmp(&b.0));
        // the first ones stay longest
        let mut v = vec![0, 1, 2, 3];
        v.extend(o.iter().take(8).map(|x| x.1 + 4));
        v
    }
    /// take away names until so many are left; the order on the screen stays
    pub fn fewer(names: &mut Vec<usize>, order: &[usize], n: usize) { let keep: Vec<usize> = order.iter().copied().take(n).collect(); names.retain(|x| keep.contains(x)); }
    pub fn name_of(&self, sp: usize, n: usize) -> [&'static str; 2] { if n == 0 { SPECIES[sp].name } else if n < 4 { let q = &SPECIES[sp].alt[n - 1]; [q[0], q[1]] } else { SPECIES[n - 4].name } }
    pub fn clue(&mut self) {
        let Some(r) = &mut self.res else { return };
        if r.picked.is_some() || r.help + 1 >= CLUES.len() { return; }
        r.help += 1;
        let (order, n, k, sp) = (r.order.clone(), CLUES[r.help].0, r.help, r.shot.sp);
        Self::fewer(&mut r.names, &order, n);
        r.wrong.retain(|q| order[..n.min(order.len())].contains(q));
        self.au.play(if k == 2 && !SPECIES[sp].call.is_empty() { SPECIES[sp].id } else { "click" }, 0.7);
    }
    pub fn clue_text(&self, k: usize) -> String {
        let Some(r) = &self.res else { return String::new() };
        let (l, s) = (self.s.lang, &SPECIES[r.shot.sp]);
        match k {
            1 => format!("{}: {}", self.tr("habitat"), crate::hab::life(r.shot.sp).home.iter().map(|h| crate::lang::p(l, &crate::hab::info(*h).name)).collect::<Vec<_>>().join(crate::lang::comma(l))),
            2 => if s.call.is_empty() { format!("{}: {}", self.tr("size"), crate::lang::p(l, &s.size)) } else { self.two(["Listen: this is its voice.", "Hãy nghe: đây là tiếng của nó."]).to_string() },
            3 => { let t = crate::lang::p(l, &s.look); let c = t.find([',', '.', '、', '。', '，']).unwrap_or(t.len()); format!("{}: {}", self.tr("looks"), &t[..c]) }
            _ => { let t = crate::lang::p(l, &crate::hab::life(r.shot.sp).eats); format!("{}: {t}", self.tr("eats")) }
        }
    }
}

// ------------------------------------------------ tests: a robot with the same keys and the same rules
impl App {
    pub fn robot_keys(&mut self, dt: f32) -> Input {
        let mut i = Input::default();
        let (w, me) = (self.s.walk, self.g.pos);
        let aim = |a: &App, i: &mut Input, v: Vec3, k: f32| { let y = wrap(Outing::yaw_to(v) - a.g.look_yaw()); let p = v.normalize().y.asin() - a.g.look_pitch(); i.turn = vec2(y.clamp(-k * dt, k * dt), p.clamp(-k * dt, k * dt)); y.abs() < 0.03 && p.abs() < 0.03 };
        i.view = V::Walk;
        if let Some(t) = &self.c.tour {
            if t.halt && self.quiet() && t.wait > 8.0 && !t.seen.is_empty() || t.halt && t.wait > 70.0 { i.jump = true; }
            return i;
        }
        if w == S_CAM && self.c.part == 1 && self.quiet() {
            i.view = V::Camera; i.zoom = -1.0;
            let v = wooden() + Vec3::Y * 0.12 - self.g.eye();
            i.shoot = self.g.view == V::Camera && aim(self, &mut i, v, 2.0) && self.c.t > 2.0;
        } else if w == S_LISTEN && self.c.part == 2 {
            if let Some((_, p, _)) = self.call { aim(self, &mut i, p - self.g.eye(), 1.2); }
        } else if w == S_NEAR {
            if let Some(b) = self.walk_bird() {
                let p = self.g.aim_point(b);
                let d = p.distance(self.g.eye());
                i.crouch = true;
                let s = SPECIES[self.g.birds[b].sp].cm / 100.0;
                let far = s / 0.27 * self.g.zoom_range().1 / 24.0;
                if d > far || !self.g.place.clear(self.g.eye(), p) { aim(self, &mut i, p - self.g.eye(), 2.5); i.mv.y = 1.0; if self.g.stuck > 0.4 { i.mv.x = if (self.c.t * 0.3) as i32 % 2 == 0 { 1.0 } else { -1.0 }; } }
                else { i.view = V::Camera; i.zoom = 1.0; i.shoot = self.g.view == V::Camera && aim(self, &mut i, p - self.g.eye(), 1.0) && self.g.mm >= self.g.zoom_range().1 * 0.98; }
            }
        } else if w == S_DOUC && matches!(self.c.part, 1 | 2) {
            if let Some(p) = self.c.goal { i.view = V::Bino; aim(self, &mut i, p - self.g.eye(), 1.0); }
        } else if let Some(p) = self.c.goal {
            // far goals: along the way that the map shows
            // the robot does not know the way when Anni leads: it only goes after her
            let f = self.c.friend.pos;
            let led = self.leads().is_some();
            if led && f.distance(me) < 3.0 && p.distance(me) > 5.0 { return i; }
            let p = if led && p.distance(me) > 5.0 { f } else if p.distance(me) > 14.0 { self.gps.0.iter().rev().find(|q| q.distance(me) > 4.0).copied().unwrap_or(p) } else { p };
            let v = vec3(p.x - me.x, 0.0, p.z - me.z);
            aim(self, &mut i, v, 3.0);
            if v.length() > 0.4 && wrap(Outing::yaw_to(v) - self.g.yaw).abs() < 0.6 { i.mv.y = 1.0; }
            if self.g.stuck > 0.3 { i.mv.x = if (self.c.t * 0.3) as i32 % 2 == 0 { 1.0 } else { -1.0 }; }
        }
        self.view = i.view;
        i
    }
}
/// GUIDE=1: the first visit and a ride with Nam from the beginning to the end; PICS=folder keeps pictures of every step
pub async fn guide_test(a: &mut App) {
    let pics = std::env::var("PICS").ok();
    let dt = 0.05;
    for round in 0..std::env::var("GUIDE").ok().and_then(|v| v.parse().ok()).unwrap_or(1u32) {
        a.s = Save { lang: (round % 2) as usize, name: "Mai".into(), tips: 255, ..Save::new() };
        a.s.help = true;
        a.c = Class::new();
        a.c.robot = true;
        a.g.rng = crate::mesh::Rng(round * 7919 + 11);
        a.g.pos = a.g.place.start.0;
        a.g.hour = 6.6 + round as f32;
        a.enter_hall();
        let (mut last, mut time, mut shot) = ((99, 99), 0.0, String::new());
        let mut at = 0.0;
        while a.s.walk < DONE && time < 900.0 {
            time += dt;
            at += dt;
            if (a.s.walk, a.c.part) != last { last = (a.s.walk, a.c.part); at = 0.0; println!("round {round} {time:6.1} s  step {} part {}  at {:.0} {:.0}", last.0, last.1, a.g.pos.x, a.g.pos.z); }
            if at > 150.0 { println!("  STUCK in step {} part {} goal {:?} pos {:?}", a.s.walk, a.c.part, a.c.goal, a.g.pos); break; }
            match a.scr {
                Scr::Quiz => { let d = a.res.as_ref().map(|r| r.picked.is_some()); if a.st > 1.0 { if d == Some(false) { let i = a.res.as_ref().unwrap().names.iter().position(|n| *n == 0).unwrap(); println!("  photo of {} with {} stars, {} names", SPECIES[a.res.as_ref().unwrap().shot.sp].id, a.res.as_ref().unwrap().shot.stars, a.res.as_ref().unwrap().names.len()); a.answer(i); } else { a.res = None; a.go(Scr::Play); } } }
                Scr::Play | Scr::Ears => {}
                s => { println!("  other screen {s:?}"); a.go(Scr::Play); }
            }
            a.v.blind = true; a.frame(dt).await; a.v.blind = false;
            if let (Some(to), true) = (a.leads(), (at / dt) as i32 % 100 == 60) {
                let f = &a.c.friend;
                println!("    leads: Anni {:.0} m in front, she has {:.0} m to go, the person {:.0} m, speed {:.1}", f.pos.distance(a.g.pos), f.pos.distance(to), a.g.pos.distance(to), f.speed);
                if let Some(d) = &pics { if round == 0 { next_frame().await; a.frame(0.0).await; get_screen_data().export_png(&format!("{d}/lead_{}_{:03}.png", a.s.walk, at as i32)); } }
            }
            if let Some(d) = &pics { let k = format!("r{round}_{:02}_{}_{:?}", a.s.walk, a.c.part, a.g.view); if k != shot && at > 1.6 && round == 0 { shot = k.clone(); next_frame().await; a.frame(0.0).await; get_screen_data().export_png(&format!("{d}/{k}.png")); } }
            next_frame().await;
        }
        println!("round {round}: first visit {} after {time:.0} s, coins {}, known {}", if a.s.walk == DONE { "COMPLETE" } else { "NOT COMPLETE" }, a.s.coins, a.known());
        if std::env::var("NORIDE").is_ok() { continue; }
        // the ride
        a.hush();
        let i = a.g.cars.iter().position(|c| c.kind == 1).unwrap();
        a.g.pos = a.g.cars[i].pos; a.g.drive = Some(i);
        a.board(i);
        let (mut time, mut n, mut said, mut top) = (0.0, 99, 0, 0.0f32);
        let mut prev = String::new();
        while a.c.tour.is_some() && time < 1200.0 {
            time += dt;
            if let Some(t) = &a.c.tour { if t.at != n { n = t.at; println!("  ride {time:6.1} s  stop {} of {}  at {:.0} {:.0}", n, t.stops.len(), a.g.pos.x, a.g.pos.z); } }
            if let Some((t, _)) = &a.c.now { if t.voice != prev { prev = t.voice.clone(); said += 1; println!("    {}", prev); } }
            top = top.max(a.g.speed);
            if a.scr != Scr::Play { a.go(Scr::Play); }
            a.v.blind = true; a.frame(dt).await; a.v.blind = false;
            if let Some(d) = &pics { if round == 0 && ((time / dt) as i32 == 300 || (time / dt) as i32 == 900) { next_frame().await; a.frame(0.0).await; get_screen_data().export_png(&format!("{d}/ride{}.png", (time / dt) as i32)); } }
            next_frame().await;
        }
        println!("round {round}: ride {} after {time:.0} s, {said} texts, fastest {top:.1} m/s, out of the jeep {}", if a.c.tour.is_none() { "COMPLETE" } else { "NOT COMPLETE" }, a.g.drive.is_none());
    }
}
/// RIDES=1: one ride with Nam in every place
pub async fn rides_test(a: &mut App) {
    a.s = Save { lang: 0, name: "Mai".into(), tips: 255, walk: DONE, hint: HINTS, ..Save::new() };
    a.v.blind = true;
    for k in std::env::var("FIRST").ok().and_then(|v| v.parse().ok()).unwrap_or(0)..crate::place::NP {
        if k > 0 { a.travel(k).await; }
        a.go(Scr::Play);
        a.c.robot = true;
        a.g.hour = 8.0;
        let Some(i) = a.g.cars.iter().position(|c| c.kind == 1) else { println!("place {k}: no jeep"); continue };
        a.g.pos = a.g.cars[i].pos + vec3(1.0, 0.0, 1.0);
        a.g.drive = None;
        let asks = a.lift_here().is_some();
        a.g.pos = a.g.cars[i].pos; a.g.drive = Some(i);
        a.board(i);
        let n = a.c.tour.as_ref().unwrap().stops.len();
        let (mut time, mut far, mut birds, mut prev) = (0.0, 0.0f32, 0, String::new());
        let home = a.g.pos;
        while a.c.tour.is_some() && time < 1500.0 {
            time += 0.05; far = far.max(a.g.pos.distance(home));
            if let Some((t, _)) = &a.c.now { if t.voice != prev { prev = t.voice.clone(); if prev.starts_with("sn_") { birds += 1; } } }
            if a.scr != Scr::Play { a.go(Scr::Play); }
            a.frame(0.05).await;
            if (time * 20.0) as i32 % 20 == 0 { next_frame().await; }
        }
        println!("place {k}: asks {asks}, {n} stops, {} after {time:.0} s, up to {far:.0} m away, {birds} animals explained, back {:.0} m from the start", if a.c.tour.is_none() { "COMPLETE" } else { "NOT COMPLETE" }, a.g.pos.distance(home));
    }
}
/// OLD=1: somebody with older progress presses the big button: Anni must be there, and she must speak
pub async fn old_test(a: &mut App) {
    println!("loaded: place {} walk {} met {} mission {} coins {}", a.g.place.kind, a.s.walk, a.s.met, a.s.mis, a.s.coins);
    a.scr = Scr::Welcome;
    a.frame(0.02).await; next_frame().await;
    if let Ok(d) = std::env::var("PICS") { for s in [Scr::Title, Scr::Welcome] { a.scr = s; a.played = false; a.st = 2.0; a.frame(0.0).await; get_screen_data().export_png(&format!("{d}/old_{s:?}.png")); next_frame().await; } }
    a.enter_hall();
    for i in 0..60 { a.frame(0.05).await; next_frame().await; if i % 20 == 19 { println!("place {} screen {:?} step {} at {:?} Anni {} says {:?} voice {:?} s", a.g.place.kind, a.scr, a.s.walk, a.g.pos, a.c.friend.on, a.c.now.as_ref().map(|t| t.0.voice.clone()), a.au.voice_len()); } }
    println!("kept: mission {} coins {} met {}", a.s.mis, a.s.coins, a.s.met);
}
/// SEAT=1: the faults of 2 January 2027: stop a visit, Nam drives to a place, photos while he drives, drive alone, he waits
pub async fn seat_test(a: &mut App) {
    if std::env::var("SEAT").as_deref() == Ok("rau") { return rau_test(a).await; }
    a.s = Save { lang: 0, name: "Mai".into(), tips: 255, walk: DONE, met: true, mis: 5, coins: 260, hint: HINTS, ..Save::new() };
    a.go(Scr::Play);
    a.g.hour = 8.0;
    let start = a.g.pos;
    async fn run(a: &mut App, n: i32) { for i in 0..n { a.v.blind = true; if a.scr == Scr::Play { a.frame(0.05).await; } a.v.blind = false; if i % 20 == 0 { next_frame().await; } } }
    a.c.before = Some((0, start, a.g.yaw, 8.0));
    a.enter_hall();
    run(a, 60).await;
    println!("1 visit: step {}, mission {}, coins {}", a.s.walk, a.s.mis + 1, a.s.coins);
    a.end_visit();
    run(a, 10).await;
    println!("1 stopped: step {}, back {:.1} m from the old place, mission {}, coins {}", a.s.walk, a.g.pos.distance(start), a.s.mis + 1, a.s.coins);
    a.enter_hall(); run(a, 20).await; a.walk_to(S_CAGE); run(a, 10).await;
    let i = a.g.cars.iter().position(|c| c.kind == 1).unwrap();
    let home = a.g.nam.0;
    a.g.pos = a.g.cars[i].pos + vec3(1.4, 0.0, 0.0);
    println!("2 at the jeep: he asks {}", a.lift_here().is_some());
    a.g.drive = Some(i); a.g.driver = true; a.g.taxi = true; a.g.pos = a.g.cars[i].pos;
    a.fly_to(-8.0, 70.0);
    let (mut n, mut best, mut fast, mut far) = (0, 0.0f32, 0.0f32, 0.0f32);
    while a.g.pilot.is_some() && n < 9000 {
        run(a, 1).await; n += 1;
        fast = fast.max(a.g.speed); far = far.max(a.g.nam.0.distance(a.g.cars[i].pos));
        // now and then a look through the camera at the nearest animal
        if n % 40 == 0 {
            let e = a.g.eye();
            if let Some(b) = (0..a.g.birds.len()).filter(|b| a.g.place.clear(e, a.g.aim_point(*b))).min_by(|x, y| a.g.birds[*x].pos.distance(e).total_cmp(&a.g.birds[*y].pos.distance(e))) {
                let (y, p, v) = (a.g.yaw, a.g.pitch, a.g.view);
                let d = (a.g.aim_point(b) - e).normalize(); a.g.yaw = Outing::yaw_to(d); a.g.pitch = d.y.asin(); a.g.view = V::Camera; let mm = a.g.mm; a.g.mm = 300.0;
                let s = a.g.shoot(); if s.bird.is_some() { best = best.max(s.sharp); }
                a.g.yaw = y; a.g.pitch = p; a.g.view = v; a.g.mm = mm;
            }
        }
    }
    println!("2 ride: {} s, fastest {fast:.1} m/s, arrived {:.0} m from the goal, waiting step {:?}, Nam never further than {far:.1} m, best photo while driving {best:.2} sharp", n / 20, vec2(a.g.pos.x + 8.0, a.g.pos.z - 70.0).length(), a.c.paused);
    a.view = V::Camera; run(a, 3).await; println!("2 camera from the seat: {:?}", a.g.view); a.view = V::Walk;
    a.g.drive = None; a.g.driver = false; a.g.taxi = false; run(a, 5).await;
    println!("2 got off: Nam is {:.0} m from the jeep, {:.0} m from the school", a.g.nam.0.distance(a.g.cars[i].pos), a.g.nam.0.distance(home));
    a.g.drive = Some(i); a.fly_to(60.0, 72.0); let q = a.g.nam.0; n = 0;
    while a.g.pilot.is_some() && n < 9000 { run(a, 1).await; n += 1; if n == 30 { a.view = V::Camera; } if n == 34 { println!("3 alone, autopilot on: view {:?}", a.g.view); a.view = V::Walk; } }
    println!("3 drove alone: Nam still at his place {}, jeep {:.0} m away", a.g.nam.0 == q, a.g.cars[i].pos.distance(q));
    a.g.drive = None; a.g.pos = on_floor(vec3(0.0, 0.0, 2.0)); run(a, 5).await;
    println!("4 back in the hall: step {} waiting {:?}, jeep {:.0} m from Nam", a.s.walk, a.c.paused, a.g.cars[i].pos.distance(a.g.nam.0));
}
/// HUMAN=1: the whole journey from the first minute on with the keys of a person. Nobody is put anywhere: it walks, rows, looks, waits,
/// presses E, takes photos that can fail, answers, rests in the menu, travels. FROM=n begins at mission n; PICS=folder
pub async fn human_test(a: &mut App) {
    let dt = 0.05;
    let from: usize = std::env::var("FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let to: usize = std::env::var("TO").ok().and_then(|v| v.parse().ok()).unwrap_or(MISSIONS.len());
    let pics = std::env::var("PICS").ok();
    a.s = Save { lang: 0, name: "Mai".into(), tips: 0, walk: DONE, met: true, mis: from, coins: if from > 0 { 120 } else { 0 }, hint: if from > 0 { HINTS } else { 0 }, cam: from > 7, ..Save::new() };
    if from > 0 { for i in 0..14 { a.s.seen[i].0 = 1; } }
    if let Some(p) = MISSIONS.get(from).and_then(|m| m.place) { a.s.open[p] = true; }
    a.played = true;
    a.g.hour = 6.4;
    a.g.month = 0;
    a.g.fill();
    a.props();
    a.go(Scr::Play);
    a.bot = Some(Bot::new(7));
    a.v.blind = true;
    let (mut tick, mut all, mut rests) = (0u64, 0.0f32, 0);
    let mut lines = vec![];
    while a.s.mis < to.min(MISSIONS.len() - 1) {
        let n = a.s.mis;
        let m = &MISSIONS[n];
        let (mut time, mut still, mut last, mut bad, mut shot) = (0.0f32, 0.0f32, a.g.pos, 0.0f32, false);
        let (c0, r0) = (a.s.coins, a.bot.as_ref().unwrap().rep.clone());
        let mut note = String::new();
        rests = 0;
        let mut boat = false;
        let mut dry = 0.0f32;
        while a.s.mis == n && time < 2400.0 {
            tick += 1; time += dt; all += dt;
            if a.scr == Scr::Play {
                let mut t = crate::bot::Task { near: 1.6, ..Default::default() };
                let fits_now = |a: &App, i: usize| a.g.chance(i) > 0.0;
                // the other place: as with the button on the page of places
                if let Some(p) = m.place { if p != a.g.place.kind {
                    if !a.s.open[p] { note += " PLACE CLOSED"; a.s.open[p] = true; }
                    a.hush(); a.travel(p).await; a.scr = Scr::Play; a.g.hour = a.g.hour.clamp(6.0, 15.5); a.g.fill(); last = a.g.pos; boat = false;
                    a.bot = Some({ let mut b = Bot::new(7 + n as u32); b.rep = a.bot.take().unwrap().rep; b });
                } } else if matches!(m.what, Goal::Flight(_)) && a.g.place.kind != 0 { a.travel(0).await; a.scr = Scr::Play; a.bot = Some(Bot::new(9)); }
                let rest = |a: &mut App, h: f32| { a.s.clock += (h - a.g.hour).rem_euclid(24.0); a.g.hour = h; a.g.fill(); };
                let night = matches!(m.what, Goal::One(l) if l.contains(&"loris"));
                if night { if !a.g.is_night() { rest(a, 19.4); rests += 1; } }
                else if matches!(m.what, Goal::Dawn(_)) { if !(5.0..7.95).contains(&a.g.hour) { rest(a, 5.8); rests += 1; } }
                else if matches!(m.what, Goal::In(h, _) if h.contains(&Hab::Sand)) && crate::outing::tide(a.g.month, a.g.hour) > 0.2 { let h = crate::outing::low_at(a.g.month); rest(a, h); rests += 1; }
                else if a.g.hour > 17.9 || a.g.hour < 5.3 { rest(a, 5.8); rests += 1; }
                let all_sp = |a: &App, ok: &dyn Fn(usize) -> bool| (0..SPECIES.len()).filter(|i| ok(*i) && !a.s.mgot.contains(i) && fits_now(a, *i)).collect::<Vec<usize>>();
                let kind = a.g.place.kind;
                match &m.what {
                    Goal::School(2) if a.s.found() < 15 => { let s: Vec<u32> = a.s.seen.iter().map(|x| x.0).collect(); t.birds = Some(all_sp(a, &|i| s[i] == 0)); }
                    Goal::School(LESSON_TIDE) => { t.go = a.target(); t.near = 1.6; }
                    Goal::School(_) => { t.go = Some(Outing::door()); t.near = 3.4; }
                    Goal::Clock => { if time > 3.0 { a.go(Scr::Pause); a.g.hour = 15.4; a.g.fill(); a.clock_used(1); a.g.month = 1; a.g.fill(); a.clock_used(2); } }
                    Goal::Trash(_) | Goal::Snare(_) if kind == 0 => { let l = if matches!(m.what, Goal::Trash(_)) { &a.g.trash } else { &a.g.snares }; t.go = l.iter().copied().min_by(|x, y| x.distance(a.g.pos).total_cmp(&y.distance(a.g.pos))); t.near = 1.5; }
                    Goal::Spot(_) => t.bino = true,
                    Goal::Low => t.lie = true,
                    Goal::In(h, _) => { t.birds = Some(all_sp(a, &|i| h.iter().any(|q| crate::hab::fits(i, *q)))); t.habs = Some(h); }
                    Goal::One(l) => { let l: Vec<usize> = (0..SPECIES.len()).filter(|i| l.contains(&SPECIES[*i].id)).collect(); if !l.iter().any(|i| fits_now(a, *i)) { let (h, mo) = (a.g.hour, a.g.month); let i = l[0]; if SPECIES[i].month[kind][mo] <= 0.0 { a.g.month = (0..12).max_by(|x, y| SPECIES[i].month[kind][*x].total_cmp(&SPECIES[i].month[kind][*y])).unwrap(); } rest(a, if h < 12.0 { 15.4 } else { 5.8 }); rests += 1; } t.birds = Some(l); }
                    Goal::Flight(_) => { t.fly = true; }
                    Goal::Boat | Goal::Afloat(_) | Goal::Trash(_) => {
                        if !a.g.afloat() { t.go = Some(crate::hoian::port()); t.near = 2.4; }
                        else { boat = true; }
                    }
                    Goal::Species(_) | Goal::Dawn(_) => t.birds = Some(all_sp(a, &|_| true)),
                    _ => {}
                }
                // nobody of the wanted kinds is near for a long time: walk on and come back at another hour
                if t.birds.is_some() || t.fly { let have = a.g.birds.iter().any(|b| t.birds.as_ref().map_or(true, |l| l.contains(&b.sp)) && t.habs.map_or(true, |h| h.contains(&a.g.place.perches[b.perch].hab)) && (!t.fly || !matches!(b.state, State::Sit))); if have { dry = 0.0; } else { dry += dt; let w = &a.g.place.path; let k = (dry / 40.0) as usize * 37 + n * 11; t.go = Some(w[k % w.len()]); t.near = 3.0; if dry > 200.0 { dry = 0.0; rest(a, if a.g.hour < 11.0 { 15.4 } else { 5.8 }); rests += 1; } } }
                // own settings, as learned at the school
                let man = matches!(m.what, Goal::Manual(_) | Goal::Flight(_));
                if man && tick % 10 == 0 {
                    let sh = if matches!(m.what, Goal::Flight(_)) { 5 } else { 3 };
                    let mut best = (9e9f32, a.g.dial);
                    for ap in 3..9 { for iso in 0..9 { a.g.dial = Dial { manual: true, sh, ap, iso }; let o = a.g.over().abs() + iso as f32 * 0.02; if o < best.0 { best = (o, a.g.dial); } } }
                    a.g.dial = best.1;
                }
                else if !man { a.g.dial.manual = false; }
                a.c.land = false;
                if boat && a.g.afloat() { boat_hand(a, &mut t, m, dt); }
                // the task is on land: row to the side of the rice fields and get off
                else if a.g.afloat() && !a.g.driver {
                    let z = a.g.pos.z; let mut x = a.g.pos.x;
                    for _ in 0..200 { if crate::hoian::bank(x, z) > -0.5 { break; } x += 0.3; }
                    a.c.oar = Some((vec3(x + 1.0, 0.0, z), None)); a.c.land = true; t.hold = true;
                }
                a.bot.as_mut().unwrap().task = t;
                // the boatman waits: looked long enough, drive on (Space)
                if a.c.tour.as_ref().map_or(false, |t| t.halt && t.at < t.stops.len()) && still > 14.0 && tick % 40 == 0 { a.f_new.push(41); still = 0.0; }
                // does the person get on?
                if a.g.pos.distance(last) > 1.0 || a.g.view != V::Walk { last = a.g.pos; still = 0.0; } else { still += dt; bad = bad.max(still); }
                if let (Some(d), false) = (&pics, shot) { if time > 20.0 { shot = true; a.v.blind = false; a.frame(0.0).await; next_frame().await; a.frame(0.0).await; get_screen_data().export_png(&format!("{d}/h{:02}.png", n + 1)); a.v.blind = true; } }
            } else if a.scr == Scr::Boats { let rich = a.s.coins >= 45 && n % 2 == 1; a.take_boat(rich); note += if rich { " [Rau]" } else { " [basket]" }; }
            else if a.scr == Scr::Lift { a.scr = Scr::Play; a.g.pos += vec3(4.0, 0.0, 0.0); note += " [jeep asked]"; }
            else if matches!(a.scr, Scr::Places | Scr::Brief | Scr::Pause) { let s = a.scr; a.go(Scr::Play); if s == Scr::Places { a.g.pos.z -= a.g.pos.z.signum() * 22.0; note += " [edge]"; } }
            if std::env::var("TELL").is_ok() && tick % 200 == 0 { println!("   {time:.0} s {:?} at {:.0} {:.1} {:.0} yaw {:.1} speed {:.1} view {:?} afloat {} oar {:?} count {}", a.scr, a.g.pos.x, a.g.pos.y, a.g.pos.z, a.g.body_yaw, a.g.speed, a.g.view, a.g.afloat(), a.c.oar, a.mission_count()); }
            a.bot_t += dt;
            a.frame(dt).await;
            if tick % 8 == 0 { next_frame().await; }
        }
        let r = &a.bot.as_ref().unwrap().rep;
        let l = format!("{} {:2} {:28} {:5.0} s  photos {:2}, with a bird {:2}, coins {c0} -> {}, rested {rests}, longest stop {bad:.0} s{note}{}", if a.s.mis > n { "OK  " } else { "OPEN" }, n + 1, m.name[0], time, r.photos.saturating_sub(r0.photos), r.hits.saturating_sub(r0.hits), a.s.coins, if a.s.mis > n { String::new() } else { format!("   count {} at {:?} goal {:?}", a.mission_count(), a.g.pos, a.bot.as_ref().unwrap().task.go) });
        println!("{l}");
        lines.push(l);
        if a.s.mis == n { a.done = None; a.finished(); a.done = None; a.scr = Scr::Play; }
        for _ in 0..140 { if a.scr == Scr::Play { break; } a.bot_t += dt; a.frame(dt).await; if tick % 4 == 0 { next_frame().await; } tick += 1; }
        a.done = None; a.scr = Scr::Play;
    }
    let r = &a.bot.as_ref().unwrap().rep;
    println!("TOTAL {:.0} minutes, missions done {} of {}, found {} of {}, coins {}, names known {}, falls {}, stuck places {}", all / 60.0, lines.iter().filter(|l| l.starts_with("OK")).count(), lines.len(), a.s.found(), SPECIES.len(), a.s.coins, a.known(), r.falls, r.stuck.len());
}
/// how a person moves the boat in the long test
fn boat_hand(a: &mut App, t: &mut crate::bot::Task, m: &Mission, _dt: f32) {
    // the robot of the boat works through the same keys
    let g = &a.g;
    let goal = match m.what {
        Goal::Trash(_) => g.trash.iter().copied().min_by(|x, y| x.distance(g.pos).total_cmp(&y.distance(g.pos))),
        Goal::Boat => Some(vec3(crate::hoian::rv(240.0), 0.0, 240.0)),
        _ => None,
    };
    a.c.oar = match goal {
        Some(q) => { let q = if (q.z - g.pos.z).abs() > 14.0 { let z = g.pos.z + 12.0 * (q.z - g.pos.z).signum(); vec3(crate::hoian::rv(z), 0.0, z) } else { q }; Some((q, None)) }
        None => {
            let mgot = &a.s.mgot;
            let b = (0..g.birds.len()).filter(|i| { let b = &g.birds[*i]; matches!(b.state, State::Sit) && !mgot.contains(&b.sp) && crate::hoian::bank(b.pos.x, b.pos.z) < 5.0 && b.pos.x < crate::isle::road(b.pos.z) && b.pos.z.abs() < 350.0 && a.c.skip != Some((b.sp, b.perch)) }).min_by(|x, y| g.birds[*x].pos.distance(g.pos).total_cmp(&g.birds[*y].pos.distance(g.pos)));
            match b { Some(i) => { let p = g.birds[i].pos; let z = if (p.z - g.pos.z).abs() > 14.0 { g.pos.z + 12.0 * (p.z - g.pos.z).signum() } else { p.z }; Some((vec3(crate::hoian::rv(z) + (p.x - crate::hoian::rv(z)) * 0.55, 0.0, z), Some(i))) } None => { let z = (g.pos.z + 12.0).min(350.0); Some((vec3(crate::hoian::rv(z), 0.0, z), None)) } }
        }
    };
    t.hold = true;
}
impl App {
    /// keys for the boat: turn to the goal and paddle, or stop and take the photo
    pub fn oar_keys(&mut self, dt: f32) -> Input {
        let mut i = Input::default();
        let Some((q, bird)) = self.c.oar.take() else { return i };
        let g = &self.g;
        if g.driver { i.view = V::Walk; }
        if let Some(b) = bird.filter(|b| *b < g.birds.len()) {
            let p = g.aim_point(b);
            let s = &SPECIES[g.birds[b].sp];
            let d = p.distance(g.eye());
            let want = (s.cm / 100.0 / (0.30 * 2.0 * (12.0 / g.zoom_range().1))).max(s.away * 0.62);
            if d < want && g.place.clear(g.eye(), p) {
                self.c.oar_t += dt;
                if self.c.oar_t > 25.0 { self.c.oar_t = 0.0; self.c.skip = Some((g.birds[b].sp, g.birds[b].perch)); }
                if g.speed > 0.34 && !g.driver { i.mv.y = -1.0; return i; }
                i.view = V::Camera;
                if g.view != V::Camera { return i; }
                let v = (p - g.eye()).normalize();
                let l = g.look();
                let m = vec2(wrap(Outing::yaw_to(v) - Outing::yaw_to(l)), v.y.asin() - l.y.asin()) * (dt * 6.0).min(1.0);
                i.turn = if m.length() > 0.9 * dt { m.normalize() * 0.9 * dt } else { m };
                i.zoom = 1.0;
                let off = vec2(wrap(Outing::yaw_to(v) - Outing::yaw_to(l)), v.y.asin() - l.y.asin()).length() / g.fov();
                i.run = off < 0.25;
                i.shoot = off < 0.10 && g.mm > g.zoom_range().1 * 0.97 && (g.t * 20.0) as i32 % 24 == 0;
                return i;
            }
        }
        if g.driver { return i; }
        let v = vec3(q.x - g.pos.x, 0.0, q.z - g.pos.z);
        let dy = wrap(Outing::yaw_to(v) - g.body_yaw);
        i.mv = vec2((-dy * 2.0).clamp(-1.0, 1.0), if dy.abs() < 0.7 { 1.0 } else { 0.0 });
        if self.c.land { i.enter = (g.t * 20.0) as i32 % 10 == 0 && matches!(g.usable(), Some(Use::Leave)); return i; }
        i.enter = !g.trash.is_empty() && (g.t * 20.0) as i32 % 10 == 0 && matches!(g.usable(), Some(Use::Trash(_)));
        i
    }
}
/// SEAT=rau: the whole trip with Rau, prices, getting off at the bank, the boat comes home
async fn rau_test(a: &mut App) {
    a.s = Save { lang: 1, name: "Mai".into(), tips: 255, walk: DONE, met: true, mis: 12, coins: 30, hint: HINTS, ..Save::new() };
    a.travel(9).await;
    a.go(Scr::Play);
    a.g.hour = 7.0;
    let p = crate::hoian::port();
    a.g.pos = p;
    println!("at the steps: E asks for a boat {}, coins {}", a.boat_here().is_some(), a.s.coins);
    a.take_boat(true);
    a.c.robot = true;
    println!("with Rau: coins {}, afloat {}, stops {:?}", a.s.coins, a.g.afloat(), a.c.tour.as_ref().map(|t| t.stops.len()));
    let (mut time, mut near, mut said, mut prev, mut dry) = (0.0f32, 9e9f32, 0, String::new(), 0);
    while a.c.tour.is_some() && time < 1500.0 {
        time += 0.05;
        if let Some((t, _)) = &a.c.now { if t.voice != prev { prev = t.voice.clone(); said += 1; if t.who != RAU { println!("  WRONG VOICE {}", prev); } } }
        if a.scr == Scr::Mission { println!("  {time:.0} s at the palms: mission done, now {}", a.s.mis + 1); a.done = None; }
        if a.scr != Scr::Play { a.go(Scr::Play); }
        a.v.blind = true; a.frame(0.05).await; a.v.blind = false;
        near = near.min(crate::hoian::bank(a.g.pos.x, a.g.pos.z));
        if a.g.afloat() && crate::hoian::bank(a.g.pos.x, a.g.pos.z) > -0.9 { dry += 1; }
        if (time * 20.0) as i32 % 20 == 0 { next_frame().await; }
    }
    println!("trip {} after {time:.0} s, {said} texts, moments on dry land {dry}, on foot {}, {:.0} m from the steps, ground {:.1}", a.c.tour.is_none(), a.g.drive.is_none(), a.g.pos.distance(p), a.g.pos.y);
    // the two buttons on the way: E to the bank, R back to the steps, from twelve points of the round
    let n = crate::isle::isle().ring.len() as f32;
    for j in (0..12).step_by(if std::env::var("QUICK").is_ok() { 4 } else { 1 }) {
        for wish in [2u8, 1] {
            a.s.coins = 100; a.g.pos = p; a.g.hour = 8.0; a.g.drive = None; a.g.driver = false; a.c.tour = None;
            if let Some(i) = a.g.cars.iter().position(|c| c.kind == 3) { a.g.cars[i].pos = crate::hoian::berth(1); }
            a.take_boat(true);
            let q = crate::isle::ring((0.03 + j as f32 / 12.0) * n).0;
            let i = a.g.drive.unwrap(); a.g.cars[i].pos = q; a.g.pos = q; a.g.pilot = None;
            for _ in 0..60 { a.frame(0.05).await; }
            a.c.wish = wish;
            let (mut t, mut dry) = (0.0, 0);
            while a.g.drive.is_some() && t < 400.0 { t += 0.05; if a.scr != Scr::Play { a.done = None; a.go(Scr::Play); } a.v.blind = true; a.frame(0.05).await; a.v.blind = false; if a.g.afloat() && crate::place::height(9, a.g.pos.x, a.g.pos.z) > -0.1 { dry += 1; } if (t * 20.0) as i32 % 20 == 0 { next_frame().await; } }
            let c0 = a.s.coins;
            let waits = a.rau_waits();
            println!("  {} {j:2}: off {} after {t:.0} s, {:.0} m from the steps, ground {:.1}, on dry land {dry}, Rau waits {waits}, coins {c0}", if wish == 2 { "E" } else { "R" }, a.g.drive.is_none(), a.g.pos.distance(p), a.g.pos.y);
            if wish == 2 { a.take_boat(true); println!("        again with Rau: afloat {}, coins {}", a.g.afloat(), a.s.coins); }
        }
    }
    a.g.drive = None; a.g.driver = false; a.c.tour = None;
    // poor: the basket boat costs nothing today
    a.s.coins = 3; a.g.pos = p;
    a.take_boat(false);
    println!("poor: afloat {}, coins {}", a.g.afloat(), a.s.coins);
    a.g.pos = vec3(crate::hoian::rv(250.0), 0.0, 250.0); let i = a.g.drive.unwrap(); a.g.cars[i].pos = a.g.pos;
    println!("in the middle of the river: can get off {}", a.g.ashore().is_some());
    let z = 255.0; let mut x = crate::hoian::rv(z); while crate::place::height(9, x + 1.6, z) < -0.34 { x += 0.1; }
    a.g.pos = vec3(x, 0.0, z); a.g.cars[i].pos = a.g.pos;
    println!("at the bank: {:?}", a.g.usable());
    let ev = a.g.update(0.05, &Input { enter: true, ..Default::default() });
    println!("off: {} events {}, standing on {:.2} at {:?}", a.g.drive.is_none(), ev.len(), crate::place::height(9, a.g.pos.x, a.g.pos.z), a.g.pos);
    println!("the boat can be taken again: {:?}", a.boat_here().is_some());
    a.g.pos = vec3(40.0, 2.0, 0.0);
    for _ in 0..5 { a.g.update(0.05, &Input::default()); }
    println!("left alone: the boat is {:.0} m from its place", a.g.cars[i].pos.distance(crate::hoian::berth(0)));
}
