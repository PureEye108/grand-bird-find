//! The places. 3 to 8 are in wild.rs. Son Tra is the real map of the mountain, ten times smaller; the other two are hand-made, 600 x 900 m, with the true habitats: see land.rs and hab.rs.
//! 0 Son Tra forest road, 1 Da Nang beach and river, 2 Bach Ma mountain forest.
use crate::hab::Hab;
pub use crate::land::*;
use crate::mesh::*;
use crate::world::*;
use macroquad::math::*;

/// how many places there are
pub const NP: usize = 11;
/// half width from west to east, half length from south to north
pub fn sx(kind: usize) -> f32 { if kind == 0 { 720.0 } else { 300.0 } }
pub fn sz(kind: usize) -> f32 { if kind == 0 { 360.0 } else { 450.0 } }
const SIZE: f32 = 300.0;
const SZ: f32 = 450.0;
const CELL: f32 = 30.0;
/// one grid for all places
const GX: f32 = 720.0;
const GZ: f32 = 450.0;
const NC: usize = 48;
const NZ: usize = 30;

pub struct Perch { pub kind: &'static str, pub pos: Vec3, /// direction from the bird to the path
    pub open: Vec3, /// direction of the branch, away from the tree
    pub along: Vec3, pub hab: Hab }

/// size: 0 big things, 1 small things (only near), 2 the simple picture of the forest far away
pub struct Chunk { pub mesh: Mesh, pub c: Vec3, pub r: f32, pub size: u8, /// middle of the square on the ground
    pub mid: Vec2 }

pub struct Place {
    pub kind: usize,
    pub chunks: Vec<Chunk>,
    pub far: Mesh,
    pub perches: Vec<Perch>,
    pub crowns: Vec<(Vec3, Vec3)>,
    /// trunks, poles, rocks, houses: middle on the ground, radius, height
    pub solid: Vec<(Vec3, f32, f32)>,
    /// points to walk along
    pub path: Vec<Vec3>,
    pub start: (Vec3, f32),
    /// buckets of `crowns` and `solid` for quick questions
    grid_c: Vec<Vec<u32>>,
    grid_s: Vec<Vec<u32>>,
}

pub fn cell(x: f32, z: f32) -> usize {
    let i = |v: f32, h: f32, n: usize| (((v + h) / CELL) as i32).clamp(0, n as i32 - 1) as usize;
    i(z, GZ, NZ) * NC + i(x, GX, NC)
}

pub struct Build { pub big: Vec<Mesh>, pub small: Vec<Mesh>, pub solid: Vec<(Vec3, f32, f32)>, pub perches: Vec<Perch>, pub far: Mesh, pub r: Rng }

impl Build {
    fn count(&self, w: &str) { if std::env::var("COUNT").is_ok() { println!("{:>9} triangles before {w}", self.big.iter().chain(&self.small).map(|m| m.v.len() / 3).sum::<usize>()); } }
    fn new(seed: u32) -> Build {
        let v = |y: f32| (0..NC * NZ).map(|_| { let mut m = Mesh::new(); m.vary = y; m }).collect::<Vec<_>>();
        Build { big: v(0.05), small: v(0.05), solid: vec![], perches: vec![], far: Mesh::new(), r: Rng(seed) }
    }
    pub fn b(&mut self, p: Vec3) -> (&mut Mesh, &mut Rng) { (&mut self.big[cell(p.x, p.z)], &mut self.r) }
    pub fn s(&mut self, p: Vec3) -> (&mut Mesh, &mut Rng) { (&mut self.small[cell(p.x, p.z)], &mut self.r) }
    pub fn perch(&mut self, kind: &'static str, pos: Vec3, open: Vec3) { self.perches.push(Perch { kind, pos, open, along: Vec3::ZERO, hab: Hab::Sky }); }
    pub fn ground(&mut self, kind: usize, col: &dyn Fn(Vec3, Vec3) -> C3) {
        let c = 2.0;
        let (hx, hz) = (sx(kind), sz(kind));
        let n = (hx * 2.0 / c) as i32;
        for iz in 0..(hz * 2.0 / c) as i32 {
            for ix in 0..n {
                let (x0, z0) = (-hx + ix as f32 * c, -hz + iz as f32 * c);
                let p = |x: f32, z: f32| vec3(x, height(kind, x, z), z);
                let (a, b, e, d) = (p(x0, z0), p(x0 + c, z0), p(x0 + c, z0 + c), p(x0, z0 + c));
                if a.y.max(b.y).max(e.y).max(d.y) < -1.15 && water(kind) > -1.0 { continue; }
                let m = &mut self.big[cell(x0 + 1.0, z0 + 1.0)];
                for [u, v, w] in if (ix + iz) % 2 == 0 { [[a, e, b], [a, d, e]] } else { [[a, d, b], [b, d, e]] } {
                    m.tri(u, v, w, col((u + v + w) / 3.0, (v - u).cross(w - u).normalize()));
                }
            }
        }
    }
    /// bird seat on a twig that sticks out of a crown towards the path
    pub fn twig(&mut self, kind: &'static str, c: Vec3, r: Vec3, open: Vec3, up: f32) {
        let d = (open + Vec3::Y * up).normalize();
        let k = 1.0 / (d / r).length();
        let a = c + d * k * 0.85;
        let e = c + d * k * 1.12 + open * 0.55 + Vec3::Y * 0.10;
        let (m, _) = self.b(c);
        m.wind = 0.0;
        let thick = if kind == "canopy" || kind == "bough" { 1.9 } else { 1.0 };
        let e = e + open * 0.25;
        m.prism(a, e, 0.030 * thick, 0.014 * thick, 5, [0.50, 0.38, 0.28], true);
        self.perch(kind, a.lerp(e, 0.82) + Vec3::Y * 0.018 * thick, open);
        self.perches.last_mut().unwrap().along = (e - a).normalize();
    }
}

// ---------- shape of the ground ----------
pub const ROAD_W: f32 = 2.6;
/// the middle of a way at a number (z, or metres along the road) and its level right side
pub type Along<'a> = &'a dyn Fn(f32) -> (Vec3, Vec3);
fn by_z(f: fn(f32) -> f32) -> impl Fn(f32) -> (Vec3, Vec3) { move |z| (vec3(f(z), 0.0, z), Vec3::X) }
/// all roads of Son Tra in one line: metres -> point and side
fn by_road(l: &[&[Vec3]]) -> (f32, impl Fn(f32) -> (Vec3, Vec3) + use<>) {
    let v: Vec<Vec<Vec3>> = l.iter().map(|q| q.to_vec()).collect();
    let len: f32 = v.iter().map(|q| (q.len() - 1) as f32 * 2.5).sum();
    (len, move |s: f32| {
        let mut s = s.clamp(0.0, len - 0.01) / 2.5;
        for q in &v {
            let n = (q.len() - 1) as f32;
            if s < n { let i = s as usize; let d = q[i + 1] - q[i]; return (q[i].lerp(q[i + 1], s - i as f32), vec3(-d.z, 0.0, d.x).normalize_or(Vec3::X)); }
            s -= n;
        }
        (v[0][0], Vec3::X)
    })
}
pub const PATH_W: f32 = 1.2;
pub fn path_x(z: f32) -> f32 { 15.0 * (z * 0.022).sin() + 6.0 * (z * 0.061 + 2.0).sin() }
pub fn path_y(z: f32) -> f32 { 40.0 + 0.045 * z + 3.0 * (z * 0.021).sin() }
pub fn water(kind: usize) -> f32 { if kind == 2 || kind == 5 { -99.0 } else { 0.0 } }

impl Place {
    fn near<'a>(g: &'a [Vec<u32>], a: Vec3, b: Vec3) -> impl Iterator<Item = u32> + 'a {
        let i = |v: f32, h: f32, n: usize| (((v + h) / CELL) as i32).clamp(0, n as i32 - 1) as usize;
        let (x0, x1) = (i(a.x.min(b.x), GX, NC), i(a.x.max(b.x), GX, NC));
        let (z0, z1) = (i(a.z.min(b.z), GZ, NZ), i(a.z.max(b.z), GZ, NZ));
        (z0..=z1).flat_map(move |z| (x0..=x1).flat_map(move |x| g[z * NC + x].iter().copied()))
    }
    /// is this point inside a tree crown?
    pub fn leaves(&self, p: Vec3, more: f32) -> bool { Self::near(&self.grid_c, p, p).any(|i| { let (c, r) = self.crowns[i as usize]; ((p - c) / (r + Vec3::splat(more))).length_squared() < 1.0 }) }
    /// is the straight line from a to b free of leaves, trunks and ground? b itself may touch something
    pub fn clear(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let l = d.length();
        if l < 0.01 { return true; }
        let n = (l / 0.8).ceil() as i32;
        for i in 1..n {
            let p = a + d * (i as f32 / n as f32);
            if p.y < height(self.kind, p.x, p.z) - 0.05 { return false; }
        }
        for i in Self::near(&self.grid_c, a, b) {
            let (c, r) = self.crowns[i as usize];
            let (o, e) = ((a - c) / (r * 0.97), d / (r * 0.97));
            let (qa, qb, qc) = (e.dot(e), o.dot(e), o.dot(o) - 1.0);
            let disc = qb * qb - qa * qc;
            if disc > 0.0 {
                let s = disc.sqrt();
                if (-qb - s) / qa < 1.0 - 0.12 / l && (-qb + s) / qa > 0.0 { return false; }
            }
        }
        for i in Self::near(&self.grid_s, a, b) {
            let (c, r, h) = self.solid[i as usize];
            let (dx, dz) = (d.x, d.z);
            let q = dx * dx + dz * dz;
            if q < 1e-4 { continue; }
            let t = (((c.x - a.x) * dx + (c.z - a.z) * dz) / q).clamp(0.0, 1.0);
            let p = a + d * t;
            if t < 1.0 - 0.15 / l && vec2(p.x - c.x, p.z - c.z).length() < r && p.y < c.y + h { return false; }
        }
        true
    }
    /// keep a walking person out of trunks and houses
    pub fn push_out(&self, p: &mut Vec3, rad: f32) -> bool {
        let mut hit = false;
        for i in Self::near(&self.grid_s, *p, *p).collect::<Vec<_>>() {
            let (c, r, h) = self.solid[i as usize];
            let v = vec2(p.x - c.x, p.z - c.z);
            let l = v.length();
            if l < r + rad && p.y < c.y + h && l > 1e-4 {
                let k = (r + rad) / l;
                p.x = c.x + v.x * k;
                p.z = c.z + v.y * k;
                hit = true;
            }
        }
        hit
    }

    /// the shortest way along roads (and trails) of Son Tra
    pub fn route(&self, a: Vec3, b: Vec3, wheels: bool) -> Vec<Vec3> {
        use std::collections::BinaryHeap;
        use std::cmp::Reverse;
        type Net = (Vec<Vec3>, Vec<Vec<u32>>, usize);
        static NET: std::sync::OnceLock<Net> = std::sync::OnceLock::new();
        if self.kind != 0 { return vec![b, a]; }
        let (p, next, nr) = NET.get_or_init(|| {
            let (mut p, mut id) = (vec![], vec![]);
            for (k, r) in roads().iter().enumerate() { for q in r { p.push(*q); id.push(k); } }
            let nr = p.len();
            for (k, w) in ways(0).iter().enumerate() { for q in &w.p { p.push(*q); id.push(100 + k); } }
            let mut n = vec![vec![]; p.len()];
            for i in 0..p.len() { for j in i + 1..p.len() {
                let d = vec2(p[i].x - p[j].x, p[i].z - p[j].z).length();
                if (id[i] == id[j] && j == i + 1) || (id[i] != id[j] && d < 3.4) { n[i].push(j as u32); n[j].push(i as u32); }
            } }
            (p, n, nr)
        });
        let lim = if wheels { *nr } else { p.len() };
        let near = |q: Vec3| (0..lim).min_by(|a, b| p[*a].distance_squared(q).total_cmp(&p[*b].distance_squared(q))).unwrap();
        let (s, e) = (near(a), near(b));
        let mut dist = vec![u32::MAX; p.len()];
        let mut from = vec![usize::MAX; p.len()];
        let mut h = BinaryHeap::from([Reverse((0u32, s))]);
        dist[s] = 0;
        while let Some(Reverse((d, i))) = h.pop() {
            if i == e { break; }
            if d > dist[i] { continue; }
            for j in &next[i] { let j = *j as usize; if j >= lim { continue; } let w = d + (p[i].distance(p[j]) * if j >= *nr { 130.0 } else { 100.0 }) as u32; if w < dist[j] { dist[j] = w; from[j] = i; h.push(Reverse((w, j))); } }
        }
        let mut v = vec![b];
        let mut c = e;
        while c != usize::MAX { v.push(p[c]); c = from[c]; }
        v
    }

    pub fn build(kind: usize) -> Place {
        let mut b = Build::new([20261229, 777123, 90210, 31, 47, 53, 61, 71, 83, 97, 109][kind]);
        let (mut path, start) = match kind { 0 => son_tra(&mut b), 1 => beach(&mut b), 2 => bach_ma(&mut b), _ => crate::wild::build(&mut b, kind) };
        for w in ways(kind) { path.extend(w.p.iter().step_by(2)); if w.p.len() % 2 == 0 { path.push(*w.p.last().unwrap()); } }
        let mut crowns = vec![];
        let mut chunks = vec![];
        let wide = if kind == 0 { canopy() } else { vec![] };
        for (list, size) in [(std::mem::take(&mut b.big), 0u8), (std::mem::take(&mut b.small), 1), (wide, 2)] {
            for (i, mut m) in list.into_iter().enumerate() {
                crowns.append(&mut m.crowns);
                if m.v.is_empty() { continue; }
                let (mut lo, mut hi) = (Vec3::splat(1e9), Vec3::splat(-1e9));
                for v in &m.v { lo = lo.min(v.p.into()); hi = hi.max(v.p.into()); }
                chunks.push(Chunk { mesh: m, c: (lo + hi) * 0.5, r: (hi - lo).length() * 0.5, size, mid: vec2((i % NC) as f32 * CELL - GX + CELL * 0.5, (i / NC) as f32 * CELL - GZ + CELL * 0.5) });
            }
        }
        let mut p = Place { kind, chunks, far: b.far, perches: vec![], crowns, solid: b.solid, path, start, grid_c: vec![vec![]; NC * NZ], grid_s: vec![vec![]; NC * NZ] };
        for (i, (c, r)) in p.crowns.iter().enumerate() { put(&mut p.grid_c, *c, r.x.max(r.z), i as u32); }
        for (i, (c, r, _)) in p.solid.iter().enumerate() { put(&mut p.grid_s, *c, *r + 0.5, i as u32); }
        let river: Vec<Vec3> = if kind == crate::hoian::K { crate::isle::isle().ring.iter().map(|q| *q - Vec3::Y * 0.3).collect() } else { vec![] };
        // keep only seats that people can really see from the path
        for q in b.perches {
            let body = q.pos + Vec3::Y * 0.10;
            let (mut n, mut ok) = (0, 0);
            // at the river people look from a boat, too
            for e in p.path.iter().chain(&river) {
                let d = e.distance(body);
                if d > 7.0 && d < 30.0 {
                    n += 1;
                    if p.clear(*e + Vec3::Y * 1.45, body) { ok += 1; }
                }
            }
            let mut q = q;
            q.hab = if q.kind == "soar" { Hab::Sky } else { hab(kind, q.pos.x, q.pos.z) };
            if matches!(q.kind, "soar" | "herd" | "pool" | "rest" | "mound") || (n > 0 && ok * 10 >= n * 4) { p.perches.push(q); }
        }
        p
    }
}
fn put(g: &mut [Vec<u32>], c: Vec3, r: f32, i: u32) {
    let k = |v: f32, h: f32, n: usize| (((v + h) / CELL) as i32).clamp(0, n as i32 - 1) as usize;
    for z in k(c.z - r, GZ, NZ)..=k(c.z + r, GZ, NZ) { for x in k(c.x - r, GX, NC)..=k(c.x + r, GX, NC) { g[z * NC + x].push(i); } }
}

