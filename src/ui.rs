//! Screens in the same cute low poly style: rounded cards, little bird and feather icons, big buttons, few words.
use macroquad::prelude::*;

pub struct Ui {
    bold: Font,
    med: Font,
    /// Chinese, Japanese and Korean: normal and bold
    east: [[Font; 2]; 3],
    pub lang: usize,
    /// letters that the bold fonts of Chinese and Japanese have; others (names) are written in the normal one
    thick: [std::collections::HashSet<char>; 2],
    /// mouse in the 1080 high picture, and was it clicked in this frame
    pub m: (f32, f32),
    pub click: bool,
    pub down: bool,
    pub over: std::cell::Cell<bool>,
    /// buttons of the last picture, and the one chosen with the arrow keys (its middle)
    pub all: std::cell::RefCell<Vec<(f32, f32, f32, f32)>>,
    pub sel: Option<(f32, f32)>,
    /// the button for Enter when nothing is chosen
    pub first: std::cell::Cell<Option<(f32, f32)>>,
    /// the page is new and the mouse has not moved: the main button is chosen already
    pub auto: bool,
    old_m: (f32, f32),
    /// places for fingers in this picture: x, y, w, h, what
    pub hot: std::cell::RefCell<Vec<(f32, f32, f32, f32, u8)>>,
}

pub const INK: Color = Color::new(0.13, 0.30, 0.29, 1.0);
pub const SOFT: Color = Color::new(0.38, 0.47, 0.44, 1.0);
pub const CREAM: Color = Color::new(1.0, 0.985, 0.94, 1.0);
pub const SUN: Color = Color::new(1.0, 0.80, 0.27, 1.0);
pub const TURQ: Color = Color::new(0.07, 0.68, 0.88, 1.0);
pub const CHOC: Color = Color::new(0.45, 0.20, 0.12, 1.0);
pub const RED: Color = Color::new(0.90, 0.27, 0.18, 1.0);
pub const LEAF: Color = Color::new(0.40, 0.68, 0.28, 1.0);

pub fn a(c: Color, al: f32) -> Color {
    Color::new(c.r, c.g, c.b, al)
}
pub fn k(c: Color, m: f32) -> Color {
    Color::new(c.r * m, c.g * m, c.b * m, c.a)
}

