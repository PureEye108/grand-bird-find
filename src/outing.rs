//! The rules: walking, birds that live by place, month and hour, the camera and its stars. No drawing in here,
//! so the computer player can play without a window.
use crate::data::*;
use crate::hab::fits;
use crate::mesh::Rng;
use crate::place::*;
use macroquad::math::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View { Walk, Bino, Camera }

#[derive(Clone, Copy)]
pub struct Input { pub mv: Vec2, pub run: bool, pub crouch: bool, pub turn: Vec2, pub view: View, pub zoom: f32, pub shoot: bool, pub bike: bool, pub flat: bool, pub enter: bool, pub jump: bool }
impl Default for Input { fn default() -> Self { Input { mv: Vec2::ZERO, run: false, crouch: false, turn: Vec2::ZERO, view: View::Walk, zoom: 0.0, shoot: false, bike: false, flat: false, enter: false, jump: false } } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Sit, Fly { from: Vec3, to: Vec3, dur: f32, out: bool }, Soar { a: f32 }, /// out for an insect and back to the same branch
    Sally { a: f32 } }

pub const SHUTTER: [f32; 9] = [60.0, 125.0, 250.0, 500.0, 1000.0, 1600.0, 2500.0, 4000.0, 8000.0];
pub const STOPS: [f32; 9] = [2.8, 4.0, 5.6, 6.3, 8.0, 9.0, 11.0, 13.0, 16.0];
pub const ISO: [f32; 9] = [100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6400.0, 12800.0, 25600.0];
/// settings of the camera: places in the three lists above
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dial { pub manual: bool, pub sh: usize, pub ap: usize, pub iso: usize }

pub struct Bird {
    pub sp: usize, pub state: State, pub perch: usize, pub pos: Vec3, pub yaw: f32, pub head: f32, head_to: f32, head_t: f32, pub t: f32, stay: f32, call_t: f32,
    /// 0 calm .. 1 sees you
    pub alarm: f32,
    pub noticed: f32, /// seconds it stays marked after it was found with the binoculars
    pub spotted: f32, pub seed: f32, pub bob: f32, pub tilt: f32,
}

#[derive(Clone)]
pub struct Shot { pub bird: Option<usize>, pub sp: usize, pub size: f32, pub sharp: f32, pub open: f32, pub ok: [bool; 4], pub stars: u8, pub dist: f32, pub fly: bool, pub over: f32, pub manual: bool }

pub enum Ev { Call { sp: usize, pos: Vec3 }, Shot(Shot), Flew(usize), Step, Ride, Leave, Trash, Snare, School, Road, Crash, Spotted(usize) }

/// things to use with the key E
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use { Ride(usize), Leave, Trash(usize), Snare(usize), School, Road }

/// scooter (0) or jeep (1)
pub struct Car { pub kind: u8, pub pos: Vec3, pub yaw: f32, pub speed: f32, pub steer: f32, pub wheel: f32, pub tilt: Vec2 }

/// drives by itself along `path` (the goal is the first point, as in Place::route)
pub struct Pilot { pub path: Vec<Vec3>, pub stop: bool, stuck: f32 }

impl Pilot { pub fn new(path: Vec<Vec3>) -> Pilot { Pilot { path, stop: false, stuck: 0.0 } } }

pub struct Outing {
    pub pilot: Option<Pilot>, /// Nam drives: you sit beside him and may use the camera
    pub driver: bool,
    pub cars: Vec<Car>, pub drive: Option<usize>, /// where Nam waits with his jeep: place and direction
    pub nam: (Vec3, f32), pub trash: Vec<Vec3>, pub snares: Vec<Vec3>, free_look: f32, pub dial: Dial, turn_v: Vec2, stare: (usize, f32), cam_l: f32, cam_y: f32,
    pub place: Place, pub birds: Vec<Bird>, pub rng: Rng, pub hour: f32, pub month: usize, pub t: f32,
    pub pos: Vec3, pub yaw: f32, pub pitch: f32, pub body_yaw: f32, pub speed: f32, pub walk: f32, /// height above the ground and speed upwards while jumping
    pub hop: f32, pub hop_v: f32,
    pub crouch: f32, /// 1 = lying on the ground
    pub flat: f32, pub bike: bool, pub view: View,
    pub mm: f32, pub lens: usize, pub bino: usize, /// binoculars: 0 very wide .. 1 very near
    /// Nam drives to a place that was chosen on the map
    pub taxi: bool, /// after the binoculars the camera begins as wide as they were and then comes near (logarithm, 0 = there)
    pub ease: f32, pub near: f32, /// test mode: very fast, through trees and over water
    pub fast: bool, pub breath: f32, pub sway: Vec2, turn_rate: f32,
    spawn_t: f32, call_gap: f32, step_t: f32, pub stuck: f32,
    /// boats of other people: place on the way around the island, speed, metres beside the middle, kind
    pub boats: Vec<[f32; 4]>, /// people in the streets, see vibe.rs
    pub folk: Vec<[f32; 5]>,
}

/// so many birds live around the player
const CROWD: usize = 46;
pub const EYE: f32 = 1.42;
/// a bird is big enough when its length is this part of the picture height
pub const BIG: f32 = 0.22 / WIDE;
/// the camera shows more than a real one: with 400 mm you see as wide as with the binoculars at the start, so a bird is found again
pub const WIDE: f32 = 2.5;
pub const NEAR: f32 = 0.68;