const FLOWERS: [C3; 4] = [[0.98, 0.36, 0.45], [1.0, 0.80, 0.25], [0.99, 0.97, 0.95], [0.93, 0.30, 0.20]];

pub fn water_sheet(m: &mut Mesh, x0: f32, x1: f32, z0: f32, z1: f32, y: f32, c: f32, wave: f32, col: &dyn Fn(f32, f32) -> C3) {
    m.wind = wave;
    m.vary = 0.035;
    let (nx, nz) = (((x1 - x0) / c) as i32, ((z1 - z0) / c) as i32);
    for i in 0..nx {
        for k in 0..nz {
            let p = |i: i32, k: i32| vec3(x0 + i as f32 * c, y + 0.10 * (hash2(i, k) - 0.5), z0 + k as f32 * c);
            let (a, b, e, d) = (p(i, k), p(i + 1, k), p(i + 1, k + 1), p(i, k + 1));
            let cc = col(a.x + c * 0.5, a.z + c * 0.5);
            m.tri(a, e, b, cc);
            m.tri(a, d, e, cc);
        }
    }
    m.wind = 0.0;
}

fn wires(b: &mut Build, kind: usize, way: Along, off: f32, zr: (f32, f32), step: f32) {
    let sag = |a: Vec3, c: Vec3, t: f32| a.lerp(c, t) - Vec3::Y * 1.1 * (1.0 - (2.0 * t - 1.0).powi(2));
    let mut z = zr.0;
    let mut last: Option<(Vec3, Vec3)> = None;
    while z < zr.1 {
        let (q, side) = way(z);
        let (x, zz) = (q.x + side.x * off, q.z + side.z * off);
        let p = vec3(x, height(kind, x, zz), zz);
        let top = p + Vec3::Y * 7.0;
        b.solid.push((p, 0.16, 7.0));
        let m = &mut b.big[cell(x, zz)];
        m.prism(p - Vec3::Y * 0.5, top, 0.16, 0.10, 6, [0.72, 0.70, 0.66], true);
        m.prism(top - Vec3::Y * 0.5 - side * 0.9, top - Vec3::Y * 0.5 + side * 0.9, 0.05, 0.05, 4, [0.45, 0.36, 0.28], true);
        for s in [-0.8f32, 0.8] {
            m.prism(top + side * s - Vec3::Y * 0.5, top + side * s - Vec3::Y * 0.30, 0.05, 0.04, 5, [0.85, 0.88, 0.86], true);
        }
        let open = -side * off.signum();
        if let Some((l, ls)) = last {
            for s in [-0.8f32, 0.8] {
                let (a, c) = (l + ls * s + Vec3::Y * 6.7, top + side * s - Vec3::Y * 0.3);
                for k in 0..10 {
                    let (p, q) = (sag(a, c, k as f32 / 10.0), sag(a, c, (k + 1) as f32 / 10.0));
                    b.big[cell(p.x, p.z)].prism(p, q, 0.018, 0.018, 3, [0.16, 0.15, 0.17], false);
                }
                if s * off < 0.0 { for t in [0.3f32, 0.6] { b.perch("wire", sag(a, c, t) + Vec3::Y * 0.020, open); } }
            }
        }
        last = Some((p, side));
        z += step;
    }
}

/// grass and small flowers beside a way
fn verge(b: &mut Build, kind: usize, n: usize, at: Along, w0: f32, w1: f32, zr: (f32, f32)) {
    for _ in 0..n {
        let z = b.r.r(zr.0, zr.1);
        let s = if b.r.f() < 0.5 { -1.0 } else { 1.0 };
        let (q, side) = at(z);
        let q = q + side * s * (w0 + 0.15 + (w1 - w0) * b.r.f() * b.r.f());
        let (x, z) = (q.x, q.z);
        if way_d(kind, x, z) < 0.1 || height(kind, x, z) < 0.3 || (kind == 0 && (yard(x, z) > 0.3 || road_d(x, z) < ROAD_W + 0.1 || hab(0, x, z) == Hab::Sand)) { continue; }
        let p = vec3(x, height(kind, x, z), z);
        // no grass in front of a seat on the ground
        if b.perches.iter().any(|q| (q.pos.z - z).abs() < 0.8 && vec2(q.pos.x - x, q.pos.z - z).length() < 0.8 && q.pos.y < p.y + 0.8) { continue; }
        let f = b.r.f();
        let (m, r) = b.s(p);
        if f < 0.10 {
            m.glow = 0.3;
            let c = r.pick(&FLOWERS);
            m.prism(p, p + Vec3::Y * 0.28, 0.012, 0.01, 3, [0.4, 0.65, 0.25], false);
            m.blob(p + Vec3::Y * 0.30, Vec3::splat(0.055), 0, 0.0, 1, &|_, _| c);
            m.glow = 0.0;
        } else {
            let sz = r.r(0.25, 0.55);
            tuft(m, r, p, sz, [0.58, 0.80, 0.34]);
        }
    }
}

// ---------- 0: Son Tra, the real map ----------
/// the forest seen from far away: one simple green skin for each square
fn canopy() -> Vec<Mesh> {
    let mut v: Vec<Mesh> = (0..NC * NZ).map(|_| { let mut m = Mesh::new(); m.vary = 0.06; m }).collect();
    let top = |x: f32, z: f32| {
        let y = height(0, x, z);
        if y < 0.4 { return y.max(-0.6); }
        y + match hab(0, x, z) { Hab::Forest | Hab::Stream => 6.0 + 5.0 * noise(x * 0.13, z * 0.13), Hab::Edge if road_d(x, z) > 5.0 => 3.0 + 3.0 * noise(x * 0.13, z * 0.13), Hab::Park => 2.0 * noise(x * 0.2, z * 0.2), _ => 0.0 }
    };
    let col = |x: f32, z: f32| -> C3 {
        let y = height(0, x, z);
        match hab(0, x, z) { Hab::Sand => [0.96, 0.88, 0.68], Hab::Rocks => if y < 1.2 { [0.60, 0.58, 0.55] } else { [0.44, 0.58, 0.36] }, Hab::Park => mixc([0.62, 0.76, 0.42], [0.94, 0.80, 0.68], smooth((noise(x * 0.3, z * 0.3) - 0.45) * 5.0)), Hab::Edge => [0.44, 0.66, 0.30], _ => mixc([0.30, 0.50, 0.24], [0.42, 0.62, 0.28], noise(x * 0.09, z * 0.09)) }
    };
    let c = 7.5;
    for iz in 0..96 { for ix in 0..192 {
        let (x0, z0) = (-720.0 + ix as f32 * c, -360.0 + iz as f32 * c);
        let p = |x: f32, z: f32| vec3(x, top(x, z), z);
        let (a, b, e, d) = (p(x0, z0), p(x0 + c, z0), p(x0 + c, z0 + c), p(x0, z0 + c));
        if a.y.max(b.y).max(e.y).max(d.y) < 0.0 { continue; }
        let m = &mut v[cell(x0 + 1.0, z0 + 1.0)];
        let k = col(x0 + c * 0.5, z0 + c * 0.5);
        if (ix + iz) % 2 == 0 { m.tri(a, e, b, k); m.tri(a, d, e, k); } else { m.tri(a, d, b, k); m.tri(b, d, e, k); }
    } }
    v
}

