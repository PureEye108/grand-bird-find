//! The island of Hoi An. The outline is the real one of An Hoi, the island in front of the old town
//! ((c) OpenStreetMap contributors, ODbL, way 689733437), made smaller: 1 m here = 1.66 m outside, and turned: the side of the old town is in the west.
use crate::mesh::*;
use macroquad::math::*;
use std::sync::OnceLock;

const OUT: [(f32, f32); 99] = [(-33.3, -358.5), (-36.2, -362.9), (-39.7, -369.5), (-43.5, -372.0), (-47.5, -370.5), (-50.6, -367.3), (-50.9, -362.7), (-49.5, -356.9), (-48.8, -350.1), (-52.5, -338.4), (-56.2, -292.0), (-59.4, -286.2), (-62.0, -277.3), (-65.3, -268.8), (-69.3, -253.6), (-68.8, -239.9), (-71.0, -230.9), (-83.5, -201.6), (-87.5, -187.7), (-92.0, -178.5), (-95.7, -166.7), (-94.8, -162.1), (-94.3, -158.1), (-94.5, -156.7), (-96.4, -153.0), (-100.3, -141.7), (-114.2, -98.2), (-116.3, -81.5), (-119.8, -59.7), (-122.4, -30.9), (-117.2, 0.8), (-107.7, 43.9), (-107.6, 48.1), (-104.5, 57.8), (-86.4, 132.2), (-84.3, 147.6), (-97.8, 337.1), (-87.6, 368.1), (-80.6, 372.0), (-69.0, 371.5), (-54.9, 362.5), (-44.8, 352.4), (-33.1, 331.5), (-20.6, 310.9), (-2.0, 273.2), (19.0, 240.0), (25.9, 216.9), (32.7, 205.4), (38.3, 195.0), (38.7, 184.5), (40.9, 173.6), (44.0, 168.3), (50.8, 161.7), (57.9, 146.7), (59.0, 133.3), (60.7, 121.2), (66.7, 91.0), (75.0, 53.2), (82.5, 15.5), (84.5, 10.6), (84.0, 5.7), (82.5, -4.0), (84.2, -52.0), (92.1, -91.5), (94.6, -93.0), (95.3, -97.0), (93.7, -100.8), (93.2, -103.8), (93.4, -106.6), (93.1, -109.5), (92.5, -111.8), (92.3, -119.5), (95.3, -121.0), (96.8, -125.1), (96.1, -130.8), (93.1, -137.6), (90.4, -138.1), (90.0, -139.3), (93.5, -142.1), (94.7, -147.8), (92.7, -153.8), (90.2, -163.5), (89.2, -174.0), (85.8, -184.3), (78.6, -204.2), (69.9, -223.5), (60.9, -243.3), (49.5, -258.9), (48.2, -266.2), (44.6, -271.3), (31.3, -283.2), (23.3, -290.7), (11.2, -305.6), (1.7, -321.7), (-3.2, -326.0), (-7.1, -330.9), (-20.3, -349.5), (-20.6, -349.7), (-28.9, -357.5)];
/// the ends of the island
pub const END: f32 = 372.0;

pub struct Isle { sd: Vec<f32>, w: Vec<f32>, e: Vec<f32>, t: Vec<f32>, rv: Vec<f32>, re: Vec<f32>, /// the way around the island for boats: a point every 3 m, from the steps of the town to the south, round, and back
    pub ring: Vec<Vec3> }
const NX: usize = 301;
const NZ: usize = 461;
/// half of the width of the water
pub fn rw(z: f32) -> f32 { 15.0 + 5.0 * smooth((z - 120.0) / 80.0) }
fn grid(g: &[f32], x: f32, z: f32) -> f32 {
    let (x, z) = (((x + 300.0) * 0.5).clamp(0.0, NX as f32 - 1.001), ((z + 460.0) * 0.5).clamp(0.0, NZ as f32 - 1.001));
    let (i, k) = (x as usize, z as usize);
    let (u, v) = (x - i as f32, z - k as f32);
    (g[k * NX + i] * (1.0 - u) + g[k * NX + i + 1] * u) * (1.0 - v) + (g[(k + 1) * NX + i] * (1.0 - u) + g[(k + 1) * NX + i + 1] * u) * v
}
fn line(t: &[f32], z: f32) -> f32 { let z = ((z + 460.0) * 0.5).clamp(0.0, t.len() as f32 - 1.001); let i = z as usize; t[i] + (t[i + 1] - t[i]) * (z - i as f32) }
pub fn isle() -> &'static Isle { static I: OnceLock<Isle> = OnceLock::new(); I.get_or_init(make) }
/// metres from the coast of the island: + inside
pub fn sd(x: f32, z: f32) -> f32 { grid(&isle().sd, x, z) }
/// metres from the water's edge: + on land, on the island and on the other side of the river
pub fn bank(x: f32, z: f32) -> f32 { let r = rw(z); (sd(x, z) + r).abs() - r }
/// west coast (the quay of the town), east coast, road, middle of the water in the west and in the east
pub fn west(z: f32) -> f32 { line(&isle().w, z) }
pub fn east(z: f32) -> f32 { line(&isle().e, z) }
pub fn road(z: f32) -> f32 { line(&isle().t, z) }
pub fn rv(z: f32) -> f32 { line(&isle().rv, z) }
pub fn re(z: f32) -> f32 { line(&isle().re, z) }
/// the point of the ring next to a spot
pub fn on_ring(x: f32, z: f32) -> usize { let r = &isle().ring; (0..r.len()).min_by(|a, b| (r[*a].x - x).hypot(r[*a].z - z).total_cmp(&(r[*b].x - x).hypot(r[*b].z - z))).unwrap() }
/// point of the ring, any number; and the direction to the next
pub fn ring(s: f32) -> (Vec3, Vec3) { let r = &isle().ring; let n = r.len() as f32; let s = s.rem_euclid(n); let i = s as usize % r.len(); let (a, b, c) = (r[i], r[(i + 1) % r.len()], r[(i + 2) % r.len()]); let f = s.fract(); (a.lerp(b, f), ((b - a).normalize_or_zero() * (1.0 - f) + (c - b).normalize_or_zero() * f).normalize_or(Vec3::Z)) }
fn soft(v: &mut Vec<f32>, n: usize) { for _ in 0..n { let o = v.clone(); let l = o.len(); for i in 0..l { let (mut s, mut c) = (0.0, 0.0); for k in -6i32..=6 { s += o[(i as i32 + k).clamp(0, l as i32 - 1) as usize]; c += 1.0; } v[i] = s / c; } } }

