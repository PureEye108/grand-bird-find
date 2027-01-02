//! What the camera sees: light by the hour, ground, plants, birds, the photographer.
use crate::data::SPECIES;
use crate::outing::*;
use crate::mesh::*;
use crate::people;
use crate::place::*;
use crate::render::*;
use crate::{animals, species};
use macroquad::math::*;

struct Model { body: usize, head: usize, fly: usize, fly_head: usize, wing: Option<usize>, pivot: Vec3, fly_pivot: Vec3, shoulder: Vec3 }
struct ChunkId { id: usize, c: Vec3, r: f32, size: u8, mid: Vec2 }

pub struct View3 { /// for the tide
    pub month: usize, wide: bool, /// tests: no picture is drawn
    pub blind: bool,
    pub gfx: Gfx, chunks: Vec<ChunkId>, far: usize, sky: usize, sky_h: f32,
    hi: Vec<Option<Model>>, lo: Vec<Option<Model>>,
    person: [usize; 4], teacher: [usize; 4], nam: [usize; 4], bike: [usize; 2], rau: [usize; 4], cars: [usize; 7], boats: [usize; 3], folk: Vec<usize>, junk: [usize; 4], pub person_look: people::Look, branch: usize, boulder: usize,
    pub env: Env, pub night: f32, pub tris: usize, /// brightness of the picture in the camera
    pub expo: f32, /// how far the head of a big animal is down
    pub nod: f32,
}

const FILL: f32 = 0.30;

/// one picture to draw
/// where Rau stands at the river of Hoi An
pub fn rau_at() -> Vec3 { let p = crate::hoian::port(); let (x, z) = (p.x + 1.1, p.z + 2.0); vec3(x, crate::place::height(crate::hoian::K, x, z) + 0.06, z) }
/// where the teacher stands at the school
pub fn porch() -> Vec3 { Outing::door() + vec3(0.2, 0.33, 2.2) }
pub struct Cam { pub pos: Vec3, pub dir: Vec3, pub fov: f32, pub focus: f32, pub blur: f32 }

pub fn light(kind: usize, hour: f32) -> (Env, f32, f32) {
    let x = (hour - 5.55) / 12.4;
    let el = if (0.0..1.0).contains(&x) { (x * std::f32::consts::PI).sin() } else { -(x * std::f32::consts::PI).sin().abs() };
    let day = smooth((el + 0.02) / 0.14);
    let night = 1.0 - day;
    let warm = 1.0 - smooth((el - 0.10) / 0.45);
    let e = (el * 1.05).clamp(0.24, 1.15);
    let az = 0.60 - x.clamp(0.0, 1.0) * 1.9;
    let sun = if day > 0.02 { vec3(e.cos() * az.cos().max(-1.0), e.sin(), e.cos() * az.sin().abs().max(0.35)) } else { vec3(0.45, 0.62, 0.55) }.normalize();
    let m = |a: C3, b: C3, n: C3| mixc(mixc(a, b, warm), n, night);
    let fog_c = match kind { 7 => m([0.86, 0.91, 0.97], [0.95, 0.90, 0.90], [0.10, 0.14, 0.26]), 2 | 5 => m([0.80, 0.90, 0.92], [0.95, 0.93, 0.87], [0.10, 0.14, 0.26]), _ => m([0.80, 0.90, 0.95], [0.92, 0.90, 0.84], [0.08, 0.12, 0.24]) };
    let thick = match kind { 0 => 0.0036, 1 => 0.0022, 2 => 0.0095, 3 => 0.0030, 4 => 0.0016, 5 => 0.0085, 6 => 0.0014, 7 => 0.0024, _ => 0.0052 } * (0.75 + 0.65 * warm * day);
    let low = match kind { 0 => (12.0, 0.05), 2 | 5 => (36.0, 0.035), _ => (3.0, 0.05) };
    let env = Env {
        sun,
        sun_col: m([0.84, 0.80, 0.70], [1.02, 0.86, 0.64], [0.17, 0.22, 0.38]),
        sky_col: m([0.52, 0.59, 0.70], [0.55, 0.61, 0.72], [0.17, 0.21, 0.36]),
        gnd_col: m([0.50, 0.49, 0.38], [0.50, 0.46, 0.34], [0.10, 0.12, 0.17]),
        fog_col: fog_c,
        fog: [thick, 0.5 * day, low.0, low.1],
        wind: 1.0,
        lamp: if night > 0.5 { [1.35, 0.52, 0.40] } else { [0.0; 3] },
    };
    (env, night, warm)
}

