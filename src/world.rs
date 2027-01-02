//! Plants and rocks, all from code.
use crate::mesh::*;
use macroquad::math::*;

pub const LEAF: [C3; 6] = [
    [0.36, 0.64, 0.24],
    [0.25, 0.53, 0.24],
    [0.52, 0.72, 0.25],
    [0.19, 0.45, 0.27],
    [0.44, 0.66, 0.30],
    [0.30, 0.58, 0.20],
];
const TRUNK: [C3; 3] = [[0.50, 0.37, 0.27], [0.58, 0.50, 0.42], [0.42, 0.30, 0.22]];

pub fn crown(m: &mut Mesh, c: Vec3, r: Vec3, col: C3, sub: u32, seed: u32) {
    m.crowns.push((c, r));
    m.blob(c, r, sub, 0.22, seed, &|p, n| {
        let k = 0.80 + 0.30 * (n.y * 0.5 + 0.5) + 0.06 * p.x;
        let c2 = mixc(col, [0.70, 0.82, 0.30], (n.y * 0.25).max(0.0));
        mulc(c2, k)
    });
}

pub fn broadleaf(m: &mut Mesh, r: &mut Rng, base: Vec3, h: f32, sub: u32) {
    let tc = r.pick(&TRUNK);
    let lean = vec3(r.r(-0.08, 0.08), 1.0, r.r(-0.08, 0.08));
    let mid = base + lean * h * 0.30 + vec3(r.r(-0.2, 0.2), 0.0, r.r(-0.2, 0.2));
    let top = base + lean * h * 0.62;
    let tr = h * 0.032 + 0.06;
    m.wind = 0.0;
    m.prism(base - Vec3::Y * 0.4, mid, tr * 1.25, tr * 0.85, 6, tc, false);
    m.prism(mid, top, tr * 0.85, tr * 0.5, 6, tc, false);
    let col = r.pick(&LEAF);
    let cr = h * r.r(0.24, 0.32);
    let nb = if sub == 0 { 3 } else { 4 + (r.u() % 2) as usize };
    for i in 0..nb {
        let a = i as f32 / nb as f32 * std::f32::consts::TAU + r.f();
        let off = if i == 0 {
            vec3(0.0, cr * 0.55, 0.0)
        } else {
            vec3(a.cos() * cr * 0.75, r.r(-0.25, 0.3) * cr, a.sin() * cr * 0.75)
        };
        let rr = cr * r.r(0.75, 1.05);
        if i > 0 && sub > 0 {
            m.wind = 0.0;
            m.prism(mid.lerp(top, 0.6), top + off * 0.8, tr * 0.4, tr * 0.2, 4, tc, false);
        }
        m.wind = 0.10 + h * 0.012;
        crown(m, top + off, vec3(rr, rr * 0.78, rr), mulc(col, r.r(0.9, 1.08)), sub, r.u());
    }
    m.wind = 0.0;
}

/// very tall forest tree with a pale trunk and a wide flat crown
pub fn giant(m: &mut Mesh, r: &mut Rng, base: Vec3, h: f32, sub: u32) {
    let tc: C3 = [0.68, 0.62, 0.54];
    let top = base + vec3(r.r(-0.6, 0.6), h * 0.74, r.r(-0.6, 0.6));
    let tr = h * 0.028 + 0.1;
    m.wind = 0.0;
    for k in 0..4 {
        // buttress roots
        let a = k as f32 * 1.57 + r.f();
        let d = vec3(a.cos(), 0.0, a.sin());
        m.tri(base + d * tr * 3.2 - Vec3::Y * 0.3, base + Vec3::Y * h * 0.14 + d * tr * 0.6, base + d.cross(Vec3::Y) * tr * 0.5, mulc(tc, 0.85));
    }
    m.prism(base - Vec3::Y * 0.5, top, tr * 1.2, tr * 0.6, 7, tc, false);
    let col = r.pick(&LEAF);
    let cr = h * 0.30;
    for i in 0..6 {
        let a = i as f32 / 5.0 * std::f32::consts::TAU;
        let off = if i == 5 { vec3(0.0, cr * 0.25, 0.0) } else { vec3(a.cos() * cr * 0.8, r.r(-0.1, 0.15) * cr, a.sin() * cr * 0.8) };
        m.wind = 0.0;
        m.prism(top - Vec3::Y * h * 0.08, top + off * 0.8, tr * 0.35, tr * 0.2, 4, tc, false);
        m.wind = 0.22;
        let rr = cr * r.r(0.6, 0.8);
        crown(m, top + off, vec3(rr, rr * 0.5, rr), mulc(col, r.r(0.9, 1.05)), sub, r.u());
    }
    m.wind = 0.0;
}