fn son_tra(b: &mut Build) -> (Vec<Vec3>, (Vec3, f32)) {
    let (earth, grass, floor, sand): (C3, C3, C3, C3) = ([0.76, 0.60, 0.42], [0.50, 0.72, 0.30], [0.34, 0.50, 0.24], [0.96, 0.88, 0.68]);
    let stone: C3 = [0.60, 0.58, 0.55];
    b.ground(0, &|p, n| {
        if yard(p.x, p.z) > 0.6 { return [0.86, 0.76, 0.58]; }
        let rd = road_d(p.x, p.z);
        match hab(0, p.x, p.z) {
            Hab::Wet => mixc([0.60, 0.52, 0.40], [0.58, 0.66, 0.36], smooth((p.y - 0.15) / 0.5)),
            Hab::Sand => if p.y < 0.30 { mulc(sand, 0.86) } else { sand },
            Hab::Rocks => if way_d(0, p.x, p.z) > 0.8 { mulc(stone, 0.92 + 0.14 * noise(p.x, p.z)) } else { earth },
            Hab::Stream => mixc([0.56, 0.52, 0.44], floor, smooth((stream_d(p.x, p.z) - 0.6) / 2.4)),
            Hab::Park => mixc(grass, [0.70, 0.74, 0.44], noise(p.x * 0.12, p.z * 0.12)),
            _ => {
                let d = rd - ROAD_W;
                if d < 5.5 && n.y < 0.84 { return mixc(earth, [0.66, 0.50, 0.35], noise(p.x * 0.7, p.z * 0.7)); }
                if n.y < 0.70 && p.y < 7.0 { return stone; }
                mixc(grass, floor, smooth((d - 3.0) / 8.0) * smooth((coast(p.x, p.z) - 6.0) / 18.0))
            }
        }
    });
    b.count("// the roads");
    // the roads
    for (ri, r) in roads().iter().enumerate() {
        let n = r.len();
        let side = |i: usize| { let d = r[(i + 1).min(n - 1)] - r[i.saturating_sub(1)]; vec3(-d.z, 0.0, d.x).normalize_or(Vec3::X) };
        let up = Vec3::Y * (0.05 + 0.006 * ri as f32);
        // white lines stop where this road meets another one
        let free = |p: Vec3| roads().iter().enumerate().all(|(k, q)| k == ri || !q.windows(2).any(|s| { let e = s[1] - s[0]; let t = ((p - s[0]).dot(e) / e.length_squared()).clamp(0.0, 1.0); let d = p - s[0] - e * t; vec2(d.x, d.z).length() < ROAD_W }));
        for i in 0..n - 1 {
            let (p, q, s0, s1) = (r[i], r[i + 1], side(i), side(i + 1));
            let m = &mut b.big[cell((p.x + q.x) * 0.5, (p.z + q.z) * 0.5)];
            let col = mulc([0.70, 0.67, 0.64], 0.95 + 0.08 * noise(i as f32 * 0.7, ri as f32 * 9.0));
            m.quad(p - s0 * ROAD_W + up, p + s0 * ROAD_W + up, q + s1 * ROAD_W + up, q - s1 * ROAD_W + up, col);
            for s in [-1.0f32, 1.0] {
                let e = s * (ROAD_W - 0.28);
                if !free(p + s0 * e) || !free(q + s1 * e) { continue; }
                let u = up + Vec3::Y * 0.012;
                m.quad(p + s0 * (e - 0.07) + u, p + s0 * (e + 0.07) + u, q + s1 * (e + 0.07) + u, q + s1 * (e - 0.07) + u, [0.95, 0.93, 0.86]);
            }
        }
    }
    // the sea: small waves near the coast, large ones far out
    let sea = |x: f32, z: f32| mixc([0.55, 0.88, 0.86], [0.20, 0.62, 0.80], smooth(-coast(x, z) / 55.0));
    b.far.wind = 10.18;
    b.far.vary = 0.035;
    for iz in 0..60 { for ix in 0..112 {
        let c = 14.0;
        let (x0, z0) = (-784.0 + ix as f32 * c, -420.0 + iz as f32 * c);
        if coast(x0 + 7.0, z0 + 7.0) > 16.0 && z0 < 350.0 { continue; }
        let p = |i: i32, k: i32| vec3(-784.0 + i as f32 * c, 0.10 * (hash2(i, k) - 0.5), -420.0 + k as f32 * c);
        let (a, d, e, f) = (p(ix, iz), p(ix + 1, iz), p(ix + 1, iz + 1), p(ix, iz + 1));
        let k = sea(x0 + 7.0, z0 + 7.0);
        b.far.tri(a, e, d, k);
        b.far.tri(a, f, e, k);
    } }
    b.far.wind = 0.0;
    for iz in -9..9 { for ix in -10..10 {
        let c = 200.0;
        let (x0, z0) = (ix as f32 * c, iz as f32 * c);
        // the middle is already there
        let q = |x: f32, z: f32| vec3(x, -0.35, z);
        b.far.wind = 10.0;
        b.far.quad(q(x0, z0), q(x0, z0 + c), q(x0 + c, z0 + c), q(x0 + c, z0), [0.20, 0.62, 0.80]);
    } }
    b.far.wind = 0.0;
    // the city goes on in the south, mountains stand in the north west
    for (x0, x1) in [(-360.0f32, -226.0f32), (-622.0, -470.0)] {
        b.far.boxm(vec3((x0 + x1) * 0.5, 0.6, 660.0), vec3((x1 - x0) * 0.5, 1.3, 302.0), [0.62, 0.74, 0.48]);
        for i in 0..60 {
            let (x, z) = (b.r.r(x0 + 8.0, x1 - 8.0), b.r.r(366.0, 900.0));
            let h = b.r.r(5.0, 14.0) + if i % 6 == 3 { b.r.r(12.0, 40.0) } else { 0.0 };
            let w = b.r.r(4.0, 7.0);
            let c = b.r.pick(&[[0.95, 0.90, 0.80], [0.80, 0.88, 0.92], [0.97, 0.82, 0.74], [0.88, 0.90, 0.84]]);
            b.far.boxm(vec3(x, h * 0.5 + 1.0, z), vec3(w, h * 0.5 + 1.0, w), c);
        }
    }
    for (x, z, s, h) in [(-1250.0f32, -520.0f32, 330.0f32, 190.0f32), (-1420.0, -200.0, 300.0, 150.0), (-1050.0, -900.0, 330.0, 150.0), (-1500.0, 180.0, 300.0, 170.0), (-1380.0, 620.0, 280.0, 110.0)] {
        b.far.blob(vec3(x, -8.0, z), vec3(s, h, s * 0.8), 3, 0.10, h as u32, &|_, n| mulc([0.38, 0.56, 0.44], 0.85 + 0.2 * n.y));
    }
    let all: Vec<&[Vec3]> = roads().iter().map(|r| &r[..]).collect();
    let (len, way) = by_road(&all);
    // posts with a red top on the open side: also seats
    let mut i = 0;
    let mut s = 1.0;
    while s < len {
        let (q, side) = way(s);
        s += 4.0;
        i += 1;
        let low = |k: f32| height(0, q.x + side.x * k * 9.0, q.z + side.z * k * 9.0);
        let k = if low(1.0) < low(-1.0) { 1.0f32 } else { -1.0 };
        if q.y - low(k) < 0.9 { continue; }
        let o = q + side * k * (ROAD_W + 0.75);
        if road_d(o.x, o.z) < ROAD_W + 0.5 || way_d(0, o.x, o.z) < 0.5 || yard(o.x, o.z) > 0.0 { continue; }
        let m = &mut b.big[cell(o.x, o.z)];
        m.boxm(o + Vec3::Y * 0.28, vec3(0.09, 0.30, 0.09), [0.96, 0.95, 0.92]);
        m.boxm(o + Vec3::Y * 0.66, vec3(0.092, 0.09, 0.092), [0.88, 0.24, 0.18]);
        b.solid.push((o, 0.12, 0.74));
        if i % 9 == 4 { let o = o + side * k * 0.9; b.perch("rail", vec3(o.x, height(0, o.x, o.z), o.z), -side * k); }
    }
    // wires: along the coast road and through the town
    let (l0, w0) = by_road(&[&roads()[0][..]]);
    let _ = l0;
    wires(b, 0, &w0, -ROAD_W - 1.5, (6.0, 700.0), 27.0);
    wires(b, 0, &w0, ROAD_W + 1.5, (840.0, 1300.0), 27.0);
    let (lt, wt) = by_road(&[road("town")]);
    wires(b, 0, &wt, ROAD_W + 1.5, (10.0, lt - 6.0), 27.0);
    b.count("// streams with st");
    // streams with stones
    for s in streams() {
        for (i, w) in s.windows(2).enumerate() {
            let (p, q) = (w[0] + Vec3::Y * 0.28, w[1] + Vec3::Y * 0.28);
            if road_d(p.x, p.z).min(road_d(q.x, q.z)) < ROAD_W + 0.3 || q.y < 0.02 { continue; }
            let d = (q - p).normalize();
            let e = vec3(-d.z, 0.0, d.x).normalize() * 0.9;
            let m = &mut b.big[cell(p.x, p.z)];
            m.glow = 0.15;
            m.quad(p - e, p + e, q + e, q - e, mulc([0.62, 0.88, 0.90], 0.92 + 0.12 * hash2(i as i32, 5)));
            m.glow = 0.0;
            let e = e / 0.9;
            for k in 0..2 {
                let sg = if (i + k) % 2 == 0 { -1.0f32 } else { 1.0 };
                let o = p.lerp(q, b.r.f()) + e * sg * b.r.r(1.1, 1.8);
                if way_d(0, o.x, o.z) < 0.7 || road_d(o.x, o.z) < ROAD_W + 0.9 { continue; }
                let o = vec3(o.x, height(0, o.x, o.z) + 0.10, o.z);
                let sz = b.r.r(0.35, 0.65);
                let mut m = Mesh::new();
                m.vary = 0.05;
                rock(&mut m, &mut b.r, o, sz);
                let y = top_of(&m, o.x, o.z).unwrap_or(o.y + sz * 0.5);
                b.big[cell(o.x, o.z)].add(&m, Mat4::IDENTITY);
                if way_d(0, o.x, o.z) < 14.0 || road_d(o.x, o.z) < 16.0 { b.perch(if i % 4 == 0 { "low" } else { "rock" }, vec3(o.x, y, o.z), if way_d(0, o.x, o.z) < 14.0 { to_way(0, o) } else { -e * sg }); }
                if sz > 0.5 { b.solid.push((o, sz * 0.8, sz * 0.4)); }
            }
            // low twigs over the water
            if i % 4 == 1 {
                let sg = if i % 8 == 1 { -1.0f32 } else { 1.0 };
                let o = p + e * sg * 2.6;
                if way_d(0, o.x, o.z) < 0.6 || road_d(o.x, o.z) < ROAD_W + 1.2 { continue; }
                let o = vec3(o.x, height(0, o.x, o.z), o.z);
                let open = if way_d(0, o.x, o.z) < 20.0 { to_way(0, o) } else { -e * sg };
                let (m, r) = b.b(o);
                bush(m, r, o, 0.6, None);
                let top = o + Vec3::Y * 0.52;
                let t = top + open * 0.3 + Vec3::Y * 0.45;
                m.prism(top, t, 0.016, 0.009, 4, [0.52, 0.40, 0.28], true);
                b.perch("shrub", top.lerp(t, 0.94) + Vec3::Y * 0.011, open);
            }
        }
    }
    b.count("// houses of the t");
    // houses of the town
    let mut homes: Vec<Vec3> = vec![];
    for iz in 0..18 { for ix in 0..34 {
        let (x, z) = (-600.0 + ix as f32 * 15.5 + 3.0 * hash2(ix, iz), 132.0 + iz as f32 * 13.0);
        if hash2(ix, iz + 40) < 0.22 || coast(x, z) < 17.0 { continue; }
        let ok = |x: f32, z: f32| town(x, z) && road_d(x, z) > ROAD_W + 5.5 && way_d(0, x, z) > 2.5 && stream_d(x, z) > 4.0 && yard(x, z) <= 0.0 && coast(x, z) > 12.0;
        if !(ok(x, z) && [-4.5f32, 4.5].iter().all(|d| ok(x + d, z) && ok(x, z + d))) { continue; }
        let p = vec3(x, height(0, x, z), z);
        let h = [6.0, 3.4, 8.8, 6.0, 3.4][(ix + iz * 3) as usize % 5];
        let (m, r) = b.b(p);
        house(m, r, p, 4.0, 4.4, h);
        for k in [-0.55f32, 0.0, 0.55] { b.solid.push((p + Vec3::Z * 4.4 * k, 4.5, h + 2.0)); }
        homes.push(p);
    } }
    b.count("// trees");
    // trees
    for _ in 0..30000 {
        let (x, z) = (b.r.r(-700.0, 716.0), b.r.r(-352.0, 356.0));
        if coast(x, z) < 6.0 { continue; }
        let y = height(0, x, z);
        let (rd, wd) = (road_d(x, z), way_d(0, x, z));
        if rd < ROAD_W + 3.4 || y < 2.0 || yard(x, z) > 0.0 || stream_d(x, z) < 2.6 || wd < 1.7 { continue; }
        let here = hab(0, x, z);
        if here == Hab::Sand || homes.iter().any(|h| (h.x - x).abs() < 7.4 && (h.z - z).abs() < 7.8) { continue; }
        let sea = coast(x, z);
        let near = rd.min(wd);
        let thin = match here { Hab::Forest | Hab::Stream => if near > 30.0 { 0.62 } else { 0.30 }, Hab::Park => 0.72, _ => if sea < 26.0 { 0.60 } else { 0.42 } };
        if b.r.f() < thin { continue; }
        let sub = if near < 8.5 { 1 } else { 0 };
        let p = vec3(x, y, z);
        let k = b.r.f();
        let big = k < 0.08 && here == Hab::Forest && rd > 9.0 && wd > 3.5;
        let (n0, v0);
        {
            let (m, r) = b.b(p);
            n0 = m.crowns.len();
            v0 = m.v.len();
            if sea < 24.0 && y < 6.5 && k < 0.6 { let h = r.r(6.0, 9.5); palm(m, r, p, h); }
            else if big { let h = r.r(20.0, 28.0); giant(m, r, p, h, sub); }
            else {
                let mut h = if here == Hab::Forest { r.r(7.0, 15.0) } else { r.r(4.8, 9.0) };
                // branches over a road or trail must be higher than a person on a scooter: a taller tree, or none
                let ry = if rd < 14.0 { on_road(x, z).0.y } else { y };
                let wy = if wd < 11.0 { let q = ways(0).iter().flat_map(|w| w.p.iter()).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).unwrap(); q.y } else { y };
                for (gap, floor) in [(rd - ROAD_W, ry), (wd - 1.2, wy.max(y))] {
                    if gap < h * 0.62 { h = h.max((floor + 2.8 - y) / 0.25); }
                }
                if h > 16.0 { continue; }
                broadleaf(m, r, p, h, sub);
            }
        }
        // no leaves at the height of the eyes over a road or trail: take this tree away again
        if near < 16.0 {
            let m = &mut b.big[cell(p.x, p.z)];
            let hit = m.crowns[n0..].iter().any(|(c, r)| {
                let (x0, x1, z0, z1) = ((c.x - r.x) as i32 - 1, (c.x + r.x) as i32 + 1, (c.z - r.z) as i32 - 1, (c.z + r.z) as i32 + 1);
                (z0..=z1).any(|z| (x0..=x1).any(|x| {
                    let (x, z) = (x as f32, z as f32);
                    let low = c.y - r.y < height(0, x, z) + 3.0;
                    low && (road_d(x, z) < 2.6 || way_d(0, x, z) < 0.8) && ((vec3(x, height(0, x, z) + 1.7, z) - *c) / (*r + Vec3::splat(0.2))).length_squared() < 1.0
                }))
            });
            if hit { m.v.truncate(v0); m.crowns.truncate(n0); continue; }
        }
        b.solid.push((p, if big { 0.85 } else { 0.32 }, if big { 15.0 } else { 4.0 }));
        // seats on the side of the road
        if (rd < 15.0 || wd < 10.0) && b.r.f() < 0.55 {
            let open = if rd < 15.0 { let q = on_road(x, z).0; vec3(q.x - x, 0.0, q.z - z).normalize_or(Vec3::X) } else { to_way(0, p) };
            let cr = b.big[cell(p.x, p.z)].crowns[n0..].iter().copied().max_by(|a, c| a.0.dot(open).total_cmp(&c.0.dot(open)));
            if let Some((c, r)) = cr {
                let kinds = ["canopy", "bough", "canopy", "branch", "bough"];
                let kd = kinds[(b.r.u() % 5) as usize];
                let up = b.r.r(-0.1, 0.5);
                b.twig(kd, c, r, open, up);
            }
        }
    }
    b.count("under(b, 0");
    under(b, 0, 7600, &way, ROAD_W + 1.4, 17.0, (0.0, len));
    b.count("seats(b, 0");
    seats(b, 0, &way, ROAD_W, (len / 24.0) as i32, (0.0, len));
    school(b);
    b.count("trails(b, 0");
    trails(b, 0);
    b.count("for s in streams()");
    for s in streams() { let m = s[0]; shallows(b, 0, 14, (m.x - 14.0, m.x + 14.0), (m.z - 14.0, m.z + 14.0), Vec3::ZERO); }
    b.count("verge(b, 0");
    verge(b, 0, 30000, &way, ROAD_W, ROAD_W + 3.4, (0.0, len));
    let mut s = 12.0;
    let mut i = 0;
    while s < len {
        let (q, side) = way(s + 8.0 * hash2(i, 14));
        s += 32.0;
        i += 1;
        let k = if i % 3 == 2 { 1.0f32 } else { -1.0 };
        let o = q + side * k * (ROAD_W + 1.8);
        if stream_d(o.x, o.z) < 5.0 || yard(o.x, o.z) > 0.0 || road_d(o.x, o.z) < ROAD_W + 1.4 || way_d(0, o.x, o.z) < 0.8 { continue; }
        let p = vec3(o.x, height(0, o.x, o.z), o.z);
        let h = 3.6 + 1.6 * hash2(i, 9);
        let (m, _) = b.b(p);
        let ahead = vec3(side.z, 0.0, -side.x);
        let e = snag(m, p, h, -side * k * 1.3 + ahead * 0.5);
        b.solid.push((p, 0.14, h));
        b.perch("snag", e, -side * k);
    }
    b.count("// the sea eagle f");
    // the sea eagle flies in circles over the coast
    for (x, z) in [(-140.0f32, 300.0f32), (40.0, 325.0), (200.0, 262.0), (330.0, 338.0), (430.0, 190.0), (330.0, -20.0), (150.0, -150.0), (-20.0, -130.0), (-330.0, -300.0), (-470.0, -150.0), (-520.0, 110.0), (600.0, -60.0), (660.0, 100.0), (490.0, -230.0)] {
        b.perch("soar", vec3(x, 40.0 + 10.0 * hash2(x as i32, 3), z), Vec3::X);
    }
    let (p, d) = on_road(-190.0, 256.0);
    let d = if d.x < 0.0 { -d } else { d };
    (roads().iter().flat_map(|r| r.iter().step_by(2).copied().chain([*r.last().unwrap()])).collect(), (p, (-d.z).atan2(d.x)))
}

