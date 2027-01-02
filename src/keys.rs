//! Keys for the pages: the arrow keys choose a button and Enter presses it, so nobody needs the mouse.
use macroquad::prelude::KeyCode;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
/// this press already belongs to the chosen button
static ATE: AtomicBool = AtomicBool::new(false);
pub fn eat(v: bool) { ATE.store(v, Relaxed) }
pub fn is_key_pressed(k: KeyCode) -> bool {
    if ATE.load(Relaxed) && matches!(k, KeyCode::Enter | KeyCode::KpEnter | KeyCode::Space | KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right) { return false; }
    macroquad::prelude::is_key_pressed(k)
}
/// the next button in a direction: near, and rather straight ahead than to the side
pub fn next(all: &[(f32, f32, f32, f32)], from: (f32, f32), d: (f32, f32)) -> Option<(f32, f32)> {
    let side = |q: &(f32, f32, f32, f32)| {
        // distance between the edges, so a wide button below is not "beside"
        let (ax, ay) = ((q.0 - from.0).max(from.0 - q.0 - q.2).max(0.0), (q.1 - from.1).max(from.1 - q.1 - q.3).max(0.0));
        let (cx, cy) = (q.0 + q.2 * 0.5 - from.0, q.1 + q.3 * 0.5 - from.1);
        let go = cx * d.0 + cy * d.1;
        let (along, across) = if d.0 != 0.0 { (ax, ay) } else { (ay, ax) };
        if go < 6.0 || along < 1.0 { None } else { Some(along + across * 3.0 + if d.0 != 0.0 { cy.abs() } else { cx.abs() } * 0.15) }
    };
    all.iter().filter_map(|q| side(q).map(|s| (s, (q.0 + q.2 * 0.5, q.1 + q.3 * 0.5)))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}
