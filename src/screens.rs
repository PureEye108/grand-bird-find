//! Map, missions, school, hints: the newer screens.
use crate::keys::is_key_pressed;
use super::*;
use crate::hab::{fits, info, life, Hab, HABS};
use crate::land::*;
use crate::map;
use crate::mission::*;


pub const HINTS: u32 = 9;
const PALE: Color = Color::new(0.90, 0.95, 0.85, 1.0);
const BLUE: Color = Color::new(0.82, 0.93, 0.95, 1.0);

/// species of a place, sorted by the first habitat that exists there
pub fn groups(kind: usize, list: &[usize]) -> Vec<(Hab, Vec<usize>)> {
    let here = |h: Hab| match kind { 0 => !matches!(h, Hab::Park | Hab::River), 1 => matches!(h, Hab::Sand | Hab::Rocks | Hab::Wet | Hab::River | Hab::Park), 2 => matches!(h, Hab::Forest | Hab::Edge | Hab::Stream | Hab::Rocks), _ => crate::wild::habs(kind).contains(&h) };
    let mut o: Vec<(Hab, Vec<usize>)> = vec![];
    for h in HABS {
        let v: Vec<usize> = list.iter().copied().filter(|i| life(*i).home.iter().copied().find(|q| here(*q)) == Some(h)).collect();
        if !v.is_empty() { o.push((h, v)); }
    }
    o
}

impl App {
    /// name in the language of the player; Vietnamese shows the English name, too
    pub fn second(&self, i: usize) -> &'static str { if self.s.lang == 0 { "" } else { SPECIES[i].name[0] } }

    // ------------------------------------------------ sound on and off
    pub fn volume(&mut self) { self.au.vol_music = if self.s.mute[0] { 0.0 } else { self.s.music }; self.au.vol_sound = if self.s.mute[1] { 0.0 } else { self.s.sound }; }
    /// 0 music, 1 sounds
    pub fn mute(&mut self, i: usize) {
        self.s.mute[i] = !self.s.mute[i];
        self.volume();
        self.au.play("click", 0.6);
        let k_ = [["music_on", "music_off"], ["sound_on", "sound_off"]][i][self.s.mute[i] as usize];
        if self.scr == Scr::Play { self.toast = (self.tr(k_).to_string(), 1.6); }
        self.keep();
    }
    /// a note or a loudspeaker; crossed out when it is off
    pub fn i_sound(&self, x: f32, y: f32, u: f32, i: usize, on: bool) {
        let ui = &self.ui;
        if i == 1 { ui.icon(12, x, y, u); }
        else {
            for s in [-0.26f32, 0.22] { ui.dot(x + s * u - 0.05 * u, y + 0.30 * u, 0.14 * u, INK); ui.rr(x + s * u + 0.03 * u, y - 0.38 * u, 0.07 * u, 0.68 * u, 0.0, INK); }
            ui.rr(x - 0.23 * u, y - 0.42 * u, 0.55 * u, 0.15 * u, 0.0, TURQ);
        }
        if !on { for (w, c) in [(0.13f32, CREAM), (0.07, RED)] { let (a_, b_) = (0.46 * u, w * u); ui.tri([(x - a_ - b_, y - a_ + b_), (x - a_ + b_, y - a_ - b_), (x + a_ + b_, y + a_ - b_)], c); ui.tri([(x - a_ - b_, y - a_ + b_), (x + a_ + b_, y + a_ - b_), (x + a_ - b_, y + a_ + b_)], c); } }
    }