/// bushes, ferns, big leaves and rocks under the trees
fn under(b: &mut Build, kind: usize, n: usize, way: Along, near: f32, far: f32, zr: (f32, f32)) {
    for _ in 0..n {
        let z = b.r.r(zr.0, zr.1);
        let s = if b.r.f() < 0.6 { -1.0 } else { 1.0 };
        let d = near + (far - near) * b.r.f();
        let (q, side) = way(z);
        let (x, z) = (q.x + side.x * s * d, q.z + side.z * s * d);
        let y = height(kind, x, z);
        if y < 2.3 && kind != 0 || way_d(kind, x, z) < 0.7 { continue; }
        if kind == 0 && (y < 1.9 || stream_d(x, z) < 1.7 || yard(x, z) > 0.0 || road_d(x, z) < near || hab(0, x, z) == Hab::Sand || (town(x, z) && b.r.f() < 0.6)) { continue; }
        let p = vec3(x, y, z);
        let k = b.r.f();
        let (m, r) = b.s(p);
        if k < if kind == 2 { 0.10 } else { 0.18 } {
            let fl = if r.f() < 0.4 { Some(r.pick(&FLOWERS)) } else { None };
            let sz = r.r(0.6, 1.4) * if d < near + 3.0 { 0.6 } else { 1.0 };
            let m = &mut b.big[cell(p.x, p.z)];
            // never in the middle of a trail
            if kind != 0 || way_d(0, x, z) > 0.9 + sz { bush(m, &mut b.r, p, sz, fl); }
        } else if k < 0.28 { let sz = r.r(1.6, 3.0); if d > near + 2.0 { bigleaf(m, r, p, sz); } }
        else if k < if kind == 2 { 0.74 } else { 0.50 } { let sz = r.r(0.5, 1.0); fern(m, r, p, sz); }
        else if k < if kind == 2 { 0.82 } else { 0.56 } { let sz = r.r(0.3, 0.8); rock(m, r, p, sz); if sz > 0.6 { b.solid.push((p, sz * 0.8, sz * 0.4)); } }
        else { let c = r.pick(&[[0.52, 0.76, 0.30], [0.62, 0.80, 0.34], [0.42, 0.68, 0.28]]); let sz = r.r(0.4, 0.9); tuft(m, r, p, sz, c); }
    }
}

/// seats close to the way: flower bushes, bush tops, ground, rocks, road edge
fn seats(b: &mut Build, kind: usize, way: Along, w: f32, n: i32, zr: (f32, f32)) {
    for i in 0..n {
        let z = zr.0 + (zr.1 - zr.0) * (i as f32 + 0.5) / n as f32;
        if kind == 1 && z > 138.0 { continue; }
        for (k, name) in ["flower", "shrub", "ground", "road", "rock"].into_iter().enumerate() {
            if (i + k as i32) % 2 == 1 && name != "shrub" { continue; }
            let s = if hash2(i, k as i32 + 40) < 0.5 { -1.0f32 } else { 1.0 };
            let zz = z + (k as f32 - 2.0) * 2.1;
            let d = match name { "road" => w - 0.4, "ground" => w + 0.9, "flower" => w + 2.0, "rock" => w + 1.5, _ => w + 1.9 };
            let (q, side) = way(zz);
            let (x, zz) = (q.x + side.x * s * d, q.z + side.z * s * d);
            if way_d(kind, x, zz) < 0.6 { continue; }
            if kind == 0 && (stream_d(x, zz) < 3.0 || yard(x, zz) > 0.0 || road_d(x, zz) < d - 0.4 || height(0, x, zz) < 0.5) { continue; }
            let p = vec3(x, height(kind, x, zz) + if name == "road" { 0.05 } else { 0.0 }, zz);
            let open = -side * s;
            match name {
                "flower" => {
                    let e = { let (m, r) = b.b(p); flower_bush(m, r, p, 0.75, open) };
                    b.perch("flower", e, open);
                }
                "shrub" => {
                    let sz = b.r.r(0.7, 1.0);
                    let (m, r) = b.b(p);
                    bush(m, r, p, sz, None);
                    let top = p + Vec3::Y * sz * 0.9;
                    let e = top + open * 0.35 + Vec3::Y * 0.55;
                    m.prism(top, e, 0.018, 0.010, 4, [0.52, 0.40, 0.28], true);
                    b.perch("shrub", top.lerp(e, 0.94) + Vec3::Y * 0.012, open);
                }
                "rock" => {
                    let sz = b.r.r(0.45, 0.7);
                    let mut m = Mesh::new();
                    m.vary = 0.05;
                    rock(&mut m, &mut b.r, p + Vec3::Y * 0.1, sz);
                    // stand exactly on the stone
                    let y = top_of(&m, p.x, p.z).unwrap_or(p.y + sz * 0.5);
                    b.big[cell(p.x, p.z)].add(&m, Mat4::IDENTITY);
                    b.solid.push((p, sz * 0.9, sz * 0.5));
                    b.perch("rock", vec3(p.x, y, p.z), open);
                }
                _ => b.perch(name, p, open),
            }
        }
    }
}

/// the bird school beside the road of Son Tra
fn school(b: &mut Build) {
    let p = school_at();
    let (x, y, z) = (p.x, p.y, p.z);
    let (m, _) = b.b(p);
    m.wind = 0.0;
    let (wall, roof, blue): (C3, C3, C3) = ([1.0, 0.86, 0.52], [0.80, 0.36, 0.26], [0.40, 0.66, 0.80]);
    m.boxm(p + vec3(0.0, 0.15, 0.0), vec3(5.4, 0.18, 12.0), [0.86, 0.82, 0.76]);
    m.boxm(p + vec3(-0.6, 2.0, 0.0), vec3(4.0, 1.9, 11.2), wall);
    // roof with two slopes
    let (e, r) = (3.85f32, 5.9f32);
    for (s, k) in [(1.0f32, 1.0f32), (-1.0, 0.86)] { let q = |dx: f32, yy: f32, dz: f32| p + vec3(dx, yy, dz); let c = mulc(roof, k); let (a, bb, cc, d) = (q(s * 5.8, e, -12.4), q(s * 5.8, e, 12.4), q(-0.3, r, 12.4), q(-0.3, r, -12.4)); if s > 0.0 { m.quad(a, d, cc, bb, c); } else { m.quad(a, bb, cc, d, c); } }
    for s in [-1.0f32, 1.0] { m.tri(p + vec3(4.6, e, s * 11.4), p + vec3(-4.8, e, s * 11.4), p + vec3(-0.3, r - 0.15, s * 11.4), mulc(wall, 0.94)); m.tri(p + vec3(-4.8, e, s * 11.4), p + vec3(4.6, e, s * 11.4), p + vec3(-0.3, r - 0.15, s * 11.4), mulc(wall, 0.94)); }
    // doors, windows, posts of the porch
    for i in 0..5 { let dz = -9.0 + i as f32 * 4.5; if i == 2 { m.boxm(p + vec3(3.42, 1.35, dz), vec3(0.05, 1.15, 0.85), [0.36, 0.56, 0.42]); } else { m.boxm(p + vec3(3.42, 2.0, dz), vec3(0.05, 0.72, 1.15), blue); m.boxm(p + vec3(3.45, 2.0, dz), vec3(0.05, 0.76, 0.05), CREAM_); } }
    for i in 0..6 { m.boxm(p + vec3(5.1, 2.0, -11.0 + i as f32 * 4.4), vec3(0.11, 1.85, 0.11), CREAM_); }
    // sign with a blue bird
    let s = p + vec3(5.4, 4.35, 0.0);
    m.boxm(s, vec3(0.06, 0.62, 3.0), [0.99, 0.97, 0.90]);
    let t = s + vec3(0.09, 0.0, 0.0);
    m.tri(t + vec3(0.0, -0.32, 0.9), t + vec3(0.0, 0.22, -0.1), t + vec3(0.0, -0.26, -0.5), [0.10, 0.62, 0.84]);
    m.tri(t + vec3(0.0, 0.22, -0.1), t + vec3(0.0, 0.42, -0.6), t + vec3(0.0, -0.1, -0.62), [0.50, 0.24, 0.14]);
    m.tri(t + vec3(0.0, 0.30, -0.62), t + vec3(0.0, 0.20, -1.2), t + vec3(0.0, 0.10, -0.62), [0.92, 0.30, 0.20]);
    for q in [m.v.len() - 9, m.v.len() - 6, m.v.len() - 3] { m.v.swap(q + 1, q + 2); for k in 0..3 { m.v[q + k].n[0] = 1.0; m.v[q + k].n[1] = 0.0; m.v[q + k].n[2] = 0.0; } }
    // flag pole and benches
    let f = vec3(x + 11.0, y, z + 9.0);
    m.prism(f, f + Vec3::Y * 7.0, 0.06, 0.04, 6, CREAM_, true);
    m.wind = 0.25;
    m.quad(f + vec3(0.0, 5.7, 0.0), f + vec3(0.0, 5.7, 1.7), f + vec3(0.0, 6.8, 1.7), f + vec3(0.0, 6.8, 0.0), [0.35, 0.70, 0.45]);
    m.quad(f + vec3(0.0, 6.8, 0.0), f + vec3(0.0, 6.8, 1.7), f + vec3(0.0, 5.7, 1.7), f + vec3(0.0, 5.7, 0.0), [0.35, 0.70, 0.45]);
    m.wind = 0.0;
    hall(b);
    for k in -5..=5 { b.solid.push((p + vec3(-0.6, 0.0, k as f32 * 2.1), 4.3, 6.0)); }
    b.solid.push((f, 0.1, 7.0));
    for (dx, dz) in [(1.5f32, 17.5f32), (7.6, 18.5)] { let q = vec3(x + dx, y, z + dz); let (m, r) = b.b(q); let h = r.r(5.0, 6.5); broadleaf(m, r, q, h, 1); b.solid.push((q, 0.3, 3.0)); }
    for i in 0..5 { let q = vec3(x + 6.4, y, z - 9.5 + i as f32 * 4.7); if i == 2 { continue; } let (m, r) = b.b(q); let fl = r.pick(&FLOWERS); bush(m, r, q, 0.55, Some(fl)); }
}
const CREAM_: C3 = [0.98, 0.95, 0.88];

