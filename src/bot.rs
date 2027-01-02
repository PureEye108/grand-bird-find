//! The computer player: walks, finds, goes slowly, takes the picture, answers. For tests and for the film.
use crate::data::*;
use crate::outing::*;
use crate::mesh::Rng;
use macroquad::math::*;

#[derive(Default, Clone)]
pub struct Report { pub photos: u32, pub hits: u32, pub nobird: u32, pub hidden: u32, pub flew: u32, pub falls: u32, pub stuck: Vec<(i32, i32)>, pub stars: [u32; 4], pub right: u32, pub wrong: u32, pub bad: u32, pub given_up: u32, pub species: Vec<usize> }

/// what the person of the long test wants now
#[derive(Default, Clone)]
pub struct Task { pub birds: Option<Vec<usize>>, pub habs: Option<&'static [crate::hab::Hab]>, pub go: Option<Vec3>, pub near: f32, pub bino: bool, pub lie: bool, pub fly: bool, pub hold: bool }
pub struct Bot { pub task: Task, target: Option<(usize, usize)>, way: Vec<Vec3>, wait: f32, aim_t: f32, side: f32, side_t: f32, goal: Vec3, pub rep: Report, rng: Rng, skip: Vec<(usize, f32)>, on_target: f32, pub done: Vec<usize> }

impl Bot {
    pub fn new(seed: u32) -> Bot {
        Bot { task: Task::default(), target: None, way: vec![], wait: 0.0, aim_t: 0.0, side: 0.0, side_t: 0.0, goal: Vec3::ZERO, rep: Report::default(), rng: Rng(seed | 1), skip: vec![], on_target: 0.0, done: vec![] }
    }
    /// nearest points of the path up to the point next to the goal
    fn route(&mut self, g: &Outing, to: Vec3) {
        if g.place.kind == 0 { self.way = g.place.route(g.pos, to, false).into_iter().skip(1).collect(); return; }
        let p = &g.place.path;
        let near = |q: Vec3| (0..p.len()).min_by(|a, b| p[*a].distance(q).total_cmp(&p[*b].distance(q))).unwrap();
        // walk over the graph of path points (neighbours closer than 6.5 m, or a free crossing)
        let (s, e) = (near(g.pos), near(to));
        let n = p.len();
        let mut dist = vec![f32::MAX; n];
        let mut from = vec![usize::MAX; n];
        let mut open = vec![s];
        dist[s] = 0.0;
        while let Some(k) = (0..open.len()).min_by(|a, b| dist[open[*a]].total_cmp(&dist[open[*b]])) {
            let c = open.swap_remove(k);
            if c == e { break; }
            for q in 0..n {
                let d = p[c].distance(p[q]);
                let cross = d < 62.0 && g.place.kind == 1 && (p[c].z - p[q].z).abs() < 3.0 && g.place.clear(p[c] + Vec3::Y * 0.8, p[q] + Vec3::Y * 0.8);
                if q != c && (d < 7.5 || cross) { let nd = dist[c] + d * if cross { 1.2 } else { 1.0 }; if nd < dist[q] { dist[q] = nd; from[q] = c; open.push(q); } }
            }
        }
        self.way.clear();
        let mut c = e;
        while c != usize::MAX { self.way.push(p[c]); c = from[c]; }
    }
    pub fn think(&mut self, g: &Outing, dt: f32) -> Input {
        let mut i = Input::default();
        for s in &mut self.skip { s.1 -= dt; }
        self.skip.retain(|s| s.1 > 0.0);
        let task = self.task.clone();
        if task.hold { return i; }
        // binoculars: turn to one bird after the other and rest there
        if task.bino {
            i.view = View::Bino;
            let e = g.eye();
            let c = (0..g.birds.len()).filter(|k| g.birds[*k].spotted <= 0.0 && g.aim_point(*k).distance(e) < g.reach() * 0.9 && g.place.clear(e, g.aim_point(*k)) && !self.skip.iter().any(|s| s.0 == g.birds[*k].perch)).min_by(|a, b| g.aim_point(*a).distance(e).total_cmp(&g.aim_point(*b).distance(e)));
            if let Some(k) = c {
                self.aim_t += dt;
                if self.aim_t > 9.0 { self.aim_t = 0.0; self.skip.push((g.birds[k].perch, 60.0)); }
                let v = (g.aim_point(k) - e).normalize();
                let l = g.look();
                let m = vec2(wrap(Outing::yaw_to(v) - Outing::yaw_to(l)), v.y.asin() - l.y.asin()) * (dt * 5.0).min(1.0);
                i.turn = if m.length() > 1.1 * dt { m.normalize() * 1.1 * dt } else { m };
                return i;
            }
            // nobody to see here: walk on a little
            i.view = View::Walk;
            i.mv.y = 1.0; i.turn.x = 0.4 * dt;
            if g.stuck > 0.5 { i.turn.x = 2.0 * dt; }
            return i;
        }
        // somewhere first
        if let Some(q) = task.go {
            if vec2(q.x - g.pos.x, q.z - g.pos.z).length() < task.near { i.enter = (g.t * 20.0) as i32 % 16 == 0; i.view = View::Walk; return i; }
            if self.goal.distance(q) > 0.5 || self.way.is_empty() && g.pos.distance(q) > 16.0 { self.goal = q; self.target = None; self.route(g, q); if g.place.kind == 0 { let mut w = self.way.clone(); w.insert(0, q); self.way = w; } }
            while self.way.last().map_or(false, |w| vec2(w.x - g.pos.x, w.z - g.pos.z).length() < 1.8) { self.way.pop(); }
            let to = self.way.last().copied().unwrap_or(q);
            let v = vec3(to.x - g.pos.x, 0.0, to.z - g.pos.z);
            let dy = wrap(Outing::yaw_to(v) - g.yaw);
            i.turn.x = dy.clamp(-2.6 * dt, 2.6 * dt);
            i.mv = vec2(-dy.sin(), dy.cos().max(0.0));
            i.run = true;
            if g.stuck > 1.0 { i.mv.x += if (g.t * 0.4) as i32 % 2 == 0 { 1.6 } else { -1.6 }; i.jump = (g.t * 20.0) as i32 % 30 == 0; }
            return i;
        }
        // still the same bird?
        if let Some((b, sp)) = self.target { if b >= g.birds.len() || g.birds[b].sp != sp || !matches!(g.birds[b].state, State::Sit | State::Soar { .. }) { self.target = None; self.way.clear(); } }
        if self.target.is_none() {
            self.wait -= dt;
            if self.wait > 0.0 { return i; }
            let score = |k: usize| { let b = &g.birds[k]; b.pos.distance(g.pos) + if self.done.contains(&b.sp) { 90.0 } else { 0.0 } };
            let c = (0..g.birds.len()).filter(|k| matches!(g.birds[*k].state, State::Sit | State::Soar { .. }) && !self.skip.iter().any(|s| s.0 == g.birds[*k].perch) && task.birds.as_ref().map_or(true, |l| l.contains(&g.birds[*k].sp)) && task.habs.map_or(true, |h| h.contains(&g.place.perches[g.birds[*k].perch].hab)) && (!task.fly || !matches!(g.birds[*k].state, State::Sit))).min_by(|a, b| score(*a).total_cmp(&score(*b)));
            match c {
                Some(k) => { self.target = Some((k, g.birds[k].sp)); self.aim_t = 0.0; self.on_target = 0.0; self.goal = g.birds[k].pos; self.route(g, g.birds[k].pos); }
                None => { self.wait = 1.0; return i; }
            }
        }
        let (k, sp) = self.target.unwrap();
        let s = &SPECIES[sp];
        let p = g.aim_point(k);
        let d = p.distance(g.eye());
        // on open ground a person who lies down looks harmless
        let shy = matches!(g.place.perches[g.birds[k].perch].hab, crate::hab::Hab::Sand | crate::hab::Hab::Rocks | crate::hab::Hab::Wet | crate::hab::Hab::River);
        let soar = matches!(g.birds[k].state, State::Soar { .. });
        let mm1 = g.zoom_range().1;
        // good distance: not nearer than the bird allows, near enough for the lens
        let want = if soar { 85.0 } else { (s.cm / 100.0 / (0.32 * 2.0 * (12.0 / mm1))).clamp(s.away * 0.80, 26.0) };
        let clear = g.place.clear(g.eye(), p) && g.place.clear(g.eye(), p + Vec3::Y * s.cm * 0.002);
        self.aim_t += dt;
        if self.aim_t > 75.0 { self.rep.given_up += 1; self.skip.push((g.birds[k].perch, 90.0)); self.target = None; return i; }
        let in_reach = d < want * 1.06 && clear;
        if in_reach || (g.view == View::Camera && clear && d < want * 1.35) {
            // camera up, follow, hold the breath, click
            i.view = View::Camera;
            i.crouch = true;
            i.flat = shy || task.lie;
            if g.view != View::Camera { return i; }
            let v = (p - g.eye()).normalize();
            let l = g.look();
            let dy = wrap(Outing::yaw_to(v) - Outing::yaw_to(l));
            let dp = v.y.asin() - l.y.asin();
            let mv = vec2(dy, dp) * (dt * 6.0).min(1.0);
            let mx = 0.9 * dt;
            i.turn = if mv.length() > mx { mv.normalize() * mx } else { mv };
            let size = s.cm / 100.0 / (2.0 * d * (g.fov() * 0.5).tan());
            i.zoom = if size < 0.42 / crate::outing::WIDE && g.mm < mm1 { 1.5 * dt * 10.0 } else if size > 0.75 / crate::outing::WIDE { -1.5 * dt * 10.0 } else { 0.0 };
            let off = vec2(dy, dp).length() / g.fov();
            i.run = off < 0.25;
            if off < 0.12 { self.on_target += dt; } else { self.on_target = 0.0; }
            if self.on_target > 1.3 { i.shoot = true; self.on_target = 0.0; self.wait = 1.2; self.skip.push((g.birds[k].perch, 60.0)); self.target = None; self.way.clear(); }
            return i;
        }
        // walk: along the path, then the last steps towards a place with a free view
        while self.way.last().map_or(false, |w| vec2(w.x - g.pos.x, w.z - g.pos.z).length() < 1.6) { self.way.pop(); }
        let to = match self.way.last() { Some(w) if d > want * 1.05 || self.way.len() > 1 => *w, _ => {
            self.side_t -= dt;
            if self.side_t < 0.0 { self.side_t = 2.5; self.side = self.rng.r(-1.0, 1.0); }
            let f = vec3(p.x - g.pos.x, 0.0, p.z - g.pos.z).normalize_or_zero();
            let r = vec3(-f.z, 0.0, f.x);
            g.pos + (f * if d > want { 1.0 } else { -0.3 } + r * self.side * 1.5) * 3.0
        } };
        let v = vec3(to.x - g.pos.x, 0.0, to.z - g.pos.z);
        let dy = wrap(Outing::yaw_to(v) - g.yaw);
        i.turn.x = dy.clamp(-2.2 * dt, 2.2 * dt);
        i.turn.y = (0.02 - g.pitch) * (dt * 2.0).min(1.0);
        i.mv = vec2(-dy.sin(), dy.cos().max(0.0));
        let close = g.birds.iter().any(|b| b.pos.distance(g.pos) < SPECIES[b.sp].away * 2.1);
        i.run = !close && d > 40.0;
        i.flat = shy && d < s.away * 1.5 || task.lie && d < want * 1.3;
        i.crouch = d < s.away * 1.9 || g.birds.iter().any(|b| matches!(b.state, State::Sit) && b.pos.distance(g.pos) < SPECIES[b.sp].away * 1.05);
        if g.stuck > 1.5 { let q = ((g.pos.x / 4.0) as i32 * 4, (g.pos.z / 4.0) as i32 * 4); if !self.rep.stuck.contains(&q) { self.rep.stuck.push(q); } i.mv.x += if (g.t * 0.5) as i32 % 2 == 0 { 1.5 } else { -1.5 }; }
        i
    }
    pub fn watch(&mut self, g: &Outing, ev: &[Ev]) {
        let h = crate::place::height(g.place.kind, g.pos.x, g.pos.z);
        if g.pos.y < h - 0.6 || !g.pos.is_finite() { self.rep.falls += 1; }
        for e in ev {
            match e {
                Ev::Flew(_) => self.rep.flew += 1,
                Ev::Shot(s) => {
                    self.rep.photos += 1;
                    if s.bird.is_none() { if s.open < 0.0 { self.rep.hidden += 1; } else { self.rep.nobird += 1; } continue; }
                    self.rep.hits += 1;
                    self.rep.stars[s.stars as usize] += 1;
                    if chance(g.place.kind, g.month, g.hour, s.sp) <= 0.0 || (matches!(g.birds[s.bird.unwrap()].state, State::Sit) && !crate::hab::fits(s.sp, { let q = g.birds[s.bird.unwrap()].pos; crate::land::hab(g.place.kind, q.x, q.z) })) { self.rep.bad += 1; }
                    if !self.done.contains(&s.sp) { self.done.push(s.sp); }
                    if !self.rep.species.contains(&s.sp) { self.rep.species.push(s.sp); }
                    if self.rng.f() < 0.8 { self.rep.right += 1; } else { self.rep.wrong += 1; }
                }
                _ => {}
            }
        }
    }
}

/// rounds without a window
pub fn rounds(n: u32, minutes: f32) {
    let mut all = Report::default();
    let only: Option<usize> = std::env::var("PLACE").ok().and_then(|v| v.parse().ok());
    for kind in (0..crate::place::NP).filter(|k| only.map_or(true, |o| o == *k)) {
        for r in 0..n {
            let (hour, month) = ([6.2, 15.6, 8.5][r as usize % 3], [2, 10, 6][r as usize % 3]);
            let mut g = Outing::new(crate::place::Place::build(kind), 1000 + r * 77 + kind as u32, hour, month);
            // in Son Tra every round begins at another real place
            if kind == 0 { let q = crate::land::real().names[(r as usize * 5 + 13) % 14].1; let p = *g.place.path.iter().min_by(|a, b| vec2(a.x, a.z).distance(q).total_cmp(&vec2(b.x, b.z).distance(q))).unwrap(); g.pos = p; g.fill(); }
            if r == 0 { let mut k: std::collections::BTreeMap<&str, usize> = Default::default(); for p in &g.place.perches { *k.entry(p.kind).or_default() += 1; } println!("place {kind}: seats {k:?}, triangles {}", g.place.chunks.iter().map(|c| c.mesh.v.len() / 3).sum::<usize>());
                for (i, s) in SPECIES.iter().enumerate() { if s.month[kind].iter().any(|x| *x > 0.0) {
                    let mut k: std::collections::BTreeMap<String, usize> = Default::default();
                    let mut far = 0.0f32;
                    for p in g.place.perches.iter().filter(|p| s.per.contains(&p.kind) && crate::hab::fits(i, p.hab)) {
                        *k.entry(format!("{:?}", p.hab)).or_default() += 1;
                        // nearest open water around the seat
                        let mut d = 99.0f32;
                        for a in 0..24 { for r in 0..70 { let (x, z) = (p.pos.x + (a as f32 * 0.2618).cos() * r as f32 * 0.5, p.pos.z + (a as f32 * 0.2618).sin() * r as f32 * 0.5); let h = crate::place::height(kind, x, z); if (crate::place::water(kind) > -1.0 && h < 0.0) || ((x - crate::place::path_x(z) - crate::land::STREAM).abs() < 1.7 && kind == 2) || (kind == 0 && crate::land::stream_d(x, z) < 0.9) { d = d.min(r as f32 * 0.5); } } }
                        far = far.max(d);
                    }
                    println!("  {:9} {k:?}  farthest from water {far:.0} m{}", s.id, if k.values().sum::<usize>() < 5 { "   FEW SEATS" } else { "" });
                } } }
            let mut b = Bot::new(5 + r);
            let dt = 1.0 / 30.0;
            for _ in 0..(minutes * 60.0 / dt) as i32 {
                let i = b.think(&g, dt);
                let ev = g.update(dt, &i);
                b.watch(&g, &ev);
            }
            let p = &b.rep;
            println!("place {kind} round {} month {:2} from {hour:4.1}h: photos {:3} hits {:3} hidden {} nobird {} | stars1/2/3 {:?} | flew {} gave up {} falls {} wrong place/time {} stuck {:?} | species {}: {}", r + 1, month + 1, p.photos, p.hits, p.hidden, p.nobird, &p.stars[1..], p.flew, p.given_up, p.falls, p.bad, p.stuck, p.species.len(), p.species.iter().map(|s| SPECIES[*s].id).collect::<Vec<_>>().join(" "));
            all.photos += p.photos; all.hits += p.hits; all.hidden += p.hidden; all.falls += p.falls; all.bad += p.bad; all.nobird += p.nobird; all.stuck.extend(p.stuck.iter()); all.given_up += p.given_up;
        }
    }
    println!("ALL: photos {} hits {} hidden {} nobird {} falls {} wrong {} gave up {} stuck places {}", all.photos, all.hits, all.hidden, all.nobird, all.falls, all.bad, all.given_up, all.stuck.len());
}

/// driving, flying birds, light: things the walking robot does not test
pub fn chauffeur(g: &Outing, goal: Vec3, stop: bool) -> Input {
    let Some(i) = g.drive else { return Input::default() };
    let (z, left);
    if g.place.kind == 0 {
        // follow the roads: a point some metres ahead
        let r = g.place.route(g.pos, goal, true);
        let ahead = 5.0 + g.speed * 0.55;
        left = r.windows(2).skip(1).map(|w| w[0].distance(w[1])).sum::<f32>();
        let mut l = 0.0;
        let mut q = r[r.len() - 1];
        for w in r[1..].windows(2).rev() { q = w[0]; l += w[0].distance(w[1]); if l > ahead { break; } }
        z = q;
    } else {
        let s = (goal.z - g.pos.z).signum();
        left = (goal.z - g.pos.z).abs();
        let zz = g.pos.z + s * (6.0 + g.speed * 0.6).min(left + 2.0);
        z = vec3(crate::place::path_x(zz), 0.0, zz);
    }
    let dy = wrap(Outing::yaw_to(vec3(z.x - g.pos.x, 0.0, z.z - g.pos.z)) - g.cars[i].yaw);
    let gas = if stop && left < g.speed * 1.1 { if g.speed > 0.4 { -0.8 } else { 0.0 } } else if dy.abs() > 1.2 { 0.25 } else if g.speed > 8.0 && dy.abs() > 0.35 { -0.3 } else { 1.0 };
    Input { mv: vec2(-dy * 2.2, gas), ..Default::default() }
}
/// Son Tra: drive to the end of every road, look for leaves at eye height
fn tour() {
    let dt = 1.0 / 30.0;
    for car in 0..2u8 {
        let mut g = Outing::new(crate::place::Place::build(0), 77, 9.0, 2);
        let i = g.cars.iter().position(|c| c.kind == car).unwrap();
        g.pos = g.cars[i].pos + vec3(0.6, 0.0, 0.6);
        g.update(dt, &Input { enter: true, ..Default::default() });
        let mut goals: Vec<(String, Vec3)> = vec![];
        for (r, l) in crate::land::real().roads.iter().zip(crate::land::roads()) { goals.push((format!("{} start", r.0), l[0])); goals.push((format!("{} end", r.0), *l.last().unwrap())); }
        for (name, q) in goals {
            let (mut t, mut crash, mut top, mut out, mut low, mut green, mut near, mut all) = (0.0, 0, 0.0f32, 0.0f32, 0, 0, 0, 0);
            let mut deep = 0;
            let (mut slow, mut back, mut backs) = (0.0f32, 0.0f32, 0);
            while vec2(g.pos.x - q.x, g.pos.z - q.z).length() > 6.0 && t < 500.0 {
                t += dt;
                let mut inp = chauffeur(&g, q, false);
                // against a bank: back up and turn, as a person would
                if g.speed < 0.6 { slow += dt; } else if back <= 0.0 { slow = 0.0; }
                if slow > 4.0 { back = 1.6; slow = 0.0; backs += 1; }
                if back > 0.0 { back -= dt; inp.mv = vec2(-inp.mv.x, -1.0); }
                let ev = g.update(dt, &inp);
                crash += ev.iter().filter(|e| matches!(e, Ev::Crash)).count();
                top = top.max(g.speed);
                out = out.max(crate::land::road_d(g.pos.x, g.pos.z));
                if g.pos.y < crate::place::height(0, g.pos.x, g.pos.z) - 0.8 { low += 1; }
                if crate::place::height(0, g.pos.x, g.pos.z) < 0.3 { deep += 1; }
                if g.place.leaves(g.third().0, 0.0) { green += 1; }
                near += (g.pos.distance(g.third().0) < 2.2) as i32; all += 1;
            }
            println!("drive {} to {name}: {}{t:.0} s, top {:.0} km/h, crashes {crash}, farthest from the middle of the road {out:.1} m, below ground {low}, in water {deep}, backed up {backs}, camera in leaves {green}, too near {near} of {all}", ["scooter", "jeep"][car as usize], if t >= 500.0 { "STUCK, " } else { "" }, top * 3.6);
            if t >= 500.0 { println!("   at {:?}", g.pos); g.cars[g.drive.unwrap()].pos = q; g.pos = q; }
        }
        if car == 0 {
            let (mut bad, mut n, mut at) = (0, 0, vec![]);
            for z in -350..350 { for x in -700..710 { let (x, z) = (x as f32, z as f32); if crate::land::road_d(x, z) < 2.6 || crate::land::way_d(0, x, z) < 0.8 { n += 1; if g.place.leaves(vec3(x, g.floor(x, z) + 1.7, z), 0.0) { bad += 1; if at.len() < 8 { at.push((x as i32, z as i32)); } } } } }
            println!("roads and trails place 0: {n} spots, tree crown at eye height on {bad} {at:?}");
            // everybody can walk every trail
            for (k, w) in crate::land::ways(0).iter().enumerate() {
                g.drive = None;
                let mut worst = 0.0f32;
                for s in w.p.windows(2) { worst = worst.max((s[1].y - s[0].y).abs() / vec2(s[1].x - s[0].x, s[1].z - s[0].z).length().max(0.1)); }
                g.pos = w.p[0];
                g.view = View::Walk;
                let (mut j, mut t) = (1, 0.0);
                while j < w.p.len() && t < 300.0 { t += dt; let q = w.p[j]; let v = vec3(q.x - g.pos.x, 0.0, q.z - g.pos.z); if v.length() < 1.2 { j += 1; continue; } g.yaw = Outing::yaw_to(v); g.update(dt, &Input { mv: vec2(0.0, 1.0), run: true, ..Default::default() }); }
                println!("  trail {k}: {} points, steepest {worst:.2}, {}", w.p.len(), if j == w.p.len() { format!("walked in {t:.0} s") } else { format!("STUCK at {:?}", g.pos) });
            }
            for r in crate::land::roads() { let w = r.windows(2).map(|s| (s[1].y - s[0].y).abs() / 2.5).fold(0.0, f32::max); print!("steepest road {w:.2}  "); }
            println!();
            for (k, n) in crate::land::real().names.iter().enumerate() { let d = crate::land::road_d(n.1.x, n.1.y).min(crate::land::way_d(0, n.1.x, n.1.y)); println!("  place {} {}: {:.0} m from a way, height {:.1}, {:?}", k + 1, n.0[0], d, crate::place::height(0, n.1.x, n.1.y), crate::land::hab(0, n.1.x, n.1.y)); }
        }
    }
}
/// the autopilot in all places, to every named place and to random spots
pub fn pilots() {
    let dt = 1.0 / 30.0;
    for kind in 0..crate::place::NP { for car in 0..2u8 {
        let mut g = Outing::new(crate::place::Place::build(kind), 5, 9.0, 2);
        let i = g.cars.iter().position(|c| c.kind == car).unwrap();
        g.drive = Some(i); g.pos = g.cars[i].pos;
        let mut r = Rng(99 + car as u32);
        let mut goals: Vec<Vec2> = if kind == 0 { crate::land::real().names.iter().map(|n| n.1).collect() } else { vec![] };
        for _ in 0..14 { goals.push(vec2(r.r(-0.9, 0.9) * if kind == 0 { 600.0 } else { 90.0 }, r.r(-0.95, 0.95) * crate::place::sz(kind))); }
        let (mut bad, mut crash, mut jumps, mut off, mut all, mut dist, mut worst) = (0, 0, 0, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for q in &goals {
            let v = g.plan(q.x, q.y);
            let line = v.clone();
            let end = v[0];
            dist += v.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
            g.pilot = Some(Pilot::new(v));
            let mut t = 0.0;
            loop {
                let old = g.pos;
                let (inp, there) = g.pilot_step(dt);
                let moved = g.pos.distance(old) > 1.0;
                if moved { jumps += 1; println!("    put forward at {old:?}"); }
                crash += g.update(dt, &inp).iter().filter(|e| matches!(e, Ev::Crash)).count();
                t += dt;
                if t < 0.05 { let d = line.iter().map(|p| vec2(p.x - g.pos.x, p.z - g.pos.z).length()).fold(99.0, f32::min); if d > 12.0 { println!("    starts {d:.0} m from its way: {:?} to {q:?}, points {}", g.pos, line.len()); } }
                off = off.max(line.iter().map(|p| vec2(p.x - g.pos.x, p.z - g.pos.z).length()).fold(99.0, f32::min));
                if there { break; }
                if t > 400.0 { bad += 1; println!("    NOT THERE {q:?} at {:?}", g.pos); g.pilot = None; break; }
            }
            g.pilot = None;
            worst = worst.max(vec2(g.pos.x - end.x, g.pos.z - end.z).length());
            all += t;
        }
        println!("autopilot place {kind} {}: {} trips, {dist:.0} m in {all:.0} s ({:.0} km/h), not arrived {bad}, crashes {crash}, put forward {jumps}, farthest from the way {off:.1} m, stops within {worst:.1} m", ["scooter", "jeep"][car as usize], goals.len(), dist / all * 3.6);
    } }
}
/// photos from the seat: refused while driving, possible when the vehicle stands, and it drives on afterwards
fn from_seat() {
    use crate::outing::View;
    let dt = 1.0 / 30.0;
    let (mut tries, mut hits, mut moving, mut on, mut stars) = (0, 0, 0, 0, [0; 4]);
    for kind in 0..crate::place::NP { for car in 0..2u8 {
        let mut g = Outing::new(crate::place::Place::build(kind), 5, 9.0, if kind == 6 { 5 } else { 1 });
        let Some(i) = g.cars.iter().position(|c| c.kind == car) else { continue };
        g.pos = g.cars[i].pos + vec3(0.6, 0.0, 0.6);
        g.update(dt, &Input { enter: true, ..Default::default() });
        for _ in 0..60 { g.update(dt, &Input { mv: vec2(0.0, 1.0), ..Default::default() }); }
        if g.speed > 1.0 { g.update(dt, &Input { mv: vec2(0.0, 1.0), view: View::Camera, ..Default::default() }); if g.view == View::Camera { moving += 1; } }
        let mut n = 0;
        while !g.parked() && n < 300 { let v = g.cars[i].speed; g.update(dt, &Input { mv: vec2(0.0, if v > 0.4 { -1.0 } else { 0.0 }), ..Default::default() }); n += 1; }
        // the nearest seat with a free view, and a bird on it
        let e = g.eye();
        let q = (0..g.place.perches.len()).filter(|q| { let p = g.place.perches[*q].pos + Vec3::Y * 0.1; let d = p.distance(e); g.place.perches[*q].kind != "swim" && d > 6.0 && d < 40.0 && g.place.clear(e, p) && !g.place.leaves(p, 0.05) }).min_by(|a, b| g.place.perches[*a].pos.distance(e).total_cmp(&g.place.perches[*b].pos.distance(e)));
        let Some(q) = q else { println!("seat: place {kind} car {car}: no perch in view"); continue };
        tries += 1;
        let old = g.pos;
        for _ in 0..40 { g.update(dt, &Input { view: View::Camera, zoom: 3.0, ..Default::default() }); }
        let open = g.place.perches[q].open;
        { let p = g.place.perches[q].pos; let b = &mut g.birds[0]; b.pos = p; b.perch = q; b.state = crate::outing::State::Sit; b.yaw = Outing::yaw_to(vec3(-open.z, 0.0, open.x)); }
        let v = (g.aim_point(0) - g.eye()).normalize();
        g.yaw = Outing::yaw_to(v); g.pitch = v.y.asin();
        let ev = g.update(0.001, &Input { view: View::Camera, shoot: true, ..Default::default() });
        for x in ev { if let Ev::Shot(s) = x { if s.bird.is_some() { hits += 1; } stars[s.stars as usize] += 1; } }
        if g.pos.distance(old) > 0.05 { println!("seat: place {kind} car {car} rolled {:.2} m", g.pos.distance(old)); }
        for _ in 0..60 { g.update(dt, &Input { mv: vec2(0.0, 1.0), ..Default::default() }); }
        if g.view == View::Walk && g.drive == Some(i) && g.pos.distance(old) > 1.0 { on += 1; }
    } }
    println!("photos from the seat: {tries} tries, {hits} birds in the picture, stars {stars:?}, camera while driving {moving}, drove on {on}");
}
pub fn checks() {
    {
        // the jump: height, time, and back on the ground
        let mut g = Outing::new(crate::place::Place::build(1), 3, 9.0, 2);
        let (y0, mut top, mut air) = (g.pos.y, 0.0f32, 0.0);
        g.update(0.016, &Input { jump: true, ..Default::default() });
        while g.hop > 0.0 && air < 5.0 { top = top.max(g.pos.y - y0); air += 0.016; g.update(0.016, &Input::default()); }
        println!("jump: {top:.2} m high, {air:.2} s, on the ground again {:.2} m", g.pos.y - y0);
    }
    from_seat();
    pilots();
    let dt = 1.0 / 30.0;
    tour();
    for kind in 1..crate::place::NP {
        for car in 0..2u8 {
            let mut g = Outing::new(crate::place::Place::build(kind), 77, 9.0, 2);
            let Some(i) = g.cars.iter().position(|c| c.kind == car) else { continue };
            g.pos = g.cars[i].pos + vec3(0.6, 0.0, 0.6);
            let ev = g.update(dt, &Input { enter: true, ..Default::default() });
            let on = ev.iter().any(|e| matches!(e, Ev::Ride));
            // to the south end, then to the north end
            let line = |z: f32| match kind { 1 => if car == 1 { 12.0 } else { 26.5 }, 3.. => crate::wild::tx(kind, z), _ => crate::place::path_x(z) };
            let (mut green, mut near, mut all) = (0, 0, 0);
            let (mut crash, mut t, mut top, mut out, mut low) = (0, 0.0, 0.0f32, 0.0f32, 0);
            for goal in [430.0f32, -430.0] {
                let mut guard = 0.0;
                while (g.pos.z - goal).abs() > 8.0 && guard < 400.0 {
                    guard += dt; t += dt;
                    let s = (goal - g.pos.z).signum();
                    let z = g.pos.z + s * (6.0 + g.speed * 0.6);
                    let v = vec3(line(z) - g.pos.x, 0.0, z - g.pos.z);
                    let dy = wrap(Outing::yaw_to(v) - g.cars[i].yaw);
                    let gas = if dy.abs() > 1.2 { 0.25 } else if g.speed > 13.0 && dy.abs() > 0.25 { -0.4 } else { 1.0 };
                    let ev = g.update(dt, &Input { mv: vec2(-dy * 2.2, gas), ..Default::default() });
                    if g.place.leaves(g.third().0, 0.0) { green += 1; if green % 40 == 1 && std::env::var("TELL").is_ok() { let q = g.third().0; println!("   camera in leaves at {:.0} {:.0}, car {:.0} {:.0}, way {:.1}, crown {:?}", q.x, q.z, g.pos.x, g.pos.z, crate::land::way_d(kind, g.pos.x, g.pos.z), g.place.crowns.iter().find(|(c, r)| ((q - *c) / *r).length_squared() < 1.0)); } }
                    near += (g.pos.distance(g.third().0) < 2.2) as i32; all += 1;
                    crash += ev.iter().filter(|e| matches!(e, Ev::Crash)).count();
                    top = top.max(g.speed);
                    out = out.max((g.pos.x - line(g.pos.z)).abs());
                    if g.pos.y < crate::place::height(kind, g.pos.x, g.pos.z) - 0.8 { low += 1; }
                }
                if guard >= 400.0 { println!("  STUCK at x {:.0} z {:.0}", g.pos.x, g.pos.z); }
            }
            for _ in 0..200 { g.update(dt, &Input { mv: vec2(0.0, if g.speed > 0.3 { -1.0 } else { 0.0 }), ..Default::default() }); }
            let ev = g.update(dt, &Input { enter: true, ..Default::default() });
            if car == 0 {
                // every road and trail, at the height of the eyes: is a tree crown in the way?
                let (mut bad, mut n, mut at) = (0, 0, vec![]);
                let mut z = -440.0f32;
                while z < 440.0 { let mut x = -296.0f32; while x < 296.0 {
                    let road = kind != 2 && (x - line(z)).abs() < 3.0;
                    if road || crate::land::way_d(kind, x, z) < 0.8 { n += 1; let p = vec3(x, g.floor(x, z) + 1.7, z); if g.place.leaves(p, 0.0) { bad += 1; if bad == 1 { for (c, r) in &g.place.crowns { if ((p - *c) / *r).length_squared() < 1.0 { println!("  crown {c:?} {r:?}, ground {p:?}, road middle {}", line(z)); } } }
                        if at.len() < 6 { at.push((x as i32, z as i32)); } } }
                    x += 1.0; } z += 1.0; }
                println!("roads and trails place {kind}: {n} spots, tree crown at eye height on {bad} {at:?}");
            }
            println!("drive place {kind} {}: got on {on}, both ends {:.0} s, top {:.0} km/h, crashes {crash}, farthest from the road {out:.1} m, below ground {low}, camera in leaves {green} and too near {near} of {all} pictures, got off {}", ["scooter", "jeep"][car as usize], t, top * 3.6, ev.iter().any(|e| matches!(e, Ev::Leave)));
        }
    }
    // from the start to the school
    let mut g = Outing::new(crate::place::Place::build(0), 5, 9.0, 2);
    println!("start to school: {:.0} m, nearest scooter {:.0} m", g.pos.distance(Outing::door()), g.cars[0].pos.distance(g.pos));
    // birds in flight with three shutter speeds
    for (name, kind, sp_id) in [("eagle", 0, "eagle"), ("bee-eater", 0, "btbe"), ("drongo", 0, "drongo")] {
        let sp = SPECIES.iter().position(|s| s.id == sp_id).unwrap();
        for sh in [2usize, 3, 5, 7] {
            let (mut n, mut good, mut sizes) = (0, 0, 0.0);
            for k in 0..60 {
                g.hour = 9.0; g.view = View::Walk; g.pos = g.place.start.0; g.fill();
                let Some(b) = g.birds.iter().position(|b| b.sp != sp) else { break };
                let Some(p) = g.free_perch(sp, 0.0, 9999.0, g.place.start.0) else { break };
                let q = g.place.perches[p].pos;
                let open = g.place.perches[p].open;
                let a0 = k as f32 * 0.7;
                g.birds[b].sp = sp; g.birds[b].perch = p; g.birds[b].pos = q;
                g.birds[b].state = if sp_id == "eagle" { State::Soar { a: a0 } } else { State::Sally { a: 0.0 } };
                g.pos = if sp_id == "eagle" { let w = crate::land::ways(0).iter().flat_map(|w| w.p.iter()).min_by(|a, b| a.distance(q).total_cmp(&b.distance(q))).unwrap(); *w } else { q + open * 9.0 };
                g.pos.y = g.floor(g.pos.x, g.pos.z);
                g.view = View::Camera; g.lens = 0; g.mm = 300.0;
                let ev_ = g.ev();
                g.dial = Dial { manual: true, sh, ap: 3, iso: 0 };
                g.dial.iso = (0..9).min_by(|a, b| { let f = |i: usize| (ev_ - ((g.stop().powi(2) * SHUTTER[sh]).log2() - (ISO[i] / 100.0).log2())).abs(); f(*a).total_cmp(&f(*b)) }).unwrap();
                let v = (g.aim_point(b) - g.eye()).normalize();
                g.yaw = Outing::yaw_to(v); g.pitch = v.y.asin();
                for s in 0..40 {
                    if matches!(g.birds[b].state, State::Sit) { break; }
                    let v = (g.aim_point(b) - g.eye()).normalize();
                    let turn = vec2(wrap(Outing::yaw_to(v) - g.yaw), v.y.asin() - g.pitch) * 0.6;
                    let ev = g.update(dt, &Input { view: View::Camera, turn, shoot: s == 30, run: true, ..Default::default() });
                    for e in ev { if let Ev::Shot(x) = e { if x.fly && x.sp == sp { n += 1; sizes += x.size; if x.ok[1] && x.ok[3] { good += 1; } } } }
                    if b >= g.birds.len() || g.birds[b].sp != sp { break; }
                }
            }
            println!("flight {name} 1/{}: {n} photos, {good} sharp and well lit, mean size {:.2}", SHUTTER[sh], sizes / n.max(1) as f32);
        }
        let _ = kind;
    }
    // is there always a right setting with the first lens?
    let (mut worst, mut bad) = (0.0f32, 0);
    for h in 52..186 { g.hour = h as f32 * 0.1; for z in ["beach", "bamboo", "south"] { for x in [0usize, 9, 20] { let w = &crate::land::trail(z).p; g.pos = w[x.min(w.len() - 1)]; for sh in [2usize, 5] {
        let b = (0..9).flat_map(|i| (3..9).map(move |a| (a, i))).map(|(a, i)| { g.dial = Dial { manual: true, sh, ap: a, iso: i }; g.over().abs() }).fold(9e9, f32::min);
        worst = worst.max(b); if b > 1.05 { bad += 1; } } } } }
    println!("light: best possible error {worst:.2} steps in the worst case, {bad} moments without a good setting");
}