fn make() -> Isle {
    let p: Vec<Vec2> = OUT.iter().map(|q| vec2(q.0, q.1)).collect();
    let n = p.len();
    let dist = |q: Vec2| {
        let (mut d, mut inn) = (1e9f32, false);
        for i in 0..n {
            let (a, b) = (p[i], p[(i + 1) % n]);
            let e = b - a;
            let t = ((q - a).dot(e) / e.length_squared().max(1e-4)).clamp(0.0, 1.0);
            d = d.min(q.distance_squared(a + e * t));
            if (a.y > q.y) != (b.y > q.y) && q.x < a.x + e.x * (q.y - a.y) / e.y { inn = !inn; }
        }
        if inn { d.sqrt() } else { -d.sqrt() }
    };
    let g: Vec<f32> = (0..NX * NZ).map(|i| dist(vec2((i % NX) as f32 * 2.0 - 300.0, (i / NX) as f32 * 2.0 - 460.0))).collect();
    let (mut w, mut e, mut t) = (vec![], vec![], vec![]);
    for k in 0..NZ {
        let z = (k as f32 * 2.0 - 460.0).clamp(-END + 3.0, END - 3.0);
        let (mut a, mut b) = (999.0f32, -999.0f32);
        for i in 0..n { let (p, q) = (p[i], p[(i + 1) % n]); if (p.y > z) != (q.y > z) { let x = p.x + (q.x - p.x) * (z - p.y) / (q.y - p.y); a = a.min(x); b = b.max(x); } }
        w.push(a); e.push(b);
        // the road: near the quay in the town, in the middle between the fields
        let l = b - a;
        let far = 0.42 * l;
        t.push(a + far + ((0.60 * l).min(47.0) - far) * (1.0 - smooth((z + 120.0) / 70.0)));
    }
    soft(&mut t, 3);
    // the ring: walk away from the coast until the middle of the water
    let mut c: Vec<Vec2> = vec![];
    for i in 0..n { let (a, b) = (p[i], p[(i + 1) % n]); let m = (a.distance(b) / 4.0).ceil().max(1.0) as i32; for j in 0..m { c.push(a.lerp(b, j as f32 / m as f32)); } }
    let mut r: Vec<Vec2> = c.iter().map(|q| { let mut q = *q; for _ in 0..60 { let d = dist(q) + rw(q.y); if d.abs() < 0.3 { break; } let gr = vec2(dist(q + Vec2::X) - dist(q - Vec2::X), dist(q + Vec2::Y) - dist(q - Vec2::Y)).normalize_or(Vec2::X); q -= gr * d * 0.7; } q }).collect();
    let even = |r: &Vec<Vec2>| { let mut o = vec![r[0]]; for i in 1..=r.len() { let q = r[i % r.len()]; loop { let l = *o.last().unwrap(); let d = l.distance(q); if d < 3.0 { break; } o.push(l + (q - l) / d * 3.0); } } if o.len() > 2 && o[0].distance(*o.last().unwrap()) < 1.5 { o.pop(); } o };
    r = even(&r);
    for _ in 0..12 { let o = r.clone(); let l = o.len(); for i in 0..l { r[i] = (o[(i + l - 1) % l] + o[i] * 2.0 + o[(i + 1) % l]) * 0.25; } }
    r = even(&r);
    // begins at the steps of the town and goes south along the west side
    let at = (0..r.len()).filter(|i| r[*i].x < -40.0).min_by(|a, b| (r[*a].y + 140.0).abs().total_cmp(&(r[*b].y + 140.0).abs())).unwrap();
    r.rotate_left(at);
    if r[5].y < r[0].y { r[1..].reverse(); }
    let (mut rv, mut re) = (vec![], vec![]);
    for k in 0..NZ {
        let z = (k as f32 * 2.0 - 460.0).clamp(-END + 6.0, END - 6.0);
        let (mut a, mut b) = (999.0f32, -999.0f32);
        for i in 0..r.len() { let (p, q) = (r[i], r[(i + 1) % r.len()]); if (p.y > z) != (q.y > z) { let x = p.x + (q.x - p.x) * (z - p.y) / (q.y - p.y); a = a.min(x); b = b.max(x); } }
        rv.push(a); re.push(b);
    }
    Isle { sd: g, w, e, t, rv, re, ring: r.into_iter().map(|q| vec3(q.x, 0.0, q.y)).collect() }
}

#[cfg(test)]
mod t { #[test] fn show() { for z in [-300.0f32, -250.0, -225.0, -187.0, -150.0, -120.0, 0.0, 250.0] { println!("z {z} west {:.0} road {:.0} east {:.0}", super::west(z), super::road(z), super::east(z)); } } }