/// the open hall of the wildlife centre: forest model, listening wall, empty cage, camera desk, box of the bulbuls
fn hall(b: &mut Build) {
    use crate::guide::{THING, wooden};
    let h = crate::guide::hall();
    let wood: C3 = [0.70, 0.50, 0.32];
    let (m, _) = b.b(h);
    m.wind = 0.0;
    // light comes in from all sides, so nothing in the hall is really dark
    m.glow = 0.16;
    let at = |i: usize, dx: f32, y: f32, dz: f32| h + THING[i] + vec3(dx, y + 0.12, dz);
    m.boxm(h + vec3(0.0, 0.0, 0.0), vec3(4.3, 0.12, 6.8), [0.80, 0.66, 0.48]);
    for i in -6..=6 { m.boxm(h + vec3(0.0, 0.122, i as f32), vec3(4.3, 0.004, 0.02), [0.66, 0.52, 0.36]); }
    for sx in [-1.0f32, 1.0] { for dz in [-6.4f32, -0.1, 6.4] { m.boxm(h + vec3(4.0 * sx, 1.9, dz), vec3(0.10, 1.9, 0.10), wood); } m.boxm(h + vec3(4.0 * sx, 3.72, 0.0), vec3(0.10, 0.10, 6.7), mulc(wood, 0.9)); }
    // roof of palm leaves: two slopes, seen from both sides
    for s in [1.0f32, -1.0] { for k in 0..3 { let f = |u: f32| h + vec3(s * 5.0 * u, 3.55 + 2.0 * (1.0 - u) - 0.06 * k as f32, 0.0); let (p, q) = (f(k as f32 / 3.0), f((k as f32 + 1.12) / 3.0)); let z = Vec3::Z * 7.5; let c = mulc([0.78, 0.66, 0.42], 1.0 - 0.07 * k as f32 - if s < 0.0 { 0.06 } else { 0.0 }); m.quad(p - z, p + z, q + z, q - z, c); m.quad(p + z, p - z, q - z, q + z, mulc(c, 0.95)); } }
    for dz in [-6.4f32, 0.0, 6.4] { m.boxm(h + vec3(0.0, 3.72, dz), vec3(4.0, 0.08, 0.08), wood); m.boxm(h + vec3(0.0, 4.6, dz), vec3(0.07, 0.9, 0.07), wood); }
    let table = |m: &mut Mesh, c: Vec3, w: f32, d: f32, y: f32| { m.boxm(c + Vec3::Y * y, vec3(w, 0.05, d), mulc(wood, 1.15)); for a in [-1.0f32, 1.0] { for e in [-1.0f32, 1.0] { m.boxm(c + vec3(a * (w - 0.08), y * 0.5, e * (d - 0.08)), vec3(0.05, y * 0.5, 0.05), wood); } } };
    // 1 the forest model: three floors, a bird on each
    let c = at(0, 0.0, 0.0, 0.0);
    table(m, c, 0.75, 1.10, 0.62);
    m.boxm(c + Vec3::Y * 0.70, vec3(0.68, 0.04, 1.02), [0.50, 0.38, 0.26]);
    for (dx, dz, k) in [(-0.35f32, -0.7f32, 1.0f32), (0.25, -0.35, 0.8), (-0.25, 0.15, 1.15), (0.30, 0.55, 0.9), (-0.40, 0.75, 0.75)] {
        let t = c + vec3(dx, 0.72, dz);
        m.prism(t, t + Vec3::Y * 0.55 * k, 0.035, 0.025, 5, [0.46, 0.34, 0.24], false);
        m.blob(t + Vec3::Y * 0.68 * k, vec3(0.24, 0.17, 0.24) * k, 1, 0.12, (dz * 50.0) as i32 as u32, &|_, n| mulc([0.30, 0.58, 0.30], 0.9 + 0.2 * n.y));
        m.blob(t + vec3(0.14, 0.06, 0.10), vec3(0.10, 0.08, 0.10), 1, 0.15, 7, &|_, n| mulc([0.48, 0.68, 0.30], 0.9 + 0.2 * n.y));
    }
    for (dx, y, dz, col) in [(0.05f32, 0.78f32, -0.10f32, [0.55f32, 0.36, 0.24]), (0.42, 0.90, 0.72, [0.92, 0.46, 0.30]), (-0.25, 1.68, 0.15, [0.20, 0.55, 0.86])] { let q = c + vec3(dx, y, dz); m.blob(q, vec3(0.055, 0.045, 0.040), 1, 0.0, 3, &|_, _| col); m.blob(q + vec3(0.05, 0.04, 0.0), Vec3::splat(0.030), 1, 0.0, 3, &|_, _| col); m.tri(q + vec3(-0.04, 0.0, 0.02), q + vec3(-0.04, 0.0, -0.02), q + vec3(-0.13, -0.01, 0.0), col); m.tri(q + vec3(-0.04, 0.0, -0.02), q + vec3(-0.04, 0.0, 0.02), q + vec3(-0.13, -0.01, 0.0), col); }
    // 2 the listening wall: pictures with a horn below each
    let c = at(1, 0.0, 0.0, 0.0);
    m.boxm(c + vec3(0.10, 1.25, 0.0), vec3(0.05, 1.10, 1.75), [0.40, 0.60, 0.62]);
    for (k, col) in [[0.20f32, 0.22, 0.26], [0.20, 0.62, 0.86], [0.92, 0.46, 0.34]].into_iter().enumerate() {
        let q = c + vec3(0.03, 1.55, (k as f32 - 1.0) * 1.10);
        m.boxm(q, vec3(0.03, 0.42, 0.46), CREAM_);
        m.blob(q + vec3(-0.04, -0.02, 0.0), vec3(0.03, 0.16, 0.20), 1, 0.0, 3, &|p, _| if p.y < -0.2 { mixc(col, [1.0; 3], 0.55) } else { col });
        m.blob(q + vec3(-0.05, 0.16, -0.14), vec3(0.03, 0.10, 0.10), 1, 0.0, 3, &|_, _| col);
        m.tri(q + vec3(-0.06, 0.18, -0.22), q + vec3(-0.06, 0.13, -0.22), q + vec3(-0.06, 0.15, -0.33), [0.96, 0.70, 0.24]);
        m.tri(q + vec3(-0.06, 0.13, -0.22), q + vec3(-0.06, 0.18, -0.22), q + vec3(-0.06, 0.15, -0.33), [0.96, 0.70, 0.24]);
        m.prism(q + vec3(-0.02, -0.72, 0.0), q + vec3(-0.20, -0.68, 0.0), 0.05, 0.15, 8, [0.92, 0.72, 0.32], true);
    }
    // 3 the empty cage on a stand
    let c = at(2, 0.0, 0.0, 0.0);
    m.prism(c, c + Vec3::Y * 0.9, 0.05, 0.05, 6, wood, true);
    m.prism(c, c + Vec3::Y * 0.05, 0.34, 0.30, 8, wood, true);
    let q = c + Vec3::Y * 0.92;
    m.prism(q, q + Vec3::Y * 0.05, 0.36, 0.36, 12, [0.55, 0.38, 0.24], true);
    for i in 0..14 { let a = i as f32 / 14.0 * std::f32::consts::TAU; let o = vec3(a.cos(), 0.0, a.sin()); if i == 0 { continue; } m.prism(q + o * 0.33, q + o * 0.33 + Vec3::Y * 0.62, 0.009, 0.009, 3, [0.72, 0.56, 0.34], false); m.prism(q + o * 0.33 + Vec3::Y * 0.62, q + Vec3::Y * 0.92, 0.009, 0.009, 3, [0.72, 0.56, 0.34], false); }
    m.prism(q + vec3(-0.30, 0.25, 0.0), q + vec3(0.30, 0.25, 0.0), 0.014, 0.014, 5, [0.60, 0.44, 0.28], true);
    m.prism(q + Vec3::Y * 0.90, q + Vec3::Y * 1.0, 0.03, 0.02, 5, [0.55, 0.38, 0.24], true);
    // 4 the camera desk
    let c = at(3, 0.0, 0.0, 0.0);
    table(m, c, 0.85, 0.50, 0.78);
    let q = c + Vec3::Y * 0.90;
    m.boxm(q, vec3(0.13, 0.09, 0.07), [0.20, 0.20, 0.23]);
    m.prism(q + vec3(0.0, 0.0, -0.06), q + vec3(0.0, 0.0, -0.36), 0.065, 0.085, 9, [0.14, 0.14, 0.16], true);
    for (k, r) in [(0.38f32, 0.06f32), (0.58, 0.08)] { m.prism(c + vec3(k, 0.83, 0.1), c + vec3(k, 1.03 + r, 0.1), r, r, 9, [0.24, 0.24, 0.27], true); }
    m.boxm(c + vec3(-0.5, 0.86, 0.0), vec3(0.17, 0.035, 0.22), [0.30, 0.58, 0.62]);
    // 5 the box of the bulbuls, with holes for the air
    let c = at(4, 0.0, 0.0, 0.0);
    table(m, c, 0.50, 0.42, 0.55);
    m.boxm(c + Vec3::Y * 0.78, vec3(0.40, 0.18, 0.32), [0.80, 0.62, 0.40]);
    for k in -2..=2 { m.boxm(c + vec3(0.405, 0.80, k as f32 * 0.11), vec3(0.004, 0.03, 0.02), [0.28, 0.20, 0.16]); }
    // benches and a sign over the entrance
    for k in [-1.0f32, 1.0] { let q = h + vec3(2.9 * k, 0.55, 5.4); m.boxm(q, vec3(0.28, 0.05, 0.9), [0.66, 0.48, 0.32]); for e in [-0.7f32, 0.7] { m.boxm(q + vec3(0.0, -0.22, e), vec3(0.2, 0.2, 0.05), [0.5, 0.36, 0.25]); } }
    let s = h + vec3(0.0, 3.25, 6.55);
    m.boxm(s, vec3(1.7, 0.34, 0.05), [0.99, 0.97, 0.90]);
    for (dx, col) in [(-0.9f32, [0.20f32, 0.62, 0.84]), (0.0, [0.42, 0.66, 0.34]), (0.9, [0.92, 0.46, 0.34])] { let q = s + vec3(dx, 0.0, 0.07); m.blob(q, vec3(0.20, 0.13, 0.02), 1, 0.0, 3, &|_, _| col); m.blob(q + vec3(0.17, 0.10, 0.0), vec3(0.09, 0.09, 0.02), 1, 0.0, 3, &|_, _| col); }
    m.glow = 0.0;
    for (i, r) in [(0usize, 0.95f32), (2, 0.35), (4, 0.55)] { b.solid.push((h + THING[i], r, 1.6)); }
    for k in [-0.5f32, 0.5] { b.solid.push((h + THING[3] + vec3(k, 0.0, 0.0), 0.5, 1.2)); b.solid.push((h + THING[1] + vec3(0.15, 0.0, k * 2.4), 0.5, 2.3)); b.solid.push((h + vec3(5.8 * k, 0.0, 5.4), 0.7, 0.8)); }
    b.solid.push((h + THING[1] + vec3(0.15, 0.0, 0.0), 0.5, 2.3));
    for sx in [-1.0f32, 1.0] { for dz in [-6.4f32, -0.1, 6.4] { b.solid.push((h + vec3(4.0 * sx, 0.0, dz), 0.16, 3.8)); } }
    // the wooden bird outside
    let w = wooden();
    let (m, _) = b.b(w);
    m.prism(w - Vec3::Y * 1.7, w - Vec3::Y * 0.06, 0.06, 0.05, 6, [0.50, 0.38, 0.26], true);
    let c: C3 = [0.86, 0.62, 0.36];
    m.blob(w + Vec3::Y * 0.10, vec3(0.11, 0.12, 0.17), 1, 0.0, 3, &|_, _| c);
    m.blob(w + vec3(0.0, 0.25, 0.10), Vec3::splat(0.085), 1, 0.0, 3, &|_, _| mulc(c, 1.08));
    m.prism(w + vec3(0.0, 0.245, 0.17), w + vec3(0.0, 0.23, 0.28), 0.028, 0.004, 5, [0.36, 0.26, 0.20], true);
    m.prism(w + vec3(0.0, 0.08, -0.13), w + vec3(0.0, 0.02, -0.36), 0.05, 0.03, 5, mulc(c, 0.85), true);
    for s in [-1.0f32, 1.0] { m.blob(w + vec3(0.075 * s, 0.27, 0.13), Vec3::splat(0.013), 0, 0.0, 3, &|_, _| [0.12, 0.10, 0.10]); }
    b.solid.push((w, 0.12, 1.5));
}

/// level direction from a point to the nearest side trail
pub fn to_way(kind: usize, p: Vec3) -> Vec3 {
    let q = ways(kind).iter().flat_map(|w| w.p.iter()).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).unwrap();
    vec3(q.x - p.x, 0.0, q.z - p.z).normalize_or_zero()
}

