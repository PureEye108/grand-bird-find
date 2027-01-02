//! Life in the towns: people with pointed hats, market, cafes, flowers in Hoi An; the beach and the river side of Da Nang.
//! All figures and buildings are our own simple designs.
use crate::hoian::{houses, lantern, west, CANAL, K, LANE, PORT};
use crate::land::{height, way_d};
use crate::mesh::*;
use crate::place::*;
use crate::wild::{tx, TW};
use crate::world::*;
use macroquad::math::*;
use std::sync::OnceLock;

const SKIN: C3 = [0.86, 0.64, 0.48];
const HAIR: C3 = [0.15, 0.11, 0.10];
const STRAW: C3 = [0.95, 0.87, 0.64];

fn head(m: &mut Mesh, c: Vec3, hat: u8) {
    m.blob(c, vec3(0.125, 0.145, 0.125), 1, 0.0, 1, &|_, n| if n.x < -0.25 || n.y > 0.45 { HAIR } else { SKIN });
    for s in [-1.0f32, 1.0] { m.blob(c + vec3(0.115, 0.012, 0.046 * s), Vec3::splat(0.015), 0, 0.0, 1, &|_, _| [0.10, 0.08, 0.08]); }
    match hat { 1 => m.prism(c + Vec3::Y * 0.055, c + Vec3::Y * 0.27, 0.30, 0.01, 10, STRAW, true), 2 => { m.prism(c + Vec3::Y * 0.07, c + Vec3::Y * 0.09, 0.24, 0.24, 10, [0.92, 0.90, 0.84], true); m.prism(c + Vec3::Y * 0.09, c + Vec3::Y * 0.20, 0.13, 0.11, 8, [0.92, 0.90, 0.84], true); } _ => { m.prism(c + vec3(-0.10, 0.02, 0.0), c + vec3(-0.15, -0.20, 0.0), 0.06, 0.03, 5, HAIR, true); } }
}
/// somebody who stands or walks, feet at the origin, looks to +x. 0 long dress (ao dai), 1 with a carrying pole, 2 visitor, 3 child with a school bag
pub fn walker(k: usize, c: C3) -> Mesh {
    let mut m = Mesh::new();
    m.vary = 0.02;
    let leg = |m: &mut Mesh, col: C3, h: f32| for s in [-1.0f32, 1.0] { m.prism(vec3(0.06 * s, 0.06, 0.075 * s), vec3(0.0, h, 0.07 * s), 0.055, 0.075, 6, col, true); m.boxm(vec3(0.06 * s + 0.035, 0.03, 0.075 * s), vec3(0.085, 0.03, 0.04), [0.30, 0.24, 0.22]); };
    match k {
        0 => {
            leg(&mut m, [0.96, 0.95, 0.92], 0.72);
            // the long dress: narrow at the waist, two free panels
            m.prism(vec3(0.0, 0.74, 0.0), vec3(0.0, 1.16, 0.0), 0.145, 0.135, 8, c, true);
            for s in [-1.0f32, 1.0] { m.two(vec3(0.10 * s, 0.80, -0.13), vec3(0.10 * s, 0.80, 0.13), vec3(0.18 * s, 0.20, 0.13), c); m.two(vec3(0.10 * s, 0.80, -0.13), vec3(0.18 * s, 0.20, 0.13), vec3(0.18 * s, 0.20, -0.13), mulc(c, 0.95)); m.prism(vec3(0.0, 1.12, 0.14 * s), vec3(0.06, 0.78, 0.19 * s), 0.042, 0.035, 5, c, true); m.blob(vec3(0.07, 0.75, 0.19 * s), Vec3::splat(0.035), 0, 0.0, 1, &|_, _| SKIN); }
            head(&mut m, vec3(0.01, 1.33, 0.0), 1);
        }
        1 => {
            leg(&mut m, [0.22, 0.22, 0.28], 0.70);
            m.prism(vec3(0.0, 0.66, 0.0), vec3(0.04, 1.14, 0.0), 0.165, 0.14, 8, c, true);
            head(&mut m, vec3(0.07, 1.31, 0.0), 1);
            // pole over the shoulder and two baskets with fruit
            m.prism(vec3(-0.95, 1.10, 0.13), vec3(0.0, 1.20, 0.13), 0.022, 0.026, 5, [0.74, 0.56, 0.34], true);
            m.prism(vec3(0.0, 1.20, 0.13), vec3(0.95, 1.10, 0.13), 0.026, 0.022, 5, [0.74, 0.56, 0.34], true);
            m.prism(vec3(0.02, 1.08, 0.15), vec3(0.32, 1.15, 0.13), 0.042, 0.034, 5, c, true);
            for (x, f) in [(-0.92f32, [0.96, 0.62, 0.18]), (0.92, [0.44, 0.72, 0.28])] {
                for a in 0..3 { let q = a as f32 * 2.09; m.prism(vec3(x, 1.10, 0.13), vec3(x + 0.22 * q.cos(), 0.42, 0.13 + 0.22 * q.sin()), 0.006, 0.006, 3, [0.60, 0.46, 0.30], false); }
                m.prism(vec3(x, 0.26, 0.13), vec3(x, 0.42, 0.13), 0.17, 0.25, 9, [0.72, 0.54, 0.32], true);
                for a in 0..6 { let q = a as f32 * 1.05; m.blob(vec3(x + 0.13 * q.cos(), 0.46, 0.13 + 0.13 * q.sin()), Vec3::splat(0.07), 0, 0.0, a, &|_, _| f); }
            }
        }
        2 => {
            leg(&mut m, [0.52, 0.48, 0.40], 0.76);
            m.prism(vec3(0.0, 0.72, 0.0), vec3(0.0, 1.24, 0.0), 0.165, 0.15, 8, c, true);
            for s in [-1.0f32, 1.0] { m.prism(vec3(0.0, 1.20, 0.16 * s), vec3(0.05, 0.84, 0.22 * s), 0.046, 0.038, 5, mulc(c, 0.93), true); }
            m.boxm(vec3(-0.20, 1.0, 0.0), vec3(0.09, 0.19, 0.13), [0.30, 0.44, 0.52]);
            head(&mut m, vec3(0.01, 1.42, 0.0), 2);
        }
        _ => {
            leg(&mut m, [0.24, 0.30, 0.46], 0.48);
            m.prism(vec3(0.0, 0.46, 0.0), vec3(0.0, 0.80, 0.0), 0.125, 0.11, 7, [0.97, 0.97, 0.95], true);
            m.boxm(vec3(-0.15, 0.64, 0.0), vec3(0.08, 0.15, 0.11), c);
            m.two(vec3(0.115, 0.78, -0.05), vec3(0.115, 0.78, 0.05), vec3(0.14, 0.58, 0.0), [0.90, 0.20, 0.18]);
            head(&mut m, vec3(0.01, 0.95, 0.0), 0);
        }
    }
    m
}
/// wheel with spokes, axis along z
fn wheel(m: &mut Mesh, c: Vec3, r: f32) { let n = 12; for i in 0..n { let p = |i: i32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; c + vec3(a.cos() * r, a.sin() * r, 0.0) }; m.prism(p(i), p(i + 1), 0.018, 0.018, 4, [0.16, 0.16, 0.18], false); if i % 3 == 0 { m.prism(c, p(i), 0.007, 0.007, 3, [0.70, 0.72, 0.74], false); } } }
/// cyclo with a driver behind and a guest in front; or a woman on a bicycle
pub fn rider(k: usize) -> Mesh {
    let mut m = Mesh::new();
    m.vary = 0.02;
    let bar: C3 = [0.20, 0.42, 0.62];
    if k == 0 {
        for s in [-1.0f32, 1.0] { wheel(&mut m, vec3(0.72, 0.33, 0.46 * s), 0.33); }
        wheel(&mut m, vec3(-0.85, 0.33, 0.0), 0.33);
        m.boxm(vec3(0.66, 0.52, 0.0), vec3(0.34, 0.05, 0.40), [0.78, 0.22, 0.20]);
        m.boxm(vec3(0.34, 0.80, 0.0), vec3(0.05, 0.30, 0.40), [0.78, 0.22, 0.20]);
        for s in [-1.0f32, 1.0] { m.boxm(vec3(0.66, 0.70, 0.42 * s), vec3(0.34, 0.03, 0.03), [0.96, 0.80, 0.40]); m.prism(vec3(0.34, 0.6, 0.38 * s), vec3(0.34, 1.52, 0.38 * s), 0.015, 0.015, 4, bar, false); m.prism(vec3(0.98, 0.5, 0.38 * s), vec3(0.98, 1.46, 0.38 * s), 0.015, 0.015, 4, bar, false); }
        m.quad(vec3(0.28, 1.54, -0.44), vec3(0.28, 1.54, 0.44), vec3(1.06, 1.46, 0.44), vec3(1.06, 1.46, -0.44), [0.96, 0.78, 0.30]); m.quad(vec3(0.28, 1.53, 0.44), vec3(0.28, 1.53, -0.44), vec3(1.06, 1.45, -0.44), vec3(1.06, 1.45, 0.44), [0.86, 0.64, 0.24]);
        m.prism(vec3(0.34, 0.48, 0.0), vec3(-0.85, 0.34, 0.0), 0.03, 0.03, 5, bar, false); m.prism(vec3(-0.62, 0.36, 0.0), vec3(-0.55, 0.92, 0.0), 0.025, 0.025, 5, bar, false); m.boxm(vec3(-0.56, 0.95, 0.0), vec3(0.13, 0.03, 0.08), [0.20, 0.16, 0.14]);
        crate::hoian::sitter(&mut m, vec3(0.50, 0.58, 0.0), [0.96, 0.62, 0.66], false);
        crate::hoian::sitter(&mut m, vec3(-0.56, 0.98, 0.0), [0.46, 0.56, 0.44], true);
    } else {
        for x in [-0.52f32, 0.52] { wheel(&mut m, vec3(x, 0.32, 0.0), 0.32); }
        for (a, b) in [(vec3(-0.52, 0.32, 0.0), vec3(-0.06, 0.30, 0.0)), (vec3(-0.06, 0.30, 0.0), vec3(0.40, 0.76, 0.0)), (vec3(-0.06, 0.30, 0.0), vec3(-0.20, 0.80, 0.0)), (vec3(0.52, 0.32, 0.0), vec3(0.38, 0.92, 0.0)), (vec3(0.30, 0.92, -0.22), vec3(0.30, 0.92, 0.22))] { m.prism(a, b, 0.020, 0.020, 5, bar, false); }
        m.boxm(vec3(0.60, 0.80, 0.0), vec3(0.13, 0.10, 0.15), [0.74, 0.56, 0.34]);
        for i in 0..5 { m.blob(vec3(0.54 + 0.05 * (i % 3) as f32, 0.94, -0.08 + 0.045 * i as f32), Vec3::splat(0.06), 0, 0.0, i, &|_, _| [[0.94, 0.30, 0.50], [0.98, 0.82, 0.26], [0.96, 0.96, 0.92]][i as usize % 3]); }
        crate::hoian::sitter(&mut m, vec3(-0.20, 0.82, 0.0), [0.95, 0.95, 0.93], true);
    }
    m
}
/// the meshes of everybody who moves through the streets
pub const KINDS: usize = 8;
pub fn folk_mesh(k: usize) -> Mesh { match k { 0 => walker(0, [0.97, 0.96, 0.94]), 1 => walker(0, [0.66, 0.34, 0.58]), 2 => walker(1, [0.50, 0.40, 0.52]), 3 => walker(2, [0.34, 0.62, 0.72]), 4 => walker(3, [0.90, 0.42, 0.24]), 5 => rider(0), 6 => rider(1), _ => walker(0, [0.34, 0.60, 0.66]) } }
/// the ways of these people: points every 2 m. Hoi An: quay, road, second street. Da Nang: beach walk, river walk
pub fn lines(kind: usize) -> &'static [Vec<Vec3>] {
    static L: OnceLock<[Vec<Vec<Vec3>>; 2]> = OnceLock::new();
    let l = L.get_or_init(|| {
        let go = |k: usize, f: &dyn Fn(f32) -> f32, a: f32, b: f32| (0..=((b - a) / 2.0) as i32).map(|i| { let z = a + 2.0 * i as f32; let x = f(z); vec3(x, height(k, x, z) + 0.07, z) }).collect::<Vec<_>>();
        [vec![go(K, &|z| west(z) + 3.0, -312.0, -112.0), go(K, &|z| tx(K, z) + 1.2, -322.0, -106.0), go(K, &|z| tx(K, z) + LANE, -252.0, -118.0)], vec![go(1, &|_| 26.5, -380.0, 380.0), go(1, &|_| -71.3, -260.0, 120.0)]]
    });
    match kind { 9 => &l[0], 1 => &l[1], _ => &[] }
}
/// place and direction of one of them: [line, metres along it, speed with sign, kind, metres beside the middle]
pub fn folk_at(kind: usize, f: &[f32; 5]) -> (Vec3, Vec3) {
    let l = &lines(kind)[f[0] as usize];
    let s = (f[1] / 2.0).clamp(0.0, l.len() as f32 - 1.01);
    let i = s as usize;
    let d = (l[i + 1] - l[i]).normalize_or(Vec3::Z) * f[2].signum();
    (l[i].lerp(l[i + 1], s.fract()) + vec3(-d.z, 0.0, d.x) * f[4], vec3(d.x, 0.0, d.z).normalize_or(Vec3::Z))
}
pub fn folk(kind: usize) -> Vec<[f32; 5]> {
    let n = match kind { 9 => 26, 1 => 20, _ => return vec![] };
    (0..n).map(|i| {
        let l = (i % lines(kind).len()) as f32;
        let len = lines(kind)[l as usize].len() as f32 * 2.0;
        let k = if kind == 9 { [0.0, 5.0, 2.0, 1.0, 3.0, 0.0, 6.0, 2.0, 7.0, 4.0, 3.0][i % 11] } else { [3.0, 6.0, 2.0, 3.0, 4.0, 6.0, 0.0][i % 7] };
        let v = if k == 5.0 { 1.9 } else if k == 6.0 { 2.6 } else { 0.85 + 0.25 * hash2(i as i32, 5) };
        [l, len * hash2(i as i32, 7), if i % 2 == 0 { v } else { -v }, k, if k > 4.5 && k < 6.5 { 0.5 } else { 0.55 + 0.5 * hash2(i as i32, 9) }]
    }).collect()
}

