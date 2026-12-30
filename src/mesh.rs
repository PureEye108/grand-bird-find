//! Low poly mesh building. Every triangle has its own flat normal and colour.
use macroquad::math::*;

pub type C3 = [f32; 3];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Vtx {
    pub p: [f32; 3],
    /// xyz normal, w = how much the wind moves this point
    pub n: [f32; 4],
    /// rgb colour, a = 255 lit by the sun ... 0 glows by itself
    pub c: [u8; 4],
}

pub struct Rng(pub u32);
impl Rng {
    pub fn u(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 / 16777216.0
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[(self.u() as usize) % v.len()]
    }
}

pub fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffffff) as f32 / 16777216.0
}
pub fn hash3(p: Vec3) -> f32 {
    let q = (p * 997.0).round();
    hash2(q.x as i32 ^ ((q.z as i32) << 7), q.y as i32 ^ ((q.z as i32) >> 3))
}
/// smooth noise, 0..1
pub fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (a, b) = (hash2(xi as i32, yi as i32), hash2(xi as i32 + 1, yi as i32));
    let (c, d) = (hash2(xi as i32, yi as i32 + 1), hash2(xi as i32 + 1, yi as i32 + 1));
    a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn mixc(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn mulc(a: C3, k: f32) -> C3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[derive(Clone, Copy)]
pub struct Ring {
    pub c: Vec3,
    pub u: Vec3,
    pub v: Vec3,
}

#[derive(Clone, Default)]
pub struct Mesh {
    pub v: Vec<Vtx>,
    pub wind: f32,
    pub glow: f32,
    /// small random change of brightness per triangle
    pub vary: f32,
    /// round leaf crowns in this mesh (middle, size): they can hide a bird
    pub crowns: Vec<(Vec3, Vec3)>,
}

impl Mesh {
    pub fn new() -> Self {
        Mesh { v: Vec::new(), wind: 0.0, glow: 0.0, vary: 0.035, crowns: Vec::new() }
    }
    pub fn tri_w(&mut self, a: Vec3, b: Vec3, c: Vec3, col: C3, w: [f32; 3]) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let k = 1.0 + self.vary * (hash3((a + b + c) / 3.0) * 2.0 - 1.0);
        let cc = [
            (col[0] * k * 255.0).clamp(0.0, 255.0) as u8,
            (col[1] * k * 255.0).clamp(0.0, 255.0) as u8,
            (col[2] * k * 255.0).clamp(0.0, 255.0) as u8,
            ((1.0 - self.glow) * 255.0) as u8,
        ];
        for (p, w) in [(a, w[0]), (b, w[1]), (c, w[2])] {
            self.v.push(Vtx { p: p.to_array(), n: [n.x, n.y, n.z, w], c: cc });
        }
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: C3) {
        let w = self.wind;
        self.tri_w(a, b, c, col, [w, w, w]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: C3) {
        self.tri(a, b, c, col);
        self.tri(a, c, d, col);
    }
    pub fn add(&mut self, o: &Mesh, m: Mat4) {
        for v in &o.v {
            let p = m.transform_point3(Vec3::from(v.p));
            let n = m.transform_vector3(vec3(v.n[0], v.n[1], v.n[2])).normalize_or_zero();
            self.v.push(Vtx { p: p.to_array(), n: [n.x, n.y, n.z, v.n[3]], c: v.c });
        }
    }
    /// tapered tube from a to b
    pub fn prism(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, col: C3, caps: bool) {
        let d = (b - a).normalize_or_zero();
        let t = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let u = d.cross(t).normalize();
        let v = d.cross(u);
        let pt = |c: Vec3, r: f32, i: usize| {
            let an = i as f32 / sides as f32 * std::f32::consts::TAU;
            c + (u * an.cos() + v * an.sin()) * r
        };
        for i in 0..sides {
            let (a0, a1, b0, b1) = (pt(a, ra, i), pt(a, ra, i + 1), pt(b, rb, i), pt(b, rb, i + 1));
            self.quad(a0, a1, b1, b0, col);
            if caps {
                self.tri(a, a1, a0, col);
                self.tri(b, b0, b1, col);
            }
        }
    }
    pub fn boxm(&mut self, c: Vec3, h: Vec3, col: C3) {
        let p = |x: f32, y: f32, z: f32| c + vec3(x * h.x, y * h.y, z * h.z);
        let f: [[[f32; 3]; 4]; 6] = [
            [[1., -1., -1.], [1., 1., -1.], [1., 1., 1.], [1., -1., 1.]],
            [[-1., -1., 1.], [-1., 1., 1.], [-1., 1., -1.], [-1., -1., -1.]],
            [[-1., 1., -1.], [-1., 1., 1.], [1., 1., 1.], [1., 1., -1.]],
            [[-1., -1., 1.], [-1., -1., -1.], [1., -1., -1.], [1., -1., 1.]],
            [[-1., -1., 1.], [1., -1., 1.], [1., 1., 1.], [-1., 1., 1.]],
            [[1., -1., -1.], [-1., -1., -1.], [-1., 1., -1.], [1., 1., -1.]],
        ];
        for q in f {
            self.quad(
                p(q[0][0], q[0][1], q[0][2]),
                p(q[1][0], q[1][1], q[1][2]),
                p(q[2][0], q[2][1], q[2][2]),
                p(q[3][0], q[3][1], q[3][2]),
                col,
            );
        }
    }
    /// round faceted ball. f(unit position, normal) gives the colour.
    pub fn blob(&mut self, c: Vec3, r: Vec3, sub: u32, jit: f32, seed: u32, f: &dyn Fn(Vec3, Vec3) -> C3) {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let vs: Vec<Vec3> = [
            [-1., t, 0.], [1., t, 0.], [-1., -t, 0.], [1., -t, 0.], [0., -1., t], [0., 1., t],
            [0., -1., -t], [0., 1., -t], [t, 0., -1.], [t, 0., 1.], [-t, 0., -1.], [-t, 0., 1.],
        ]
        .iter()
        .map(|a| Vec3::from(*a).normalize())
        .collect();
        let fs: [[usize; 3]; 20] = [
            [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4],
            [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8],
            [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
        ];
        let mut tris: Vec<[Vec3; 3]> = fs.iter().map(|f| [vs[f[0]], vs[f[1]], vs[f[2]]]).collect();
        for _ in 0..sub {
            let mut n = Vec::with_capacity(tris.len() * 4);
            for [a, b, c] in tris {
                let (ab, bc, ca) = ((a + b).normalize(), (b + c).normalize(), (c + a).normalize());
                n.push([a, ab, ca]);
                n.push([b, bc, ab]);
                n.push([c, ca, bc]);
                n.push([ab, bc, ca]);
            }
            tris = n;
        }
        let sd = vec3(seed as f32 * 0.37, seed as f32 * 0.11, seed as f32 * 0.73);
        let j = |p: Vec3| p * (1.0 + jit * (hash3(p + sd) * 2.0 - 1.0));
        for [a, b, cc] in tris {
            let (pa, pb, pc) = (j(a), j(b), j(cc));
            let n = (pb - pa).cross(pc - pa).normalize_or_zero();
            let col = f((a + b + cc) / 3.0, n);
            self.tri(c + pa * r, c + pb * r, c + pc * r, col);
        }
    }
    /// skin stretched over rings. f(centre of the face, normal) gives the colour.
    pub fn loft(&mut self, rings: &[Ring], sides: usize, f: &dyn Fn(Vec3, Vec3) -> C3) {
        let pt = |r: &Ring, i: usize| {
            let an = i as f32 / sides as f32 * std::f32::consts::TAU;
            r.c + r.u * an.cos() + r.v * an.sin()
        };
        let mut face = |m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3| {
            let n = (b - a).cross(c - a).normalize_or_zero();
            m.tri(a, b, c, f((a + b + c) / 3.0, n));
        };
        // which way round the rings go: keep every face looking outward
        let ax = rings[rings.len() - 1].c - rings[0].c;
        let flip = rings[0].u.cross(rings[0].v).dot(ax) < 0.0;
        let mut face = |m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3| if flip { face(m, a, c, b) } else { face(m, a, b, c) };
        for k in 0..rings.len() - 1 {
            for i in 0..sides {
                let (a0, a1) = (pt(&rings[k], i), pt(&rings[k], i + 1));
                let (b0, b1) = (pt(&rings[k + 1], i), pt(&rings[k + 1], i + 1));
                face(self, a0, a1, b1);
                face(self, a0, b1, b0);
            }
        }
        let (r0, r1) = (rings[0], rings[rings.len() - 1]);
        for i in 0..sides {
            face(self, r0.c, pt(&r0, i + 1), pt(&r0, i));
            face(self, r1.c, pt(&r1, i), pt(&r1, i + 1));
        }
    }
    /// flat fan that glows softly (dust, sun sparkle): bright in the middle
    pub fn mote(&mut self, c: Vec3, right: Vec3, up: Vec3, r: f32, col: C3, a: f32) {
        let cc = |k: f32| [
            (col[0] * 255.0) as u8, (col[1] * 255.0) as u8, (col[2] * 255.0) as u8, (a * k * 255.0) as u8,
        ];
        for i in 0..6 {
            let a0 = i as f32 / 6.0 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / 6.0 * std::f32::consts::TAU;
            let p0 = c + (right * a0.cos() + up * a0.sin()) * r;
            let p1 = c + (right * a1.cos() + up * a1.sin()) * r;
            self.v.push(Vtx { p: c.to_array(), n: [0.; 4], c: cc(1.0) });
            self.v.push(Vtx { p: p0.to_array(), n: [0.; 4], c: cc(0.0) });
            self.v.push(Vtx { p: p1.to_array(), n: [0.; 4], c: cc(0.0) });
        }
    }
}