/// the side trails: their surface, plants beside them, and seats that belong to the habitat they cross
fn trails(b: &mut Build, kind: usize) {
    let earth: C3 = [[0.78, 0.62, 0.44], [0.88, 0.76, 0.58], [0.70, 0.54, 0.38]][kind];
    for (wi, w) in ways(kind).iter().enumerate() {
        let n = w.p.len();
        let side = |i: usize| { let d = w.p[(i + 1).min(n - 1)] - w.p[i.saturating_sub(1)]; vec3(-d.z, 0.0, d.x).normalize_or_zero() };
        let mut run = 0.0f32;
        for i in 0..n - 1 {
            let (p, q, s0, s1) = (w.p[i], w.p[i + 1], side(i), side(i + 1));
            run += p.distance(q);
            let c = mulc(earth, 0.94 + 0.12 * hash2(i as i32, wi as i32 + 70));
            let m = &mut b.big[cell((p.x + q.x) * 0.5, (p.z + q.z) * 0.5)];
            if w.look == 2 {
                // boards on short posts
                let l = p.distance(q);
                let k = (l / 0.42) as i32;
                for j in 0..k {
                    let t = (j as f32 + 0.5) / k as f32;
                    let (o, s) = (p.lerp(q, t), s0.lerp(s1, t));
                    let f = (q - p).normalize() * 0.17;
                    let y = Vec3::Y * 0.06;
                    m.quad(o - s * w.w - f + y, o - s * w.w + f + y, o + s * w.w + f + y, o + s * w.w - f + y, mulc([0.74, 0.60, 0.44], 0.9 + 0.2 * hash2(j, i as i32)));
                }
                for s in [-1.0f32, 1.0] { let o = p + s0 * s * w.w * 0.9; m.prism(vec3(o.x, -1.0, o.z), o + Vec3::Y * 0.05, 0.06, 0.06, 5, [0.50, 0.40, 0.30], false); }
            } else if w.look == 0 {
                let e = |p: Vec3, s: Vec3, k: f32| { let o = p + s * k * w.w * (0.86 + 0.2 * hash2((p.x * 3.0) as i32, (p.z * 3.0) as i32)); vec3(o.x, height(kind, o.x, o.z).max(p.y) + 0.055, o.z) };
                m.quad(e(p, s0, -1.0), e(q, s1, -1.0), vec3(q.x, q.y + 0.065, q.z), vec3(p.x, p.y + 0.065, p.z), c);
                m.quad(vec3(p.x, p.y + 0.065, p.z), vec3(q.x, q.y + 0.065, q.z), e(q, s1, 1.0), e(p, s0, 1.0), c);
            }
            let h0 = hab(kind, p.x, p.z);
            // plants along the trail
            for _ in 0..match h0 { Hab::Sand | Hab::Rocks => 1, Hab::Forest => 9, _ => 7 } {
                let s = if b.r.f() < 0.5 { -1.0f32 } else { 1.0 };
                let far = b.r.f();
                let o = p.lerp(q, b.r.f()) + s0 * s * (w.w + 0.35 + 9.0 * far * far);
                let o = vec3(o.x, height(kind, o.x, o.z), o.z);
                let hh = hab(kind, o.x, o.z);
                if way_d(kind, o.x, o.z) < 0.25 || o.y < 0.06 { continue; }
                if kind == 0 && (road_d(o.x, o.z) < ROAD_W + 1.0 || stream_d(o.x, o.z) < 1.4 || yard(o.x, o.z) > 0.2) || kind == 2 && (o.x - path_x(o.z)).abs() < PATH_W + 0.4 || kind == 1 && (o.x > -2.0 && o.x < 34.0 || o.x < -68.0) { continue; }
                let k = b.r.f();
                match hh {
                Hab::Grass | Hab::Cliff | Hab::Lake => {}
                    Hab::Sand => { if o.y > 1.4 && k < 0.5 { let (m, r) = b.s(o); let z = r.r(0.25, 0.5); tuft(m, r, o, z, [0.70, 0.80, 0.42]); } }
                    Hab::Rocks => { if kind == 2 && k < 0.6 { let (m, r) = b.s(o); let z = r.r(0.2, 0.45); tuft(m, r, o, z, [0.66, 0.74, 0.36]); } }
                    Hab::Wet => { let (m, r) = b.s(o); let z = r.r(0.7, 1.5) * if far < 0.4 { 0.5 } else { 1.0 }; tuft(m, r, o, z, [0.62, 0.74, 0.36]); if k < 0.5 { tuft(m, r, o + vec3(0.3, 0.0, 0.2), z * 0.9, [0.70, 0.72, 0.38]); } }
                    _ => {
                        if k < 0.30 { let (m, r) = b.s(o); let z = r.r(0.45, 0.9); fern(m, r, o, z); }
                        else if k < 0.40 && far > 0.3 { let z = b.r.r(0.6, 1.2); if way_d(kind, o.x, o.z) > 0.8 + z * 0.5 { let m = &mut b.big[cell(o.x, o.z)]; bush(m, &mut b.r, o, z, None); } }
                        else if k < 0.48 && far > 0.45 && hh == Hab::Forest { let (m, r) = b.s(o); let z = r.r(1.4, 2.6); bigleaf(m, r, o, z); }
                        else { let (m, r) = b.s(o); let z = r.r(0.25, 0.65); tuft(m, r, o, z, [0.52, 0.76, 0.32]); }
                    }
                }
            }
            // seats
            if i % 3 != 1 || i < 2 || i + 3 > n { continue; }
            let turn = (i / 3 + wi) as i32;
            let s = if hash2(turn, 90) < 0.5 { -1.0f32 } else { 1.0 };
            let put = |d: f32| { let o = p + s0 * s * (w.w + d); vec3(o.x, height(kind, o.x, o.z), o.z) };
            let open = -s0 * s;
            let sea = if kind == 0 { seaward(p.x, p.z) } else { Vec3::X };
            let clear_of = |o: Vec3| way_d(kind, o.x, o.z) > 0.4 && (kind != 0 || (road_d(o.x, o.z) > ROAD_W + 0.6 && stream_d(o.x, o.z) > 1.3 && yard(o.x, o.z) < 0.1));
            if kind == 0 && road_d(p.x, p.z) < ROAD_W + 1.5 { continue; }
            let hh = if kind < 2 && w.look < 2 && matches!(hab(kind, p.x + 5.0 * sea.x, p.z + 5.0 * sea.z), Hab::Rocks | Hab::Sand) { hab(kind, p.x + 5.0 * sea.x, p.z + 5.0 * sea.z) } else { let o = put(2.0); hab(kind, o.x, o.z) };
            let stone = |b: &mut Build, o: Vec3, sz: f32| {
                let mut m = Mesh::new();
                m.vary = 0.05;
                rock(&mut m, &mut b.r, o + Vec3::Y * 0.08, sz);
                let y = top_of(&m, o.x, o.z).unwrap_or(o.y + sz * 0.5);
                b.big[cell(o.x, o.z)].add(&m, Mat4::IDENTITY);
                if sz > 0.5 { b.solid.push((o, sz * 0.85, sz * 0.5)); }
                b.perch("rock", vec3(o.x, y, o.z), open);
            };
            let twig_bush = |b: &mut Build, o: Vec3| {
                let sz = b.r.r(0.6, 0.9);
                let (m, r) = b.b(o);
                bush(m, r, o, sz, None);
                let top = o + Vec3::Y * sz * 0.9;
                let e = top + open * 0.35 + Vec3::Y * 0.5;
                m.prism(top, e, 0.018, 0.010, 4, [0.52, 0.40, 0.28], true);
                b.perch("shrub", top.lerp(e, 0.94) + Vec3::Y * 0.012, open);
            };
            let dead = |b: &mut Build, o: Vec3, h: f32| { let (m, _) = b.b(o); let e = snag(m, o, h, open * 0.9 + vec3(0.0, 0.0, 0.3)); b.solid.push((o, 0.12, h)); b.perch("snag", e, open); };
            match hh {
                Hab::Grass | Hab::Cliff | Hab::Lake => {}
                Hab::Sand => {
                    // the wet line of the beach, seawards of the trail
                    let mut o = p;
                    for _ in 0..80 { if height(kind, o.x, o.z) < 0.14 { break; } o += sea * 0.5; }
                    let y = height(kind, o.x, o.z);
                    b.perch("ground", vec3(o.x, y.max(0.02), o.z), -sea);
                    if turn % 4 == 1 { let q = o - sea * 1.6 + vec3(-sea.z, 0.0, sea.x) * 3.0; let q = vec3(q.x, height(kind, q.x, q.z), q.z); stone(b, q, 0.5); }
                    if turn % 3 == 0 { let mut o = p - sea * 7.0; o.y = height(kind, o.x, o.z); if clear_of(o) && o.y > 0.8 { dead(b, o, 2.4); } }
                }
                Hab::Rocks => {
                    if kind == 0 {
                        // big stones along the water
                        for k in 0..3 {
                            let mut o = p + sea * 2.6 + vec3(-sea.z, 0.0, sea.x) * (k as f32 - 1.0) * 2.6;
                            for _ in 0..24 { if height(0, o.x, o.z) < 0.5 { break; } o += sea * 0.4; }
                            o += sea * b.r.r(-0.8, 1.6);
                            let sz = b.r.r(0.8, 1.7);
                            o += sea * (sz + 0.3 - way_d(0, o.x, o.z)).max(0.0);
                            o.y = height(0, o.x, o.z).max(-0.5);
                            let mut m = Mesh::new();
                            m.vary = 0.05;
                            let g = b.r.r(0.85, 1.05);
                            m.blob(o, vec3(sz, sz * 0.75, sz), 1, 0.24, b.r.u(), &|_, n| mulc([0.58, 0.55, 0.52], g * (0.86 + 0.14 * n.y)));
                            let y = top_of(&m, o.x, o.z).unwrap_or(o.y);
                            b.big[cell(o.x, o.z)].add(&m, Mat4::IDENTITY);
                            b.solid.push((o, sz * 0.8, sz * 0.5));
                            if k != 1 || turn % 2 == 0 { b.perch("rock", vec3(o.x, y, o.z), -sea); }
                        }
                    } else { let o = put(2.2 + 3.0 * hash2(turn, 3)); if clear_of(o) { stone(b, o, 0.6 + 0.5 * hash2(turn, 4)); } }
                }
                Hab::Wet | Hab::River => {
                    let mut o = put(1.2);
                    let step = s0 * s * 0.5;
                    for _ in 0..22 { if o.y < 0.12 { break; } o += step; o.y = height(kind, o.x, o.z); }
                    if o.y < 0.3 && clear_of(o) && hab(kind, o.x, o.z) == Hab::Wet { b.perch("ground", vec3(o.x, o.y.max(-0.05), o.z), open); }
                    match turn % 3 { 0 => { let q = put(2.4) + s0.cross(Vec3::Y) * 1.5; let q = vec3(q.x, height(kind, q.x, q.z).max(0.0), q.z); if clear_of(q) { twig_bush(b, q); } }
                        1 => { let q = put(3.2); if clear_of(q) { dead(b, vec3(q.x, q.y.max(-0.2), q.z), 2.4); } }
                        _ => { let q = put(4.0); if clear_of(q) { stone(b, vec3(q.x, q.y.max(-0.1), q.z), 0.6); } } }
                }
                Hab::Stream => {
                    let q = put(1.6);
                    if clear_of(q) { if turn % 2 == 0 { twig_bush(b, q); } else { stone(b, q, 0.5); } }
                }
                Hab::Forest => {
                    match turn % 5 {
                        0 => { let q = put(1.9); if clear_of(q) { twig_bush(b, q); } }
                        1 => { let q = put(1.4); if clear_of(q) { b.perch("ground", q, open); } }
                        2 => { let q = put(2.2); if clear_of(q) { let e = { let (m, r) = b.b(q); flower_bush(m, r, q, 0.75, open) }; b.perch("flower", e, open); } }
                        3 => { let q = put(2.6); if clear_of(q) { dead(b, q, 3.6); } }
                        _ => { let q = put(3.4); if clear_of(q) { limb(b, q, open, turn); } }
                    }
                }
                Hab::Edge | Hab::Park => {
                    match turn % 4 {
                        0 => { let q = put(1.9); if clear_of(q) { twig_bush(b, q); } }
                        1 => { let q = put(2.2); if clear_of(q) { let e = { let (m, r) = b.b(q); flower_bush(m, r, q, 0.75, open) }; b.perch("flower", e, open); } }
                        2 => { let q = put(1.4); if clear_of(q) { b.perch("ground", q, open); } }
                        _ => { let q = put(2.6); if clear_of(q) { dead(b, q, 3.2); } }
                    }
                }
                Hab::Sky => {}
            }
        }
    }
}

/// free ground, stones and poles in shallow water, 3 to 12 m from a trail
fn shallows(b: &mut Build, kind: usize, n: usize, x: (f32, f32), z: (f32, f32), look: Vec3) {
    let mut done = 0;
    for _ in 0..n * 30 {
        if done >= n { break; }
        let (px, pz) = (b.r.r(x.0, x.1), b.r.r(z.0, z.1));
        let (y, d) = (height(kind, px, pz), way_d(kind, px, pz));
        if hab(kind, px, pz) != Hab::Wet || !(-0.12..0.22).contains(&y) || !(2.0..12.0).contains(&d) { continue; }
        let p = vec3(px, y, pz);
        let open = if look == Vec3::ZERO { to_way(kind, p) } else { look };
        done += 1;
        if done % 5 == 0 { let (m, _) = b.b(p); let e = snag(m, p, 2.2, open * 0.8); b.perch("snag", e, open); }
        else if done % 5 == 1 { let sz = 0.5; let mut m = Mesh::new(); rock(&mut m, &mut b.r, p, sz); let t = top_of(&m, px, pz).unwrap_or(y + 0.2); b.big[cell(px, pz)].add(&m, Mat4::IDENTITY); b.perch("rock", vec3(px, t, pz), open); }
        else if done % 5 == 2 { let q = vec3(px, y.max(0.0), pz); let (m, r) = b.b(q); bush(m, r, q, 0.55, None); let top = q + Vec3::Y * 0.5; let e = top + open * 0.3 + Vec3::Y * 0.4; m.prism(top, e, 0.016, 0.009, 4, [0.52, 0.40, 0.28], true); b.perch("shrub", top.lerp(e, 0.94) + Vec3::Y * 0.011, open); }
        else { b.perch("ground", vec3(px, y.max(-0.06), pz), open); }
    }
}

/// a tree with one free branch at middle height
fn limb(b: &mut Build, p: Vec3, open: Vec3, i: i32) {
    let h = 3.0 + 1.6 * hash2(i, 77);
    let c: C3 = [0.46, 0.36, 0.27];
    let side = vec3(-open.z, 0.0, open.x);
    let (m, _) = b.b(p);
    m.wind = 0.0;
    m.prism(p - Vec3::Y * 0.3, p + open * 0.2 + Vec3::Y * (h + 3.0), 0.20, 0.13, 7, c, true);
    let a = p + open * 0.12 + Vec3::Y * h;
    let e = a + open * 0.9 + side * 2.3 + Vec3::Y * 0.35;
    m.prism(a, e, 0.075, 0.025, 6, c, true);
    let seat = a.lerp(e, 0.62) + Vec3::Y * 0.048;
    let (m, r) = b.b(p);
    for q in 0..3 { let off = -open * 0.8 * q as f32 + Vec3::Y * (3.4 + 0.5 * q as f32) + side * (q as f32 - 1.0) * 1.2; let rr = r.r(1.5, 2.0); let sd = r.u(); crown(m, p + Vec3::Y * h + off, vec3(rr, rr * 0.7, rr), LEAF[(i as usize + q) % 6], 1, sd); }
    b.solid.push((p, 0.24, h + 3.0));
    b.perch(["branch", "bough", "branch", "low"][i as usize % 4], seat, open);
    b.perches.last_mut().unwrap().along = (e - a).normalize();
}

/// highest surface of a mesh above the point
pub fn top_of(m: &Mesh, x: f32, z: f32) -> Option<f32> {
    let mut best = None;
    for t in m.v.chunks(3) {
        let (a, b, c) = (Vec3::from(t[0].p), Vec3::from(t[1].p), Vec3::from(t[2].p));
        let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
        if d.abs() < 1e-7 { continue; }
        let u = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
        let v = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            let y = a.y * u + b.y * v + c.y * (1.0 - u - v);
            if best.map_or(true, |q| y > q) { best = Some(y); }
        }
    }
    best
}