pub fn palm(m: &mut Mesh, r: &mut Rng, base: Vec3, h: f32) {
    let tc: C3 = [0.62, 0.52, 0.40];
    let bend = vec3(r.r(-1.0, 1.0), 0.0, r.r(-1.0, 1.0)).normalize_or_zero() * h * 0.18;
    let mut p = base - Vec3::Y * 0.3;
    m.wind = 0.0;
    for i in 0..5 {
        let t = (i + 1) as f32 / 5.0;
        let q = base + Vec3::Y * h * t + bend * t * t;
        m.prism(p, q, 0.20 - 0.012 * i as f32, 0.19 - 0.012 * i as f32, 6, mulc(tc, 1.0 - 0.06 * (i % 2) as f32), false);
        p = q;
    }
    let col: C3 = [0.38, 0.66, 0.22];
    let nf = 9;
    for i in 0..nf {
        let a = i as f32 / nf as f32 * std::f32::consts::TAU + r.f() * 0.4;
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = out.cross(Vec3::Y);
        let len = h * r.r(0.38, 0.5);
        let rise = r.r(0.15, 0.6);
        let mut a0 = p;
        let mut w0 = 0.10;
        for s in 1..=4 {
            let t = s as f32 / 4.0;
            let q = p + out * len * t + Vec3::Y * len * (rise * t - 0.75 * t * t);
            let w1 = len * 0.17 * (1.0 - (t - 0.35).abs() * 1.4).max(0.04);
            let ridge = Vec3::Y * len * 0.035;
            let wa = 0.12 * (t - 0.25).max(0.0);
            let wb = 0.12 * t;
            let c = mulc(col, r.r(0.88, 1.08));
            m.tri_w(a0 + ridge, q + ridge, q + side * w1, c, [wa, wb, wb]);
            m.tri_w(a0 + ridge, q + side * w1, a0 + side * w0, c, [wa, wb, wa]);
            let c2 = mulc(c, 0.86);
            m.tri_w(a0 + ridge, q - side * w1, q + ridge, c2, [wa, wb, wb]);
            m.tri_w(a0 + ridge, a0 - side * w0, q - side * w1, c2, [wa, wa, wb]);
            a0 = q;
            w0 = w1;
        }
    }
    m.wind = 0.0;
    // coconuts
    for i in 0..3 {
        let a = i as f32 * 2.1;
        m.blob(p + vec3(a.cos() * 0.22, -0.25, a.sin() * 0.22), Vec3::splat(0.16), 0, 0.0, 5, &|_, _| [0.55, 0.50, 0.22]);
    }
}