fn put(b: &mut Build, m: &Mesh, p: Vec3, yaw: f32) { b.big[cell(p.x, p.z)].add(m, Mat4::from_translation(p) * Mat4::from_rotation_y(yaw)); }
fn parasol(m: &mut Mesh, p: Vec3, r: f32, h: f32, c: C3) { m.prism(p, p + Vec3::Y * (h + 0.30), 0.03, 0.025, 5, [0.80, 0.74, 0.62], true); let n = 8; for i in 0..n { let a = |i: usize| { let q = i as f32 / n as f32 * std::f32::consts::TAU; p + vec3(q.cos() * r, h - 0.10, q.sin() * r) }; m.two(a(i), a(i + 1), p + Vec3::Y * (h + 0.38), if i % 2 == 0 { c } else { [0.98, 0.95, 0.86] }); } }
/// table with fruit, soup or paper lanterns under a parasol; a seller behind it
fn stall(b: &mut Build, p: Vec3, yaw: f32, k: usize) {
    let mut m = Mesh::new();
    m.vary = 0.03;
    m.boxm(vec3(0.0, 0.66, 0.0), vec3(0.45, 0.04, 0.95), [0.66, 0.46, 0.30]);
    for (x, z) in [(-0.38f32, -0.86f32), (0.38, -0.86), (0.38, 0.86), (-0.38, 0.86)] { m.boxm(vec3(x, 0.33, z), vec3(0.03, 0.33, 0.03), [0.48, 0.33, 0.22]); }
    let cols: [C3; 5] = [[0.96, 0.60, 0.16], [0.88, 0.22, 0.22], [0.46, 0.72, 0.28], [0.98, 0.84, 0.30], [0.70, 0.34, 0.60]];
    if k % 3 < 2 {
        for i in 0..5 { let z = -0.74 + 0.37 * i as f32; m.prism(vec3(0.0, 0.70, z), vec3(0.0, 0.80, z), 0.14, 0.18, 8, [0.72, 0.54, 0.32], true); for j in 0..7 { let a = j as f32 * 1.05; let r = if j == 6 { 0.0 } else { 0.10 }; m.blob(vec3(a.cos() * r, 0.84 + if j == 6 { 0.06 } else { 0.0 }, z + a.sin() * r), Vec3::splat(0.062), 0, 0.0, j, &|_, _| cols[(i + k) % 5]); } }
        parasol(&mut m, vec3(-0.25, 0.0, 0.0), 1.5, 2.15, cols[(k + 1) % 5]);
    } else {
        // a frame full of lanterns
        let mut r = Rng(7 + k as u32);
        for z in [-0.95f32, 0.95] { m.prism(vec3(0.0, 0.0, z), vec3(0.0, 2.35, z), 0.035, 0.03, 5, [0.44, 0.30, 0.20], true); }
        for y in [1.45f32, 2.3] { m.prism(vec3(0.0, y, -0.95), vec3(0.0, y, 0.95), 0.02, 0.02, 4, [0.44, 0.30, 0.20], false); for i in 0..5 { lantern(&mut m, &mut r, vec3(0.0, y - 0.34, -0.76 + 0.38 * i as f32), 0.155); } }
    }
    m.add(&walker(0, cols[(k + 3) % 5]), Mat4::from_translation(vec3(-0.85, 0.0, 0.2)));
    put(b, &m, p, yaw);
    b.solid.push((p, 1.05, 1.0));
}
/// low table with small stools, as in the street cafes
fn cafe(b: &mut Build, p: Vec3, yaw: f32, k: usize) {
    let mut m = Mesh::new();
    m.vary = 0.02;
    let c: C3 = [[0.86, 0.24, 0.22], [0.24, 0.48, 0.76], [0.96, 0.76, 0.24]][k % 3];
    m.boxm(vec3(0.0, 0.44, 0.0), vec3(0.34, 0.03, 0.34), c);
    for (x, z) in [(-0.26f32, -0.26f32), (0.26, -0.26), (0.26, 0.26), (-0.26, 0.26)] { m.boxm(vec3(x, 0.21, z), vec3(0.025, 0.21, 0.025), mulc(c, 0.8)); }
    for (i, (x, z)) in [(0.72f32, 0.0f32), (-0.72, 0.0), (0.0, 0.72), (0.0, -0.72)].into_iter().enumerate() { m.prism(vec3(x, 0.0, z), vec3(x, 0.28, z), 0.17, 0.14, 7, mulc(c, 0.92), true); if (i + k) % 2 == 0 { let mut q = Mesh::new(); crate::hoian::sitter(&mut q, Vec3::ZERO, [[0.95, 0.92, 0.86], [0.44, 0.66, 0.56], [0.92, 0.60, 0.44]][(i + k) % 3], k % 2 == 0); m.add(&q, Mat4::from_translation(vec3(x, 0.30, z)) * Mat4::from_rotation_y((z).atan2(-x))); } }
    for (x, z) in [(0.12f32, 0.10f32), (-0.12, -0.08)] { m.prism(vec3(x, 0.47, z), vec3(x, 0.58, z), 0.035, 0.045, 6, [0.96, 0.95, 0.90], true); }
    parasol(&mut m, Vec3::ZERO, 1.35, 2.1, c);
    put(b, &m, p, yaw);
    b.solid.push((p, 0.95, 1.0));
}
/// pink paper flowers that climb over a wall: from the ground up and along the roof
fn climber(b: &mut Build, p: Vec3, out: Vec3, h: f32, w: f32, c: C3) {
    let side = vec3(-out.z, 0.0, out.x);
    let (m, r) = b.b(p);
    m.wind = 0.0;
    m.prism(p, p + Vec3::Y * h, 0.06, 0.04, 5, [0.46, 0.34, 0.26], true);
    m.wind = 0.03;
for i in 0..15 {
        let t = i as f32 / 14.0;
        let o = p + Vec3::Y * (h * (0.40 + 0.62 * t.min(0.75))) + side * ((t - 0.35) * w * 1.5 + r.r(-0.3, 0.3)) + out * r.r(0.0, 0.22);
        let s = r.r(0.22, 0.36);
        let sd = r.u();
        m.blob(o, vec3(s, s * 0.8, s), 1, 0.35, sd, &|_, _| [0.30, 0.52, 0.24]);
        m.glow = 0.25;
        for _ in 0..16 {
            let n = vec3(r.r(-1.0, 1.0), r.r(-0.5, 1.0), r.r(-1.0, 1.0)).normalize_or(Vec3::Y);
            let q = o + n * s * r.r(0.85, 1.25);
            let (a, e) = (n.cross(Vec3::Y).normalize_or(Vec3::X), n.cross(Vec3::X).normalize_or(Vec3::Z));
            let z = r.r(0.06, 0.105);
            m.two(q + a * z, q + e * z + n * 0.05, q - a * z - e * z * 0.6, mulc(c, r.r(0.86, 1.10)));
        }
        m.glow = 0.0;
    }
    m.wind = 0.0;
}
/// a gate like those of the old assembly halls: three doors, three roofs
fn gate(b: &mut Build, p: Vec3) {
    let (m, r) = b.b(p);
    m.wind = 0.0;
    let (rose, cream, tile, gold): (C3, C3, C3, C3) = ([0.90, 0.46, 0.40], [0.98, 0.88, 0.66], [0.28, 0.54, 0.46], [0.98, 0.78, 0.28]);
    for (z, h) in [(-3.1f32, 3.3f32), (-1.35, 4.3), (1.35, 4.3), (3.1, 3.3)] { m.boxm(p + vec3(0.0, h * 0.5, z), vec3(0.34, h * 0.5, 0.36), rose); m.boxm(p + vec3(0.0, h - 0.1, z), vec3(0.42, 0.09, 0.44), cream); m.boxm(p + vec3(-0.36, h * 0.45, z), vec3(0.02, h * 0.28, 0.17), cream);  }
    m.boxm(p + vec3(0.0, 3.55, 0.0), vec3(0.26, 0.45, 1.1), cream);
    m.boxm(p + vec3(-0.28, 3.55, 0.0), vec3(0.02, 0.28, 0.8), [0.78, 0.20, 0.18]);
    for z in [-2.2f32, 2.2] { m.boxm(p + vec3(0.0, 2.75, z), vec3(0.24, 0.30, 0.60), cream); }
    for (z, y, w) in [(0.0f32, 4.5f32, 2.3f32), (-2.5, 3.4, 1.25), (2.5, 3.4, 1.25)] {
        let n = 6;
        for s in [-1.0f32, 1.0] { for i in 0..n { let f = |i: i32| -w + 2.0 * w * i as f32 / n as f32; let up = |v: f32| 0.38 * (v / w).abs().powi(3); let (u, v) = (f(i), f(i + 1)); let q = |x: f32, y0: f32, z0: f32| p + vec3(x, y + y0, z + z0); m.two(q(0.95 * s, up(u), u), q(0.95 * s, up(v), v), q(0.0, 0.62 + up(v), v), mulc(tile, 0.94 + 0.10 * (i % 2) as f32)); m.two(q(0.95 * s, up(u), u), q(0.0, 0.62 + up(v), v), q(0.0, 0.62 + up(u), u), mulc(tile, 0.94 + 0.10 * (i % 2) as f32)); if s > 0.0 { m.prism(q(0.0, 0.66 + up(u), u), q(0.0, 0.66 + up(v), v), 0.09, 0.09, 5, gold, false); } } }
    }
    m.blob(p + vec3(0.0, 5.45, 0.0), Vec3::splat(0.24), 1, 0.0, 1, &|_, _| gold);
    for z in [-2.25f32, 2.25] { lantern(m, r, p + vec3(-0.5, 2.1, z), 0.26); }
    for z in [-3.1f32, -1.35, 1.35, 3.1] { b.solid.push((p + Vec3::Z * z, 0.5, 4.0)); }
}