impl Outing {
    pub fn new(place: Place, seed: u32, hour: f32, month: usize) -> Outing {
        let (pos, yaw) = place.start;
        let mut g = Outing { pilot: None, driver: false, cars: vec![], drive: None, nam: (Vec3::ZERO, 0.0), trash: vec![], snares: vec![], free_look: 0.0, dial: Dial { manual: false, sh: 3, ap: 3, iso: 2 }, turn_v: Vec2::ZERO, stare: (999, 0.0), cam_l: 4.0, cam_y: 0.0, place, birds: vec![], rng: Rng(seed | 1), hour, month, t: 0.0, pos, yaw, pitch: 0.0, body_yaw: yaw, speed: 0.0, walk: 0.0, hop: 0.0, hop_v: 0.0, crouch: 0.0, flat: 0.0, bike: false, view: View::Walk,
            mm: 300.0, lens: 0, bino: 0, taxi: false, ease: 0.0, near: NEAR, fast: false, breath: 1.0, sway: Vec2::ZERO, turn_rate: 0.0, spawn_t: 0.0, call_gap: 2.0, step_t: 0.0, stuck: 0.0, boats: vec![], folk: crate::vibe::folk(0) };
        g.folk = crate::vibe::folk(g.place.kind);
        if g.place.kind == crate::hoian::K { let n = crate::isle::isle().ring.len() as f32; for i in 0..13 { let k = [0.0, 1.0, 0.0, 2.0, 1.0][i % 5]; let s = if i % 2 == 0 { 1.0 } else { -1.0 }; g.boats.push([n * (i as f32 * 0.077 + 0.02) , s * if k == 0.0 { 0.9 } else { 1.5 }, 8.0 * s, k]); } }
        // look along the way
        let p = if g.place.kind == 0 { vec![] } else { g.place.path.clone() };
        if let Some(n) = p.iter().filter(|q| q.z > pos.z + 6.0).min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos))) { g.yaw = Self::yaw_to(*n - pos); g.body_yaw = g.yaw; }
        g.park();
        g.fill();
        g
    }
    /// cars and scooters wait at these places
    fn park(&mut self) {
        let k = self.place.kind;
        let v: Vec<(u8, f32, f32, f32)> = match k {
            0 => {
                // beside the road: near the start, the school, the peak, the gate of each trail
                let at = |kind: u8, x: f32, z: f32, k: f32| { let (p, d) = on_road(x, z); let s = vec3(-d.z, 0.0, d.x); let q = p + s * k; (kind, q.x, q.z, Self::yaw_to(d)) };
                let s = school_at();
                vec![at(0, -176.0, 258.0, -2.7), (1, s.x + 13.0, s.z + 9.0, 1.57), at(1, -92.0, 258.0, 2.8), at(0, -262.0, 290.0, 2.7), at(0, -222.0, -82.0, 2.7), at(0, -8.0, 70.0, -2.7), at(1, 60.0, 72.0, 2.8), at(0, 105.0, 243.0, 2.7), at(0, 275.0, 28.0, 2.7), at(0, 390.0, 100.0, 2.7), at(1, 500.0, 12.0, 2.8), at(0, 620.0, 35.0, 2.7), at(0, -495.0, 88.0, 2.7), at(0, -180.0, 125.0, 2.7), at(0, -115.0, -70.0, 2.7)]
            }
            9 => { let t = |z: f32| crate::wild::tx(9, z); let (a, b) = (crate::hoian::berth(0), crate::hoian::berth(1)); vec![(0, t(-172.0) + 1.7, -172.0, -1.5), (1, t(-150.0) - 1.2, -150.0, -1.5), (2, a.x, a.z, -1.6), (3, b.x, b.z, -1.6), (0, t(-40.0) + 1.8, -40.0, -1.5), (1, t(60.0) - 1.3, 60.0, -1.5), (0, t(170.0) + 1.8, 170.0, -1.5), (0, t(330.0) - 1.8, 330.0, 1.6)] }
            1 => vec![(0, 21.5, -14.0, -1.57), (1, 9.8, 16.0, 1.57), (0, 21.5, -240.0, -1.57), (1, 14.2, -330.0, -1.57), (0, 21.5, 236.0, -1.57), (0, -69.8, 140.0, 1.57)],
            3.. => [(0u8, -26.0f32, 1.0f32), (1, 14.0, -1.0), (0, -212.0, 1.0), (1, -300.0, -1.0), (0, 150.0, 1.0), (1, 262.0, -1.0), (0, 340.0, 1.0)].iter().map(|(c, z, s)| (*c, crate::wild::tx(k, *z) + s * if *c == 1 { 1.3 } else { 1.8 }, *z, -1.5)).collect(),
            _ => vec![(0, path_x(-219.0) + 2.6, -219.0, -1.3), (1, path_x(-246.0) - 6.0, -246.0, -0.6), (0, path_x(126.0) + 0.9, 126.0, -1.6), (0, path_x(300.0) + 0.9, 300.0, -1.6)],
        };
        self.cars = v.into_iter().map(|(kind, x, z, yaw)| Car { kind, pos: vec3(x, self.floor(x, z), z), yaw, speed: 0.0, steer: 0.0, wheel: 0.0, tilt: Vec2::ZERO }).collect();
        self.drive = None;
        if let Some(c) = self.cars.iter().find(|c| c.kind == 1) { self.nam = (c.pos, c.yaw); }
    }
    /// somebody else drives: Nam, or the autopilot. Then the hands are free for the camera
    pub fn guest(&self) -> bool { self.drive.is_some() && (self.driver || self.pilot.is_some()) }
    /// Nam's jeep: with him at the wheel his waiting place moves along; when somebody left it far away, he fetches it unseen
    fn traffic(&mut self, dt: f32) {
        let me = self.pos;
        let kind = self.place.kind;
        for f in self.folk.iter_mut() {
            // at the end of the street they turn; near the person they wait
            let (p, d) = crate::vibe::folk_at(kind, f);
            let v = vec3(me.x - p.x, 0.0, me.z - p.z);
            if v.length() < if f[3] == 5.0 || f[3] == 6.0 { 3.4 } else { 1.7 } && v.dot(d) > -0.3 { continue; }
            f[1] += f[2] * dt;
            let end = crate::vibe::lines(kind)[f[0] as usize].len() as f32 * 2.0 - 3.0;
            if f[1] < 1.0 && f[2] < 0.0 || f[1] > end && f[2] > 0.0 { f[2] = -f[2]; }
        }
        if self.boats.is_empty() { return; }
        let at: Vec<Vec3> = self.boats.iter().map(|b| Self::boat_at(b).0).collect();
        for i in 0..self.boats.len() {
            let (p, d) = Self::boat_at(&self.boats[i]);
            let ahead = |q: Vec3, r: f32| { let v = vec3(q.x - p.x, 0.0, q.z - p.z); v.length() < r && v.dot(d) > -0.5 };
            if self.drive.is_some() && ahead(me, 9.0) || (0..at.len()).any(|j| j != i && self.boats[j][2] * self.boats[i][2] > 0.0 && ahead(at[j], 7.0) && (at[j] - p).dot(d) > 0.0) { continue; }
            self.boats[i][0] += self.boats[i][1] * dt / 3.0;
        }
    }
    /// where a boat of other people is, and where it looks
    pub fn boat_at(b: &[f32; 4]) -> (Vec3, Vec3) { let (p, d) = crate::isle::ring(b[0]); let d = d * b[1].signum(); (p + vec3(-d.z, 0.0, d.x) * b[2].abs(), d) }
    fn jeep_home(&mut self) {
        // the boats swim up and down a little
        let t = self.t;
        for (j, c) in self.cars.iter_mut().enumerate() { if c.kind > 1 { c.pos.y = 0.03 * (t * 1.3 + j as f32).sin(); } }
        let Some(i) = self.cars.iter().position(|c| c.kind == 1) else { return };
        if self.drive == Some(i) { if self.driver { self.nam = (self.cars[i].pos, self.cars[i].yaw); } return; }
        let (p, me) = (self.cars[i].pos, self.pos);
        if p.distance(self.nam.0) > 6.0 && p.distance(me) > 60.0 && self.nam.0.distance(me) > 60.0 { let (q, y) = self.nam; let c = &mut self.cars[i]; c.pos = q; c.yaw = y; c.speed = 0.0; }
        for j in 0..self.cars.len() { let k = self.cars[j].kind; if k < 2 || self.drive == Some(j) { continue; } let (q, me) = (crate::hoian::berth(k as usize - 2), self.pos); let c = &mut self.cars[j]; if c.pos.distance(q) > 6.0 && c.pos.distance(me) > if k == 3 { 170.0 } else { 60.0 } && q.distance(me) > 60.0 { c.pos = q; c.yaw = -1.6; c.speed = 0.0; } }
    }
    /// is the jeep where Nam waits?
    pub fn with_nam(&self, i: usize) -> bool { self.cars[i].pos.distance(self.nam.0) < 6.0 }
    /// on the water now
    pub fn afloat(&self) -> bool { self.drive.map_or(false, |i| self.cars[i].kind > 1) }
    /// dry ground beside the boat, near enough for a step
    pub fn ashore(&self) -> Option<Vec3> { self.ashore_at(self.pos) }
    fn ashore_at(&self, me: Vec3) -> Option<Vec3> {
        let k = self.place.kind;
        (0..20).flat_map(|a| [1.6f32, 2.4, 3.2, 4.0, 4.8].map(|r| (a as f32 * 0.314, r))).filter_map(|(a, r)| { let p = me + vec3(a.cos() * r, 0.0, a.sin() * r); let y = height(k, p.x, p.z); let mut q = vec3(p.x, y, p.z); if y > -0.02 && !self.place.push_out(&mut q, 0.34) { Some((r, q)) } else { None } }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// the way over the water to the nearest bank where a person can step out, last point first
    pub fn to_bank(&self) -> Option<Vec<Vec3>> {
        let (k, me) = (self.place.kind, self.pos);
        let mut best: Option<(f32, Vec3)> = None;
        for a in 0..40 {
            let d = vec3((a as f32 * 0.157).cos(), 0.0, (a as f32 * 0.157).sin());
            let mut r = 0.0;
            while r < 90.0 && best.map_or(true, |b| r < b.0) { let p = me + d * (r + 1.0); if height(k, p.x, p.z) > -0.34 || p.z.abs() > 436.0 { break; } r += 1.0; }
            let p = me + d * r;
            if r < 90.0 && best.map_or(true, |b| r < b.0) && self.ashore_at(p).is_some() { best = Some((r, p)); }
        }
        let (r, p) = best?;
        let n = (r / 2.0).ceil().max(1.0) as i32;
        Some((0..=n).map(|i| { let q = p.lerp(me, i as f32 / n as f32); vec3(q.x, 0.0, q.z) }).collect())
    }
    /// a basket boat with a paddle, or the boat of Rau
    fn float(&mut self, dt: f32, inp: &Input, ev: &mut Vec<Ev>) {
        let i = self.drive.unwrap();
        let k = self.place.kind;
        let sure = self.pilot.is_some();
        let c = &mut self.cars[i];
        let motor = c.kind == 3;
        let (top, acc) = if motor { (6.0, 2.0) } else { (3.2, 1.7) };
        let gas = inp.mv.y.clamp(-1.0, 1.0);
        if gas > 0.0 { c.speed += acc * gas * (1.0 - c.speed / top) * dt; } else if gas < 0.0 { c.speed = (c.speed + if c.speed > 0.0 { 2.6 } else { 0.8 } * gas * dt).max(-1.2); } else { c.speed *= 1.0 - (0.45 * dt).min(1.0); if c.speed.abs() < 0.06 { c.speed = 0.0; } }
        c.steer += (inp.mv.x.clamp(-1.0, 1.0) - c.steer) * (dt * 4.0).min(1.0);
        let turn = c.steer * if motor { (0.20 + c.speed.abs() * 0.22).min(0.95) } else { 1.0 };
        c.yaw -= turn * dt;
        let d = Self::dir(c.yaw, 0.0);
        let old = c.pos;
        let mut p = old + d * c.speed * dt;
        let nose = p + d * c.speed.signum() * if motor { 2.9 } else { 1.15 };
        if !sure && (height(k, nose.x, nose.z) > -0.34 || nose.z.abs() > 438.0) { if c.speed.abs() > 1.6 { ev.push(Ev::Crash); } c.speed *= -0.12; p = old; }
        if !sure { self.place.push_out(&mut p, if motor { 1.1 } else { 0.9 }); }
        let t = self.t;
        p.y = 0.03 * (t * 1.3 + i as f32).sin();
        let c = &mut self.cars[i];
        let stroke = if motor { 0.0 } else { (c.wheel * 1.7).sin() * (c.speed / top).clamp(0.0, 1.0) };
        let want = vec2(0.02 * (t * 1.1).sin() + if motor { c.speed * 0.010 } else { 0.0 }, 0.03 * (t * 0.9 + 1.0).sin() + stroke * 0.06 - turn * 0.05);
        c.tilt += (want - c.tilt) * (dt * 4.0).min(1.0);
        c.wheel += c.speed.abs().max(if gas.abs() > 0.1 || inp.mv.x.abs() > 0.1 { 1.4 } else { 0.0 }) * dt;
        c.pos = p;
        self.speed = c.speed.abs();
        self.pos = p;
        self.body_yaw = c.yaw;
        self.swing(dt, inp);
    }
    /// the view swings behind the vehicle when the mouse rests
    fn swing(&mut self, dt: f32, inp: &Input) {
        self.free_look = if inp.turn.length() > 0.002 { 1.6 } else { self.free_look - dt };
        let (w, go) = (self.body_yaw, self.speed > if self.afloat() { 0.5 } else { 1.0 });
        if self.free_look < 0.0 && go { self.yaw = (self.yaw + wrap(w - self.yaw) * (dt * 2.6).min(1.0)).rem_euclid(std::f32::consts::TAU); self.pitch += (-0.10 - self.pitch) * (dt * 1.6).min(1.0); }
    }
    pub fn door() -> Vec3 { school_at() + Vec3::X * 6.4 }
    /// the way for wheels from here to the road point nearest to the goal, last point first
    pub fn plan(&self, x: f32, z: f32) -> Vec<Vec3> {
        let k = self.place.kind;
        let me = self.pos;
        let at = |x: f32, z: f32| vec3(x, self.floor(x, z), z);
        let mut v = vec![];
        if self.afloat() {
            // along the middle of the water, the shorter way around the island
            let n = crate::isle::isle().ring.len() as i32;
            let (a, b) = (crate::isle::on_ring(me.x, me.z) as i32, crate::isle::on_ring(x, z) as i32);
            let f = (b - a).rem_euclid(n);
            let (s, m) = if f <= n / 2 { (1, f) } else { (-1, n - f) };
            let off = me - crate::isle::ring(a as f32).0;
            for i in 0..=m { let q = crate::isle::ring((a + s * i) as f32).0 + off * (1.0 - i as f32 / 5.0).max(0.0); v.push(vec3(q.x, 0.0, q.z)); }
            // at home back to the steps
            let q = crate::hoian::berth(1);
            let q = q - Vec3::X * 1.3;
            if vec2(x - q.x, z - q.z).length() < 10.0 { let e = *v.last().unwrap(); for i in 1..=4 { v.push(e.lerp(q, i as f32 / 4.0)); } }
            v.reverse();
            return v;
        }
        match k {
            0 => { let (q, _) = on_road(x, z); let mut r = self.place.route(me, q, true); if r.len() > 1 { r.remove(0); } return r; }
            1 => {
                // three ways from north to south: road, beach walk, river walk; one crossing in the middle
                let lines = [12.0f32, 26.5, -71.3];
                let near = |x: f32| lines.iter().copied().min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs())).unwrap();
                let (a, b, z) = (near(me.x), near(x), z.clamp(-434.0, 434.0));
                let mut go = |x0: f32, z0: f32, x1: f32, z1: f32| { let n = ((x1 - x0).hypot(z1 - z0) / 2.5).ceil().max(1.0) as i32; for i in 0..=n { let t = i as f32 / n as f32; v.push(at(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t)); } };
                if a == b { go(a, me.z.clamp(-434.0, 434.0), b, z); } else {
                    let river = a < 0.0 || b < 0.0;
                    let c = if river { 1.0 } else { (((me.z + 442.0 - 5.5) / 11.0).round() * 11.0 + 5.5 - 442.0).clamp(-420.0, 420.0) };
                    go(a, me.z.clamp(-434.0, 434.0), a, c);
                    if river {
                        let w: Vec<Vec3> = ways(1)[2].p.clone();
                        let w: Vec<Vec3> = if a < 0.0 { w } else { w.into_iter().rev().collect() };
                        let (p, q) = (w[0], w[w.len() - 1]);
                        go(a, c, p.x, p.z);
                        for s in w.windows(2) { go(s[0].x, s[0].z, s[1].x, s[1].z); }
                        go(q.x, q.z, b, c);
                    } else { go(a, c, b, c); }
                    go(b, c, b, z);
                }
            }
            _ => {
                let path_x = |z: f32| if k > 2 { crate::wild::tx(k, z) } else { path_x(z) };
                let near = |x: f32, z: f32| (-145..=145).map(|i| i as f32 * 3.0).min_by(|a, b| (path_x(*a) - x).hypot(a - z).total_cmp(&(path_x(*b) - x).hypot(b - z))).unwrap();
                let (mut a, b) = (near(me.x, me.z), near(x, z));
                while (a - b).abs() > 2.6 { v.push(at(path_x(a), a)); a += 2.5 * (b - a).signum(); }
                v.push(at(path_x(b), b));
            }
        }
        v.reverse();
        v
    }
    /// what the autopilot does now; true when it has arrived
    pub fn pilot_step(&mut self, dt: f32) -> (Input, bool) {
        let mut inp = Input::default();
        let (Some(mut p), Some(i)) = (self.pilot.take(), self.drive) else { return (inp, false) };
        let me = self.pos;
        let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
        // forget what lies behind
        let n = p.path.len();
        let from = n.saturating_sub(14);
        if let Some(k) = (from..n).min_by(|a, b| flat(p.path[*a], me).total_cmp(&flat(p.path[*b], me))) { p.path.truncate(k + 1); }
        let left = p.path.windows(2).map(|w| flat(w[0], w[1])).sum::<f32>() + flat(me, *p.path.last().unwrap()) * 0.5;
        let v = self.cars[i].speed;
        if p.stop || left < 1.6 || (p.path.len() == 1 && left < 3.0) {
            inp.mv.y = if v > 0.4 { -1.0 } else { 0.0 };
            if v.abs() <= 0.4 { self.cars[i].speed = 0.0; return (inp, true); }
            self.pilot = Some(p);
            return (inp, false);
        }
        // a point some metres ahead, and how sharp the road turns until there
        let ahead = |m: f32| { let mut l = 0.0; let mut q = *p.path.last().unwrap(); for w in p.path.windows(2).rev() { q = w[0]; l += flat(w[0], w[1]); if l > m { break; } } q };
        let q = ahead(3.5 + v.max(0.0) * 0.42);
        let to = |q: Vec3| wrap(Self::yaw_to(vec3(q.x - me.x, 0.0, q.z - me.z)) - self.cars[i].yaw);
        let dy = to(q);
        let mut bend = dy.abs();
        for m in [8.0f32, 14.0, 20.0, 27.0] {
            if m > 6.0 + v * 1.6 { break; }
            let (a, b) = (ahead(m), ahead(m + 5.0));
            if flat(a, b) > 1.0 { bend = bend.max(wrap(Self::yaw_to(vec3(b.x - a.x, 0.0, b.z - a.z)) - self.cars[i].yaw).abs() * 0.8); }
        }
        let want = (21.0 / (1.0 + bend * bend * 2.6)).clamp(4.0, 20.0).min(2.0 + left * 0.45).min(if self.driver { if self.taxi { 9.0 } else { 6.5 } } else { 99.0 });
        if dy.abs() > 0.9 && v.abs() < 2.0 {
            // facing the wrong way: turn on the spot
            self.cars[i].yaw += dy.signum() * 1.9 * dt;
            self.cars[i].speed *= 1.0 - (dt * 4.0).min(1.0);
            p.stuck = 0.0;
        } else {
            inp.mv = vec2((-dy * 2.4).clamp(-1.0, 1.0), if dy.abs() > 0.9 { -0.8 } else { ((want - v) * 0.6).clamp(-0.8, 1.0) });
            p.stuck = if v.abs() < 0.7 { p.stuck + dt } else { 0.0 };
        }
        // something is in the way: a little further along the road
        if p.stuck > 2.2 { let q = ahead(5.0); let c = &mut self.cars[i]; c.pos = q; c.speed = 0.0; self.pos = q; p.stuck = 0.0; }
        self.pilot = Some(p);
        (inp, false)
    }
    /// what the key E would do here
    pub fn usable(&self) -> Option<Use> {
        if self.afloat() {
            if let Some(i) = self.trash.iter().position(|p| vec2(p.x - self.pos.x, p.z - self.pos.z).length() < 3.2) { return Some(Use::Trash(i)); }
            return if self.speed < 1.6 && self.ashore().is_some() { Some(Use::Leave) } else { None };
        }
        if let Some(i) = self.drive { return if self.cars[i].speed.abs() < 4.0 { Some(Use::Leave) } else { None }; }
        if self.view != View::Walk { return None; }
        let near = |p: Vec3| vec2(p.x - self.pos.x, p.z - self.pos.z).length();
        if let Some(i) = self.trash.iter().position(|p| near(*p) < 1.9) { return Some(Use::Trash(i)); }
        if let Some(i) = self.snares.iter().position(|p| near(*p) < 2.2) { return Some(Use::Snare(i)); }
        if let Some(i) = (0..self.cars.len()).filter(|i| near(self.cars[*i].pos) < match self.cars[*i].kind { 0 => 2.0, 1 => 3.0, _ => 8.0 }).min_by(|a, b| near(self.cars[*a].pos).total_cmp(&near(self.cars[*b].pos))) { return Some(Use::Ride(i)); }
        if self.place.kind == 0 && near(Self::door()) < 4.2 { return Some(Use::School); }
        if exits(self.place.kind).iter().any(|p| near(*p) < if self.place.kind == 0 { 14.0 } else { 26.0 } || (self.place.kind != 0 && (self.pos.z - p.z).abs() < 9.0)) { return Some(Use::Road); }
        None
    }
    /// good ground for wheels: 1 road, less on sand, grass and in the forest
    fn grip(&self) -> f32 {
        let (x, z) = (self.pos.x, self.pos.z);
        let on = match self.place.kind { 0 => road_d(x, z) < ROAD_W + 0.4, 1 => (7.6..16.4).contains(&x) || (23.5..29.5).contains(&x) || (-73.5..-69.0).contains(&x), 3.. => (x - crate::wild::tx(self.place.kind, z)).abs() < crate::wild::TW + 0.3, _ => (x - path_x(z)).abs() < PATH_W + 0.4 };
        if on { if self.place.kind == 2 { 0.7 } else { 1.0 } } else if way_d(self.place.kind, x, z) < 0.3 { 0.5 } else { 0.38 }
    }
    fn wheels(&mut self, dt: f32, inp: &Input, ev: &mut Vec<Ev>) {
        if self.afloat() { return self.float(dt, inp, ev); }
        let i = self.drive.unwrap();
        let k = self.place.kind;
        let grip = self.grip();
        let c = &mut self.cars[i];
        let jeep = c.kind == 1;
        let (top, acc, rad) = if jeep { (19.0, 6.0, 1.0) } else { (14.0, 5.5, 0.45) };
        let top = if self.pilot.is_some() { 21.0 } else { top * grip };
        let gas = inp.mv.y.clamp(-1.0, 1.0);
        if gas > 0.0 { c.speed += acc * gas * (1.0 - c.speed / top).max(-1.5) * dt; } else if gas < 0.0 { c.speed += if c.speed > 0.3 { 13.0 } else { 3.5 * (1.0 + c.speed / 4.0).max(0.0) } * gas * dt; } else { c.speed *= 1.0 - (0.55 * dt).min(1.0); if c.speed.abs() < 0.15 { c.speed = 0.0; } }
        if c.speed > top { c.speed += (top - c.speed) * (dt * 1.5).min(1.0); }
        c.steer += (inp.mv.x.clamp(-1.0, 1.0) - c.steer) * (dt * 6.0).min(1.0);
        let turn = c.steer * (c.speed * 0.30).clamp(-1.35, 1.35) / (1.0 + c.speed.abs() * 0.035);
        c.yaw -= turn * dt;
        let d = Self::dir(c.yaw, 0.0);
        let old = c.pos;
        let mut p = old + d * c.speed * dt;
        let nose = p + d * c.speed.signum() * if jeep { 1.7 } else { 0.9 };
        let (y0, y1) = (firm(k, old.x, old.z), firm(k, nose.x, nose.z));
        let run = vec2(nose.x - old.x, nose.z - old.z).length().max(0.1);
        // the autopilot stays on the road, nothing can stop it there
        let sure = self.pilot.is_some();
        if sure {} else if y1 < water(k) + 0.02 || (y1 - y0) / run > 0.95 || (y1 - y0) / run < -2.2 { if c.speed.abs() > 2.0 { ev.push(Ev::Crash); } c.speed *= -0.15; p = old; }
        let q = p;
        if !sure { self.place.push_out(&mut p, rad); }
        if q.distance(p) > 0.02 { let c = &mut self.cars[i]; let head = (q - p).normalize_or_zero().dot(d * c.speed.signum()); if head > 0.4 { if c.speed.abs() > 3.0 { ev.push(Ev::Crash); } c.speed *= 0.25; } else { c.speed *= 1.0 - (dt * 3.0).min(1.0); } }
        // cars do not go through each other
        for j in 0..self.cars.len() { if j != i && !sure { let v = p - self.cars[j].pos; let l = vec2(v.x, v.z).length(); let m = rad + 0.9; if l < m && l > 0.01 { p.x += v.x / l * (m - l); p.z += v.z / l * (m - l); self.cars[i].speed *= 0.5; } } }
        // wedged between trees or on a bank: after three seconds back to the road
        if k == 0 && !sure && gas != 0.0 && self.cars[i].speed.abs() < 0.6 { self.stuck += dt; if self.stuck > 3.0 { self.stuck = 0.0; let (q, d) = on_road(p.x, p.z); p = q; self.pos = q; let c = &mut self.cars[i]; c.pos = q; c.speed = 0.0; if d.dot(Self::dir(c.yaw, 0.0)) < 0.0 { c.yaw = Self::yaw_to(-d); } else { c.yaw = Self::yaw_to(d); } } } else if self.cars[i].speed.abs() > 2.0 { self.stuck = 0.0; }
        p.x = p.x.clamp(-sx(k) + 8.0, sx(k) - 8.0);
        p.z = p.z.clamp(-sz(k) + 8.0, sz(k) - 8.0);
        let base = |x: f32, z: f32| self.floor(x, z);
        let r = vec3(-d.z, 0.0, d.x);
        let l = if jeep { 1.25 } else { 0.7 };
        let (f, b) = (base(p.x + d.x * l, p.z + d.z * l), base(p.x - d.x * l, p.z - d.z * l));
        let (rr, ll) = (base(p.x + r.x * 0.75, p.z + r.z * 0.75), base(p.x - r.x * 0.75, p.z - r.z * 0.75));
        let y = (f + b) * 0.5;
        let lean = if jeep { ((ll - rr) / 1.5).atan() } else { c_lean(turn, self.cars[i].speed) };
        let want = vec2(((f - b) / (2.0 * l)).atan(), lean);
        let c = &mut self.cars[i];
        c.tilt += (want - c.tilt) * (dt * 9.0).min(1.0);
        c.wheel += c.speed * dt;
        p.y = old.y + (y - old.y) * (dt * 16.0).min(1.0);
        c.pos = p;
        self.speed = c.speed.abs();
        self.pos = p;
        self.body_yaw = c.yaw;
        self.swing(dt, inp);
    }
    /// yaw 0 looks along +x, the models do too
    pub fn yaw_to(d: Vec3) -> f32 { (-d.z).atan2(d.x) }
    pub fn dir(yaw: f32, pitch: f32) -> Vec3 { vec3(yaw.cos() * pitch.cos(), pitch.sin(), -yaw.sin() * pitch.cos()) }
    /// in a vehicle that stands still: camera and binoculars work from the seat
    pub fn parked(&self) -> bool { self.pilot.is_none() && self.drive.map_or(false, |i| self.cars[i].speed.abs() < 0.35) }
    pub fn eye(&self) -> Vec3 {
        let seat = match self.drive { Some(i) if self.cars[i].kind == 1 => 0.42, Some(i) if self.cars[i].kind == 2 => -0.35, Some(i) if self.cars[i].kind == 3 => 0.10, Some(_) => 0.22, None => 0.0 };
        self.pos + Vec3::Y * (EYE + seat - 0.42 * self.crouch - 0.62 * self.flat)
    }
    pub fn look(&self) -> Vec3 { Self::dir(self.yaw + self.sway.x, self.pitch + self.sway.y) }
    /// picture angle from bottom to top
    pub fn fov(&self) -> f32 {
        match self.view {
            View::Walk => 56f32.to_radians(),
            // very wide to search, and the wheel brings far things near
            View::Bino => { let f = BINOS[self.bino].field; let (a, b) = ((f * 5.8).min(48.0), 36.0 / BINOS[self.bino].mag); (a * (b / a).powf(self.near)).to_radians() }
            View::Camera => 2.0 * (12.0 * WIDE * self.ease.exp() / self.mm).atan(),
        }
    }
    /// how far the binoculars can find a bird, metres
    pub fn reach(&self) -> f32 { (BINOS[self.bino].mag * 40.0).min(430.0) }
    pub fn zoom_range(&self) -> (f32, f32) { let l = &LENSES[self.lens]; (l.mm0.max(50.0), l.mm1) }

    /// a few birds fly out of the box of the centre into the trees
    pub fn release(&mut self, sp: usize, from: Vec3, n: usize) {
        for i in 0..n {
            let seed = self.rng.r(0.0, 100.0);
            let to = self.free_perch(sp, 12.0, 70.0, from);
            let (to, out, perch) = match to { Some(p) => (self.seat(sp, p), false, p), None => (from + vec3(-20.0 - 4.0 * i as f32, 12.0, 30.0 - 18.0 * i as f32), true, 0) };
            let st = from + vec3(0.0, 0.1 * i as f32, 0.15 * i as f32 - 0.2);
            self.birds.push(Bird { sp, state: State::Fly { from: st, to, dur: (st.distance(to) / 6.5).max(1.5) + i as f32 * 0.5, out }, perch, pos: st, yaw: 0.0, head: 0.0, head_to: 0.0, head_t: 0.0, t: 0.0, stay: 60.0, call_t: 4.0 + 3.0 * i as f32, alarm: 0.0, noticed: 0.0, spotted: 0.0, seed, bob: 0.0, tilt: 0.0 });
        }
    }
    /// an animal sits in a real seat of its home near here (nothing when there is no such seat)
    pub fn bring(&mut self, sp: usize, near: f32, far: f32) -> Option<usize> {
        let me = self.pos;
        let p = self.free_perch(sp, near, far, me)?;
        Some(self.sit(sp, p))
    }
    /// this animal on this seat
    pub fn sit(&mut self, sp: usize, p: usize) -> usize {
        let (pos, open, seed) = (self.seat(sp, p), self.place.perches[p].open, self.rng.r(0.0, 100.0));
        self.birds.push(Bird { sp, state: State::Sit, perch: p, pos, yaw: Self::yaw_to(open) + 0.8, head: 0.0, head_to: 0.0, head_t: 0.0, t: 0.0, stay: 240.0, call_t: 3.0, alarm: 0.0, noticed: 0.0, spotted: 0.0, seed, bob: 0.0, tilt: 0.0 });
        let n = self.birds.len() - 1;
        self.settle(n);
        n
    }
    /// a place on a road or trail from where a seat of this kind can really be seen: (place, seat), not far from here
    pub fn view_of(&self, sp: usize, far: f32) -> Option<(Vec3, usize)> {
        let me = self.pos;
        let k = self.place.kind;
        let seats: Vec<usize> = (0..self.place.perches.len()).filter(|i| { let q = &self.place.perches[*i]; SPECIES[sp].per.contains(&q.kind) && fits(sp, q.hab) && q.pos.distance(me) < far }).collect();
        let mut best: Option<(f32, Vec3, usize)> = None;
        for p in ways(k).iter().flat_map(|w| w.p.iter()).chain(if k == 0 { roads() } else { &[] }.iter().flatten()).step_by(2) {
            let d = p.distance(me);
            if d > far || best.map_or(false, |b| b.0 <= d) { continue; }
            let e = vec3(p.x, self.floor(p.x, p.z) + EYE, p.z);
            if let Some(i) = seats.iter().find(|i| { let q = self.place.perches[**i].pos; let l = q.distance(e); l > 14.0 && l < 42.0 && self.place.clear(e, q + Vec3::Y * 0.3) }) { best = Some((d, e - Vec3::Y * EYE, *i)); }
        }
        best.map(|b| (b.1, b.2))
    }
    pub fn look_yaw(&self) -> f32 { self.yaw + self.sway.x }
    pub fn look_pitch(&self) -> f32 { self.pitch + self.sway.y }
    /// keep a bird a little longer
    pub fn hold(&mut self, i: usize, t: f32) { if let Some(b) = self.birds.get_mut(i) { b.stay = b.stay.max(b.t + t); } }
    /// the animal that is looked at now, or the nearest one that can be seen
    pub fn looked(&self) -> Option<usize> {
        let (e, d) = (self.eye(), if self.view == View::Walk { self.third().1 } else { self.look() });
        let wide = if self.view == View::Walk { 0.55 } else { (self.fov() * 0.6).cos() };
        (0..self.birds.len()).filter_map(|i| {
            let v = self.aim_point(i) - e;
            let l = v.length();
            let c = v.dot(d) / l.max(0.01);
            let far = if self.view == View::Walk { 45.0 } else { 300.0 };
            if c < wide || l > far || !self.place.clear(e, e + v) { return None; }
            Some((i, (1.0 - c) * 60.0 + l * if self.view == View::Walk { 0.10 } else { 0.01 }))
        }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }

    /// how likely this species is here now: month from the data, and the hour
    pub fn chance(&self, sp: usize) -> f32 { if self.place.kind == 0 && tidal(sp) && tide(self.month, self.hour) > 0.2 { return 0.0; } chance(self.place.kind, self.month, self.hour, sp) }

    /// so many live around the person; in the Serengeti whole herds
    fn crowd(&self) -> usize { if self.place.kind == 10 { 74 } else { CROWD } }
    /// a strong animal that is too near for somebody on foot
    pub fn danger(&self) -> Option<(usize, f32)> { if self.drive.is_some() { return None; } (0..self.birds.len()).filter(|i| crate::beasts::strong(SPECIES[self.birds[*i].sp].id)).map(|i| (i, self.birds[i].pos.distance(self.pos))).min_by(|a, b| a.1.total_cmp(&b.1)) }
    /// all birds in place at once (start, after a rest, after a journey)
    pub fn fill(&mut self) {
        self.birds.clear();
        for _ in 0..if self.place.kind == 10 { 260 } else { 160 } { if self.birds.len() < self.crowd() { self.spawn(true); } }
    }
    pub fn free_perch(&mut self, sp: usize, dmin: f32, dmax: f32, from: Vec3) -> Option<usize> {
        let s = &SPECIES[sp];
        let gap: f32 = match s.id { "elephant" | "mgiraffe" => 7.0, _ if crate::beasts::is(s.id) => 3.6, _ => 1.2 };
        let high = self.place.kind < 2 && tidal(sp) && tide(self.month, self.hour) > 0.2;
        let v: Vec<usize> = (0..self.place.perches.len())
            .filter(|i| {
                let p = &self.place.perches[*i];
                let d = p.pos.distance(from);
                s.per.contains(&p.kind) && (d > dmin || p.kind == "soar") && d < dmax && !self.birds.iter().any(|b| b.perch == *i || self.place.perches[b.perch].pos.distance(p.pos) < gap.max(if matches!(SPECIES[b.sp].id, "elephant" | "mgiraffe") { 6.0 } else { 0.0 }))
                    // only where this species really lives
                    && fits(sp, p.hab) && !(high && matches!(p.hab, crate::hab::Hab::Sand | crate::hab::Hab::Rocks | crate::hab::Hab::Wet)) && (p.pos.y < 1.4 || self.place.kind >= 2 || p.hab == crate::hab::Hab::Rocks || !matches!(s.id, "sandp" | "pond"))
            })
            .collect();
        if v.is_empty() { None } else { Some(v[self.rng.u() as usize % v.len()]) }
    }
    fn spawn(&mut self, start: bool) -> bool {
        let w: Vec<f32> = (0..SPECIES.len())
            .map(|i| { let n = self.birds.iter().filter(|b| b.sp == i).count(); let herd = crate::beasts::herd(SPECIES[i].id); if herd > 0 { if n >= herd { 0.0 } else { self.chance(i) * if n == 0 { 1.0 } else { 1.4 } } } else if n >= 3 || (n >= 1 && SPECIES[i].per[0] == "soar") { 0.0 } else { self.chance(i) * if n == 1 { 0.35 } else { 1.0 } } })
            .collect();
        let sum: f32 = w.iter().sum();
        if sum <= 0.0 { return false; }
        let mut r = self.rng.f() * sum;
        let mut sp = 0;
        for (i, x) in w.iter().enumerate() { if *x > 0.0 { sp = i; r -= x; if r <= 0.0 { break; } } }
        let from = self.pos;
        // herds stay together
        let friend = if crate::beasts::herd(SPECIES[sp].id) > 1 { self.birds.iter().find(|b| b.sp == sp && matches!(b.state, State::Sit)).map(|b| b.pos) } else { None };
        let near = friend.and_then(|q| self.free_perch(sp, 2.0, 24.0, q)).filter(|p| self.place.perches[*p].pos.distance(from) > if start { 14.0 } else { 34.0 });
        let Some(p) = near.or_else(|| self.free_perch(sp, if start { 14.0 } else { 34.0 }, if start { 330.0 } else { 260.0 }, from)) else { return false };
        let q = &self.place.perches[p];
        let (pos, open) = (self.seat(sp, p), q.open);
        let soar = q.kind == "soar";
        let side = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
        let yaw = Self::yaw_to(open) + side * self.rng.r(0.6, 1.3);
        let (stay, call_t, seed) = (self.rng.r(35.0, 90.0), self.rng.r(1.0, 14.0), self.rng.r(0.0, 100.0));
        self.birds.push(Bird { sp, state: if soar { State::Soar { a: seed } } else { State::Sit }, perch: p, pos, yaw, head: 0.0, head_to: 0.0, head_t: 0.0, t: 0.0, stay, call_t, alarm: 0.0, noticed: 0.0, spotted: 0.0, seed, bob: 0.0, tilt: 0.0 });
        let n = self.birds.len() - 1;
        self.settle(n);
        true
    }

    /// animals on four legs lie along the branch
    pub fn settle(&mut self, i: usize) {
        let b = &mut self.birds[i];
        let q = &self.place.perches[b.perch];
        b.tilt = 0.0;
        if !SPECIES[b.sp].animal || q.along == Vec3::ZERO || !matches!(b.state, State::Sit) { return; }
        b.pos = q.pos - q.along * 0.18;
        if !matches!(SPECIES[b.sp].id, "douc" | "rhesus") { b.yaw = Self::yaw_to(q.along); b.tilt = q.along.y.asin(); }
    }

    /// where the feet of this species are on this seat: a swimmer has them under water
    pub fn seat(&self, sp: usize, p: usize) -> Vec3 {
        let q = &self.place.perches[p];
        if q.kind == "pool" { q.pos - Vec3::Y * 0.82 } else if q.kind == "swim" { q.pos - Vec3::Y * crate::species::draught(SPECIES[sp].id) } else { q.pos }
    }

    fn send(&mut self, i: usize, scared: bool) {
        let (sp, from) = (self.birds[i].sp, self.birds[i].pos);
        let me = self.pos;
        let beast = runs(SPECIES[sp].id);
        let to = if beast && !scared { self.free_perch(sp, 3.0, 26.0, from) } else if scared && self.rng.f() < 0.35 && !beast { None } else if beast { self.free_perch(sp, 22.0, 90.0, from) } else { self.free_perch(sp, if scared { 26.0 } else { 14.0 }, 85.0, me) };
        // a calm animal that finds no better place stays where it is
        if to.is_none() && beast && !scared { self.birds[i].stay += 30.0; return; }
        let (to, out, perch) = match to {
            Some(p) => (self.seat(sp, p), false, p),
            None => { let a = (from - me).normalize_or_zero(); (from + vec3(a.x * 60.0, if runs(SPECIES[sp].id) { 0.0 } else { 16.0 }, a.z * 60.0), true, self.birds[i].perch) }
        };
        let b = &mut self.birds[i];
        let sp_ = if runs(SPECIES[sp].id) { if scared { match SPECIES[sp].id { "elephant" => 4.5, "hippo" => 2.0, "lion" | "mgiraffe" => 6.5, "cheetah" => 15.0, _ => 10.0 } } else { 1.3 } } else if SPECIES[sp].animal { 4.5 } else { 8.5 };
        b.state = State::Fly { from, to, dur: (from.distance(to) / sp_).max(0.8), out };
        b.perch = perch;
        b.t = 0.0;
        b.tilt = 0.0;
        b.alarm = 0.0;
        b.noticed = 0.0;
    }

    pub fn update(&mut self, dt: f32, inp: &Input) -> Vec<Ev> {
        let mut ev = vec![];
        self.t += dt;
        self.jeep_home();
        self.traffic(dt);
        // one hour of the program = 2 minutes
        self.hour = (self.hour + dt / 120.0).rem_euclid(24.0);
        if inp.enter {
            match self.usable() {
                Some(Use::Ride(i)) => { self.drive = Some(i); self.bike = false; self.view = View::Walk; self.yaw = self.cars[i].yaw; self.free_look = 0.0; ev.push(Ev::Ride); }
                Some(Use::Leave) => {
                    let land = if self.afloat() { self.ashore() } else { None };
                    let i = self.drive.take().unwrap();
                    self.pilot = None;
                    self.driver = false;
                    self.taxi = false;
                    let c = &mut self.cars[i];
                    c.speed = 0.0;
                    let d = Self::dir(c.yaw, 0.0);
                    let mut p = c.pos + vec3(d.z, 0.0, -d.x) * if c.kind == 1 { 1.75 } else { 1.0 };
                    if let Some(q) = land { p = q; }
                    self.place.push_out(&mut p, 0.32);
                    self.pos = vec3(p.x, self.floor(p.x, p.z), p.z);
                    self.speed = 0.0;
                    ev.push(Ev::Leave);
                }
                Some(Use::Trash(i)) => { self.trash.remove(i); ev.push(Ev::Trash); }
                Some(Use::Snare(i)) => { self.snares.remove(i); ev.push(Ev::Snare); }
                Some(Use::School) => ev.push(Ev::School),
                Some(Use::Road) => ev.push(Ev::Road),
                None => {}
            }
        }
        self.player(dt, inp, &mut ev);
        self.follow(dt);
        self.life(dt, &mut ev);
        if self.view == View::Bino {
            let (c, d, tall) = (self.eye(), self.look(), (self.fov() * 0.5).tan());
            let hit = (0..self.birds.len()).filter_map(|i| { let v = self.aim_point(i) - c; let z = v.dot(d); if z < 2.0 || z > self.reach() { return None; } let off = (v - d * z).length() / z / tall; if off < 0.30 && self.place.clear(c, c + v) { Some((i, off)) } else { None } }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
            match hit { Some(i) if self.stare.0 == i => self.stare.1 += dt, Some(i) => self.stare = (i, 0.0), None => self.stare = (999, 0.0) }
            if self.stare.1 > 0.7 { let i = self.stare.0; if self.birds[i].spotted <= 0.0 { ev.push(Ev::Spotted(self.birds[i].sp)); } self.birds[i].spotted = 150.0; }
        } else { self.stare = (999, 0.0); }
        if inp.shoot && self.view == View::Camera { let s = self.shoot(); ev.push(Ev::Shot(s)); }
        ev
    }

    fn player(&mut self, dt: f32, inp: &Input, ev: &mut Vec<Ev>) {
        let parked = self.parked();
        // beside Nam: the jeep goes on, and your hands are free
        let ride = self.guest();
        if ride && inp.view != View::Walk {
            self.free_look = 1.6;
            let (y, p) = (self.yaw, self.pitch);
            self.wheels(dt, inp, ev);
            self.yaw = y; self.pitch = p;
        }
        if self.drive.is_some() && (!(parked || ride) || inp.view == View::Walk) {
            self.view = View::Walk;
            self.yaw = (self.yaw + inp.turn.x).rem_euclid(std::f32::consts::TAU);
            self.pitch = (self.pitch + inp.turn.y).clamp(-0.8, 0.7);
            self.crouch = 0.0;
            self.flat = 0.0;
            self.sway = Vec2::ZERO;
            self.wheels(dt, inp, ev);
            return;
        }
        if inp.bike && self.view == View::Walk && !parked { self.bike = !self.bike; }
        if inp.view != self.view {
            // keep looking at the same thing when the camera goes from behind the person to the eye
            if self.view == View::Walk {
                let (c, d) = self.third();
                let near = self.birds.iter().map(|b| (b.pos - c, b.pos)).filter(|(v, _)| v.normalize().dot(d) > 0.992 && v.length() < 60.0).max_by(|a, b| a.0.normalize().dot(d).total_cmp(&b.0.normalize().dot(d)));
                let aim = near.map_or(c + d * 26.0, |n| n.1);
                self.bike = false;
                let v = (aim - self.eye()).normalize();
                self.yaw = Self::yaw_to(v);
                self.pitch = v.y.asin();
            }
            if self.view == View::Bino && inp.view == View::Camera {
                let want = 12.0 * WIDE / (self.fov() * 0.5).tan();
                let (a, b) = self.zoom_range();
                self.mm = want.clamp(a, b);
                self.ease = (self.mm / want).ln().max(0.0);
            } else { self.ease = 0.0; }
            self.view = inp.view;
        }
        self.ease *= (-dt * 2.6).exp();
        if self.ease < 0.004 { self.ease = 0.0; }
        if self.view == View::Bino { self.near = (self.near + inp.zoom * 0.14).clamp(0.0, 1.0); } else if inp.zoom != 0.0 { let (a, b) = self.zoom_range(); self.mm = (self.mm * (1.0 + 0.10 * inp.zoom)).clamp(a, b); }
        let (a, b) = self.zoom_range();
        self.mm = self.mm.clamp(a, b);
        self.yaw = (self.yaw + inp.turn.x).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + inp.turn.y).clamp(-1.1, 1.25);
        let rate = inp.turn.length() / dt.max(1e-4);
        self.turn_v += (inp.turn / dt.max(1e-4) - self.turn_v) * (dt * 9.0).min(1.0);
        self.turn_rate += (rate - self.turn_rate) * (dt * 9.0).min(1.0);
        let fl = if inp.flat && !self.bike && !parked { 1.0 } else { 0.0 };
        let cr = if (inp.crouch || inp.flat) && !self.bike && !parked { 1.0 } else { 0.0 };
        self.crouch += (cr - self.crouch) * (dt * 8.0).min(1.0);
        self.flat += (fl - self.flat) * (dt * 5.0).min(1.0);

        // breath and shaking hands
        let hold = self.view == View::Camera && inp.run;
        self.breath = (self.breath + if hold && !crate::plat::touch() { -dt / 4.0 } else { dt / 3.0 }).clamp(0.0, 1.0);
        let calm = if hold && self.breath > 0.02 { 0.12 } else { 1.0 } * (1.0 - 0.45 * self.crouch) * (1.0 - 0.5 * self.flat) * (1.0 + 2.5 * self.speed.min(2.0)) * if parked { 0.6 } else { 1.0 };
        let calm = if ride { 0.7 + self.speed * 0.25 } else { calm };
        let amp = if self.view == View::Walk { 0.0 } else { 0.0022 * calm };
        let t = self.t;
        self.sway = vec2((t * 1.3).sin() * 0.7 + (t * 2.9 + 1.0).sin() * 0.3, (t * 1.7 + 2.0).sin() * 0.6 + (t * 3.7).sin() * 0.25) * amp;

        // in the seat of a scooter or jeep: the engine rests while you look
        if ride { self.free_look = 1.6; return; }
        if parked {
            let i = self.drive.unwrap();
            self.cars[i].speed = 0.0;
            self.speed = 0.0;
            self.free_look = 1.6;
            return;
        }
        // walk
        let top = if self.fast && self.view == View::Walk { if inp.run { 70.0 } else { 28.0 } } else if self.bike { 7.5 } else if inp.flat { 0.55 } else if self.view != View::Walk { 0.7 } else if inp.crouch { 1.1 } else if inp.run { 6.0 } else { 2.3 };
        let want = inp.mv.length().min(1.0) * top;
        self.speed += (want - self.speed) * (dt * if self.bike { 2.2 } else { 9.0 }).min(1.0);
        if inp.mv.length() > 0.05 {
            let f = Self::dir(self.yaw, 0.0);
            let r = vec3(-f.z, 0.0, f.x);
            let d = f * inp.mv.y + r * inp.mv.x;
            let to = Self::yaw_to(d);
            let diff = wrap(to - self.body_yaw);
            self.body_yaw += diff * (dt * if self.bike { 3.0 } else { 10.0 }).min(1.0);
        }
        if self.view != View::Walk { self.body_yaw = self.yaw; }
        if self.speed > 0.05 {
            let d = if self.view == View::Walk { Self::dir(self.body_yaw, 0.0) } else { let f = Self::dir(self.yaw, 0.0); (f * inp.mv.y + vec3(-f.z, 0.0, f.x) * inp.mv.x).normalize_or_zero() };
            let old = self.pos;
            let mut p = old + d * self.speed * dt;
            let k = self.place.kind;
            // not into deep water, not up a wall
            let y0 = firm(k, old.x, old.z);
            let ahead = old + d * 0.6;
            let ya = firm(k, ahead.x, ahead.z);
            let blocked = ya < water(k) - 0.45 || (ya - y0) / 0.6 > 1.25 || (k > 2 && (ya - y0) / 0.6 < -1.5);
            if !self.fast { if blocked { p = old; } self.place.push_out(&mut p, 0.32); }
            p.x = p.x.clamp(-sx(k) + 6.0, sx(k) - 6.0);
            p.z = p.z.clamp(-sz(k) + 6.0, sz(k) - 6.0);
            let moved = vec2(p.x - old.x, p.z - old.z).length();
            self.stuck = if moved < self.speed * dt * 0.25 { self.stuck + dt } else { 0.0 };
            self.walk += moved * if self.bike { 1.0 } else { 2.6 };
            self.step_t += moved;
            if self.step_t > if self.speed > 3.0 { 1.5 } else { 0.85 } && !self.bike { self.step_t = 0.0; ev.push(Ev::Step); }
            self.pos.x = p.x;
            self.pos.z = p.z;
        }
        let y = self.floor(self.pos.x, self.pos.z);
        // the ground under the feet, and the jump on top of it
        let mut base = self.pos.y - self.hop;
        base += (y - base) * (dt * 14.0).min(1.0);
        base = base.clamp(y - 0.25, y + 0.25);
        if inp.jump && self.hop <= 0.0 && self.view == View::Walk && !self.bike { self.hop_v = 4.6; self.hop = 0.001; }
        if self.hop > 0.0 {
            self.hop_v -= 11.5 * dt;
            self.hop += self.hop_v * dt;
            if self.hop <= 0.0 { self.hop = 0.0; self.hop_v = 0.0; ev.push(Ev::Step); }
        }
        self.pos.y = base + self.hop;
    }
    pub fn floor(&self, x: f32, z: f32) -> f32 {
        let k = self.place.kind;
        if k == 0 { let h = crate::guide::hall(); if (x - h.x).abs() < 4.3 && (z - h.z).abs() < 6.8 { return h.y + 0.12; } }
        height(k, x, z).max(water(k) - 0.35).max(boards(k, x, z)) + if (k == 0 && road_d(x, z) < ROAD_W) || (k == 1 && ((x - 12.0).abs() < 4.0 || (x - 26.5).abs() < 2.5)) || (k > 2 && (x - crate::wild::tx(k, z)).abs() < crate::wild::TW) { 0.05 } else { 0.0 }
    }
    /// camera behind the person: place and direction
    pub fn third(&self) -> (Vec3, Vec3) { self.behind(self.cam_l, self.cam_y) }
    fn full(&self) -> f32 { match self.drive { Some(i) if self.cars[i].kind == 1 => 7.0, Some(i) if self.cars[i].kind == 3 => 9.0, Some(_) => 5.2, None => 4.0 } }
    fn behind(&self, l: f32, dy: f32) -> (Vec3, Vec3) {
        let d = Self::dir(self.yaw, self.pitch.clamp(-0.7, 1.0));
        let head = self.head();
        let r = vec3(-d.z, 0.0, d.x).normalize();
        let mut c = head + r * 0.55 * (l / 4.0) - d * l + Vec3::Y * (0.12 * l * (1.0 - self.pitch.clamp(0.0, 1.0)) - dy);
        c.y = c.y.max(height(self.place.kind, c.x, c.z) + 0.35);
        (c, d)
    }
    fn head(&self) -> Vec3 { self.pos + Vec3::Y * (1.55 - 0.8 * self.hop - 0.35 * self.crouch - 0.55 * self.flat + if self.bike { 0.25 } else { 0.0 }) }
    /// find a free place for the camera: first a little lower (under the leaves), then nearer
    fn follow(&mut self, dt: f32) {
        let head = self.head();
        let full = self.full();
        let mut best = (0.9, 0.0);
        let mut l = full;
        'a: while l > 0.9 {
            for dy in [0.0f32, 0.45, 0.9, 1.3] {
                let c = self.behind(l, dy).0;
                if c.y - height(self.place.kind, c.x, c.z) > 0.33 && !self.place.leaves(c, 0.45) && self.place.clear(c, head) { best = (l, dy); break 'a; }
            }
            l -= 0.35;
        }
        // quickly out of a tree, slowly back
        let k = |now: f32, to: f32, fast: bool| now + (to - now) * (dt * if fast { 16.0 } else { 2.8 }).min(1.0);
        self.cam_l = k(self.cam_l, best.0, best.0 < self.cam_l);
        self.cam_y = k(self.cam_y, best.1, best.1 > self.cam_y);
        // still in the leaves: jump
        if self.place.leaves(self.behind(self.cam_l, self.cam_y).0, 0.15) { self.cam_l = best.0; self.cam_y = best.1; }
    }

    /// how much a bird is afraid of what you do now
    pub fn noise(&self) -> f32 {
        if self.fast { return 0.4; }
        if self.hop > 0.0 { return 1.75; }
        let s = self.speed;
        if self.afloat() { return if s < 0.4 { 0.45 } else if self.cars[self.drive.unwrap()].kind == 2 { 0.60 } else { 0.80 }; }
        if let Some(i) = self.drive { if self.cars[i].kind == 0 { if s > 0.5 { 2.0 } else { 0.7 } } else if s > 8.0 { 1.15 } else if s > 0.5 { 0.85 } else { 0.6 } } else if self.bike && s > 0.3 { 1.3 } else if s > 3.0 { 1.75 } else if s > 1.4 { 1.0 } else if self.flat > 0.6 { if s > 0.2 { 0.42 } else { 0.34 } } else if s > 0.2 { if self.crouch > 0.5 { 0.62 } else { 0.8 } } else if self.crouch > 0.5 { 0.5 } else { 0.72 }
    }

    fn life(&mut self, dt: f32, ev: &mut Vec<Ev>) {
        self.call_gap -= dt;
        self.spawn_t -= dt;
        if self.spawn_t < 0.0 { self.spawn_t = 2.0; if self.birds.len() < self.crowd() { self.spawn(false); } }
        let noise = self.noise();
        let me = self.pos + Vec3::Y;
        let mut fly = vec![];
        let mut gone = vec![];
        // its hour is over: it goes to sleep
        let mut home = vec![];
        let mut down = vec![];
        for i in 0..self.birds.len() {
            let sp = self.birds[i].sp;
            let s = &SPECIES[sp];
            let ch = self.chance(sp);
            let (r1, r2, r3) = (self.rng.f(), self.rng.f(), self.rng.f());
            let b = &mut self.birds[i];
            b.t += dt;
            let d = b.pos.distance(me);
            match b.state {
                State::Sit => {
                    b.head_t -= dt;
                    if b.head_t < 0.0 {
                        b.head_t = 0.5 + 2.2 * r1;
                        b.head_to = (r2 - 0.5) * 1.9;
                    }
                    // quick head, still body
                    let away = s.away * noise;
                    let see = smooth01((away * 1.45 - d) / (away * 0.45));
                    b.alarm += (see - b.alarm) * (dt * 3.0).min(1.0);
                    if b.alarm > 0.55 { b.head_to = wrap(Self::yaw_to(me - b.pos) - b.yaw).clamp(-1.4, 1.4); }
                    b.head += (b.head_to - b.head) * (dt * 14.0).min(1.0);
                    b.bob = match s.id { "gwag" | "sandp" => (self.t * 7.0 + b.seed).sin().max(0.0) * 0.16, _ => 0.0 };
                    if d > 360.0 && b.t > 20.0 { gone.push(i); }
                    else if ch <= 0.0 { if d > 30.0 { gone.push(i); } else { home.push(i); } }
                    else if d < away && b.t > 0.7 { fly.push((i, true)); }
                    else if b.t > b.stay && d > away * 1.6 { fly.push((i, false)); }
                    // hunters of flying insects start again and again from the same branch
                    else if matches!(s.id, "btbe" | "drongo" | "hbf" | "shrike" | "iroller" | "lroller") && b.t > 6.0 && b.alarm < 0.4 && (r1 * 1000.0) < dt * if s.id == "btbe" { 110.0 } else { 45.0 } { b.state = State::Sally { a: 0.0 }; }

                }
                State::Fly { from, to, dur, out } => {
                    let k = (b.t / dur).clamp(0.0, 1.0);
                    let e = k * k * (3.0 - 2.0 * k) * 0.35 + k * 0.65;
                    let arc = if s.animal { 0.6 } else { (from.distance(to) * 0.10).clamp(0.4, 5.0) };
                    let old = b.pos;
                    b.pos = from.lerp(to, e) + Vec3::Y * arc * (e * std::f32::consts::PI).sin();
                    if runs(s.id) { let k = self.place.kind; b.pos.y = height(k, b.pos.x, b.pos.z).max(water(k)); }
                    let v = b.pos - old;
                    if v.length() > 1e-5 { let y = Self::yaw_to(v); b.yaw += wrap(y - b.yaw) * (dt * 8.0).min(1.0); }
                    b.head *= 1.0 - (dt * 6.0).min(1.0);
                    if k >= 1.0 {
                        if out { gone.push(i); } else {
                            let open = self.place.perches[b.perch].open;
                            b.pos = to;
                            b.state = State::Sit;
                            b.t = 0.0;
                            down.push(i);
                            b.stay = 35.0 + 55.0 * r3;
                            b.yaw = Self::yaw_to(open) + if r1 < 0.5 { -1.0 } else { 1.0 } * (0.6 + 0.7 * r2);
                        }
                    }
                }
                State::Sally { a } => {
                    let q = &self.place.perches[b.perch];
                    let a = a + dt / 3.4;
                    let side = vec3(-q.open.z, 0.0, q.open.x);
                    let k = (a.min(1.0) * std::f32::consts::TAU).cos();
                    let old = b.pos;
                    b.pos = q.pos + q.open * (1.0 - k) * 3.6 + side * (a.min(1.0) * std::f32::consts::TAU).sin() * 3.4 + Vec3::Y * (1.0 - k) * 1.2;
                    let v = b.pos - old;
                    if v.length() > 1e-5 { let y = Self::yaw_to(v); b.yaw += wrap(y - b.yaw) * (dt * 12.0).min(1.0); }
                    if a >= 1.0 { b.pos = q.pos; b.state = State::Sit; b.yaw = Self::yaw_to(q.open) + 0.8; } else { b.state = State::Sally { a }; }
                }
                State::Soar { a } => {
                    let c = self.place.perches[b.perch].pos;
                    let a = a + dt * 0.20;
                    b.state = State::Soar { a };
                    b.pos = c + vec3(a.cos() * 34.0, (a * 0.37).sin() * 5.0, a.sin() * 34.0);
                    b.yaw = Self::yaw_to(vec3(-a.sin(), 0.0, a.cos()));
                    if ch <= 0.0 || c.distance(me) > 420.0 { gone.push(i); }
                }
            }
            let b = &mut self.birds[i];
            b.call_t -= dt;
            if b.call_t < 0.0 {
                b.call_t = 9.0 + 16.0 * r2;
                if !s.call.is_empty() && self.call_gap < 0.0 && d < 75.0 && matches!(b.state, State::Sit | State::Soar { .. }) { self.call_gap = 3.0; ev.push(Ev::Call { sp, pos: b.pos }); }
            }
        }
        for i in down { self.settle(i); }
        for i in home { self.send(i, true); if let State::Fly { from, dur, .. } = self.birds[i].state { let a = (from - self.pos).normalize_or_zero(); self.birds[i].state = State::Fly { from, to: from + vec3(a.x * 60.0, 16.0, a.z * 60.0), dur: dur.max(6.0), out: true }; } }
        for (i, sc) in fly { if sc { ev.push(Ev::Flew(self.birds[i].sp)); } self.send(i, sc); }
        gone.sort_unstable();
        for i in gone.into_iter().rev() { self.birds.remove(i); }
        // does the player notice a bird in front?
        let (c, d) = if self.view == View::Walk { self.third() } else { (self.eye(), self.look()) };
        for i in 0..self.birds.len() {
            let p = self.birds[i].pos + Vec3::Y * if crate::beasts::is(SPECIES[self.birds[i].sp].id) { crate::beasts::middle(SPECIES[self.birds[i].sp].id) } else { SPECIES[self.birds[i].sp].cm * 0.004 };
            let v = p - c;
            let l = v.length();
            self.birds[i].spotted = (self.birds[i].spotted - dt).max(0.0);
            let see = l < if crate::beasts::is(SPECIES[self.birds[i].sp].id) { 70.0 } else { 34.0 } && v.normalize().dot(d) > 0.80 && matches!(self.birds[i].state, State::Sit) && self.place.clear(c, p);
            let b = &mut self.birds[i];
            b.noticed = (b.noticed + if see { dt } else { -dt * 1.5 }).clamp(0.0, 1.6);
        }
    }

    /// light of the scene: about 14.5 at noon in the open, less in the morning and in the forest
    pub fn ev(&self) -> f32 {
        let h = self.hour;
        let sun = ((h - 5.4) / 13.0).clamp(0.0, 1.0);
        let day = (sun * std::f32::consts::PI).sin();
        // at night the red lamp gives a little light
        let e = if day <= 0.0 { 8.0 } else { 8.0 + 6.5 * day.powf(0.42) };
        e - match self.here() { crate::hab::Hab::Forest | crate::hab::Hab::Stream => 2.0, crate::hab::Hab::Edge | crate::hab::Hab::Park => 0.7, _ => 0.0 }
    }
    /// what the camera shows: time, hole, ISO. In auto mode it chooses by itself.
    pub fn values(&self) -> (f32, f32, f32) {
        if self.dial.manual { return (SHUTTER[self.dial.sh], self.stop(), ISO[self.dial.iso]); }
        let (sh, f) = (500.0f32, LENSES[self.lens].f);
        let want = (f * f * sh).log2() - self.ev();
        (sh, f, ISO.iter().copied().min_by(|a, b| ((a / 100.0).log2() - want).abs().total_cmp(&((b / 100.0).log2() - want).abs())).unwrap())
    }
    pub fn stop(&self) -> f32 { STOPS[self.dial.ap].max(LENSES[self.lens].f) }
    /// too bright (+) or too dark (-), in steps
    pub fn over(&self) -> f32 {
        if !self.dial.manual { return 0.0; }
        let set = (self.stop().powi(2) * SHUTTER[self.dial.sh]).log2() - (ISO[self.dial.iso] / 100.0).log2();
        self.ev() - set
    }
    fn velocity(&self, i: usize) -> Vec3 {
        let b = &self.birds[i];
        match b.state {
            State::Fly { from, to, dur, .. } => (to - from) / dur,
            State::Soar { a } => vec3(-a.sin(), 0.0, a.cos()) * 6.8,
            State::Sally { a } => { let q = &self.place.perches[b.perch]; let side = vec3(-q.open.z, 0.0, q.open.x); let w = a * std::f32::consts::TAU; (q.open * w.sin() * 3.6 + side * w.cos() * 3.4) * std::f32::consts::TAU / 3.4 }
            _ => Vec3::ZERO,
        }
    }

    /// middle of the bird for aiming
    pub fn aim_point(&self, i: usize) -> Vec3 {
        let b = &self.birds[i];
        let s = &SPECIES[b.sp];
        b.pos + Vec3::Y * if matches!(b.state, State::Sit) || crate::beasts::is(s.id) { match s.id { q if crate::beasts::is(q) => crate::beasts::middle(q), "douc" | "rhesus" => 0.30, "squirrel" | "loris" => 0.08, "dragon" => 0.04, "pond" => 0.18, "malkoha" => 0.12, _ if self.place.kind > 2 => crate::species::middle(s.id), _ => s.cm * 0.0036 } } else { 0.0 }
    }

    /// how long the binoculars rest on one bird, 0..1
    pub fn staring(&self) -> f32 { (self.stare.1 / 0.7).min(1.0) }
    pub fn shoot(&mut self) -> Shot {
        let (c, d, fov) = (self.eye(), self.look(), self.fov());
        let tall = (fov * 0.5).tan();
        let mut best: Option<(usize, f32, f32, f32)> = None;
        let mut covered = false;
        for i in 0..self.birds.len() {
            let p = self.aim_point(i);
            let v = p - c;
            let z = v.dot(d);
            if z < 0.5 || z > 160.0 { continue; }
            let off = (v - d * z).length() / z / tall;
            if off > 1.05 { continue; }
            let len = SPECIES[self.birds[i].sp].cm / 100.0;
            let size = len / (2.0 * z * tall);
            if size < 0.012 / WIDE { continue; }
            // five points on the body: how many are free?
            let side = d.cross(Vec3::Y).normalize();
            let r = len * 0.20;
            let pts = [Vec3::ZERO, side * r, -side * r, Vec3::Y * r, -Vec3::Y * r * 0.5];
            let free = pts.iter().filter(|o| self.place.clear(c, p + **o)).count() as f32 / 5.0;
            if free < 0.2 { covered = true; continue; }
            let score = size * (1.2 - off * 0.5);
            if best.map_or(true, |b| score > b.1) { best = Some((i, score, size, free)); }
        }
        match best {
            Some((i, _, size, open)) => {
                let b = &self.birds[i];
                let fly = !matches!(b.state, State::Sit);
                let sh = if self.dial.manual { SHUTTER[self.dial.sh] } else { 500.0 };
                // a flying bird needs a very short time, a sitting one is patient
                let want: f32 = match b.state { State::Sit => 200.0, _ => 1600.0 };
                let moving = 0.24 * (want / sh).log2().max(0.0);
                // turning with the bird is good, only the difference blurs the picture
                let v = self.velocity(i);
                let to = b.pos - c;
                let l = to.length().max(0.5);
                let f = to / l;
                let left = vec3(f.z, 0.0, -f.x).normalize_or_zero();
                let ang = vec2(v.dot(left), v.dot(Vec3::Y)) / l;
                let slip = if fly { (self.turn_v - ang).length() * 0.16 } else { self.turn_rate };
                let short = (500.0 / sh).powf(0.6).clamp(0.35, 3.0);
                let shake = (slip / fov * 0.55 * WIDE + self.sway.length() / fov * 1.4 * WIDE) * short + self.speed * if self.guest() { 0.015 } else { 0.35 } + moving;
                let sharp = (1.0 - shake).clamp(0.0, 1.0);
                let over = self.over();
                let ok = [size >= BIG * if fly { 0.6 } else { 1.0 }, sharp >= 0.62, open >= 0.75, over.abs() <= 1.05];
                Shot { bird: Some(i), sp: b.sp, size, sharp, open, ok, stars: 3u8.saturating_sub(ok.iter().filter(|x| !**x).count() as u8).max(1), dist: b.pos.distance(c), fly, over, manual: self.dial.manual }
            }
            None => Shot { bird: None, sp: 0, size: 0.0, sharp: 0.0, open: if covered { -1.0 } else { 0.0 }, ok: [false; 4], stars: 0, dist: 0.0, fly: false, over: 0.0, manual: false },
        }
    }
    /// habitat under the feet of the player
    pub fn here(&self) -> crate::hab::Hab { hab(self.place.kind, self.pos.x, self.pos.z) }
    pub fn is_night(&self) -> bool { self.hour > 18.5 || self.hour < 5.2 }
}