impl View3 {
    pub fn new() -> View3 {
        let mut gfx = Gfx::new();
        let e = Mesh::new();
        let mut id = || gfx.upload(&e);
        let (far, sky, person, bike, branch) = (id(), id(), [id(), id(), id(), id()], [id(), id()], id());
        let (f, w) = people::bicycle();
        gfx.replace(bike[0], &f);
        gfx.replace(bike[1], &w);
        gfx.replace(branch, &crate::bird::mossy_branch(3.0, 23));
        let mut bm = Mesh::new();
        bm.vary = 0.05;
        bm.blob(vec3(0.0, -0.36, 0.0), vec3(0.62, 0.40, 0.85), 2, 0.14, 5, &|_, n| if n.y > 0.55 { [0.66, 0.68, 0.50] } else { mulc([0.52, 0.50, 0.48], 0.86 + 0.16 * n.y) });
        let boulder = gfx.upload(&bm);
        let (s, j) = (crate::things::scooter(), crate::things::jeep());
        let mut bb = Mesh::new();
        crate::world::basket_boat(&mut bb, vec3(0.0, 0.03, 0.0), 0.0);
        let mut fb = Mesh::new();
        crate::world::boat(&mut fb, Vec3::ZERO, 0.0, false);
        let mut pd = Mesh::new();
        pd.prism(vec3(0.0, 0.55, 0.0), vec3(0.0, -0.95, 0.0), 0.022, 0.022, 5, [0.78, 0.62, 0.42], true);
        pd.boxm(vec3(0.0, -1.10, 0.0), vec3(0.015, 0.24, 0.10), [0.72, 0.55, 0.36]);
        let cars = [gfx.upload(&s.0), gfx.upload(&s.1), gfx.upload(&j.0), gfx.upload(&j.1), gfx.upload(&bb), gfx.upload(&fb), gfx.upload(&pd)];
        let boats = [gfx.upload(&crate::hoian::traveller(0)), gfx.upload(&crate::hoian::traveller(1)), gfx.upload(&crate::hoian::traveller(2))];
        let folk: Vec<usize> = (0..crate::vibe::KINDS).map(|k| gfx.upload(&crate::vibe::folk_mesh(k))).collect();
        let junk = [gfx.upload(&crate::things::rubbish(0)), gfx.upload(&crate::things::rubbish(1)), gfx.upload(&crate::things::rubbish(2)), gfx.upload(&crate::things::snare())];
        let mut up = |b: people::Body| [gfx.upload(&b.torso), gfx.upload(&b.head), gfx.upload(&b.arm), gfx.upload(&b.leg)];
        let (teacher, nam, rau) = (up(people::anni()), up(people::nam(0)), up(people::rau()));
        let mut v = View3 { nod: 0.0, month: 0, wide: false, blind: false, gfx, chunks: vec![], far, sky, sky_h: -99.0, hi: (0..SPECIES.len()).map(|_| None).collect(), lo: (0..SPECIES.len()).map(|_| None).collect(), person, teacher, nam, bike, rau, cars, boats, folk, junk, person_look: people::Look::default(), branch, boulder, env: light(0, 7.0).0, night: 0.0, tris: 0, expo: 1.0 };
        v.dress(people::Look::default());
        v
    }
    pub fn dress(&mut self, l: people::Look) {
        let b = people::build(&l);
        for (i, m) in [&b.torso, &b.head, &b.arm, &b.leg].into_iter().enumerate() { self.gfx.replace(self.person[i], m); }
        self.person_look = l;
    }
    /// give the meshes of a new place to the graphics card
    pub fn load(&mut self, p: &mut Place) {
        for c in self.chunks.drain(..) { self.gfx.free(c.id); }
        for c in &mut p.chunks {
            let id = self.gfx.upload(&c.mesh);
            self.chunks.push(ChunkId { id, c: c.c, r: c.r, size: c.size, mid: c.mid });
            c.mesh = Mesh::new();
        }
        self.wide = p.kind == 0;
        let b = people::nam(p.kind);
        for (i, m) in [&b.torso, &b.head, &b.arm, &b.leg].into_iter().enumerate() { self.gfx.replace(self.nam[i], m); }
        self.gfx.replace(self.far, &p.far);
        p.far = Mesh::new();
        self.sky_h = -99.0;
        for i in 0..SPECIES.len() { if SPECIES[i].month[p.kind].iter().any(|x| *x > 0.0) { self.model(i, true); self.model(i, false); } }
    }
    fn model(&mut self, sp: usize, hi: bool) -> &Model {
        let has = if hi { self.hi[sp].is_some() } else { self.lo[sp].is_some() };
        if !has {
            let id = SPECIES[sp].id;
            let p = if crate::beasts::is(id) { crate::beasts::build(id, hi) } else if SPECIES[sp].animal { animals::build(id, hi) } else { species::build(id, hi) };
            let g = &mut self.gfx;
            let m = Model { body: g.upload(&p.body), head: g.upload(&p.head), fly: g.upload(&p.fly), fly_head: g.upload(&p.fly_head), wing: if p.wing.v.is_empty() { None } else { Some(g.upload(&p.wing)) }, pivot: p.pivot, fly_pivot: p.fly_pivot, shoulder: p.shoulder };
            if hi { self.hi[sp] = Some(m) } else { self.lo[sp] = Some(m) }
        }
        if hi { self.hi[sp].as_ref().unwrap() } else { self.lo[sp].as_ref().unwrap() }
    }

