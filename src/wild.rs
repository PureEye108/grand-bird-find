//! The six places in other countries. 3 Keoladeo (India), 4 Lake Nakuru (Kenya), 5 Monteverde (Costa Rica),
//! 6 Isle of May (Scotland), 7 Kushiro (Japan), 8 Daintree (Australia).
//! These are not maps of the real places: the shape of the land is made up, 600 x 900 m, with the habitats that exist there.
use crate::hab::Hab;
use crate::land::{hab, height, way_d, ways, Way};
use crate::mesh::*;
use crate::place::*;
use crate::world::*;
use macroquad::math::*;

/// half width of the earth road
pub const TW: f32 = 2.4;
pub fn tx(k: usize, z: f32) -> f32 {
    match k {
        3 => 12.0 * (z * 0.012).sin() + 4.0 * (z * 0.040).sin(),
        4 => 14.0 * (z * 0.011 + 1.0).sin() + 4.0 * (z * 0.037).sin(),
        5 => 15.0 * (z * 0.018).sin() + 3.5 * (z * 0.050 + 2.0).sin(),
        6 => 8.0 * (z * 0.015).sin(),
        7 => 10.0 * (z * 0.013 + 0.5).sin() + 3.0 * (z * 0.041).sin(),
        _ => 13.0 * (z * 0.017).sin() + 5.0 * (z * 0.047).sin(),
    }
}
pub fn ty(k: usize, z: f32) -> f32 {
    match k { 3 => 2.0, 4 => 3.0 + 0.5 * (z * 0.02).sin(), 5 => 40.0 + 0.05 * z + 4.0 * (z * 0.018).sin(), 6 => 19.0 + 2.5 * (z * 0.012).sin(), 7 => 3.0, _ => 4.0 + 1.0 * (z * 0.02).sin() }
}
/// the edge of the water or of the cliff
fn lake_x(z: f32) -> f32 { -50.0 + 13.0 * (z * 0.013).sin() + 6.0 * (z * 0.047).sin() }
fn cliff_x(z: f32) -> f32 { -38.0 + 8.0 * (z * 0.045).sin() + 5.0 * (z * 0.11 + 1.0).sin() }
fn shore_x(z: f32) -> f32 { 150.0 + 7.0 * (z * 0.03).sin() + 3.0 * (z * 0.09).sin() }
fn river_x(z: f32) -> f32 { -50.0 + 11.0 * (z * 0.014).sin() + 5.0 * (z * 0.043).sin() }
fn creek_x(z: f32) -> f32 { tx(8, z) + 27.0 + 6.0 * (z * 0.031).sin() }
fn creek_w(z: f32) -> f32 { 2.6 + 9.0 * smooth((z - 215.0) / 45.0) }
/// open spots in the forest
fn glade(k: usize, x: f32, z: f32) -> f32 {
    let g: &[(f32, f32)] = if k == 5 { &[(-215.0, -135.0), (35.0, 100.0), (275.0, 330.0)] } else { &[(-70.0, 15.0), (-330.0, -285.0), (150.0, 195.0)] };
    let a = g.iter().map(|(a, b)| smooth((z - a) / 12.0) * smooth((b - z) / 12.0)).fold(0.0, f32::max);
    a * (1.0 - smooth(((x - tx(k, z)).abs() - 15.0) / 8.0))
}
fn wood(k: usize, x: f32, z: f32) -> f32 { noise(x * 0.022 + k as f32 * 7.0, z * 0.022 + 3.0) }

pub fn base(k: usize, x: f32, z: f32) -> f32 {
    let dx = x - tx(k, z);
    let t = ty(k, z);
    let n = noise(x * 0.05 + 3.0, z * 0.05);
    let small = noise(x * 0.17, z * 0.17 + 7.0);
    let near = |y: f32, w: f32| t + (y - t) * smooth((dx.abs() - TW - 1.0) / w);
    match k {
        3 => {
            let p = noise(x * 0.018 + 3.0, z * 0.013 + 8.0);
            let deep = smooth((p - 0.46) / 0.12);
            let land = 1.3 + 0.7 * n;
            near(land * (1.0 - deep) + (0.10 + 0.22 * (small - 0.5) - 1.1 * smooth((p - 0.60) / 0.13)) * deep, 7.0)
        }
        4 => {
            let d = lake_x(z) - x;
            let y = if d < 0.0 { 0.22 + 2.8 * smooth(-d / 42.0) + 0.3 * (n - 0.5) * smooth(-d / 20.0) } else { (0.22 - d * 0.013 - (d - 20.0).max(0.0) * 0.06 + 0.12 * (small - 0.5)).max(-2.4) };
            near(y + smooth((x - 120.0) / 110.0) * (24.0 + 14.0 * n), 6.0)
        }
        5 => {
            let d = (dx.abs() - TW - 1.0).max(0.0);
            let g = glade(5, x, z);
            let d2 = (d - 15.0 * g).max(0.0);
            t + if dx < 0.0 { smooth(d2 / 4.0) * 0.8 + d2 * 0.36 } else { -(d2 * 0.33) } + (n * 6.0 + small * 1.2 - 3.4) * smooth(d2 / 10.0)
        }
        6 => {
            let top = t + 2.4 * (n - 0.5) * smooth((dx.abs() - 4.0) / 8.0) + 0.5 * (small - 0.5) * smooth((dx.abs() - 3.0) / 3.0);
            let d = cliff_x(z) - x;
            if d > 0.0 { return top * (1.0 - smooth(d / 5.0)) + if d > 4.0 { -(d - 4.0) * 0.14 } else { 0.0 }.max(-2.4); }
            if x > 40.0 {
                let s = shore_x(z);
                let y = 1.5 + (top - 1.5) * (1.0 - smooth((x - 44.0) / 84.0));
                let e = x - s + 9.0;
                return if e > 0.0 { (y - e * 0.16 + 0.35 * (small - 0.5)).max(-2.4) } else { y };
            }
            top
        }
        7 => {
            let d = (x - river_x(z)).abs();
            let y = if d < 6.0 { -1.1 } else if d < 15.0 { -1.1 + 1.12 * smooth((d - 6.0) / 9.0) } else { 0.02 + 0.30 * smooth((d - 15.0) / 6.0) + 2.4 * smooth((d - 21.0) / 14.0) } + 0.14 * (small - 0.5);
            near(y + 0.5 * (n - 0.5) * smooth((d - 30.0) / 10.0) + smooth((x - 70.0) / 120.0) * (16.0 + 10.0 * n), 6.0)
        }
        _ => {
            let c = (x - creek_x(z)).abs() - creek_w(z);
            let land = t + (n - 0.5) * 3.0 * smooth((dx.abs() - 6.0) / 12.0) + 0.6 * (small - 0.5) + if dx < 0.0 { (-dx - 20.0).max(0.0) * 0.16 } else { (dx - 48.0).max(0.0) * 0.10 };
            let wide = smooth((z - 215.0) / 45.0);
            let bank = if c < 0.0 { -0.42 } else { -0.42 + 0.9 * smooth(c / (1.6 + 4.0 * wide)) };
            let y = bank + (land - bank) * smooth((c - 2.0 - 3.0 * wide) / 9.0);
            near(y, 5.0)
        }
    }
}