/// wild banana or giant taro: a few very large leaves
pub fn bigleaf(m: &mut Mesh, r: &mut Rng, base: Vec3, h: f32) {
    let col: C3 = [0.42, 0.72, 0.26];
    let n = 5 + (r.u() % 3) as usize;
    m.wind = 0.0;
    m.prism(base - Vec3::Y * 0.2, base + Vec3::Y * h * 0.35, 0.10, 0.07, 5, [0.50, 0.62, 0.30], false);
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU + r.f();
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = out.cross(Vec3::Y);
        let len = h * r.r(0.55, 0.8);
        let up = r.r(0.5, 1.3);
        let p0 = base + Vec3::Y * h * 0.33;
        let mut a0 = p0;
        let mut w0 = 0.03;
        for s in 1..=3 {
            let t = s as f32 / 3.0;
            let q = p0 + out * len * t * 0.8 + Vec3::Y * len * (up * t - 0.9 * t * t);
            let w1 = [0.24, 0.28, 0.02][s - 1] * len;
            let c = mulc(col, r.r(0.9, 1.1));
            let (wa, wb) = (0.08 * (t - 0.33), 0.08 * t);
            m.tri_w(a0, q, q + side * w1 + Vec3::Y * 0.05, c, [wa, wb, wb]);
            m.tri_w(a0, q + side * w1 + Vec3::Y * 0.05, a0 + side * w0, c, [wa, wb, wa]);
            m.tri_w(a0, q - side * w1 + Vec3::Y * 0.05, q, mulc(c, 0.88), [wa, wb, wb]);
            m.tri_w(a0, a0 - side * w0, q - side * w1 + Vec3::Y * 0.05, mulc(c, 0.88), [wa, wa, wb]);
            a0 = q;
            w0 = w1;
        }
    }
}

pub fn bush(m: &mut Mesh, r: &mut Rng, base: Vec3, s: f32, flowers: Option<C3>) {
    let col = r.pick(&LEAF);
    let n = 1 + (r.u() % 3) as usize;
    for i in 0..n {
        let off = vec3(r.r(-0.5, 0.5), r.r(0.25, 0.5), r.r(-0.5, 0.5)) * s * if i == 0 { 0.0 } else { 1.0 };
        let rr = s * r.r(0.55, 0.9);
        m.wind = 0.05;
        crown(m, base + off + Vec3::Y * rr * 0.5, vec3(rr, rr * 0.72, rr), mulc(col, r.r(0.9, 1.1)), 1, r.u());
        if let Some(fc) = flowers {
            m.glow = 0.25;
            for _ in 0..6 {
                let d = vec3(r.r(-1.0, 1.0), r.r(0.1, 1.0), r.r(-1.0, 1.0)).normalize();
                let p = base + off + Vec3::Y * rr * 0.5 + d * vec3(rr, rr * 0.72, rr) * 1.02;
                m.blob(p, Vec3::splat(0.07 * s.max(0.8)), 0, 0.0, 1, &|_, n| mulc(fc, 0.9 + 0.2 * n.y));
            }
            m.glow = 0.0;
        }
    }
    m.wind = 0.0;
}

pub fn tuft(m: &mut Mesh, r: &mut Rng, base: Vec3, s: f32, col: C3) {
    let n = 5;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU + r.f();
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = out.cross(Vec3::Y) * 0.07 * s;
        let tip = base + out * s * r.r(0.25, 0.5) + Vec3::Y * s * r.r(0.45, 0.8);
        let c = mulc(col, r.r(0.85, 1.15));
        m.tri_w(base + side, base - side, tip, c, [0.0, 0.0, 0.07 * s]);
    }
}

pub fn fern(m: &mut Mesh, r: &mut Rng, base: Vec3, s: f32) {
    let col: C3 = [0.30, 0.62, 0.22];
    let n = 7;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU + r.f();
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = out.cross(Vec3::Y);
        let len = s * r.r(0.7, 1.0);
        let midp = base + out * len * 0.5 + Vec3::Y * len * 0.42;
        let tip = base + out * len + Vec3::Y * len * 0.18;
        let c = mulc(col, r.r(0.85, 1.15));
        m.tri_w(base, midp + side * len * 0.16, midp - side * len * 0.16, c, [0.0, 0.03, 0.03]);
        m.tri_w(midp + side * len * 0.16, tip, midp - side * len * 0.16, mulc(c, 1.08), [0.03, 0.07, 0.03]);
    }
}

pub fn rock(m: &mut Mesh, r: &mut Rng, c: Vec3, s: f32) {
    let col: C3 = [0.60, 0.59, 0.57];
    let g = r.r(0.85, 1.1);
    m.blob(c, vec3(s * r.r(0.8, 1.3), s * r.r(0.5, 0.8), s * r.r(0.8, 1.3)), 1, 0.22, r.u(), &|_, n| {
        if n.y > 0.75 { [0.50, 0.62, 0.34] } else { mulc(col, g * (0.86 + 0.14 * n.y)) }
    });
}