    pub fn bird(&mut self, items: &mut Vec<Item>, sp: usize, hi: bool, at: Vec3, yaw: f32, head: f32, bob: f32, flap: Option<f32>) {
        let id = SPECIES[sp].id;
        let night = self.night;
        self.model(sp, hi);
        let m = if hi { self.hi[sp].as_ref().unwrap() } else { self.lo[sp].as_ref().unwrap() };
        let base = Mat4::from_translation(at) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_z(bob);
        let mut put = |mesh: usize, model: Mat4| items.push(Item { mesh, model, shadow: true, fill: FILL * (1.0 - 0.7 * night) });
        if crate::beasts::is(id) {
            // four legs from one piece; they swing when it walks
            put(m.body, base);
            put(m.head, base * Mat4::from_translation(m.pivot) * Mat4::from_rotation_y(head * if id == "lion" { 0.6 } else { 0.35 }) * Mat4::from_rotation_z(self.nod));
            if id == "lion" { return; }
            let w = m.wing.unwrap();
            for (j, h) in [m.shoulder, m.fly_pivot].into_iter().enumerate() { for s in [1.0f32, -1.0] {
                let a = match flap { Some(f) => f * if (j == 0) == (s > 0.0) { 0.42 } else { -0.42 }, None => if (j == 0) == (s > 0.0) { 0.03 } else { -0.04 } };
                put(w, base * Mat4::from_translation(vec3(h.x, h.y, h.z * s)) * Mat4::from_rotation_z(a) * Mat4::from_scale(vec3(1.0, 1.0, s)));
            } }
            return;
        }
        match flap {
            Some(f) if m.wing.is_some() => {
                put(m.fly, base);
                put(m.fly_head, base * Mat4::from_translation(m.fly_pivot));
                let w = m.wing.unwrap();
                put(w, base * Mat4::from_translation(m.shoulder) * Mat4::from_rotation_x(-f));
                put(w, base * Mat4::from_translation(m.shoulder * vec3(1.0, 1.0, -1.0)) * Mat4::from_rotation_x(f) * Mat4::from_scale(vec3(1.0, 1.0, -1.0)));
            }
            _ => {
                put(m.body, base);
                let tilt = if id == "wtk" { 0.05 } else { 0.0 };
                put(m.head, base * Mat4::from_translation(m.pivot) * Mat4::from_rotation_y(head) * Mat4::from_rotation_z(tilt));
            }
        }
    }

