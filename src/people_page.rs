//! The page "Who is here?": change the person, begin as a new one, save now.
use super::*;
impl App {
    pub fn people(&mut self) {
        let title = self.two(["Who is here?", "Ai đang dùng?"]);
        self.top(title, 10);
        if self.scr != Scr::People { self.c.sure = None; return; }
        let (w, ui) = (self.ui.w(), &self.ui);
        ui.text(self.two(["Everybody has an own progress, coins and photos. Everything is saved by itself, all the time.", "Mỗi người có tiến độ, xu và ảnh riêng. Mọi thứ luôn được lưu tự động."]), 60.0, 180.0, 28.0, SOFT, false);
        let now = crate::person::who();
        let (gw, gh) = ((w - 120.0 - 48.0) / 3.0, 372.0);
        let mut act = None;
        for i in 0..crate::person::MAX {
            let (x, y) = (60.0 + (i % 3) as f32 * (gw + 24.0), 214.0 + (i / 3) as f32 * (gh + 22.0));
            let p = if i == now { Some(self.s.clone()) } else { Save::of(i) };
            ui.card(x, y, gw, gh, 38.0, if i == now { Color::new(0.93, 0.98, 0.86, 1.0) } else if p.is_some() { CREAM } else { a(CREAM, 0.70) });
            let Some(p) = p else {
                ui.mid("+", x + gw * 0.5, y + 170.0, 110.0, a(INK, 0.25), true);
                if ui.pill(x + 30.0, y + gh - 96.0, gw - 60.0, 70.0, self.two(["New person", "Người mới"]), Color::new(0.82, 0.93, 0.95, 1.0), 30.0) && self.st > 0.3 { act = Some((i, 1)); }
                continue;
            };
            // the shirt and the hat of this person
            let c = |v: [f32; 3]| Color::new(v[0], v[1], v[2], 1.0);
            ui.dot(x + 86.0, y + 92.0, 58.0, Color::new(0.80, 0.90, 0.76, 1.0));
            ui.rr(x + 50.0, y + 102.0, 72.0, 44.0, 20.0, c(people::CLOTH[p.look.shirt]));
            ui.dot(x + 86.0, y + 80.0, 26.0, Color::new(0.93, 0.76, 0.62, 1.0));
            if p.look.hat > 0 { ui.rr(x + 52.0, y + 60.0, 68.0, 9.0, 4.0, c(people::CLOTH[p.look.hatc])); ui.rr(x + 64.0, y + 42.0, 44.0, 24.0, 10.0, c(people::CLOTH[p.look.hatc])); }
            let n = if p.name.trim().is_empty() { format!("{} {}", self.two(["Person", "Người"]), i + 1) } else { p.name.trim().to_string() };
            let z = (40.0 * (gw - 200.0) / ui.width(&n, 40.0, true)).min(40.0);
            ui.text(&n, x + 168.0, y + 82.0, z, INK, true);
            ui.text(&format!("{} {}", self.tr("mission"), (p.mis + 1).min(MISSIONS.len())), x + 168.0, y + 122.0, 26.0, TURQ_D, true);
            ui.i_feather(x + 62.0, y + 194.0, 34.0, TURQ);
            ui.text(&format!("{} / {} {}", p.found(), SPECIES.len(), self.tr("found")), x + 92.0, y + 204.0, 27.0, INK, true);
            ui.i_coin(x + gw * 0.5 + 62.0, y + 194.0, 36.0);
            ui.text(&p.coins.to_string(), x + gw * 0.5 + 92.0, y + 204.0, 27.0, INK, true);
            if self.c.sure == Some(i) {
                ui.text(self.two(["Take this progress away?", "Xóa tiến độ này?"]), x + 34.0, y + gh - 112.0, 27.0, RED, true);
                if ui.pill(x + 30.0, y + gh - 96.0, gw * 0.5 - 40.0, 70.0, self.two(["Yes", "Có"]), Color::new(0.98, 0.80, 0.70, 1.0), 30.0) { act = Some((i, 3)); }
                if ui.pill(x + gw * 0.5 + 6.0, y + gh - 96.0, gw * 0.5 - 40.0, 70.0, self.two(["No", "Không"]), SUN, 30.0) { act = Some((i, 4)); }
            } else if i == now {
                if ui.pill(x + 30.0, y + gh - 96.0, gw - 60.0, 70.0, self.two(["Save now", "Lưu ngay"]), SUN, 30.0) && self.st > 0.3 { act = Some((i, 0)); }
            } else {
                if ui.pill(x + 30.0, y + gh - 96.0, gw - 150.0, 70.0, self.two(["Continue as this person", "Tiếp tục với người này"]), SUN, 27.0) && self.st > 0.3 { act = Some((i, 1)); }
                if ui.pill(x + gw - 108.0, y + gh - 96.0, 78.0, 70.0, "x", Color::new(0.92, 0.94, 0.88, 1.0), 32.0) { act = Some((i, 2)); }
            }
        }
        if self.toast.1 > 0.0 { let tw = ui.width(&self.toast.0, 32.0, true) + 80.0; ui.card(w * 0.5 - tw * 0.5, 990.0, tw, 70.0, 34.0, SUN); ui.mid(&self.toast.0, w * 0.5, 1036.0, 32.0, INK, true); }
        let Some((i, what)) = act else { return };
        self.au.play("click", 0.5);
        match what {
            0 => { self.keep(); self.toast = (self.two(["Saved.", "Đã lưu."]).to_string(), 2.5); self.au.play("star", 0.4); }
            1 => { self.keep(); crate::person::take(i); self.c.swap = true; }
            2 => self.c.sure = Some(i),
            3 => { crate::person::empty(i); self.c.sure = None; }
            _ => self.c.sure = None,
        }
    }
}
