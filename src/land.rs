//! The shape of the three places: ground, ways, and which habitat every spot belongs to. Kept as grids of 1 m, made once.
use crate::hab::Hab;
use crate::mesh::*;
use crate::place::{path_x, path_y, road_x, road_y, PATH_W, ROAD_W, SIZE, SZ};
use macroquad::math::*;
use std::sync::OnceLock;

pub const EDGE: f32 = 2.2;
pub const BROOK: f32 = 62.0;
/// distance of the stream in Bach Ma from the path
pub const STREAM: f32 = PATH_W + 1.6 + 24.0;
/// middle of the open rocks above the path of Bach Ma
pub fn lookout() -> Vec2 { vec2(path_x(215.0) - 60.0, 215.0) }

pub struct Way { pub w: f32, pub p: Vec<Vec3>, /// 0 earth, 1 sand (not drawn), 2 boards
    pub look: u8 }

const N: usize = SIZE as usize * 2 + 1;
const NK: usize = SZ as usize * 2 + 1;
/// where the school stands
pub const SCHOOL: f32 = -340.0;
/// 1 on the flat school yard
pub fn yard(x: f32, z: f32) -> f32 { let d = road_x(z) - x; smooth((21.0 - (z - SCHOOL).abs()) / 4.0) * smooth((30.0 - d) / 4.0) * smooth((d - ROAD_W + 1.0) / 1.0) }
struct Land { h: Vec<f32>, way: Vec<f32>, ways: Vec<Way> }
static LAND: [OnceLock<Land>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];

fn land(kind: usize) -> &'static Land { LAND[kind].get_or_init(|| bake(kind)) }
fn at(g: &[f32], x: f32, z: f32) -> f32 {
    let (x, z) = ((x + SIZE).clamp(0.0, N as f32 - 1.001), (z + SZ).clamp(0.0, NK as f32 - 1.001));
    let (i, k) = (x as usize, z as usize);
    let (u, v) = (x - i as f32, z - k as f32);
    let q = |i: usize, k: usize| g[k * N + i];
    (q(i, k) * (1.0 - u) + q(i + 1, k) * u) * (1.0 - v) + (q(i, k + 1) * (1.0 - u) + q(i + 1, k + 1) * u) * v
}
pub fn height(kind: usize, x: f32, z: f32) -> f32 { at(&land(kind).h, x, z) }
/// distance to the edge of the nearest side trail (at most 40)
pub fn way_d(kind: usize, x: f32, z: f32) -> f32 { at(&land(kind).way, x, z) }
pub fn ways(kind: usize) -> &'static [Way] { &land(kind).ways }

pub fn shore(z: f32) -> f32 { 64.0 + 5.0 * (z * 0.028).sin() }
/// 1 in the sandy bays of Son Tra, 0 where rocks meet the sea
pub fn bay(z: f32) -> f32 {
    let b = |a: f32, c: f32| smooth((z - a) / 14.0) * smooth((c - z) / 14.0);
    b(-140.0, 8.0).max(b(140.0, 262.0)).max(b(322.0, 425.0)).max(1.0 - smooth(((z - BROOK).abs() - 9.0) / 9.0))
}
/// 1 in the wetland beside the river of Da Nang
pub fn wet(x: f32, z: f32) -> f32 { smooth((x + 65.0) / 6.0) * smooth((-20.0 - x) / 6.0) * smooth((z - 151.0) / 8.0) * smooth((251.0 - z) / 8.0) }