/// upright flower spikes on a bush, as in the photos of the sunbirds. Returns the seat of a bird beside a flower.
pub fn flower_bush(m: &mut Mesh, r: &mut Rng, base: Vec3, s: f32, face: Vec3) -> Vec3 {
    bush(m, r, base, s, None);
    let cols: [C3; 3] = [[0.98, 0.45, 0.16], [0.96, 0.32, 0.22], [1.0, 0.62, 0.20]];
    let c = r.pick(&cols);
    let mut seat = base;
    for i in 0..7 {
        let a = i as f32 * 0.9;
        let off = if i == 0 { face * s * 0.75 } else { vec3(a.cos(), 0.0, a.sin()) * s * 0.55 };
        let p = base + off + Vec3::Y * s * 0.9;
        let top = p + vec3(off.x * 0.15, s * r.r(0.55, 0.8), off.z * 0.15);
        m.wind = 0.0;
        m.prism(p - Vec3::Y * s * 0.5, top, 0.011, 0.006, 4, [0.48, 0.60, 0.28], false);
        m.glow = 0.15;
        for k in 0..14 {
            let t = 0.35 + 0.65 * k as f32 / 14.0;
            let an = k as f32 * 2.4;
            let q = p.lerp(top, t);
            // keep the side of the bird free
            if i == 0 && t > 0.5 && t < 0.8 && vec3(an.cos(), 0.0, an.sin()).dot(face) > 0.0 { continue; }
            let d = vec3(an.cos(), 0.35, an.sin()).normalize();
            m.prism(q, q + d * 0.055, 0.006, 0.012, 5, c, true);
        }
        m.glow = 0.0;
        if i == 0 {
            let q = p.lerp(top, 0.60);
            let face = (vec3(-face.z, 0.0, face.x) * 0.9 + face * 0.45).normalize();
            let e = q + face * 0.13 + Vec3::Y * 0.015;
            m.prism(q, e, 0.005, 0.004, 4, [0.48, 0.60, 0.28], true);
            m.prism(e, e + face * 0.045 + Vec3::Y * 0.03, 0.005, 0.012, 5, c, true);
            seat = q.lerp(e, 0.66) + Vec3::Y * 0.004;
        }
    }
    seat
}

pub fn tree_fern(m: &mut Mesh, r: &mut Rng, base: Vec3, h: f32) {
    m.wind = 0.0;
    let top = base + Vec3::Y * h;
    m.prism(base - Vec3::Y * 0.3, top, 0.14, 0.10, 6, [0.36, 0.27, 0.20], false);
    let col: C3 = [0.34, 0.62, 0.24];
    for i in 0..11 {
        let a = i as f32 / 11.0 * std::f32::consts::TAU + r.f() * 0.3;
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = out.cross(Vec3::Y);
        let len = h * r.r(0.55, 0.75);
        let mut a0 = top;
        let mut w0 = 0.05;
        for s in 1..=4 {
            let t = s as f32 / 4.0;
            let q = top + out * len * t + Vec3::Y * len * (0.55 * t - 0.75 * t * t);
            let w1 = len * 0.16 * (1.0 - t).max(0.05) * if s == 1 { 1.0 } else { 1.15 };
            let (wa, wb) = (0.10 * (t - 0.25), 0.10 * t);
            let c = mulc(col, r.r(0.88, 1.10));
            m.tri_w(a0, q, q + side * w1, c, [wa, wb, wb]);
            m.tri_w(a0, q + side * w1, a0 + side * w0, c, [wa, wb, wa]);
            m.tri_w(a0, q - side * w1, q, mulc(c, 0.88), [wa, wb, wb]);
            m.tri_w(a0, a0 - side * w0, q - side * w1, mulc(c, 0.88), [wa, wa, wb]);
            a0 = q;
            w0 = w1;
        }
    }
}