pub fn plan(k: usize) -> Vec<(f32, u8, Vec<Vec2>)> {
    // points beside the road: metres from its middle, and z
    let r = |v: &[(f32, f32)]| v.iter().map(|(d, z)| vec2(tx(k, *z) + d, *z)).collect::<Vec<_>>();
    let along = |f: &dyn Fn(f32) -> f32, z0: f32, z1: f32| { let n = ((z1 - z0) / 22.0) as i32; (0..=n).map(|i| { let z = z0 + (z1 - z0) * i as f32 / n as f32; vec2(f(z), z) }).collect::<Vec<_>>() };
    let link = |f: &dyn Fn(f32) -> f32, z: f32, s: f32| { let (a, b) = (tx(k, z) + s * TW, f(z)); vec![vec2(a, z), vec2(a + (b - a) * 0.35, z + 2.5), vec2(a + (b - a) * 0.7, z - 2.0), vec2(b, z)] };
    match k {
        3 => vec![
            (0.9, 0, r(&[(2.4, -330.0), (20.0, -312.0), (44.0, -272.0), (60.0, -215.0), (50.0, -160.0), (22.0, -125.0), (2.4, -108.0)])),
            (0.9, 0, r(&[(-2.4, -205.0), (-22.0, -190.0), (-50.0, -152.0), (-66.0, -92.0), (-56.0, -32.0), (-26.0, 0.0), (-2.4, 12.0)])),
            (0.9, 0, r(&[(2.4, 40.0), (24.0, 55.0), (52.0, 95.0), (60.0, 150.0), (44.0, 200.0), (20.0, 225.0), (2.4, 236.0)])),
            (0.9, 0, r(&[(-2.4, 170.0), (-26.0, 188.0), (-55.0, 232.0), (-58.0, 292.0), (-34.0, 335.0), (-2.4, 350.0)])),
        ],
        4 => { let f = |z: f32| lake_x(z) + 5.0; vec![
            (0.9, 0, along(&f, -340.0, 340.0)), (0.9, 0, link(&f, -300.0, -1.0)), (0.9, 0, link(&f, -90.0, -1.0)), (0.9, 0, link(&f, 110.0, -1.0)), (0.9, 0, link(&f, 310.0, -1.0)),
            (0.9, 0, r(&[(2.4, -240.0), (24.0, -225.0), (58.0, -180.0), (74.0, -110.0), (60.0, -40.0), (26.0, -5.0), (2.4, 8.0)])),
            (0.9, 0, r(&[(2.4, 80.0), (26.0, 95.0), (64.0, 140.0), (76.0, 205.0), (56.0, 262.0), (22.0, 290.0), (2.4, 300.0)])),
        ] }
        5 => vec![
            (0.8, 0, r(&[(-2.4, -330.0), (-15.0, -318.0), (-34.0, -290.0), (-48.0, -250.0), (-44.0, -205.0), (-24.0, -178.0), (-2.4, -168.0)])),
            (0.8, 0, r(&[(2.4, -110.0), (14.0, -98.0), (32.0, -70.0), (42.0, -30.0), (36.0, 10.0), (18.0, 40.0), (2.4, 52.0)])),
            (0.8, 0, r(&[(-2.4, -60.0), (-16.0, -48.0), (-36.0, -20.0), (-50.0, 25.0), (-44.0, 80.0), (-22.0, 112.0), (-2.4, 124.0)])),
            (0.8, 0, r(&[(2.4, 150.0), (16.0, 163.0), (36.0, 195.0), (44.0, 240.0), (30.0, 280.0), (2.4, 300.0)])),
            (0.8, 0, r(&[(-2.4, 210.0), (-16.0, 224.0), (-36.0, 258.0), (-40.0, 305.0), (-20.0, 345.0), (-2.4, 356.0)])),
        ],
        6 => { let f = |z: f32| cliff_x(z) + 3.4; let e = |z: f32| shore_x(z) - 13.0; vec![
            (0.8, 0, along(&f, -350.0, 350.0)), (0.8, 0, link(&f, -320.0, -1.0)), (0.8, 0, link(&f, -160.0, -1.0)), (0.8, 0, link(&f, 0.0, -1.0)), (0.8, 0, link(&f, 160.0, -1.0)), (0.8, 0, link(&f, 320.0, -1.0)),
            (0.8, 0, along(&e, -260.0, 260.0)), (0.8, 0, link(&e, -230.0, 1.0)), (0.8, 0, link(&e, 20.0, 1.0)), (0.8, 0, link(&e, 240.0, 1.0)),
        ] }
        7 => { let f = |z: f32| river_x(z) + 22.0; vec![
            (0.9, 0, along(&f, -340.0, 340.0)), (0.9, 0, link(&f, -300.0, -1.0)), (0.9, 0, link(&f, -80.0, -1.0)), (0.9, 0, link(&f, 100.0, -1.0)), (0.9, 0, link(&f, 310.0, -1.0)),
            (0.9, 0, r(&[(2.4, -260.0), (30.0, -245.0), (66.0, -205.0), (88.0, -140.0), (78.0, -70.0), (40.0, -30.0), (2.4, -15.0)])),
            (0.9, 0, r(&[(2.4, 60.0), (30.0, 76.0), (70.0, 120.0), (90.0, 185.0), (74.0, 245.0), (34.0, 280.0), (2.4, 292.0)])),
        ] }
        _ => { let f = |z: f32| creek_x(z) - creek_w(z) - 6.0; vec![
            (0.8, 0, along(&f, -330.0, 330.0)), (0.8, 0, link(&f, -290.0, 1.0)), (0.8, 0, link(&f, -40.0, 1.0)), (0.8, 0, link(&f, 170.0, 1.0)), (0.8, 0, link(&f, 320.0, 1.0)),
            (0.8, 0, r(&[(-2.4, -230.0), (-18.0, -216.0), (-42.0, -180.0), (-54.0, -125.0), (-44.0, -75.0), (-20.0, -48.0), (-2.4, -38.0)])),
            (0.8, 0, r(&[(-2.4, 50.0), (-18.0, 64.0), (-44.0, 100.0), (-56.0, 155.0), (-42.0, 208.0), (-18.0, 234.0), (-2.4, 245.0)])),
        ] }
    }
}

pub fn hab_of(k: usize, x: f32, z: f32, y: f32) -> Hab {
    match k {
        3 => if y < -0.35 { Hab::Lake } else if y < 0.50 { Hab::Wet } else if wood(k, x, z) > 0.50 { Hab::Edge } else { Hab::Grass },
        4 => if y < -0.32 { Hab::Lake } else if y < 0.45 { Hab::Wet } else if wood(k, x, z) > 0.56 { Hab::Edge } else { Hab::Grass },
        5 => if glade(5, x, z) > 0.4 || (x - tx(5, z)).abs() < TW + 1.5 { Hab::Edge } else { Hab::Forest },
        6 => if x < cliff_x(z) && x > cliff_x(z) - 27.0 { Hab::Cliff } else if y < -0.05 { Hab::Lake } else if x > 100.0 && x > shore_x(z) - 11.0 { Hab::Rocks } else if x < tx(6, z) - 3.0 { Hab::Cliff } else { Hab::Grass },
        7 => { let d = (x - river_x(z)).abs(); if d < 9.0 { Hab::Lake } else if d < 21.0 { Hab::Wet } else if x > 62.0 + 26.0 * (wood(k, x, z) - 0.5) { Hab::Forest } else if wood(k, x, z) > 0.57 { Hab::Edge } else { Hab::Grass } }
        _ => { let c = (x - creek_x(z)).abs() - creek_w(z); if c < 5.0 { if z > 235.0 { Hab::River } else { Hab::Stream } } else if glade(8, x, z) > 0.4 || (x - tx(8, z)).abs() < TW + 2.0 { Hab::Edge } else { Hab::Forest } }
    }
}