// ---------- 1: beach, park and river of Da Nang ----------
fn beach(b: &mut Build) -> (Vec<Vec3>, (Vec3, f32)) {
    let (sand, damp, grass, mud): (C3, C3, C3, C3) = ([0.97, 0.89, 0.70], [0.84, 0.74, 0.56], [0.52, 0.74, 0.32], [0.58, 0.50, 0.38]);
    b.ground(1, &|p, _| {
        if p.x > shore(p.z) - 32.0 {
            if (p.z - 82.0).abs() < 7.0 && p.y > 0.6 && p.x > shore(p.z) - 14.0 { return [0.58, 0.57, 0.55]; }
            if p.y < 0.35 { damp } else { sand }
        } else if wet(p.x, p.z) > 0.25 && p.y < 1.6 { if p.y < 0.12 { mulc(mud, 0.9) } else { mixc(mud, [0.60, 0.70, 0.36], smooth((p.y - 0.12) / 0.3)) }
        } else if p.x < -76.5 { if p.y > 1.2 { mixc(mud, grass, smooth((p.y - 1.2) / 1.4)) } else { mud } }
        else { mixc(grass, [0.42, 0.66, 0.28], noise(p.x * 0.12, p.z * 0.12)) }
    });
    let strip = |b: &mut Build, x0: f32, x1: f32, y: f32, c: C3| {
        let mut z = -SZ;
        while z < SZ {
            b.big[cell((x0 + x1) * 0.5, z + 1.0)].quad(vec3(x0, y, z), vec3(x0, y, z + 2.0), vec3(x1, y, z + 2.0), vec3(x1, y, z), mulc(c, 0.96 + 0.07 * hash2(z as i32, x0 as i32)));
            z += 2.0;
        }
    };
    strip(b, 8.0, 16.0, 2.78, [0.56, 0.56, 0.58]);
    strip(b, 24.0, 29.0, 2.80, [0.92, 0.80, 0.66]);
    strip(b, -73.0, -69.5, 2.98, [0.90, 0.82, 0.70]);
    strip(b, 8.2, 8.35, 2.80, [0.95, 0.94, 0.90]);
    strip(b, 15.65, 15.8, 2.80, [0.95, 0.94, 0.90]);
    let mut z = -SZ;
    while z < SZ { b.big[cell(12.0, z + 1.0)].quad(vec3(11.93, 2.80, z), vec3(11.93, 2.80, z + 2.2), vec3(12.07, 2.80, z + 2.2), vec3(12.07, 2.80, z), [0.98, 0.86, 0.40]); z += 5.0; }
    // sea and river
    water_sheet(&mut b.far, 52.0, 892.0, -900.0, 906.0, 0.0, 14.0, 10.20, &|x, z| mixc([0.62, 0.92, 0.88], [0.18, 0.60, 0.80], smooth((x - shore(z)) / 70.0)));
    water_sheet(&mut b.far, -260.0, -8.0, -896.0, 896.0, -0.02, 14.0, 0.10, &|x, _| mixc([0.50, 0.76, 0.72], [0.34, 0.62, 0.68], smooth((-80.0 - x) / 40.0)));
    crate::vibe::danang(b);
    // white line where the waves end
    b.far.glow = 0.5;
    b.far.wind = 10.35;
    let mut z = -SZ;
    while z < SZ { let (a, c) = (shore(z), shore(z + 3.0)); b.far.quad(vec3(a - 0.3, 0.13, z), vec3(c - 0.3, 0.13, z + 3.0), vec3(c + 1.2, 0.10, z + 3.0), vec3(a + 1.2, 0.10, z), [1.0, 1.0, 0.98]); z += 3.0; }
    b.far.glow = 0.0;
    b.far.wind = 0.0;
    // the green peninsula and the hills behind the town
    for (x, z, s, h) in [(430.0f32, 860.0f32, 230.0f32, 115.0f32), (640.0, 900.0, 200.0, 85.0), (-640.0, 100.0, 260.0, 170.0), (-560.0, 420.0, 240.0, 130.0), (-600.0, -330.0, 260.0, 150.0)] {
        b.far.blob(vec3(x, -8.0, z), vec3(s, h, s * 0.7), 3, 0.10, h as u32, &|_, n| mulc([0.40, 0.58, 0.40], 0.85 + 0.2 * n.y));
    }
    // town on the other side of the river
    for i in 0..76 {
        let z = -880.0 + i as f32 * 23.0 + b.r.r(-6.0, 6.0);
        let x = -275.0 - b.r.r(0.0, 60.0);
        let h = b.r.r(8.0, 22.0) + if i % 7 == 3 { b.r.r(20.0, 45.0) } else { 0.0 };
        let w = b.r.r(6.0, 10.0);
        let c = b.r.pick(&[[0.95, 0.90, 0.80], [0.80, 0.88, 0.92], [0.97, 0.82, 0.74], [0.88, 0.90, 0.84]]);
        b.far.boxm(vec3(x, h * 0.5, z), vec3(w, h * 0.5 + 1.0, w), c);
        let mut y = 3.0;
        while y < h - 1.5 { b.far.boxm(vec3(x + w + 0.05, y, z), vec3(0.1, 0.7, w * 0.8), [0.52, 0.68, 0.76]); y += 3.4; }
    }
    b.far.boxm(vec3(-330.0, 0.2, 0.0), vec3(70.0, 1.2, 900.0), [0.62, 0.74, 0.48]);
    // houses
    let mut hs = vec![];
    for i in 0..57 {
        let z = -434.0 + i as f32 * 15.2;
        let (w, h) = (4.0, [6.0, 3.4, 8.8, 6.0, 3.4][i % 5]);
        let clash = |x: f32| (-3..=3).any(|k| { let zz = z + k as f32 * 2.2; (park_x(zz) - x).abs() < w + 3.4 || way_d(1, x + w, zz) < 1.6 || way_d(1, x - w, zz) < 1.6 || way_d(1, x, zz) < 3.0 || wet(x - w - 2.0, zz) > 0.0 });
        if hash2(i as i32, 51) < 0.62 && !clash(-6.5) { hs.push((-6.5, z, w, 5.0, h)); }
        if hash2(i as i32, 52) < 0.30 && !clash(-58.0) && z < 130.0 { hs.push((-58.0, z, w, 5.0, 3.4)); }
    }
    let houses = hs.clone();
    for (x, z, w, d, h) in hs {
        let p = vec3(x, 2.8, z);
        let (m, r) = b.b(p);
        house(m, r, p, w, d, h);
        for k in [-0.55f32, 0.0, 0.55] { b.solid.push((p + Vec3::Z * d * k, w + 0.5, h + 2.0)); }
    }
    wires(b, 1, &|z| (vec3(12.0, 0.0, z), Vec3::X), -5.8, (-SZ + 14.0, SZ - 2.0), 34.0);
    // coconut palms along the beach walk
    let mut z = -SZ + 8.0;
    while z < SZ - 6.0 {
        for x in [22.0f32, 31.5] {
            let p = vec3(x + b.r.r(-0.6, 0.6), 0.0, z + b.r.r(-2.0, 2.0) + if x > 25.0 { 5.0 } else { 0.0 });
            let p = vec3(p.x, height(1, p.x, p.z), p.z);
            let (m, r) = b.b(p);
            let h = r.r(6.0, 9.0);
            palm(m, r, p, h);
            b.solid.push((p, 0.25, 5.0));
        }
        z += 11.0;
    }
    // park trees
    let mut spots: Vec<Vec3> = vec![];
    for _ in 0..3000 {
        let (x, z) = (b.r.r(-64.0, 1.0), b.r.r(-442.0, 442.0));
        if wet(x, z) > 0.0 || way_d(1, x, z) < 2.4 || houses.iter().any(|h| (h.0 - x).abs() < h.2 + 3.6 && (h.1 - z).abs() < h.3 + 3.6) { continue; }
        let p = vec3(x, height(1, x, z), z);
        let walk = if z < 138.0 { (x - park_x(z)).abs() } else { 99.0 };
        if walk < 3.2 || spots.iter().any(|q| q.distance(p) < 7.5) || spots.len() > 290 { continue; }
        spots.push(p);
        let n0 = b.big[cell(p.x, p.z)].crowns.len();
        { let (m, r) = b.b(p); let h = r.r(5.5, 9.5); broadleaf(m, r, p, h, 1); }
        b.solid.push((p, 0.30, 3.0));
        if walk < 14.0 || way_d(1, x, z) < 10.0 {
            let open = if walk < 14.0 { vec3((park_x(z) - x).signum(), 0.0, 0.2).normalize() } else { to_way(1, p) };
            if let Some((c, r)) = b.big[cell(p.x, p.z)].crowns[n0..].iter().copied().max_by(|a, c| a.0.dot(open).total_cmp(&c.0.dot(open))) { b.twig("canopy", c, r, open, 0.3); }
        }
    }
    // the park path
    let mut z = -440.0;
    while z < 138.0 {
        let (a, c) = (park_x(z), park_x(z + 2.0));
        let y = |x: f32, z: f32| height(1, x, z) + 0.05;
        b.big[cell(a, z + 1.0)].quad(vec3(a - 1.2, y(a - 1.2, z), z), vec3(c - 1.2, y(c - 1.2, z + 2.0), z + 2.0), vec3(c + 1.2, y(c + 1.2, z + 2.0), z + 2.0), vec3(a + 1.2, y(a + 1.2, z), z), [0.88, 0.76, 0.58]);
        z += 2.0;
    }
    seats(b, 1, &by_z(park_x), 1.2, 56, (-SZ + 12.0, SZ - 12.0));
    trails(b, 1);
    shallows(b, 1, 60, (-64.0, -20.0), (152.0, 250.0), Vec3::ZERO);
    verge(b, 1, 4000, &by_z(park_x), 1.2, 7.0, (-438.0, 136.0));
    verge(b, 1, 1900, &|z| (vec3(20.0, 0.0, z), Vec3::X), 1.0, 3.6, (-SZ + 3.0, SZ - 3.0));
    // scrub and reeds on the river bank
    for i in 0..380 {
        let z = b.r.r(-442.0, 442.0);
        let x = -77.5 - b.r.r(0.0, 4.5);
        let p = vec3(x, height(1, x, z), z);
        if ((z + 20.0).abs() < 30.0 || (z + 190.0).abs() < 38.0) && i % 3 > 0 { continue; }
        let (m, r) = b.s(p);
        if i % 3 == 0 { let h = r.r(1.0, 1.7); tuft(m, r, p, h, [0.62, 0.74, 0.36]); tuft(m, r, p + vec3(0.3, 0.0, 0.2), h * 0.9, [0.70, 0.74, 0.40]); }
        else { let sz = r.r(0.4, 0.7); let m = &mut b.big[cell(p.x, p.z)]; bush(m, &mut b.r, p, sz, None); }
    }
    for i in 0..43 {
        let z = -428.0 + i as f32 * 20.0;
        // low bushes for shrike and rubythroat
        let p = vec3(-75.4, height(1, -75.4, z), z);
        let (m, r) = b.b(p);
        bush(m, r, p, 0.6, None);
        let top = p + Vec3::Y * 0.55;
        let e = top + vec3(0.30, 0.45, 0.0);
        m.prism(top, e, 0.016, 0.009, 4, [0.52, 0.40, 0.28], true);
        b.perch("shrub", top.lerp(e, 0.94) + Vec3::Y * 0.011, Vec3::X);
        b.perch("ground", vec3(-74.3, height(1, -74.3, z + 6.0), z + 6.0), Vec3::X);
        // stones at the water
        let x = -82.4;
        let p = vec3(x, height(1, x, z + 3.0).max(-0.1) + 0.1, z + 3.0);
        let mut m = Mesh::new();
        rock(&mut m, &mut b.r, p, 0.7);
        let y = top_of(&m, p.x, p.z).unwrap_or(p.y + 0.4);
        b.big[cell(p.x, p.z)].add(&m, Mat4::IDENTITY);
        b.perch("rock", vec3(p.x, y, p.z), Vec3::X);
        if i % 2 == 0 {
            let q = vec3(-76.4, height(1, -76.4, z + 10.0), z + 10.0);
            let (m, _) = b.b(q);
            let e = snag(m, q, 2.6, vec3(1.0, 0.0, 0.3));
            b.perch("snag", e, Vec3::X);
            b.solid.push((q, 0.12, 2.6));
        }
    }
    verge(b, 1, 3100, &|z| (vec3(-71.3, 0.0, z), Vec3::X), 2.0, 6.0, (-SZ + 3.0, SZ - 3.0));
    for z in [-34.0f32, -26.0, -18.0, -10.0, -4.0, -216.0, -206.0, -196.0, -186.0, -176.0, -166.0] {
        let x = -86.0 - 2.0 * hash2(z as i32, 3);
        b.perch("ground", vec3(x, height(1, x, z), z), Vec3::X);
    }
    // sand: boats, nets, small posts, and the stone pier
    for (x, z, t) in [(40.0f32, -96.0f32, 0.0f32), (43.0, -92.0, 0.0), (39.0, -87.0, 0.9), (44.0, -40.0, 0.0), (41.0, 20.0, 0.0), (44.0, 24.5, 1.0), (40.0, 112.0, 0.0), (42.0, -248.0, 0.0), (45.0, -252.0, 0.8), (41.0, -186.0, 0.0), (40.0, 182.0, 0.0), (44.0, 187.0, 0.0), (42.0, 270.0, 1.0)] {
        let p = vec3(x, height(1, x, z) + 0.02, z);
        let (m, _) = b.b(p);
        basket_boat(m, p + Vec3::Y * if t > 0.0 { 0.75 } else { 0.0 }, t);
        b.solid.push((p, 1.1, 0.7));
    }
    for (x, z, y) in [(120.0, -60.0, 0.4), (150.0, 30.0, 2.0), (185.0, -10.0, 1.0), (135.0, 120.0, 2.6)] { fishing_boat(&mut b.far, vec3(x, 0.25, z), y); }
    for i in 0..39 {
        let z = -430.0 + i as f32 * 22.0;
        if (z - 82.0).abs() < 9.0 { continue; }
        let p = vec3(35.0, height(1, 35.0, z), z);
        let (m, _) = b.b(p);
        let e = snag(m, p, 2.1, vec3(-0.7, 0.0, 0.4));
        b.perch("snag", e, -Vec3::X);
        b.solid.push((p, 0.1, 2.1));
    }
    for i in 0..60 {
        let x = 48.0 + b.r.r(0.0, 46.0);
        let z = 82.0 + b.r.r(-7.0, 7.0) * if x > 60.0 { 1.0 } else { 0.7 };
        let p = vec3(x, height(1, x, z).max(-0.4) + 0.1, z);
        let sz = b.r.r(0.7, 1.5);
        let mut m = Mesh::new();
        m.vary = 0.05;
        let g = b.r.r(0.85, 1.05);
        m.blob(p, vec3(sz, sz * 0.7, sz), 1, 0.24, b.r.u(), &|_, n| mulc([0.56, 0.54, 0.52], g * (0.86 + 0.14 * n.y)));
        let y = top_of(&m, p.x, p.z).unwrap_or(p.y);
        b.big[cell(p.x, p.z)].add(&m, Mat4::IDENTITY);
        if (z - 82.0).abs() > 2.0 || x > 88.0 { b.solid.push((p, sz * 0.8, sz * 0.5)); if i % 3 == 0 { b.perch("rock", vec3(p.x, y, p.z), vec3(-0.3, 0.0, -(z - 82.0).signum())); } }
    }
    let mut path: Vec<Vec3> = vec![];
    let mut add = |x: f32, z: f32| path.push(vec3(x, height(1, x, z), z));
    for i in -87..=87 { add(26.5, i as f32 * 5.0); }
    for i in (-87..=87).rev() { add(-71.2, i as f32 * 5.0); }
    for i in -87..=27 { let z = i as f32 * 5.0; add(park_x(z), z); }
    for i in 0..10 { add(38.0 + i as f32 * 5.0, 82.0); }
    (path, (vec3(26.5, 2.8, -20.0), 0.0))
}
pub fn park_x(z: f32) -> f32 { -32.0 + 14.0 * (z * 0.030).sin() + 5.0 * (z * 0.09).sin() }