/// dry branch or dead tree: `h` high, the seat is at the end of the side arm
pub fn snag(m: &mut Mesh, base: Vec3, h: f32, arm: Vec3) -> Vec3 {
    let c: C3 = [0.62, 0.57, 0.50];
    m.wind = 0.0;
    let r = 0.05 + h * 0.018;
    m.prism(base - Vec3::Y * 0.3, base + vec3(0.1, h, 0.05), r, r * 0.35, 6, c, true);
    let a = base + vec3(0.06, h * 0.68, 0.03);
    let e = a + arm + Vec3::Y * h * 0.13;
    m.prism(a, e, r * 0.45, 0.016, 5, c, true);
    m.prism(a - Vec3::Y * h * 0.2, a - Vec3::Y * h * 0.05 - arm * 0.7, r * 0.4, 0.014, 5, c, true);
    a.lerp(e, 0.86) + Vec3::Y * (r * 0.45 * 0.14 + 0.016 * 0.86 + 0.002)
}

pub fn house(m: &mut Mesh, r: &mut Rng, c: Vec3, w: f32, d: f32, h: f32) {
    let walls: [C3; 5] = [[0.98, 0.88, 0.62], [0.72, 0.88, 0.90], [0.98, 0.78, 0.68], [0.95, 0.94, 0.88], [0.80, 0.90, 0.72]];
    let wc = r.pick(&walls);
    m.wind = 0.0;
    m.boxm(c + Vec3::Y * h * 0.5, vec3(w, h * 0.5 + 0.3, d), wc);
    m.boxm(c + Vec3::Y * (h + 0.06), vec3(w + 0.12, 0.10, d + 0.12), mulc(wc, 0.86));
    let rc: C3 = r.pick(&[[0.82, 0.40, 0.28], [0.70, 0.34, 0.26], [0.45, 0.58, 0.66]]);
    let (a, y0, y1) = (c + Vec3::Y * (h + 0.15), 0.0, w * 0.55);
    let p = |x: f32, y: f32, z: f32| a + vec3(x, y, z);
    let (wx, dz) = (w + 0.35, d + 0.35);
    m.quad(p(-wx, y0, -dz), p(-wx, y0, dz), p(0.0, y1, dz), p(0.0, y1, -dz), rc);
    m.quad(p(0.0, y1, -dz), p(0.0, y1, dz), p(wx, y0, dz), p(wx, y0, -dz), mulc(rc, 0.92));
    m.tri(p(-wx, y0, dz), p(wx, y0, dz), p(0.0, y1, dz), wc);
    m.tri(p(-wx, y0, -dz), p(0.0, y1, -dz), p(wx, y0, -dz), wc);
    let floors = (h / 2.8) as i32;
    for f in 0..floors.max(1) {
        for s in [-1.0f32, 1.0] {
            for k in -1..=1 {
                let y = 1.4 + f as f32 * 2.8;
                let z = k as f32 * d * 0.6;
                if f == 0 && k == 0 {
                    m.boxm(c + vec3(s * w, 1.0, z), vec3(0.04, 1.05, 0.45), [0.46, 0.32, 0.24]);
                } else {
                    m.boxm(c + vec3(s * w, y, z), vec3(0.04, 0.50, 0.38), [0.42, 0.62, 0.72]);
                    m.boxm(c + vec3(s * w, y - 0.56, z), vec3(0.09, 0.05, 0.46), [0.97, 0.96, 0.92]);
                }
            }
        }
    }
}