    pub fn hero(&mut self, items: &mut Vec<Item>, who: u8, at: Vec3, yaw: f32, walk: f32, speed: f32, crouch: f32, flat: f32, bike: bool, t: f32) {
        let base = Mat4::from_translation(at) * Mat4::from_rotation_y(yaw);
        let mut put = |mesh: usize, m: Mat4| items.push(Item { mesh, model: m, shadow: true, fill: 0.0 });
        let [torso, head, arm, leg] = if who == 1 { self.teacher } else if who == 2 { self.nam } else { self.person };
        let flip = Mat4::from_scale(vec3(1.0, 1.0, -1.0));
        if bike {
            let ph = walk * 1.6;
            put(self.bike[0], base);
            for x in [-0.52f32, 0.52] { put(self.bike[1], base * Mat4::from_translation(vec3(x, 0.33, 0.0)) * Mat4::from_rotation_z(-walk / 0.33)); }
            let up = vec3(-0.20, 0.40, 0.0);
            let lean = Mat4::from_translation(up + vec3(0.0, 0.46, 0.0)) * Mat4::from_rotation_z(-0.28) * Mat4::from_translation(vec3(0.0, -0.46, 0.0));
            put(torso, base * lean);
            put(head, base * lean * Mat4::from_translation(people::NECK) * Mat4::from_rotation_z(0.25));
            for s in [1.0f32, -1.0] {
                let f = if s < 0.0 { flip } else { Mat4::IDENTITY };
                put(arm, base * lean * f * Mat4::from_translation(people::SHOULDER) * Mat4::from_rotation_z(1.25) * Mat4::from_scale(vec3(1.0, 1.15, 1.0)));
                put(leg, base * f * Mat4::from_translation(up + vec3(0.02, 0.46, 0.095)) * Mat4::from_rotation_z(0.42 + 0.34 * (ph * s + if s < 0.0 { 0.0 } else { 0.0 }).sin() * s) * Mat4::from_scale(vec3(1.0, 1.05 + 0.10 * (ph).cos() * s, 1.0)));
            }
            return;
        }
        if flat > 0.35 {
            // lying: the body points forward, the arms carry the camera
            let k = smooth((flat - 0.35) / 0.65);
            let cr = (walk * 1.4).sin() * (speed * 2.0).min(1.0);
            let hip = vec3(-0.25 * k, 0.26 - 0.10 * k, 0.0);
            let rot = -1.38 * k - 0.35 * (1.0 - k);
            let b = base * Mat4::from_translation(hip) * Mat4::from_rotation_y(cr * 0.10) * Mat4::from_rotation_z(rot) * Mat4::from_translation(vec3(0.0, -0.46, 0.0));
            put(torso, b);
            put(head, b * Mat4::from_translation(people::NECK) * Mat4::from_rotation_z(-rot * 0.92 + 0.05));
            for s in [1.0f32, -1.0] {
                let f = if s < 0.0 { flip } else { Mat4::IDENTITY };
                put(leg, b * f * Mat4::from_translation(vec3(0.0, 0.46, 0.095)) * Mat4::from_rotation_x(-0.20 - 0.12 * cr * s) * Mat4::from_rotation_z(0.05 + 0.10 * cr * s));
                put(arm, b * f * Mat4::from_translation(people::SHOULDER) * Mat4::from_rotation_x(-0.25) * Mat4::from_rotation_z(2.35 * k + 0.22 * cr * s));
            }
            return;
        }
        let sw = (speed / 2.3).min(1.6);
        let a = walk.sin() * 0.55 * sw.min(1.25);
        let hop = (walk * 2.0).sin().abs() * 0.022 * sw + (t * 1.8).sin() * 0.004;
        let down = crouch * 0.20;
        let lean = -0.10 * (sw - 0.6).max(0.0) - crouch * 0.38;
        let body = base * Mat4::from_translation(vec3(0.0, 0.46 - down + hop, 0.0)) * Mat4::from_rotation_z(lean) * Mat4::from_translation(vec3(0.0, -0.46, 0.0));
        put(torso, body);
        put(head, body * Mat4::from_translation(people::NECK) * Mat4::from_rotation_z(-lean * 0.9 + 0.03) * Mat4::from_rotation_y((t * 0.7).sin() * 0.14 * (1.0 - sw.min(1.0))));
        for s in [1.0f32, -1.0] {
            let f = if s < 0.0 { flip } else { Mat4::IDENTITY };
            let sq = 1.0 - down / 0.46;
            put(leg, base * f * Mat4::from_translation(vec3(-0.06 * crouch, 0.46 * sq + 0.02 * hop, 0.095)) * Mat4::from_rotation_z(a * s) * Mat4::from_scale(vec3(1.0, sq, 1.0)));
            // hands near the camera on the breast while standing, swinging while walking
            let hold = (1.0 - sw.min(1.0)) * if who == 0 { 1.0 } else { 0.35 };
            put(arm, body * f * Mat4::from_translation(people::SHOULDER) * Mat4::from_rotation_y(0.55 * hold) * Mat4::from_rotation_z(-a * 0.9 * s + 0.62 * hold) * Mat4::from_rotation_x(-0.10));
        }
    }

