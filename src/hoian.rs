//! Place 9: Hoi An. An old town on a river, rice fields, and the water coconut palms of Cam Thanh.
//! The outline is the real one of the island An Hoi (isle.rs); what stands on it is made up, the houses are our own design.
use crate::hab::Hab;
use crate::land::{height, way_d};
use crate::mesh::*;
use crate::place::*;
use crate::wild::{tx, TW};
use crate::world::*;
use macroquad::math::*;

pub const K: usize = 9;
/// the middle of the river, and half of its width
pub use crate::isle::{bank, rv, rw, west, ring};
fn zone(z: f32, a: f32, b: f32) -> f32 { smooth((z - a) / 14.0) * smooth((b - z) / 14.0) }
pub fn town(z: f32) -> f32 { zone(z, -345.0, -108.0) }
pub fn field(z: f32) -> f32 { zone(z, -104.0, 126.0) }
pub fn palms(z: f32) -> f32 { smooth((z - 138.0) / 16.0) }
/// the steps where the boats lie
pub const PORT: f32 = -140.0;
pub fn port() -> Vec3 { let x = west(PORT) + 2.4; vec3(x, height(K, x, PORT), PORT) }
/// the place of a boat in the water
pub fn berth(i: usize) -> Vec3 { let z = PORT + [-3.4, 4.2][i % 2]; vec3(west(z) - 2.4, 0.0, z) }

/// the two bridges of the road: 0..1, how high it is above the water
pub fn arch(z: f32) -> f32 { let c = crate::isle::END + rw(z); 1.0 - smooth(((z.abs() - c).abs() - 9.0) / 24.0) }
pub fn road_y(z: f32) -> f32 { 1.9 + 1.7 * arch(z) }
/// the roofed bridge over the small canal, on the way along the quay
pub const CANAL: f32 = -101.0;
pub fn canal(x: f32, z: f32) -> f32 { let w = west(z); (1.0 - smooth(((z - CANAL).abs() - 2.6) / 1.6)) * smooth((w + 27.0 - x) / 5.0) * smooth((x - w + 6.0) / 3.0) }
/// wooden floors above the water, or far below when there is none
pub fn deck(x: f32, z: f32) -> f32 {
    if (x - tx(K, z)).abs() < TW + 0.7 && bank(x, z) < 6.0 { return road_y(z); }
    let w = west(CANAL) + 3.0;
    if (x - w).abs() < 1.45 && (z - CANAL).abs() < 8.2 { return 1.86 + 0.75 * (1.0 - smooth(((z - CANAL).abs() - 1.5) / 4.8)); }
    -99.0
}
pub fn base(x: f32, z: f32) -> f32 {
    let n = noise(x * 0.05 + 3.0, z * 0.05);
    let small = noise(x * 0.17, z * 0.17 + 7.0);
    let d = bank(x, z);
    let (t, f, p) = (town(z), field(z), palms(z));
    // rice fields: flat basins with little walls of earth between them
    let (u, v) = ((x + 400.0).rem_euclid(24.0), (z + 600.0).rem_euclid(31.0));
    let wall = (1.0 - smooth((u.min(24.0 - u) - 0.5) / 0.8)).max(1.0 - smooth((v.min(31.0 - v) - 0.5) / 0.8));
    let rice = -0.14 + 0.06 * small + 0.58 * wall;
    // the palms stand on mud banks between small channels
    let ch = (noise(x * 0.028 + 9.0, z * 0.028) - 0.5).abs();
    let mud = 0.10 + 0.5 * (n - 0.5) - 1.0 * (1.0 - smooth((ch - 0.018) / 0.030)) * smooth((d - 4.0) / 6.0);
    let dry = 1.5 + 0.8 * (n - 0.5);
    let rest = (1.0 - t - f - p).max(0.0);
    let land = (1.85 * t + rice * f + mud * p + dry * rest) / (t + f + p + rest).max(0.01);
    // the bank of the field is a low dike
    let land = land.max(if d < 7.0 { 0.75 * f * smooth((7.0 - d) / 3.0) } else { -9.0 });
    let edge = 0.9 + 2.6 * (1.0 - t);
    let y = if d < 0.0 { -0.55 - 1.6 * smooth(-d / 5.0) } else { -0.55 + (land + 0.55) * smooth(d / edge) };
    // the road
    let dx = (x - tx(K, z)).abs();
    let y = y + (road_y(z) - y) * (1.0 - smooth((dx - TW - 1.0) / 5.0)) * smooth((d + 0.5) / 5.0);
    let y = y + (-0.9 - y).min(0.0) * canal(x, z);
    y + smooth((x - 190.0) / 60.0) * 2.0 + smooth((-170.0 - x) / 60.0) * 2.0
}