/// round woven basket boat of Da Nang
pub fn basket_boat(m: &mut Mesh, c: Vec3, tilt: f32) {
    let mut b = Mesh::new();
    let col: C3 = [0.62, 0.45, 0.28];
    let n = 12;
    let ring = |r: f32, y: f32, i: usize| {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        vec3(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..n {
        for (r0, y0, r1, y1, k) in [(0.0, 0.0, 0.65, 0.05, 0.8), (0.65, 0.05, 1.0, 0.32, 0.92), (1.0, 0.32, 1.08, 0.62, 1.0)] {
            let c2 = mulc(col, k * if i % 2 == 0 { 1.0 } else { 0.93 });
            b.quad(ring(r0, y0, i), ring(r0, y0, i + 1), ring(r1, y1, i + 1), ring(r1, y1, i), c2);
        }
        b.prism(ring(1.08, 0.62, i), ring(1.08, 0.62, i + 1), 0.045, 0.045, 5, [0.20, 0.45, 0.62], false);
    }
    b.boxm(vec3(0.0, 0.36, 0.0), vec3(0.95, 0.03, 0.12), [0.76, 0.60, 0.40]);
    m.add(&b, Mat4::from_translation(c) * Mat4::from_rotation_x(tilt));
}

pub fn fishing_boat(m: &mut Mesh, c: Vec3, yaw: f32) { boat(m, c, yaw, true) }
/// with a cabin, or open with benches and painted eyes
pub fn boat(m: &mut Mesh, c: Vec3, yaw: f32, cabin: bool) {
    let mut b = Mesh::new();
    let hull: C3 = [0.16, 0.45, 0.70];
    let pts = [(-3.2f32, 0.75f32, 0.95f32), (-1.5, 1.05, 0.85), (1.2, 1.0, 0.85), (3.0, 0.45, 1.15), (3.8, 0.05, 1.45)];
    for w in pts.windows(2) {
        for s in [-1.0f32, 1.0] {
            let (a, d) = (w[0], w[1]);
            let (a0, a1) = (vec3(a.0, -0.3, a.1 * 0.55 * s), vec3(a.0, a.2, a.1 * s));
            let (d0, d1) = (vec3(d.0, -0.3, d.1 * 0.55 * s), vec3(d.0, d.2, d.1 * s));
            b.quad(a0, d0, d1, a1, hull);
            b.quad(a1, d1, d1 + Vec3::Y * 0.14, a1 + Vec3::Y * 0.14, [0.92, 0.30, 0.22]);
        }
        b.quad(vec3(w[0].0, 0.6, -w[0].1 * 0.9), vec3(w[1].0, 0.6, -w[1].1 * 0.9), vec3(w[1].0, 0.6, w[1].1 * 0.9), vec3(w[0].0, 0.6, w[0].1 * 0.9), [0.78, 0.62, 0.42]);
    }
    b.quad(vec3(-3.2, -0.3, -0.41), vec3(-3.2, -0.3, 0.41), vec3(-3.2, 0.95, 0.75), vec3(-3.2, 0.95, -0.75), hull);
    if cabin {
        b.boxm(vec3(-1.6, 1.25, 0.0), vec3(0.9, 0.65, 0.65), [0.96, 0.95, 0.90]);
        b.boxm(vec3(-1.6, 1.95, 0.0), vec3(1.05, 0.06, 0.80), [0.92, 0.55, 0.25]);
    } else {
        for x in [-1.9f32, -0.25, 1.35] { b.boxm(vec3(x, 0.72, 0.0), vec3(0.17, 0.05, 0.86), [0.66, 0.48, 0.32]); }
        for s in [-1.0f32, 1.0] { b.blob(vec3(3.02, 0.76, 0.42 * s), vec3(0.20, 0.12, 0.05), 1, 0.0, 1, &|_, _| [0.98, 0.97, 0.92]); b.blob(vec3(3.06, 0.76, 0.46 * s), vec3(0.08, 0.08, 0.04), 1, 0.0, 1, &|_, _| [0.10, 0.10, 0.12]); }
        // motor and handle at the back
        b.boxm(vec3(-3.30, 1.02, 0.0), vec3(0.18, 0.22, 0.15), [0.24, 0.26, 0.30]);
        b.prism(vec3(-3.35, 0.9, 0.0), vec3(-3.60, -0.9, 0.0), 0.05, 0.05, 5, [0.30, 0.32, 0.36], true);
        b.prism(vec3(-3.15, 1.12, 0.0), vec3(-2.45, 1.16, 0.12), 0.025, 0.025, 5, [0.20, 0.20, 0.22], true);
    }
    m.add(&b, Mat4::from_translation(c) * Mat4::from_rotation_y(yaw));
}