/// the habitats of a place
pub fn habs(k: usize) -> &'static [Hab] {
    match k { 3 => &[Hab::Wet, Hab::Grass, Hab::Edge, Hab::Lake], 4 => &[Hab::Lake, Hab::Wet, Hab::Grass, Hab::Edge], 5 => &[Hab::Forest, Hab::Edge], 6 => &[Hab::Cliff, Hab::Rocks, Hab::Lake], 7 => &[Hab::Lake, Hab::Wet, Hab::Grass, Hab::Edge, Hab::Forest], _ => &[Hab::Forest, Hab::Edge, Hab::Stream, Hab::River, Hab::Sky] }
}
struct Th { track: C3, grass: [C3; 3], bush: Option<C3>, flowers: bool, fern: bool, leaf: Option<C3> }
fn theme(k: usize) -> Th {
    match k {
        3 => Th { track: [0.80, 0.68, 0.50], grass: [[0.66, 0.74, 0.34], [0.76, 0.76, 0.40], [0.56, 0.70, 0.32]], bush: Some([0.46, 0.62, 0.28]), flowers: false, fern: false, leaf: Some([0.48, 0.63, 0.28]) },
        4 => Th { track: [0.80, 0.60, 0.42], grass: [[0.86, 0.76, 0.42], [0.80, 0.72, 0.38], [0.72, 0.72, 0.36]], bush: Some([0.54, 0.62, 0.30]), flowers: false, fern: false, leaf: Some([0.50, 0.60, 0.28]) },
        5 => Th { track: [0.62, 0.48, 0.35], grass: [[0.42, 0.66, 0.30], [0.50, 0.72, 0.32], [0.36, 0.60, 0.28]], bush: Some([0.26, 0.54, 0.26]), flowers: true, fern: true, leaf: Some([0.25, 0.52, 0.25]) },
        6 => Th { track: [0.66, 0.60, 0.46], grass: [[0.50, 0.70, 0.32], [0.60, 0.74, 0.36], [0.44, 0.64, 0.32]], bush: None, flowers: false, fern: false, leaf: None },
        7 => Th { track: [0.80, 0.82, 0.86], grass: [[0.80, 0.70, 0.46], [0.86, 0.78, 0.54], [0.72, 0.62, 0.42]], bush: None, flowers: false, fern: false, leaf: None },
        _ => Th { track: [0.72, 0.46, 0.32], grass: [[0.40, 0.68, 0.28], [0.50, 0.74, 0.30], [0.34, 0.60, 0.26]], bush: Some([0.24, 0.54, 0.24]), flowers: true, fern: true, leaf: Some([0.22, 0.50, 0.24]) },
    }
}

// ---------- plants of these countries ----------
/// flat crown on a forked trunk
fn acacia(m: &mut Mesh, r: &mut Rng, p: Vec3, h: f32, bark: C3, leaf: C3, flat: f32, sub: u32) {
    m.wind = 0.0;
    let fork = p + vec3(r.r(-0.3, 0.3), h * 0.42, r.r(-0.3, 0.3));
    let t = 0.07 + h * 0.024;
    m.prism(p - Vec3::Y * 0.4, fork, t * 1.3, t * 0.85, 6, bark, true);
    let n = 3 + (r.u() % 2) as usize;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU + r.f() * 0.8;
        let o = vec3(a.cos(), 0.0, a.sin()) * h * r.r(0.22, 0.34);
        let e = fork + o + Vec3::Y * h * r.r(0.38, 0.50);
        m.prism(fork, e, t * 0.6, t * 0.25, 5, bark, true);
        m.wind = 0.08;
        let rr = h * r.r(0.24, 0.32);
        let sd = r.u();
        crown(m, e + Vec3::Y * 0.1, vec3(rr, rr * flat, rr), mulc(leaf, r.r(0.9, 1.1)), sub, sd);
        m.wind = 0.0;
    }
}
/// dark tree with snow on every layer
fn fir(m: &mut Mesh, r: &mut Rng, p: Vec3, h: f32) {
    m.wind = 0.0;
    m.prism(p - Vec3::Y * 0.3, p + Vec3::Y * h * 0.3, 0.05 + h * 0.018, 0.04 + h * 0.014, 6, [0.36, 0.28, 0.23], true);
    let n = 5;
    for i in 0..n {
        let f = i as f32 / n as f32;
        let y = h * (0.16 + 0.76 * f);
        let w = h * 0.23 * (1.0 - f * 0.86) * r.r(0.92, 1.08);
        let g = mulc([0.18, 0.36, 0.28], r.r(0.9, 1.12));
        m.prism(p + Vec3::Y * y, p + Vec3::Y * (y + h * 0.24), w, w * 0.10, 8, g, true);
        m.prism(p + Vec3::Y * (y + h * 0.055), p + Vec3::Y * (y + h * 0.245), w * 0.82, w * 0.08, 8, [0.94, 0.96, 1.0], true);
    }
    m.crowns.push((p + Vec3::Y * h * 0.36, vec3(h * 0.15, h * 0.22, h * 0.15)));
    m.crowns.push((p + Vec3::Y * h * 0.68, vec3(h * 0.08, h * 0.22, h * 0.08)));
}
/// white bark, no leaves in winter
fn birch(m: &mut Mesh, r: &mut Rng, p: Vec3, h: f32) -> Vec<(Vec3, Vec3)> {
    m.wind = 0.0;
    let bark: C3 = [0.90, 0.88, 0.84];
    let top = p + vec3(r.r(-0.5, 0.5), h, r.r(-0.5, 0.5));
    let t = 0.05 + h * 0.012;
    m.prism(p - Vec3::Y * 0.3, p.lerp(top, 0.55), t, t * 0.65, 6, bark, true);
    m.prism(p.lerp(top, 0.55), top, t * 0.65, 0.015, 5, mulc(bark, 0.92), true);
    for i in 0..4 { let q = p.lerp(top, 0.12 + 0.13 * i as f32); m.prism(q, q + Vec3::Y * 0.07, t * 1.04, t * 1.04, 6, [0.24, 0.22, 0.22], false); }
    let mut e = vec![];
    for i in 0..7 {
        let a = p.lerp(top, 0.34 + 0.085 * i as f32);
        let an = i as f32 * 2.4 + r.f();
        let l = h * r.r(0.14, 0.24) * (1.1 - i as f32 * 0.09);
        let d = vec3(an.cos(), r.r(0.35, 0.7), an.sin()).normalize();
        let b = a + d * l;
        m.prism(a, b, t * 0.32, 0.010, 4, [0.52, 0.42, 0.38], false);
        for s in [-1.0f32, 1.0] { let c = a.lerp(b, 0.55); m.prism(c, c + (d + vec3(-d.z, 0.3, d.x) * s * 0.8).normalize() * l * 0.45, t * 0.16, 0.007, 3, [0.50, 0.40, 0.37], false); }
        e.push((a.lerp(b, 0.72) + Vec3::Y * 0.016, d));
    }
    e
}