/// what makes a street of Hoi An
pub fn hoian(b: &mut Build) {
    let at = |x: f32, z: f32| vec3(x, height(K, x, z) + 0.02, z);
    // along the quay: cafes, sellers, strings of lanterns to the houses
    let mut z = -308.0;
    let mut i = 0usize;
    while z < -118.0 {
        let free = (z - PORT).abs() > 11.0 && [-290.0f32, -228.0].iter().all(|q| (z - q).abs() > 4.0) && (z - CANAL).abs() > 14.0;
        if free { let p = at(west(z) + 5.15, z); match i % 3 { 0 => cafe(b, p, 0.0, i), 1 => stall(b, at(west(z) + 5.0, z), 3.14, i / 3), _ => { put(b, &walker([3, 2, 0][i / 3 % 3].min(3), [[0.94, 0.72, 0.30], [0.50, 0.70, 0.84], [0.96, 0.50, 0.56]][i / 3 % 3]), p, 3.0 + i as f32); } } }
        if free && i % 2 == 0 {
            let (a, e) = (vec3(west(z) + 1.0, 5.3, z + 2.4), vec3(west(z) + 6.2, 5.2, z + 2.0));
            let (m, r) = b.b(a);
            m.wind = 0.0;
            m.prism(vec3(a.x, 1.6, a.z), a + Vec3::Y * 0.1, 0.05, 0.04, 5, [0.36, 0.28, 0.22], true);
            let q = |t: f32| a.lerp(e, t) - Vec3::Y * 0.45 * (1.0 - (2.0 * t - 1.0).powi(2));
            for j in 0..6 { m.prism(q(j as f32 / 6.0), q((j + 1) as f32 / 6.0), 0.012, 0.012, 3, [0.20, 0.18, 0.18], false); }
            for j in 0..4 { let s = r.r(0.20, 0.28); lantern(m, r, q((j as f32 + 0.6) / 4.2) - Vec3::Y * s * 1.9, s); }
        }
        z += 6.2;
        i += 1;
    }
    // the second street is the market: sellers on both sides
    for i in 0..16usize {
        let z = -248.0 + 8.2 * i as f32;
        if [-187.0f32, -116.0].iter().any(|q| (z - q).abs() < 4.2) { continue; }
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        stall(b, at(tx(K, z) + LANE + s * 2.75, z), if s > 0.0 { 3.14 } else { 0.0 }, i);
    }
    gate(b, at(tx(K, -187.0) + LANE + 7.5, -187.0));
    // flowers on the walls, a small altar with incense, pots and parked bicycles at the houses
    for (i, &(c, w, d, h, s)) in houses().iter().enumerate() {
        let g = hash2(i as i32, 77);
        let col: C3 = if i % 4 == 0 { [0.98, 0.62, 0.24] } else if i % 7 == 1 { [0.97, 0.94, 0.96] } else { [0.93, 0.28, 0.56] };
        if g < 0.42 { climber(b, at(c.x + s * (d + 0.18), c.z + w * 0.86), Vec3::X * s, h.min(4.2), w, col); }
        // the back and the sides are seen from the small lanes
        if hash2(i as i32, 78) < 0.45 { climber(b, at(c.x - s * (d + 0.18), c.z - w * 0.7), Vec3::X * -s, h.min(3.6), w, col); }
        if hash2(i as i32, 79) < 0.5 { let p = at(c.x - s * (d + 0.6), c.z + w * 0.35); let (m, r) = b.b(p); m.wind = 0.0; for j in 0..3 { let o = p + vec3(0.0, 0.0, 0.5 * j as f32 - 0.5); m.prism(o, o + Vec3::Y * 0.34, 0.15, 0.20, 7, [0.70, 0.40, 0.28], true); let sd = r.u(); m.blob(o + Vec3::Y * 0.52, vec3(0.24, 0.26, 0.24), 1, 0.3, sd, &|_, n| if j == 1 && n.y > 0.1 { [0.98, 0.80, 0.24] } else { [0.34, 0.58, 0.28] }); } b.solid.push((p, 0.35, 0.8)); }
        if i % 3 == 0 {
            // a board with a name, and a long cloth
            let p = at(c.x + s * (d + 0.10), c.z - w * 0.62);
            let (m, _) = b.b(p);
            m.wind = 0.0;
            m.boxm(p + Vec3::Y * 2.45, vec3(0.03, 0.22, 0.62), [0.30, 0.16, 0.12]);
            for j in 0..4 { m.boxm(p + vec3(0.035 * s, 2.45, -0.40 + 0.27 * j as f32), vec3(0.01, 0.08, 0.07), [0.98, 0.80, 0.34]); }
            m.boxm(p + vec3(0.06 * s, 1.30, 0.44), vec3(0.015, 0.62, 0.13), [0.80, 0.18, 0.16]);
        }
        if i % 5 == 2 && way_d(K, c.x + s * (d + 1.0), c.z) > 0.2 { let mut m = Mesh::new(); for x in [-0.52f32, 0.52] { wheel(&mut m, vec3(x, 0.32, 0.0), 0.32); } for (a, e) in [(vec3(-0.52, 0.32, 0.0), vec3(-0.06, 0.30, 0.0)), (vec3(-0.06, 0.30, 0.0), vec3(0.40, 0.76, 0.0)), (vec3(-0.06, 0.30, 0.0), vec3(-0.20, 0.80, 0.0)), (vec3(0.52, 0.32, 0.0), vec3(0.38, 0.92, 0.0)), (vec3(0.30, 0.92, -0.22), vec3(0.30, 0.92, 0.22))] { m.prism(a, e, 0.020, 0.020, 5, [0.30, 0.50, 0.42], false); } m.boxm(vec3(-0.20, 0.84, 0.0), vec3(0.12, 0.03, 0.07), [0.24, 0.16, 0.12]); put(b, &m, at(c.x + s * (d + 0.5), c.z + w * 0.2), 1.57); }
    }
    // farmers in the rice
    for (x, z, a) in [(20.0f32, -70.0f32, 0.4f32), (38.0, 12.0, 2.0), (52.0, 62.0, 4.0), (-24.0, 20.0, 1.0), (30.0, 84.0, 3.0), (-30.0, 88.0, 5.2)] { let p = at(tx(K, z) + x, z); if crate::isle::bank(p.x, p.z) > 6.0 && way_d(K, p.x, p.z) > 1.0 { put(b, &walker(1, [0.42, 0.50, 0.60]), p - Vec3::Y * 0.1, a); } }
}

