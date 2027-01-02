//! Several people on one computer: everybody has an own file with the progress and own photos.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static WHO: AtomicUsize = AtomicUsize::new(0);
pub const MAX: usize = 6;
/// the first person keeps the old file names, so nobody loses anything
pub fn of(i: usize, n: &str) -> String { if i == 0 { n.to_string() } else { format!("person{}_{n}", i + 1) } }
pub fn file(n: &str) -> String { of(WHO.load(Relaxed), n) }
pub fn who() -> usize { WHO.load(Relaxed) }
/// who used it last time
pub fn recall() { let i = crate::plat::read("person.txt").and_then(|b| String::from_utf8(b).ok()).and_then(|s| s.trim().parse::<usize>().ok()).unwrap_or(1); WHO.store(i.clamp(1, MAX) - 1, Relaxed); }
pub fn take(i: usize) { WHO.store(i, Relaxed); crate::plat::write("person.txt", (i + 1).to_string().as_bytes()); }
/// takes the progress of a person away: the file stays beside it under another name, so a mistake can be repaired
pub fn empty(i: usize) { if let Some(b) = crate::plat::read(&of(i, "save.txt")) { crate::plat::write(&of(i, "save removed.txt"), &b); } crate::plat::write(&of(i, "save.txt"), b""); }
