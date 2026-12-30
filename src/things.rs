//! Scooter, jeep, rubbish, wire trap. All models look along +x.
use crate::mesh::*;
use macroquad::math::*;

fn ring(m: &mut Mesh, c: Vec3, r: f32, w: f32, tyre: C3, hub: C3) {
    m.prism(c - Vec3::Z * w, c + Vec3::Z * w, r, r, 12, tyre, true);
    m.prism(c - Vec3::Z * (w + 0.012), c + Vec3::Z * (w + 0.012), r * 0.55, r * 0.55, 8, hub, true);
    m.boxm(c, vec3(r * 0.5, 0.03, w + 0.018), mulc(hub, 0.7));
}
/// body and one wheel (radius 0.24)
pub fn scooter() -> (Mesh, Mesh) {
    let mut m = Mesh::new();
    m.vary = 0.03;
    let (mint, dark, seat, chrome): (C3, C3, C3, C3) = ([0.46, 0.80, 0.74], [0.22, 0.24, 0.27], [0.55, 0.34, 0.24], [0.88, 0.89, 0.90]);
    // foot board, body under the seat, front shield
    m.boxm(vec3(0.10, 0.30, 0.0), vec3(0.24, 0.035, 0.16), mint);
    m.loft(&[Ring { c: vec3(-0.70, 0.46, 0.0), u: vec3(0.0, 0.06, 0.0), v: vec3(0.0, 0.0, 0.06) }, Ring { c: vec3(-0.45, 0.46, 0.0), u: vec3(0.0, 0.17, 0.0), v: vec3(0.0, 0.0, 0.17) }, Ring { c: vec3(-0.12, 0.44, 0.0), u: vec3(0.0, 0.17, 0.0), v: vec3(0.0, 0.0, 0.16) }, Ring { c: vec3(-0.06, 0.40, 0.0), u: vec3(0.0, 0.10, 0.0), v: vec3(0.0, 0.0, 0.10) }], 8, &|_, n| mulc(mint, 0.92 + 0.12 * n.y));
    m.boxm(vec3(-0.34, 0.66, 0.0), vec3(0.32, 0.045, 0.135), seat);
    m.boxm(vec3(0.38, 0.56, 0.0), vec3(0.035, 0.27, 0.19), mint);
    m.boxm(vec3(0.42, 0.56, 0.0), vec3(0.02, 0.22, 0.04), chrome);
    m.prism(vec3(0.55, 0.25, 0.0), vec3(0.36, 0.95, 0.0), 0.035, 0.03, 6, dark, true);
    m.prism(vec3(0.33, 0.95, -0.27), vec3(0.33, 0.95, 0.27), 0.018, 0.018, 5, dark, true);
    m.blob(vec3(0.42, 0.93, 0.0), vec3(0.08, 0.08, 0.10), 1, 0.0, 1, &|_, _| mint);
    m.glow = 0.4;
    m.blob(vec3(0.49, 0.93, 0.0), vec3(0.03, 0.055, 0.065), 1, 0.0, 1, &|_, _| [1.0, 0.96, 0.78]);
    m.boxm(vec3(-0.71, 0.50, 0.0), vec3(0.02, 0.03, 0.07), [0.90, 0.22, 0.18]);
    m.glow = 0.0;
    m.boxm(vec3(0.55, 0.40, 0.0), vec3(0.15, 0.02, 0.07), mint);
    for s in [-1.0f32, 1.0] { m.prism(vec3(0.34, 0.95, s * 0.22), vec3(0.32, 1.12, s * 0.27), 0.008, 0.008, 4, dark, false); m.boxm(vec3(0.32, 1.14, s * 0.27), vec3(0.01, 0.04, 0.055), chrome); }
    let mut w = Mesh::new();
    ring(&mut w, Vec3::ZERO, 0.24, 0.05, dark, chrome);
    (m, w)
}
pub const SCOOTER_WHEELS: [Vec3; 2] = [vec3(0.56, 0.24, 0.0), vec3(-0.48, 0.24, 0.0)];