pub fn plan() -> Vec<(f32, u8, Vec<Vec2>)> {
    let r = |v: &[(f32, f32)]| v.iter().map(|(d, z)| vec2(tx(K, *z) + d, *z)).collect::<Vec<_>>();
    let quay = |z: f32| west(z) + 3.0;
    let along = |z0: f32, z1: f32| { let n = ((z1 - z0) / 16.0) as i32; (0..=n).map(|i| { let z = z0 + (z1 - z0) * i as f32 / n as f32; vec2(quay(z), z) }).collect::<Vec<_>>() };
    let link = |z: f32| { let (a, b) = (tx(K, z) - TW, quay(z)); vec![vec2(a, z), vec2(a + (b - a) * 0.35, z + 1.0), vec2(a + (b - a) * 0.7, z - 1.0), vec2(b, z)] };
    let lane = |z: f32| vec2(tx(K, z) + LANE, z);
    let mut v = vec![(1.5, 0, along(-318.0, CANAL - 7.6)), (0.9, 0, along(CANAL + 7.6, 340.0)), (1.5, 0, (0..=10).map(|i| lane(-258.0 + 14.2 * i as f32)).collect::<Vec<_>>())];
    for z in [-258.0f32, -187.0, -116.0] { v.push((1.1, 0, r(&[(TW, z), (12.0, z + 0.4), (24.0, z - 0.4), (LANE, z)]))); }
    for z in [-290.0, -228.0, PORT, -6.0, 132.0, 240.0, 335.0] { v.push((1.1, 0, link(z))); }
    v.push((0.8, 0, r(&[(2.4, -92.0), (26.0, -90.0), (56.0, -80.0), (84.0, -52.0), (90.0, -8.0), (80.0, 40.0), (54.0, 74.0), (24.0, 90.0), (2.4, 96.0)])));
    v.push((0.8, 0, r(&[(2.4, 4.0), (30.0, 2.0), (60.0, -4.0), (90.0, -8.0)])));
    v.push((0.8, 0, r(&[(2.4, 160.0), (20.0, 168.0), (46.0, 184.0), (52.0, 212.0), (40.0, 246.0), (24.0, 272.0), (2.4, 286.0)])));
    v
}
pub fn hab_of(x: f32, z: f32, y: f32) -> Hab {
    let d = bank(x, z);
    if d < -3.5 { return Hab::Lake; }
    if d < if palms(z) > 0.5 { 9.0 } else { 4.6 } && town(z) < 0.5 { return Hab::River; }
    if town(z) > 0.5 { return if d < 1.5 { Hab::River } else { Hab::Park }; }
    if (x - tx(K, z)).abs() < TW + 4.5 || y > 1.0 { return Hab::Edge; }
    Hab::Wet
}
pub fn soil(p: Vec3, a: f32, mix: C3) -> C3 {
    if p.y < 0.02 { return [0.46, 0.40, 0.30]; }
    let t = town(p.z);
    // light stones in the town
    if t > 0.5 && p.x < tx(K, p.z) + LANE + 14.0 && p.x > west(p.z) - 1.0 { return mixc([0.90, 0.78, 0.56], [0.82, 0.70, 0.50], a); }
    if palms(p.z) > 0.5 && p.y < 0.6 { return mixc([0.50, 0.44, 0.32], [0.48, 0.56, 0.30], smooth((p.y - 0.1) / 0.4)); }
    mix
}
/// the second street of the town: so far from the road
pub const LANE: f32 = 36.0;
/// houses of the old town: middle, half width along the street, half depth, height, and the side of the door
pub fn houses() -> &'static [(Vec3, f32, f32, f32, f32)] { static H: std::sync::OnceLock<Vec<(Vec3, f32, f32, f32, f32)>> = std::sync::OnceLock::new(); H.get_or_init(row_houses) }
fn row_houses() -> Vec<(Vec3, f32, f32, f32, f32)> {
    let mut v: Vec<(Vec3, f32, f32, f32, f32)> = vec![];
    // 0 quay, 1 and 2 the road, 3 and 4 the second street, 5 the other side of the river, 6 behind the quay, 7 behind the second street
    for row in 0..8i32 {
        let mut z = if row == 5 { -330.0f32 } else { -322.0 };
        let mut i = 0;
        while z < -118.0 {
            let w = 3.3 + 1.1 * hash2(i, row * 7 + 1);
            let c = z + w;
            let (dp, h) = (3.6 + 0.6 * hash2(i, row * 7 + 2), if hash2(i, row * 7 + 3) < 0.50 { 3.3 } else { 5.9 });
            let t = tx(K, c);
            let (x, s) = match row { 0 => (west(c) + 6.2 + dp, -1.0), 1 => (t - TW - 3.0 - dp, 1.0), 2 => (t + TW + 3.0 + dp, -1.0), 3 => (t + LANE - 4.0 - dp, 1.0), 4 => (t + LANE + 4.0 + dp, -1.0), 5 => (rv(c) - rw(c) - 7.0 - dp, 1.0), 6 => (west(c) + 21.5 + dp, 1.0), _ => (t + LANE + 20.0 + dp, 1.0) };
            let way = match row { 0 | 1 | 6 => [-290.0f32, -228.0, PORT].iter().all(|q| (c - q).abs() > w + 1.9), 2 | 3 => [-258.0f32, -187.0, -116.0].iter().all(|q| (c - q).abs() > w + 1.9), 4 => (c + 187.0).abs() > w + 4.6, _ => true };
            // room between the streets, and to the water
            let room = match row { 1 => x - dp - 1.0 > west(c) + 15.5, 6 => x + dp + 1.0 < t - TW - 3.0 - 8.6, 2 | 3 | 4 | 7 => crate::isle::sd(x + dp, c - w).min(crate::isle::sd(x + dp, c + w)) > 5.0 && (row < 3 || c > -256.0), 5 => (c as i32).rem_euclid(3) > 0, _ => crate::isle::sd(x - dp, c - w).min(crate::isle::sd(x - dp, c + w)) > 4.4 };
            let row3 = row != 3 || x - dp > t + TW + 3.0 + 9.0;
            if way && room && row3 && hash2(i, row + 50) > 0.06 && c + w < -114.0 { v.push((vec3(x, height(K, x, c), c), w, dp, h, s)); }
            z = c + w + 0.35 + if hash2(i, row + 60) < 0.18 { 3.2 } else { 0.0 };
            i += 1;
        }
    }
    v
}
/// yellow walls, dark wood, old tiles. The front looks to +x
fn old_house(m: &mut Mesh, r: &mut Rng, c: Vec3, w: f32, d: f32, h: f32, s: f32) {
    let wall: C3 = r.pick(&[[0.98, 0.76, 0.26], [0.97, 0.70, 0.22], [0.99, 0.80, 0.36], [0.95, 0.66, 0.24], [0.98, 0.74, 0.30]]);
    let wood: C3 = [0.38, 0.25, 0.18];
    let green: C3 = r.pick(&[[0.28, 0.48, 0.42], [0.34, 0.52, 0.62], [0.46, 0.32, 0.24]]);
    let tile: C3 = r.pick(&[[0.66, 0.36, 0.26], [0.58, 0.33, 0.26], [0.70, 0.42, 0.30]]);
    m.wind = 0.0;
    let bx = |m: &mut Mesh, x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32, col: C3| m.boxm(c + vec3(x * s, y, z), vec3(hx, hy, hz), col);
    m.glow = 0.20;
    bx(m, 0.0, h * 0.5 - 0.15, 0.0, d, h * 0.5 + 0.15, w, wall);
    m.glow = 0.0;
    bx(m, 0.0, 0.16, 0.0, d + 0.03, 0.18, w + 0.03, mulc(wall, 0.66));
    // doors of wood boards, two windows; upstairs a balcony
    bx(m, d + 0.03, 1.15, 0.0, 0.04, 1.15, w * 0.40, wood);
    for q in [-0.2f32, 0.2] { bx(m, d + 0.08, 1.15, q * w, 0.02, 1.1, 0.03, mulc(wood, 1.5)); }
    for q in [-0.70f32, 0.70] { bx(m, d + 0.03, 1.45, q * w, 0.04, 0.55, 0.40, green); bx(m, d + 0.07, 1.45, q * w, 0.02, 0.56, 0.03, mulc(green, 0.7)); }
    if h > 4.5 {
        bx(m, d + 0.45, 2.95, 0.0, 0.50, 0.07, w * 0.92, wood);
        bx(m, d + 0.92, 3.68, 0.0, 0.03, 0.04, w * 0.92, wood);
        for q in -4..=4 { bx(m, d + 0.92, 3.35, q as f32 * w * 0.225, 0.02, 0.34, 0.02, wood); }
        for q in [-0.55f32, 0.0, 0.55] { bx(m, d + 0.03, 4.05, q * w, 0.04, 0.78, 0.38, green); }
    }
    // windows and a little plaster that is gone on the blank sides
    for q in [-1.0f32, 1.0] {
        for (x, y) in [(-0.45f32, 1.55f32), (0.45, 1.55), (-0.45, 4.35), (0.45, 4.35)] { if y > h - 0.6 { continue; } bx(m, x * d, y, q * (w + 0.02), 0.34, 0.50, 0.035, green); bx(m, x * d, y, q * (w + 0.05), 0.03, 0.50, 0.02, mulc(green, 0.7)); bx(m, x * d, y - 0.56, q * (w + 0.05), 0.42, 0.045, 0.06, mulc(wall, 1.08)); }
        bx(m, -s * 0.15 * d, 0.62, q * (w + 0.012), 0.42, 0.20, 0.012, mulc(wall, 0.84));
    }
    // at the back a door and a window
    bx(m, -d - 0.03, 1.05, -0.35 * w, 0.03, 1.05, 0.42, wood);
    bx(m, -d - 0.03, 1.55, 0.42 * w, 0.03, 0.48, 0.38, green);
    // roof: the edge hangs over the street; a ridge with turned ends
    let y = h + 0.02;
    let p = |x: f32, y: f32, z: f32| c + vec3(x, y, z);
    let (ex, ez, up) = (d + 0.75, w + 0.28, d * 0.52);
    for q in [-1.0f32, 1.0] {
        let n = 5;
        for i in 0..n {
            let (z0, z1) = (-ez + 2.0 * ez * i as f32 / n as f32, -ez + 2.0 * ez * (i + 1) as f32 / n as f32);
            let col = mulc(tile, 0.90 + 0.18 * r.f());
            let (a, b, e, g) = (p(q * ex, y - 0.16, z0), p(q * ex, y - 0.16, z1), p(0.0, y + up, z1), p(0.0, y + up, z0));
            if q > 0.0 { m.quad(a, g, e, b, col); } else { m.quad(a, b, e, g, col); }
        }
    }
    for q in [-1.0f32, 1.0] { let z = q * (w + 0.02); let (a, b, e) = (p(-d, y - 0.1, z), p(d, y - 0.1, z), p(0.0, y + up - 0.1, z)); if q > 0.0 { m.tri(a, b, e, wall); } else { m.tri(a, e, b, wall); } }
    m.prism(p(0.0, y + up + 0.04, -ez), p(0.0, y + up + 0.04, ez), 0.11, 0.11, 5, mulc(tile, 0.72), true);
    for q in [-1.0f32, 1.0] { m.prism(p(0.0, y + up + 0.06, q * ez), p(0.0, y + up + 0.34, q * (ez + 0.22)), 0.09, 0.03, 5, mulc(tile, 0.72), true); }
    // lanterns under the roof
    for q in [-0.55f32, 0.55] { lantern(m, r, c + vec3(s * (d + 0.55), h.min(3.3) - 0.45, q * w), 0.20); }
    // pink flowers over some doors
    if r.f() < 0.35 { let f = c + vec3(s * (d + 0.35), h.min(3.3) - 0.2, -w * 0.9); m.wind = 0.05; for i in 0..4 { let o = f + vec3(s * r.r(-0.1, 0.25), -0.28 * i as f32, r.r(0.0, 0.7)); let sd = r.u(); m.blob(o, Vec3::splat(r.r(0.28, 0.42)), 1, 0.25, sd, &|_, n| if n.y > -0.2 { [0.93, 0.34, 0.58] } else { [0.34, 0.56, 0.28] }); } m.wind = 0.0; }
}
/// how old the rice of this basin is, 0..1
fn age(x: f32, z: f32) -> f32 { hash2(((x + 400.0) / 24.0) as i32, ((z + 600.0) / 31.0) as i32 + 5) }
pub fn lantern(m: &mut Mesh, r: &mut Rng, p: Vec3, s: f32) {
    let c: C3 = r.pick(&[[0.94, 0.26, 0.20], [0.98, 0.68, 0.18], [0.30, 0.62, 0.84], [0.94, 0.42, 0.62], [0.52, 0.76, 0.34], [0.72, 0.46, 0.84]]);
    m.prism(p + Vec3::Y * s * 1.05, p + Vec3::Y * s * 1.9, 0.010, 0.010, 3, [0.3, 0.2, 0.15], false);
    m.glow = 0.85;
    m.prism(p - Vec3::Y * s * 0.9, p, s * 0.42, s, 8, c, true);
    m.prism(p, p + Vec3::Y * s * 0.9, s, s * 0.42, 8, mulc(c, 1.06), true);
    m.glow = 0.0;
    m.prism(p - Vec3::Y * s * 2.1, p - Vec3::Y * s * 0.9, 0.012, 0.030, 4, c, false);
}
/// water coconut: big leaves straight out of the mud
fn nipa(m: &mut Mesh, r: &mut Rng, p: Vec3, h: f32) {
    let col: C3 = [0.34, 0.60, 0.24];
    let n = 8;
    for i in 0..n {
        let a = i as f32 * 2.4 + r.f() * 0.5;
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = vec3(-out.z, 0.0, out.x);
        let (len, lean) = (h * r.r(0.85, 1.12), r.r(0.16, 0.50));
        let at = |t: f32| p + Vec3::Y * (len * (t - 0.20 * t * t * (1.0 + lean)) - 0.2) + out * len * (lean * t + 0.34 * t * t * t);
        let c = mulc(col, r.r(0.84, 1.14));
        m.wind = 0.0;
        m.prism(at(0.0), at(0.30), 0.06, 0.04, 4, [0.56, 0.58, 0.28], false);
        let mut q = at(0.22);
        for s in 1..=4 {
            let t = 0.22 + 0.195 * s as f32;
            let e = at(t);
            let (w0, w1) = (h * 0.15 * [0.35, 1.0, 1.0, 0.72][s - 1], h * 0.15 * [1.0, 1.0, 0.72, 0.05][s - 1]);
            let (v0, v1) = (0.10 * (t - 0.2), 0.10 * t);
            let dn = -Vec3::Y * 0.10 * h * 0.3;
            m.tri_w(q, e, e + side * w1 + dn, c, [v0, v1, v1]); m.tri_w(q, e + side * w1 + dn, q + side * w0 + dn, c, [v0, v1, v0]);
            let c2 = mulc(c, 0.84);
            m.tri_w(q, e - side * w1 + dn, e, c2, [v0, v1, v1]); m.tri_w(q, q - side * w0 + dn, e - side * w1 + dn, c2, [v0, v0, v1]);
            q = e;
        }
    }
    m.crowns.push((p + Vec3::Y * h * 0.52, vec3(h * 0.42, h * 0.46, h * 0.42)));
}
/// a water buffalo that rests in the field
fn buffalo(b: &mut Build, p: Vec3, yaw: f32) {
    let mut m = Mesh::new();
    m.vary = 0.03;
    let (g, d, h): (C3, C3, C3) = ([0.40, 0.38, 0.38], [0.28, 0.27, 0.28], [0.62, 0.58, 0.50]);
    m.blob(vec3(0.0, 1.02, 0.0), vec3(1.05, 0.52, 0.50), 2, 0.04, 3, &|_, n| mulc(g, 0.86 + 0.16 * n.y));
    m.blob(vec3(0.72, 1.16, 0.0), vec3(0.52, 0.44, 0.40), 1, 0.04, 4, &|_, _| g);
    m.blob(vec3(1.34, 1.08, 0.0), vec3(0.40, 0.22, 0.21), 1, 0.0, 5, &|q, _| if q.x > 0.6 { d } else { g });
    for s in [-1.0f32, 1.0] {
        for x in [-0.62f32, 0.66] { m.prism(vec3(x, -0.25, 0.28 * s), vec3(x, 0.85, 0.27 * s), 0.10, 0.15, 6, d, true); }
        m.prism(vec3(1.16, 1.28, 0.14 * s), vec3(0.98, 1.36, 0.50 * s), 0.07, 0.055, 5, h, true);
        m.prism(vec3(0.98, 1.36, 0.50 * s), vec3(0.66, 1.52, 0.62 * s), 0.055, 0.015, 5, h, true);
        m.blob(vec3(1.10, 1.16, 0.28 * s), vec3(0.06, 0.06, 0.15), 1, 0.0, 6, &|_, _| d);
        m.blob(vec3(1.46, 1.17, 0.16 * s), Vec3::splat(0.035), 0, 0.0, 7, &|_, _| [0.08, 0.07, 0.07]);
    }
    m.prism(vec3(-1.02, 1.15, 0.0), vec3(-1.20, 0.50, 0.0), 0.04, 0.02, 4, d, true);
    b.big[cell(p.x, p.z)].add(&m, Mat4::from_translation(p) * Mat4::from_rotation_y(yaw));
    b.solid.push((p, 1.0, 1.5));
    let a = Mat4::from_rotation_y(yaw);
    b.perch("ground", p + a.transform_vector3(vec3(-0.25, 1.535, 0.0)), a.transform_vector3(Vec3::Z));
}
/// a big square net on four poles, as fishermen use it on this river
fn lift_net(b: &mut Build, c: Vec3, s: f32) {
    let (m, _) = b.b(c);
    let wood: C3 = [0.56, 0.44, 0.30];
    let n = 3.6;
    let mut tops = vec![];
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let p = c + vec3(x * n, 0.0, z * n); m.prism(p - Vec3::Y * 2.0, p + Vec3::Y * 4.2, 0.07, 0.05, 5, wood, true); tops.push(p + Vec3::Y * 3.5); }
    m.glow = 0.15;
    for i in 0..4 { m.prism(tops[i], tops[(i + 1) % 4], 0.018, 0.018, 3, [0.80, 0.84, 0.80], false); }
    let k = 7;
    for i in 1..k { let t = i as f32 / k as f32; let sag = |u: f32| -2.4 * (1.0 - (2.0 * u - 1.0).powi(2)) * (1.0 - (2.0 * t - 1.0).powi(2));
        for (a, e, g, h) in [(0, 1, 3, 2), (0, 3, 1, 2)] { let (p, q) = (tops[a].lerp(tops[e], t), tops[g].lerp(tops[h], t)); let mut o = p; for j in 1..=4 { let u = j as f32 / 4.0; let w = p.lerp(q, u) + Vec3::Y * sag(u); m.prism(o, w, 0.010, 0.010, 3, [0.78, 0.84, 0.82], false); o = w; } } }
    m.glow = 0.0;
    for (i, t) in tops.iter().enumerate() { if i % 2 == 0 { b.perch("snag", vec3(t.x, c.y + 4.2, t.z) + Vec3::Y * 0.005, vec3(s, 0.0, 0.0)); } }
}