    /// cars, their driver, the teacher at the school, rubbish and traps
    pub fn stuff(&self, items: &mut Vec<Item>, g: &Outing, busy: bool) {
        let mut put = |mesh: usize, m: Mat4| items.push(Item { mesh, model: m, shadow: true, fill: 0.0 });
        let flip = Mat4::from_scale(vec3(1.0, 1.0, -1.0));
        for (i, c) in g.cars.iter().enumerate() {
            // looking through the camera: your own vehicle is not in the picture
            if g.drive == Some(i) && g.view != crate::outing::View::Walk { continue; }
            if c.kind > 1 {
                let big = c.kind == 3;
                let base = Mat4::from_translation(c.pos) * Mat4::from_rotation_y(c.yaw) * Mat4::from_rotation_z(c.tilt.x) * Mat4::from_rotation_x(c.tilt.y);
                put(self.cars[if big { 5 } else { 4 }], base * Mat4::from_scale(Vec3::splat(if big { 0.80 } else { 1.0 })));
                if g.drive != Some(i) { if !big { put(self.cars[6], base * Mat4::from_translation(vec3(0.1, 0.34, 0.3)) * Mat4::from_rotation_z(1.45)); } continue; }
                let mut sit = |w: [usize; 4], seat: Vec3, hands: f32, sway: f32| {
                    let b = base * Mat4::from_translation(seat) * Mat4::from_rotation_y(sway);
                    put(w[0], b);
                    put(w[1], b * Mat4::from_translation(people::NECK));
                    for s in [1.0f32, -1.0] {
                        let f = if s < 0.0 { flip } else { Mat4::IDENTITY };
                        put(w[2], b * f * Mat4::from_translation(people::SHOULDER) * Mat4::from_rotation_y(0.15 * s) * Mat4::from_rotation_z(hands + 0.25 * s * sway * 4.0));
                        put(w[3], b * f * Mat4::from_translation(vec3(0.02, 0.46, 0.095)) * Mat4::from_rotation_z(1.35));
                    }
                };
                if big { sit(self.person, vec3(1.02, 0.17, 0.0), 0.5, 0.0); if g.driver { sit(self.rau, vec3(-1.55, 0.17, 0.0), 0.35, 0.0); } }
                else {
                    let a = (c.wheel * 1.7).sin();
                    sit(self.person, vec3(-0.10, 0.02, 0.0), 1.05, a * 0.16);
                    put(self.cars[6], base * Mat4::from_translation(vec3(0.62, 0.62, 0.45 * a)) * Mat4::from_rotation_x(-0.75 * a) * Mat4::from_rotation_z(0.35 * (c.wheel * 1.7).cos()));
                }
                continue;
            }
            let jeep = c.kind == 1;
            let base = Mat4::from_translation(c.pos) * Mat4::from_rotation_y(c.yaw) * Mat4::from_rotation_z(c.tilt.x) * Mat4::from_rotation_x(c.tilt.y) * if jeep || g.drive == Some(i) { Mat4::IDENTITY } else { Mat4::from_rotation_x(-0.16) };
            put(self.cars[if jeep { 2 } else { 0 }], base);
            let ws: &[Vec3] = if jeep { &crate::things::JEEP_WHEELS } else { &crate::things::SCOOTER_WHEELS };
            let r = if jeep { 0.36 } else { 0.24 };
            for w in ws { put(self.cars[if jeep { 3 } else { 1 }], base * Mat4::from_translation(*w) * Mat4::from_rotation_y(if w.x > 0.0 { -c.steer * 0.42 } else { 0.0 }) * Mat4::from_rotation_z(-c.wheel / r)); }
            for who in 0..2 {
                // who 0: the person; who 1: Nam at the wheel
                if g.drive != Some(i) || who == 1 && !g.driver { continue; }
                let wheel = who == 1 || !g.driver;
                let [torso, head, arm, leg] = if who == 1 { self.nam } else { self.person };
                let seat = if jeep { vec3(-0.36, 0.42, if wheel { 0.32 } else { -0.32 }) } else { vec3(-0.24, 0.26, 0.0) };
                let hip = vec3(0.0, 0.46, 0.0);
                let b = base * Mat4::from_translation(seat);
                let lean = Mat4::from_translation(hip) * Mat4::from_rotation_z(if jeep { 0.06 } else { -0.10 }) * Mat4::from_translation(-hip);
                put(torso, b * lean);
                put(head, b * lean * Mat4::from_translation(people::NECK) * Mat4::from_rotation_y(-c.steer * 0.35) * Mat4::from_rotation_z(0.06));
                for s in [1.0f32, -1.0] {
                    let f = if s < 0.0 { flip } else { Mat4::IDENTITY };
                    put(arm, b * lean * f * Mat4::from_translation(people::SHOULDER) * Mat4::from_rotation_y(0.10) * Mat4::from_rotation_z(if wheel { 1.20 + s * c.steer * 0.18 } else { 0.62 }) * Mat4::from_scale(vec3(1.0, 1.12, 1.0)));
                    put(leg, b * f * Mat4::from_translation(hip + vec3(0.02, 0.0, 0.095)) * Mat4::from_rotation_z(if jeep { 1.30 } else { 0.85 }));
                }
            }
        }
        for (i, p) in g.trash.iter().enumerate() { put(self.junk[i % 3], Mat4::from_translation(*p) * Mat4::from_rotation_y(i as f32 * 2.1) * Mat4::from_scale(Vec3::splat(1.5))); }
        for (i, p) in g.snares.iter().enumerate() { put(self.junk[3], Mat4::from_translation(*p) * Mat4::from_rotation_y(i as f32 * 1.7)); }
        // Nam waits beside his jeep
        if let Some((at, yaw)) = g.cars.iter().any(|c| c.kind == 1).then_some(g.nam).filter(|_| !g.driver && !g.is_night()) {
            let d = Outing::dir(yaw, 0.0);
            let p = at + vec3(-d.z, 0.0, d.x) * -1.35 + d * 0.9;
            let p = vec3(p.x, g.floor(p.x, p.z), p.z);
            let v = g.pos - p;
            self.stand(items, self.nam, p, if v.length() < 14.0 { Outing::yaw_to(v) } else { yaw }, v.length() < 12.0, g.t);
        }
        let late = g.hour > 22.0 || g.hour < 5.3;
        for f in g.folk.iter().filter(|_| !late) { let (p, d) = crate::vibe::folk_at(g.place.kind, f); if p.distance(g.pos) > 150.0 { continue; } let k = f[3] as usize; let w = f[1] * 4.2; let wheel = k == 5 || k == 6; items.push(Item { mesh: self.folk[k], shadow: true, fill: 0.0, model: Mat4::from_translation(p + Vec3::Y * if wheel { 0.0 } else { 0.035 * w.sin().abs() }) * Mat4::from_rotation_y(Outing::yaw_to(d)) * Mat4::from_rotation_x(if wheel { 0.0 } else { 0.035 * w.sin() }) }); }
        for b in &g.boats { let (p, d) = Outing::boat_at(b); let k = b[3] as usize; let w = g.t * 1.3 + b[0]; items.push(Item { mesh: self.boats[k], shadow: true, fill: 0.0, model: Mat4::from_translation(p + Vec3::Y * 0.03 * w.sin()) * Mat4::from_rotation_y(Outing::yaw_to(d) + if k == 0 { 0.22 * (g.t * 1.6 + b[2]).sin() } else { 0.0 }) * Mat4::from_rotation_z(0.02 * (w * 0.8).sin()) * Mat4::from_rotation_x(0.03 * (w * 0.7).cos()) }); }
        // Rau waits at the steps
        if g.place.kind == crate::hoian::K && !(g.driver && g.afloat()) {
            let p = rau_at();
            let v = g.pos - p;
            self.stand(items, self.rau, p, if v.length() < 16.0 { Outing::yaw_to(v) } else { 0.3 }, v.length() < 14.0, g.t + 2.0);
        }
        if g.place.kind == 0 && !g.is_night() && !busy {
            // she stands on the porch and waves
            let p = porch();
            let v = g.pos - p;
            let yaw = if v.length() < 14.0 { Outing::yaw_to(v) } else { 0.0 };
            self.stand(items, self.teacher, p, yaw, v.length() < 16.0, g.t);
        }
    }
    /// somebody stands here, and waves when you come
    fn stand(&self, items: &mut Vec<Item>, who: [usize; 4], p: Vec3, yaw: f32, wave: bool, t: f32) {
        let mut put = |mesh: usize, m: Mat4| items.push(Item { mesh, model: m, shadow: true, fill: 0.0 });
        let b = Mat4::from_translation(p) * Mat4::from_rotation_y(yaw);
        let [torso, head, arm, leg] = who;
        put(torso, b);
        put(head, b * Mat4::from_translation(people::NECK) * Mat4::from_rotation_z(0.03 + (t * 1.1).sin() * 0.03));
        for s in [1.0f32, -1.0] {
            let f = if s < 0.0 { Mat4::from_scale(vec3(1.0, 1.0, -1.0)) } else { Mat4::IDENTITY };
            put(leg, b * f * Mat4::from_translation(vec3(0.0, 0.46, 0.095)));
            put(arm, b * f * Mat4::from_translation(people::SHOULDER) * if s > 0.0 && wave { Mat4::from_rotation_x(-2.5 + (t * 6.0).sin() * 0.28) } else { Mat4::from_rotation_x(-0.10) });
        }
    }