/// does the sea go up and down here?
pub fn has_sea(kind: usize) -> bool { matches!(kind, 0 | 1 | 6) }
/// the hour of the first low tide of the day. It is another one in every month
pub fn low_at(month: usize) -> f32 { 6.4 + (month * 5 % 7) as f32 * 0.6 }
/// -1 low tide, 1 high tide: two of each in a day
pub fn tide(month: usize, hour: f32) -> f32 { -((hour - low_at(month)) / 12.0 * std::f32::consts::TAU).cos() }
/// birds that look for food on the wet sand and mud: only when the water is away
pub fn tidal(sp: usize) -> bool { matches!(SPECIES[sp].id, "sandp" | "pond") }
pub fn chance(kind: usize, month: usize, hour: f32, sp: usize) -> f32 {
    let s = &SPECIES[sp];
    let m = s.month[kind][month];
    if m <= 0.0 { return 0.0; }
    let best = s.hours.iter().any(|h| hour >= h[0] && hour <= h[1]);
    let day = hour > 5.3 && hour < 18.2;
    // the data gives the best hours; outside of them a bird is there, but seldom
    m * if best { 1.0 } else if !s.animal && day { 0.22 } else { 0.0 }
}
/// birds that cannot fly
pub fn runs(id: &str) -> bool { matches!(id, "cassowary" | "ostrich" | "secretary") || crate::beasts::is(id) }
fn c_lean(turn: f32, speed: f32) -> f32 { (turn * speed * 0.045).clamp(-0.5, 0.5) }
pub fn wrap(a: f32) -> f32 { let p = std::f32::consts::PI; (a + p).rem_euclid(2.0 * p) - p }
fn smooth01(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