/// open jeep and one wheel (radius 0.36)
pub fn jeep() -> (Mesh, Mesh) {
    let mut m = Mesh::new();
    m.vary = 0.03;
    let (body, dark, seat, chrome): (C3, C3, C3, C3) = ([0.96, 0.72, 0.28], [0.24, 0.26, 0.28], [0.52, 0.40, 0.30], [0.90, 0.90, 0.88]);
    m.boxm(vec3(0.0, 0.48, 0.0), vec3(1.55, 0.10, 0.62), dark);
    m.boxm(vec3(1.02, 0.78, 0.0), vec3(0.58, 0.24, 0.60), body); // bonnet
    m.boxm(vec3(1.02, 1.03, 0.0), vec3(0.54, 0.02, 0.50), mulc(body, 1.06));
    for s in [-1.0f32, 1.0] {
        m.boxm(vec3(-0.10, 0.74, s * 0.72), vec3(0.54, 0.20, 0.05), body);
        m.boxm(vec3(-1.10, 0.84, s * 0.72), vec3(0.48, 0.30, 0.05), body);
        m.boxm(vec3(1.02, 0.86, s * 0.76), vec3(0.50, 0.04, 0.17), mulc(body, 0.88)); // wings
        m.boxm(vec3(-1.02, 0.86, s * 0.80), vec3(0.46, 0.04, 0.10), mulc(body, 0.88));
        m.glow = 0.4;
        m.prism(vec3(1.59, 0.82, s * 0.42), vec3(1.63, 0.82, s * 0.42), 0.10, 0.10, 8, [1.0, 0.97, 0.80], true);
        m.boxm(vec3(-1.60, 0.80, s * 0.58), vec3(0.02, 0.07, 0.07), [0.90, 0.22, 0.18]);
        m.glow = 0.0;
        m.boxm(vec3(-0.35, 0.80, s * 0.32), vec3(0.24, 0.07, 0.22), seat);
        m.boxm(vec3(-0.60, 1.06, s * 0.32), vec3(0.06, 0.26, 0.22), seat);
        // window frame and roll bar
        m.prism(vec3(0.46, 1.00, s * 0.60), vec3(0.30, 1.50, s * 0.56), 0.03, 0.03, 5, dark, true);
        m.prism(vec3(-0.80, 0.95, s * 0.66), vec3(-0.80, 1.72, s * 0.60), 0.04, 0.04, 6, dark, true);
    }
    m.prism(vec3(0.30, 1.50, -0.58), vec3(0.30, 1.50, 0.58), 0.03, 0.03, 5, dark, true);
    m.prism(vec3(-0.80, 1.72, -0.62), vec3(-0.80, 1.72, 0.62), 0.04, 0.04, 6, dark, true);
    m.boxm(vec3(-1.56, 0.84, 0.0), vec3(0.05, 0.30, 0.72), body);
    m.boxm(vec3(1.62, 0.74, 0.0), vec3(0.03, 0.13, 0.26), chrome);
    for i in -2..=2 { m.boxm(vec3(1.655, 0.74, i as f32 * 0.10), vec3(0.01, 0.10, 0.02), dark); }
    m.boxm(vec3(1.70, 0.50, 0.0), vec3(0.07, 0.07, 0.72), chrome);
    m.boxm(vec3(-1.68, 0.50, 0.0), vec3(0.06, 0.07, 0.72), chrome);
    // steering wheel, spare wheel, box with the things of a photographer
    m.prism(vec3(0.30, 1.02, 0.32), vec3(0.08, 1.12, 0.32), 0.02, 0.02, 5, dark, true);
    m.prism(vec3(0.085, 1.115, 0.32), vec3(0.065, 1.125, 0.32), 0.17, 0.17, 10, dark, true);
    m.boxm(vec3(-1.15, 0.80, 0.0), vec3(0.30, 0.20, 0.48), [0.42, 0.62, 0.46]);
    m.prism(vec3(-1.62, 0.95, 0.0), vec3(-1.80, 0.95, 0.0), 0.33, 0.33, 12, dark, true);
    m.prism(vec3(-1.80, 0.95, 0.0), vec3(-1.82, 0.95, 0.0), 0.17, 0.17, 8, chrome, true);
    let mut w = Mesh::new();
    ring(&mut w, Vec3::ZERO, 0.36, 0.12, dark, chrome);
    (m, w)
}
pub const JEEP_WHEELS: [Vec3; 4] = [vec3(1.02, 0.36, 0.76), vec3(1.02, 0.36, -0.76), vec3(-1.02, 0.36, 0.76), vec3(-1.02, 0.36, -0.76)];

pub fn rubbish(i: usize) -> Mesh {
    let mut m = Mesh::new();
    m.vary = 0.05;
    match i % 3 {
        0 => { let b: C3 = [0.62, 0.88, 0.96]; m.prism(vec3(-0.16, 0.07, 0.0), vec3(0.10, 0.07, 0.0), 0.07, 0.07, 8, b, true); m.prism(vec3(0.10, 0.07, 0.0), vec3(0.17, 0.07, 0.0), 0.07, 0.03, 8, b, true); m.prism(vec3(0.17, 0.07, 0.0), vec3(0.21, 0.07, 0.0), 0.035, 0.035, 6, [0.20, 0.42, 0.86], true); }
        1 => { m.blob(vec3(0.0, 0.10, 0.0), vec3(0.20, 0.12, 0.16), 1, 0.45, 5, &|_, n| mulc([0.96, 0.96, 0.98], 0.86 + 0.14 * n.y)); m.prism(vec3(0.05, 0.18, 0.0), vec3(0.10, 0.30, 0.02), 0.05, 0.02, 5, [0.96, 0.96, 0.98], true); }
        _ => { m.prism(vec3(0.0, 0.06, -0.10), vec3(0.0, 0.06, 0.10), 0.06, 0.06, 8, [0.88, 0.24, 0.20], true); m.prism(vec3(0.0, 0.06, -0.103), vec3(0.0, 0.06, 0.103), 0.05, 0.05, 8, [0.85, 0.86, 0.87], true); }
    }
    m
}
/// a bent stick with a wire loop
pub fn snare() -> Mesh {
    let mut m = Mesh::new();
    let (wood, wire): (C3, C3) = ([0.52, 0.38, 0.26], [0.86, 0.80, 0.62]);
    let p = [vec3(0.0, -0.1, 0.0), vec3(0.02, 0.55, 0.0), vec3(0.14, 0.95, 0.0), vec3(0.36, 1.10, 0.0)];
    for w in p.windows(2) { m.prism(w[0], w[1], 0.028, 0.022, 5, wood, true); }
    m.glow = 0.12;
    m.prism(p[3], vec3(0.42, 0.52, 0.0), 0.008, 0.008, 4, wire, false);
    for i in 0..12 { let q = |i: i32| { let a = i as f32 / 12.0 * std::f32::consts::TAU; vec3(0.42, 0.34 + a.cos() * 0.18, a.sin() * 0.18) }; m.prism(q(i), q(i + 1), 0.011, 0.011, 4, wire, false); }
    // red mark so that people can find it
    m.boxm(vec3(0.30, 1.08, 0.0), vec3(0.03, 0.06, 0.05), [0.92, 0.26, 0.20]);
    m
}