/// everything that only this place has
pub fn build(b: &mut Build) {
    // ---------- the town ----------
    for &(c, w, d, h, s) in houses() {
        { let (m, r) = b.b(c); old_house(m, r, c, w, d, h, s); }
        let n = (w / 1.6).ceil() as i32;
        for i in 0..n { for q in [-0.5f32, 0.5] { b.solid.push((c + vec3(q * d, 0.0, -w + w * 2.0 * (i as f32 + 0.5) / n as f32), (d * 0.5).max(w / n as f32) * 1.06, h)); } }
    }
    // lanterns over the street and over the quay
    let mut z = -318.0;
    let mut i = 0;
    while z < -118.0 {
        let y = 1.9 + 3.75;
        for (q, x) in [tx(K, z), tx(K, z) + LANE].into_iter().enumerate() {
            if q == 1 && z < -250.0 { continue; }
            let g = if q == 0 { TW + 2.6 } else { 3.6 };
            let (xa, xb) = (x - g, x + g);
            let (pa, pb) = (vec3(xa, y, z), vec3(xb, y, z + 0.6));
            let o = vec3(x, 0.0, z);
            let (m, r) = b.b(o);
            m.wind = 0.0;
            for p in [pa, pb] { m.prism(vec3(p.x, 1.5, p.z), p + Vec3::Y * 0.15, 0.05, 0.04, 5, [0.36, 0.28, 0.22], true); }
            let at = |t: f32| pa.lerp(pb, t) - Vec3::Y * 0.5 * (1.0 - (2.0 * t - 1.0).powi(2));
            let mut a = pa;
            for j in 1..=8 { let e = at(j as f32 / 8.0); m.prism(a, e, 0.012, 0.012, 3, [0.20, 0.18, 0.18], false); a = e; }
            for j in 0..4 { let t = (j as f32 + 0.75) / 4.5; let s = r.r(0.22, 0.32); lantern(m, r, at(t) - Vec3::Y * s * 1.9, s); }
            b.solid.push((vec3(xa, 1.9, z), 0.08, 3.8)); b.solid.push((vec3(xb, 1.9, z + 0.6), 0.08, 3.8));
            if i % 2 == 0 { b.perch("wire", at(0.06) + Vec3::Y * 0.012, vec3(0.0, 0.0, 1.0)); b.perches.last_mut().unwrap().along = Vec3::X; }
        }
        z += 10.0;
        i += 1;
    }
    // pots with flowers, palms and benches on the quay
    let mut z = -316.0;
    while z < -116.0 {
        let x = west(z) + 1.15;
        let o = vec3(x, height(K, x, z), z);
        if (z - PORT).abs() > 9.0 {
            match i % 4 {
                0 => { let (m, r) = b.b(o); let h = r.r(6.5, 9.0); palm(m, r, o, h); b.solid.push((o, 0.22, 5.0)); }
                1 => { let (m, r) = b.b(o); m.wind = 0.0; m.prism(o, o + Vec3::Y * 0.45, 0.22, 0.32, 8, [0.72, 0.42, 0.30], true); let e = flower_bush(m, r, o + Vec3::Y * 0.35, 0.55, -Vec3::X); b.perch("flower", e, Vec3::X); b.solid.push((o, 0.3, 0.8)); }
                2 => { let (m, _) = b.b(o); m.wind = 0.0; m.boxm(o + Vec3::Y * 0.42, vec3(0.24, 0.04, 0.9), [0.60, 0.44, 0.30]); for s in [-0.7f32, 0.7] { m.boxm(o + vec3(0.0, 0.2, s), vec3(0.18, 0.2, 0.05), [0.45, 0.46, 0.48]); } b.solid.push((o, 0.5, 0.6)); }
                _ => { let (m, _) = b.b(o); m.wind = 0.0; m.prism(o, o + Vec3::Y * 0.62, 0.11, 0.13, 7, [0.50, 0.36, 0.26], true); b.solid.push((o, 0.14, 0.7)); b.perch("snag", o + Vec3::Y * 0.625, Vec3::X); }
            }
        }
        z += 5.0;
        i += 1;
    }
    // the stone wall of the quay
    let mut z = -318.0;
    while z < CANAL - 13.0 {
        if (z + 1.5 - PORT).abs() < 3.4 { z += 3.0; continue; }
        let (a, e) = (vec3(west(z) - 0.75, 0.0, z), vec3(west(z + 3.0) - 0.75, 0.0, z + 3.0));
        let (m, _) = b.b(a);
        m.wind = 0.0;
        for j in 0..3 { let (y0, y1) = (-1.1 + 1.0 * j as f32, -0.1 + 1.0 * j as f32); let c = mulc([0.80, 0.72, 0.58], 0.86 + 0.06 * j as f32 + 0.05 * ((z as i32 / 3 + j) % 2) as f32); let y1 = y1.min(1.88); m.two(a + Vec3::Y * y0, e + Vec3::Y * y0, e + Vec3::Y * y1, c); m.two(a + Vec3::Y * y0, e + Vec3::Y * y1, a + Vec3::Y * y1, c); }
        m.boxm((a + e) * 0.5 + vec3(0.80, 1.90, 0.0), vec3(0.90, 0.06, 1.62), [0.90, 0.82, 0.66]);
        z += 3.0;
    }
    // ---------- the landing place ----------
    let p = port();
    { let (m, _) = b.b(p); m.wind = 0.0;
      for i in 0..6 { m.boxm(vec3(p.x - 1.3 - i as f32 * 0.46, 0.62 - 0.0 * i as f32, p.z), vec3(0.20, 0.05, 1.3), if i % 2 == 0 { [0.66, 0.50, 0.34] } else { [0.60, 0.45, 0.31] }); }
      for s in [-1.1f32, 1.1] { for x in [-2.0f32, -3.5] { m.prism(vec3(p.x + x, -2.0, p.z + s), vec3(p.x + x, 1.25, p.z + s), 0.07, 0.07, 6, [0.44, 0.33, 0.25], true); } }
      // a board with a boat on it
      m.prism(vec3(p.x + 1.9, 1.6, p.z - 2.9), vec3(p.x + 1.9, 4.1, p.z - 2.9), 0.06, 0.06, 6, [0.42, 0.31, 0.24], true);
      m.boxm(vec3(p.x + 1.9, 3.7, p.z - 2.9), vec3(0.05, 0.42, 0.75), [0.20, 0.50, 0.70]);
      m.boxm(vec3(p.x + 1.96, 3.58, p.z - 2.9), vec3(0.02, 0.07, 0.40), [0.97, 0.95, 0.88]); m.boxm(vec3(p.x + 1.84, 3.58, p.z - 2.9), vec3(0.02, 0.07, 0.40), [0.97, 0.95, 0.88]);
      for s in [-1.0f32, 1.0] { m.tri(vec3(p.x + 1.9 + 0.07 * s, 3.70, p.z - 3.15), vec3(p.x + 1.9 + 0.07 * s, 3.70, p.z - 2.70), vec3(p.x + 1.9 + 0.07 * s, 4.02, p.z - 2.92), [0.98, 0.78, 0.26]); m.tri(vec3(p.x + 1.9 + 0.07 * s, 3.70, p.z - 2.70), vec3(p.x + 1.9 + 0.07 * s, 3.70, p.z - 3.15), vec3(p.x + 1.9 + 0.07 * s, 4.02, p.z - 2.92), [0.98, 0.78, 0.26]); } }
    // boats lie along both sides of the water, most of them at the town
    let n = crate::isle::isle().ring.len();
    for i in (0..n).step_by(5) {
        let (c, d) = ring(i as f32);
        let out = vec3(d.z, 0.0, -d.x);
        let out = if bank(c.x + out.x * 30.0, c.z + out.z * 30.0) > 0.0 && crate::isle::sd(c.x + out.x * 10.0, c.z + out.z * 10.0) < crate::isle::sd(c.x, c.z) { out } else { -out };
        for s in [-1.0f32, 1.0] {
            let q = (i / 5) as i32 * 2 + (s > 0.0) as i32;
            let busy = town(c.z) > 0.5 && c.x < tx(K, c.z);
            if hash2(q, 311) > if busy { 0.62 } else { 0.16 } { continue; }
            let p = c + out * s * (rw(c.z) - 2.6);
            if p.distance(berth(0)) < 13.0 || p.distance(berth(1)) < 13.0 || (p.x - tx(K, p.z)).abs() < 9.0 { continue; }
            let yaw = (-d.z).atan2(d.x);
            let (m, r) = b.b(p);
            m.wind = 0.0;
            match (hash2(q, 312) * 5.0) as i32 {
                0 => fishing_boat(m, p + Vec3::Y * 0.05, yaw),
                1 | 2 => { sampan(m, r, p, yaw + 3.14 * (q % 2) as f32, busy); }
                _ => for k in -1..=1 { if k < 1 || busy { basket_boat(m, p + d * k as f32 * 2.3 + Vec3::Y * -0.12, 0.04 * k as f32); } },
            }
            for k in [-1.6f32, 1.6] { b.solid.push((p + d * k, 1.1, 1.0)); }
        }
    }
    bridges(b);
    crate::vibe::hoian(b);
    // ---------- rice ----------
    // every basin has its own age: some are only water. Rice stands in rows
    for iu in 0..34 { for iv in 0..38 {
        let (x0, z0) = (iu as f32 * 24.0 - 400.0 + 2.0, iv as f32 * 31.0 - 600.0 + 2.0);
        let (x1, z1) = (x0 + 20.0, z0 + 27.0);
        let (mx, mz) = (x0 + 10.0, z0 + 13.0);
        if age(mx, mz) < 0.22 || field(z0) < 0.9 || field(z1) < 0.9 || x0.abs() > 250.0 { continue; }
        let a = age(mx, mz);
        let c: C3 = if a > 0.75 { [0.84, 0.78, 0.34] } else { mixc([0.56, 0.82, 0.32], [0.44, 0.72, 0.26], (a - 0.3) / 0.45) };
        let h = 0.20 + 0.40 * a;
        let mut x = x0;
        while x < x1 {
            let n = 20;
            for i in 0..n {
                let (za, zb) = (z0 + (z1 - z0) * i as f32 / n as f32, z0 + (z1 - z0) * (i + 1) as f32 / n as f32);
                let ok = |z: f32| bank(x, z) > 7.5 && (x - tx(K, z)).abs() > TW + 4.5 && way_d(K, x, z) > 1.3 && height(K, x, z) < 0.0;
                if !ok(za) || !ok(zb) || !ok((za + zb) * 0.5) { continue; }
                let t = |z: f32| h * (0.66 + 0.60 * hash2((x * 7.0) as i32, (z * 5.0) as i32));
                let (ya, yb) = (-0.10 + t(za), -0.10 + t(zb));
                let k = 0.92 + 0.16 * hash2((x * 3.0) as i32, i);
                let (q, _) = b.b(vec3(x, 0.0, (za + zb) * 0.5));
                q.wind = 0.03;
                q.glow = 0.22;
                q.quad(vec3(x - 0.30, -0.12, zb), vec3(x - 0.30, -0.12, za), vec3(x, ya, za), vec3(x, yb, zb), mulc(c, k));
                q.quad(vec3(x + 0.30, -0.12, za), vec3(x + 0.30, -0.12, zb), vec3(x, yb, zb), vec3(x, ya, za), mulc(c, k * 0.9));
                q.wind = 0.0;
                q.glow = 0.0;
            }
            x += 0.95;
        }
    } }
    for _ in 0..30000 {
        let (x, z) = (b.r.r(-150.0, 150.0), b.r.r(-98.0, 120.0));
        let near = (x - tx(K, z)).abs().min(way_d(K, x, z));
        if near > 34.0 || near < 1.2 || (x - tx(K, z)).abs() < TW + 2.0 || bank(x, z) < 6.0 { continue; }
        let y = height(K, x, z);
        let age = age(x, z);
        if y > 0.0 || age < 0.30 { continue; }
        let q = (x + 400.0).rem_euclid(24.0) - 2.0; let x = x - q + (q / 0.95).round() * 0.95;
        let p = vec3(x, y, z);
        let (m, r) = b.s(p);
        let c: C3 = if age > 0.75 { [0.84, 0.78, 0.34] } else { [0.50, 0.78, 0.28] };
        let s = 0.32 + 0.42 * age + r.r(-0.05, 0.05);
        tuft(m, r, p, s, c);
    }
    for (x, z, a) in [(44.0f32, -34.0f32, 0.6f32), (58.0, 44.0, 2.4), (30.0, 60.0, 4.0), (-22.0, 46.0, 1.2)] { let p = vec3(tx(K, z) + x, 0.0, z); let p = vec3(p.x, height(K, p.x, p.z), p.z); if way_d(K, p.x, p.z) > 2.0 { buffalo(b, p, a); } }
    // seats in the fields: bamboo sticks, the little walls, the water
    for wi in 0..crate::land::ways(K).len() {
        let w = &crate::land::ways(K)[wi];
        for i in (2..w.p.len().saturating_sub(2)).step_by(3) {
            let q = w.p[i];
            if field(q.z) < 0.6 { continue; }
            let d = (w.p[i + 1] - w.p[i - 1]).normalize_or_zero();
            for s in [-1.0f32, 1.0] {
                let side = vec3(-d.z, 0.0, d.x) * s;
                let t = (i as i32 * 2 + s as i32) * 3 + wi as i32;
                let o = q + side * (w.w + 3.0 + 11.0 * hash2(t, 31));
                let o = vec3(o.x, height(K, o.x, o.z), o.z);
                if way_d(K, o.x, o.z) < 1.5 || (o.x - tx(K, o.z)).abs() < TW + 3.0 || bank(o.x, o.z) < 5.0 { continue; }
                match t.rem_euclid(4) {
                    0 => { let (m, _) = b.b(o); m.wind = 0.0; let h = 1.5 + 0.5 * hash2(t, 32); m.prism(o - Vec3::Y * 0.3, o + Vec3::Y * h, 0.028, 0.022, 5, [0.74, 0.66, 0.40], true); b.perch("snag", o + Vec3::Y * (h + 0.004), -side); }
                    1 | 2 if o.y < -0.02 && age(o.x, o.z) < 0.55 => b.perch("wade", o, -side),
                    _ => b.perch("ground", vec3(o.x, o.y.max(0.01), o.z), -side),
                }
            }
        }
    }
    // ---------- palms in the water, and seats along the river ----------
    for _ in 0..5200 {
        let (x, z) = (b.r.r(-200.0, 130.0), b.r.r(146.0, 444.0));
        let d = bank(x, z);
        let near = (x - tx(K, z)).abs().min(way_d(K, x, z));
        let y = height(K, x, z);
        if d < 0.9 || d.min(near) > 42.0 || near < 2.0 || (x - tx(K, z)).abs() < TW + 3.2 || !(-0.42..0.75).contains(&y) { continue; }
        let p = vec3(x, y, z);
        if b.big[cell(x, z)].crowns.iter().any(|c| vec2(c.0.x - x, c.0.z - z).length() < 2.5) { continue; }
        let h = b.r.r(3.0, 5.4);
        // no leaf over a path, and a free end of the road
        if near < 1.0 + h * 0.42 || z > 424.0 && (x - tx(K, z)).abs() < 9.0 { continue; }
        { let (m, r) = b.b(p); nipa(m, r, p, h); }
        if d > 2.2 { b.solid.push((p, 0.40, 1.6)); }
    }
    let mut i = 0i32;
    for q in (0..n * 2).step_by(5) {
        let (c, d) = ring(q as f32 * 0.5);
        let z = c.z;
        let out = vec3(d.z, 0.0, -d.x);
        for s in [-1.0f32, 1.0] {
            i += 1;
            let inner = crate::isle::sd(c.x + out.x * s * 8.0, z + out.z * s * 8.0) > crate::isle::sd(c.x, z);
            let (t, pz) = (town(z) > 0.5, palms(z) > 0.5);
            if (t && c.x < tx(K, z) || (z - PORT).abs() < 12.0 && c.x < tx(K, z)) && inner || (c.x - tx(K, z)).abs() < 9.0 { continue; }
            let at = |d: f32| { let p = c + out * s * (rw(z) + d); vec3(p.x, height(K, p.x, p.z), p.z) };
            let open = -out * s;
            match i.rem_euclid(5) {
                // a stake of the fishermen in the water
                0 | 3 => { let o = at(-1.6 - 2.0 * hash2(i, 3)); let h = 0.9 + 0.9 * hash2(i, 4); let (m, _) = b.b(o); m.wind = 0.0; m.prism(vec3(o.x, -2.4, o.z), vec3(o.x + 0.1, h, o.z), 0.05, 0.035, 5, [0.58, 0.46, 0.32], true); b.perch("snag", vec3(o.x + 0.1, h + 0.005, o.z), open); }
                // mud at the edge
                1 => { let mut d = 0.4; while d < 6.0 { let o = at(d); if (0.02..0.55).contains(&o.y) { b.perch("ground", o, open); break; } d += 0.25; } }
                2 => { let mut d = 0.1; while d < 4.0 { let o = at(d); if (-0.24..-0.02).contains(&o.y) { b.perch("wade", o, open); break; } d += 0.12; } }
                // a dry branch over the water
                _ => { let o = at(0.9); let (m, _) = b.b(o); m.wind = 0.0; let e = snag(m, vec3(o.x, o.y.max(-0.2), o.z), if pz { 2.4 } else { 2.0 }, open * 0.9 + vec3(0.0, 0.0, 0.3)); b.perch("low", e, open); }
            }
        }
        // coconut palms lean over the water
        for s in [-1.0f32, 1.0] {
            let w = hash2(i, 41 + s as i32);
            let p = c + out * s * (rw(z) + 2.2 + 5.0 * hash2(i, 43 + s as i32));
            let y = height(K, p.x, p.z);
            if w > if palms(z) > 0.5 { 0.25 } else { 0.78 } || y < 0.5 || (p.x - tx(K, p.z)).abs() < TW + 3.0 || way_d(K, p.x, p.z) < 1.6 || houses().iter().any(|h| (h.0.x - p.x).abs() < h.2 + 1.6 && (h.0.z - p.z).abs() < h.1 + 1.4) { continue; }
            let p = vec3(p.x, y, p.z);
            let (m, r) = b.b(p); let h = r.r(6.5, 10.5); palm(m, r, p, h); b.solid.push((p, 0.22, 5.0));
        }
        // and green trees behind them
        for k in 0..4i32 {
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let p = c + out * s * (rw(z) + 7.0 + 11.0 * hash2(i, 51 + k)) + d * (3.0 * hash2(i, 61 + k));
            let y = height(K, p.x, p.z);
            if hash2(i, 71 + k) > 0.62 || y < 0.9 || (p.x - tx(K, p.z)).abs() < TW + 3.4 || way_d(K, p.x, p.z) < 2.0 || (p.z - CANAL).abs() < 12.0 || houses().iter().any(|h| (h.0.x - p.x).abs() < h.2 + 2.6 && (h.0.z - p.z).abs() < h.1 + 2.2) { continue; }
            let p = vec3(p.x, y, p.z);
            let (m, r) = b.b(p); let h = r.r(4.5, 8.5); broadleaf(m, r, p, h, (k == 0) as u32); b.solid.push((p, 0.30, 3.4));
        }
    }
    for (z, e) in [(-62.0f32, 0), (70.0, 0), (150.0, 1), (250.0, 0), (-60.0, 1), (-200.0, 1)] { let x = if e == 0 { rv(z) - rw(z) + 5.5 } else { crate::isle::re(z) + rw(z) - 5.5 }; lift_net(b, vec3(x, 0.0, z), if e == 0 { 1.0 } else { -1.0 }); }
    for (x, z) in [(-40.0f32, 260.0f32), (40.0, 20.0)] { b.perch("soar", vec3(x, 44.0, z), Vec3::X); }
}