impl Ui {
    pub fn new() -> Ui {
        let bold = load_ttf_font_from_bytes(include_bytes!("../assets/Baloo2-700.ttf")).unwrap();
        let med = load_ttf_font_from_bytes(include_bytes!("../assets/Baloo2-500.ttf")).unwrap();
        macro_rules! f { ($n:literal) => { load_ttf_font_from_bytes(include_bytes!(concat!("../assets/", $n, ".ttf"))).unwrap() } }
        let east = [[f!("zh500"), f!("zh700")], [f!("ja500"), f!("ja700")], [f!("ko"), f!("ko")]];
        let thick = [0, 1].map(|i| crate::more::MORE.iter().flat_map(|m| m.1[i].chars()).chain("、。，！？：；（）「」『』“”‘’…～・ー中文日本語".chars()).collect());
        Ui { east, lang: 0, thick, bold, med, m: (0.0, 0.0), click: false, down: false, over: std::cell::Cell::new(false), all: Default::default(), sel: None, first: Default::default(), auto: false, old_m: (0.0, 0.0), hot: Default::default() }
    }
    pub fn s(&self) -> f32 {
        screen_height() / 1080.0
    }
    pub fn rr(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        let s = self.s();
        let (x, y, w, h, r) = (x * s, y * s, w * s, h * s, (r * s).min(w * s / 2.0).min(h * s / 2.0));
        draw_rectangle(x + r, y, w - 2.0 * r, h, c);
        draw_rectangle(x, y + r, r, h - 2.0 * r, c);
        draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
        // quarter circles as fans, so see-through colours do not overlap
        for (cx, cy, a0) in [(x + r, y + r, 180.0f32), (x + w - r, y + r, 270.0), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0)] {
            let n = 10;
            for i in 0..n {
                let t0 = (a0 + 90.0 * i as f32 / n as f32).to_radians();
                let t1 = (a0 + 90.0 * (i + 1) as f32 / n as f32).to_radians();
                draw_triangle(vec2(cx, cy), vec2(cx + t0.cos() * r, cy + t0.sin() * r), vec2(cx + t1.cos() * r, cy + t1.sin() * r), c);
            }
        }
    }
    pub fn card(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        for i in 0..7 {
            let g = i as f32 * 2.5;
            self.rr(x - g, y - g + 9.0, w + 2.0 * g, h + 2.0 * g, r + g, Color::new(0.10, 0.22, 0.20, 0.028));
        }
        self.rr(x, y, w, h, r, c);
    }
    /// pieces of a text with the font for each: Baloo has no letters of East Asia
    fn runs<'a>(&'a self, t: &'a str) -> impl Iterator<Item = (&'a str, usize)> {
        let han = if self.lang == 3 { 2 } else { 1 };
        let kind = move |c: char| { let k_ = match c as u32 { 0xAC00..=0xD7A3 | 0x3131..=0x318E => 3, 0x3040..=0x30FF => 2, 0x2E80..=0x9FFF | 0xFF00..=0xFFEF => han, _ => 0usize }; if (k_ == 1 || k_ == 2) && !self.thick[k_ - 1].contains(&c) { k_ + 3 } else { k_ } };
        let mut rest = t;
        std::iter::from_fn(move || {
            let k0 = kind(rest.chars().next()?);
            let e = rest.char_indices().find(|c| kind(c.1) != k0).map_or(rest.len(), |c| c.0);
            let (a, b) = rest.split_at(e);
            rest = b;
            Some((a, k0))
        })
    }
    /// font, size of the letters in the font picture, scale. East Asia has thousands of letters: only a few sizes are kept and scaled
    fn face(&self, k_: usize, px: f32, bold: bool) -> (&Font, u16, f32) {
        let (k_, bold) = if k_ > 3 { (k_ - 3, false) } else { (k_, bold) };
        if k_ == 0 { return (if bold { &self.bold } else { &self.med }, px.round() as u16, 1.0); }
        let px = px * if k_ == 3 { 1.0 } else { 0.90 };
        let step = if px <= 20.0 { 4.0 } else { 8.0 };
        let fs = ((px / step).ceil() * step).max(8.0);
        (&self.east[k_ - 1][bold as usize], fs as u16, px / fs)
    }
    pub fn text(&self, t: &str, x: f32, y: f32, size: f32, c: Color, bold: bool) -> f32 {
        let s = self.s();
        let mut w = 0.0;
        for (r, k_) in self.runs(t) {
            let (font, fs, sc) = self.face(k_, size * s, bold);
            draw_text_ex(r, x * s + w, y * s, TextParams { font: Some(font), font_size: fs, font_scale: sc, color: c, ..Default::default() });
            w += measure_text(r, Some(font), fs, sc).width;
        }
        w / s
    }
    pub fn width(&self, t: &str, size: f32, bold: bool) -> f32 {
        let s = self.s();
        self.runs(t).map(|(r, k_)| { let (font, fs, sc) = self.face(k_, size * s, bold); measure_text(r, Some(font), fs, sc).width }).sum::<f32>() / s
    }
    pub fn tri(&self, p: [(f32, f32); 3], c: Color) {
        let s = self.s();
        draw_triangle(vec2(p[0].0 * s, p[0].1 * s), vec2(p[1].0 * s, p[1].1 * s), vec2(p[2].0 * s, p[2].1 * s), c);
    }
    pub fn dot(&self, x: f32, y: f32, r: f32, c: Color) {
        let s = self.s();
        draw_poly(x * s, y * s, 28, r * s, 0.0, c);
    }

    // --- little low poly icons, drawn in a box of size u around (x, y) ---
    /// the kingfisher: folded-paper bird
    pub fn i_bird(&self, x: f32, y: f32, u: f32) {
        let p = |a: f32, b: f32| (x + a * u, y + b * u);
        self.tri([p(-0.50, 0.42), p(-0.20, 0.10), p(-0.10, 0.34)], k(TURQ, 0.8)); // tail
        self.tri([p(-0.30, 0.20), p(0.10, -0.25), p(0.22, 0.30)], CHOC); // body
        self.tri([p(-0.30, 0.20), p(0.22, 0.30), p(-0.05, 0.42)], k(CHOC, 0.85));
        self.tri([p(-0.34, 0.24), p(0.02, -0.16), p(-0.02, 0.24)], TURQ); // wing
        self.tri([p(0.10, -0.02), p(0.26, 0.05), p(0.20, 0.30)], WHITE); // breast
        self.tri([p(-0.02, -0.26), p(0.26, -0.44), p(0.30, -0.08)], CHOC); // head
        self.tri([p(-0.02, -0.26), p(0.30, -0.08), p(0.10, -0.02)], k(CHOC, 0.86));
        self.tri([p(0.27, -0.33), p(0.62, -0.20), p(0.29, -0.14)], RED); // bill
        self.dot(x + 0.17 * u, y - 0.26 * u, 0.045 * u, Color::new(0.08, 0.06, 0.06, 1.0));
    }
    pub fn i_feather(&self, x: f32, y: f32, u: f32, c: Color) {
        let p = |a: f32, b: f32| (x + a * u, y + b * u);
        self.tri([p(-0.38, 0.42), p(-0.10, -0.20), p(0.36, -0.44)], c);
        self.tri([p(-0.38, 0.42), p(0.36, -0.44), p(0.22, 0.10)], k(c, 0.82));
        self.tri([p(-0.46, 0.50), p(-0.34, 0.36), p(-0.30, 0.44)], k(c, 0.6));
    }
    pub fn i_camera(&self, x: f32, y: f32, u: f32, c: Color) {
        self.rr(x - 0.46 * u, y - 0.26 * u, 0.92 * u, 0.62 * u, 0.12 * u, c);
        self.rr(x - 0.30 * u, y - 0.40 * u, 0.30 * u, 0.2 * u, 0.05 * u, c);
        self.dot(x + 0.04 * u, y + 0.05 * u, 0.21 * u, CREAM);
        self.dot(x + 0.04 * u, y + 0.05 * u, 0.13 * u, TURQ);
        self.dot(x + 0.31 * u, y - 0.13 * u, 0.045 * u, SUN);
    }
    pub fn i_book(&self, x: f32, y: f32, u: f32) {
        let p = |a: f32, b: f32| (x + a * u, y + b * u);
        self.tri([p(-0.48, -0.30), p(0.0, -0.20), p(0.0, 0.40)], LEAF);
        self.tri([p(-0.48, -0.30), p(0.0, 0.40), p(-0.48, 0.30)], k(LEAF, 0.85));
        self.tri([p(0.48, -0.30), p(0.0, 0.40), p(0.0, -0.20)], k(LEAF, 1.12));
        self.tri([p(0.48, -0.30), p(0.48, 0.30), p(0.0, 0.40)], k(LEAF, 0.95));
        self.i_feather(x + 0.24 * u, y + 0.02 * u, 0.36 * u, CREAM);
    }
    pub fn i_lens(&self, x: f32, y: f32, u: f32) {
        let c = Color::new(0.30, 0.36, 0.42, 1.0);
        let p = |a: f32, b: f32| (x + a * u, y + b * u);
        self.tri([p(-0.48, -0.16), p(0.12, -0.24), p(0.12, 0.24)], c);
        self.tri([p(-0.48, -0.16), p(0.12, 0.24), p(-0.48, 0.16)], k(c, 0.85));
        self.tri([p(0.12, -0.30), p(0.46, -0.36), p(0.46, 0.36)], k(c, 1.2));
        self.tri([p(0.12, -0.30), p(0.46, 0.36), p(0.12, 0.30)], c);
        self.tri([p(-0.20, -0.20), p(-0.10, -0.215), p(-0.10, 0.215)], SUN);
        self.tri([p(-0.20, -0.20), p(-0.10, 0.215), p(-0.20, 0.20)], k(SUN, 0.9));
    }
    pub fn i_pin(&self, x: f32, y: f32, u: f32) {
        let p = |a: f32, b: f32| (x + a * u, y + b * u);
        self.dot(x, y - 0.12 * u, 0.30 * u, RED);
        self.tri([p(-0.26, 0.02), p(0.26, 0.02), p(0.0, 0.48)], RED);
        self.tri([p(0.0, 0.02), p(0.26, 0.02), p(0.0, 0.48)], k(RED, 0.85));
        self.dot(x, y - 0.12 * u, 0.12 * u, CREAM);
    }
    pub fn i_gear(&self, x: f32, y: f32, u: f32, c: Color) {
        let s = self.s();
        draw_poly(x * s, y * s, 8, 0.44 * u * s, 0.0, c);
        draw_poly(x * s, y * s, 8, 0.44 * u * s, 22.5, c);
        self.dot(x, y, 0.17 * u, CREAM);
    }
    pub fn i_coin(&self, x: f32, y: f32, u: f32) {
        self.dot(x, y, 0.48 * u, k(SUN, 0.82));
        self.dot(x, y - 0.03 * u, 0.44 * u, SUN);
        self.i_feather(x, y - 0.02 * u, 0.56 * u, CREAM);
    }
    pub fn i_globe(&self, x: f32, y: f32, u: f32) {
        self.dot(x, y, 0.42 * u, TURQ);
        let p = |a: f32, b: f32| (x + a * u, y + b * u);
        self.tri([p(-0.26, -0.20), p(0.04, -0.30), p(-0.06, 0.06)], LEAF);
        self.tri([p(0.06, 0.04), p(0.30, -0.04), p(0.18, 0.28)], k(LEAF, 0.9));
    }


    /// the arrow keys choose a button, Enter or Space presses it; the mouse takes over when it moves
    pub fn choose(&mut self, side: bool) {
        use macroquad::prelude::is_key_pressed as p;
        let all = self.all.take();
        let first = self.first.take();
        let d = if p(KeyCode::Down) { (0.0, 1.0) } else if p(KeyCode::Up) { (0.0, -1.0) } else if side && p(KeyCode::Right) { (1.0, 0.0) } else if side && p(KeyCode::Left) { (-1.0, 0.0) } else { (0.0, 0.0) };
        if d != (0.0, 0.0) && !all.is_empty() {
            crate::keys::eat(true);
            self.sel = match self.sel.or(first) {
                Some(s) => Some(crate::keys::next(&all, s, d).unwrap_or(s)),
                // the first button that is not "Back" in the corner
                None => all.iter().find(|q| q.1 > 130.0).or(all.first()).map(|q| (q.0 + q.2 * 0.5, q.1 + q.3 * 0.5)),
            };
        }
        if self.auto && self.sel.is_none() { self.sel = first; }
        if let Some(s) = self.sel {
            self.m = s;
            if p(KeyCode::Enter) || p(KeyCode::KpEnter) || p(KeyCode::Space) { self.click = true; crate::keys::eat(true); }
        }
    }
    pub fn begin(&mut self) {
        let s = self.s();
        let p = mouse_position();
        self.m = (p.0 / s, p.1 / s);
        crate::keys::eat(false);
        if (self.m.0 - self.old_m.0).abs() + (self.m.1 - self.old_m.1).abs() > 3.0 { self.sel = None; self.auto = false; }
        self.old_m = self.m;
        self.click = is_mouse_button_pressed(MouseButton::Left);
        self.down = is_mouse_button_down(MouseButton::Left);
        self.over.set(false);
    }
    pub fn hot(&self, x: f32, y: f32, w: f32, h: f32, what: u8) { self.hot.borrow_mut().push((x, y, w, h, what)); }
    /// round button for a finger
    pub fn finger(&self, x: f32, y: f32, r: f32, what: u8, on: bool) {
        self.dot(x, y + 5.0, r + 3.0, a(INK, 0.16));
        self.dot(x, y, r, if on { SUN } else { a(CREAM, 0.90) });
        self.hot(x - r - 10.0, y - r - 10.0, 2.0 * r + 20.0, 2.0 * r + 20.0, what);
    }
    pub fn i_bino(&self, x: f32, y: f32, u: f32) {
        for s in [-1.0f32, 1.0] { self.tri([(x + s * 0.10 * u, y - 0.40 * u), (x + s * 0.34 * u, y - 0.40 * u), (x + s * 0.44 * u, y + 0.2 * u)], INK); self.tri([(x + s * 0.10 * u, y - 0.40 * u), (x + s * 0.44 * u, y + 0.2 * u), (x + s * 0.04 * u, y + 0.2 * u)], INK); self.dot(x + s * 0.24 * u, y + 0.18 * u, 0.22 * u, INK); self.dot(x + s * 0.24 * u, y + 0.18 * u, 0.13 * u, TURQ); }
        self.rr(x - 0.14 * u, y - 0.16 * u, 0.28 * u, 0.16 * u, 0.04 * u, INK);
    }
    pub fn w(&self) -> f32 { screen_width() / self.s() }
    pub fn hit(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let o = self.m.0 >= x && self.m.0 <= x + w && self.m.1 >= y && self.m.1 <= y + h;
        if o { self.over.set(true); }
        if w * h < 420000.0 { self.all.borrow_mut().push((x, y, w, h)); }
        if o && self.sel.is_some() { let r = (h * 0.42).min(44.0) + 9.0; self.rr(x - 12.0, y - 12.0, w + 24.0, h + 24.0, r + 3.0, INK); self.rr(x - 7.0, y - 7.0, w + 14.0, h + 14.0, r, SUN); }
        o
    }
    /// the menu icons by number
    pub fn icon(&self, i: u8, x: f32, y: f32, u: f32) {
        match i {
            0 => self.i_camera(x, y, u, INK),
            1 => self.i_book(x, y, u),
            2 => self.i_lens(x, y, u),
            3 => self.i_pin(x, y, u),
            4 => self.i_gear(x, y, u, SOFT),
            5 => self.i_coin(x, y, u),
            6 => self.i_globe(x, y, u),
            7 => self.i_feather(x, y, u, TURQ),
            8 => self.i_bird(x, y, u),
            9 => self.i_star(x, y, u, SUN),
            10 => { // leave
                self.rr(x - 0.40 * u, y - 0.07 * u, 0.62 * u, 0.14 * u, 0.0, SOFT);
                self.tri([(x + 0.12 * u, y - 0.28 * u), (x + 0.12 * u, y + 0.28 * u), (x + 0.46 * u, y)], SOFT);
            }
            11 => { // back
                self.rr(x - 0.22 * u, y - 0.07 * u, 0.62 * u, 0.14 * u, 0.0, SOFT);
                self.tri([(x - 0.12 * u, y - 0.28 * u), (x - 0.12 * u, y + 0.28 * u), (x - 0.46 * u, y)], SOFT);
            }
            12 => { // sound
                self.rr(x - 0.40 * u, y - 0.13 * u, 0.22 * u, 0.26 * u, 0.0, INK);
                self.tri([(x - 0.30 * u, y), (x + 0.04 * u, y - 0.36 * u), (x + 0.04 * u, y + 0.36 * u)], INK);
                for r in [0.22f32, 0.38] { self.arc(x + 0.06 * u, y, r * u, 0.07 * u, -0.8, 0.8, TURQ); }
            }
            _ => self.i_sun(x, y, u),
        }
    }
    pub fn i_sun(&self, x: f32, y: f32, u: f32) {
        for i in 0..8 {
            let an = i as f32 * std::f32::consts::FRAC_PI_4;
            let (c, s) = (an.cos(), an.sin());
            self.tri([(x + c * 0.48 * u, y + s * 0.48 * u), (x + (c - s * 0.4) * 0.30 * u, y + (s + c * 0.4) * 0.30 * u), (x + (c + s * 0.4) * 0.30 * u, y + (s - c * 0.4) * 0.30 * u)], k(SUN, 0.95));
        }
        self.dot(x, y, 0.26 * u, SUN);
    }
    pub fn i_star(&self, x: f32, y: f32, u: f32, c: Color) {
        let p = |i: i32| { let an = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0; let r = if i % 2 == 0 { 0.5 } else { 0.23 } * u; (x + an.cos() * r, y + an.sin() * r) };
        for i in 0..10 { self.tri([(x, y), p(i), p(i + 1)], if i % 2 == 0 { c } else { k(c, 0.90) }); }
    }
    pub fn arc(&self, x: f32, y: f32, r: f32, w: f32, a0: f32, a1: f32, c: Color) {
        let n = 18;
        for i in 0..n {
            let (t0, t1) = (a0 + (a1 - a0) * i as f32 / n as f32, a0 + (a1 - a0) * (i + 1) as f32 / n as f32);
            let q = |t: f32, r: f32| (x + t.cos() * r, y + t.sin() * r);
            self.tri([q(t0, r), q(t1, r), q(t1, r + w)], c);
            self.tri([q(t0, r), q(t1, r + w), q(t0, r + w)], c);
        }
    }
    pub fn button(&self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color, icon: u8, tag: &str) -> bool {
        let o = self.hit(x, y, w, h);
        let g = if o { 5.0 } else { 0.0 };
        let (x, y, w, h) = (x - g, y - g * 0.5, w + 2.0 * g, h + g);
        self.card(x, y, w, h, h * 0.42, c);
        self.rr(x + 10.0, y + 7.0, w - 20.0, h * 0.42, h * 0.3, Color::new(1.0, 1.0, 1.0, 0.22));
        self.icon(icon, x + h * 0.62, y + h * 0.5, h * 0.66);
        let mut size = (h * 0.48).round();
        while self.width(label, size, true) > w - h * 1.22 - 24.0 && size > 14.0 { size -= 1.0; }
        self.text(label, x + h * 1.22, y + h * 0.5 + size * 0.30, size, INK, true);
        if !tag.is_empty() {
            let tw = self.width(tag, 26.0, true) + 34.0;
            self.rr(x + w - tw - 22.0, y + h * 0.5 - 22.0, tw, 44.0, 22.0, a(INK, 0.10));
            self.text(tag, x + w - tw - 5.0, y + h * 0.5 + 9.0, 26.0, SOFT, true);
        }
        o && self.click
    }
    /// button with words in the middle
    pub fn pill(&self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color, size: f32) -> bool {
        let o = self.hit(x, y, w, h);
        let g = if o { 3.0 } else { 0.0 };
        self.card(x - g, y - g, w + 2.0 * g, h + 2.0 * g, h * 0.42, c);
        self.rr(x + 8.0, y + 5.0, w - 16.0, h * 0.40, h * 0.3, Color::new(1.0, 1.0, 1.0, 0.20));
        let tw = self.width(label, size, true);
        self.text(label, x + (w - tw) * 0.5, y + h * 0.5 + size * 0.30, size, INK, true);
        o && self.click
    }
    pub fn mid(&self, t: &str, cx: f32, y: f32, size: f32, c: Color, bold: bool) { let w = self.width(t, size, bold); self.text(t, cx - w * 0.5, y, size, c, bold); }
    /// words in lines; gives back the y after the last line
    pub fn para(&self, t: &str, x: f32, y: f32, w: f32, size: f32, c: Color, bold: bool, max: usize) -> f32 {
        let mut line = String::new();
        let mut y = y;
        let mut n = 0;
        // Chinese and Japanese have no spaces: a line may end after every letter, but not before a closing mark
        let mut words: Vec<(bool, String)> = vec![];
        for w0 in t.split_whitespace() {
            let mut first = true;
            let mut open = false;
            for c in w0.chars() {
                let wide = matches!(c as u32, 0x2E80..=0x9FFF | 0xFF00..=0xFFEF | 0x2026);
                let close = "、。，！？：；）」』”’…ーぁぃぅぇぉっゃゅょァィゥェォッャュョ".contains(c);
                let last = words.last().and_then(|q| q.1.chars().last());
                let after = last.is_some_and(|q| matches!(q as u32, 0x2E80..=0x9FFF | 0xFF00..=0xFFEF | 0x2026));
                if first || ((wide || after) && !close && !open) { words.push((first, c.to_string())); } else { words.last_mut().unwrap().1.push(c); }
                open = "（「『“‘".contains(c);
                first = false;
            }
        }
        for (i, (sp, wd)) in words.iter().enumerate() {
            let probe = if line.is_empty() { wd.to_string() } else if *sp { format!("{line} {wd}") } else { format!("{line}{wd}") };
            if self.width(&probe, size, bold) > w && !line.is_empty() {
                n += 1;
                if n == max { self.text(&(line.clone() + "..."), x, y, size, c, bold); return y + size * 1.28; }
                self.text(&line, x, y, size, c, bold);
                y += size * 1.28;
                line = wd.to_string();
            } else { line = probe; }
            if i + 1 == words.len() { self.text(&line, x, y, size, c, bold); y += size * 1.28; }
        }
        y
    }
    /// picture with round corners on a card colour
    pub fn picture(&self, t: &Texture2D, x: f32, y: f32, w: f32, h: f32, bg: Color) {
        let s = self.s();
        let (tw, th) = (t.width(), t.height());
        let k_ = (w / tw).max(h / th);
        let (sw, sh) = (w / k_, h / k_);
        draw_texture_ex(t, x * s, y * s, WHITE, DrawTextureParams { dest_size: Some(vec2(w * s, h * s)), source: Some(Rect::new((tw - sw) * 0.5, (th - sh) * 0.5, sw, sh)), ..Default::default() });
        // cover the four corners
        let r = 26.0;
        for (cx, cy, sx, sy) in [(x, y, 1.0f32, 1.0f32), (x + w, y, -1.0, 1.0), (x, y + h, 1.0, -1.0), (x + w, y + h, -1.0, -1.0)] {
            let n = 8;
            for i in 0..n {
                let q = |i: i32| { let an = i as f32 / n as f32 * std::f32::consts::FRAC_PI_2; (cx + sx * r * (1.0 - an.cos()), cy + sy * r * (1.0 - an.sin())) };
                self.tri([(cx - sx * 0.6, cy - sy * 0.6), q(i), q(i + 1)], bg);
            }
        }
    }
    pub fn slider(&self, x: f32, y: f32, w: f32, v: f32) -> Option<f32> {
        self.rr(x, y - 7.0, w, 14.0, 7.0, a(INK, 0.14));
        self.rr(x, y - 7.0, w * v, 14.0, 7.0, TURQ);
        self.dot(x + w * v, y, 21.0, CREAM);
        self.dot(x + w * v, y, 15.0, SUN);
        if self.hit(x - 20.0, y - 28.0, w + 40.0, 56.0) && self.down { Some(((self.m.0 - x) / w).clamp(0.0, 1.0)) } else { None }
    }
    pub fn veil(&self, al: f32) { draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.93, 0.95, 0.86, al)); }
}
