//! The cute photographers and the bicycle. A person looks along +x, feet at the origin, about 1.45 m tall.
use crate::mesh::*;
use macroquad::math::*;

/// skin, hair, long hair: three women and three men
pub const PEOPLE: [(C3, C3, bool); 6] = [
    ([0.95, 0.76, 0.60], [0.13, 0.10, 0.09], false),
    ([0.93, 0.74, 0.58], [0.12, 0.09, 0.08], true),
    ([0.55, 0.36, 0.25], [0.08, 0.06, 0.06], false),
    ([0.42, 0.27, 0.19], [0.07, 0.05, 0.05], true),
    ([0.99, 0.86, 0.76], [0.80, 0.55, 0.25], true),
    ([0.78, 0.57, 0.40], [0.70, 0.70, 0.70], false),
];
pub const CLOTH: [C3; 8] = [[0.98, 0.78, 0.25], [0.40, 0.75, 0.70], [0.92, 0.45, 0.35], [0.45, 0.65, 0.90], [0.60, 0.50, 0.80], [0.98, 0.94, 0.86], [0.45, 0.62, 0.36], [0.95, 0.62, 0.72]];
pub const PANTS: [C3; 6] = [[0.30, 0.42, 0.55], [0.86, 0.80, 0.68], [0.36, 0.40, 0.33], [0.62, 0.52, 0.40], [0.26, 0.26, 0.32], [0.70, 0.36, 0.32]];

/// person, shirt, trousers, hat kind (0 none, 1 sun hat, 2 non la, 3 cap), hat colour
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look { pub who: usize, pub shirt: usize, pub pants: usize, pub hat: usize, pub hatc: usize }
impl Default for Look { fn default() -> Self { Look { who: 0, shirt: 0, pants: 0, hat: 1, hatc: 5 } } }

pub const HIP: Vec3 = Vec3::new(0.0, 0.46, 0.0);
pub const SHOULDER: Vec3 = Vec3::new(0.0, 0.86, 0.19);
pub const NECK: Vec3 = Vec3::new(0.0, 0.93, 0.0);

pub struct Body { pub torso: Mesh, pub head: Mesh, /// left and right are the same, joint at the origin, hanging down
    pub arm: Mesh, pub leg: Mesh }

fn ring(y: f32, rx: f32, rz: f32) -> Ring { Ring { c: vec3(0.0, y, 0.0), u: vec3(rx, 0.0, 0.0), v: vec3(0.0, 0.0, rz) } }