/// one tree with a free branch at middle height
fn branch(b: &mut Build, k: usize, p: Vec3, open: Vec3, i: i32) {
    let th = theme(k);
    let h = 2.6 + 1.9 * hash2(i, 77);
    let c: C3 = if k == 7 { [0.88, 0.86, 0.82] } else { [0.46, 0.36, 0.27] };
    let side = vec3(-open.z, 0.0, open.x) * if hash2(i, 78) < 0.5 { -1.0 } else { 1.0 };
    let (m, r) = b.b(p);
    m.wind = 0.0;
    m.prism(p - Vec3::Y * 0.3, p + open * 0.2 + Vec3::Y * (h + 3.0), 0.20, 0.10, 7, c, true);
    let a = p + open * 0.12 + Vec3::Y * h;
    let e = a + open * 0.9 + side * 2.3 + Vec3::Y * 0.35;
    m.prism(a, e, 0.075, 0.025, 6, mulc(c, 0.9), true);
    if let Some(l) = th.leaf { for q in 0..3 { let off = -open * 0.8 * q as f32 + Vec3::Y * (3.4 + 0.5 * q as f32) + side * (q as f32 - 1.0) * 1.2; let rr = r.r(1.5, 2.0); let sd = r.u(); let f = if k < 5 { 0.45 } else { 0.7 }; crown(m, p + Vec3::Y * h + off, vec3(rr, rr * f, rr), mulc(l, r.r(0.9, 1.1)), 1, sd); } }
    else { for q in 0..6 { let s = p + Vec3::Y * (h + 0.5 + q as f32 * 0.42); let an = q as f32 * 2.1; let d = vec3(an.cos(), 0.6, an.sin()); m.prism(s, s + d * 1.4, 0.035, 0.008, 4, [0.52, 0.42, 0.38], false); } }
    b.solid.push((p, 0.24, h + 3.0));
    let kind = ["branch", "bough", "branch", "low"][i as usize % 4];
    b.perch(kind, a.lerp(e, 0.62) + Vec3::Y * 0.048, open);
    b.perches.last_mut().unwrap().along = (e - a).normalize();
}
fn twig_bush(b: &mut Build, k: usize, o: Vec3, open: Vec3) {
    let sz = b.r.r(0.6, 0.95);
    let th = theme(k);
    let (m, r) = b.b(o);
    let top = if let Some(l) = th.bush { let sd = r.u(); m.wind = 0.03; crown(m, o + Vec3::Y * sz * 0.35, vec3(sz, sz * 0.62, sz), l, 1, sd); m.wind = 0.0; o + Vec3::Y * sz * 0.85 }
    else { for q in 0..7 { let an = q as f32 * 0.9; let d = vec3(an.cos() * 0.5, 1.0, an.sin() * 0.5).normalize(); m.prism(o, o + d * sz * 1.2, 0.02, 0.006, 3, [0.50, 0.40, 0.35], false); } o + Vec3::Y * sz * 0.6 };
    let e = top + open * 0.35 + Vec3::Y * 0.55;
    m.prism(top - Vec3::Y * 0.2, e, 0.018, 0.010, 4, [0.52, 0.40, 0.28], true);
    b.perch("shrub", top.lerp(e, 0.94) + Vec3::Y * 0.012, open);
}
fn dead(b: &mut Build, o: Vec3, h: f32, open: Vec3, kind: &'static str) {
    let (m, _) = b.b(o);
    let e = snag(m, o, h, open * (0.7 + h * 0.09) + vec3(0.0, 0.0, 0.3));
    b.solid.push((o, 0.10 + h * 0.018, h));
    b.perch(kind, e, open);
}
fn stone(b: &mut Build, k: usize, o: Vec3, sz: f32, open: Vec3) {
    let mut m = Mesh::new();
    m.vary = 0.05;
    let c: C3 = if k == 6 { [0.42, 0.40, 0.40] } else { [0.58, 0.55, 0.52] };
    let g = b.r.r(0.85, 1.08);
    let sn = k == 7;
    m.blob(o, vec3(sz, sz * 0.72, sz), 1, 0.22, b.r.u(), &|_, n| if sn && n.y > 0.45 { [0.95, 0.96, 1.0] } else { mulc(c, g * (0.86 + 0.14 * n.y)) });
    let y = top_of(&m, o.x, o.z).unwrap_or(o.y + sz * 0.6);
    b.big[cell(o.x, o.z)].add(&m, Mat4::IDENTITY);
    if sz > 0.5 { b.solid.push((o, sz * 0.8, sz * 0.5)); }
    b.perch("rock", vec3(o.x, y, o.z), open);
}

/// a tower of rock in the sea with ledges for the birds
fn stack(b: &mut Build, c: Vec2, top: f32, rad: f32, to: Vec3) {
    let n = 13;
    let p = vec3(c.x, 0.0, c.y);
    let a0 = to.z.atan2(to.x);
    for j in 0..n {
        let f = j as f32 / n as f32;
        let (y0, y1) = (-1.5 + (top + 1.5) * f, -1.5 + (top + 1.5) * (f + 1.0 / n as f32));
        let r0 = rad * (1.32 - 0.62 * f);
        let r1 = rad * (1.32 - 0.62 * (f + 1.0 / n as f32));
        let mut m = Mesh::new();
        m.vary = 0.07;
        let g = mulc([0.44, 0.42, 0.42], 0.86 + 0.26 * hash2(j, c.y as i32));
        m.prism(p + Vec3::Y * y0, p + Vec3::Y * y1, r0, r0 * 0.96, 9, g, true);
        // white from the birds on every step
        m.prism(p + Vec3::Y * (y1 - 0.02), p + Vec3::Y * (y1 + 0.03), r0 * 0.95, r0 * 0.93, 9, if j == n - 1 { [0.56, 0.68, 0.40] } else { [0.86, 0.85, 0.82] }, true);
        b.big[cell(p.x, p.z)].add(&m, Mat4::IDENTITY);
        b.solid.push((p, r0 * 0.94, y1));
        // only ledges that people on the cliff can see
        if y1 < ty(6, p.z) - 3.6 { continue; }
        let r_ = if j == n - 1 { r0 * 0.6 } else { (r0 * 0.92 + r1) * 0.5 + 0.02 };
        for q in -2..=2i32 {
            if hash2(j * 7 + q, c.y as i32 + 3) < 0.25 { continue; }
            let an = a0 + q as f32 * 0.42 + 0.12 * (j % 2) as f32;
            let at = p + vec3(an.cos() * r_, y1 + 0.03, an.sin() * r_);
            b.perch("ledge", at, vec3(an.cos(), 0.0, an.sin()));
        }
    }
}

/// a small wooden house to watch from
fn hide(b: &mut Build, k: usize, p: Vec3, yaw: f32) {
    let mut m = Mesh::new();
    let w: C3 = if k == 6 { [0.78, 0.76, 0.70] } else { [0.62, 0.46, 0.32] };
    m.boxm(vec3(0.0, 1.1, 0.0), vec3(1.6, 1.15, 2.3), w);
    m.boxm(vec3(1.62, 1.55, 0.0), vec3(0.03, 0.22, 1.9), [0.16, 0.14, 0.14]);
    let c = if k == 7 { [0.95, 0.96, 1.0] } else { [0.46, 0.34, 0.26] };
    m.boxm(vec3(0.1, 2.36, 0.0), vec3(1.95, 0.10, 2.6), c);
    b.big[cell(p.x, p.z)].add(&m, Mat4::from_translation(p) * Mat4::from_rotation_y(yaw));
    for s in [-1.3f32, 0.0, 1.3] { b.solid.push((p + Mat4::from_rotation_y(yaw).transform_vector3(vec3(0.0, 0.0, s)), 1.7, 2.5)); }
}