    pub fn draw(&mut self, kind: usize, hour: f32, t: f32, cam: &Cam, mut items: Vec<Item>, dust: bool, extra_branch: Option<Mat4>) {
        if self.blind { return; }
        let (env, night, warm) = light(kind, hour);
        self.env = env;
        self.night = night;
        if (hour - self.sky_h).abs() > if (4.8..7.6).contains(&hour) || (16.4..19.2).contains(&hour) { 0.03 } else { 0.15 } {
            let m = sky(env.sun, night, warm, env.fog_col);
            self.gfx.replace(self.sky, &m);
            self.sky_h = hour;
        }
        let aspect = macroquad::window::screen_width() / macroquad::window::screen_height();
        let view = Mat4::look_at_rh(cam.pos, cam.pos + cam.dir, Vec3::Y);
        let near = if cam.fov < 0.5 { 0.5 } else { 0.12 };
        let proj = Mat4::perspective_rh_gl(cam.fov, aspect, near, 2600.0);
        // only what is in front, and what throws a shadow near the middle
        let half = (cam.fov * 0.5).tan() * (1.0 + aspect * aspect).sqrt();
        let ang = half.atan();
        let zoom = cam.fov < 0.5;
        let (mid, sr) = if zoom { (cam.pos + cam.dir * cam.focus, (cam.focus * half * 1.4).clamp(2.0, 30.0)) } else { (cam.pos + vec3(cam.dir.x, 0.0, cam.dir.z).normalize_or_zero() * 24.0, 38.0) };
        let mut all: Vec<Item> = vec![];
        for c in &self.chunks {
            let v = c.c - cam.pos;
            let d = v.length();
            let seen = d < c.r || { let a = (v.dot(cam.dir) / d).clamp(-1.0, 1.0).acos(); a - (c.r / d).min(1.0).asin() < ang };
            // far away the forest is one simple green skin
            let whole = vec2(cam.pos.x, cam.pos.z).distance(c.mid) < if zoom { 390.0 } else { 270.0 };
            if self.wide && c.size == 2 && whole || self.wide && c.size == 0 && !whole { continue; }
            let small = c.size == 1;
            let far = match c.size { 1 => if zoom { 95.0 } else { 62.0 }, 0 => 420.0, _ => 2000.0 };
            let sh = c.c.distance(mid) < c.r + sr * 1.3 && !(small && !zoom && d > 45.0) && c.size != 2;
            let seen = seen && d - c.r < far;
            if seen || sh { all.push(Item { mesh: c.id, model: Mat4::IDENTITY, shadow: sh, fill: 0.0 }); }
        }
        if let Some(m) = extra_branch { items.push(Item { mesh: if kind == 6 { self.boulder } else { self.branch }, model: m, shadow: true, fill: 0.0 }); }
        all.append(&mut items);
        all.push(Item { mesh: self.far, model: Mat4::IDENTITY, shadow: false, fill: 0.0 });
        all.push(Item { mesh: self.sky, model: Mat4::from_translation(vec3(cam.pos.x, 0.0, cam.pos.z)), shadow: false, fill: 0.0 });
        let mut motes = Mesh::new();
        if dust {
            let inv = view.inverse();
            let (right, up) = (inv.transform_vector3(Vec3::X), inv.transform_vector3(Vec3::Y));
            let mut r = Rng(4242);
            let (n, a, b, s) = if zoom { (46, cam.focus * 0.4, cam.focus * 1.8, 0.0009 * cam.focus * cam.fov / 0.16) } else { (190, 1.5, 14.0, 0.011) };
            for i in 0..n {
                let d = r.r(a, b);
                let ph = i as f32 * 1.7;
                let sp = d * half * 0.9;
                let p = cam.pos + cam.dir * d + right * (r.r(-1.0, 1.0) * sp + (t * 0.13 + ph).sin() * 0.12 * half) + up * (r.r(-0.6, 0.7) * sp + (t * 0.09 + ph * 1.3).cos() * 0.10 * half);
                let c = if night > 0.5 { [0.75, 1.0, 0.45] } else { [1.0, 0.93, 0.72] };
                let zk = if zoom { 0.40 } else { 1.0 };
                let k = zk * if night > 0.5 { if i % 5 == 0 { ((t * 1.4 + ph).sin()).max(0.0) * 1.3 } else { 0.0 } } else { 0.75 };
                motes.mote(p, right, up, s * r.r(0.5, 1.4) * (0.6 + if zoom { 0.6 } else { d * 0.12 }), c, r.r(0.25, 0.8) * k * (0.6 + 0.4 * (t * 0.7 + ph).sin()));
            }
        }
        self.tris = all.len();
        let tide = if crate::outing::has_sea(kind) { let q = crate::outing::tide(self.month, hour); if q < 0.0 { q * 0.30 } else { q * 0.14 } } else { 0.0 };
        self.gfx.render(&Frame { tide,
            view, proj, cam: cam.pos, items: &all, env: Env { wind: if zoom { 0.6 } else { 1.0 }, ..env }, time: t, shadow_at: mid, shadow_r: sr,
            dof: (cam.focus, cam.blur), motes: &motes.v, grade: [0.13, 1.08, 1.03 * self.expo],
        });
    }