pub fn build(l: &Look) -> Body { make(l, 0) }
/// Anni, the teacher: fair skin, long chestnut plait, white blouse with red stitching, green waistcoat. Our own design.
pub fn anni() -> Body { make(&Look { who: 4, shirt: 5, pants: 1, hat: 0, hatc: 0 }, crate::guide::ANNI) }
/// Nam, the guide: short hair, moustache, sand-coloured shirt, sun hat
pub fn nam(k: usize) -> Body { KIND.store(k, std::sync::atomic::Ordering::Relaxed); make(&Look { who: 0, shirt: 6, pants: 2, hat: 1, hatc: 6 }, crate::guide::NAM) }
/// the country of the guide
static KIND: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Rau, the boatman of Hoi An: cone hat, grey moustache, blue shirt. Our own design.
pub fn rau() -> Body { make(&Look { who: 0, shirt: 6, pants: 2, hat: 2, hatc: 6 }, crate::guide::RAU) }
fn make(l: &Look, role: u8) -> Body {
    let (skin, hair, long) = match role { 1 => ([0.99, 0.85, 0.75], [0.42, 0.24, 0.13], true), 2 => { let f = crate::guide::face_of(KIND.load(std::sync::atomic::Ordering::Relaxed)); (f.0, f.1, false) }, 3 => ([0.74, 0.52, 0.37], [0.62, 0.60, 0.58], false), _ => PEOPLE[l.who % 6] };
    let (shirt, pants) = if role == 2 { ([0.84, 0.76, 0.56], [0.42, 0.40, 0.32]) } else if role == 3 { ([0.30, 0.48, 0.66], [0.34, 0.33, 0.36]) } else { (CLOTH[l.shirt % 8], PANTS[l.pants % 6]) };
    let red: C3 = [0.78, 0.14, 0.16];
    let pack: C3 = if l.shirt % 8 == 2 { [0.30, 0.55, 0.75] } else { [0.92, 0.42, 0.30] };
    let mesh = || { let mut m = Mesh::new(); m.vary = 0.025; m };

    let mut leg = mesh();
    leg.prism(vec3(0.0, -0.38, 0.0), Vec3::ZERO, 0.078, 0.092, 6, pants, true);
    leg.blob(vec3(0.035, -0.405, 0.0), vec3(0.125, 0.06, 0.085), 1, 0.0, 1, &|_, _| [0.35, 0.26, 0.22]);

    let mut arm = mesh();
    arm.prism(Vec3::ZERO, vec3(0.0, -0.20, 0.02), 0.064, 0.056, 6, shirt, true);
    if role == 1 {
        // wide sleeve with a red band of stitches
        arm.prism(vec3(0.0, -0.18, 0.02), vec3(0.02, -0.30, 0.02), 0.060, 0.072, 6, shirt, true);
        arm.prism(vec3(0.02, -0.295, 0.02), vec3(0.022, -0.325, 0.02), 0.074, 0.074, 6, red, true);
    }
    arm.prism(vec3(0.0, -0.20, 0.02), vec3(0.03, -0.38, 0.02), 0.050, 0.043, 6, skin, false);
    arm.blob(vec3(0.035, -0.40, 0.02), Vec3::splat(0.052), 1, 0.0, 3, &|_, _| skin);

    let mut t = mesh();
    t.loft(&[ring(0.40, 0.165, 0.20), ring(0.56, 0.185, 0.215), ring(0.80, 0.17, 0.20), ring(0.93, 0.105, 0.13)], 8, &|p, n| if p.y < 0.52 { pants } else if role == 1 && (n.x < 0.55 || p.z.abs() > 0.13) { [0.36, 0.52, 0.38] } else { shirt });
    if role == 1 {
        // stitches on the breast: our own little pattern of diamonds
        for i in 0..4 { let y = 0.60 + i as f32 * 0.068; let x = 0.192 - (i as f32 - 1.0).max(0.0) * 0.011; for s in [-1.0f32, 1.0] { t.boxm(vec3(x, y, 0.045 * s), vec3(0.006, 0.013, 0.013), red); } t.boxm(vec3(x, y + 0.034, 0.0), vec3(0.006, 0.011, 0.011), red); }
        // binoculars on a strap
        for s in [-1.0f32, 1.0] { t.prism(vec3(0.20, 0.70, 0.042 * s), vec3(0.21, 0.58, 0.046 * s), 0.030, 0.040, 7, [0.20, 0.22, 0.24], true); t.prism(vec3(0.19, 0.70, 0.05 * s), vec3(0.03, 0.94, 0.10 * s), 0.010, 0.010, 4, [0.30, 0.24, 0.22], false); }
    }
    if role == 0 { t.blob(vec3(-0.22, 0.70, 0.0), vec3(0.11, 0.19, 0.16), 1, 0.0, 2, &|p, _| if p.y > 0.45 { mulc(pack, 0.85) } else { pack }); }
    // camera on its strap
    let c = vec3(0.225, 0.66, 0.0);
    if role == 2 { for s in [-1.0f32, 1.0] { t.boxm(vec3(0.172, 0.76, 0.09 * s), vec3(0.014, 0.035, 0.045), mulc(shirt, 0.86)); } t.boxm(vec3(0.0, 0.525, 0.0), vec3(0.185, 0.018, 0.212), [0.36, 0.26, 0.20]); }
    if role == 0 {
    t.boxm(c, vec3(0.045, 0.055, 0.085), [0.20, 0.20, 0.23]);
    t.boxm(c + vec3(-0.01, 0.07, 0.0), vec3(0.03, 0.02, 0.035), [0.16, 0.16, 0.18]);
    t.prism(c + vec3(0.04, -0.01, 0.0), c + vec3(0.20, -0.07, 0.0), 0.050, 0.056, 8, [0.13, 0.13, 0.15], true);
    t.prism(c + vec3(0.20, -0.07, 0.0), c + vec3(0.26, -0.092, 0.0), 0.062, 0.066, 8, [0.24, 0.24, 0.27], true);
    for s in [-1.0f32, 1.0] { t.prism(c + vec3(-0.01, 0.05, 0.08 * s), vec3(0.03, 0.94, 0.09 * s), 0.010, 0.010, 4, [0.30, 0.24, 0.22], false); }
    }

    let mut h = mesh();
    h.vary = 0.02;
    h.blob(vec3(0.0, 0.22, 0.0), vec3(0.215, 0.205, 0.225), 2, 0.0, 4, &|p, _| {
        let line = if role == 1 { 0.06 } else if long { 0.30 } else { 0.42 };
        if p.y > line + p.x * 0.55 || p.x < -0.45 - if long { 0.3 } else { 0.0 } + p.y.min(0.0) * 0.2 { hair } else { skin }
    });
    if role == 1 {
        // one long plait over the shoulder, and a parting on top
        for i in 0..6 { let y = 0.12 - i as f32 * 0.085; h.blob(vec3(-0.13 + 0.045 * i as f32, y, 0.17 + 0.012 * i as f32), vec3(0.060, 0.056, 0.058) * (1.0 - i as f32 * 0.07), 1, 0.05, 20 + i, &|_, _| mulc(hair, if i % 2 == 0 { 1.0 } else { 0.90 })); }
        h.boxm(vec3(0.115, -0.335, 0.235), vec3(0.030, 0.016, 0.030), red);
        h.blob(vec3(-0.12, 0.14, 0.0), vec3(0.15, 0.17, 0.215), 1, 0.05, 5, &|_, _| mulc(hair, 0.95));
        // a small red flower in the hair
        for k in 0..5 { let a = k as f32 * 1.2566; h.blob(vec3(0.045 + a.cos() * 0.030, 0.345 + a.sin() * 0.030, -0.185), vec3(0.018, 0.018, 0.012), 0, 0.0, 3, &|_, _| red); }
        h.blob(vec3(0.045, 0.345, -0.197), Vec3::splat(0.012), 0, 0.0, 3, &|_, _| [0.98, 0.80, 0.30]);
    } else if long { h.blob(vec3(-0.10, 0.08, 0.0), vec3(0.17, 0.24, 0.215), 1, 0.05, 5, &|_, _| mulc(hair, 0.95)); }
    for s in [-1.0f32, 1.0] {
        h.blob(vec3(0.196, 0.225, 0.082 * s), vec3(0.016, 0.033, 0.027), 1, 0.0, 6, &|_, _| if role == 1 { [0.16, 0.30, 0.22] } else { [0.10, 0.07, 0.07] });
        h.glow = 0.9;
        h.blob(vec3(0.21, 0.24, 0.089 * s), Vec3::splat(0.008), 0, 0.0, 7, &|_, _| [1.0, 1.0, 1.0]);
        h.glow = 0.35;
        h.blob(vec3(0.172, 0.155, 0.135 * s), vec3(0.012, 0.028, 0.036), 1, 0.0, 8, &|_, _| mixc(skin, [0.98, 0.50, 0.48], 0.6));
        h.glow = 0.0;
        h.blob(vec3(0.0, 0.21, 0.222 * s), vec3(0.03, 0.045, 0.02), 0, 0.0, 9, &|_, _| skin);
    }
    h.tri(vec3(0.214, 0.150, -0.032), vec3(0.214, 0.150, 0.032), vec3(0.212, 0.122, 0.0), [0.75, 0.30, 0.30]);
    if role > 1 { h.boxm(vec3(0.212, 0.168, 0.0), vec3(0.010, 0.010, 0.050), hair); }
    let hc = if role == 2 { [0.72, 0.64, 0.44] } else { CLOTH[l.hatc % 8] };
    match l.hat {
        1 => {
            h.prism(vec3(-0.01, 0.335, 0.0), vec3(-0.01, 0.35, 0.0), 0.34, 0.33, 10, hc, true);
            h.prism(vec3(-0.01, 0.345, 0.0), vec3(-0.01, 0.47, 0.0), 0.215, 0.17, 10, mulc(hc, 0.96), true);
            h.prism(vec3(-0.01, 0.352, 0.0), vec3(-0.01, 0.385, 0.0), 0.218, 0.212, 10, mulc(hc, 0.62), false);
        }
        2 => {
            let straw: C3 = [0.93, 0.83, 0.60];
            for i in 0..4 {
                let f = i as f32 / 4.0;
                h.prism(vec3(0.0, 0.30 + 0.27 * f, 0.0), vec3(0.0, 0.30 + 0.27 * (f + 0.25), 0.0), 0.38 * (1.0 - f) + 0.004, 0.38 * (0.75 - f) + 0.004, 14, mulc(straw, 1.0 - 0.05 * (i % 2) as f32), i == 0);
            }
        }
        3 => {
            h.blob(vec3(-0.01, 0.29, 0.0), vec3(0.222, 0.165, 0.232), 1, 0.0, 3, &|p, _| if p.y < -0.05 { mulc(hc, 0.85) } else { hc });
            h.boxm(vec3(0.25, 0.30, 0.0), vec3(0.10, 0.012, 0.13), mulc(hc, 0.8));
        }
        _ => {}
    }
    Body { torso: t, head: h, arm, leg }
}

