//! The shape of the three places: ground, ways, and which habitat every spot belongs to. Kept as grids of 1 m, made once.
use crate::hab::Hab;
use crate::wild;
use crate::mesh::*;
use crate::place::{path_x, path_y, sx, sz, PATH_W, ROAD_W};
use macroquad::math::*;
use std::sync::OnceLock;

pub const EDGE: f32 = 2.2;
/// distance of the stream in Bach Ma from the path
pub const STREAM: f32 = PATH_W + 1.6 + 24.0;
/// middle of the open rocks above the path of Bach Ma
pub fn lookout() -> Vec2 { vec2(path_x(215.0) - 60.0, 215.0) }

pub struct Way { pub w: f32, pub p: Vec<Vec3>, /// 0 earth, 1 sand (not drawn), 2 boards
    pub look: u8 }

// ---------- the real map of Son Tra ----------
/// 1 m here = 10 m outside. Heights, coast, roads, streams and names; made by tools/sontra_map.py
pub struct Real { h: Vec<f32>, sd: Vec<f32>, pub roads: Vec<(&'static str, Vec<Vec2>)>, trails: Vec<(&'static str, Vec<Vec2>)>, pub streams: Vec<Vec<Vec2>>, pub names: Vec<([&'static str; 2], Vec2)>, sands: Vec<Vec<Vec2>> }
const RX: usize = 289;
const RZ: usize = 145;
static BIN: &[u8] = include_bytes!("../assets/map/sontra.bin");
static TXT: &str = include_str!("../assets/map/sontra.txt");
pub fn real() -> &'static Real {
    static R: OnceLock<Real> = OnceLock::new();
    R.get_or_init(|| {
        let n = RX * RZ;
        let mut r = Real { h: (0..n).map(|i| i16::from_le_bytes([BIN[i * 2], BIN[i * 2 + 1]]) as f32 * 0.01).collect(), sd: (0..n).map(|i| BIN[n * 2 + i] as i8 as f32 * 0.5).collect(), roads: vec![], trails: vec![], streams: vec![], names: vec![], sands: vec![] };
        let pts = |t: &str| t.split(' ').filter_map(|q| { let (a, b) = q.split_once(',')?; Some(vec2(a.parse().ok()?, b.parse().ok()?)) }).collect::<Vec<Vec2>>();
        for l in TXT.lines() {
            let c: Vec<&'static str> = l.split('|').collect();
            match c[0] { "R" => r.roads.push((c[1], pts(c[2]))), "T" => r.trails.push((c[1], pts(c[2]))), "S" => r.streams.push(pts(c[2])), "B" => r.sands.push(pts(c[2])), "P" => r.names.push(([c[1], c[2]], pts(c[3])[0])), _ => {} }
        }
        r
    })
}
/// soft value of a 5 m grid
fn soft(g: &[f32], x: f32, z: f32) -> f32 {
    let (x, z) = (((x + 720.0) / 5.0).clamp(0.0, RX as f32 - 1.0), ((z + 360.0) / 5.0).clamp(0.0, RZ as f32 - 1.0));
    let (i, k) = (x.round(), z.round());
    let w = |t: f32| [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
    let (u, v) = (w(x - i), w(z - k));
    let mut s = 0.0;
    for b in 0..3 { for a in 0..3 { s += u[a] * v[b] * g[(k as i32 + b as i32 - 1).clamp(0, RZ as i32 - 1) as usize * RX + (i as i32 + a as i32 - 1).clamp(0, RX as i32 - 1) as usize]; } }
    s
}
fn to_line(l: &[Vec2], p: Vec2) -> f32 { l.windows(2).map(|s| { let e = s[1] - s[0]; let t = ((p - s[0]).dot(e) / e.length_squared().max(1e-4)).clamp(0.0, 1.0); p.distance_squared(s[0] + e * t) }).fold(9e9, f32::min).sqrt() }
/// 1 on the sandy beaches, 0 where rocks meet the sea
pub fn sandy(x: f32, z: f32) -> f32 { let d = real().sands.iter().map(|l| to_line(l, vec2(x, z))).fold(99.0, f32::min); 1.0 - smooth((d - 17.0) / 10.0) }
fn mouth(x: f32, z: f32) -> f32 { let d = real().streams.iter().map(|l| l[0].distance(vec2(x, z))).fold(99.0, f32::min); 1.0 - smooth((d - 7.0) / 7.0) }
/// the houses of the town at the foot of the mountain
pub fn town(x: f32, z: f32) -> bool { x < -72.0 && z > 128.0 && soft(&real().h, x, z) < 1.7 }
/// metres from the coast: + on land, - in the sea
pub fn coast(x: f32, z: f32) -> f32 { at(land(0), &land(0).sd, x, z) }
/// level direction to the sea
pub fn seaward(x: f32, z: f32) -> Vec3 { let c = |x: f32, z: f32| coast(x, z); vec3(c(x - 3.0, z) - c(x + 3.0, z), 0.0, c(x, z - 3.0) - c(x, z + 3.0)).normalize_or(Vec3::X) }
/// metres from the middle of the nearest road (at most 40)
pub fn road_d(x: f32, z: f32) -> f32 { at(land(0), &land(0).road, x, z) }
pub fn stream_d(x: f32, z: f32) -> f32 { at(land(0), &land(0).brook, x, z) }
/// the roads of Son Tra: a point every 2.5 m; the first one is the coast road
pub fn roads() -> &'static [Vec<Vec3>] { &land(0).roads }
pub fn streams() -> &'static [Vec<Vec3>] { &land(0).streams }
/// a road by its name
pub fn road(n: &str) -> &'static [Vec3] { &roads()[real().roads.iter().position(|r| r.0 == n).unwrap()] }
pub fn trail(n: &str) -> &'static Way { &ways(0)[real().trails.iter().position(|r| r.0.trim_end_matches('*') == n).unwrap()] }
/// point of a road nearest to a spot, and the direction there
pub fn on_road(x: f32, z: f32) -> (Vec3, Vec3) {
    let p = vec2(x, z);
    let (r, i) = roads().iter().enumerate().flat_map(|(r, l)| (0..l.len()).map(move |i| (r, i))).min_by(|a, b| { let d = |c: &(usize, usize)| { let q = roads()[c.0][c.1]; vec2(q.x, q.z).distance_squared(p) }; d(a).total_cmp(&d(b)) }).unwrap();
    let l = &roads()[r];
    (l[i], (l[(i + 1).min(l.len() - 1)] - l[i.saturating_sub(1)]).normalize())
}

/// where the school stands: beside the road from the beach to the Bamboo Garden
pub const SCHOOL: f32 = 224.0;
fn garden_x(z: f32) -> f32 { let l = &real().roads.iter().find(|r| r.0 == "garden").unwrap().1; l[l.len() / 2..].windows(2).find(|s| s[0].y <= z && s[1].y >= z).map_or(-60.0, |s| s[0].x + (s[1].x - s[0].x) * ((z - s[0].y) / (s[1].y - s[0].y).max(0.01))) }
pub fn school_at() -> Vec3 { static S: OnceLock<Vec3> = OnceLock::new(); *S.get_or_init(|| { let x = garden_x(SCHOOL) - 21.0; vec3(x, height(0, x, SCHOOL), SCHOOL) }) }
/// 1 on the flat school yard
pub fn yard(x: f32, z: f32) -> f32 { if (z - SCHOOL).abs() > 23.0 || x > -40.0 || x < -140.0 { return 0.0; } smooth((21.0 - (z - SCHOOL).abs()) / 4.0) * smooth((x - garden_x(SCHOOL) + 32.0) / 4.0) * smooth((garden_x(z) - x - ROAD_W + 1.0) / 1.0) }
/// where the road leaves the place
pub fn exits(kind: usize) -> Vec<Vec3> { match kind { 0 => vec![*road("town").last().unwrap()], 1 => vec![vec3(12.0, 2.8, 436.0), vec3(12.0, 2.8, -436.0)], 3.. => [436.0f32, -436.0].iter().map(|z| vec3(wild::tx(kind, *z), wild::ty(kind, *z), *z)).collect(), _ => vec![vec3(path_x(436.0), path_y(436.0), 436.0), vec3(path_x(-436.0), path_y(-436.0), -436.0)] } }

struct Land { n: usize, nk: usize, sx: f32, sz: f32, h: Vec<f32>, way: Vec<f32>, ways: Vec<Way>, /// only Son Tra
    sd: Vec<f32>, road: Vec<f32>, brook: Vec<f32>, roads: Vec<Vec<Vec3>>, streams: Vec<Vec<Vec3>> }
static LAND: [OnceLock<Land>; crate::place::NP] = [const { OnceLock::new() }; crate::place::NP];

fn land(kind: usize) -> &'static Land { LAND[kind].get_or_init(|| bake(kind)) }
fn at(l: &Land, g: &[f32], x: f32, z: f32) -> f32 {
    let n = l.n;
    let (x, z) = ((x + l.sx).clamp(0.0, n as f32 - 1.001), (z + l.sz).clamp(0.0, l.nk as f32 - 1.001));
    let (i, k) = (x as usize, z as usize);
    let (u, v) = (x - i as f32, z - k as f32);
    let q = |i: usize, k: usize| g[k * n + i];
    (q(i, k) * (1.0 - u) + q(i + 1, k) * u) * (1.0 - v) + (q(i, k + 1) * (1.0 - u) + q(i + 1, k + 1) * u) * v
}
pub fn height(kind: usize, x: f32, z: f32) -> f32 { let l = land(kind); at(l, &l.h, x, z) }
/// distance to the edge of the nearest side trail (at most 40)
pub fn way_d(kind: usize, x: f32, z: f32) -> f32 { let l = land(kind); at(l, &l.way, x, z) }
pub fn ways(kind: usize) -> &'static [Way] { &land(kind).ways }

pub fn shore(z: f32) -> f32 { 64.0 + 5.0 * (z * 0.028).sin() }
/// 1 in the wetland beside the river of Da Nang
pub fn wet(x: f32, z: f32) -> f32 { smooth((x + 65.0) / 6.0) * smooth((-20.0 - x) / 6.0) * smooth((z - 151.0) / 8.0) * smooth((251.0 - z) / 8.0) }

fn sd0(x: f32, z: f32, b: f32) -> f32 { soft(&real().sd, x, z) + 10.0 * b }
fn base(kind: usize, x: f32, z: f32) -> f32 {
    match kind {
        3.. => wild::base(kind, x, z),
        0 => {
            let b = sandy(x, z);
            let sd = sd0(x, z, b);
            let t = town(x, z);
            // small bumps on top of the real height
            let n = (noise(x * 0.045 + 9.0, z * 0.045) - 0.5) * 4.0 + (noise(x * 0.16, z * 0.16 + 4.0) - 0.5) * 1.2;
            let up = (soft(&real().h, x, z) + if t { 0.0 } else { n * smooth((sd - 14.0) / 24.0) }).max(2.0);
            let rock = if sd > 0.0 { sd * 0.45 } else { (sd * 0.30).max(-2.4) };
            let sand = if sd > 0.0 { sd * 0.10 + 0.12 * noise(x * 0.3, z * 0.3) * smooth(sd / 6.0) } else { (sd * 0.09).max(-2.2) };
            let y = rock + (sand - rock) * b;
            let y = if sd > 0.0 { y + (up - y) * smooth((sd - 2.0 - 12.0 * b) / (8.0 + 4.0 * b)) } else { y };
            // flat mud where a stream meets the sea
            let m = mouth(x, z);
            if m > 0.0 { y + (0.10 + sd.clamp(-8.0, 12.0) * 0.022 + 0.5 * (noise(x * 0.22, z * 0.22) - 0.5) - y) * m } else { y }
        }
        1 => {
            let sx = shore(z);
            let rocks = 1.0 - smooth(((z - 82.0).abs() - 4.0) / 3.0);
            if x > sx - 30.0 {
                let d = sx - x;
                let y = if d > 0.0 { 2.7 * smooth(d / 30.0) + 0.1 * noise(x * 0.3, z * 0.3) } else { d * 0.09 };
                let groyne = rocks * (1.0 - smooth((x - 96.0) / 6.0)) * smooth((x - 42.0) / 10.0);
                y.max(-2.0) + ((1.3 - y.max(-2.0)).max(0.0)) * groyne
            } else if x > -76.0 {
                let y = 2.7 + 0.25 * smooth((x + 60.0) / 10.0) * (noise(x * 0.08, z * 0.08) - 0.5) * smooth((4.0 - x) / 4.0);
                let w = wet(x, z);
                y + (0.14 + (noise(x * 0.085 + 3.0, z * 0.085) - 0.5) * 1.5 - y) * w
            } else {
                let d = -76.0 - x;
                let mud = (1.0 - smooth(((z + 20.0).abs() - 22.0) / 10.0)).max(1.0 - smooth(((z + 190.0).abs() - 30.0) / 10.0));
                let y = 2.7 - 2.75 * smooth(d / 7.0) - (d - 7.0).max(0.0) * 0.10;
                y.max(-1.6) + mud * smooth((d - 5.0) / 3.0) * (1.0 - smooth((d - 16.0) / 6.0)) * (0.28 - y.max(-1.6)).max(0.0)
            }
        }
        _ => {
            let dx = x - path_x(z);
            let py = path_y(z);
            let n = noise(x * 0.05 + 3.0, z * 0.05) * 6.0 + noise(x * 0.17, z * 0.17 + 7.0) * 1.2;
            let flat = PATH_W + 1.6;
            if dx.abs() <= flat { return py; }
            // the clearing at the south end is flat
            let cl = (1.0 - smooth((z + 206.0) / 16.0)) * smooth((z + 332.0) / 16.0);
            let y = if dx < 0.0 {
                let d = -dx - flat;
                let d2 = (d - 16.0 * cl).max(0.0);
                py + smooth(d2 / 3.0) * 0.8 + d2 * 0.34 + (n - 3.2) * smooth(d2 / 9.0) + 0.3 * cl * (n - 3.2) * smooth(d / 8.0) * 0.3
            } else {
                // down to a stream, then up again
                let d = dx - flat;
                let v = if d < 22.0 { -6.5 * smooth(d / 20.0) } else { -6.5 + (d - 26.0).max(0.0) * 0.42 };
                py + v + (n - 3.2) * smooth(d / 8.0) * smooth((d - 26.0).abs() / 8.0) * 0.8 - 0.6 * (1.0 - smooth((d - 24.0).abs() / 3.0))
            };
            // open rocks
            let c = lookout();
            let k = 1.0 - smooth((vec2(x, z).distance(c) - 9.0) / 9.0);
            let top = path_y(c.y) + 21.0;
            y + (top + 0.8 * noise(x * 0.4, z * 0.4) - y) * k
        }
    }
}

fn plan(kind: usize) -> Vec<(f32, u8, Vec<Vec2>)> {
    match kind {
        3.. => wild::plan(kind),
        0 => real().trails.iter().map(|(n, p)| (0.9, n.ends_with('*') as u8, p.clone())).collect(),
        1 => {
            let r = |v: &[(f32, f32)]| v.iter().map(|(x, z)| vec2(*x, *z)).collect::<Vec<_>>();
            vec![
                (0.9, 0, r(&[(-68.5, 146.0), (-56.0, 145.0), (-38.0, 144.5), (-20.0, 147.0), (-14.0, 160.0), (-13.5, 200.0), (-14.0, 244.0), (-22.0, 257.0), (-45.0, 258.0), (-68.5, 256.0)])),
                (0.8, 2, r(&[(-68.5, 192.0), (-56.0, 190.0), (-42.0, 199.0), (-28.0, 206.0), (-13.5, 200.0)])),
                (0.9, 0, r(&[(-69.0, 0.0), (-50.0, 2.0), (-32.0, 0.0), (-14.0, 2.0), (8.0, 0.0)])),
                (0.9, 0, r(&[(-69.0, -150.0), (-50.0, -152.0), (-30.0, -150.0), (-12.0, -151.0), (8.0, -150.0)])),
                (0.8, 0, r(&[(-73.5, -272.0), (-78.0, -262.0), (-80.0, -240.0), (-80.0, -160.0), (-79.5, -80.0), (-80.0, -20.0), (-79.5, 40.0), (-80.0, 96.0), (-78.0, 112.0), (-73.5, 122.0)])),
                (0.9, 0, r(&[(-14.0, 147.0), (-4.0, 146.0), (8.0, 146.0)])),
                (0.9, 1, r(&[(29.0, -40.0), (38.0, -36.0), (50.0, -26.0), (52.0, 10.0), (50.0, 50.0), (44.0, 72.0)])),
                (0.9, 1, r(&[(29.0, -230.0), (40.0, -226.0), (52.0, -205.0), (51.0, -150.0), (52.0, -90.0), (50.0, -26.0)])),
                (0.9, 1, r(&[(44.0, 92.0), (52.0, 120.0), (54.0, 170.0), (52.0, 220.0), (40.0, 240.0), (29.0, 244.0)])),
            ]
        }
        _ => {
            let r = |v: &[(f32, f32)]| v.iter().map(|(d, z)| vec2(path_x(*z) + d, *z)).collect::<Vec<_>>();
            vec![
                (0.8, 0, r(&[(1.8, -176.0), (9.0, -166.0), (17.0, -150.0), (21.0, -130.0), (21.2, -90.0), (21.0, -45.0), (21.2, 0.0), (21.0, 45.0), (21.0, 84.0), (16.0, 98.0), (8.0, 106.0), (1.8, 109.0)])),
                (0.7, 0, r(&[(21.0, -45.0), (13.0, -36.0), (6.0, -26.0), (1.8, -20.0)])),
                (0.8, 0, r(&[(-1.8, 134.0), (-14.0, 142.0), (-30.0, 154.0), (-46.0, 170.0), (-57.0, 190.0), (-60.0, 208.0)])),
                (0.8, 0, r(&[(-60.0, 208.0), (-56.0, 226.0), (-42.0, 242.0), (-24.0, 252.0), (-1.8, 258.0)])),
                (0.8, 0, r(&[(-1.8, -120.0), (-16.0, -108.0), (-36.0, -84.0), (-52.0, -50.0), (-56.0, -10.0), (-50.0, 30.0), (-34.0, 60.0), (-14.0, 80.0), (-1.8, 88.0)])),
            ]
        }
    }
}

/// soft line through the points, a point every 2.5 m
fn line(c: &[Vec2]) -> Vec<Vec2> {
    let n = c.len();
    let g = |i: i32| c[i.clamp(0, n as i32 - 1) as usize];
    let mut raw = vec![];
    for i in 0..n as i32 - 1 {
        let (a, b, d, e) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        for k in 0..24 {
            let t = k as f32 / 24.0;
            raw.push(0.5 * ((2.0 * b) + (d - a) * t + (2.0 * a - 5.0 * b + 4.0 * d - e) * t * t + (3.0 * b - a - 3.0 * d + e) * t * t * t));
        }
    }
    raw.push(c[n - 1]);
    let mut o = vec![raw[0]];
    for p in &raw { if p.distance(*o.last().unwrap()) >= 2.5 { o.push(*p); } }
    if o.last().unwrap().distance(raw[raw.len() - 1]) > 0.8 { o.push(raw[raw.len() - 1]); }
    o
}

/// distance grid of a line; with `y` the ground is pressed to the height of the line
struct Press<'a> { n: usize, nk: usize, sx: f32, sz: f32, old: &'a [f32], best: Vec<f32> }
impl Press<'_> {
    fn go(&mut self, p: &[Vec3], w: f32, reach: f32, soft: f32, dist: &mut [f32], h: Option<&mut [f32]>, guard: &dyn Fn(f32, f32) -> f32) {
        let mut h = h;
        for s in p.windows(2) {
            let (a, b) = (s[0], s[1]);
            let r = w + reach;
            let rng = |lo: f32, hi: f32, h: f32, n: usize| ((lo - r + h).max(0.0) as usize, ((hi + r + h).max(0.0) as usize).min(n - 1));
            let ((x0, x1), (z0, z1)) = (rng(a.x.min(b.x), a.x.max(b.x), self.sx, self.n), rng(a.z.min(b.z), a.z.max(b.z), self.sz, self.nk));
            let (e, l2) = (vec2(b.x - a.x, b.z - a.z), vec2(b.x - a.x, b.z - a.z).length_squared().max(1e-4));
            for k in z0..=z1 { for i in x0..=x1 {
                let p = vec2(i as f32 - self.sx, k as f32 - self.sz);
                let t = ((p - vec2(a.x, a.z)).dot(e) / l2).clamp(0.0, 1.0);
                let d = p.distance(vec2(a.x, a.z) + e * t) - w;
                let c = k * self.n + i;
                if d < dist[c] { dist[c] = d; }
                let Some(h) = h.as_deref_mut() else { continue };
                let mut wt = 1.0 - smooth((d - 0.5) / soft);
                // the nearest piece decides, not the first one
                if d >= self.best[c] { continue; }
                self.best[c] = d;
                if wt <= 0.0 { continue; }
                wt *= guard(p.x, p.y);
                { h[c] = self.old[c] + (a.y + (b.y - a.y) * t - self.old[c]) * wt; }
            } }
        }
    }
}
fn calm(y: &mut [f32], times: usize, fix: &[bool]) { let n = y.len(); for _ in 0..times { let o = y.to_vec(); for i in 1..n - 1 { if !fix.get(i).copied().unwrap_or(false) { y[i] = (o[i - 1] + 2.0 * o[i] + o[i + 1]) / 4.0; } } } }

fn bake(kind: usize) -> Land {
    let (sx, sz) = (sx(kind), sz(kind));
    let (n, nk) = (sx as usize * 2 + 1, sz as usize * 2 + 1);
    let xz = |i: usize| ((i % n) as f32 - sx, (i / n) as f32 - sz);
    let h: Vec<f32> = (0..n * nk).map(|i| { let (x, z) = xz(i); base(kind, x, z) }).collect();
    let mut l = Land { n, nk, sx, sz, h, way: vec![40.0; n * nk], ways: vec![], sd: vec![], road: vec![], brook: vec![], roads: vec![], streams: vec![] };
    fn blank(old: &[f32], n: usize, nk: usize, sx: f32, sz: f32) -> Press<'_> { Press { n, nk, sx, sz, old, best: vec![99.0; n * nk] } }
    if kind == 0 {
        l.sd = (0..n * nk).map(|i| { let (x, z) = xz(i); sd0(x, z, sandy(x, z)) }).collect();
        l.road = vec![40.0; n * nk];
        l.brook = vec![40.0; n * nk];
        // the beds of the streams
        let old = l.h.clone();
        let mut pr = blank(&old, n, nk, sx, sz);
        for s in &real().streams {
            let mut y: Vec<f32> = s.iter().map(|p| at(&l, &old, p.x, p.y) - 1.1).collect();
            y[0] = y[0].max(-0.35);
            for i in 1..y.len() { y[i] = y[i].max(y[i - 1] + 0.02).max(-0.35); }
            calm(&mut y, 6, &[]);
            let p: Vec<Vec3> = s.iter().zip(&y).map(|(p, y)| vec3(p.x, *y, p.y)).collect();
            pr.go(&p, 0.9, 40.0, 3.4, &mut l.brook, Some(&mut l.h), &|_, _| 1.0);
            l.streams.push(p);
        }
        for r in &real().roads {
            // the start and the end keep the height of the road they join
            let mut y: Vec<f32> = r.1.iter().map(|p| at(&l, &l.h, p.x, p.y).max(1.7)).collect();
            let fix: Vec<bool> = r.1.iter().map(|p| at(&l, &l.road, p.x, p.y) < ROAD_W + 0.6).collect();
            calm(&mut y, 160, &fix);
            let p: Vec<Vec3> = r.1.iter().zip(&y).map(|(p, y)| vec3(p.x, *y, p.y)).collect();
            let old = l.h.clone();
            let before = l.road.clone();
            let mut pr = blank(&old, n, nk, sx, sz);
            let mut d = vec![40.0 - ROAD_W; n * nk];
            pr.go(&p, ROAD_W, 40.0, 7.5, &mut d, Some(&mut l.h), &|x, z| { let c = (z + sz) as usize * n + (x + sx) as usize; smooth((before[c] - ROAD_W - 0.7) / 3.0) });
            for i in 0..d.len() { l.road[i] = l.road[i].min((d[i] + ROAD_W).max(0.0)); }
            l.roads.push(p);
        }
    }
    if kind == 0 {
        let y = at(&l, &l.h, garden_x(SCHOOL), SCHOOL);
        for i in 0..n * nk { let (x, z) = xz(i); let k = yard(x, z); if k > 0.0 { l.h[i] += (y - l.h[i]) * k; } }
    }
    let low = match kind { 0 => 0.62, 1 => 0.75, 2 | 5 => -99.0, _ => 0.62 };
    for (w, look, c) in plan(kind) {
        let q = line(&c);
        let mut y: Vec<f32> = q.iter().map(|p| at(&l, &l.h, p.x, p.y).max(if look == 1 { 0.45 } else { low })).collect();
        calm(&mut y, if look == 1 { 4 } else { 40 }, &[]);
        l.ways.push(Way { w, look, p: q.iter().zip(&y).map(|(p, y)| vec3(p.x, *y, p.y)).collect() });
    }
    // press the trails into the slope
    let old = l.h.clone();
    let mut pr = blank(&old, n, nk, sx, sz);
    for y in &l.ways {
        // never lift the road or the main path
        let guard = |x: f32, z: f32| match kind { 0 => { let c = (z + sz) as usize * n + (x + sx) as usize; smooth((l.road[c] - ROAD_W - 0.6) / 1.6) } 2 => smooth(((x - path_x(z)).abs() - PATH_W - 0.4) / 1.2), 1 => 1.0, _ => smooth(((x - wild::tx(kind, z)).abs() - wild::TW - 0.4) / 1.2) };
        pr.go(&y.p, y.w, 40.0, if y.look == 1 { 3.0 } else { 4.5 }, &mut l.way, if y.look == 2 { None } else { Some(&mut l.h) }, &guard);
    }
    l
}

pub fn hab(kind: usize, x: f32, z: f32) -> Hab {
    let y = height(kind, x, z);
    match kind {
        3.. => wild::hab_of(kind, x, z, y),
        0 => {
            let sd = coast(x, z);
            if sd < 26.0 {
                if y < 1.75 && mouth(x, z) > 0.25 && sd < 14.0 { return Hab::Wet; }
                let b = sandy(x, z);
                if b > 0.5 && sd < 17.0 && y < 2.3 { return Hab::Sand; }
                if b <= 0.5 && sd < 8.0 && y < 2.4 { return Hab::Rocks; }
            }
            if road_d(x, z) < ROAD_W + 0.8 { return if town(x, z) { Hab::Park } else { Hab::Edge }; }
            if stream_d(x, z) < 4.1 { return Hab::Stream; }
            if town(x, z) || yard(x, z) > 0.5 { return Hab::Park; }
            if road_d(x, z) < ROAD_W + 10.0 || sd < 26.0 { Hab::Edge } else { Hab::Forest }
        }
        1 => {
            if x > shore(z) - 31.0 { return if (z - 82.0).abs() < 8.5 && x > 46.0 { Hab::Rocks } else { Hab::Sand }; }
            if x < -69.0 { return Hab::River; }
            if x > -67.0 && x < -18.0 && z > 149.0 && z < 253.0 { return Hab::Wet; }
            Hab::Park
        }
        _ => {
            let dx = x - path_x(z);
            if vec2(x, z).distance(lookout()) < 17.0 { return Hab::Rocks; }
            if (dx - STREAM).abs() < 6.5 && z < 122.0 { return Hab::Stream; }
            if z < -204.0 && z > -334.0 && dx.abs() < 19.0 { return Hab::Edge; }
            Hab::Forest
        }
    }
}

/// what carries feet and wheels: the ground, or the bridge above it
pub fn firm(kind: usize, x: f32, z: f32) -> f32 { let y = height(kind, x, z); if kind == crate::hoian::K { y.max(crate::hoian::deck(x, z)) } else { y } }
/// height of a board walk at this spot, or far below when there is none
pub fn boards(kind: usize, x: f32, z: f32) -> f32 {
    if kind == crate::hoian::K { return crate::hoian::deck(x, z); }
    if kind != 1 || way_d(kind, x, z) > 0.05 { return -99.0; }
    let mut best = (1.3f32, -99.0f32);
    for w in ways(kind).iter().filter(|w| w.look == 2) {
        for s in w.p.windows(2) {
            let (a, e) = (vec2(s[0].x, s[0].z), vec2(s[1].x - s[0].x, s[1].z - s[0].z));
            let t = ((vec2(x, z) - a).dot(e) / e.length_squared().max(1e-4)).clamp(0.0, 1.0);
            let d = vec2(x, z).distance(a + e * t);
            if d < best.0 { best = (d, s[0].y + (s[1].y - s[0].y) * t + 0.06); }
        }
    }
    best.1
}