fn base(kind: usize, x: f32, z: f32) -> f32 {
    match kind {
        0 => {
            let dx = x - road_x(z);
            let ry = road_y(z);
            let n = noise(x * 0.045 + 9.0, z * 0.045) * 5.0 + noise(x * 0.16, z * 0.16 + 4.0) * 1.2;
            let flat = ROAD_W + EDGE;
            if dx.abs() <= flat { return ry; }
            // the little brook comes down the hill and passes below the road
            let g = 1.0 - smooth(((z - BROOK).abs() - 1.0) / 3.0);
            if dx < 0.0 {
                let d = -dx - flat;
                let y = ry + smooth(d / 2.2) * 1.3 + d * 0.30 + (n - 2.5) * smooth(d / 10.0) - g * smooth(d / 1.5) * 1.4;
                y + (road_y(SCHOOL) + (ry - road_y(SCHOOL)) * (1.0 - smooth(d / 4.0)) - y) * yard(x, z)
            } else {
                let d = dx - flat;
                let s = (d - 1.8).max(0.0);
                let y = ry - s * 0.42 - smooth(s / 6.0) + (n - 3.0) * smooth(s / 14.0) * 0.6;
                // the sand of the bays: flat, down to the water
                let sand = 1.9 - (d - 33.0).max(0.0) * 0.085 + 0.12 * noise(x * 0.3, z * 0.3);
                let y = y.max(-1.2 - s * 0.004).max(sand.max(-2.0 - s * 0.004) * bay(z) - 2.4 * (1.0 - bay(z)));
                let mouth = (1.0 - smooth(((z - BROOK).abs() - 5.0) / 5.0)) * smooth((d - 32.0) / 5.0);
                (y - g * smooth(d / 1.5) * 1.2 * (1.0 - smooth((d - 30.0) / 6.0))).min(y * (1.0 - mouth) + mouth * (0.42 - (d - 34.0).max(0.0) * 0.024 - 0.6 * g + 0.35 * (noise(x * 0.22, z * 0.22) - 0.5)))
            }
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
        0 => {
            let r = |v: &[(f32, f32)]| v.iter().map(|(d, z)| vec2(road_x(*z) + d, *z)).collect::<Vec<_>>();
            vec![
                (0.9, 0, r(&[(3.4, -156.0), (11.0, -148.0), (21.0, -131.0), (31.0, -112.0), (41.0, -94.0)])),
                (0.9, 1, r(&[(41.0, -94.0), (48.0, -70.0), (49.0, -40.0), (47.0, -12.0), (43.0, 6.0)])),
                (0.9, 0, r(&[(43.0, 6.0), (38.0, 24.0), (37.5, 40.0), (40.0, 50.0), (43.0, 57.0), (42.0, 68.0), (38.0, 80.0), (37.5, 104.0), (38.0, 126.0), (43.0, 144.0)])),
                (0.9, 1, r(&[(43.0, 144.0), (48.0, 164.0), (49.0, 192.0), (46.0, 220.0), (40.0, 232.0)])),
                (0.9, 0, r(&[(40.0, 232.0), (30.0, 246.0), (18.0, 260.0), (3.4, 272.0)])),
                (0.9, 0, r(&[(-3.4, -176.0), (-16.0, -164.0), (-36.0, -140.0), (-56.0, -108.0), (-68.0, -66.0), (-72.0, -20.0), (-66.0, 22.0), (-60.0, 58.0), (-68.0, 100.0), (-60.0, 142.0), (-38.0, 174.0), (-16.0, 194.0), (-3.4, 204.0)])),
                (0.8, 0, r(&[(-3.4, 53.0), (-14.0, 56.0), (-30.0, 57.0), (-46.0, 57.0), (-60.0, 58.0)])),
                (0.9, 0, r(&[(-68.0, -66.0), (-90.0, -80.0), (-116.0, -70.0), (-130.0, -36.0), (-122.0, 4.0), (-98.0, 24.0), (-66.0, 22.0)])),
                (0.9, 0, r(&[(3.4, 306.0), (14.0, 314.0), (26.0, 328.0), (37.0, 342.0)])),
                (0.9, 1, r(&[(37.0, 342.0), (47.0, 358.0), (49.0, 384.0), (42.0, 408.0)])),
                (0.9, 0, r(&[(42.0, 408.0), (28.0, 424.0), (14.0, 432.0), (3.4, 438.0)])),
            ]
        }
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

fn bake(kind: usize) -> Land {
    let mut h: Vec<f32> = (0..N * NK).map(|i| base(kind, (i % N) as f32 - SIZE, (i / N) as f32 - SZ)).collect();
    let mut way = vec![40.0f32; N * NK];
    let mut ways: Vec<Way> = vec![];
    let low = [0.62, 0.75, -99.0][kind];
    for (w, look, c) in plan(kind) {
        let q = line(&c);
        let mut y: Vec<f32> = q.iter().map(|p| at(&h, p.x, p.y).max(if look == 1 { 0.45 } else { low })).collect();
        let n = y.len();
        for _ in 0..if look == 1 { 4 } else { 40 } { let o = y.clone(); for i in 1..n - 1 { y[i] = (o[i - 1] + 2.0 * o[i] + o[i + 1]) / 4.0; } }
        ways.push(Way { w, look, p: q.iter().zip(&y).map(|(p, y)| vec3(p.x, *y, p.y)).collect() });
    }
    // press the trails into the slope
    let mut best = vec![0.0f32; N * NK];
    let old = h.clone();
    for y in &ways {
        for s in y.p.windows(2) {
            let (a, b) = (s[0], s[1]);
            let r = y.w + 40.0;
            let rng = |lo: f32, hi: f32, h: f32, n: usize| ((lo - r + h).max(0.0) as usize, ((hi + r + h).max(0.0) as usize).min(n - 1));
            let ((x0, x1), (z0, z1)) = (rng(a.x.min(b.x), a.x.max(b.x), SIZE, N), rng(a.z.min(b.z), a.z.max(b.z), SZ, NK));
            let (e, l2) = (vec2(b.x - a.x, b.z - a.z), vec2(b.x - a.x, b.z - a.z).length_squared().max(1e-4));
            for k in z0..=z1 { for i in x0..=x1 {
                let p = vec2(i as f32 - SIZE, k as f32 - SZ);
                let t = ((p - vec2(a.x, a.z)).dot(e) / l2).clamp(0.0, 1.0);
                let d = p.distance(vec2(a.x, a.z) + e * t) - y.w;
                let c = k * N + i;
                if d < way[c] { way[c] = d; }
                if y.look == 2 { continue; }
                let mut wt = 1.0 - smooth((d - 0.5) / if y.look == 1 { 3.0 } else { 4.5 });
                // never lift the road or the main path
                if kind == 0 { wt *= smooth(((p.x - road_x(p.y)).abs() - ROAD_W - 0.6) / 1.6); }
                if kind == 2 { wt *= smooth(((p.x - path_x(p.y)).abs() - PATH_W - 0.4) / 1.2); }
                if wt > best[c] { best[c] = wt; h[c] = old[c] + (a.y + (b.y - a.y) * t - old[c]) * wt; }
            } }
        }
    }
    // boards stand above the water
    Land { h, way, ways }
}

pub fn hab(kind: usize, x: f32, z: f32) -> Hab {
    let y = height(kind, x, z);
    match kind {
        0 => {
            let dx = x - road_x(z);
            let zb = (z - BROOK).abs();
            if dx > 0.0 {
                if y < 1.75 && dx > 30.0 { return if zb < 15.0 { Hab::Wet } else if bay(z) > 0.5 { Hab::Sand } else { Hab::Rocks }; }
                if zb < 5.0 && dx > ROAD_W + 1.0 { return Hab::Stream; }
                if y < 2.6 && dx > 33.0 && bay(z) > 0.5 && zb > 18.0 { return Hab::Sand; }
                return Hab::Edge;
            }
            if zb < 5.0 && dx < -ROAD_W - 1.0 { return Hab::Stream; }
            if dx > -ROAD_W - 10.0 { Hab::Edge } else { Hab::Forest }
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

/// height of a board walk at this spot, or far below when there is none
pub fn boards(kind: usize, x: f32, z: f32) -> f32 {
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
