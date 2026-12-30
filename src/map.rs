//! The painted map of a place, for the big map and the small round one.
use crate::hab::{info, Hab, HABS};
use crate::land::*;
use crate::mesh::noise;
use crate::place::*;
use macroquad::prelude::{Color, DrawTextureParams, FilterMode, Texture2D, Vec2, Vertex, draw_mesh, draw_texture_ex, vec2, WHITE};

/// one point of the picture = 1.5 m
const M: f32 = 1.5;
pub const W: usize = (SIZE * 2.0 / M) as usize;
pub const H: usize = (SZ * 2.0 / M) as usize;

pub struct Map { pub tex: Texture2D, /// habitats of this place and a good spot for the number
    pub spots: Vec<(Hab, Vec2)> }

/// north is up: north = -z, east = +x (the sea)
pub fn uv(x: f32, z: f32) -> Vec2 { vec2((SIZE + x) / (2.0 * SIZE), (SZ + z) / (2.0 * SZ)) }

pub fn paint(kind: usize) -> Map {
    let mut px = vec![255u8; W * H * 4];
    let main = |x: f32, z: f32| match kind { 0 => (x - road_x(z)).abs() < ROAD_W + 0.4, 1 => (8.0..16.0).contains(&x) || (24.0..29.0).contains(&x) || (-73.0..-69.5).contains(&x) || (z < 138.0 && (x - park_x(z)).abs() < 1.6), _ => (x - path_x(z)).abs() < PATH_W + 0.6 };
    for k in 0..H { for i in 0..W {
        let (x, z) = ((i as f32 + 0.5) * M - SIZE, (k as f32 + 0.5) * M - SZ);
        let y = height(kind, x, z);
        let h = hab(kind, x, z);
        let mut c = info(h).col;
        let brook = kind == 0 && (z - BROOK).abs() < 1.6 && x < 70.0 && x > -150.0 || kind == 2 && (x - path_x(z) - STREAM).abs() < 2.2 && z < 119.0;
        let wet = kind != 2 && y < 0.0;
        if wet || brook { let d = (-y * 0.35).clamp(0.0, 1.0); c = [0.52 - 0.18 * d, 0.82 - 0.12 * d, 0.93 - 0.05 * d]; }
        else {
            // light from the north west, and tree crowns in the forest
            let s = ((height(kind, x + 2.0, z + 2.0) - y) * 0.16).clamp(-0.16, 0.16);
            let t = if matches!(h, Hab::Forest) { (noise(x * 0.35, z * 0.35) - 0.5) * 0.22 } else if matches!(h, Hab::Edge | Hab::Park) { (noise(x * 0.3, z * 0.3) - 0.5) * 0.10 } else { 0.0 };
            for q in &mut c { *q *= 1.0 + s + t; }
        }
        if way_d(kind, x, z) < 0.6 { c = [0.99, 0.93, 0.76]; }
        if main(x, z) { c = if kind == 2 { [0.99, 0.93, 0.76] } else { [1.0, 0.99, 0.95] }; }
        if kind == 0 && yard(x, z) > 0.5 { c = [0.93, 0.80, 0.56]; let d = road_x(SCHOOL) - 21.6 - x; if d.abs() < 4.5 && (z - SCHOOL).abs() < 11.5 { c = [0.80, 0.36, 0.26]; } }
        let o = (k * W + i) * 4;
        for q in 0..3 { px[o + q] = (c[q].clamp(0.0, 1.0) * 255.0) as u8; }
    } }
    let tex = Texture2D::from_rgba8(W as u16, H as u16, &px);
    tex.set_filter(FilterMode::Linear);
    let mut spots: Vec<(Hab, Vec2)> = vec![];
    for h in HABS {
        // the roundest free spot of this habitat, not too close to another number
        let mut best = (0.0f32, Vec2::ZERO);
        let mut z = -SZ + 15.0;
        while z < SZ { let mut x = -190.0; while x < 110.0 {
            if hab(kind, x, z) == h && !(kind != 2 && height(kind, x, z) < -0.3) {
                let mut r = 0.0;
                while r < 34.0 && (0..8).all(|a| { let a = a as f32 * 0.785; hab(kind, x + a.cos() * r, z + a.sin() * r) == h }) { r += 2.0; }
                let far = spots.iter().map(|s| s.1.distance(vec2(x, z))).fold(200.0, f32::min).min(70.0);
                let s = r + far * 0.25 - z.abs() * 0.02 + 1.0;
                if far > 26.0 && s > best.0 { best = (s, vec2(x, z)); }
            }
            x += 6.0; } z += 6.0; }
        if h == Hab::Sky && kind != 2 { best = (1.0, if kind == 0 { vec2(105.0, -40.0) } else { vec2(110.0, 20.0) }); if kind == 1 { continue; } }
        if best.0 > 0.0 { spots.push((h, best.1)); }
    }
    Map { tex, spots }
}

/// round map: middle, radius in points, the player and how many metres to the edge
pub fn round(t: &Texture2D, c: Vec2, r: f32, at: Vec2, yaw: f32, metres: f32) {
    let n = 40u16;
    let v = |p: Vec2, u: Vec2| Vertex { position: macroquad::math::vec3(p.x, p.y, 0.0), uv: u, color: [255, 255, 255, 255], normal: macroquad::math::Vec4::ZERO };
    let mut vs = vec![v(c, uv(at.x, at.y))];
    let mut ix = vec![];
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (sx, sy) = (a.sin(), -a.cos());
        let w = to_world(vec2(sx, sy) * metres, yaw) + at;
        let mut u = uv(w.x, w.y);
        u.x = u.x.clamp(0.001, 0.999);
        u.y = u.y.clamp(0.001, 0.999);
        vs.push(v(c + vec2(sx, sy) * r, u));
        ix.extend([0, i + 1, (i + 1) % n + 1]);
    }
    draw_mesh(&macroquad::models::Mesh { vertices: vs, indices: ix, texture: Some(t.clone()) });
}
/// screen (right, down) in metres -> world (x, z) when the view looks along yaw
fn to_world(p: Vec2, yaw: f32) -> Vec2 {
    let f = vec2(yaw.cos(), -yaw.sin());
    let r = vec2(-f.y, f.x);
    r * p.x - f * p.y
}
/// world offset (x, z) -> screen (right, down) in metres
pub fn to_screen(d: Vec2, yaw: f32) -> Vec2 {
    let f = vec2(yaw.cos(), -yaw.sin());
    let r = vec2(-f.y, f.x);
    vec2(d.dot(r), -d.dot(f))
}
pub fn sheet(t: &Texture2D, x: f32, y: f32, w: f32, h: f32, src: (f32, f32, f32, f32)) {
    draw_texture_ex(t, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(macroquad::prelude::Rect::new(src.0 * W as f32, src.1 * H as f32, src.2 * W as f32, src.3 * H as f32)), ..Default::default() });
}
pub fn col(h: Hab) -> Color { let c = info(h).col; Color::new(c[0], c[1], c[2], 1.0) }
