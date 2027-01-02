//! The memory card with all photos, the notebook with the places where birds were found, and the page about this software.
use crate::keys::is_key_pressed;
use super::*;
use crate::place::NP;

/// one photo on the memory card
pub struct Snap { pub n: u32, pub sp: Option<usize>, pub stars: u8, pub place: usize, pub at: (f32, f32), pub hour: f32, pub month: usize, pub mm: f32, pub star: bool, pub tex: Option<Texture2D>, pub gone: bool }
/// so many photos have room
pub const ROOM: usize = if crate::plat::WEB { 24 } else { 96 };
#[derive(Default)]
pub struct Album { pub snaps: Vec<Snap>, pub page: usize, pub open: Option<usize>, pub sure: bool, pub only: bool, /// notebook: the page and the bird that is open, and the painted map of its place
    pub note: usize, pub bird: Option<usize>, pub map: Option<(usize, crate::map::Map)> }

/// writes a picture in the background, so nothing stops
#[cfg(not(target_arch = "wasm32"))]
pub fn to_file(mut im: Image, name: String) {
    let (w, h) = (im.width as usize, im.height as usize);
    let b = im.bytes.clone();
    for y in 0..h { let (p, q) = (y * w * 4, (h - 1 - y) * w * 4); im.bytes[p..p + w * 4].copy_from_slice(&b[q..q + w * 4]); }
    let d = Save::dir();
    std::thread::spawn(move || { let _ = std::fs::create_dir_all(&d); let t = d.join(format!("{name}.part.png")); im.export_png(&t.to_string_lossy()); let _ = std::fs::rename(&t, d.join(&name)); });
}