pub fn build(b: &mut Build, k: usize) -> (Vec<Vec3>, (Vec3, f32)) {
    let th = theme(k);
    // ---------- ground ----------
    let g = th.grass;
    b.ground(k, &|p, n| {
        let dx = (p.x - tx(k, p.z)).abs();
        let a = noise(p.x * 0.20, p.z * 0.20);
        let mix = mixc(g[0], g[1], a);
        match k {
            3 => if p.y < 0.02 { [0.42, 0.42, 0.30] } else if p.y < 0.45 { mixc([0.50, 0.46, 0.32], [0.52, 0.68, 0.32], smooth((p.y - 0.1) / 0.3)) } else { mixc(mix, [0.80, 0.70, 0.48], smooth((a - 0.55) / 0.3) * 0.7) },
            4 => if p.y < 0.5 { mixc([0.72, 0.66, 0.58], [0.88, 0.80, 0.68], smooth((p.y + 0.1) / 0.5)) } else { mixc(mix, [0.80, 0.62, 0.42], smooth((a - 0.62) / 0.3) * 0.6) },
            6 => {
                if n.y < 0.72 { return mulc([0.46, 0.44, 0.43], 0.80 + 0.4 * noise(p.y * 0.9, p.z * 0.25)); }
                if p.x > 100.0 && p.y < 1.4 { return mixc([0.42, 0.40, 0.38], [0.60, 0.56, 0.46], a); }
                // pink sea flowers in the grass at the edge
                if p.x < cliff_x(p.z) + 9.0 && a > 0.62 { return mixc(mix, [0.92, 0.62, 0.74], 0.45); }
                mix
            }
            7 => { let s: C3 = [0.93, 0.95, 0.99]; if p.y < 0.06 { [0.52, 0.50, 0.46] } else if p.y < 0.45 { mixc([0.78, 0.76, 0.70], s, a) } else { mixc(s, [0.84, 0.89, 0.97], smooth((a - 0.45) / 0.4)) } }
            _ => {
                if k == 8 && p.y < 0.35 { return mixc([0.50, 0.40, 0.29], [0.66, 0.54, 0.38], a); }
                if hab(k, p.x, p.z) == Hab::Edge { return mix; }
                mixc(mixc(g[2], [0.34, 0.50, 0.24], a), [0.40, 0.36, 0.24], smooth((dx - TW) / 9.0) * 0.55)
            }
        }
    });
    // ---------- road ----------
    let mut z = -450.0;
    while z < 450.0 {
        let (z1, w) = (z + 1.5, TW * (0.92 + 0.12 * noise(z * 0.5, 3.0)));
        let (x0, x1, y0, y1) = (tx(k, z), tx(k, z1), ty(k, z) + 0.05, ty(k, z1) + 0.05);
        let c = mulc(th.track, 0.94 + 0.10 * hash2(z as i32, 8));
        let m = &mut b.big[cell(x0, z + 0.7)];
        m.quad(vec3(x0 - w, y0, z), vec3(x1 - w, y1, z1), vec3(x1 + w, y1, z1), vec3(x0 + w, y0, z), c);
        for s in [-1.05f32, 1.05] { m.quad(vec3(x0 + s - 0.28, y0 + 0.012, z), vec3(x1 + s - 0.28, y1 + 0.012, z1), vec3(x1 + s + 0.28, y1 + 0.012, z1), vec3(x0 + s + 0.28, y0 + 0.012, z), mulc(c, 0.88)); }
        z += 1.5;
    }
    // ---------- water and far land ----------
    let far: C3 = match k { 3 => [0.62, 0.70, 0.36], 4 => [0.80, 0.70, 0.42], 6 => [0.5, 0.7, 0.35], 7 => [0.92, 0.94, 0.99], _ => [0.30, 0.50, 0.26] };
    match k {
        3 => water_sheet(&mut b.far, -308.0, 308.0, -462.0, 462.0, 0.0, 14.0, 0.05, &|x, z| mixc([0.50, 0.68, 0.66], [0.40, 0.60, 0.66], noise(x * 0.02, z * 0.02))),
        4 => water_sheet(&mut b.far, -900.0, 0.0, -900.0, 906.0, 0.0, 14.0, 0.08, &|x, z| mixc([0.66, 0.78, 0.76], [0.44, 0.66, 0.76], smooth((lake_x(z) - 20.0 - x) / 90.0))),
        6 => water_sheet(&mut b.far, -1200.0, 1200.0, -1200.0, 1200.0, 0.0, 20.0, 0.30, &|x, z| { let d = (cliff_x(z) - x).max(x - shore_x(z)); mixc([0.36, 0.66, 0.70], [0.16, 0.42, 0.58], smooth(d / 60.0)) }),
        7 => water_sheet(&mut b.far, -120.0, 0.0, -462.0, 462.0, 0.0, 10.0, 0.05, &|x, z| mixc([0.36, 0.56, 0.68], [0.50, 0.68, 0.78], smooth(((x - river_x(z)).abs() - 6.0) / 9.0))),
        8 => water_sheet(&mut b.far, -20.0, 90.0, -462.0, 462.0, 0.0, 6.0, 0.03, &|x, z| mixc([0.34, 0.50, 0.40], [0.44, 0.60, 0.50], noise(x * 0.05, z * 0.05))),
        _ => {}
    }
    if k != 6 && k != 5 {
        // the land goes on behind the edge of the map
        let y = |s: f32, x: f32| if k == 4 && x < 0.0 { -4.0 } else if k == 7 && s < 0.0 { 2.0 } else { 2.2 };
        for (x0, x1, z0, z1) in [(-1400.0f32, -299.0f32, -1400.0f32, 1400.0f32), (299.0, 1400.0, -1400.0, 1400.0), (-300.0, 300.0, -1400.0, -449.0), (-300.0, 300.0, 449.0, 1400.0)] {
            if k == 4 && x1 < -200.0 { continue; }
            let x0 = if k == 4 && x0 > -301.0 && x0 < 0.0 { -44.0 } else { x0 };
            let yy = if x0 > 200.0 && matches!(k, 4 | 7 | 8) { match k { 4 => 28.0, 7 => 18.0, _ => 20.0 } } else { y(z0, x1) };
            b.far.quad(vec3(x0, yy, z0), vec3(x0, yy, z1), vec3(x1, yy, z1), vec3(x1, yy, z0), far);
        }
    }
    let hills: &[(f32, f32, f32, f32, C3)] = match k {
        3 => &[(0.0, 900.0, 260.0, 26.0, [0.52, 0.62, 0.42]), (1.0, 980.0, 300.0, 34.0, [0.58, 0.66, 0.50])],
        4 => &[(0.3, 900.0, 320.0, 95.0, [0.60, 0.62, 0.40]), (1.2, 1100.0, 380.0, 150.0, [0.62, 0.66, 0.56])],
        5 => &[(0.0, 640.0, 270.0, 190.0, [0.30, 0.50, 0.33]), (0.4, 780.0, 330.0, 240.0, [0.36, 0.54, 0.44]), (0.9, 940.0, 380.0, 310.0, [0.46, 0.60, 0.60])],
        6 => &[],
        7 => &[(0.2, 860.0, 330.0, 90.0, [0.80, 0.86, 0.95]), (1.0, 1080.0, 380.0, 230.0, [0.90, 0.93, 1.0])],
        _ => &[(0.0, 700.0, 300.0, 150.0, [0.28, 0.48, 0.30]), (0.5, 900.0, 360.0, 260.0, [0.36, 0.54, 0.44])],
    };
    for (ring, (ph, dist, s, h, c)) in hills.iter().enumerate() {
        for i in 0..13 {
            let a = i as f32 / 13.0 * std::f32::consts::TAU + ph;
            let hh = h * (0.7 + 0.6 * hash2(i, ring as i32 + 60 + k as i32));
            // the lake is open to the west
            if k == 4 && a.cos() < -0.55 && ring == 0 { continue; }
            b.far.blob(vec3(a.cos() * dist, if k == 5 { 10.0 } else { -6.0 }, a.sin() * dist * 1.15), vec3(*s, hh, *s), 3, 0.10, (i * 7 + ring as i32) as u32, &|_, n| mulc(*c, 0.86 + 0.2 * n.y));
        }
    }
    if k == 6 { for (x, z, s, h) in [(1050.0f32, -700.0f32, 420.0f32, 60.0f32), (1100.0, 300.0, 460.0, 70.0), (-900.0, -1000.0, 300.0, 40.0)] { b.far.blob(vec3(x, -10.0, z), vec3(s, h, s * 1.4), 3, 0.08, s as u32, &|_, n| mulc([0.44, 0.56, 0.52], 0.86 + 0.2 * n.y)); } }

    // ---------- ways: surface ----------
    let lines: Vec<(f32, Vec<Vec3>)> = std::iter::once((TW, (-88..=88).map(|i| { let z = i as f32 * 5.0; vec3(tx(k, z), ty(k, z), z) }).collect::<Vec<_>>())).chain(ways(k).iter().map(|w: &Way| (w.w, w.p.clone()))).collect();
    for (wi, (w, p)) in lines.iter().enumerate().skip(1) {
        let n = p.len();
        let side = |i: usize| { let d = p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]; vec3(-d.z, 0.0, d.x).normalize_or_zero() };
        for i in 0..n - 1 {
            let (a, q, s0, s1) = (p[i], p[i + 1], side(i), side(i + 1));
            let c = mulc(th.track, 0.94 + 0.12 * hash2(i as i32, wi as i32 + 70));
            let e = |p: Vec3, s: Vec3, kk: f32| { let o = p + s * kk * *w * (0.86 + 0.2 * hash2((p.x * 3.0) as i32, (p.z * 3.0) as i32)); vec3(o.x, height(k, o.x, o.z).max(p.y) + 0.055, o.z) };
            let m = &mut b.big[cell((a.x + q.x) * 0.5, (a.z + q.z) * 0.5)];
            let u = Vec3::Y * 0.065;
            m.quad(e(a, s0, -1.0), e(q, s1, -1.0), q + u, a + u, c);
            m.quad(a + u, q + u, e(q, s1, 1.0), e(a, s0, 1.0), c);
        }
    }

    // ---------- trees ----------
    let count = match k { 3 => 2600, 4 => 1700, 5 => 9800, 6 => 0, 7 => 3600, _ => 9400 };
    for _ in 0..count {
        let (x, z) = (b.r.r(-294.0, 294.0), b.r.r(-444.0, 444.0));
        let dx = (x - tx(k, z)).abs();
        let wd = way_d(k, x, z);
        let h = hab(k, x, z);
        let y = height(k, x, z);
        if dx < TW + 2.6 || wd < 1.8 || matches!(h, Hab::Wet | Hab::Lake | Hab::River | Hab::Sand) || y < 0.35 { continue; }
        let near = dx.min(wd);
        let f = b.r.f();
        let p = vec3(x, y, z);
        let n0 = b.big[cell(x, z)].crowns.len();
        let sub = if near < 26.0 { 1 } else { 0 };
        let kk = b.r.f();
        let mut seat = true;
        match k {
            3 | 4 => {
                if h == Hab::Grass && f > if k == 3 { 0.05 } else { 0.06 } || h == Hab::Edge && f > if k == 3 { 0.30 } else { 0.24 } { continue; }
                if near < 6.0 && kk < 0.4 { continue; }
                let (m, r) = b.b(p);
                let yellow = k == 4 && y < 2.6;
                let hh = if yellow { r.r(8.0, 13.0) } else if k == 4 { r.r(4.5, 7.5) } else { r.r(4.0, 8.0) };
                let bark: C3 = if yellow { [0.80, 0.78, 0.40] } else { [0.42, 0.34, 0.28] };
                acacia(m, r, p, hh, bark, th.leaf.unwrap(), if k == 4 { 0.30 } else { 0.62 }, sub);
                b.solid.push((p, 0.14 + hh * 0.02, 3.0));
            }
            5 | 8 => {
                if h == Hab::Edge && f > 0.10 || near > 34.0 && f < 0.50 { continue; }
                if h == Hab::Stream && f > 0.35 { continue; }
                let (rad, hh) = {
                    let (m, r) = b.b(p);
                    if kk < 0.12 && dx > 7.0 && wd > 4.0 { let q = r.r(19.0, 27.0); giant(m, r, p, q, sub); (0.85, 15.0) }
                    else if kk < 0.26 && near < 40.0 { let q = r.r(2.6, 4.8); tree_fern(m, r, p, q); seat = false; (0.20, 2.4) }
                    else if k == 8 && kk < 0.40 && near < 60.0 { let q = r.r(5.0, 9.0); palm(m, r, p, q); seat = false; (0.22, 5.0) }
                    else { let q = r.r(7.0, 15.0); broadleaf(m, r, p, q, sub); (0.32, 4.0) }
                };
                b.solid.push((p, rad, hh));
            }
            _ => {
                if h == Hab::Grass && f > 0.02 || h == Hab::Edge && f > 0.26 || h == Hab::Forest && f > 0.62 { continue; }
                if kk < 0.45 && near > 4.0 { let (m, r) = b.b(p); let q = r.r(5.0, 12.0); fir(m, r, p, q); b.solid.push((p, 0.3, 4.0)); seat = false; }
                else {
                    let q = b.r.r(5.0, 10.0);
                    let e = { let (m, r) = b.b(p); birch(m, r, p, q) };
                    b.solid.push((p, 0.14, 5.0));
                    if near < 16.0 { for (i, (s, d)) in e.into_iter().enumerate() { if i % 3 == 0 && i < 6 { b.perch(if i == 0 { "branch" } else { "bough" }, s, vec3(d.x, 0.0, d.z).normalize_or(Vec3::X)); } } }
                    seat = false;
                }
            }
        }
        if seat && near < 14.0 && b.r.f() < 0.85 {
            let open = if dx < wd { vec3((tx(k, z) - x).signum(), 0.0, b.r.r(-0.4, 0.4)).normalize() } else { to_way(k, p) };
            if let Some((c, r)) = b.big[cell(x, z)].crowns[n0..].iter().copied().max_by(|a, c| a.0.dot(open).total_cmp(&c.0.dot(open))) {
                let kd = ["canopy", "branch", "bough", "branch"][(b.r.u() % 4) as usize];
                let up = b.r.r(-0.3, 0.3);
                b.twig(kd, c, r, open, up);
            }
        }
    }

    // ---------- small plants ----------
    let small = match k { 3 => 15000, 4 => 15000, 5 => 12000, 6 => 11000, 7 => 9000, _ => 12000 };
    for _ in 0..small {
        // near the ways, where people see them
        let (w, p) = &lines[if b.r.f() < 0.42 { 0 } else { 1 + (b.r.u() as usize) % (lines.len() - 1) }];
        let q = p[b.r.u() as usize % p.len()];
        let a = b.r.f() * std::f32::consts::TAU;
        let d = w + 0.4 + 17.0 * b.r.f() * b.r.f();
        let (x, z) = (q.x + a.cos() * d, q.z + a.sin() * d + b.r.r(-2.5, 2.5));
        if x.abs() > 296.0 || z.abs() > 446.0 || (x - tx(k, z)).abs() < TW + 0.2 || way_d(k, x, z) < 0.15 { continue; }
        let y = height(k, x, z);
        let h = hab(k, x, z);
        if y < -0.06 || h == Hab::Lake { continue; }
        let p = vec3(x, y, z);
        if b.perches.iter().rev().take(4).any(|q| q.pos.distance(p) < 0.8) { continue; }
        let f = b.r.f();
        let c = b.r.pick(&th.grass);
        match h {
            Hab::Wet | Hab::River => { let reed: C3 = if k == 7 { [0.84, 0.72, 0.46] } else { [0.58, 0.72, 0.34] }; if f < if k == 4 { 0.75 } else { 0.5 } { continue; } let (m, r) = b.s(p); let s = r.r(0.45, 1.0); tuft(m, r, p, s, reed); if f < 0.7 { tuft(m, r, p + vec3(0.3, 0.0, 0.2), s * 0.9, mulc(reed, 1.08)); } }
            Hab::Rocks => { if f < 0.12 { let sz = b.r.r(0.3, 0.9); let (m, r) = b.b(p); m.blob(p, vec3(sz, sz * 0.6, sz), 1, 0.22, r.u(), &|_, n| mulc([0.46, 0.44, 0.43], 0.86 + 0.16 * n.y)); } }
            Hab::Forest | Hab::Stream | Hab::Edge if th.fern => {
                let far = d > w + 2.0;
                if f < 0.10 && far && way_d(k, x, z) > 1.6 { let sz = b.r.r(0.6, 1.3); let fl = if b.r.f() < 0.35 { Some([0.95, 0.36, 0.50]) } else { None }; let m = &mut b.big[cell(x, z)]; bush(m, &mut b.r, p, sz, fl); }
                else if f < 0.24 && far && way_d(k, x, z) > 1.6 { let (m, r) = b.s(p); let s = r.r(1.4, 2.8); bigleaf(m, r, p, s); }
                else if f < 0.66 && h != Hab::Edge { let (m, r) = b.s(p); let s = r.r(0.5, 1.0); fern(m, r, p, s); }
                else { let (m, r) = b.s(p); let s = r.r(0.25, 0.65); tuft(m, r, p, s, c); }
            }
            _ => {
                if let (Some(l), true) = (th.bush, f < 0.05 && d > w + 2.5 && way_d(k, x, z) > 1.8) { let sz = b.r.r(0.6, 1.4); let (m, r) = b.b(p); let sd = r.u(); m.wind = 0.03; crown(m, p + Vec3::Y * sz * 0.35, vec3(sz, sz * 0.62, sz), mulc(l, r.r(0.9, 1.1)), 1, sd); m.wind = 0.0; }
                else if k == 6 && f < 0.12 && h == Hab::Cliff { let (m, r) = b.s(p); m.glow = 0.2; for _ in 0..4 { let o = p + vec3(r.r(-0.3, 0.3), 0.10, r.r(-0.3, 0.3)); m.blob(o, Vec3::splat(0.05), 0, 0.0, 1, &|_, _| [0.93, 0.56, 0.72]); } m.glow = 0.0; }
                else { if k == 7 && f < 0.45 { continue; } let (m, r) = b.s(p); let s = if k == 4 { r.r(0.4, 0.95) } else if k == 6 { r.r(0.14, 0.34) } else { r.r(0.3, 0.8) }; tuft(m, r, p, s, c); }
            }
        }
    }

    // ---------- seats beside every way ----------
    let ok = |o: Vec3| way_d(k, o.x, o.z) > 0.4 && (o.x - tx(k, o.z)).abs() > TW + 0.4 && o.x.abs() < 290.0 && o.z.abs() < 440.0;
    for (wi, (w, p)) in lines.iter().enumerate() {
        let n = p.len();
        let step = if wi == 0 { 1 } else { 2 };
        for i in (1..n - 1).step_by(step) {
            let d = p[i + 1] - p[i - 1];
            let s0 = vec3(-d.z, 0.0, d.x).normalize_or_zero();
            for s in [-1.0f32, 1.0] {
                let turn = (i / step) as i32 * 2 + (s > 0.0) as i32 + wi as i32 * 5;
                if hash2(turn, 90 + wi as i32) < 0.25 { continue; }
                let open = -s0 * s;
                let at = |m: f32| { let o = p[i] + s0 * s * (w + m); vec3(o.x, height(k, o.x, o.z), o.z) };
                // out to the water: where it is shallow, and where a bird can swim
                let (mut shallow, mut deep) = (None, None);
                let mut q = 1.0;
                while q < 32.0 { let o = at(q); if o.y > ty(k, o.z) + 3.0 { break; } if shallow.is_none() && (-0.26..0.0).contains(&o.y) && q + hash2(turn, 11) * 7.0 > 4.0 { shallow = Some(o); } if deep.is_none() && o.y < -0.48 && q > 3.0 + 14.0 * hash2(turn, 12) { deep = Some(o); } q += 0.7; }
                if let Some(o) = deep { if ok(o) && hab(k, o.x, o.z) == Hab::Lake { b.perch("swim", vec3(o.x, 0.0, o.z), open); } }
                if let Some(o) = shallow { if ok(o) && matches!(hab(k, o.x, o.z), Hab::Wet | Hab::Lake) { b.perch("wade", o, open); } }
                let h = { let o = at(3.0); hab(k, o.x, o.z) };
                let jit = 2.0 + 2.0 * hash2(turn, 5);
                match h {
                    Hab::Grass => match turn % 7 {
                        0 | 3 => { let o = at(jit + 1.0); if ok(o) { b.perch("ground", o, open); } }
                        1 if th.bush.is_some() || k == 7 => { let o = at(jit); if ok(o) { twig_bush(b, k, o, open); } }
                        2 if k != 6 => { let o = at(jit); if ok(o) { dead(b, o, 2.6 + hash2(turn, 6), open, "snag"); } }
                        4 => { let o = at(9.0 + 6.0 * hash2(turn, 7)); if ok(o) { b.perch("ground", o, open); } }
                        5 if k != 6 => { let o = at(11.0 + 6.0 * hash2(turn, 7)); if ok(o) && o.y > 0.5 { dead(b, o, 7.0 + 3.0 * hash2(turn, 8), open, "top"); } }
                        _ => { if wi == 0 && turn % 3 == 0 { let o = p[i] + s0 * s * (w - 0.5); b.perch("road", vec3(o.x, p[i].y + 0.06, o.z), open); } }
                    },
                    Hab::Edge => match turn % 8 {
                        0 | 5 => { let o = at(jit + 1.0); if ok(o) { branch(b, k, o, open, turn); } }
                        1 => { let o = at(jit); if ok(o) { twig_bush(b, k, o, open); } }
                        2 => { let o = at(jit); if ok(o) { b.perch("ground", o, open); } }
                        3 if th.flowers => { let o = at(2.3); if ok(o) { let e = { let (m, r) = b.b(o); flower_bush(m, r, o, 0.75, open) }; b.perch("flower", e, open); } }
                        4 => { let o = at(jit); if ok(o) { dead(b, o, 3.2, open, "snag"); } }
                        6 => { let o = at(10.0 + 5.0 * hash2(turn, 7)); if ok(o) && o.y > 0.5 { dead(b, o, 8.0 + 3.0 * hash2(turn, 8), open, "top"); } }
                        _ => { if th.flowers { let o = at(2.6); if ok(o) { let e = { let (m, r) = b.b(o); flower_bush(m, r, o, 0.8, open) }; b.perch("flower", e, open); } } else { let o = at(jit + 2.0); if ok(o) { b.perch("ground", o, open); } } }
                    },
                    Hab::Forest => match turn % 8 {
                        0 | 3 | 5 => { let o = at(jit + 1.0); if ok(o) { branch(b, k, o, open, turn); } }
                        1 => { let o = at(jit); if ok(o) { twig_bush(b, k, o, open); } }
                        2 | 6 => { let o = at(jit); if ok(o) { b.perch("ground", o, open); } }
                        4 if th.flowers => { let o = at(2.3); if ok(o) { let e = { let (m, r) = b.b(o); flower_bush(m, r, o, 0.75, open) }; b.perch("flower", e, open); } }
                        _ => { let o = at(jit); if ok(o) { dead(b, o, 3.8, open, "snag"); } }
                    },
                    Hab::Stream | Hab::River => {
                        // over the water of the creek
                        let wx = creek_x(p[i].z) + (p[i].x - creek_x(p[i].z)).signum() * (creek_w(p[i].z) + 0.9);
                        let o = vec3(wx, height(k, wx, p[i].z).max(0.0), p[i].z);
                        if (wx - p[i].x) * s0.x * s < 0.0 || !ok(o) { continue; }
                        match turn % 4 { 0 => branch(b, k, o, open, 3 + (turn / 4) * 4), 1 => dead(b, o, 2.2, open, "snag"), 2 => stone(b, k, o, 0.6, open), _ => twig_bush(b, k, o, open) }
                        if h == Hab::River { let o = vec3(o.x - (wx - p[i].x).signum() * 1.2, 0.0, o.z + 1.6); let o = vec3(o.x, height(k, o.x, o.z).max(0.02), o.z); b.perch("ground", o, open); }
                    }
                    Hab::Wet => match turn % 4 {
                        0 => { let o = at(jit); if ok(o) && o.y > -0.1 { twig_bush(b, k, o, open); } }
                        1 => { let o = at(jit + 1.0); if ok(o) { dead(b, vec3(o.x, o.y.max(-0.3), o.z), 2.6, open, "snag"); } }
                        2 => { let mut q = 1.2; while q < 14.0 { let o = at(q); if (0.02..0.40).contains(&o.y) && ok(o) { b.perch("ground", o, open); break; } q += 0.5; } }
                        _ => { let o = at(9.0 + 5.0 * hash2(turn, 7)); if ok(o) && k != 4 && o.y > -0.5 { dead(b, vec3(o.x, o.y.max(-0.5), o.z), 7.0 + 2.0 * hash2(turn, 8), open, "top"); } }
                    },
                    Hab::Cliff => { for q in 0..2 { let o = at(1.6 + 6.5 * hash2(turn, 20 + q)); if ok(o) && o.x > cliff_x(o.z) + 0.8 { b.perch("turf", o, open); } } }
                    Hab::Rocks => {
                        let o = at(1.6 + 5.0 * hash2(turn, 21));
                        if ok(o) { let z = 0.5 + 0.6 * hash2(turn, 22); if turn % 3 == 0 { b.perch("ground", vec3(o.x, o.y.max(0.02), o.z), open); } else { stone(b, k, vec3(o.x, o.y.max(-0.3), o.z), z, open); } }
                    }
                    _ => {}
                }
            }
        }
    }

    // ---------- only here ----------
    if k == 6 {
        // towers of rock along the cliff
        let mut z = -335.0;
        let mut i = 0;
        while z < 340.0 {
            let x = cliff_x(z) - 12.0 - 5.0 * hash2(i, 41);
            let top = ty(6, z) - 1.2 + 4.0 * hash2(i, 42);
            stack(b, vec2(x, z), top, 4.0 + 1.8 * hash2(i, 43), Vec3::X);
            z += 21.0 + 9.0 * hash2(i, 44);
            i += 1;
        }
        // the holes of the puffins
        for q in b.perches.iter().filter(|q| q.kind == "turf").map(|q| (q.pos, q.open)).collect::<Vec<_>>() {
            if hash2((q.0.z * 10.0) as i32, 5) < 0.45 { continue; }
            let c = q.0 - q.1 * 0.7;
            let y = |x: f32, z: f32| height(6, x, z) + 0.03;
            let m = &mut b.small[cell(c.x, c.z)];
            for j in 0..6 { let (a0, a1) = (j as f32 * 1.047, (j + 1) as f32 * 1.047); let f = |a: f32, r: f32| { let (x, z) = (c.x + a.cos() * r, c.z + a.sin() * r); vec3(x, y(x, z), z) }; m.tri(vec3(c.x, y(c.x, c.z), c.z), f(a1, 0.17), f(a0, 0.17), [0.14, 0.10, 0.08]); m.quad(f(a0, 0.17), f(a1, 0.17), f(a1, 0.26), f(a0, 0.26), [0.52, 0.40, 0.28]); }
        }
        // a white lighthouse
        let p = vec3(tx(6, 60.0) + 17.0, 0.0, 60.0);
        let p = vec3(p.x, height(6, p.x, p.z), p.z);
        let (m, _) = b.b(p);
        m.prism(p - Vec3::Y, p + Vec3::Y * 11.0, 2.0, 1.45, 12, [0.97, 0.96, 0.92], true);
        m.prism(p + Vec3::Y * 11.0, p + Vec3::Y * 11.35, 1.9, 1.9, 12, [0.30, 0.32, 0.36], true);
        m.prism(p + Vec3::Y * 11.35, p + Vec3::Y * 12.9, 1.0, 1.0, 10, [0.98, 0.86, 0.46], true);
        m.prism(p + Vec3::Y * 12.9, p + Vec3::Y * 13.9, 1.2, 0.1, 10, [0.30, 0.32, 0.36], true);
        b.solid.push((p, 2.1, 13.0));
    }
    if k == 8 { for (x, z) in [(-60.0f32, -200.0f32), (40.0, 60.0), (30.0, 300.0), (-30.0, 360.0), (60.0, -330.0)] { b.perch("soar", vec3(x, 42.0, z), Vec3::X); } }
    let sz = -20.0;
    let q = vec3(tx(k, sz + 9.0) + TW + 4.2, 0.0, sz + 9.0);
    let q = vec3(q.x, height(k, q.x, q.z), q.z);
    if way_d(k, q.x, q.z) > 3.0 { hide(b, k, q, 3.14); }
    (lines[0].1.clone(), (vec3(tx(k, sz), ty(k, sz), sz), 0.0))
}
