//! Shared pieces for birds: one folded feather, a smooth curve, a mossy branch.
use crate::mesh::*;
use macroquad::math::*;

/// One folded-paper feather: six small faces with a raised middle line.
pub fn feather(m: &mut Mesh, root: Vec3, dir: Vec3, nrm: Vec3, len: f32, w: f32, lift: f32, col: C3, edge: C3) {
    let s = dir.cross(nrm).normalize_or_zero() * w * 0.5;
    let up = nrm * lift;
    let c = root + dir * len * 0.5 + up * 0.9 + nrm * w * 0.10;
    let (l, r) = (root + dir * len * 0.45 - s + up * 0.4, root + dir * len * 0.45 + s + up * 0.4);
    let (l2, r2) = (root + dir * len * 0.85 - s * 0.62 + up * 0.8, root + dir * len * 0.85 + s * 0.62 + up * 0.8);
    let tip = root + dir * len + up;
    m.tri(root, c, l, col);
    m.tri(root, r, c, mulc(col, 0.94));
    m.tri(l, c, l2, col);
    m.tri(r, r2, c, mulc(col, 0.94));
    m.tri(l2, c, tip, edge);
    m.tri(r2, tip, c, mulc(edge, 0.94));
}

/// smooth value through the points
pub fn curve(p: &[[f32; 4]], t: f32) -> [f32; 4] {
    let n = p.len() - 1;
    let x = t.clamp(0.0, 1.0) * n as f32;
    let i = (x as usize).min(n - 1);
    let f = x - i as f32;
    let g = |k: i32| p[k.clamp(0, n as i32) as usize];
    let (a, b, c, d) = (g(i as i32 - 1), g(i as i32), g(i as i32 + 1), g(i as i32 + 2));
    let mut o = [0.0; 4];
    for k in 0..4 {
        o[k] = 0.5 * (2.0 * b[k] + (c[k] - a[k]) * f + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * f * f
            + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * f * f * f);
    }
    o
}

/// how the branch bends; the middle (t = 0.5) is where the bird stands
fn lie_y(t: f32, rad: f32) -> f32 {
    let b = |t: f32| 0.07 * (t * 2.2).sin() - 0.06 * t;
    b(t) - b(0.5) - rad
}
fn lie_x(t: f32) -> f32 {
    0.05 * ((t * 4.0).sin() - 2f32.sin())
}

/// A branch with moss and lichen, lying along z. Top of the branch is at y = 0.
pub fn mossy_branch(len: f32, seed: u32) -> Mesh {
    let mut m = Mesh::new();
    m.vary = 0.06;
    let mut r = Rng(seed);
    let bark: C3 = [0.60, 0.55, 0.47];
    let lichen: C3 = [0.80, 0.82, 0.74];
    let moss: C3 = [0.42, 0.62, 0.22];
    let n = 44;
    let mut rings = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let rad = 0.03 - 0.012 * t;
        let rj = rad * (0.88 + 0.24 * hash2(i, 3));
        rings.push(Ring { c: vec3(lie_x(t), lie_y(t, rad), (t - 0.5) * len), u: vec3(rj, 0.0, 0.0), v: vec3(0.0, rad, 0.0) });
    }
    m.loft(&rings, 8, &|p, n| {
        let k = noise(p.z * 7.0 + 3.0, p.x * 40.0 + n.y * 2.0) * 0.7 + 0.3 * hash3(p);
        if n.y > 0.2 && k > 0.68 { moss } else if k < 0.27 { lichen } else { mulc(bark, 0.92 + 0.16 * k) }
    });
    // moss cushions
    for _ in 0..34 {
        let t = r.f();
        let z = (t - 0.5) * len;
        if z.abs() < 0.13 {
            continue;
        }
        let rad = 0.03 - 0.012 * t;
        let y = lie_y(t, rad);
        let s = r.r(0.010, 0.024);
        m.blob(vec3(lie_x(t), y + rad * 0.8, z), vec3(s, s * 0.6, s * 1.25), 1, 0.2, r.u(), &|_, n| {
            if n.y > 0.4 { mulc(moss, 1.12) } else { mulc(moss, 0.85) }
        });
    }
    // a twig with leaves
    let leaf: C3 = [0.40, 0.66, 0.22];
    for (z0, dir) in [(-len * 0.22, 1.0f32), (len * 0.42, -1.0)] {
        let tt = z0 / len + 0.5;
        let a = vec3(lie_x(tt), lie_y(tt, 0.03 - 0.012 * tt), z0);
        let b = a + vec3(-0.10, 0.16, 0.06 * dir);
        m.prism(a, b, 0.007, 0.004, 4, bark, false);
        m.wind = 0.004;
        for k in 0..4 {
            let p = a.lerp(b, 0.35 + 0.2 * k as f32);
            let out = vec3(-0.3 + 0.2 * k as f32, 0.35, dir * if k % 2 == 0 { 1.0 } else { -1.0 }).normalize();
            let sidev = out.cross(Vec3::Y).normalize() * 0.022;
            let tip = p + out * 0.085;
            let midp = p + out * 0.04 + vec3(0.0, 0.008, 0.0);
            let c = if k % 2 == 0 { leaf } else { mulc(leaf, 0.85) };
            m.tri(p, midp + sidev, tip, c);
            m.tri(p, tip, midp - sidev, mulc(c, 0.9));
        }
        m.wind = 0.0;
    }
    m
}