/// Da Nang: the long beach, the high city across the river, and a golden bridge in the form of a dragon (our own simple one)
pub fn danang(b: &mut Build) {
    let at = |x: f32, z: f32| vec3(x, height(1, x, z), z);
    // parasols of straw and beds on the sand
    for i in 0..44i32 {
        let z = -392.0 + 18.0 * i as f32;
        if (z - 82.0).abs() < 16.0 || z > 400.0 { continue; }
        for j in 0..2 {
            let p = at(38.0 + 5.2 * j as f32 + hash2(i, j + 3), z + 2.0 * hash2(i, j + 5));
            if way_d(1, p.x, p.z) < 2.6 || p.y < 0.7 || hash2(i, j + 6) < 0.25 { continue; }
            let (m, _) = b.b(p);
            m.wind = 0.0;
            m.prism(p, p + Vec3::Y * 2.2, 0.05, 0.04, 5, [0.60, 0.46, 0.32], true);
            m.prism(p + Vec3::Y * 1.95, p + Vec3::Y * 2.75, 1.45, 0.05, 9, [0.82, 0.68, 0.42], true);
            m.prism(p + Vec3::Y * 1.88, p + Vec3::Y * 1.97, 1.55, 1.45, 9, [0.72, 0.58, 0.36], true);
            for s in [-1.0f32, 1.0] { let c = p + vec3(0.2, 0.0, 0.95 * s); let t: C3 = [[0.96, 0.96, 0.94], [0.98, 0.78, 0.30], [0.36, 0.70, 0.80]][(i + j) as usize % 3]; m.boxm(c + Vec3::Y * 0.30, vec3(0.85, 0.04, 0.30), t); m.quad(c + vec3(-0.85, 0.34, 0.30), c + vec3(-0.85, 0.34, -0.30), c + vec3(-1.35, 0.78, -0.30), c + vec3(-1.35, 0.78, 0.30), mulc(t, 0.96)); m.quad(c + vec3(-0.85, 0.34, -0.30), c + vec3(-0.85, 0.34, 0.30), c + vec3(-1.35, 0.78, 0.30), c + vec3(-1.35, 0.78, -0.30), mulc(t, 0.86)); for x in [-0.7f32, 0.7] { m.boxm(c + vec3(x, 0.14, 0.0), vec3(0.03, 0.14, 0.26), [0.60, 0.46, 0.32]); } }
            b.solid.push((p, 0.2, 2.0));
        }
    }
    // high houses of the city on the other side of the river
    for i in 0..64i32 {
        let z = -620.0 + 19.5 * i as f32 + 8.0 * hash2(i, 1);
        let x = -350.0 - 80.0 * hash2(i, 2);
        let h = 24.0 + 84.0 * hash2(i, 3).powi(3) + if (z + 60.0).abs() < 150.0 { 22.0 * hash2(i, 4) } else { 0.0 };
        let (w, d) = (5.0 + 5.0 * hash2(i, 5), 5.0 + 5.0 * hash2(i, 6));
        let c: C3 = [[0.62, 0.76, 0.84], [0.86, 0.88, 0.88], [0.94, 0.88, 0.76], [0.50, 0.66, 0.78], [0.90, 0.78, 0.70]][i as usize % 5];
        b.far.boxm(vec3(x, h * 0.5, z), vec3(w, h * 0.5, d), c);
        // bands of glass
        let n = (h / 4.2) as i32;
        for j in 1..n { let y = j as f32 * 4.2; b.far.boxm(vec3(x, y, z), vec3(w + 0.12, 0.85, d + 0.12), mulc([0.36, 0.52, 0.64], 0.9 + 0.2 * hash2(i, j))); }
        b.far.boxm(vec3(x, h + 1.2, z), vec3(w * 0.5, 1.2, d * 0.5), mulc(c, 0.9));
    }
    // the bridge
    let z = -62.0;
    let gold: C3 = [0.98, 0.76, 0.20];
    let (x0, x1) = (-78.0f32, -262.0f32);
    let deck = 9.0;
    for i in 0..16 { let (a, e) = (x0 + (x1 - x0) * i as f32 / 16.0, x0 + (x1 - x0) * (i + 1) as f32 / 16.0); let y = |x: f32| deck * smooth((x0 - x + 2.0) / 30.0).min(1.0); b.far.quad(vec3(a, y(a), z - 5.0), vec3(a, y(a), z + 5.0), vec3(e, y(e), z + 5.0), vec3(e, y(e), z - 5.0), [0.74, 0.76, 0.78]); b.far.quad(vec3(a, y(a) - 0.9, z + 5.0), vec3(a, y(a) - 0.9, z - 5.0), vec3(e, y(e) - 0.9, z - 5.0), vec3(e, y(e) - 0.9, z + 5.0), [0.56, 0.58, 0.62]); for s in [-5.0f32, 5.0] { let (p, q, r, t) = (vec3(a, y(a) - 0.9, z + s), vec3(e, y(e) - 0.9, z + s), vec3(e, y(e) + 0.5, z + s), vec3(a, y(a) + 0.5, z + s)); b.far.two(p, q, r, [0.90, 0.90, 0.88]); b.far.two(p, r, t, [0.90, 0.90, 0.88]); } }
    for x in [-112.0f32, -150.0, -188.0, -226.0] { b.far.prism(vec3(x, -2.0, z), vec3(x, deck - 0.8, z), 2.0, 1.6, 8, [0.80, 0.80, 0.80], true); }
    // the body: one long wave over the deck, a head at our end, a tail over there
    let n = 72;
    let p = |t: f32| vec3(x0 - 14.0 + (x1 - x0 + 30.0) * t, deck + 1.0 + 11.0 * (t * 3.0 * std::f32::consts::PI + 0.5).sin().abs() * (0.85 - 0.3 * (t - 0.5).abs()), z);
    for i in 0..n { let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let r = |t: f32| 1.15 * smooth(t / 0.06 + 0.5).min(1.0) * (1.0 - 0.75 * smooth((t - 0.7) / 0.3)); b.far.prism(p(t0), p(t1), r(t0), r(t1), 7, if i % 3 == 0 { [1.0, 0.86, 0.42] } else { gold }, false); let m = p((t0 + t1) * 0.5); if i % 2 == 0 { b.far.two(m + vec3(-0.9, r(t0) * 0.8, 0.0), m + vec3(0.9, r(t0) * 0.8, 0.0), m + vec3(-0.9, r(t0) + 1.5, 0.0), [0.99, 0.62, 0.16]); } }
    let h = p(0.0);
    b.far.blob(h + vec3(1.6, 0.9, 0.0), vec3(2.6, 1.7, 1.6), 2, 0.05, 3, &|_, _| gold);
    b.far.blob(h + vec3(4.0, 0.5, 0.0), vec3(1.7, 0.8, 1.1), 1, 0.05, 4, &|_, _| [1.0, 0.84, 0.36]);
    for s in [-1.0f32, 1.0] { b.far.blob(h + vec3(2.5, 1.9, 1.0 * s), Vec3::splat(0.42), 1, 0.0, 5, &|_, _| [0.98, 0.98, 0.94]); b.far.blob(h + vec3(2.8, 2.0, 1.16 * s), Vec3::splat(0.22), 1, 0.0, 6, &|_, _| [0.10, 0.10, 0.12]); b.far.prism(h + vec3(0.6, 2.1, 0.8 * s), h + vec3(-1.6, 4.6, 1.7 * s), 0.32, 0.05, 5, [0.99, 0.66, 0.20], true); b.far.prism(h + vec3(4.6, 0.6, 0.9 * s), h + vec3(6.4, 1.9, 2.2 * s), 0.10, 0.03, 4, [0.99, 0.66, 0.20], true); }
}