    // ------------------------------------------------ missions
    pub fn mission(&self) -> Option<&'static Mission> { MISSIONS.get(self.s.mis) }
    pub fn mission_count(&self) -> u32 {
        match self.mission().map(|m| &m.what) {
            Some(Goal::Species(_) | Goal::In(..) | Goal::Dawn(_) | Goal::Afloat(_)) => self.s.mgot.len() as u32,
            Some(Goal::Trash(_) | Goal::Snare(_) | Goal::Spot(_) | Goal::Manual(_) | Goal::Flight(_)) => self.s.mcnt,
            Some(Goal::Clock) => self.s.mcnt.count_ones(),
            Some(Goal::Book(_)) | Some(Goal::School(2)) => self.s.found() as u32,
            _ => 0,
        }
    }
    /// put rubbish and traps into the world when the mission needs them
    pub fn props(&mut self) {
        self.g.trash.clear();
        self.g.snares.clear();
        if let (crate::hoian::K, Some(Goal::Trash(n))) = (self.g.place.kind, self.mission().map(|m| &m.what)) {
            // swims on the river, a little beside the middle
            for i in 0..(n + 4 - self.s.mcnt.min(*n)) as usize {
                let z = -84.0 + i as f32 * 27.0;
                let x = crate::hoian::rv(z) + [-5.0f32, 4.0, -8.5, 7.5, 1.0][i % 5];
                self.g.trash.push(vec3(x, 0.02, z));
            }
        }
        if self.g.place.kind != 0 { return; }
        match self.mission().map(|m| &m.what) {
            Some(Goal::Trash(n)) => {
                let w = &trail("beach").p;
                for i in 0..(n + 4 - self.s.mcnt.min(*n)) as usize {
                    let p = w[(4 + i * (w.len() - 8) / 12).min(w.len() - 1)];
                    let q = p + seaward(p.x, p.z) * [-3.5, 2.2, -1.2, 3.4, -5.0, 1.0][i % 6];
                    let (x, z) = (q.x, q.z);
                    self.g.trash.push(vec3(x, self.g.floor(x, z), z));
                }
            }
            Some(Goal::Snare(n)) => {
                let w: Vec<Vec3> = trail("bamboo").p.iter().copied().filter(|p| road_d(p.x, p.z) > 14.0).collect();
                for i in 0..(n + 2 - self.s.mcnt.min(*n)) as usize {
                    let k = 6 + i * (w.len() - 12) / 7;
                    let d = (w[k + 1] - w[k]).normalize();
                    let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let p = w[k] + vec3(-d.z, 0.0, d.x) * s * (2.1 + 0.4 * (i % 3) as f32);
                    self.g.snares.push(vec3(p.x, self.g.floor(p.x, p.z), p.z));
                }
            }
            _ => {}
        }
    }
    pub fn mission_photo(&mut self, sp: usize, stars: u8) {
        let h = { let p = self.g.pos; let b = self.res.as_ref().and_then(|r| r.shot.bird).and_then(|b| self.g.birds.get(b)).map(|b| b.pos).unwrap_or(p); hab(self.g.place.kind, b.x, b.z) };
        let Some(m) = self.mission() else { return };
        let right_place = m.place.map_or(true, |p| p == self.g.place.kind);
        let add = right_place && match m.what {
            Goal::Species(_) => true,
            Goal::In(l, _) => l.contains(&h) && life(sp).home.iter().any(|q| l.contains(q)),
            Goal::Afloat(_) => self.g.afloat(),
            Goal::Dawn(_) => self.g.hour >= 5.0 && self.g.hour < 8.0,
            _ => false,
        };
        if add && !self.s.mgot.contains(&sp) { self.s.mgot.push(sp); }
        let (fly, sharp, manual) = self.res.as_ref().map_or((false, false, false), |r| (r.shot.fly, r.shot.ok[1] && r.shot.ok[3], r.shot.manual));
        match m.what { Goal::Manual(_) if manual && stars == 3 => self.s.mcnt += 1, Goal::Flight(_) if fly && sharp => self.s.mcnt += 1, _ => {} }
        let done = match m.what {
            Goal::Low => stars == 3 && self.g.flat > 0.6,
            Goal::One(l) => right_place && l.contains(&SPECIES[sp].id),
            Goal::School(_) | Goal::Boat | Goal::Clock => false,
            _ => self.mission_count() >= need(self.s.mis),
        };
        if done { self.finished(); }
    }
    /// the first mission that leads to another place
    pub fn next_place(&self) -> Option<usize> {
        let here = MISSIONS[..=self.s.mis.min(MISSIONS.len() - 1)].iter().rev().find_map(|m| m.place).unwrap_or(0);
        (self.s.mis + 1..MISSIONS.len()).find(|i| MISSIONS[*i].place.map_or(false, |p| p != here && !matches!(MISSIONS[*i].what, Goal::School(_))))
    }
    pub fn skip_place(&mut self) {
        let Some(n) = self.next_place() else { return };
        for i in self.s.mis..n { self.s.skipped |= 1 << i.min(63); }
        self.s.mis = n;
        self.s.mgot.clear();
        self.s.mcnt = 0;
        if let Some(p) = self.mission().and_then(|m| m.place) { self.s.open[p] = true; }
        self.props();
        self.keep();
        self.c.chap = None;
    }
    /// the hour (1) or the month (2) was changed in the menu
    pub fn clock_used(&mut self, bit: u32) {
        if !matches!(self.mission().map(|m| &m.what), Some(Goal::Clock)) { return; }
        self.s.mcnt |= bit;
        if self.s.mcnt == 3 { self.finished(); self.from = Scr::Play; self.go(Scr::Mission); }
    }
    pub fn finished(&mut self) {
        let Some(m) = self.mission() else { return };
        self.s.coins += m.coins;
        self.done = Some(self.s.mis);
        self.s.mis += 1;
        self.s.mgot.clear();
        self.s.mcnt = 0;
        if let Some(p) = self.mission().and_then(|m| m.place) { self.s.open[p] = true; }
        // a full book may already finish the next one
        self.props();
        self.keep();
    }
    /// where to go now, in this place
    pub fn target(&self) -> Option<Vec3> {
        if self.s.walk < DONE && self.g.place.kind == 0 { return self.c.goal; }
        let m = self.mission()?;
        let me = self.g.pos;
        let near = |v: &[Vec3]| v.iter().copied().min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
        if let Some(p) = m.place { if p != self.g.place.kind { return near(&exits(self.g.place.kind)); } }
        match m.what {
            Goal::School(2) if self.s.found() < 15 => None,
            Goal::School(LESSON_TIDE) => near(&trail("beach").p[4..]),
            Goal::School(_) => Some(Outing::door()),
            Goal::Boat if self.g.afloat() => Some(vec3(crate::hoian::rv(215.0), 0.0, 215.0)),
            Goal::Boat | Goal::Afloat(_) | Goal::Trash(_) if self.g.place.kind == crate::hoian::K && !self.g.afloat() => Some(crate::hoian::port()),
            Goal::Trash(_) => near(&self.g.trash),
            Goal::Snare(_) => near(&self.g.snares),
            Goal::In(l, _) => near(&self.g.place.perches.iter().filter(|p| l.contains(&p.hab)).map(|p| p.pos).collect::<Vec<_>>()),
            _ => None,
        }
    }
    /// what to press for this mission, in the card itself: key and words
    pub fn how(&self) -> Option<(&'static str, &'static str)> {
        if crate::plat::touch() || self.s.walk < DONE && self.g.place.kind == 0 { return None; }
        let (m, g) = (self.mission()?, &self.g);
        if m.place.map_or(false, |p| p != g.place.kind) { return Some(("M", self.two(["map: fly to the other place", "bản đồ: bay đến nơi khác"]))); }
        let ride = g.drive.is_some();
        let near = self.target().map_or(0.0, |p| p.distance(g.pos));
        // first the binoculars, then the camera
        let photo = if self.s.mis < 18 { ("F", self.two(["find it first.  Then right mouse: camera", "tìm nó trước.  Rồi chuột phải: máy ảnh"])) } else { ("", self.two(["Right mouse: camera.  Left: photo", "Chuột phải: máy ảnh.  Trái: chụp"])) };
        Some(match &m.what {
            Goal::School(2) if self.s.found() < 15 => photo,
            Goal::Clock => ("Esc", self.two(["menu: change the hour and the month", "menu: đổi giờ và đổi tháng"])),
            Goal::School(LESSON_TIDE) if near > 60.0 && !ride => ("E", self.two(["scooter, or walk: follow the red line", "xe máy, hoặc đi bộ: theo đường đỏ"])),
            Goal::School(LESSON_TIDE) if ride && near < 25.0 => ("E", self.two(["get off and walk to the sand", "xuống xe và đi ra bãi cát"])),
            Goal::School(LESSON_TIDE) => ("", self.two(["Follow the red line to the sand", "Đi theo đường đỏ ra bãi cát"])),
            Goal::In(h, _) if h.contains(&Hab::Sand) && g.place.kind < 2 && crate::outing::tide(g.month, g.hour) > 0.2 => ("Esc", self.two(["high tide now: rest until low tide", "đang triều cao: nghỉ đến triều thấp"])),
            Goal::School(_) if near > 60.0 && !ride => ("E", self.two(["scooter, then follow the red line", "xe máy, rồi đi theo đường đỏ"])),
            Goal::School(_) if near > 14.0 => ("", self.two(["Follow the red line on the small map", "Đi theo đường đỏ trên bản đồ nhỏ"])),
            Goal::School(_) if ride => ("E", self.two(["get off, then go to Anni", "xuống xe, rồi đến chỗ Anni"])),
            Goal::School(_) => ("E", self.two(["at Anni: start the lesson", "ở chỗ Anni: bắt đầu bài học"])),
            Goal::Spot(_) if ride && g.speed > 0.6 => ("", self.two(["Stop first", "Dừng xe trước"])),
            Goal::Spot(_) => ("F", self.two(["binoculars", "ống nhòm"])),
            Goal::Boat | Goal::Afloat(_) | Goal::Trash(_) if g.place.kind == crate::hoian::K && !g.afloat() => if near > 8.0 { ("", self.two(["Go to Rau at the river steps", "Đến chỗ chú Rau bên bậc sông"])) } else { ("E", self.two(["choose a boat", "chọn thuyền"])) },
            Goal::Boat | Goal::Afloat(_) | Goal::Trash(_) if g.driver => ("", self.two(["Rau steers.  Space: stop the boat", "Chú Rau lái.  Phím cách: dừng thuyền"])),
            Goal::Boat => ("W", self.two(["paddle south to the palms", "chèo về phía nam đến rừng dừa"])),
            Goal::Trash(_) => ("E", self.two(["pick it up, when you are near", "nhặt lên khi ở gần"])),
            Goal::Snare(_) => ("E", self.two(["note the trap, when you are near", "ghi lại bẫy khi ở gần"])),
            Goal::Low => ("3", self.two(["lie down, then right mouse: camera", "nằm xuống, rồi chuột phải: máy ảnh"])),
            Goal::Manual(_) | Goal::Flight(_) => ("G", self.two(["in the camera: your own settings", "trong máy ảnh: tự chỉnh"])),
            Goal::Dawn(_) if !(5.0..8.0).contains(&g.hour) => ("Esc", self.two(["menu: rest until morning", "menu: nghỉ đến sáng"])),
            Goal::One(l) if l.contains(&"loris") && !g.is_night() => ("Esc", self.two(["menu: rest until night", "menu: nghỉ đến tối"])),
            _ => photo,
        })
    }
    fn mission_h(&self) -> f32 {
        let Some(m) = self.mission() else { return 0.0 };
        let long = self.ui.width(crate::lang::p(self.s.lang, &m.goal), 27.0, true);
        let lines = if long > 800.0 { 3.0 } else if long > 440.0 { 2.0 } else { 1.0 };
        66.0 + lines * 35.0 + if self.how().is_some() { 42.0 } else { 0.0 } + if need(self.s.mis) > 1 { 34.0 } else { 0.0 }
    }
    /// where the card in the corner ends
    pub fn card_end(&self) -> f32 { if self.s.walk < DONE && self.g.place.kind == 0 { 196.0 } else { 44.0 + self.mission_h() } }
    /// after a finished mission, and before the first one
    pub fn mission_card(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(0.45);
        let ui = &self.ui;
        let (cw, ch) = (1120.0, if self.done.is_some() { 800.0 } else { 600.0 });
        let (x, mut y) = ((w - cw) * 0.5, (1080.0 - ch) * 0.5);
        ui.card(x, y, cw, ch, 54.0, a(CREAM, 0.98));
        let y0 = y;
        if let Some(d) = self.done {
            let m = &MISSIONS[d];
            let pop = ((self.st - 0.2) * 4.0).clamp(0.0, 1.0);
            ui.i_star(x + 100.0, y + 104.0, 120.0 * pop, SUN);
            ui.text(t(l, "mdone"), x + 180.0, y + 86.0, 32.0, LEAF, true);
            ui.text(crate::lang::p(l, &m.name), x + 180.0, y + 138.0, 48.0, INK, true);
            let c = format!("+{}", m.coins);
            let tw = ui.width(&c, 46.0, true);
            ui.i_coin(x + cw - 70.0 - tw - 44.0, y + 106.0, 64.0);
            ui.text(&c, x + cw - 60.0 - tw, y + 122.0, 46.0, INK, true);
            y += 200.0;
            ui.rr(x + 50.0, y - 10.0, cw - 100.0, 4.0, 2.0, a(INK, 0.10));
        }
        if let Some(m) = self.mission() {
            ui.text(&format!("{} {}", t(l, if self.done.is_some() { "mnext" } else { "mission" }), self.s.mis + 1), x + 60.0, y + 64.0, 30.0, TURQ_D, true);
            let cn = chapter(self.s.mis);
            let tx = format!("{} {}: {}", self.two(["Chapter", "Chương"]), cn + 1, crate::lang::p(l, &CHAPTERS[cn].1));
            ui.text(&tx, x + cw - 60.0 - ui.width(&tx, 27.0, true), y + 64.0, 27.0, Color::new(0.56, 0.38, 0.14, 1.0), true);
            ui.text(crate::lang::p(l, &m.name), x + 60.0, y + 122.0, 50.0, INK, true);
            let y2 = ui.para(crate::lang::p(l, &m.goal), x + 60.0, y + 186.0, cw - 120.0, 34.0, INK, true, 3);
            ui.para(crate::lang::p(l, &m.why), x + 60.0, y2 + 22.0, cw - 120.0, 29.0, SOFT, false, 4);
            if m.place.is_some_and(|p| p != self.g.place.kind) { ui.text(t(l, "mtravel"), x + 60.0, y0 + ch - 150.0, 27.0, TURQ_D, true); }
        } else { ui.para(t(l, "mall"), x + 60.0, y + 90.0, cw - 120.0, 38.0, INK, true, 4); }
        let ok = ui.pill(x + cw - 60.0 - 340.0, y0 + ch - 128.0, 340.0, 88.0, t(l, "go"), SUN, 40.0) || (self.st > 0.4 && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape))) || (self.bot.is_some() && self.st > 4.5);
        if ok && self.st > 0.3 { self.done = None; self.au.play("right", 0.5); self.go(Scr::Play); }
    }
    pub fn missions(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = self.tr("missions");
        self.top(title, 9);
        if self.scr != Scr::Missions { return; }
        let ui = &self.ui;
        let (lw, x0) = (620.0, 60.0);
        // four chapters; only one of them is open
        let hh = 62.0;
        let open = self.c.chap.unwrap_or(chapter(self.s.mis.min(MISSIONS.len() - 1)));
        let many = CHAPTERS.get(open + 1).map_or(MISSIONS.len(), |x| x.0) - CHAPTERS[open].0;
        let rh = ((1040.0 - 156.0 - 4.0 * hh) / many as f32).min(48.0);
        let mut tap = None;
        let mut y0 = 156.0;
        for (c, (a0, n)) in CHAPTERS.iter().enumerate() {
            let end = CHAPTERS.get(c + 1).map_or(MISSIONS.len(), |x| x.0);
            let o = ui.hit(x0, y0, lw, hh - 6.0);
            ui.card(x0, y0, lw, hh - 6.0, 20.0, if o { Color::new(0.86, 0.95, 0.97, 1.0) } else { Color::new(0.80, 0.91, 0.94, 1.0) });
            ui.text(&format!("{} {}:  {}", self.two(["Chapter", "Chương"]), c + 1, crate::lang::p(l, n)), x0 + 24.0, y0 + 38.0, 27.0, INK, true);
            let tx = format!("{} / {}", self.s.mis.clamp(*a0, end) - a0, end - a0);
            ui.text(&tx, x0 + lw - ui.width(&tx, 24.0, true) - 24.0, y0 + 37.0, 24.0, TURQ_D, true);
            if o && ui.click { tap = Some(c); }
            y0 += hh;
            if c != open { continue; }
        for (i, m) in MISSIONS.iter().enumerate().take(end).skip(*a0) {
            let y = y0;
            y0 += rh;
            let now = i == self.s.mis;
            let skip = i < 64 && self.s.skipped >> i & 1 == 1;
            let done = i < self.s.mis && !skip;
            ui.card(x0, y, lw, rh - 5.0, 14.0, if now { SUN } else if done { Color::new(0.80, 0.92, 0.70, 1.0) } else { a(CREAM, 0.80) });
            if done { let (cx, cy) = (x0 + 34.0, y + rh * 0.5 - 2.0); ui.tri([(cx - 13.0, cy), (cx - 3.0, cy + 13.0), (cx - 1.0, cy + 4.0)], LEAF); ui.tri([(cx - 5.0, cy + 6.0), (cx - 2.0, cy + 13.0), (cx + 15.0, cy - 11.0)], LEAF); }
            else { ui.mid(&(i + 1).to_string(), x0 + 34.0, y + rh * 0.5 + 5.0, 21.0, INK, true); }
            ui.text(crate::lang::p(l, &m.name), x0 + 70.0, y + rh * 0.5 + 5.0, 22.0, if done || now { INK } else { SOFT }, true);
            if skip { let tx = self.two(["skipped", "đã bỏ qua"]); ui.text(tx, x0 + lw - ui.width(tx, 19.0, false) - 22.0, y + rh * 0.5 + 4.0, 19.0, SOFT, false); }
        }
        }
        if let Some(c) = tap { self.au.play("click", 0.4); self.c.chap = Some(c); return; }
        let ui = &self.ui;
        let x = x0 + lw + 40.0;
        let rw = w - 60.0 - x;
        ui.card(x, 158.0, rw, 878.0, 44.0, CREAM);
        let Some(m) = self.mission() else { ui.para(t(l, "mall"), x + 50.0, 260.0, rw - 100.0, 38.0, INK, true, 5); return };
        ui.text(&format!("{} {}", t(l, "mission"), self.s.mis + 1), x + 50.0, 226.0, 30.0, TURQ_D, true);
        ui.text(crate::lang::p(l, &m.name), x + 50.0, 286.0, 50.0, INK, true);
        let y = ui.para(crate::lang::p(l, &m.goal), x + 50.0, 356.0, rw - 100.0, 35.0, INK, true, 3);
        let y = ui.para(crate::lang::p(l, &m.why), x + 50.0, y + 20.0, rw - 100.0, 29.0, SOFT, false, 4);
        let (c, n) = (self.mission_count().min(need(self.s.mis)), need(self.s.mis));
        if n > 1 {
            ui.rr(x + 50.0, y + 24.0, rw - 100.0, 40.0, 20.0, a(INK, 0.10));
            if c > 0 { ui.rr(x + 50.0, y + 24.0, (rw - 100.0) * c as f32 / n as f32, 40.0, 20.0, LEAF); }
            ui.mid(&format!("{c} / {n}"), x + rw * 0.5, y + 54.0, 28.0, INK, true);
        }
        ui.i_coin(x + 78.0, y + 128.0, 54.0);
        ui.text(&format!("+{}", m.coins), x + 114.0, y + 141.0, 38.0, INK, true);
        // somebody does not like this place: go on to the next one, free
        if self.next_place().is_some() {
            let sure = self.c.sure == Some(99);
            if ui.pill(x + rw - 50.0 - 470.0, y + 92.0, 470.0, 72.0, if sure { self.two(["Leave these tasks out? Press again", "Bỏ qua các nhiệm vụ này? Bấm lần nữa"]) } else { self.two(["Skip this place, free", "Bỏ qua nơi này, miễn phí"]) }, if sure { SUN } else { BLUE }, 27.0) && self.st > 0.2 { self.au.play("click", 0.5); if sure { self.skip_place(); self.c.sure = None; } else { self.c.sure = Some(99); } return; }
        }
        let ui = &self.ui;
        // which birds help
        let k_ = m.place.unwrap_or(self.g.place.kind);
        let v: Vec<usize> = (0..SPECIES.len()).filter(|i| match m.what { Goal::In(h, _) => SPECIES[*i].month[k_].iter().any(|q| *q > 0.0) && h.iter().any(|h| fits(*i, *h)), Goal::One(o) => o.contains(&SPECIES[*i].id), _ => false }).take(((rw - 90.0) / 228.0) as usize).collect();
        let gw = 214.0;
        for (q, i) in v.iter().enumerate() { self.cell(*i, x + 50.0 + q as f32 * (gw + 14.0), 770.0, gw, 236.0); }
    }

    // ------------------------------------------------ school
    pub fn school(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(0.62);
        let ui = &self.ui;
        let (cw, ch) = (1500.0f32.min(w - 80.0), 900.0);
        let (x, y) = ((w - cw) * 0.5, 90.0);
        ui.card(x, y, cw, ch, 54.0, CREAM);
        let (les, page) = (self.less.0, self.less.1);
        let key = self.st > 0.4 && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) || self.bot.is_some() && self.st > 4.5;
        if les >= LESSONS.len() {
            // reception: choose a lesson
            ui.i_book(x + 100.0, y + 100.0, 100.0);
            ui.text(t(l, "school"), x + 180.0, y + 120.0, 58.0, INK, true);
            ui.para(t(l, "school_t"), x + 60.0, y + 220.0, cw - 120.0, 32.0, SOFT, false, 3);
            let mut to = None;
            for (q, i) in [0usize, 1, LESSON_TIME, LESSON_TIDE, 3].into_iter().enumerate() { if ui.pill(x + 60.0, y + 300.0 + q as f32 * 90.0, cw - 120.0, 80.0, crate::lang::p(l, &LESSONS[i].name), if q % 2 == 1 { BLUE } else { PALE }, 36.0) { to = Some(i); } }
            let back = ui.pill(x + cw - 360.0, y + ch - 130.0, 300.0, 86.0, t(l, "back"), SUN, 38.0) || is_key_pressed(KeyCode::Escape);
            if let Some(i) = to { self.au.play("click", 0.5); self.less = (i, 0, None, 0); self.st = 0.0; } else if back { self.au.play("click", 0.5); self.go(Scr::Play); }
            return;
        }
        let ls = &LESSONS[les];
        ui.text(crate::lang::p(l, &ls.name), x + 60.0, y + 66.0, 30.0, TURQ_D, true);
        let total = ls.pages.len() + ls.asks.len();
        for i in 0..total { ui.dot(x + cw - 60.0 - (total - 1 - i) as f32 * 34.0, y + 56.0, if i == page { 11.0 } else { 7.0 }, if i <= page { SUN } else { a(INK, 0.16) }); }
        let mut next = false;
        if page < ls.pages.len() {
            let p = &ls.pages[page];
            ui.text(crate::lang::p(l, &p.title), x + 60.0, y + 140.0, 56.0, INK, true);
            let mut yy = y + 210.0;
            for q in &p.lines { ui.i_feather(x + 82.0, yy - 10.0, 40.0, TURQ); yy = ui.para(crate::lang::p(l, &q), x + 124.0, yy, cw - 190.0, 33.0, INK, false, 3) + 14.0; }
            let ids: Vec<usize> = p.pics.iter().filter_map(|id| SPECIES.iter().position(|s| s.id == *id)).collect();
            let gw = 330.0;
            for (q, i) in ids.iter().enumerate() { self.cell(*i, x + 60.0 + q as f32 * (gw + 20.0), y + ch - 330.0, gw, 290.0); }
            next = self.ui.pill(x + cw - 60.0 - 290.0, y + ch - 130.0, 290.0, 88.0, t(l, "next"), SUN, 40.0) || key;
        } else if let Some(q) = ls.asks.get(page - ls.pages.len()) {
            ui.text(t(l, "question"), x + 60.0, y + 140.0, 34.0, SOFT, true);
            let yy = ui.para(crate::lang::p(l, &q.q), x + 60.0, y + 206.0, cw - 120.0, 46.0, INK, true, 2);
            let mut pick = None;
            for (i, o) in q.a.iter().enumerate() {
                let c = match self.less.2 { Some(p) if p == i => if i == q.right { Color::new(0.74, 0.90, 0.60, 1.0) } else { Color::new(0.98, 0.80, 0.70, 1.0) }, _ => PALE };
                let by = yy + 20.0 + i as f32 * 118.0;
                if ui.pill(x + 60.0, by, cw - 120.0, 98.0, "", c, 36.0) { pick = Some(i); }
                ui.dot(x + 122.0, by + 49.0, 28.0, CREAM);
                ui.mid(&(i + 1).to_string(), x + 122.0, by + 61.0, 34.0, INK, true);
                ui.text(crate::lang::p(l, &o), x + 176.0, by + 61.0, 36.0, INK, true);
                if self.st > 0.3 && is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][i]) { pick = Some(i); }
            }
            let right = self.less.2 == Some(q.right);
            if let Some(_) = self.less.2 {
                let by = yy + 396.0;
                ui.text(t(l, if right { "yes" } else { "tryagain" }), x + 60.0, by + 26.0, 38.0, if right { LEAF } else { SOFT }, true);
                if right { ui.para(crate::lang::p(l, &q.why), x + 60.0, by + 72.0, cw - 480.0, 31.0, INK, false, 2); }
            }
            if self.bot.is_some() && self.st > 3.0 && !right { pick = Some(q.right); }
            if right { next = ui.pill(x + cw - 60.0 - 290.0, y + ch - 130.0, 290.0, 88.0, t(l, "next"), SUN, 40.0) || key; }
            else if let Some(p) = pick { self.less.2 = Some(p); self.st = 0.35; self.au.play(if p == q.right { "right" } else { "wrong" }, 0.6); }
        }
        if next {
            self.au.play("click", 0.5);
            self.less.1 += 1;
            self.less.2 = None;
            self.st = 0.0;
            if self.less.1 >= total {
                if les == 3 { self.s.cam = true; self.s.dial.manual = true; self.g.dial = self.s.dial; self.keep(); }
                let done = matches!(self.mission().map(|m| &m.what), Some(Goal::School(k)) if *k == les);
                if done { self.finished(); self.go(Scr::Mission); } else { self.go(Scr::Play); }
            }
        }
        if is_key_pressed(KeyCode::Escape) && self.st > 0.3 { self.go(Scr::Play); }
    }
    pub fn enter_school(&mut self) {
        let k = match self.mission().map(|m| &m.what) { Some(Goal::School(2)) if self.s.found() < 15 => 9, Some(Goal::School(k)) => *k, _ => 9 };
        self.less = (k, 0, None, 0);
        self.au.play("bell", 0.5);
        self.go(Scr::School);
    }

    // ------------------------------------------------ map
    fn arrow(&self, x: f32, y: f32, r: f32, dir: f32) {
        // dir: 0 = up, clockwise
        let (s, c) = (dir.sin(), dir.cos());
        let q = |a: f32, b: f32| (x + a * c - b * s, y + a * s + b * c);
        self.ui.tri([q(0.0, -r * 1.35), q(-r * 0.95, r), q(0.0, r * 0.45)], CREAM);
        self.ui.tri([q(0.0, -r * 1.35), q(0.0, r * 0.45), q(r * 0.95, r)], CREAM);
        let r = r * 0.68;
        self.ui.tri([q(0.0, -r * 1.35), q(-r * 0.95, r), q(0.0, r * 0.45)], RED);
        self.ui.tri([q(0.0, -r * 1.35), q(0.0, r * 0.45), q(r * 0.95, r)], k(RED, 0.8));
    }
    fn flag(&self, x: f32, y: f32, u: f32) {
        self.ui.dot(x, y, u * 0.62, INK);
        self.ui.dot(x, y, u * 0.52, SUN);
        self.ui.i_star(x, y, u * 0.80, INK);
    }
    pub fn minimap(&mut self) {
        let g = &self.g;
        let ui = &self.ui;
        let s = ui.s();
        let (r, m) = (122.0, if g.drive.is_some() { 150.0 } else { 75.0 });
        let touch = crate::plat::touch();
        let (cx, cy) = (48.0 + r, if touch { 232.0 + r } else { 1080.0 - 78.0 - r });
        if touch { ui.hot(48.0, 220.0, 2.0 * r + 20.0, 2.0 * r + 60.0, 21); }
        ui.dot(cx, cy + 5.0, r + 12.0, a(INK, 0.16));
        ui.dot(cx, cy, r + 9.0, CREAM);
        map::round(g.place.kind, &self.map.tex, vec2(cx * s, cy * s), r * s, vec2(g.pos.x, g.pos.z), g.yaw, m);
        let put = |p: Vec3, edge: bool| -> Option<(f32, f32)> {
            let mut q = map::to_screen(vec2(p.x - g.pos.x, p.z - g.pos.z), g.yaw) * (r / m);
            let l = q.length();
            if l > r - 12.0 { if !edge { return None; } q *= (r - 12.0) / l; }
            Some((cx + q.x, cy + q.y))
        };
        for p in &self.gps.0 { if let Some((x, y)) = put(*p, false) { ui.dot(x, y, 3.6, RED); } }
        for (i, c) in g.cars.iter().enumerate() { if g.drive != Some(i) { if let Some((x, y)) = put(c.pos, false) { ui.dot(x, y, 11.0, CREAM); self.i_wheels(x, y, 15.0, c.kind); } } }
        if g.place.kind == 0 { if let Some((x, y)) = put(Outing::door() - Vec3::X * 6.0, false) { ui.dot(x, y, 14.0, CREAM); ui.i_book(x, y, 19.0); } }
        if self.s.help {
            for b in &g.birds { if b.noticed > 0.6 || b.spotted > 0.0 { if let Some((x, y)) = put(b.pos, false) { ui.dot(x, y, 9.0, CREAM); ui.i_feather(x, y, 13.0, TURQ); } } }
            if let Some((_, p, left)) = self.call { if let Some((x, y)) = put(p, true) { let q = 1.0 - (left / 3.6); ui.arc(x, y, 8.0 + 16.0 * (q * 3.0).fract(), 4.0, 0.0, 6.2832, a(TURQ, 0.9)); } }
        }
        if let Some(p) = self.target() { if let Some((x, y)) = put(p, true) { self.flag(x, y, 26.0); } }
        self.arrow(cx, cy, 12.0, 0.0);
        // north
        let n = map::to_screen(vec2(0.0, -1.0), g.yaw) * (r + 2.0);
        ui.dot(cx + n.x, cy + n.y, 16.0, INK);
        ui.mid("N", cx + n.x, cy + n.y + 8.0, 22.0, CREAM, true);
        let l = self.s.lang;
        let h = g.here();
        let nm = crate::lang::p(l, &info(h).name);
        let tw = ui.width(nm, 25.0, true) + 36.0;
        let ly = cy + r + 16.0;
        ui.card(cx - tw * 0.5, ly, tw, 42.0, 20.0, a(CREAM, 0.96));
        ui.mid(nm, cx, ly + 30.0, 25.0, INK, true);
        if touch { return; }
        ui.rr(cx + r - 4.0, cy + r - 26.0, 42.0, 38.0, 12.0, CREAM);
        ui.mid("M", cx + r + 17.0, cy + r + 2.0, 25.0, SOFT, true);
    }
    pub fn i_wheels(&self, x: f32, y: f32, u: f32, kind: u8) {
        let ui = &self.ui;
        if kind > 1 { ui.tri([(x - 0.5 * u, y - 0.02 * u), (x + 0.5 * u, y - 0.02 * u), (x + 0.26 * u, y + 0.3 * u)], Color::new(0.16, 0.45, 0.70, 1.0)); ui.tri([(x - 0.5 * u, y - 0.02 * u), (x + 0.26 * u, y + 0.3 * u), (x - 0.26 * u, y + 0.3 * u)], Color::new(0.16, 0.45, 0.70, 1.0)); return; }
        if kind == 1 { ui.rr(x - 0.5 * u, y - 0.22 * u, u, 0.36 * u, 0.1 * u, Color::new(0.88, 0.58, 0.12, 1.0)); ui.rr(x - 0.22 * u, y - 0.46 * u, 0.44 * u, 0.3 * u, 0.06 * u, Color::new(0.88, 0.58, 0.12, 1.0)); }
        else { ui.rr(x - 0.34 * u, y - 0.06 * u, 0.6 * u, 0.18 * u, 0.08 * u, Color::new(0.10, 0.55, 0.50, 1.0)); ui.rr(x + 0.20 * u, y - 0.46 * u, 0.10 * u, 0.52 * u, 0.03 * u, Color::new(0.10, 0.55, 0.50, 1.0)); }
        for s in [-0.32f32, 0.32] { ui.dot(x + s * u, y + 0.24 * u, 0.17 * u, INK); }
    }
    /// the whole place on one sheet; box = where to draw it
    fn sheet(&self, x: f32, y: f32, w: f32, h: f32, me: bool) {
        let ui = &self.ui;
        let s = ui.s();
        ui.card(x - 10.0, y - 10.0, w + 20.0, h + 20.0, 24.0, CREAM);
        let k_ = self.g.place.kind;
        // which part of the place: all of it, or for a tall sheet of Son Tra the part around you
        let (x0, x1) = if k_ > 0 { (-150.0, if k_ == 2 { 150.0 } else { 160.0 }) } else if w > h { (-720.0, 720.0) } else { let half = 360.0 * w / h; let c = self.g.pos.x.clamp(-720.0 + half, 720.0 - half); (c - half, c + half) };
        let (u0, u1) = (map::uv(k_, x0, 0.0).x, map::uv(k_, x1, 0.0).x);
        map::sheet(&self.map.tex, x * s, y * s, w * s, h * s, (u0, 0.0, u1 - u0, 1.0));
        let at = |p: Vec2| { let q = map::uv(k_, p.x, p.y); (x + (q.x - u0) / (u1 - u0) * w, y + q.y * h) };
        let inside = |q: (f32, f32)| q.0 > x + 8.0 && q.0 < x + w - 8.0;
        // the way to the goal
        if me { for p in self.gps.0.iter().step_by(3) { let q = at(vec2(p.x, p.z)); if inside(q) { ui.dot(q.0, q.1, 4.5, RED); } } }
        let small = if k_ == 0 { 0.72 } else { 1.0 };
        if me { for c in &self.g.cars { let (a_, b_) = at(vec2(c.pos.x, c.pos.z)); if !inside((a_ + 10.0, b_)) { continue; } ui.dot(a_ + 14.0 * small, b_, 13.0 * small, CREAM); self.i_wheels(a_ + 14.0 * small, b_, 18.0 * small, c.kind); } }
        // real names on the map
        if k_ == 0 && w > h { for (i, (n, p)) in real().names.iter().enumerate() {
            let (a_, b_) = at(*p);
            let tx = crate::lang::p(self.s.lang, n).split(" (").next().unwrap();
            let z = 17.5;
            let tw = ui.width(tx, z, true);
            // left or right of the point, so that no two names meet
            let left = [0usize, 6].contains(&i) || a_ + tw + 16.0 > x + w;
            let dy = [0.0, 0.0, 0.0, 0.0, -20.0, 0.0, 0.0, -2.0, 4.0, 0.0, -14.0, 14.0, -14.0, 18.0][i];
            let tx0 = if left { a_ - tw - 15.0 } else { a_ + 9.0 };
            ui.rr(tx0 - 4.0, b_ - 11.0 + dy, tw + 10.0, 22.0, 9.0, a(CREAM, 0.80));
            ui.text(tx, tx0 + 1.0, b_ + 6.0 + dy, z, INK, true);
            ui.dot(a_, b_, 6.5, CREAM);
            ui.dot(a_, b_, 4.5, RED);
        } }
        for (h_, p) in &self.map.spots { let (a_, b_) = at(*p); if !inside((a_, b_)) { continue; } let q = if k_ == 0 && w > h { 0.8 } else { 1.0 }; ui.dot(a_, b_, 21.0 * q, INK); ui.dot(a_, b_, 18.0 * q, CREAM); ui.mid(&(*h_ as usize + 1).to_string(), a_, b_ + 10.0 * q, 27.0 * q, INK, true); }
        if me {
            if let Some(t_) = self.target() { let (a_, b_) = at(vec2(t_.x, t_.z)); if inside((a_, b_)) { self.flag(a_, b_, 38.0); } }
            let g = &self.g;
            let (a_, b_) = at(vec2(g.pos.x, g.pos.z));
            let f = Outing::dir(g.yaw, 0.0);
            self.arrow(a_, b_, 17.0, f.x.atan2(-f.z));
        }
        if self.g.place.kind == 0 { let q = school_at(); let (a_, b_) = at(vec2(q.x, q.z)); if inside((a_, b_)) { ui.dot(a_, b_, 17.0, CREAM); ui.i_book(a_, b_, 24.0); } }
        ui.dot(x + w - 36.0, y + 38.0, 24.0, INK);
        ui.mid("N", x + w - 36.0, y + 40.0, 26.0, CREAM, true);
        ui.tri([(x + w - 36.0, y + 2.0), (x + w - 46.0, y + 17.0), (x + w - 26.0, y + 17.0)], INK);
    }
    pub fn big_map(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(0.80);
        let k_ = self.g.place.kind;
        let all: Vec<usize> = (0..SPECIES.len()).filter(|i| SPECIES[*i].month[k_].iter().any(|m| *m > 0.0)).collect();
        // x, y, width, height of the card of each habitat
        let n = self.map.spots.len().max(1);
        let (x, cards): (f32, Vec<[f32; 4]>) = if k_ == 0 {
            let mw = (w - 120.0 - 420.0).min(1130.0);
            self.sheet(60.0, 50.0, mw, mw * 0.5, true);
            let y0 = 50.0 + mw * 0.5 + 24.0;
            let (cw, ch) = ((w - 120.0 - 48.0) / 4.0, ((966.0 - y0) / 2.0).min(190.0));
            (60.0 + mw + 36.0, (0..n).map(|q| [60.0 + (q % 4) as f32 * (cw + 16.0), y0 + (q / 4) as f32 * ch, cw, ch - 12.0]).collect())
        } else {
            self.sheet(60.0, 50.0, 560.0, 980.0, true);
            let x = 60.0 + 560.0 + 44.0;
            let rh = (820.0 / n as f32).min(170.0);
            (x, (0..n).map(|q| [x, 152.0 + q as f32 * rh, w - 60.0 - x, rh - 12.0]).collect())
        };
        let ui = &self.ui;
        ui.text(t(l, &format!("p{k_}")), x, 88.0, 46.0, INK, true);
        let y = if k_ == 0 { ui.para(t(l, "real_map"), x, 134.0, w - 60.0 - x, 27.0, INK, false, 9) + 20.0 } else { 126.0 };
        ui.para(t(l, if k_ == crate::hoian::K { "madeup9" } else if k_ > 2 { "madeup" } else { "map_t" }), x, y, w - 60.0 - x, 27.0, SOFT, false, 4);
        for (q, (h, _)) in self.map.spots.clone().iter().enumerate() {
            let [x, y, rw, rh] = cards[q];
            let ui = &self.ui;
            ui.card(x, y, rw, rh, 26.0, CREAM);
            ui.rr(x + 10.0, y + 12.0, 56.0, rh - 24.0, 18.0, map::col(*h));
            ui.dot(x + 38.0, y + rh * 0.5, 22.0, CREAM);
            ui.mid(&(*h as usize + 1).to_string(), x + 38.0, y + rh * 0.5 + 10.0, 29.0, INK, true);
            let z = if k_ == 0 { 27.0 } else { 31.0 };
            ui.text(crate::lang::p(l, &info(*h).name), x + 80.0, y + 38.0, z, INK, true);
            let v: Vec<usize> = all.iter().copied().filter(|i| fits(*i, *h)).collect();
            let names: Vec<&str> = v.iter().map(|i| crate::lang::p(l, &SPECIES[*i].name)).collect();
            let tx = names.join(crate::lang::comma(l));
            // the letters get smaller until everything has room
            let mut z = 23.0;
            let lines = |z: f32| ((rh - 56.0) / (z * 1.28)).floor().max(1.0);
            while z > 13.0 && ui.width(&tx, z, false) > (rw - 110.0) * lines(z) * 0.84 { z -= 0.5; }
            ui.para(&tx, x + 80.0, y + 46.0 + z, rw - 96.0, z, SOFT, false, lines(z) as usize);
        }
        let ui = &self.ui;
        let back = ui.pill(w - 60.0 - 300.0, 984.0, 300.0, 74.0, t(l, "back"), SUN, 36.0);
        // on wheels: a click on the map starts the autopilot. Test mode on foot: a click puts you there
        let wheels = self.g.drive.is_some();
        if (self.test || wheels) && self.st > 0.3 {
            let (mw, mh, x0, x1) = if k_ == 0 { let m = (w - 120.0 - 420.0).min(1130.0); (m, m * 0.5, -720.0, 720.0) } else { (560.0, 980.0, -150.0, if k_ == 2 { 150.0 } else { 160.0 }) };
            let tx = if self.g.driver { &self.drv(["Click on a place: {} drives you there", "Bấm vào một nơi: {} chở bạn đến đó"]) } else if wheels { t(l, "ap_click") } else { "TEST: click = go there" };
            let z = (26.0 * (mw - 150.0) / ui.width(tx, 26.0, true)).min(26.0);
            ui.rr(76.0, 62.0, ui.width(tx, z, true) + 40.0, 42.0, 18.0, SUN);
            ui.text(tx, 96.0, 92.0, z, INK, true);
            let mut go = None;
            if let (true, Some(q)) = (wheels, self.target()) { let bw = 480.0f32.min(w - 60.0 - 300.0 - 380.0 - 40.0).max(260.0); let bx = if k_ == 0 { 380.0 } else { x }; let y = if k_ == 0 { 984.0 } else { 900.0 }; if ui.pill(bx, y, bw, 74.0, t(l, "ap_mis"), SUN, 30.0) { go = Some((q.x, q.z)); } }
            if ui.hit(60.0, 50.0, mw, mh) && ui.click { let (u, v) = ((ui.m.0 - 60.0) / mw, (ui.m.1 - 50.0) / mh); go = Some((x0 + u * (x1 - x0), (v * 2.0 - 1.0) * crate::place::sz(k_))); }
            if let Some((x, z)) = go { if wheels { self.fly_to(x, z); } else { self.jump(x, z); } self.au.play("click", 0.5); self.go(Scr::Play); return; }
        }
        let m = ui.pill(if k_ == 0 { 60.0 } else { x }, 984.0, 300.0, 74.0, t(l, "missions"), BLUE, 34.0);
        if m { self.au.play("click", 0.5); self.from = Scr::Play; self.go(Scr::Missions); return; }
        if back || (self.st > 0.2 && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M))) { self.au.play("click", 0.5); let f = self.from; self.go(f); }
    }
    /// start of a trip: the map, and who lives in which habitat now
    pub fn brief(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.ui.veil(0.78);
        let k_ = self.g.place.kind;
        let v: Vec<usize> = (0..SPECIES.len()).filter(|i| self.g.chance(*i) > 0.0).collect();
        self.sheet(56.0, 60.0, 440.0, 800.0, true);
        let ui = &self.ui;
        let x0 = 540.0;
        ui.i_pin(x0 + 26.0, 74.0, 66.0);
        // smaller letters in a narrow window, so that the clock has room
        let head = format!("{} · {}", t(l, &format!("p{k_}")), t(l, &format!("c{k_}")));
        let hz = (44.0 * (w - 50.0 - 330.0 - x0 - 90.0) / ui.width(&head, 44.0, true)).min(44.0);
        ui.text(&head, x0 + 70.0, 72.0, hz, INK, true);
        ui.text(&format!("{}: {}", t(l, "brief"), v.len()), x0 + 70.0, 108.0, 27.0, SOFT, true);
        let when = format!("{}  ·  {}", hm(self.g.hour), t(l, &format!("m{}", self.g.month + 1)));
        let cw = ui.width(&when, 32.0, true) + 104.0;
        ui.card(w - 50.0 - cw, 42.0, cw, 68.0, 34.0, CREAM);
        ui.i_sun(w - 50.0 - cw + 38.0, 76.0, 46.0);
        ui.text(&when, w - 50.0 - cw + 74.0, 87.0, 32.0, INK, true);
        // blocks of birds, one block for each habitat
        let gr = groups(k_, &v);
        let full = w - 50.0 - x0;
        let gap = 12.0;
        let heads: Vec<f32> = gr.iter().map(|(h, _)| self.ui.width(crate::lang::p(l, &info(*h).name), 28.0, true) + 80.0).collect();
        let (mut gw, mut rows): (f32, Vec<(f32, Vec<usize>)>) = (190.0, vec![]);
        // each block goes into the first row with enough room
        while gw > 116.0 {
            rows.clear();
            for (q, (_, b)) in gr.iter().enumerate() {
                let bw = (b.len() as f32 * (gw + gap) + 12.0).max(heads[q]);
                match rows.iter_mut().find(|r| r.0 + bw <= full + 1.0) { Some(r) => { r.0 += bw + 12.0; r.1.push(q); } None => rows.push((bw + 12.0, vec![q])) }
            }
            if rows.len() as f32 * (gw * 1.12 + 78.0) <= 846.0 && rows.iter().all(|r| r.0 <= full + 13.0) { break; }
            gw -= 3.0;
        }
        let gh = ((846.0 / rows.len().max(1) as f32) - 78.0).min(gw * 1.28);
        let mut open = None;
        for (r, (_, qs)) in rows.iter().enumerate() {
            let (mut x, y) = (0.0, 134.0 + r as f32 * (gh + 78.0));
            for q in qs {
                let (h, b) = &gr[*q];
                let bw = (b.len() as f32 * (gw + gap) + 12.0).max(heads[*q]);
                let c = map::col(*h);
                self.ui.rr(x0 + x, y, bw, gh + 66.0, 28.0, Color::new(c.r * 0.5 + 0.5, c.g * 0.5 + 0.5, c.b * 0.5 + 0.5, 0.95));
                self.ui.dot(x0 + x + 30.0, y + 26.0, 18.0, INK);
                self.ui.mid(&(*h as usize + 1).to_string(), x0 + x + 30.0, y + 35.0, 25.0, CREAM, true);
                self.ui.text(crate::lang::p(l, &info(*h).name), x0 + x + 58.0, y + 36.0, 28.0, INK, true);
                for (k_, i) in b.iter().enumerate() { if self.cell(*i, x0 + x + 12.0 + k_ as f32 * (gw + gap), y + 52.0, gw, gh) { open = Some(*i); } }
                x += bw + 12.0;
            }
        }
        if let Some(i) = open { self.au.play("click", 0.5); self.back = Scr::Brief; self.res = None; self.go(Scr::Card(i, false)); return; }
        self.ui.para(t(l, "others"), 56.0, 916.0, 440.0, 26.0, SOFT, false, 3);
        self.ui.text(t(l, "tapcard"), x0, 1036.0, 26.0, SOFT, false);
        let go = self.ui.pill(w - 50.0 - 360.0, 988.0, 360.0, 78.0, t(l, "go"), SUN, 40.0) || (self.st > 0.4 && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))) || (self.bot.is_some() && self.st > 5.5);
        if go { self.au.play("right", 0.5); let first = self.s.mis == 0 && self.s.mgot.is_empty() && self.s.hint == 0; self.go(if first { Scr::Mission } else { Scr::Play }); self.keys_t = if self.s.hint < HINTS { 0.0 } else { 14.0 }; }
    }

    // ------------------------------------------------ introduction
    pub fn intro_more(&mut self, page: usize) -> bool {
        let (w, l) = (self.ui.w(), self.s.lang);
        let ui = &self.ui;
        match page {
            2 => {
                let (cw, ch) = (1560.0f32.min(w - 60.0), 880.0);
                let (x, y) = ((w - cw) * 0.5, 80.0);
                ui.card(x, y, cw, ch, 54.0, a(CREAM, 0.97));
                ui.text(t(l, "mv_t"), x + 60.0, y + 86.0, 50.0, INK, true);
                let bw = (cw - 120.0 - 40.0) / 3.0;
                for i in 0..3 {
                    let bx = x + 60.0 + i as f32 * (bw + 20.0);
                    ui.rr(bx, y + 120.0, bw, 330.0, 36.0, PALE);
                    ui.dot(bx + bw * 0.5, y + 212.0, 74.0, CREAM);
                    self.i_pose(bx + bw * 0.5, y + 212.0, 104.0, i as u8, INK);
                    ui.rr(bx + 24.0, y + 140.0, 54.0, 54.0, 14.0, SUN);
                    ui.mid(&(i + 1).to_string(), bx + 51.0, y + 180.0, 36.0, INK, true);
                    ui.mid(t(l, &format!("pose{i}")), bx + bw * 0.5, y + 332.0, 36.0, INK, true);
                    ui.para(t(l, &format!("pose{i}x")), bx + 28.0, y + 370.0, bw - 56.0, 26.0, SOFT, false, 3);
                }
                for i in 0..4 {
                    let (bx, by) = (x + 60.0 + (i % 2) as f32 * (cw - 100.0) * 0.5, y + 490.0 + (i / 2) as f32 * 112.0);
                    ui.rr(bx, by, 70.0, 70.0, 18.0, SUN);
                    if crate::plat::touch() { match i { 0 => ui.i_pin(bx + 35.0, by + 35.0, 46.0), 1 => self.flag(bx + 35.0, by + 35.0, 46.0), 2 => self.i_wheels(bx + 35.0, by + 37.0, 50.0, 0), _ => ui.i_bino(bx + 35.0, by + 37.0, 46.0) } }
                    else { ui.mid(["M", "J", "E", "F"][i], bx + 35.0, by + 50.0, 42.0, INK, true); }
                    ui.para(t(l, &format!("key{i}")), bx + 90.0, by + 30.0, (cw - 100.0) * 0.5 - 130.0, 27.0, INK, false, 2);
                }
                ui.pill(x + cw - 60.0 - 300.0, y + ch - 118.0, 300.0, 84.0, t(l, "next"), SUN, 40.0)
            }
            3 | 4 | 5 => {
                ui.i_pin(96.0, 74.0, 62.0);
                ui.text(t(l, "hab_t"), 140.0, 92.0, 48.0, INK, true);
                let list: &[Hab] = if page == 3 { &[Hab::Forest, Hab::Edge, Hab::Stream, Hab::Park] } else if page == 4 { &[Hab::Sand, Hab::Rocks, Hab::Wet, Hab::River] } else { &[Hab::Grass, Hab::Cliff, Hab::Lake] };
                let gw = (w - 100.0 - 20.0) * 0.5;
                let mut open = None;
                for (q, h) in list.iter().enumerate() {
                    let (x, y) = (50.0 + (q % 2) as f32 * (gw + 20.0), 126.0 + (q / 2) as f32 * 424.0);
                    let ui = &self.ui;
                    ui.card(x, y, gw, 408.0, 36.0, CREAM);
                    if let Some(p) = self.habs.get(*h as usize) { ui.picture(p, x + 14.0, y + 14.0, 340.0, 196.0, CREAM); }
                    ui.dot(x + 392.0, y + 44.0, 22.0, INK);
                    ui.mid(&(*h as usize + 1).to_string(), x + 392.0, y + 54.0, 28.0, CREAM, true);
                    { let n = crate::lang::p(l, &info(*h).name); ui.text(n, x + 426.0, y + 56.0, (36.0 * (gw - 446.0) / ui.width(n, 36.0, true)).min(36.0), INK, true); }
                    ui.para(crate::lang::p(l, &info(*h).text), x + 374.0, y + 98.0, gw - 396.0, 25.0, SOFT, false, 4);
                    let v: Vec<usize> = (0..SPECIES.len()).filter(|i| (page == 5) != (0..3).any(|k| SPECIES[*i].month[k].iter().any(|m| *m > 0.0))).filter(|i| life(*i).home.iter().take(2).any(|q| q == h) || life(*i).home[0] == *h).collect();
                    let n = v.len().min(6);
                    let cw = ((gw - 28.0 - 5.0 * 10.0) / 6.0).min(150.0);
                    for (k_, i) in v.iter().take(n).enumerate() { if self.cell(*i, x + 14.0 + k_ as f32 * (cw + 10.0), y + 222.0, cw, 174.0) { open = Some(*i); } }
                }
                if let Some(i) = open { self.au.play("click", 0.5); self.back = Scr::Intro(page); self.res = None; self.go(Scr::Card(i, false)); return false; }
                self.ui.pill(w - 50.0 - 330.0, 984.0, 330.0, 76.0, t(l, "next"), SUN, 38.0)
            }
            _ => {
                ui.i_feather(96.0, 74.0, 62.0, TURQ);
                ui.text(t(l, if page == 6 { "i3t" } else { "i4t" }), 140.0, 92.0, 48.0, INK, true);
                let mut open = None;
                // first Vietnam, then the other countries
                let v: Vec<usize> = (0..SPECIES.len()).filter(|i| (page == 6) == (0..3).any(|k| SPECIES[*i].month[k].iter().any(|m| *m > 0.0))).collect();
                let n = if v.len() > 24 { 12 } else { 8 };
                let gw = (w - 100.0 - (n - 1) as f32 * 12.0) / n as f32;
                for (q, i) in v.iter().enumerate() { if self.cell(*i, 50.0 + (q % n) as f32 * (gw + 12.0), 130.0 + (q / n) as f32 * 282.0, gw, 270.0) { open = Some(*i); } }
                self.ui.text(t(l, "tapcard"), 54.0, 1034.0, 28.0, SOFT, false);
                if let Some(i) = open { self.au.play("click", 0.5); self.back = Scr::Intro(page); self.res = None; self.go(Scr::Card(i, false)); return false; }
                self.ui.pill(w - 50.0 - 330.0, 984.0, 330.0, 76.0, t(l, "next"), SUN, 38.0)
            }
        }
    }
    /// little person: standing, crouching, lying
    pub fn i_pose(&self, x: f32, y: f32, u: f32, p: u8, c: Color) {
        let ui = &self.ui;
        match p {
            0 => { ui.dot(x, y - 0.36 * u, 0.13 * u, c); ui.rr(x - 0.13 * u, y - 0.20 * u, 0.26 * u, 0.36 * u, 0.09 * u, c); ui.rr(x - 0.12 * u, y + 0.10 * u, 0.10 * u, 0.38 * u, 0.04 * u, c); ui.rr(x + 0.02 * u, y + 0.10 * u, 0.10 * u, 0.38 * u, 0.04 * u, c); }
            1 => { ui.dot(x + 0.12 * u, y - 0.16 * u, 0.13 * u, c); ui.tri([(x - 0.20 * u, y + 0.24 * u), (x + 0.02 * u, y - 0.06 * u), (x + 0.20 * u, y + 0.06 * u)], c); ui.tri([(x - 0.20 * u, y + 0.24 * u), (x + 0.20 * u, y + 0.06 * u), (x - 0.02 * u, y + 0.34 * u)], c); ui.rr(x - 0.02 * u, y + 0.16 * u, 0.26 * u, 0.10 * u, 0.04 * u, c); ui.rr(x + 0.14 * u, y + 0.16 * u, 0.10 * u, 0.32 * u, 0.04 * u, c); ui.rr(x - 0.20 * u, y + 0.38 * u, 0.28 * u, 0.10 * u, 0.04 * u, c); }
            // running: body leans forward, long steps
            3 => {
                let bar = |a: (f32, f32), b: (f32, f32), t: f32| { let (ax, ay, bx, by) = (x + a.0 * u, y + a.1 * u, x + b.0 * u, y + b.1 * u); let l = (bx - ax).hypot(by - ay).max(0.01); let (nx, ny) = (-(by - ay) / l * t * u * 0.5, (bx - ax) / l * t * u * 0.5); ui.tri([(ax + nx, ay + ny), (ax - nx, ay - ny), (bx - nx, by - ny)], c); ui.tri([(ax + nx, ay + ny), (bx - nx, by - ny), (bx + nx, by + ny)], c); ui.dot(ax, ay, t * u * 0.5, c); ui.dot(bx, by, t * u * 0.5, c); };
                ui.dot(x + 0.17 * u, y - 0.36 * u, 0.13 * u, c);
                bar((0.06, -0.16), (-0.04, 0.10), 0.20);
                bar((-0.04, 0.12), (0.18, 0.22), 0.11); bar((0.18, 0.22), (0.12, 0.44), 0.10);
                bar((-0.04, 0.12), (-0.16, 0.30), 0.11); bar((-0.16, 0.30), (-0.40, 0.28), 0.10);
                bar((0.08, -0.15), (0.24, 0.02), 0.08); bar((0.24, 0.02), (0.38, -0.08), 0.08);
                bar((0.04, -0.15), (-0.20, -0.10), 0.08); bar((-0.20, -0.10), (-0.26, 0.08), 0.08);
            }
            _ => { ui.dot(x + 0.36 * u, y + 0.08 * u, 0.13 * u, c); ui.rr(x - 0.12 * u, y + 0.10 * u, 0.36 * u, 0.22 * u, 0.09 * u, c); ui.rr(x - 0.48 * u, y + 0.18 * u, 0.42 * u, 0.12 * u, 0.05 * u, c); ui.rr(x + 0.20 * u, y + 0.24 * u, 0.26 * u, 0.08 * u, 0.03 * u, c); }
        }
    }

    // ------------------------------------------------ on top of the program
    /// marks over birds that were found with the binoculars, and the settings of the camera
    pub fn hud_camera(&mut self, on: &dyn Fn(Vec3) -> Option<(f32, f32)>) {
        use crate::outing::View as V;
        let (w, l) = (self.ui.w(), self.s.lang);
        let ui = &self.ui;
        let g = &self.g;
        if g.view != V::Camera {
            for (i, b) in g.birds.iter().enumerate() {
                if b.spotted <= 0.0 { continue; }
                let p = g.aim_point(i);
                let d = p.distance(g.pos);
                if d < 5.0 { continue; }
                if let Some((x, y)) = on(p + Vec3::Y * 0.25) {
                    if x < 20.0 || x > w - 20.0 || y < 60.0 || y > 1040.0 { continue; }
                    if g.view == V::Bino && ((x - w * 0.5).abs() > w * 0.5 - 170.0 || (y - 540.0).abs() > 410.0) { continue; }
                    let nm = if self.s.seen[b.sp].0 > 0 { crate::lang::p(l, &SPECIES[b.sp].name) } else { "?" };
                    let tx = format!("{nm}  {} m", d.round());
                    let bw = ui.width(&tx, 22.0, true) + 56.0;
                    let y = y - 46.0;
                    ui.rr(x - bw * 0.5, y - 20.0, bw, 38.0, 18.0, a(CREAM, 0.92));
                    ui.tri([(x - 9.0, y + 17.0), (x + 9.0, y + 17.0), (x, y + 31.0)], a(CREAM, 0.92));
                    ui.i_feather(x - bw * 0.5 + 24.0, y - 1.0, 24.0, TURQ);
                    ui.text(&tx, x - bw * 0.5 + 42.0, y + 7.0, 22.0, INK, true);
                }
            }
        }
        if g.view == V::Bino {
            // small rings: something with feathers sits there. Rest on it or turn the wheel to see what it is.
            if self.s.help { for (i, b) in g.birds.iter().enumerate() {
                let p = g.aim_point(i);
                if b.spotted > 0.0 || p.distance(g.eye()) > g.reach() { continue; }
                if let Some((x, y)) = on(p) { if (x - w * 0.5).abs() < w * 0.5 - 150.0 && (y - 540.0).abs() < 420.0 && (p - g.eye()).dot(g.look()) > 0.0 && g.place.clear(g.eye(), p) { let r = 24.0 + 3.0 * (g.t * 3.0 + b.seed).sin(); ui.arc(x, y, r, 3.5, 0.0, 3.1416, a(SUN, 0.9)); ui.arc(x, y, r, 3.5, 3.1416, 6.2832, a(SUN, 0.9)); } }
            } }
            if g.staring() > 0.0 && !crate::plat::touch() || g.birds.iter().enumerate().any(|(i, b)| b.spotted > 100.0 && { let v = g.aim_point(i) - g.eye(); v.normalize().dot(g.look()) > (g.fov() * 0.25).cos() }) {
                let tx = self.two(["Found!  Hold the right mouse button: camera", "Thấy rồi!  Giữ chuột phải: máy ảnh"]);
                let bw = ui.width(tx, 29.0, true) + 60.0;
                ui.rr(w * 0.5 - bw * 0.5, 940.0, bw, 58.0, 27.0, a(SUN, 0.95)); ui.mid(tx, w * 0.5, 979.0, 29.0, INK, true);
            }
            // small arrows at the edge: birds that are outside of the round view
            if self.s.help && g.near > 0.25 { for p in g.birds.iter().enumerate().filter(|(_, b)| b.spotted <= 0.0).map(|(i, _)| g.aim_point(i)).filter(|p| p.distance(g.eye()) < 60.0 && g.place.clear(g.eye(), *p)).take(4) {
                let v = p - g.eye();
                let (dy, dp) = (crate::outing::wrap(Outing::yaw_to(v) - g.look_yaw()), v.normalize().y.asin() - g.look_pitch());
                let d = vec2(-dy, -dp);
                if d.length() < g.fov() * 0.62 || dy.abs() > 1.0 { continue; }
                let n = d.normalize();
                let (x, y) = (w * 0.5 + n.x * (w * 0.5 - 190.0).min(700.0), 540.0 + n.y * 400.0);
                ui.tri([(x + n.x * 26.0, y + n.y * 26.0), (x - n.x * 12.0 - n.y * 20.0, y - n.y * 12.0 + n.x * 20.0), (x - n.x * 12.0 + n.y * 20.0, y - n.y * 12.0 - n.x * 20.0)], a(SUN, 0.95));
            } }
            let q = g.staring();
            ui.arc(w * 0.5, 540.0, 60.0, 5.0, 0.0, 6.2832, a(CREAM, 0.45));
            if q > 0.0 { ui.arc(w * 0.5, 540.0, 60.0, 9.0, -1.5708, -1.5708 + 6.2832 * q * 0.5, SUN); ui.arc(w * 0.5, 540.0, 60.0, 9.0, -1.5708 + 6.2832 * q * 0.5, -1.5708 + 6.2832 * q, SUN); }
            // from very wide to very near
            let nm = format!("{}   {} m", BINOS[g.bino].name.split(" (").next().unwrap(), g.reach().round());
            let bw = ui.width(&nm, 24.0, true) + 330.0;
            let x0 = w * 0.5 - bw * 0.5;
            ui.rr(x0, 1018.0, bw, 46.0, 22.0, a(CREAM, 0.92));
            ui.text(&nm, x0 + 24.0, 1049.0, 24.0, INK, true);
            let (bx, bl) = (x0 + bw - 226.0, 150.0);
            ui.arc(bx - 22.0, 1041.0, 9.0, 3.5, 0.0, 6.2832, INK);
            ui.rr(bx, 1036.0, bl, 9.0, 4.0, a(INK, 0.18));
            ui.dot(bx + bl * g.near, 1040.5, 12.0, SUN);
            ui.arc(bx + bl + 28.0, 1041.0, 14.0, 3.5, 0.0, 6.2832, INK);
        }
        if g.view == V::Camera {
            // the settings stand inside the frame, as in a real camera
            let d = g.dial;
            let (sh, f, iso) = g.values();
            let bw = 1240.0f32.min(w - 160.0);
            let k = bw / 1240.0;
            let (x0, y, h) = (w * 0.5 - bw * 0.5, 944.0, 86.0);
            ui.rr(x0, y, bw, h, 24.0, Color::new(0.06, 0.09, 0.09, 0.80));
            let at = |v: f32| x0 + v * k;
            // auto or manual
            ui.rr(at(14.0), y + 14.0, 116.0 * k, h - 28.0, 18.0, if d.manual { SUN } else { a(TURQ, 0.95) });
            ui.mid(t(l, if d.manual { "man_s" } else { "auto_s" }), at(72.0), y + 54.0, 27.0 * k, INK, true);
            if self.s.cam { ui.hot(at(4.0), y - 12.0, 136.0 * k, h + 24.0, 35); }
            let v = [format!("1/{sh}"), format!("f/{f}"), format!("ISO {iso}")];
            for i in 0..3 {
                let x = at(144.0 + i as f32 * 172.0);
                let on = d.manual && self.pick == i;
                if on { ui.rr(x, y + 7.0, 164.0 * k, h - 14.0, 18.0, SUN); }
                if d.manual && self.s.cam { ui.hot(x, y - 12.0, 164.0 * k, h + 24.0, 30 + i as u8); }
                ui.mid(t(l, ["cam0", "cam1", "cam2"][i]), x + 82.0 * k, y + 30.0, 18.0 * k, if on { INK } else { a(CREAM, 0.75) }, true);
                ui.mid(&v[i], x + 82.0 * k, y + 65.0, 32.0 * k, if on { INK } else { CREAM }, true);
                if on { for s in [-1.0f32, 1.0] { let (cx, cy) = (x + 82.0 * k + s * 70.0 * k, y + 43.0); ui.tri([(cx - 7.0, cy + 3.0 * s), (cx + 7.0, cy + 3.0 * s), (cx, cy - 10.0 * s)], INK); } }
            }
            // light meter: words as well as the mark
            let (mx, mw) = (at(672.0), 250.0 * k);
            let o = g.over().clamp(-3.0, 3.0);
            ui.rr(mx + mw * 0.5 - mw / 6.0, y + 20.0, mw / 3.0, 22.0, 7.0, a(LEAF, 0.75));
            for i in -3..=3 { let x = mx + mw * 0.5 + i as f32 * mw / 6.2; ui.rr(x - 1.5, y + if i == 0 { 16.0 } else { 23.0 }, 3.0, if i == 0 { 30.0 } else { 16.0 }, 1.5, CREAM); }
            let x = mx + mw * 0.5 + o * mw / 6.2;
            ui.tri([(x - 10.0, y + 10.0), (x + 10.0, y + 10.0), (x, y + 28.0)], SUN);
            let k_ = if o > 1.05 { "bright" } else if o < -1.05 { "dark" } else { "good" };
            ui.mid(t(l, k_), mx + mw * 0.5, y + 71.0, 23.0 * k, CREAM, true);
            // how near the lens looks, and the breath
            ui.mid(&format!("{} mm", g.mm.round()), at(1012.0), y + 56.0, 34.0 * k, CREAM, true);
            ui.i_camera(at(1120.0), y + 30.0, 34.0 * k, CREAM);
            ui.rr(at(1092.0), y + 58.0, 128.0 * k, 12.0, 6.0, a(CREAM, 0.25));
            ui.rr(at(1092.0), y + 58.0, 128.0 * k * g.breath, 12.0, 6.0, TURQ);
            if self.s.cam && !d.manual { let tx = t(l, "autom"); let tw = ui.width(tx, 23.0, true) + 40.0; ui.rr(at(14.0), y - 48.0, tw, 38.0, 18.0, a(CREAM, 0.88)); ui.text(tx, at(14.0) + 20.0, y - 21.0, 23.0, INK, true); }
        }
    }
    /// buttons for two thumbs
    pub fn hud_fingers(&self) {
        use crate::outing::View as V;
        let (w, l) = (self.ui.w(), self.s.lang);
        let (ui, g) = (&self.ui, &self.g);
        // the walking thumb
        let (o, p) = match self.f_walk { Some(f) => ((f.1.x, f.1.y), (f.2.x, f.2.y)), None => ((230.0, 850.0), (230.0, 850.0)) };
        let al = if self.f_walk.is_some() { 0.34 } else { 0.18 };
        ui.dot(o.0, o.1, 132.0, a(CREAM, al));
        ui.arc(o.0, o.1, 132.0, 5.0, 0.0, 3.1416, a(INK, 0.22));
        ui.arc(o.0, o.1, 132.0, 5.0, 3.1416, 6.2832, a(INK, 0.22));
        ui.dot(p.0, p.1, 56.0, a(CREAM, 0.80));
        if g.drive.is_some() && !g.parked() && !g.guest() { return; }
        match g.view {
            V::Camera => {
                ui.finger(w - 190.0, 640.0, 112.0, 3, true);
                ui.dot(w - 190.0, 640.0, 84.0, CREAM);
                ui.dot(w - 190.0, 640.0, 60.0, RED);
                for (i, y) in [540.0f32, 730.0].into_iter().enumerate() {
                    ui.finger(w - 420.0, y, 74.0, 4 + i as u8, false);
                    ui.rr(w - 420.0 - 30.0, y - 6.0, 60.0, 12.0, 5.0, INK);
                    if i == 0 { ui.rr(w - 420.0 - 6.0, y - 30.0, 12.0, 60.0, 5.0, INK); }
                }
                ui.finger(w - 190.0, 900.0, 84.0, 1, true);
                ui.i_camera(w - 190.0, 900.0, 92.0, INK);
                if self.s.cam && g.dial.manual { for (i, y) in [300.0f32, 470.0].into_iter().enumerate() { ui.finger(150.0, y, 72.0, 33 + i as u8, false); let s = if i == 0 { 1.0 } else { -1.0 }; ui.tri([(150.0 - 32.0, y + 18.0 * s), (150.0 + 32.0, y + 18.0 * s), (150.0, y - 28.0 * s)], INK); } }
            }
            V::Bino => {
                for (i, y) in [520.0f32, 700.0].into_iter().enumerate() {
                    ui.finger(w - 190.0, y, 74.0, 4 + i as u8, false);
                    ui.rr(w - 190.0 - 30.0, y - 6.0, 60.0, 12.0, 5.0, INK);
                    if i == 0 { ui.rr(w - 190.0 - 6.0, y - 30.0, 12.0, 60.0, 5.0, INK); }
                }
                ui.finger(w - 400.0, 900.0, 84.0, 2, true);
                ui.i_bino(w - 400.0, 900.0, 92.0);
                ui.finger(w - 190.0, 900.0, 84.0, 1, false);
                ui.i_camera(w - 190.0, 900.0, 92.0, INK);
            }
            V::Walk => {
                ui.finger(w - 170.0, 720.0, 98.0, 1, false);
                ui.i_camera(w - 170.0, 720.0, 112.0, INK);
                ui.finger(w - 385.0, 750.0, 78.0, 2, false);
                ui.i_bino(w - 385.0, 750.0, 88.0);
                if g.drive.is_some() { return; }
                // jump: a small arrow upwards
                ui.finger(w - 565.0, 765.0, 64.0, 21, false);
                ui.tri([(w - 565.0 - 30.0, 762.0), (w - 565.0 + 30.0, 762.0), (w - 565.0, 728.0)], INK);
                ui.rr(w - 565.0 - 10.0, 760.0, 20.0, 34.0, 6.0, INK);
                let now = if g.flat > 0.5 { 2 } else if g.crouch > 0.5 { 1 } else if self.stance == 3 || g.speed > 3.2 { 3 } else { 0 };
                for (k, i) in [0u8, 3, 1, 2].into_iter().enumerate() {
                    let x = w - 48.0 - 588.0 + k as f32 * 150.0;
                    ui.card(x, 890.0, 138.0, 140.0, 34.0, if now == i { SUN } else { a(CREAM, 0.88) });
                    ui.hot(x - 5.0, 880.0, 148.0, 165.0, 10 + i);
                    self.i_pose(x + 69.0, 940.0, 78.0, i, INK);
                    let nm = t(l, &format!("pose{i}s"));
                    ui.mid(nm, x + 69.0, 1018.0, 27.0, INK, true);
                }
            }
        }
    }
    pub fn hud_more(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let walk = self.g.view == crate::outing::View::Walk;
        // searching for the mission: what to do, and how many
        if self.g.view == crate::outing::View::Bino && self.s.walk >= DONE { if let Some(Goal::Spot(n)) = self.mission().map(|m| &m.what) {
            let ui = &self.ui;
            let tx = format!("{}     {} / {n}", self.two(["Turn to a yellow ring and stay on the bird.  Wheel: nearer", "Xoay đến vòng vàng và giữ yên trên con chim.  Lăn chuột: gần hơn"]), self.mission_count().min(*n));
            let bw = ui.width(&tx, 29.0, true) + 64.0;
            ui.card(w * 0.5 - bw * 0.5, 26.0, bw, 68.0, 32.0, a(CREAM, 0.97));
            ui.mid(&tx, w * 0.5, 70.0, 29.0, INK, true);
        } }
        if walk {
            self.minimap();
            let ui = &self.ui;
            // the mission
            if self.s.walk < DONE && self.g.place.kind == 0 { self.task(); } else if let Some(m) = self.mission() {
                let (bw, x) = (560.0, w - 48.0 - 560.0);
                let n = need(self.s.mis);
                let hh = self.mission_h();
                ui.card(x, 44.0, bw, hh, 30.0, a(CREAM, 0.95));
                self.flag(x + 48.0, 44.0 + 48.0, 54.0);
                ui.hot(x, 34.0, bw, hh + 20.0, 22);
                let far = self.target().map(|p| p.distance(self.g.pos));
                let head = match far { Some(d) if d > 6.0 => format!("{} {}   {} m", t(l, "mission"), self.s.mis + 1, (d / 5.0).round() as i32 * 5), _ => format!("{} {}", t(l, "mission"), self.s.mis + 1) };
                ui.text(&head, x + 92.0, 78.0, 23.0, TURQ_D, true);
                ui.para(crate::lang::p(l, &m.goal), x + 92.0, 110.0, bw - 116.0, 27.0, INK, true, 3);
                if let Some((key, tx)) = self.how() {
                    let y = 44.0 + hh - 52.0 - if n > 1 { 34.0 } else { 0.0 };
                    let kw = if key.is_empty() { 0.0 } else { ui.width(key, 24.0, true) + 24.0 };
                    if kw > 0.0 { ui.rr(x + 92.0, y, kw, 36.0, 11.0, SUN); ui.mid(key, x + 92.0 + kw * 0.5, y + 27.0, 24.0, INK, true); }
                    ui.text(tx, x + 92.0 + kw + if kw > 0.0 { 12.0 } else { 0.0 }, y + 26.0, 23.0, TURQ_D, true);
                }
                if n > 1 { let c = self.mission_count().min(n); let y = 44.0 + hh - 38.0; ui.rr(x + 92.0, y, 340.0, 18.0, 9.0, a(INK, 0.12)); if c > 0 { ui.rr(x + 92.0, y, 340.0 * c as f32 / n as f32, 18.0, 9.0, LEAF); } ui.text(&format!("{c} / {n}"), x + 448.0, y + 18.0, 26.0, INK, true); }
            }
            // how you move, or how fast you drive
            if self.g.driver && self.c.tour.is_some() {} else if let Some(i) = self.g.drive {
                let v = format!("{} km/h", (self.g.speed * 3.6).round() as i32);
                let bw = ui.width(&v, 38.0, true) + 118.0;
                ui.card(w - 48.0 - bw, 976.0, bw, 76.0, 36.0, a(CREAM, 0.95));
                self.i_wheels(w - 48.0 - bw + 50.0, 1012.0, 52.0, self.g.cars[i].kind);
                ui.text(&v, w - 48.0 - bw + 92.0, 1027.0, 38.0, INK, true);
                // autopilot: where to and how far, or how to start it
                let tx = match &self.g.pilot {
                    Some(p) => { let d = p.path.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>(); format!("{}{}   {} m", if self.g.driver { self.drv(["{} DRIVES", "{} LÁI"]).to_uppercase() } else { t(l, "ap_on").to_string() }, if self.goal.is_empty() { String::new() } else { format!(": {}", self.goal) }, (d / 5.0).round() as i32 * 5) }
                    None if self.g.driver => self.drv(["M  map: click where {} should drive", "M  bản đồ: bấm vào nơi muốn {} chở đến"]),
                    None => t(l, if crate::plat::touch() { "ap_how_t" } else { "ap_how" }).to_string(),
                };
                let on = self.g.pilot.is_some();
                let z = if on { 28.0 } else { 23.0 };
                let bw = ui.width(&tx, z, true) + 48.0;
                ui.card(w - 48.0 - bw, 900.0, bw, 60.0, 28.0, if on { SUN } else { a(CREAM, 0.88) });
                ui.text(&tx, w - 24.0 - bw, 939.0, z, INK, true);
            } else if !crate::plat::touch() {
                let now = if self.g.flat > 0.5 { 2 } else if self.g.crouch > 0.5 { 1 } else if self.stance == 3 || (self.g.speed > 3.2 && !self.g.bike) { 3 } else { 0 };
                for (k, i) in [0u8, 3, 1, 2].into_iter().enumerate() {
                    let x = w - 48.0 - 452.0 + k as f32 * 116.0;
                    ui.card(x, 952.0, 104.0, 100.0, 28.0, if now == i { SUN } else { a(CREAM, 0.85) });
                    self.i_pose(x + 60.0, 992.0, 58.0, i, INK);
                    ui.text(["1", "2", "3", "R"][i as usize], x + 13.0, 982.0, 25.0, SOFT, true);
                    let nm = t(l, &format!("pose{i}s"));
                    ui.mid(nm, x + 52.0, 1043.0, if ui.width(nm, 21.0, true) > 98.0 { 17.0 } else { 21.0 }, INK, true);
                }
            }
            if self.test {
                let q = self.g.pos;
                let v = [format!("TEST MODE   {:.0}, {:.0}", q.x, q.z), format!("T  fast: {}", if self.g.fast { "ON  (Shift = faster)" } else { "off" }), "M  map, click = go there    [ ]  other place".into(), "F1 F2 F3  change the map".into(), "PgUp PgDn  hour    Home  month".into(), "F5  finish the mission".into(), "J S M  end the test mode".into()];
                ui.rr(48.0, 262.0, 430.0, 215.0, 22.0, a(SUN, 0.85));
                for (i, x) in v.iter().enumerate() { ui.text(x, 66.0, 290.0 + i as f32 * 29.0, 23.0, INK, true); }
            }
            // key E
            if let Some(u) = self.g.usable() {
                use crate::outing::Use::*;
                let k_ = match u { Ride(i) => match self.g.cars[i].kind { 1 => "e_jeep", 0 => "e_scooter", 2 if self.c.rent => "e_row", _ => "e_boat" }, Leave => "e_leave", Trash(_) => "e_trash", Snare(_) => "e_snare", School => "e_school", Road => "e_road" };
                if (u != Leave || self.g.speed < 0.6) && (matches!(u, Ride(_)) || !(self.s.walk < DONE && self.g.place.kind == 0)) {
                    let tx = t(l, k_);
                    let bw = ui.width(tx, 33.0, true) + 132.0;
                    let y = 700.0;
                    ui.card(w * 0.5 - bw * 0.5, y, bw, 78.0, 34.0, a(CREAM, 0.97));
                    ui.rr(w * 0.5 - bw * 0.5 + 16.0, y + 13.0, 54.0, 52.0, 14.0, SUN);
                    ui.hot(w * 0.5 - bw * 0.5 - 20.0, y - 25.0, bw + 40.0, 128.0, 20);
                    ui.mid(if crate::plat::touch() { "!" } else { "E" }, w * 0.5 - bw * 0.5 + 43.0, y + 52.0, 38.0, INK, true);
                    ui.text(tx, w * 0.5 - bw * 0.5 + 90.0, y + 51.0, 33.0, INK, true);
                }
            }
            // the mission with the binoculars: which key, in large letters, until the first bird is found
            else if matches!(self.mission().map(|m| &m.what), Some(Goal::Spot(_))) && self.mission_count() == 0 && self.s.walk >= DONE && self.g.speed < 0.6 && !crate::plat::touch() && self.toast.1 <= 0.0 {
                let tx = self.two(["Look through the binoculars", "Nhìn qua ống nhòm"]);
                let bw = ui.width(tx, 33.0, true) + 132.0;
                ui.card(w * 0.5 - bw * 0.5, 700.0, bw, 78.0, 34.0, a(CREAM, 0.97));
                ui.rr(w * 0.5 - bw * 0.5 + 16.0, 713.0, 54.0, 52.0, 14.0, SUN);
                ui.mid("F", w * 0.5 - bw * 0.5 + 43.0, 752.0, 38.0, INK, true);
                ui.text(tx, w * 0.5 - bw * 0.5 + 90.0, 751.0, 33.0, INK, true);
            }
            // a new habitat begins
            if self.zone.2 > 0.0 && self.g.drive.is_none() && self.s.walk >= DONE {
                let al = self.zone.2.min(1.0);
                let h = self.zone.0;
                let v: Vec<&str> = (0..SPECIES.len()).filter(|i| fits(*i, h) && self.g.chance(*i) > 0.0).map(|i| crate::lang::p(l, &SPECIES[i].name)).take(3).collect();
                let line = if v.is_empty() { String::new() } else { format!("{}: {}", t(l, "lookfor2"), v.join(crate::lang::comma(l))) };
                let bw = (ui.width(&line, 25.0, false).max(ui.width(crate::lang::p(l, &info(h).name), 40.0, true)) + 90.0).min(1000.0);
                // between the clock and the mission card
                let (x0, x1) = (if crate::plat::touch() { 460.0 } else { 290.0 }, w - 48.0 - 560.0 - 20.0);
                let bw = bw.min(x1 - x0);
                let x = (w * 0.5 - bw * 0.5 - 60.0).clamp(x0, (x1 - bw).max(x0));
                ui.card(x, 150.0, bw, 116.0, 36.0, a(CREAM, 0.94 * al));
                ui.mid(crate::lang::p(l, &info(h).name), x + bw * 0.5, 200.0, 40.0, a(INK, al), true);
                ui.mid(&line, x + bw * 0.5, 240.0, { let mut z = 25.0; while ui.width(&line, z, false) > bw - 40.0 && z > 12.0 { z -= 0.5; } z }, a(SOFT, al), false);
            }
        }
        // first steps
        if self.s.help && self.s.hint < HINTS && self.toast.1 <= 0.0 && self.c.now.is_none() && self.s.walk >= DONE && self.c.tour.is_none() {
            let ui = &self.ui;
            let i = self.s.hint;
            let keys: &[&str] = [&["W", "A", "S", "D"][..], &["2", "3", "1"], &["F"], &["R"], &["M"], &["E"], &["W", "S"], &["E"], &["J"]][i as usize];
            let tx = t(l, ["ht0", "ht1", "ht2", "ht3", "ht4", "ht5", "ht6", "ht7", "ht8"][i as usize]);
            let touch = crate::plat::touch();
            let kw = if touch { 56.0 } else if i == 3 { 70.0 } else { keys.len() as f32 * 60.0 };
            let tw = 700.0f32.min(ui.width(tx, 31.0, true) + 4.0);
            let lines = if ui.width(tx, 31.0, true) > 700.0 { 2.0 } else { 1.0 };
            let bw = kw + tw + 100.0;
            let (x, hh) = (w * 0.5 - bw * 0.5, 50.0 + 42.0 * lines);
            let y = if touch { if walk { if w > 1900.0 { 1046.0 - hh } else { 680.0 - hh } } else { 930.0 - hh } } else if walk { 1046.0 - hh } else { 850.0 };
            // above the four figures, when it would touch them
            let y = if walk && !touch && x + bw > w - 512.0 { y - 112.0 } else { y };
            ui.card(x, y, bw, hh, 34.0, a(CREAM, 0.97));
            ui.rr(x, y, 14.0, hh, 7.0, TURQ);
            let ky = y + hh * 0.5 - 26.0;
            if touch { ui.i_feather(x + 62.0, ky + 26.0, 50.0, TURQ); }
            else if i == 3 { ui.rr(x + 38.0, ky - 4.0, 44.0, 60.0, 20.0, INK); ui.rr(x + 61.0, ky - 1.0, 18.0, 25.0, 8.0, SUN); ui.rr(x + 41.0, ky - 1.0, 18.0, 25.0, 8.0, CREAM); }
            else { for (q, k_) in keys.iter().enumerate() { let kx = x + 36.0 + q as f32 * 60.0; ui.rr(kx, ky, 52.0, 52.0, 14.0, SUN); ui.mid(k_, kx + 26.0, ky + 38.0, 34.0, INK, true); } }
            ui.para(tx, x + 60.0 + kw, y + 25.0 + 31.0 * 0.72 + if lines > 1.0 { 4.0 } else { 0.0 }, tw + 6.0, 31.0, INK, true, 2);
            let q = format!("{} / {}", i + 1, HINTS);
            ui.text(&q, x + bw - ui.width(&q, 19.0, true) - 20.0, y + hh - 10.0, 19.0, SOFT, true);
        }
    }
    /// is the step of the first lesson done?
    pub fn hints(&mut self, dt: f32) {
        let h = self.g.here();
        if self.c.tour.is_some() { return; }
        // the banner of a habitat waits until you have really arrived
        if h != self.zone.0 { self.zone.1 += dt; if self.zone.1 > 1.2 { self.zone = (h, 0.0, if self.s.hint >= HINTS || self.s.hint < 1 { 6.0 } else { 0.0 }); } } else { self.zone.1 = 0.0; }
        self.zone.2 -= dt;
        if self.s.hint >= HINTS { return; }
        self.hint_t += dt;
        self.walked += self.g.speed * dt * if self.g.drive.is_none() { 1.0 } else { 0.0 };
        if self.g.flat > 0.8 { self.lain = true; }
        let ok = match self.s.hint {
            0 => self.walked > 7.0,
            1 => self.lain && self.g.flat < 0.3 && self.g.crouch < 0.4,
            2 => self.g.view == crate::outing::View::Bino && self.hint_t > 1.2,
            3 => self.g.view == crate::outing::View::Camera && self.hint_t > 1.5,
            4 => self.saw_map,
            5 => self.g.drive.is_some(),
            6 => self.g.drive.is_some() && self.g.speed > 5.0 && self.hint_t > 2.5,
            7 => self.g.drive.is_none(),
            _ => self.hint_t > 9.0,
        };
        if ok || self.hint_t > 60.0 { self.s.hint += 1; self.hint_t = 0.0; self.walked = 0.0; self.au.play("coin", 0.35); if self.s.hint == HINTS { self.keep(); } }
    }
}