impl App {
    /// the test mode has a card of its own, so it never touches the real one
    fn card_name(&self, n: &str) -> String { crate::person::file(&format!("{}card{n}", if self.test { "test " } else { "" })) }
    pub fn card_load(&mut self) {
        let mut v = vec![];
        let txt = crate::plat::read(&self.card_name(".txt")).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        for l in txt.lines() {
            let p: Vec<&str> = l.split(':').collect();
            if p.len() < 10 { continue; }
            let f = |i: usize| p[i].parse::<f32>().ok().filter(|x| x.is_finite()).unwrap_or(0.0);
            v.push(Snap { n: p[0].parse().unwrap_or(0), sp: SPECIES.iter().position(|s| s.id == p[1]), stars: p[2].parse().unwrap_or(0), place: p[3].parse::<usize>().unwrap_or(0).min(NP - 1), at: (f(4), f(5)), hour: f(6), month: p[7].parse::<usize>().unwrap_or(0).min(11), mm: f(8), star: p[9] == "1", tex: None, gone: false });
        }
        self.album = Album { snaps: v, ..Default::default() };
    }
    fn card_store(&self) {
        if crate::plat::WEB { return; }
        let s: String = self.album.snaps.iter().map(|s| format!("{}:{}:{}:{}:{:.1}:{:.1}:{:.2}:{}:{:.0}:{}\n", s.n, s.sp.map_or("-", |i| SPECIES[i].id), s.stars, s.place, s.at.0, s.at.1, s.hour, s.month, s.mm, s.star as u8)).collect();
        crate::plat::write(&self.card_name(".txt"), s.as_bytes());
    }
    fn card_drop(&mut self, i: usize) {
        let s = self.album.snaps.remove(i);
        #[cfg(not(target_arch = "wasm32"))]
        { let _ = std::fs::remove_file(Save::dir().join(self.card_name(&format!(" {}.png", s.n)))); }
        let _ = s;
    }
    /// every photo goes on the card, also one without a bird
    pub fn card_add(&mut self, im: &Image, tex: Texture2D, sp: Option<usize>, stars: u8) {
        // a full card: the oldest photo that is not kept makes room
        while self.album.snaps.len() >= ROOM {
            let Some(i) = self.album.snaps.iter().position(|s| !s.star) else { self.toast = (self.two(["The memory card is full. Delete some photos in the menu.", "Thẻ nhớ đã đầy. Hãy xóa bớt ảnh trong menu."]).to_string(), 5.0); return; };
            self.card_drop(i);
        }
        let n = self.album.snaps.iter().map(|s| s.n).max().unwrap_or(0) + 1;
        #[cfg(not(target_arch = "wasm32"))]
        to_file(im.clone(), self.card_name(&format!(" {n}.png")));
        let _ = im;
        let g = &self.g;
        self.album.snaps.push(Snap { n, sp, stars, place: g.place.kind, at: (g.pos.x, g.pos.z), hour: g.hour, month: g.month, mm: g.mm, star: false, tex: Some(tex), gone: false });
        // pictures of long ago leave the memory of the graphics card, they come back from the file
        let k = self.album.snaps.len();
        if !crate::plat::WEB && k > 40 { self.album.snaps[k - 41].tex = None; }
        self.card_store();
    }
    fn snap_tex(&mut self, i: usize) -> Option<Texture2D> {
        let s = &self.album.snaps[i];
        if s.tex.is_none() && !s.gone && self.budget > 0 && !crate::plat::WEB {
            self.budget -= 1;
            let t = crate::plat::read(&self.card_name(&format!(" {}.png", s.n))).and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok()).map(|m| { let t = Texture2D::from_image(&m); t.set_filter(FilterMode::Linear); t });
            let s = &mut self.album.snaps[i];
            s.gone = t.is_none();
            s.tex = t;
        }
        self.album.snaps[i].tex.clone()
    }
    fn when(&self, hour: f32, month: usize) -> String { format!("{}  ·  {}", hm(hour), t(self.s.lang, &format!("m{}", month + 1))) }
    pub fn memory_card(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        if let Some(i) = self.album.open.filter(|i| *i < self.album.snaps.len()) { self.snap(i); return; }
        let title = format!("{}   {} / {ROOM}", self.two(["Memory card", "Thẻ nhớ"]), self.album.snaps.len());
        self.top(&title, 0);
        if self.scr != Scr::Card2 { return; }
        let list: Vec<usize> = (0..self.album.snaps.len()).rev().filter(|i| !self.album.only || self.album.snaps[*i].star).collect();
        for (k, n) in [["All photos", "Tất cả ảnh"], ["Kept", "Đã giữ"]].into_iter().enumerate() { if self.ui.pill(60.0 + k as f32 * 250.0, 150.0, 234.0, 62.0, self.two(n), if self.album.only == (k == 1) { SUN } else { CREAM }, 28.0) { self.album.only = k == 1; self.album.page = 0; } }
        self.ui.text(self.two(["Every photo you take is here. Press one: keep it, or delete it.", "Mọi ảnh bạn chụp đều ở đây. Bấm vào một ảnh: giữ lại hoặc xóa."]), 590.0, 190.0, 27.0, SOFT, false);
        if list.is_empty() { let ui = &self.ui; ui.i_camera(w * 0.5, 500.0, 180.0, a(INK, 0.20)); ui.mid(self.two(["No photos yet", "Chưa có ảnh nào"]), w * 0.5, 680.0, 42.0, SOFT, true); return; }
        let (cols, rows) = (6, 3);
        let pages = list.len().div_ceil(cols * rows);
        self.album.page = self.album.page.min(pages - 1);
        let (gw, gh) = ((w - 120.0 - 5.0 * 20.0) / 6.0, 256.0);
        for (q, i) in list.iter().copied().skip(self.album.page * cols * rows).take(cols * rows).enumerate() {
            let (x, y) = (60.0 + (q % cols) as f32 * (gw + 20.0), 236.0 + (q / cols) as f32 * (gh + 14.0));
            let tex = self.snap_tex(i);
            let (ui, s) = (&self.ui, &self.album.snaps[i]);
            let o = ui.hit(x, y, gw, gh);
            let g = if o { 4.0 } else { 0.0 };
            ui.card(x - g, y - g, gw + 2.0 * g, gh + 2.0 * g, 26.0, CREAM);
            if let Some(p) = &tex { ui.picture(p, x + 9.0, y + 9.0, gw - 18.0, gh - 70.0, CREAM); } else { ui.i_camera(x + gw * 0.5, y + 96.0, 70.0, a(INK, 0.2)); }
            let n = match s.sp { Some(i) => crate::lang::p(l, &SPECIES[i].name), None => self.two(["No bird", "Không có chim"]) };
            ui.text(n, x + 16.0, y + gh - 36.0, (23.0 * (gw - 32.0) / ui.width(n, 23.0, true)).min(23.0), INK, true);
            ui.text(&self.when(s.hour, s.month), x + 16.0, y + gh - 12.0, 18.0, SOFT, false);
            for k in 0..s.stars { ui.i_star(x + gw - 24.0 - k as f32 * 25.0, y + gh - 18.0, 23.0, SUN); }
            if s.star { ui.dot(x + gw - 32.0, y + 32.0, 20.0, LEAF); ui.tri([(x + gw - 42.0, y + 31.0), (x + gw - 34.0, y + 42.0), (x + gw - 21.0, y + 23.0)], CREAM); }
            if o && ui.click && self.st > 0.15 { self.album.open = Some(i); self.album.sure = false; self.st = 0.0; self.au.play("click", 0.5); return; }
        }
        self.album.page = self.pager(self.album.page, pages);
    }
    /// arrows and the number of the page, at the top on the right
    fn pager(&self, page: usize, pages: usize) -> usize {
        if pages < 2 { return page; }
        let (w, ui) = (self.ui.w(), &self.ui);
        let x = w - 60.0 - 300.0;
        ui.mid(&format!("{} / {pages}", page + 1), x + 150.0, 192.0, 30.0, INK, true);
        let wh = mouse_wheel().1;
        if (ui.pill(x, 150.0, 84.0, 62.0, "<", CREAM, 36.0) || is_key_pressed(KeyCode::Left) || wh > 0.0) && page > 0 { return page - 1; }
        if (ui.pill(x + 216.0, 150.0, 84.0, 62.0, ">", CREAM, 36.0) || is_key_pressed(KeyCode::Right) || wh < 0.0) && page + 1 < pages { return page + 1; }
        page
    }
    fn snap(&mut self, i: usize) {
        let (w, l) = (self.ui.w(), self.s.lang);
        self.budget = self.budget.max(1);
        let tex = self.snap_tex(i);
        self.ui.veil(0.86);
        let ui = &self.ui;
        let s = &self.album.snaps[i];
        let (pw, ph) = (1170.0f32.min(w - 620.0), 1170.0f32.min(w - 620.0) / 1.5);
        let (x, y) = ((w - pw - 500.0) * 0.5, (1080.0 - ph) * 0.5 - 20.0);
        ui.card(x - 20.0, y - 20.0, pw + 500.0, ph + 40.0, 46.0, CREAM);
        if let Some(p) = &tex { ui.picture(p, x, y, pw, ph, CREAM); } else { ui.i_camera(x + pw * 0.5, y + ph * 0.5, 150.0, a(INK, 0.2)); }
        let tx = x + pw + 34.0;
        let tw = 420.0;
        let n = match s.sp { Some(i) => crate::lang::p(l, &SPECIES[i].name), None => self.two(["No bird in this picture", "Không có chim trong ảnh này"]) };
        let mut yy = ui.para(n, tx, y + 44.0, tw, 38.0, INK, true, 2) + 6.0;
        if s.sp.is_some() { for k in 0..3 { ui.i_star(tx + 26.0 + k as f32 * 56.0, yy, 52.0, if k < s.stars { SUN } else { a(INK, 0.12) }); } yy += 56.0; }
        for q in [format!("{} · {}", t(l, &format!("p{}", s.place)), t(l, &format!("c{}", s.place))), self.when(s.hour, s.month), format!("{:.0} mm", s.mm)] { yy = ui.para(&q, tx, yy, tw, 27.0, SOFT, false, 2) + 8.0; }
        let by = y + ph - 300.0;
        let keep = ui.pill(tx, by, tw, 82.0, if s.star { self.two(["Kept. Press: let go", "Đã giữ. Bấm: thôi giữ"]) } else { self.two(["Keep this photo", "Giữ ảnh này"]) }, if s.star { Color::new(0.76, 0.90, 0.64, 1.0) } else { SUN }, 31.0);
        let del = ui.pill(tx, by + 98.0, tw, 76.0, if self.album.sure { self.two(["Really delete? Press again", "Xóa thật chứ? Bấm lần nữa"]) } else { self.two(["Delete", "Xóa"]) }, if self.album.sure { Color::new(0.98, 0.72, 0.62, 1.0) } else { Color::new(0.94, 0.92, 0.86, 1.0) }, 29.0) || is_key_pressed(KeyCode::Delete);
        let back = ui.pill(tx, by + 190.0, tw, 82.0, t(l, "back"), Color::new(0.82, 0.93, 0.95, 1.0), 32.0) || (self.st > 0.2 && is_key_pressed(KeyCode::Escape));
        // the photo before and after
        let prev = ui.pill(x + 16.0, y + ph * 0.5 - 40.0, 74.0, 80.0, "<", a(CREAM, 0.9), 40.0) || is_key_pressed(KeyCode::Left);
        let next = ui.pill(x + pw - 90.0, y + ph * 0.5 - 40.0, 74.0, 80.0, ">", a(CREAM, 0.9), 40.0) || is_key_pressed(KeyCode::Right);
        if keep && self.st > 0.2 { let k = !s.star; self.album.snaps[i].star = k; self.card_store(); self.au.play("star", 0.4); }
        else if del && self.st > 0.2 { if self.album.sure { self.card_drop(i); self.card_store(); self.album.sure = false; self.au.play("click", 0.6); self.album.open = if self.album.snaps.is_empty() { None } else { Some(i.min(self.album.snaps.len() - 1)) }; } else { self.album.sure = true; self.au.play("click", 0.4); } }
        else if back { self.album.open = None; self.st = 0.0; self.au.play("click", 0.5); }
        else if prev || next { let n = self.album.snaps.len(); let keep = self.album.only; let mut j = i; for _ in 0..n { j = if prev { (j + 1) % n } else { (j + n - 1) % n }; if !keep || self.album.snaps[j].star { break; } } self.album.open = Some(j); self.album.sure = false; self.au.play("click", 0.4); }
    }

    // ------------------------------------------------ notebook
    /// where and when this species was photographed: the best photo so far counts
    pub fn note_spot(&mut self, sp: usize, pos: Vec3, better: bool) { if self.s.spot[sp].is_none() || better { self.s.spot[sp] = Some((self.g.place.kind, pos.x, pos.z, self.g.hour, self.g.month)); } }
    pub fn notebook(&mut self) {
        let (w, l) = (self.ui.w(), self.s.lang);
        let title = format!("{}   {}", self.two(["Notebook", "Sổ tay"]), self.s.found());
        self.top(&title, 1);
        if self.scr != Scr::Note { return; }
        let v: Vec<usize> = (0..SPECIES.len()).filter(|i| self.s.seen[*i].0 > 0).collect();
        if v.is_empty() { self.ui.mid(self.two(["Your notebook is empty. Take a photo of a bird and say its name.", "Sổ tay còn trống. Hãy chụp một con chim và gọi tên nó."]), w * 0.5, 540.0, 36.0, SOFT, true); return; }
        let per = 9;
        let pages = v.len().div_ceil(per);
        let sp = self.album.bird.filter(|b| v.contains(b)).unwrap_or(v[0]);
        self.album.note = self.album.note.min(pages - 1);
        // left: the birds
        let (lx, lw) = (60.0, 420.0);
        for (q, i) in v.iter().copied().skip(self.album.note * per).take(per).enumerate() {
            let y = 236.0 + q as f32 * 88.0;
            let pic = self.mini(i);
            let ui = &self.ui;
            let o = ui.hit(lx, y, lw, 80.0);
            ui.card(lx, y, lw, 80.0, 24.0, if i == sp { SUN } else if o { Color::new(0.86, 0.95, 0.97, 1.0) } else { CREAM });
            if let Some(p) = &pic { ui.picture(p, lx + 8.0, y + 8.0, 96.0, 64.0, if i == sp { SUN } else { CREAM }); }
            let n = crate::lang::p(l, &SPECIES[i].name);
            ui.text(n, lx + 118.0, y + 36.0, (25.0 * (lw - 134.0) / ui.width(n, 25.0, true)).min(25.0), INK, true);
            for k in 0..3 { ui.i_star(lx + 130.0 + k as f32 * 27.0, y + 58.0, 25.0, if k < self.s.seen[i].1 { SUN } else { a(INK, 0.12) }); }
            if o && ui.click && self.st > 0.15 { self.album.bird = Some(i); self.au.play("click", 0.4); return; }
        }
        { // pages of the list
            let ui = &self.ui;
            let n = self.album.note;
            let wh = if ui.hit(lx, 150.0, lw, 890.0) { mouse_wheel().1 } else { 0.0 };
            if pages > 1 {
                ui.mid(&format!("{} / {pages}", n + 1), lx + lw * 0.5, 192.0, 30.0, INK, true);
                if (ui.pill(lx, 150.0, 84.0, 62.0, "<", CREAM, 36.0) || wh > 0.0) && n > 0 { self.album.note -= 1; }
                else if (ui.pill(lx + lw - 84.0, 150.0, 84.0, 62.0, ">", CREAM, 36.0) || wh < 0.0) && n + 1 < pages { self.album.note += 1; }
            } else { ui.text(self.two(["Birds you found", "Những loài bạn đã tìm thấy"]), lx + 8.0, 196.0, 27.0, SOFT, true); }
        }
        // right: one page of paper
        let x = lx + lw + 30.0;
        let rw = w - 60.0 - x;
        let (my, real) = (self.my(sp), self.photo(sp));
        let spot = self.s.spot[sp];
        if let Some(k) = spot.map(|s| s.0) { if k != self.g.place.kind && self.album.map.as_ref().map_or(true, |m| m.0 != k) { self.album.map = Some((k, crate::map::paint(k))); } }
        let ui = &self.ui;
        let s = &SPECIES[sp];
        ui.card(x, 150.0, rw, 886.0, 40.0, CREAM);
        for i in 0..8 { ui.dot(x + 20.0, 220.0 + i as f32 * 106.0, 8.0, a(INK, 0.14)); }
        let ix = x + 48.0;
        let iw = rw - 82.0;
        let n = crate::lang::p(l, &s.name);
        ui.text(n, ix, 212.0, 46.0, INK, true);
        let two = if l == 0 { s.sci.to_string() } else { format!("{}  ·  {}", s.name[0], s.sci) };
        ui.text(&two, ix + ui.width(n, 46.0, true) + 24.0, 210.0, 25.0, SOFT, false);
        let gap = 22.0;
        let pw = (iw - gap) * 0.5;
        let ph = (pw / 1.5).min(400.0);
        if let Some(p) = &my { ui.picture(p, ix, 236.0, pw, ph, CREAM); } else { ui.rr(ix, 236.0, pw, ph, 26.0, a(INK, 0.07)); ui.i_camera(ix + pw * 0.5, 236.0 + ph * 0.5, 100.0, a(INK, 0.2)); }
        if let Some(p) = &real { ui.picture(p, ix + pw + gap, 236.0, pw, ph, CREAM); }
        let y = 236.0 + ph + 28.0;
        ui.text(t(l, "yourphoto"), ix + 6.0, y, 24.0, INK, true);
        ui.text(&format!("{}: {}", t(l, "realphoto2"), s.credit), ix + pw + gap + 6.0, y, (20.0 * pw / ui.width(&format!("{}: {}", t(l, "realphoto2"), s.credit), 20.0, false)).min(20.0), SOFT, false);
        // map of the spot
        let my_ = y + 24.0;
        let mh = 1016.0 - my_;
        let mw = (mh * 1.25).min(iw * 0.46);
        if let Some((k, px, pz, hour, month)) = spot {
            let tex = if k == self.g.place.kind { Some(&self.map.tex) } else { self.album.map.as_ref().filter(|m| m.0 == k).map(|m| &m.1.tex) };
            let (sx, sz) = (crate::place::sx(k), crate::place::sz(k));
            let half = vec2((170.0 * mw / mh).min(sx), 170.0);
            let c = vec2(px.clamp(half.x - sx, sx - half.x), pz.clamp(half.y - sz, sz - half.y));
            let (p0, p1) = (crate::map::uv(k, c.x - half.x, c.y - half.y), crate::map::uv(k, c.x + half.x, c.y + half.y));
            let q = ui.s();
            ui.card(ix - 6.0, my_ - 6.0, mw + 12.0, mh + 12.0, 18.0, CREAM);
            if let Some(tx) = tex { crate::map::sheet(tx, ix * q, my_ * q, mw * q, mh * q, (p0.x, p0.y, p1.x - p0.x, p1.y - p0.y)); }
            let (ax, ay) = (ix + (px - c.x + half.x) / (2.0 * half.x) * mw, my_ + (pz - c.y + half.y) / (2.0 * half.y) * mh);
            ui.dot(ax, ay, 9.0, CREAM);
            ui.i_pin(ax, ay - 22.0, 54.0);
            ui.dot(ix + mw - 28.0, my_ + 28.0, 19.0, INK); ui.mid("N", ix + mw - 28.0, my_ + 36.0, 23.0, CREAM, true);
            let tx = ix + mw + 30.0;
            let tw = iw - mw - 30.0;
            let pl = format!("{} · {}", t(l, &format!("p{k}")), t(l, &format!("c{k}")));
            ui.i_pin(tx + 12.0, my_ + 18.0, 30.0);
            ui.text(&pl, tx + 36.0, my_ + 28.0, (26.0 * (tw - 40.0) / ui.width(&pl, 26.0, true)).min(26.0), INK, true);
            ui.text(&self.when(hour, month), tx + 36.0, my_ + 62.0, 24.0, SOFT, true);
            self.short(sp, tx, my_ + 102.0, tw, 1010.0);
        } else {
            ui.rr(ix, my_, mw, mh, 24.0, a(INK, 0.06));
            ui.para(self.two(["The place was not written down yet. It comes with your next photo of this bird.", "Chưa ghi lại địa điểm. Nó sẽ có khi bạn chụp loài này lần sau."]), ix + 30.0, my_ + mh * 0.4, mw - 60.0, 26.0, SOFT, false, 4);
            self.short(sp, ix + mw + 30.0, my_ + 30.0, iw - mw - 30.0, 1010.0);
        }
    }
    /// a short note: how it looks, what it eats, something to know
    fn short(&self, sp: usize, x: f32, y: f32, w: f32, end: f32) {
        let (l, ui) = (self.s.lang, &self.ui);
        let (s, lf) = (&SPECIES[sp], crate::hab::life(sp));
        let know = if crate::lang::p(l, &s.fact).is_empty() { crate::lang::p(l, &lf.know) } else { crate::lang::p(l, &s.fact) };
        let mut y = y;
        for (k, v) in [("looks", crate::lang::p(l, &s.look)), ("eats", crate::lang::p(l, &lf.eats)), ("know", know)] {
            let room = ((end - y) / 30.0).floor();
            if v.is_empty() || room < 1.0 { continue; }
            y = ui.para(&format!("{}: {v}", t(l, k)), x, y, w, 23.5, INK, false, (room as usize).min(4)) + 10.0;
        }
    }

    // ------------------------------------------------ about
    pub fn about(&mut self) {
        let title = self.two(["About", "Giới thiệu"]);
        self.top(title, 8);
        if self.scr != Scr::About { return; }
        let (w, ui) = (self.ui.w(), &self.ui);
        let (cw, x) = (1300.0f32.min(w - 120.0), (w - 1300.0f32.min(w - 120.0)) * 0.5);
        ui.card(x, 170.0, cw, 850.0, 54.0, CREAM);
        ui.card(x + 60.0, 220.0, 150.0, 150.0, 46.0, Color::new(0.72, 0.88, 0.55, 1.0));
        ui.i_bird(x + 131.0, 297.0, 112.0);
        ui.text("Grand Bird Learning", x + 250.0, 290.0, 66.0, INK, true);
        ui.text(concat!("Papercraft ", env!("CARGO_PKG_VERSION")), x + 252.0, 344.0, 36.0, TURQ_D, true);
        let mut y = 440.0;
        for (i, q) in [
            ["This is educational software about birds and nature.", "Đây là phần mềm giáo dục về chim và thiên nhiên."],
            ["It is free for everybody. No advertising, no account. It sends nothing about you.", "Miễn phí cho mọi người. Không quảng cáo, không cần tài khoản. Phần mềm không gửi thông tin nào về bạn."],
            ["Made by Phung Quang Hung, a bird photographer from Da Nang, Vietnam.", "Do Phùng Quang Hùng, người chụp ảnh chim ở Đà Nẵng, Việt Nam thực hiện."],
            ["Which bird lives where, and in which month: from the open data of GBIF. Photos and calls: Hung and people on iNaturalist, named beside every photo.", "Loài nào sống ở đâu, vào tháng nào: theo dữ liệu mở của GBIF. Ảnh và tiếng chim: của Hùng và những người trên iNaturalist, có ghi tên bên cạnh mỗi ảnh."],
            ["Anni, the guides and Rau are invented. Their voices are made by a computer.", "Anni, các hướng dẫn viên và chú Rau là nhân vật hư cấu. Giọng nói do máy tính tạo ra."],
        ].into_iter().enumerate() { ui.i_feather(x + 84.0, y - 10.0, 40.0, TURQ); y = ui.para(self.two(q), x + 126.0, y, cw - 190.0, if i == 0 { 34.0 } else { 29.0 }, INK, i == 0, 3) + 16.0; }
        let site = ui.pill(x + 60.0, 900.0, 560.0, 84.0, self.two(["Website: pureeye.art", "Trang web: pureeye.art"]), SUN, 34.0);
        let page = ui.pill(x + 640.0, 900.0, cw - 700.0, 84.0, self.two(["Page of this software", "Trang về phần mềm này"]), Color::new(0.82, 0.93, 0.95, 1.0), 32.0);
        if site { open_link("https://pureeye.art"); } else if page { open_link("https://pureeye.art/software/grand-bird-learning"); }
    }
}