// ---------- 2: mountain forest of Bach Ma ----------
fn bach_ma(b: &mut Build) -> (Vec<Vec3>, (Vec3, f32)) {
    let (grass, floor, moss, rockc): (C3, C3, C3, C3) = ([0.42, 0.62, 0.30], [0.36, 0.42, 0.24], [0.34, 0.54, 0.24], [0.56, 0.57, 0.56]);
    b.ground(2, &|p, n| {
        let dx = p.x - path_x(p.z);
        let d = dx.abs() - PATH_W;
        if d < 0.2 { return mixc([0.62, 0.47, 0.33], [0.54, 0.41, 0.29], noise(p.x, p.z)); }
        if dx > 0.0 && (dx - PATH_W - 1.6 - 24.0).abs() < 3.2 { return rockc; }
        if vec2(p.x, p.z).distance(lookout()) < 17.0 { return mixc(rockc, [0.66, 0.70, 0.42], smooth((noise(p.x * 0.5, p.z * 0.5) - 0.55) / 0.2)); }
        if hab(2, p.x, p.z) == Hab::Edge { return mixc([0.56, 0.74, 0.34], [0.48, 0.68, 0.30], noise(p.x * 0.3, p.z * 0.3)); }
        if n.y < 0.75 { return mixc(rockc, moss, noise(p.x * 0.4, p.z * 0.4)); }
        mixc(mixc(grass, moss, noise(p.x * 0.2, p.z * 0.2)), floor, smooth(d / 9.0) * 0.8)
    });
    // earth path
    let mut z = -SZ;
    while z < SZ {
        let (x0, x1, y0, y1) = (path_x(z), path_x(z + 1.5), path_y(z) + 0.05, path_y(z + 1.5) + 0.05);
        let (w0, w1) = (PATH_W * (0.88 + 0.24 * noise(z * 0.7, 3.0)), PATH_W * (0.88 + 0.24 * noise((z + 1.5) * 0.7, 3.0)));
        b.big[cell(x0, z + 0.7)].quad(vec3(x0 - w0, y0, z), vec3(x1 - w1, y1, z + 1.5), vec3(x1 + w1, y1, z + 1.5), vec3(x0 + w0, y0, z), mulc([0.70, 0.54, 0.38], 0.92 + 0.14 * hash2(z as i32, 8)));
        z += 1.5;
    }
    // stream in the valley and a waterfall at the end
    let sx = |z: f32| path_x(z) + PATH_W + 1.6 + 24.0;
    let mut z = -SZ;
    while z < 118.0 {
        let p = |z: f32, w: f32| { let x = sx(z) + w; vec3(x, path_y(z) - 6.72, z) };
        let m = &mut b.big[cell(sx(z), z + 0.7)];
        m.glow = 0.15;
        m.quad(p(z, -1.7), p(z + 1.5, -1.7), p(z + 1.5, 1.7), p(z, 1.7), mulc([0.58, 0.84, 0.86], 0.90 + 0.16 * hash2(z as i32, 12)));
        m.glow = 0.0;
        z += 1.5;
    }
    for i in 0..280 {
        let z = b.r.r(-442.0, 116.0);
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = sx(z) + s * b.r.r(1.3, 2.8);
        let p = vec3(x, height(2, x, z) + 0.15, z);
        let sz = b.r.r(0.4, 1.1);
        let (m, r) = b.b(p);
        rock(m, r, p, sz);
        if sz > 0.6 { b.solid.push((p, sz * 0.8, sz * 0.5)); }
        if i % 2 == 0 && z > -160.0 { let mut m = Mesh::new(); let q = p - vec3(1.2, 0.05, 0.4); rock(&mut m, &mut b.r, q, 0.42); let y = top_of(&m, q.x, q.z).unwrap_or(q.y + 0.2); b.big[cell(q.x, q.z)].add(&m, Mat4::IDENTITY); b.perch("rock", vec3(q.x, y, q.z), -Vec3::X); }
    }
    let wx = sx(122.0);
    let wy = path_y(120.0) - 6.6;
    for i in 0..26 {
        let a = b.r.r(-9.0, 9.0);
        let y = b.r.r(0.0, 13.0);
        let p = vec3(wx + a, wy + y, 123.0 + b.r.r(0.0, 2.0) + y * 0.12);
        let sz = b.r.r(2.0, 3.6);
        let (m, r) = b.b(vec3(wx, 0.0, 122.0));
        m.blob(p, vec3(sz, sz * 0.8, sz * 0.8), 1, 0.2, r.u(), &|_, n| if n.y > 0.6 { [0.36, 0.56, 0.26] } else { mulc([0.52, 0.53, 0.53], 0.9 + 0.1 * n.y) });
    }
    b.solid.push((vec3(wx, wy, 125.0), 9.0, 14.0));
    {
        let m = &mut b.big[cell(wx, 121.0)];
        m.glow = 0.35;
        m.wind = 0.12;
        for i in 0..7 {
            let x = wx + (i as f32 - 3.0) * 0.42;
            for k in 0..6 {
                let (y0, y1) = (wy + 13.0 - k as f32 * 2.2, wy + 13.0 - (k + 1) as f32 * 2.2);
                let zz = |k: f32| 121.0 - 1.4 * (k / 6.0).powf(0.7) - 0.15 * hash2(i, k as i32);
                m.quad(vec3(x - 0.23, y0, zz(k as f32)), vec3(x - 0.23, y1, zz(k as f32 + 1.0)), vec3(x + 0.23, y1, zz(k as f32 + 1.0)), vec3(x + 0.23, y0, zz(k as f32)), mulc([0.86, 0.96, 0.98], 0.92 + 0.1 * hash2(i, k)));
            }
        }
        m.glow = 0.0;
        m.wind = 0.0;
    }
    // blue ridges, one behind the other
    for (ring, dist, h, c) in [(0, 640.0f32, 210.0f32, [0.34, 0.54, 0.36]), (1, 760.0, 250.0, [0.38, 0.56, 0.48]), (2, 920.0, 320.0, [0.46, 0.60, 0.62])] {
        for i in 0..12 {
            let a = i as f32 / 12.0 * std::f32::consts::TAU + ring as f32 * 0.4;
            let s = dist * 0.42;
            let hh = h * (0.75 + 0.5 * hash2(i, ring + 60));
            b.far.blob(vec3(a.cos() * dist, 12.0, a.sin() * dist), vec3(s, hh, s), 3, 0.10, (i * 7 + ring) as u32, &|_, n| mulc(c, 0.86 + 0.2 * n.y));
        }
    }
    // forest
    for _ in 0..9600 {
        let (x, z) = (b.r.r(-SIZE + 4.0, SIZE - 4.0), b.r.r(-SZ + 4.0, SZ - 4.0));
        let dx = x - path_x(z);
        let wd = way_d(2, x, z);
        if wd < 1.6 || hab(2, x, z) == Hab::Edge || vec2(x, z).distance(lookout()) < 18.0 { continue; }
        let near = dx.abs().min(wd);
        if near > 34.0 && b.r.f() < 0.55 { continue; }
        if dx.abs() < PATH_W + 2.8 || (dx > 0.0 && (dx - 26.8).abs() < 4.0) || (z > 112.0 && (x - wx).abs() < 13.0) { continue; }
        if dx > 0.0 && dx < 24.0 && b.r.f() < 0.45 { continue; }
        let sub = if near < 26.0 { 1 } else { 0 };
        let p = vec3(x, height(2, x, z), z);
        let k = b.r.f();
        let n0 = b.big[cell(p.x, p.z)].crowns.len();
        let (rad, hh) = {
            let (m, r) = b.b(p);
            if k < 0.10 && dx.abs() > 6.0 && wd > 3.5 { let h = r.r(20.0, 28.0); giant(m, r, p, h, sub); (0.85, 15.0) }
            else if k < 0.26 && near < 40.0 { let h = r.r(2.6, 4.6); tree_fern(m, r, p, h); (0.20, 2.4) }
            else { let h = r.r(7.0, 15.0); broadleaf(m, r, p, h, sub); (0.32, 4.0) }
        };
        b.solid.push((p, rad, hh));
        if (dx.abs() < 15.0 || wd < 9.0) && k > 0.26 && b.r.f() < 0.85 {
            let open = if dx.abs() < 15.0 { vec3(-dx.signum(), 0.0, b.r.r(-0.4, 0.4)).normalize() } else { to_way(2, p) };
            if let Some((c, r)) = b.big[cell(p.x, p.z)].crowns[n0..].iter().copied().max_by(|a, c| a.0.dot(open).total_cmp(&c.0.dot(open))) {
                let kd = ["canopy", "branch", "bough", "branch"][(b.r.u() % 4) as usize];
                let up = b.r.r(-0.3, 0.3);
                b.twig(kd, c, r, open, up);
            }
        }
    }
    // free branches at middle height over the path side: trogon seats
    for i in 0..30 {
        let z = -196.0 + i as f32 * 16.0;
        let s = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let x = path_x(z) + s * (PATH_W + 3.2);
        let p = vec3(x, height(2, x, z), z);
        let h = 3.4 + 1.6 * hash2(i, 77);
        let c: C3 = [0.46, 0.36, 0.27];
        let (m, _) = b.b(p);
        m.prism(p - Vec3::Y * 0.3, p + vec3(-s * 0.2, h + 3.0, 0.0), 0.20, 0.13, 7, c, true);
        let a = p + vec3(-s * 0.12, h, 0.0);
        let e = a + vec3(-s * 0.9, 0.35, 2.4);
        m.prism(a, e, 0.075, 0.025, 6, c, true);
        let seat = a.lerp(e, 0.62) + Vec3::Y * 0.048;
        let (m, r) = b.b(p);
        for q in 0..3 { let off = vec3(s * 0.8 * q as f32, 3.4 + 0.5 * q as f32, (q as f32 - 1.0) * 1.2); let rr = r.r(1.5, 2.0); let sd = r.u(); crown(m, p + Vec3::Y * h + off, vec3(rr, rr * 0.7, rr), LEAF[(i as usize + q) % 6], 1, sd); }
        b.solid.push((p, 0.24, h + 3.0));
        b.perch(if i % 3 == 2 { "bough" } else { "branch" }, seat, vec3(-s, 0.0, -0.3).normalize());
        b.perches.last_mut().unwrap().along = (e - a).normalize();
    }
    under(b, 2, 6600, &by_z(path_x), PATH_W + 1.0, 28.0, (-SZ + 2.0, SZ - 2.0));
    seats(b, 2, &by_z(path_x), PATH_W, 58, (-SZ + 12.0, SZ - 12.0));
    trails(b, 2);
    // the open rocks of the lookout
    for i in 0..26 {
        let a = i as f32 * 2.4;
        let r_ = 4.0 + 11.0 * hash2(i, 31);
        let (x, z) = (lookout().x + a.cos() * r_, lookout().y + a.sin() * r_);
        let sz = 0.5 + 0.9 * hash2(i, 32);
        if way_d(2, x, z) < sz + 0.4 { continue; }
        let p = vec3(x, height(2, x, z) + 0.05, z);
        let mut m = Mesh::new();
        m.vary = 0.05;
        m.blob(p, vec3(sz, sz * 0.75, sz), 1, 0.24, b.r.u(), &|_, n| mulc([0.60, 0.59, 0.58], 0.88 + 0.14 * n.y));
        let y = top_of(&m, x, z).unwrap_or(p.y);
        b.big[cell(x, z)].add(&m, Mat4::IDENTITY);
        b.solid.push((p, sz * 0.8, sz * 0.5));
        b.perch("rock", vec3(x, y, z), to_way(2, p));
    }
    verge(b, 2, 5400, &by_z(path_x), PATH_W, PATH_W + 2.6, (-SZ + 2.0, SZ - 2.0));
    for (i, z) in [-430.0f32, -396.0, -352.0, -318.0, -301.0, -280.0, -262.0, -240.0, -222.0, -208.0, -160.0, -120.0, -84.0, -47.0, -8.0, 33.0, 70.0, 104.0, 150.0, 190.0, 236.0, 272.0, 318.0, 352.0, 398.0, 431.0].into_iter().enumerate() {
        let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let x = path_x(z) + s * (PATH_W + 2.0);
        let p = vec3(x, height(2, x, z), z);
        let (m, _) = b.b(p);
        let e = snag(m, p, 3.6, vec3(-s * 0.9, 0.0, 0.5));
        b.solid.push((p, 0.14, 3.6));
        b.perch("snag", e, vec3(-s, 0.0, 0.0));
    }
    ((-87..=87).map(|i| { let z = i as f32 * 5.0; vec3(path_x(z), path_y(z), z) }).collect(), (vec3(path_x(-225.0), path_y(-225.0), -225.0), 0.0))
}

/// sky with sun, moon, stars and clouds for an hour of the day
pub fn sky(sun: Vec3, night: f32, warm: f32, fog: [f32; 3]) -> Mesh {
    let mut m = Mesh::new();
    m.vary = 0.0;
    m.glow = 1.0;
    let mix3 = |a: C3, b: C3| mixc(a, b, night);
    let hor = mix3(mixc([0.93, 0.95, 0.95], [1.0, 0.86, 0.70], warm), [0.12, 0.17, 0.32]);
    let hor = mixc(hor, fog, 0.35);
    let pale = mix3(mixc([0.86, 0.94, 0.98], [0.98, 0.94, 0.88], warm), [0.10, 0.14, 0.30]);
    let mid = mix3([0.60, 0.82, 0.97], [0.07, 0.10, 0.25]);
    let top = mix3([0.34, 0.63, 0.94], [0.03, 0.05, 0.16]);
    let sc = |p: Vec3| -> C3 {
        let y = p.y.max(0.0);
        let c = if y < 0.09 { mixc(hor, pale, smooth(y / 0.09)) } else if y < 0.24 { mixc(pale, mid, smooth((y - 0.09) / 0.15)) } else { mixc(mid, top, smooth((y - 0.24) / 0.6)) };
        let s = p.dot(sun).max(0.0);
        mixc(c, [1.0, 0.95, 0.80], (s.powf(14.0) * 0.7 + s.powf(80.0) * 0.3) * (1.0 - night * 0.85))
    };
    let (nu, nv) = (48, 24);
    let at = |i: i32, k: i32| {
        let a = i as f32 / nu as f32 * std::f32::consts::TAU;
        let e = (k as f32 / nv as f32 * 1.2 - 0.2) * std::f32::consts::FRAC_PI_2;
        vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos())
    };
    for i in 0..nu {
        for k in 0..nv {
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                let d = at(i + a, k + b);
                let c = sc(d);
                let q = |x: f32| (x * 255.0).clamp(0.0, 255.0) as u8;
                m.v.push(Vtx { p: (d * 1400.0).to_array(), n: [0.0, 1.0, 0.0, 0.0], c: [q(c[0]), q(c[1]), q(c[2]), 0] });
            }
        }
    }
    let disc = if night > 0.5 { [0.96, 0.96, 0.88] } else { mixc([1.0, 1.0, 0.94], [1.0, 0.90, 0.66], warm) };
    m.blob(sun * 1300.0, Vec3::splat(42.0), 2, 0.0, 2, &|_, _| disc);
    let mut r = Rng(77);
    if night > 0.3 {
        for _ in 0..260 {
            let d = vec3(r.r(-1.0, 1.0), r.r(0.08, 1.0), r.r(-1.0, 1.0)).normalize();
            let s = r.r(1.2, 3.0);
            m.blob(d * 1250.0, Vec3::splat(s), 0, 0.0, 1, &|_, _| [0.95, 0.96, 0.90]);
        }
    }
    let day = 1.0 - night;
    for _ in 0..16 {
        let a = r.f() * std::f32::consts::TAU;
        let d = r.r(520.0, 860.0);
        let c = vec3(a.cos() * d, r.r(150.0, 340.0), a.sin() * d);
        let s = r.r(28.0, 60.0);
        for k in 0..4 {
            let o = vec3((k as f32 - 1.5) * s * 0.8, r.r(-0.1, 0.25) * s, r.r(-0.3, 0.3) * s);
            let rr = s * r.r(0.6, 1.0);
            let lit = mixc([1.0, 1.0, 0.99], [1.0, 0.92, 0.82], warm * 0.6);
            m.blob(c + o, vec3(rr, rr * 0.5, rr), 1, 0.08, r.u(), &|_, n| mulc(mixc([0.90, 0.90, 0.93], lit, n.y * 0.5 + 0.5), 0.16 + 0.84 * day));
        }
    }
    m
}