/// a person with a pointed hat who sits in a boat: simple paper figure, seat at the origin, looks to +x
pub fn sitter(m: &mut Mesh, c: Vec3, shirt: C3, hat: bool) {
    let skin: C3 = [0.86, 0.64, 0.48];
    m.prism(c, c + vec3(0.02, 0.44, 0.0), 0.17, 0.13, 7, shirt, true);
    for s in [-1.0f32, 1.0] { m.prism(c + vec3(0.02, 0.05, 0.09 * s), c + vec3(0.42, 0.10, 0.10 * s), 0.075, 0.06, 5, [0.24, 0.26, 0.34], true); m.prism(c + vec3(0.42, 0.10, 0.10 * s), c + vec3(0.46, -0.22, 0.10 * s), 0.055, 0.045, 5, [0.24, 0.26, 0.34], true); m.prism(c + vec3(0.02, 0.38, 0.15 * s), c + vec3(0.30, 0.20, 0.13 * s), 0.045, 0.035, 5, mulc(shirt, 0.92), true); m.blob(c + vec3(0.33, 0.19, 0.13 * s), Vec3::splat(0.04), 0, 0.0, 1, &|_, _| skin); }
    m.blob(c + vec3(0.04, 0.60, 0.0), vec3(0.125, 0.145, 0.125), 1, 0.0, 1, &|_, n| if n.x < -0.3 || n.y > 0.5 { [0.16, 0.12, 0.11] } else { skin });
    for s in [-1.0f32, 1.0] { m.blob(c + vec3(0.155, 0.61, 0.045 * s), Vec3::splat(0.014), 0, 0.0, 1, &|_, _| [0.10, 0.08, 0.08]); }
    if hat { m.prism(c + vec3(0.03, 0.66, 0.0), c + vec3(0.03, 0.88, 0.0), 0.30, 0.01, 10, [0.94, 0.86, 0.64], true); }
}
/// the long wooden boat of the river, with or without lanterns
fn sampan(m: &mut Mesh, r: &mut Rng, c: Vec3, yaw: f32, lamps: bool) {
    let mut b = Mesh::new();
    sampan_at(&mut b, r, lamps);
    m.add(&b, Mat4::from_translation(c) * Mat4::from_rotation_y(yaw));
}
fn sampan_at(b: &mut Mesh, r: &mut Rng, lamps: bool) {
    let wood: C3 = r.pick(&[[0.52, 0.36, 0.24], [0.44, 0.32, 0.24], [0.30, 0.50, 0.46]]);
    let pts = [(-3.0f32, 0.12f32, 0.62f32), (-2.3, 0.42, 0.36), (-0.9, 0.62, 0.26), (0.9, 0.62, 0.26), (2.3, 0.40, 0.38), (3.1, 0.10, 0.70)];
    for w in pts.windows(2) { let (a, d) = (w[0], w[1]); for s in [-1.0f32, 1.0] { let p = |q: (f32, f32, f32), k: f32, y: f32| vec3(q.0, y, q.1 * k * s); let (a0, a1, d0, d1) = (p(a, 0.6, -0.25), p(a, 1.0, a.2), p(d, 0.6, -0.25), p(d, 1.0, d.2)); b.two(a0, d0, d1, wood); b.two(a0, d1, a1, wood); b.prism(a1, d1, 0.035, 0.035, 4, mulc(wood, 1.35), true); } b.quad(vec3(a.0, 0.04, -a.1 * 0.8), vec3(d.0, 0.04, -d.1 * 0.8), vec3(d.0, 0.04, d.1 * 0.8), vec3(a.0, 0.04, a.1 * 0.8), mulc(wood, 1.2)); }
    for x in [-1.9f32, -0.5, 0.9] { b.boxm(vec3(x, 0.20, 0.0), vec3(0.13, 0.03, 0.50), mulc(wood, 1.4)); }
    if lamps { for x in [-1.3f32, 1.7] { b.prism(vec3(x, 0.1, 0.0), vec3(x, 1.75, 0.0), 0.025, 0.02, 5, [0.36, 0.28, 0.22], true); } b.prism(vec3(-1.3, 1.72, 0.0), vec3(1.7, 1.72, 0.0), 0.012, 0.012, 3, [0.30, 0.24, 0.20], false); for i in 0..4 { lantern(b, r, vec3(-0.9 + 0.75 * i as f32, 1.40, 0.0), 0.15); } }
}
/// boats that travel: 0 basket boat with a rower, 1 lantern boat with guests, 2 fisherman
pub fn traveller(k: usize) -> Mesh {
    let mut m = Mesh::new();
    m.vary = 0.02;
    let mut r = Rng(40 + k as u32 * 7);
    let oar = |m: &mut Mesh, a: Vec3, e: Vec3| { m.prism(a, e, 0.022, 0.022, 5, [0.80, 0.64, 0.44], true); m.boxm(e, vec3(0.10, 0.16, 0.02), [0.72, 0.55, 0.36]); };
    match k {
        0 => { basket_boat(&mut m, vec3(0.0, 0.03, 0.0), 0.0); sitter(&mut m, vec3(-0.15, 0.40, 0.0), [0.52, 0.34, 0.56], true); oar(&mut m, vec3(0.15, 0.95, -0.15), vec3(0.95, -0.15, 0.55)); }
        1 => { sampan_at(&mut m, &mut r, true); sitter(&mut m, vec3(-1.95, 0.24, 0.0), [0.60, 0.42, 0.30], true); oar(&mut m, vec3(-1.62, 0.45, 0.25), vec3(-1.9, -0.25, 1.35)); sitter(&mut m, vec3(-0.5, 0.24, 0.22), [0.94, 0.56, 0.52], false); sitter(&mut m, vec3(-0.5, 0.24, -0.24), [0.40, 0.62, 0.80], false); sitter(&mut m, vec3(0.85, 0.24, 0.0), [0.97, 0.90, 0.70], true); }
        _ => { sampan_at(&mut m, &mut r, false); sitter(&mut m, vec3(-1.95, 0.24, 0.0), [0.30, 0.46, 0.42], true); oar(&mut m, vec3(-1.62, 0.45, -0.25), vec3(-1.9, -0.25, -1.35)); m.blob(vec3(0.8, 0.28, 0.0), vec3(0.55, 0.24, 0.36), 1, 0.2, 3, &|_, _| [0.36, 0.62, 0.60]); for x in [0.1f32, 1.7] { m.prism(vec3(x, 0.05, 0.12), vec3(x, 0.38, 0.12), 0.20, 0.24, 8, [0.72, 0.56, 0.36], true); } }
    }
    m
}
/// the two bridges of the road, and the roofed bridge on the quay (our own simple design)
fn bridges(b: &mut Build) {
    let (stone, rail): (C3, C3) = ([0.78, 0.72, 0.62], [0.96, 0.80, 0.42]);
    for e in [-1.0f32, 1.0] {
        let c = e * (crate::isle::END + rw(e * crate::isle::END));
        let (z0, z1) = (c - rw(c) - 7.0, c + rw(c) + 7.0);
        let n = 22;
        for i in 0..n {
            let (za, zb) = (z0 + (z1 - z0) * i as f32 / n as f32, z0 + (z1 - z0) * (i + 1) as f32 / n as f32);
            let (xa, xb, ya, yb) = (tx(K, za), tx(K, zb), road_y(za), road_y(zb));
            let w = TW + 0.75;
            let (m, _) = b.b(vec3(xa, 0.0, za));
            m.wind = 0.0;
            m.quad(vec3(xa - w, ya + 0.02, za), vec3(xb - w, yb + 0.02, zb), vec3(xb + w, yb + 0.02, zb), vec3(xa + w, ya + 0.02, za), stone);
            m.quad(vec3(xa - w, ya - 0.34, zb.min(za)), vec3(xa + w, ya - 0.34, za), vec3(xb + w, yb - 0.34, zb), vec3(xb - w, yb - 0.34, zb), mulc(stone, 0.7));
            for s in [-1.0f32, 1.0] {
                let (p, q) = (vec3(xa + w * s, ya, za), vec3(xb + w * s, yb, zb));
                let d = Vec3::Y;
                m.two(p - d * 0.34, q - d * 0.34, q + d * 0.10, mulc(stone, 0.86)); m.two(p - d * 0.34, q + d * 0.10, p + d * 0.10, mulc(stone, 0.86));
                m.prism(p + d * 0.95, q + d * 0.95, 0.06, 0.06, 5, rail, false);
                m.prism(p + d * 0.50, q + d * 0.50, 0.035, 0.035, 4, rail, false);
                m.prism(p, p + d * 1.02, 0.07, 0.07, 6, rail, true);
            }
            if i % 4 == 2 { let (m, r) = b.b(vec3(xa, 0.0, za)); for s in [-1.0f32, 1.0] { let p = vec3(xa + w * s, ya, za); m.prism(p, p + Vec3::Y * 2.5, 0.05, 0.04, 5, [0.36, 0.28, 0.22], true); lantern(m, r, p + vec3(-0.35 * s, 2.15, 0.0), 0.24); } }
        }
        for q in [-0.62f32, 0.62] { let z = c + q * rw(c); let (m, _) = b.b(vec3(tx(K, z), 0.0, z)); for s in [-1.6f32, 1.6] { let x = tx(K, z) + s; m.prism(vec3(x, -2.6, z), vec3(x, road_y(z) - 0.3, z), 0.42, 0.34, 8, mulc(stone, 0.8), true); } for s in [-1.6f32, 1.6] { b.solid.push((vec3(tx(K, z) + s, 0.0, z), 0.5, 2.0)); } }
    }
    // roofed bridge
    let (x, z) = (west(CANAL) + 3.0, CANAL);
    let (wood, tile): (C3, C3) = ([0.55, 0.24, 0.18], [0.46, 0.40, 0.36]);
    let (m, r) = b.b(vec3(x, 0.0, z));
    m.wind = 0.0;
    let n = 16;
    for i in 0..n {
        let (za, zb) = (z - 8.2 + 16.4 * i as f32 / n as f32, z - 8.2 + 16.4 * (i + 1) as f32 / n as f32);
        let (ya, yb) = (deck(x, za.max(z - 8.1)), deck(x, zb.min(z + 8.1)));
        m.quad(vec3(x - 1.5, ya + 0.03, za), vec3(x - 1.5, yb + 0.03, zb), vec3(x + 1.5, yb + 0.03, zb), vec3(x + 1.5, ya + 0.03, za), mulc([0.66, 0.48, 0.34], if i % 2 == 0 { 1.0 } else { 0.92 }));
        for s in [-1.0f32, 1.0] {
            let (p, q) = (vec3(x + 1.5 * s, ya, za), vec3(x + 1.5 * s, yb, zb));
            let low = |v: Vec3| vec3(v.x, if (v.z - z).abs() > 4.2 { -0.9 } else { v.y - 0.45 }, v.z);
            m.two(low(p), low(q), q, [0.90, 0.72, 0.44]); m.two(low(p), q, p, [0.90, 0.72, 0.44]);
            m.prism(p + Vec3::Y * 0.85, q + Vec3::Y * 0.85, 0.05, 0.05, 5, wood, false);
            m.prism(p, p + Vec3::Y * 0.85, 0.03, 0.03, 4, wood, false);
        }
    }
    let top = 5.0;
    for i in 0..5 { let zz = z - 5.6 + 2.8 * i as f32; for s in [-1.0f32, 1.0] { let y = deck(x, zz); m.prism(vec3(x + 1.42 * s, y - 0.4, zz), vec3(x + 1.42 * s, top, zz), 0.10, 0.09, 7, wood, true); } if i < 4 { lantern(m, r, vec3(x, top - 0.55, zz + 1.4), 0.24); } }
    for s in [-1.0f32, 1.0] {
        m.boxm(vec3(x + 1.42 * s, top, z), vec3(0.08, 0.14, 6.3), wood);
        let k = 9;
        for i in 0..k {
            let f = |i: i32| -7.0 + 14.0 * i as f32 / k as f32;
            let up = |v: f32| 0.42 * (v.abs() / 7.0).powi(3);
            let (u, v) = (f(i), f(i + 1));
            let (a, e, g, h) = (vec3(x + 2.35 * s, top - 0.08 + up(u), z + u), vec3(x + 2.35 * s, top - 0.08 + up(v), z + v), vec3(x, top + 1.25 + up(v), z + v), vec3(x, top + 1.25 + up(u), z + u));
            let c = mulc(tile, 0.92 + 0.12 * (i % 2) as f32);
            m.two(a, e, g, c); m.two(a, g, h, c);
            m.prism(h + Vec3::Y * 0.05, g + Vec3::Y * 0.05, 0.11, 0.11, 5, [0.86, 0.52, 0.30], false);
        }
        m.two(vec3(x - 1.5, top, z + 6.3 * s), vec3(x + 1.5, top, z + 6.3 * s), vec3(x, top + 1.2, z + 6.3 * s), [0.94, 0.72, 0.36]);
    }
    for s in [-1.55f32, 1.55] { for i in -4..=4 { b.solid.push((vec3(x + s, 0.0, z + i as f32 * 1.7), 0.12, 3.6)); } }
}
