//! The painted map of a place, for the big map and the small round one.
use crate::hab::{info, Hab, HABS};
use crate::land::*;
use crate::mesh::noise;
use crate::place::*;
use macroquad::prelude::{Color, DrawTextureParams, FilterMode, Texture2D, Vec2, Vertex, draw_mesh, draw_texture_ex, vec2, WHITE};

/// one point of the picture = 1.5 m
const M: f32 = 1.5;
fn size(kind: usize) -> (usize, usize) { ((sx(kind) * 2.0 / M) as usize, (sz(kind) * 2.0 / M) as usize) }

pub struct Map { pub tex: Texture2D, /// habitats of this place and a good spot for the number
    pub spots: Vec<(Hab, Vec2)> }

/// north is up: north = -z, east = +x (the sea)
pub fn uv(kind: usize, x: f32, z: f32) -> Vec2 { vec2((sx(kind) + x) / (2.0 * sx(kind)), (sz(kind) + z) / (2.0 * sz(kind))) }

pub fn paint(kind: usize) -> Map {
    #[allow(non_snake_case)]
    let ((W, H), (hx, hz)) = (size(kind), (sx(kind), sz(kind)));
    let mut px = vec![255u8; W * H * 4];
    let main = |x: f32, z: f32| match kind { 0 => road_d(x, z) < ROAD_W + 1.3, 1 => (8.0..16.0).contains(&x) || (24.0..29.0).contains(&x) || (-73.0..-69.5).contains(&x) || (z < 138.0 && (x - park_x(z)).abs() < 1.6), 3.. => (x - crate::wild::tx(kind, z)).abs() < crate::wild::TW + 0.4, _ => (x - path_x(z)).abs() < PATH_W + 0.6 };
    for k in 0..H { for i in 0..W {
        let (x, z) = ((i as f32 + 0.5) * M - hx, (k as f32 + 0.5) * M - hz);
        let y = height(kind, x, z);
        let h = hab(kind, x, z);
        let mut c = info(h).col;
        if kind == 7 && !matches!(h, Hab::Lake) { for q in &mut c { *q = 0.62 + *q * 0.38; } }
        let brook = kind == 0 && y > 0.0 && stream_d(x, z) < 1.7 || kind == 2 && (x - path_x(z) - STREAM).abs() < 2.2 && z < 119.0;
        let wet = water(kind) > -1.0 && y < 0.0;
        if wet || brook { let d = (-y * 0.35).clamp(0.0, 1.0); c = [0.52 - 0.18 * d, 0.82 - 0.12 * d, 0.93 - 0.05 * d]; }
        else {
            // light from the north west, and tree crowns in the forest
            let s = ((height(kind, x + 2.0, z + 2.0) - y) * 0.16).clamp(-0.16, 0.16);
            let t = if matches!(h, Hab::Forest) { (noise(x * 0.35, z * 0.35) - 0.5) * 0.22 } else if matches!(h, Hab::Edge | Hab::Park) { (noise(x * 0.3, z * 0.3) - 0.5) * 0.10 } else { 0.0 };
            // the mountain: higher = lighter
            let u = if kind == 0 { let g = height(0, x + 9.0, z + 9.0) - height(0, x - 9.0, z - 9.0); (g * 0.030).clamp(-0.22, 0.22) + y * 0.0030 } else { 0.0 };
            for q in &mut c { *q *= 1.0 + s + t + u; }
        }
        if way_d(kind, x, z) < if kind == 0 { 0.9 } else { 0.6 } { c = [0.99, 0.93, 0.76]; }
        if main(x, z) { c = if kind == 2 { [0.99, 0.93, 0.76] } else { [1.0, 0.99, 0.95] }; }
        if kind == 0 && yard(x, z) > 0.5 { c = [0.93, 0.80, 0.56]; let d = school_at().x - x; if d.abs() < 4.5 && (z - SCHOOL).abs() < 11.5 { c = [0.80, 0.36, 0.26]; } }
        let o = (k * W + i) * 4;
        for q in 0..3 { px[o + q] = (c[q].clamp(0.0, 1.0) * 255.0) as u8; }
    } }
    let tex = Texture2D::from_rgba8(W as u16, H as u16, &px);
    tex.set_filter(FilterMode::Linear);
    let mut spots: Vec<(Hab, Vec2)> = vec![];
    for h in HABS {
        // only habitats with birds of this place
        if !crate::data::SPECIES.iter().enumerate().any(|(i, s)| s.month[kind].iter().any(|m| *m > 0.0) && crate::hab::fits(i, h)) { continue; }
        // the roundest free spot of this habitat, not too close to another number
        let mut best = (0.0f32, Vec2::ZERO);
        let (st, xr) = if kind == 0 { (9.0, (-700.0, 700.0)) } else { (6.0, if kind > 2 { (-140.0, 150.0) } else { (-190.0, 110.0) }) };
        let mut z = -hz + 15.0;
        while z < hz - 14.0 { let mut x: f32 = xr.0; while x < xr.1 {
            if hab(kind, x, z) == h && !(kind < 2 && height(kind, x, z) < -0.3) {
                let mut r = 0.0;
                while r < 34.0 && (0..8).all(|a| { let a = a as f32 * 0.785; hab(kind, x + a.cos() * r, z + a.sin() * r) == h }) { r += 2.0; }
                let far = spots.iter().map(|s| s.1.distance(vec2(x, z))).chain(std::iter::once(if kind == 0 { real().names.iter().map(|n| n.1.distance(vec2(x, z)).min((n.1 + vec2(60.0, 0.0)).distance(vec2(x, z))) * 0.9).fold(200.0, f32::min) } else { 200.0 })).fold(200.0, f32::min).min(70.0);
                let s = r + far * 0.25 - z.abs() * 0.02 + 1.0;
                if far > 26.0 && s > best.0 { best = (s, vec2(x, z)); }
            }
            x += st; } z += st; }
        if h == Hab::Sky && kind < 2 { best = (1.0, if kind == 0 { vec2(230.0, 300.0) } else { vec2(110.0, 20.0) }); if kind == 1 { continue; } }
        if best.0 > 0.0 { spots.push((h, best.1)); }
    }
    Map { tex, spots }
}

/// round map: middle, radius in points, the player and how many metres to the edge
pub fn round(kind: usize, t: &Texture2D, c: Vec2, r: f32, at: Vec2, yaw: f32, metres: f32) {
    let n = 40u16;
    let v = |p: Vec2, u: Vec2| Vertex { position: macroquad::math::vec3(p.x, p.y, 0.0), uv: u, color: [255, 255, 255, 255], normal: macroquad::math::Vec4::ZERO };
    let mut vs = vec![v(c, uv(kind, at.x, at.y))];
    let mut ix = vec![];
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (sx, sy) = (a.sin(), -a.cos());
        let w = to_world(vec2(sx, sy) * metres, yaw) + at;
        let mut u = uv(kind, w.x, w.y);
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
    draw_texture_ex(t, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(macroquad::prelude::Rect::new(src.0 * t.width(), src.1 * t.height(), src.2 * t.width(), src.3 * t.height())), ..Default::default() });
}
pub fn col(h: Hab) -> Color { let c = info(h).col; Color::new(c[0], c[1], c[2], 1.0) }