    pub fn birds(&mut self, g: &Outing, cam: &Cam, items: &mut Vec<Item>) {
        for b in &g.birds {
            let v = b.pos - cam.pos;
            let d = v.length();
            if d > 430.0 || (d > 3.0 && v.dot(cam.dir) < -2.0) { continue; }
            let px = SPECIES[b.sp].cm / 100.0 / (2.0 * d * (cam.fov * 0.5).tan()) * 1080.0;
            if px < 1.2 { continue; }
            let hi = px > 70.0;
            let animal = SPECIES[b.sp].animal;
            let id = SPECIES[b.sp].id;
            if crate::beasts::is(id) {
                let gallop = matches!(b.state, State::Fly { from, to, dur, .. } if from.distance(to) / dur > 3.0);
                let walk = matches!(b.state, State::Fly { .. });
                // it eats for a while, then looks up; an alarmed animal always looks up
                let eat = if walk || b.alarm > 0.35 || !crate::beasts::grazes(id) { 0.0 } else { smooth(((g.t * 0.16 + b.seed).sin() + 0.25) / 0.3) };
                self.nod = -eat * match id { "zebra" => 1.25, "gnu" => 1.05, "buffalo" => 0.75, "gazelle" => 1.55, _ => 0.55 } + if id == "mgiraffe" { 0.04 * (g.t * 0.5 + b.seed).sin() - if walk { 0.10 } else { 0.0 } } else { 0.0 };
                let f = g.t * if gallop { 11.0 } else { 3.6 } * (1.2 / crate::beasts::middle(id).sqrt()).min(1.4);
                self.bird(items, b.sp, hi, b.pos + Vec3::Y * if gallop { (f.sin().abs()) * 0.12 } else { 0.0 }, b.yaw, b.head, if gallop { f.sin() * 0.05 } else { 0.0 }, if walk { Some(f.sin() * if gallop { 1.5 } else { 1.0 }) } else { None });
                continue;
            }
            match b.state {
                State::Sit => {
                    let hop = if animal || SPECIES[b.sp].cm > 36.0 { 0.0 } else { ((g.t * 0.8 + b.seed).sin() * 40.0 - 39.0).max(0.0) * SPECIES[b.sp].cm * 0.0010 };
                    self.bird(items, b.sp, hi, b.pos + Vec3::Y * hop, b.yaw, b.head, b.bob + b.tilt, None);
                }
                State::Fly { .. } if runs(SPECIES[b.sp].id) => { let w = g.t * 9.0; self.bird(items, b.sp, hi, b.pos + Vec3::Y * w.sin().abs() * 0.10, b.yaw, 0.0, w.sin() * 0.05, None); }
                State::Fly { .. } => {
                    let f = (15.0 / (SPECIES[b.sp].cm / 12.0).sqrt()).clamp(6.0, 14.0);
                    let w = (g.t * f + b.seed).sin() * 0.85 + 0.15;
                    let hop = if animal { (g.t * 11.0).sin().abs() * 0.18 } else { 0.0 };
                    self.bird(items, b.sp, hi, b.pos + Vec3::Y * hop, b.yaw, 0.0, if animal { (g.t * 11.0).sin() * 0.2 } else { 0.0 }, Some(w));
                }
                State::Sally { .. } => { let f = (15.0 / (SPECIES[b.sp].cm / 12.0).sqrt()).clamp(6.0, 14.0); let w = (g.t * f + b.seed).sin() * 0.7 + 0.12; self.bird(items, b.sp, hi, b.pos, b.yaw, 0.0, 0.0, Some(w)); }
                State::Soar { .. } => { let w = 0.24 + (g.t * 0.6 + b.seed).sin() * 0.05; self.bird(items, b.sp, hi, b.pos, b.yaw, 0.0, 0.0, Some(w)); }
            }
        }
    }
}