/// bicycle (frame, one wheel). Wheels sit at x = +-0.52, y = 0.33
pub fn bicycle() -> (Mesh, Mesh) {
    let (red, dark): (C3, C3) = ([0.20, 0.62, 0.60], [0.18, 0.18, 0.20]);
    let mut f = Mesh::new();
    let (bb, st, hd, rw, fw) = (vec3(-0.05, 0.32, 0.0), vec3(-0.20, 0.78, 0.0), vec3(0.36, 0.80, 0.0), vec3(-0.52, 0.33, 0.0), vec3(0.52, 0.33, 0.0));
    for (a, b) in [(bb, st), (bb, hd), (st.lerp(bb, 0.12), hd), (bb, rw), (st.lerp(bb, 0.12), rw), (hd + vec3(-0.03, 0.12, 0.0), fw)] { f.prism(a, b, 0.022, 0.022, 6, red, true); }
    f.blob(st + vec3(-0.02, 0.05, 0.0), vec3(0.13, 0.035, 0.07), 1, 0.0, 1, &|_, _| [0.45, 0.30, 0.22]);
    f.prism(hd + vec3(-0.04, 0.16, -0.26), hd + vec3(-0.04, 0.16, 0.26), 0.016, 0.016, 6, dark, true);
    f.boxm(vec3(0.56, 0.86, 0.0), vec3(0.13, 0.10, 0.16), [0.78, 0.60, 0.38]);
    f.prism(bb - Vec3::Z * 0.12, bb + Vec3::Z * 0.12, 0.05, 0.05, 8, dark, true);
    let mut w = Mesh::new();
    let n = 16;
    let p = |i: usize| { let a = i as f32 / n as f32 * std::f32::consts::TAU; vec3(a.cos(), a.sin(), 0.0) * 0.32 };
    for i in 0..n { w.prism(p(i), p(i + 1), 0.022, 0.022, 5, dark, false); }
    for i in 0..8 { w.prism(Vec3::ZERO, p(i * 2), 0.005, 0.005, 3, [0.80, 0.82, 0.84], false); }
    (f, w)
}
