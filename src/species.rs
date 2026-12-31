//! All birds from one builder. Each species is a list of real proportions and colours by place on the body,
//! taken from its reference photo. One unit = body from neck to vent; scaled to the real length at the end.
use crate::bird::{curve, feather};
use crate::mesh::*;
use macroquad::math::*;
use std::f32::consts::{PI, TAU};

type BodyF = fn(f32, f32, f32) -> C3; // t 0 neck..1 vent, f 1 belly..-1 back, h random
type HeadF = fn(Vec3) -> C3; // x front, y up, z = side (always positive)
type WingF = fn(f32, f32, u8) -> (C3, C3); // u shoulder..tip, v 1 = belly side; kind 0 small, 1 long, 2 dark tips
type TailF = fn(f32, f32, bool) -> C3; // t along, f across -1..1, seen from below
type FlyF = fn(u8, f32, bool) -> C3; // kind 0 small 1 inner 2 outer, along the wing, from below

#[derive(Clone, Copy)]
pub struct Bill { pub len: f32, pub depth: f32, pub width: f32, pub curve: f32, pub hook: f32, pub up: C3, pub low: C3, pub tip: C3 }
#[derive(Clone, Copy)]
pub struct Tail { pub len: f32, pub w: f32, pub n: i32, pub grad: f32, pub spread: f32, pub ang: f32, pub shape: fn(f32) -> f32, pub col: TailF }
#[derive(Clone, Copy)]
pub struct Eye { pub size: f32, pub iris: C3, pub ring: C3, pub ring_r: f32 }
#[derive(Clone, Copy, PartialEq)]
pub enum Extra { None, Rackets, Streamers, /// two very long feathers: length, width, colour, colour of the tip
    Long(f32, f32, C3, C3), /// bare wires with small flags: colour
    Flags(C3), Crown, Casque, Wattles }
#[derive(Clone, Copy)]
pub struct Spec {
    pub cm: f32, pub ang: f32, pub fat: f32, pub leg: f32, pub leg_c: C3, pub head: f32, pub neck: f32,
    pub bill: Bill, pub eye: Eye, pub tail: Tail, pub wing_ext: f32, pub span: f32,
    pub body: BodyF, pub hcol: HeadF, pub wing: WingF, pub fly: FlyF,
    /// feathers of the crest: how many, length, tilt back (0 up .. 1 back), colour
    pub crest: (i32, f32, f32, C3),
    pub extra: Extra,
    /// thickness of the neck and of the legs, where the eye sits, colours of the neck (0 at the head .. 1 at the body)
    pub nw: f32, pub lw: f32, pub eye_at: Vec3, pub ncol: Option<fn(f32, f32, f32) -> C3>,
    /// colours along the bill (0 .. 1, upper half) and the depth of a bag under it
    pub pat: Option<fn(f32, bool) -> C3>, pub pouch: f32,
}

pub const BIRDS: [&str; 19] = ["wtk", "bulbul", "magpie", "drongo", "crimson", "ornate", "malkoha", "treepie", "laugh", "shrike",
    "gwag", "brt", "ruby", "pond", "sandp", "eagle", "btbe", "rtrogon", "hbf"];

pub fn even(_: f32) -> f32 { 1.0 }
pub const BLK: C3 = [0.09, 0.09, 0.11];
const INK: C3 = [0.07, 0.10, 0.19];
pub const WHT: C3 = [1.0, 0.985, 0.95];
pub fn ed(c: C3, k: f32) -> (C3, C3) { (c, mulc(c, k)) }
pub fn near(q: Vec3, x: f32, y: f32, z: f32, r: f32) -> bool { (q - vec3(x, y, z)).length() < r }

pub fn spec(id: &str) -> Spec {
    let dark_eye = Eye { size: 0.20, iris: [0.10, 0.06, 0.05], ring: [0.20, 0.14, 0.10], ring_r: 1.18 };
    let base = Spec {
        cm: 20.0, ang: 42.0, fat: 0.30, leg: 0.34, leg_c: [0.22, 0.20, 0.22], head: 0.235, neck: 0.0,
        bill: Bill { len: 0.20, depth: 0.085, width: 0.075, curve: 0.02, hook: 0.0, up: BLK, low: BLK, tip: BLK },
        eye: dark_eye,
        tail: Tail { len: 0.75, w: 0.11, n: 7, grad: 0.10, spread: 0.10, ang: 0.0, shape: even, col: |_, _, _| BLK },
        wing_ext: 0.12, span: 1.35,
        body: |_, _, _| BLK, hcol: |_| BLK, wing: |_, _, _| (BLK, BLK), fly: |_, _, _| BLK,
        crest: (0, 0.0, 0.0, BLK), extra: Extra::None, nw: 1.0, lw: 1.0, eye_at: vec3(0.46, 0.20, 0.80), ncol: None, pat: None, pouch: 0.0,
    };
    if let Some(s) = crate::world_birds::spec(id, &base) { return s; }
    match id {
        "bulbul" => Spec {
            cm: 19.0, ang: 46.0,
            body: |t, f, h| {
                if t > 0.84 && f > -0.2 { [0.88, 0.20, 0.13] }
                else if t < 0.20 && f < 0.72 && f > -0.3 { [0.13, 0.11, 0.11] }
                else if f > 0.10 + 0.1 * (h - 0.5) { mixc([0.97, 0.94, 0.88], [0.82, 0.74, 0.64], (1.0 - f) * 0.9) }
                else { [0.44, 0.34, 0.26] }
            },
            hcol: |q| {
                if near(q, 0.16, 0.02, 0.95, 0.26) { [0.90, 0.12, 0.10] }
                else if q.y < -0.10 && q.x > -0.35 && !(q.y > -0.42 && q.y < -0.30 && q.x < 0.5) { if q.x > 0.80 { BLK } else { WHT } }
                else { [0.10, 0.09, 0.10] }
            },
            wing: |_, _, k| if k == 2 { ed([0.27, 0.21, 0.17], 1.2) } else { ed([0.42, 0.32, 0.24], 1.22) },
            fly: |k, _, _| if k == 0 { [0.44, 0.34, 0.26] } else { [0.32, 0.25, 0.20] },
            tail: Tail { len: 0.90, col: |t, f, _| if t > 0.88 && f.abs() > 0.5 { WHT } else { [0.24, 0.19, 0.16] }, ..base.tail },
            crest: (22, 0.40, 0.22, [0.10, 0.09, 0.10]),
            ..base
        },
        "magpie" => Spec {
            cm: 20.0, ang: 30.0, leg: 0.50, leg_c: [0.30, 0.30, 0.34],
            body: |t, f, _| if t > 0.44 && f > -0.25 { WHT } else { INK },
            hcol: |_| INK,
            wing: |u, v, k| if k != 2 && (v + 0.25 + u * 0.1).abs() < 0.34 && u < 0.50 { ed(WHT, 0.97) } else { ed([0.10, 0.10, 0.13], 1.5) },
            fly: |k, s, _| if k == 0 || (k == 1 && s < 0.25) { WHT } else { BLK },
            tail: Tail { len: 0.95, ang: 48.0, n: 7, col: |_, f, _| if f.abs() > 0.55 { WHT } else { [0.09, 0.10, 0.16] }, ..base.tail },
            ..base
        },
        "drongo" => Spec {
            cm: 34.0, ang: 58.0, fat: 0.28, leg: 0.24,
            body: |_, f, h| mixc([0.10, 0.11, 0.17], [0.15, 0.17, 0.33], 0.35 * h + if f > 0.3 { 0.15 } else { 0.0 }),
            hcol: |q| if q.y > 0.1 { [0.12, 0.13, 0.25] } else { [0.09, 0.09, 0.14] },
            wing: |_, _, k| if k == 2 { ed([0.09, 0.09, 0.12], 1.4) } else { ed([0.10, 0.11, 0.20], 1.7) },
            fly: |_, _, _| [0.11, 0.12, 0.18],
            eye: Eye { iris: [0.42, 0.10, 0.08], ..dark_eye },
            bill: Bill { len: 0.23, depth: 0.12, width: 0.10, curve: 0.035, hook: 0.02, ..base.bill },
            tail: Tail { len: 0.95, w: 0.12, n: 7, grad: -0.22, spread: 0.13, col: |_, _, _| [0.10, 0.11, 0.17], ..base.tail },
            crest: (7, 0.20, -0.25, [0.10, 0.11, 0.17]), extra: Extra::Rackets,
            ..base
        },
        "crimson" => Spec {
            cm: 11.5, ang: 40.0, fat: 0.29, leg: 0.26,
            body: |t, f, h| if t < 0.46 + 0.04 * h || (f < -0.45 && t < 0.62) { [0.80, 0.07, 0.09] } else if f < -0.3 { if t > 0.8 { [0.92, 0.80, 0.25] } else { [0.36, 0.36, 0.24] } } else { [0.66, 0.66, 0.56] },
            hcol: |q| if q.y > 0.55 { [0.24, 0.10, 0.22] } else if q.x > 0.05 && q.y < -0.34 && q.y > -0.60 { [0.30, 0.12, 0.42] } else { [0.86, 0.08, 0.09] },
            wing: |u, _, k| if k == 0 && u < 0.10 { ed([0.72, 0.09, 0.09], 1.1) } else { ed([0.30, 0.28, 0.20], 1.35) },
            fly: |k, _, _| if k == 0 { [0.50, 0.16, 0.12] } else { [0.34, 0.31, 0.24] },
            bill: Bill { len: 0.50, depth: 0.050, width: 0.045, curve: 0.13, ..base.bill },
            tail: Tail { len: 0.72, w: 0.10, grad: 0.25, col: |_, f, _| if f.abs() < 0.4 { [0.14, 0.28, 0.24] } else { [0.13, 0.12, 0.15] }, ..base.tail },
            ..base
        },
        "ornate" => Spec {
            cm: 11.0, ang: 38.0, fat: 0.29, leg: 0.26,
            body: |t, f, _| if t < 0.24 && f > 0.15 { [0.12, 0.14, 0.38] } else if t < 0.31 && f > 0.2 { [0.62, 0.30, 0.14] } else if f > -0.2 { [0.96, 0.80, 0.16] } else { [0.50, 0.52, 0.24] },
            hcol: |q| if q.y < -0.02 && q.x > -0.25 { [0.12, 0.13, 0.36] } else if q.x > 0.72 { [0.16, 0.16, 0.34] } else { [0.50, 0.51, 0.25] },
            wing: |_, _, k| if k == 2 { ed([0.28, 0.25, 0.18], 1.3) } else { ed([0.42, 0.39, 0.22], 1.25) },
            fly: |_, _, _| [0.38, 0.34, 0.22],
            bill: Bill { len: 0.48, depth: 0.050, width: 0.045, curve: 0.14, ..base.bill },
            tail: Tail { len: 0.55, w: 0.10, col: |t, f, _| if t > 0.80 && f.abs() > 0.4 { WHT } else { [0.10, 0.11, 0.16] }, ..base.tail },
            ..base
        },
        "malkoha" => Spec {
            cm: 55.0, ang: 34.0, fat: 0.25, leg: 0.26, leg_c: [0.36, 0.42, 0.40], head: 0.20,
            body: |t, f, h| if f > -0.1 { mixc([0.60, 0.64, 0.58], [0.40, 0.45, 0.42], t * 0.8 + 0.2 * h) } else { [0.42, 0.50, 0.46] },
            hcol: |q| if q.x > 0.6 && q.y < 0.1 { [0.70, 0.72, 0.64] } else { [0.52, 0.57, 0.53] },
            wing: |_, _, k| if k == 0 { ed([0.24, 0.42, 0.38], 1.2) } else { ed([0.13, 0.32, 0.29], 1.4) },
            fly: |_, _, u| if u { [0.30, 0.36, 0.34] } else { [0.15, 0.34, 0.31] },
            eye: Eye { size: 0.17, iris: [0.30, 0.10, 0.06], ring: [0.90, 0.12, 0.12], ring_r: 2.25 },
            bill: Bill { len: 0.24, depth: 0.15, width: 0.09, curve: 0.07, hook: 0.01, up: [0.70, 0.84, 0.55], low: [0.62, 0.78, 0.50], tip: [0.80, 0.90, 0.68] },
            tail: Tail { len: 2.0, w: 0.13, n: 9, grad: 0.60, spread: 0.07, ang: -6.0, shape: even, col: |t, _, _| if t > 0.90 { WHT } else { [0.14, 0.31, 0.28] } },
            ..base
        },
        "treepie" => Spec {
            cm: 33.0, ang: 46.0, fat: 0.27, leg: 0.30,
            body: |_, _, h| mixc([0.10, 0.12, 0.11], [0.17, 0.22, 0.19], h * 0.7),
            hcol: |q| if q.x > 0.55 { [0.06, 0.06, 0.07] } else { [0.12, 0.14, 0.13] },
            wing: |_, _, k| if k == 2 { ed([0.09, 0.10, 0.10], 1.3) } else { ed([0.13, 0.17, 0.15], 1.6) },
            fly: |_, _, _| [0.12, 0.14, 0.13],
            eye: Eye { size: 0.19, iris: [0.22, 0.52, 0.95], ring: [0.05, 0.05, 0.06], ring_r: 1.3 },
            bill: Bill { len: 0.23, depth: 0.16, width: 0.10, curve: 0.07, hook: 0.01, ..base.bill },
            tail: Tail { len: 1.15, w: 0.13, n: 7, grad: 0.42, spread: 0.05, ang: 0.0, shape: |t| 0.75 + 1.0 * smooth((t - 0.60) / 0.35), col: |_, _, _| [0.11, 0.14, 0.13] },
            ..base
        },
        "laugh" => Spec {
            cm: 29.0, ang: 34.0, fat: 0.31, leg: 0.46, leg_c: [0.52, 0.55, 0.60],
            body: |t, f, h| {
                let edge = 0.40 + 0.08 * (h - 0.5);
                if t < edge && f > -0.35 || t < 0.10 { WHT }
                else if t < 0.36 { [0.66, 0.34, 0.17] }
                else if f > 0.55 { [0.72, 0.60, 0.50] } else { [0.52, 0.31, 0.20] }
            },
            hcol: |q| if q.y.abs() < 0.24 + 0.05 * q.x && q.x > -0.45 || q.x > 0.86 { BLK } else if q.x < -0.55 { [0.80, 0.81, 0.83] } else { WHT },
            wing: |u, _, k| if k == 2 { ed([0.32, 0.23, 0.18], 1.2) } else if u < 0.12 { ed([0.64, 0.33, 0.17], 1.1) } else { ed([0.50, 0.33, 0.22], 1.2) },
            fly: |_, _, _| [0.45, 0.29, 0.19],
            bill: Bill { len: 0.25, depth: 0.10, width: 0.08, ..base.bill },
            tail: Tail { len: 0.85, w: 0.13, col: |t, _, _| mixc([0.46, 0.42, 0.40], [0.30, 0.28, 0.29], t), ..base.tail },
            crest: (40, 0.25, 0.62, WHT),
            ..base
        },
        "shrike" => Spec {
            cm: 19.0, ang: 60.0, fat: 0.29, leg: 0.26, head: 0.25, leg_c: [0.40, 0.42, 0.46],
            body: |t, f, h| if f > -0.25 { if t < 0.12 { WHT } else { mixc([0.97, 0.88, 0.70], [0.93, 0.72, 0.46], (1.0 - f) * 0.8 + 0.2 * h) } } else { [0.55, 0.43, 0.33] },
            hcol: |q| if q.y.abs() < 0.24 && q.x > -0.55 { BLK } else if q.y >= 0.24 && q.y < 0.46 && q.x > -0.2 { WHT } else if q.y > 0.0 { [0.72, 0.62, 0.50] } else { WHT },
            wing: |_, _, k| if k == 0 { ed([0.52, 0.41, 0.31], 1.15) } else { ed([0.30, 0.23, 0.19], 1.8) },
            fly: |k, _, u| if u { [0.70, 0.60, 0.48] } else if k == 0 { [0.54, 0.42, 0.32] } else { [0.32, 0.25, 0.21] },
            bill: Bill { len: 0.17, depth: 0.12, width: 0.10, curve: 0.02, hook: 0.035, up: [0.20, 0.20, 0.24], low: [0.36, 0.36, 0.42], tip: BLK },
            tail: Tail { len: 0.85, w: 0.10, grad: 0.25, col: |_, _, _| [0.52, 0.32, 0.21], ..base.tail },
            ..base
        },
        "gwag" => Spec {
            cm: 18.0, ang: 12.0, fat: 0.25, leg: 0.42, leg_c: [0.72, 0.55, 0.48], head: 0.20,
            body: |t, f, _| if f > -0.15 { if t < 0.16 { WHT } else if t < 0.45 { mixc(WHT, [0.99, 0.93, 0.45], t * 1.4) } else { [0.99, 0.84, 0.10] } } else if t > 0.88 { [0.85, 0.82, 0.25] } else { [0.47, 0.50, 0.55] },
            hcol: |q| if q.y > 0.28 && q.y < 0.46 && q.x > -0.4 { WHT } else if q.y < -0.30 { WHT } else { [0.45, 0.48, 0.53] },
            wing: |u, _, k| if k == 0 && u < 0.2 { ed([0.44, 0.47, 0.52], 1.1) } else { (BLK, [0.55, 0.55, 0.55]) },
            fly: |k, s, _| if k == 0 { [0.40, 0.42, 0.47] } else if k == 1 && s < 0.5 { [0.80, 0.80, 0.80] } else { BLK },
            bill: Bill { len: 0.20, depth: 0.050, width: 0.045, ..base.bill },
            tail: Tail { len: 1.30, w: 0.085, n: 7, spread: 0.05, ang: -4.0, col: |_, f, _| if f.abs() > 0.75 { WHT } else { BLK }, ..base.tail },
            ..base
        },
        "brt" => Spec {
            cm: 21.0, ang: 44.0, fat: 0.28, leg: 0.36,
            body: |t, f, h| if t > 0.42 && f > 0.0 { mixc([0.55, 0.22, 0.13], [0.40, 0.20, 0.18], h) } else { mixc([0.21, 0.32, 0.55], [0.29, 0.42, 0.66], h) },
            hcol: |_| [0.24, 0.36, 0.60],
            wing: |_, _, k| if k == 0 { ([0.21, 0.32, 0.55], [0.58, 0.68, 0.84]) } else { ([0.13, 0.17, 0.29], [0.36, 0.44, 0.62]) },
            fly: |k, _, _| if k == 0 { [0.21, 0.32, 0.55] } else { [0.15, 0.20, 0.33] },
            bill: Bill { len: 0.27, depth: 0.065, width: 0.06, ..base.bill },
            tail: Tail { len: 0.68, w: 0.11, col: |_, _, _| [0.15, 0.21, 0.36], ..base.tail },
            ..base
        },
        "ruby" => Spec {
            cm: 15.0, ang: 30.0, fat: 0.29, leg: 0.44, leg_c: [0.62, 0.50, 0.42], head: 0.24,
            body: |t, f, _| if t < 0.07 && f > 0.45 { [0.93, 0.13, 0.09] } else if f > 0.15 { if t < 0.42 { [0.62, 0.56, 0.48] } else { [0.90, 0.82, 0.70] } } else { [0.52, 0.41, 0.28] },
            hcol: |q| if q.y < -0.44 && q.x > -0.30 { [0.93, 0.13, 0.09] } else if q.y < -0.20 && q.y >= -0.44 && q.x > 0.10 { WHT } else if q.y > 0.26 && q.y < 0.46 && q.x > -0.1 { WHT } else if (q.y - 0.06).abs() < 0.17 && q.x > 0.60 { BLK } else { [0.52, 0.41, 0.28] },
            wing: |_, _, k| if k == 0 { ed([0.52, 0.41, 0.28], 1.12) } else { ed([0.48, 0.35, 0.22], 1.25) },
            fly: |_, _, _| [0.48, 0.36, 0.24],
            bill: Bill { len: 0.18, depth: 0.060, width: 0.055, ..base.bill },
            tail: Tail { len: 0.60, w: 0.11, ang: 8.0, col: |_, _, _| [0.46, 0.34, 0.22], ..base.tail },
            ..base
        },
        "pond" => Spec {
            cm: 46.0, ang: 36.0, fat: 0.27, leg: 0.52, leg_c: [0.82, 0.76, 0.28], head: 0.155, neck: 0.42,
            body: |t, f, h| if f > 0.15 { if h > 0.66 && t < 0.62 { [0.48, 0.35, 0.23] } else { [0.96, 0.92, 0.82] } } else { [0.42, 0.30, 0.22] },
            hcol: |q| if q.y > 0.05 { if hash3(q) > 0.5 { [0.34, 0.25, 0.17] } else { [0.66, 0.54, 0.36] } } else if hash3(q) > 0.6 { [0.48, 0.36, 0.24] } else { [0.93, 0.87, 0.74] },
            wing: |_, v, k| if k == 2 || v > 0.6 { ed(WHT, 0.96) } else { ed([0.47, 0.35, 0.25], 1.15) },
            fly: |_, _, _| WHT,
            eye: Eye { size: 0.20, iris: [0.98, 0.82, 0.22], ring: [0.80, 0.78, 0.35], ring_r: 1.25 },
            bill: Bill { len: 0.46, depth: 0.080, width: 0.055, curve: 0.0, hook: 0.0, up: [0.55, 0.50, 0.24], low: [0.88, 0.78, 0.34], tip: BLK },
            tail: Tail { len: 0.26, w: 0.12, col: |_, _, _| WHT, ..base.tail },
            wing_ext: 0.10, span: 1.75,
            ..base
        },
        "sandp" => Spec {
            cm: 20.0, ang: 6.0, fat: 0.27, leg: 0.42, leg_c: [0.55, 0.55, 0.38], head: 0.19,
            body: |t, f, h| if f > 0.05 { if t < 0.24 { if h > 0.5 { [0.62, 0.52, 0.40] } else { [0.88, 0.82, 0.72] } } else { WHT } } else if t < 0.20 && f > -0.1 { WHT } else { mixc([0.45, 0.34, 0.23], [0.54, 0.42, 0.29], h) },
            hcol: |q| if q.y > 0.24 && q.y < 0.42 && q.x > 0.0 { [0.95, 0.90, 0.80] } else if q.y < -0.42 { WHT } else { [0.50, 0.40, 0.29] },
            wing: |_, _, k| if k == 2 { ed([0.33, 0.25, 0.18], 1.2) } else { ([0.47, 0.36, 0.24], [0.66, 0.54, 0.38]) },
            fly: |k, s, _| if k == 1 { WHT } else if k == 2 && s < 0.7 { [0.75, 0.70, 0.62] } else { [0.40, 0.31, 0.22] },
            eye: Eye { ring: WHT, ring_r: 1.35, ..dark_eye },
            bill: Bill { len: 0.34, depth: 0.055, width: 0.045, up: [0.36, 0.32, 0.26], low: [0.55, 0.48, 0.38], ..base.bill },
            tail: Tail { len: 0.42, w: 0.10, ang: 6.0, col: |t, f, _| if f.abs() > 0.7 || t > 0.9 { WHT } else { [0.45, 0.34, 0.23] }, ..base.tail },
            wing_ext: 0.16,
            ..base
        },
        "eagle" => Spec {
            cm: 75.0, ang: 60.0, fat: 0.29, leg: 0.24, leg_c: [0.86, 0.82, 0.62], head: 0.19,
            body: |_, f, _| if f > -0.55 { WHT } else { [0.50, 0.53, 0.57] },
            hcol: |_| WHT,
            wing: |_, _, k| if k == 2 { ed([0.22, 0.23, 0.26], 1.2) } else { ed([0.49, 0.52, 0.57], 1.18) },
            fly: |k, _, u| if u { if k == 0 { WHT } else { [0.17, 0.17, 0.20] } } else if k == 2 { [0.27, 0.28, 0.31] } else { [0.50, 0.53, 0.58] },
            bill: Bill { len: 0.16, depth: 0.16, width: 0.10, curve: 0.03, hook: 0.045, up: [0.45, 0.48, 0.54], low: [0.42, 0.45, 0.50], tip: BLK },
            tail: Tail { len: 0.55, w: 0.17, n: 9, grad: 0.38, spread: 0.42, col: |t, _, _| if t < 0.40 { [0.25, 0.25, 0.28] } else { WHT }, ..base.tail },
            wing_ext: 0.30, span: 2.35,
            ..base
        },
        "btbe" => Spec {
            cm: 29.0, ang: 68.0, fat: 0.25, leg: 0.17, head: 0.235,
            body: |t, f, _| if t < 0.05 && f > 0.4 { [0.97, 0.84, 0.32] } else if t < 0.24 && f > 0.1 { [0.76, 0.38, 0.14] } else if t > 0.78 { [0.25, 0.62, 0.78] } else if f > 0.0 { mixc([0.62, 0.72, 0.28], [0.45, 0.74, 0.58], t) } else { [0.38, 0.58, 0.22] },
            hcol: |q| if q.y.abs() < 0.20 && q.x > -0.55 { BLK } else if q.y >= 0.20 && q.y < 0.36 && q.x > 0.1 { [0.62, 0.84, 0.86] } else if q.y < -0.20 && q.y > -0.36 { [0.60, 0.84, 0.86] } else if q.y <= -0.36 { if q.x > 0.3 { [0.98, 0.86, 0.34] } else { [0.78, 0.40, 0.15] } } else { [0.48, 0.56, 0.20] },
            wing: |_, _, k| if k == 2 { ed([0.30, 0.42, 0.22], 1.25) } else { ed([0.36, 0.60, 0.26], 1.22) },
            fly: |k, _, u| if u { [0.82, 0.58, 0.34] } else if k == 0 { [0.38, 0.60, 0.25] } else { [0.42, 0.56, 0.24] },
            eye: Eye { iris: [0.62, 0.10, 0.08], ..dark_eye },
            bill: Bill { len: 0.42, depth: 0.075, width: 0.06, curve: 0.10, ..base.bill },
            tail: Tail { len: 0.80, w: 0.085, spread: 0.05, col: |_, _, _| [0.13, 0.48, 0.80], ..base.tail },
            wing_ext: 0.22, extra: Extra::Streamers,
            ..base
        },
        "rtrogon" => Spec {
            cm: 34.0, ang: 74.0, fat: 0.28, leg: 0.17, leg_c: [0.75, 0.50, 0.45], head: 0.245,
            body: |t, f, h| if f > -0.35 { if t < 0.32 { [0.64, 0.09, 0.09] } else if t < 0.40 + 0.02 * h { WHT } else { [0.92, 0.17, 0.17] } } else if t < 0.10 { [0.60, 0.10, 0.09] } else { [0.68, 0.40, 0.17] },
            hcol: |_| [0.66, 0.10, 0.10],
            wing: |u, v, k| if k == 2 { (BLK, [0.72, 0.72, 0.72]) } else if v < -0.35 { ed([0.66, 0.39, 0.17], 1.1) } else if u < 0.45 { ([0.24, 0.24, 0.25], [0.62, 0.62, 0.62]) } else { (BLK, [0.40, 0.40, 0.42]) },
            fly: |k, _, _| if k == 0 { [0.42, 0.41, 0.41] } else { [0.16, 0.16, 0.18] },
            eye: Eye { size: 0.19, iris: [0.42, 0.10, 0.08], ring: [0.42, 0.42, 0.86], ring_r: 1.6 },
            bill: Bill { len: 0.17, depth: 0.12, width: 0.12, curve: 0.03, hook: 0.01, up: [0.36, 0.36, 0.78], low: [0.32, 0.32, 0.70], tip: BLK },
            tail: Tail { len: 1.15, w: 0.14, n: 7, grad: 0.45, spread: 0.03, shape: |t| if t > 0.93 { 1.25 } else { 1.0 }, col: |t, f, u| if u { if t > 0.90 || f.abs() < 0.12 { BLK } else { WHT } } else if t > 0.92 { BLK } else if f.abs() < 0.5 { [0.66, 0.38, 0.16] } else { [0.15, 0.13, 0.13] }, ..base.tail },
            ..base
        },
        "hbf" => Spec {
            cm: 14.0, ang: 44.0, fat: 0.29, leg: 0.36, leg_c: [0.45, 0.42, 0.50],
            body: |t, f, h| if t > 0.50 && f > 0.15 { mixc([0.78, 0.80, 0.85], [0.62, 0.65, 0.74], h) } else if f > 0.2 { [0.13, 0.21, 0.50] } else { [0.11, 0.18, 0.46] },
            hcol: |q| if q.x > 0.55 && q.y < 0.15 { [0.06, 0.08, 0.18] } else if q.y > 0.35 && q.x > 0.1 { [0.22, 0.40, 0.84] } else { [0.12, 0.19, 0.48] },
            wing: |_, _, k| if k == 0 { ed([0.12, 0.20, 0.48], 1.15) } else { ed([0.12, 0.15, 0.30], 1.5) },
            fly: |k, _, _| if k == 0 { [0.12, 0.20, 0.48] } else { [0.14, 0.17, 0.32] },
            bill: Bill { len: 0.17, depth: 0.060, width: 0.065, ..base.bill },
            tail: Tail { len: 0.65, w: 0.10, col: |_, _, _| [0.12, 0.18, 0.42], ..base.tail },
            ..base
        },
        // White-throated Kingfisher
        _ => Spec {
            cm: 27.0, ang: 66.0, fat: 0.315, leg: 0.19, leg_c: [0.86, 0.25, 0.17], head: 0.28,
            body: |t, f, h| if t < 0.60 && f > 0.62 + 0.10 * (h - 0.5) + (t - 0.35).max(0.0) * 0.9 { WHT } else if f < -0.35 && t > 0.25 { [0.09, 0.64, 0.84] } else { [0.42, 0.18, 0.11] },
            hcol: |q| if q.y < -0.36 + 0.10 * q.z && q.x > -0.30 { WHT } else { [0.42, 0.19, 0.11] },
            wing: |u, _, k| if k == 2 { ed([0.12, 0.11, 0.14], 1.7) } else if u < 0.19 { ed([0.47, 0.21, 0.12], 1.12) } else if u < 0.30 { ed([0.12, 0.11, 0.14], 1.7) } else { ([0.09, 0.62, 0.84], [0.28, 0.76, 0.92]) },
            fly: |k, s, _| if k == 0 { [0.45, 0.20, 0.12] } else if k == 1 { [0.09, 0.62, 0.84] } else if s < 0.8 { [0.92, 0.95, 0.98] } else { BLK },
            bill: Bill { len: 0.56, depth: 0.17, width: 0.12, curve: 0.02, hook: 0.0, up: [0.86, 0.25, 0.17], low: [0.79, 0.23, 0.16], tip: [0.55, 0.18, 0.14] },
            tail: Tail { len: 0.62, w: 0.10, col: |_, f, u| if u { [0.16, 0.18, 0.24] } else if f.abs() < 0.5 { [0.09, 0.62, 0.84] } else { [0.10, 0.45, 0.80] }, ..base.tail },
            wing_ext: 0.10,
            ..base
        },
    }
}

/// long feather made of short pieces, so it can carry a pattern along its length
fn strip(m: &mut Mesh, root: Vec3, dir: Vec3, nrm: Vec3, len: f32, w: f32, segs: usize, shape: &dyn Fn(f32) -> f32, bend: f32, col: &dyn Fn(f32) -> C3) {
    let s = dir.cross(nrm).normalize_or_zero() * w * 0.5;
    let pt = |t: f32| root + dir * len * t - nrm * bend * t * t * len;
    let wd = |t: f32| shape(t) * if t > 0.93 { 0.45 } else { 1.0 } * if t < 0.02 { 0.6 } else { 1.0 };
    for i in 0..segs {
        let (t0, t1) = (i as f32 / segs as f32, (i + 1) as f32 / segs as f32);
        let (a, b) = (pt(t0), pt(t1));
        let (r0, r1) = (nrm * w * 0.10, nrm * w * 0.10);
        let c = col((t0 + t1) * 0.5);
        m.tri(a + r0, b + r1, b - s * wd(t1), c);
        m.tri(a + r0, b - s * wd(t1), a - s * wd(t0), c);
        let c = mulc(c, 0.93);
        m.tri(a + r0, a + s * wd(t0), b + s * wd(t1), c);
        m.tri(a + r0, b + s * wd(t1), b + r1, c);
    }
}

pub fn plumage(m: &mut Mesh, at: &dyn Fn(f32, f32) -> Vec3, rows: usize, len: f32, w: f32, col: &dyn Fn(f32, f32, Vec3, f32) -> C3, skip: &dyn Fn(Vec3) -> bool) {
    for k in 0..rows {
        let t = (k as f32 + 0.3) / rows as f32;
        let around: f32 = (0..16).map(|i| (at(t, TAU * i as f32 / 16.0) - at(t, TAU * (i + 1) as f32 / 16.0)).length()).sum();
        let mid = (at(t, 0.0) + at(t, PI * 0.5) + at(t, PI) + at(t, PI * 1.5)) * 0.25;
        let n = ((around / (w * 0.80)) as i32).clamp(5, 44);
        for i in 0..n {
            let h = hash2(k as i32 * 31 + 7, i);
            let a = TAU * (i as f32 + 0.5 * (k % 2) as f32 + (h - 0.5) * 0.25) / n as f32;
            let p = at(t, a);
            if skip(p) {
                continue;
            }
            let dir = (at((t + 0.03).min(1.0), a) - at((t - 0.03).max(0.0), a)).normalize_or_zero();
            let mut nrm = dir.cross(at(t, a + 0.1) - at(t, a - 0.1)).normalize_or_zero();
            if nrm.dot(p - mid) < 0.0 {
                nrm = -nrm;
            }
            let c = mulc(col(t, a, p + dir * len * 0.5, h), 0.94 + 0.12 * h);
            feather(m, p, dir, nrm, len * (0.9 + 0.2 * h), w, len * 0.10, c, mulc(c, 1.08));
        }
    }
}

/// skin under the feathers (also the simple far model)
pub fn skin(m: &mut Mesh, at: &dyn Fn(f32, f32) -> Vec3, rows: usize, sides: usize, k: f32, col: &dyn Fn(f32, f32, Vec3, f32) -> C3) {
    let c0 = |t: f32| (0..8).fold(Vec3::ZERO, |s, i| s + at(t, i as f32 * PI / 4.0)) / 8.0;
    let pt = |i: usize, j: usize| {
        let t = i as f32 / rows as f32;
        let c = c0(t);
        c + (at(t, j as f32 / sides as f32 * TAU) - c) * k
    };
    let mut face = |m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, mid: Vec3, t: f32, an: f32| {
        let q = (a + b + c) / 3.0;
        let cc = col(t, an, q, 0.5);
        if (b - a).cross(c - a).dot(q - mid) >= 0.0 { m.tri(a, b, c, cc) } else { m.tri(a, c, b, cc) }
    };
    for i in 0..rows {
        let t = (i as f32 + 0.5) / rows as f32;
        let mid = c0(t);
        for j in 0..sides {
            let an = (j as f32 + 0.5) / sides as f32 * TAU;
            let (a, b, c, d) = (pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j));
            face(m, a, b, c, mid, t, an);
            face(m, a, c, d, mid, t, an);
        }
    }
    let (e0, e1) = (c0(0.0), c0(1.0));
    for j in 0..sides {
        let an = (j as f32 + 0.5) / sides as f32 * TAU;
        face(m, e0, pt(0, j), pt(0, j + 1), c0(0.2), 0.0, an);
        face(m, e1, pt(rows, j), pt(rows, j + 1), c0(0.8), 1.0, an);
    }
}

/// feathers take less light than leaves: darker, whites stay white
pub fn tone(m: &mut Mesh, k: f32) {
    for v in &mut m.v {
        if v.c[3] < 200 { continue; }
        let c = [v.c[0] as f32, v.c[1] as f32, v.c[2] as f32];
        let lo = c[0].min(c[1]).min(c[2]) / 255.0;
        let kk = k + (0.93 - k) * smooth((lo - 0.55) / 0.3);
        let g = (c[0] + c[1] + c[2]) / 3.0;
        for i in 0..3 { v.c[i] = ((g + (c[i] - g) * 0.94) * kk).clamp(0.0, 255.0) as u8; }
    }
}

/// all parts of one species, in metres; feet at the origin, looking along +x
pub struct Parts {
    pub body: Mesh,
    pub head: Mesh,
    pub pivot: Vec3,
    pub fly: Mesh,
    pub fly_head: Mesh,
    pub fly_pivot: Vec3,
    /// right wing (+z side), shoulder at the origin
    pub wing: Mesh,
    pub shoulder: Vec3,
    /// middle of the body, for aiming
    pub mid: Vec3,
    pub len: f32,
}

fn head(s: &Spec, hi: bool) -> Mesh {
    let mut h = Mesh::new();
    h.vary = 0.03;
    let r = vec3(1.08, 0.92, 0.92) * s.head;
    let hc = |p: Vec3| {
        let q = p / r;
        (s.hcol)(vec3(q.x, q.y, q.z.abs()))
    };
    let at = |t: f32, a: f32| {
        let th = 0.32 + t * 2.7;
        vec3(th.cos() * r.x, th.sin() * a.cos() * r.y, th.sin() * a.sin() * r.z)
    };
    h.blob(Vec3::ZERO, r * 0.985, if hi { 2 } else { 1 }, 0.0, 1, &|p, _| mulc(hc(p * r), 0.95));
    let eye = |sd: f32| vec3(s.eye_at.x, s.eye_at.y, s.eye_at.z * sd).normalize() * r * 0.95;
    let er = s.eye.size * s.head;
    if hi {
        let skip = er * s.eye.ring_r.min(1.7) * 1.02;
        plumage(&mut h, &at, 15, s.head * 0.25, s.head * 0.155, &|_, _, p, _| hc(p), &|p| (p - eye(1.0)).length() < skip || (p - eye(-1.0)).length() < skip);
    }
    // crest
    let (n, cl, back, cc) = s.crest;
    for i in 0..n {
        let f = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
        let hsh = hash2(i, 91) - 0.5;
        let along = 0.75 - 1.2 * f;
        let root = vec3(along * 0.62, 0.72 - 0.10 * (along - 0.1).abs(), hsh * 0.40).normalize() * r * 0.96;
        let top = vec3(-back * 1.1 * cl - 0.02, r.y + cl * (1.0 - 0.45 * back), hsh * 0.04);
        let dir = if back < 0.0 { vec3(-back - 0.35 * f + 0.05, 1.0, hsh * 0.30).normalize() } else { (top - root).normalize() };
        let l = if back < 0.0 { cl * (1.0 - 0.4 * f) } else { (top - root).length() * (0.72 + 0.28 * hash2(i, 17)) };
        for sd in [-1.0f32, 1.0] {
            let nn = dir.cross(vec3(0.2 * sd, 0.0, 1.0)).normalize().cross(dir) * sd;
            strip(&mut h, root, dir, nn.normalize_or_zero(), l, s.head * 0.42, 4, &|t| 1.0 - t * 0.75, 0.0, &|_| mulc(cc, 0.93 + 0.14 * (hsh + 0.5)));
        }
    }
    // bill
    let b = s.bill;
    let x0 = r.x * 0.80;
    for sg in [1.0f32, -1.0] {
        let len = if sg > 0.0 { b.len } else { b.len * 0.94 - b.hook * 0.8 };
        let c = if sg > 0.0 { b.up } else { b.low };
        let k = if hi { 7 } else { 3 };
        let rs: Vec<Ring> = (0..=k).map(|i| {
            let t = i as f32 / k as f32;
            let g = (1.0 - t.powf(1.6)).max(0.04);
            let hook = if sg > 0.0 { b.hook * smooth((t - 0.7) / 0.3) } else { 0.0 };
            let bag = if sg < 0.0 { s.pouch * (t.powf(0.8) * PI).sin().max(0.0) } else { 0.0 };
            let y = -0.10 * r.y - b.curve * t * t - hook + sg * b.depth * 0.25 * g - bag * 0.5;
            Ring { c: vec3(x0 + (len + r.x * 0.2) * t, y, 0.0), u: vec3(0.0, 0.0, b.width * 0.5 * g), v: vec3(0.0, b.depth * 0.30 * g + bag * 0.5, 0.0) }
        }).collect();
        h.loft(&rs, if hi { 8 } else { 4 }, &|p, _| { let t = (p.x - r.x) / b.len.max(0.01); if let Some(f) = s.pat { f(t.clamp(0.0, 1.0), sg > 0.0) } else { mixc(c, b.tip, smooth((t - 0.72) / 0.2)) } });
    }
    match s.extra {
        Extra::Crown => for i in 0..if hi { 90 } else { 24 } {
            // stiff golden feathers in all directions
            let (a, e) = (hash2(i, 5) * TAU, 0.25 + 1.0 * hash2(i, 6));
            let d = vec3(a.cos() * e.sin() - 0.45, e.cos() + 0.10, a.sin() * e.sin()).normalize();
            h.prism(vec3(-0.35, 0.65, 0.0) * r, vec3(-0.35, 0.65, 0.0) * r + d * s.head * (1.5 + 0.5 * hash2(i, 8)), 0.013, 0.010, 3, mixc([0.93, 0.74, 0.30], [0.99, 0.88, 0.55], hash2(i, 7)), false);
        },
        Extra::Casque => {
            let c: C3 = [0.52, 0.42, 0.30];
            for k in 0..5 { let f = k as f32 / 4.0; let q = vec3(0.50 - 0.95 * f, 0.85 + 1.15 * (f * 2.4 + 0.4).sin(), 0.0) * r; h.blob(q, vec3(0.42, 0.85, 0.17) * s.head * (1.15 - 0.2 * f), 1, 0.05, 3, &|_, n| mulc(c, 0.8 + 0.25 * n.y.max(0.0))); }
            for sd in [-1.0f32, 1.0] { let a = vec3(0.25, -0.75, 0.22 * sd) * r; h.prism(a, a + vec3(0.02, -s.head * 1.5, 0.03 * sd), s.head * 0.12, s.head * 0.20, 6, [0.86, 0.14, 0.16], true); h.blob(a + vec3(0.02, -s.head * 1.55, 0.03 * sd), vec3(0.18, 0.28, 0.15) * s.head, 1, 0.0, 2, &|_, _| [0.88, 0.18, 0.20]); }
        }
        Extra::Wattles => for (sd, l, x) in [(-1.0f32, 0.30f32, 0.95f32), (1.0, 0.34, 0.95), (0.0, 0.40, 1.15)] {
            let a = vec3(x, -0.02, 0.32 * sd) * r;
            let m = a + vec3(0.05, -l * 0.5, 0.03 * sd);
            h.prism(a, m, 0.016, 0.012, 4, BLK, false);
            h.prism(m, m + vec3(-0.01, -l * 0.5, 0.0), 0.012, 0.008, 4, BLK, false);
        },
        _ => {}
    }
    for sd in [-1.0f32, 1.0] {
        let e = eye(sd);
        let out = e.normalize();
        let sub = if hi { 2 } else { 0 };
        let rr = er * s.eye.ring_r;
        h.blob(e - out * er * 0.10, vec3(rr, rr * 0.94, rr * 0.45), sub.min(2), 0.0, 2, &|_, _| s.eye.ring);
        h.blob(e + out * er * 0.12, Vec3::splat(er * 0.90), sub, 0.0, 2, &|_, _| s.eye.iris);
        if hi {
            if s.eye.iris[0] + s.eye.iris[1] + s.eye.iris[2] > 0.4 {
                h.blob(e + out * er * 0.55, Vec3::splat(er * 0.60), 1, 0.0, 2, &|_, _| [0.03, 0.02, 0.03]);
            }
            h.glow = 0.95;
            h.blob(e + out * er * 0.88 + vec3(0.25, 0.42, 0.0) * er, Vec3::splat(er * 0.21), 1, 0.0, 3, &|_, _| [1.0, 1.0, 1.0]);
            h.glow = 0.0;
        }
    }
    h
}

fn body(s: &Spec, fly: bool, hi: bool) -> (Mesh, Vec3, Vec3, Vec3) {
    let mut m = Mesh::new();
    m.vary = 0.03;
    let ang = if fly { 4f32 } else { s.ang }.to_radians();
    let d = vec3(ang.cos(), ang.sin(), 0.0);
    let b = vec3(ang.sin(), -ang.cos(), 0.0);
    let prof = [0.70f32, 0.90, 1.0, 0.97, 0.76, 0.36];
    let rad = |t: f32| {
        if t > 1.0 { return s.fat * (0.36 - (t - 1.0) * 1.1).max(0.05); }
        let p: Vec<[f32; 4]> = prof.iter().map(|r| [*r, 0.0, 0.0, 0.0]).collect();
        curve(&p, t)[0] * s.fat
    };
    // feet at the origin
    let hip = if fly { vec3(0.0, 0.0, 0.0) } else { vec3(-0.02, s.leg, 0.0) };
    let vent = hip - d * 0.42 - b * s.fat * 0.60;
    let neck = vent + d;
    let bcol = |t: f32, a: f32, _: Vec3, h: f32| (s.body)(t, a.cos(), h);
    let at = |t: f32, a: f32| {
        let r = rad(t);
        neck - d * t + b * (a.cos() * r + s.fat * 0.06 * (t * PI).sin()) + Vec3::Z * a.sin() * r * 0.97
    };
    skin(&mut m, &at, if hi { 14 } else { 6 }, if hi { 16 } else { 8 }, 0.985, &bcol);
    if hi {
        plumage(&mut m, &at, 21, 0.115, 0.068, &bcol, &|_| false);
    }
    // where the head sits; herons have a neck
    let mut hp = neck + d * s.head * 0.50 + Vec3::Y * s.head * if fly { 0.10 } else { 0.38 };
    if s.neck > 0.0 {
        let l = s.neck;
        let pts = if fly {
            [[neck.x - 0.06, neck.y, s.fat * 0.62], [neck.x + l * 0.25, neck.y - 0.07, 0.15 * s.nw], [neck.x + l * if s.nw < 1.0 { 0.9 } else { 0.5 }, neck.y, 0.13 * s.nw]]
        } else {
            [[neck.x - 0.08, neck.y - 0.04, s.fat * 0.70], [neck.x + l * 0.36 * if l > 0.6 { 0.6 } else { 1.0 }, neck.y + l * if l > 0.6 { 0.34 } else { 0.22 }, 0.165 * s.nw], [neck.x + l * 0.40 * if l > 0.6 { 0.62 } else { 1.0 }, neck.y + l * if l > 0.6 { 0.92 } else { 0.72 }, 0.130 * s.nw]]
        };
        let nat = |t: f32, a: f32| {
            let q: Vec<[f32; 4]> = pts.iter().map(|p| [p[0], p[1], p[2], 0.0]).collect();
            let (c, e0, e1) = (curve(&q, 1.0 - t), curve(&q, 1.0 - t + 0.05), curve(&q, 1.0 - t - 0.05));
            let tn = vec2(e0[0] - e1[0], e0[1] - e1[1]).normalize_or_zero();
            vec3(c[0], c[1], 0.0) + vec3(tn.y, -tn.x, 0.0) * a.cos() * c[2] + Vec3::Z * a.sin() * c[2] * 0.95
        };
        let ncol = |t: f32, a: f32, _: Vec3, h: f32| if let Some(f) = s.ncol { f(t, a.cos(), h) } else { (s.body)(0.1, a.cos(), h) };
        skin(&mut m, &nat, if s.ncol.is_some() { 12 } else { 6 }, 10, 0.985, &ncol);
        if hi { plumage(&mut m, &nat, if l > 0.6 { 17 } else { 10 }, 0.10, 0.05, &ncol, &|_| false); }
        hp = vec3(pts[2][0] + 0.05, pts[2][1] + 0.05, 0.0);
    }
    // tail
    let tl = s.tail;
    let ta = if fly { ang } else { ang - tl.ang.to_radians() };
    let td = -vec3(ta.cos(), ta.sin(), 0.0);
    let tn = vec3(-ta.sin(), ta.cos(), 0.0);
    let spread = tl.spread * if fly { 3.0 } else { 1.0 };
    let root = vent + d * 0.10 - b * s.fat * 0.10;
    let half = (tl.n - 1) as f32 / 2.0;
    let segs = if hi { 10 } else { 4 };
    let mut order: Vec<i32> = (0..tl.n).collect();
    order.sort_by_key(|i| -((*i as f32 - half).abs() * 10.0) as i32);
    for i in order {
        let f = (i as f32 - half) / half;
        let dir = (td + Vec3::Z * f * spread).normalize();
        let l = (tl.len + 0.10) * (1.0 - tl.grad.max(0.0) * f.abs() + (-tl.grad).max(0.0) * (f.abs() - 0.5));
        let r0 = root + Vec3::Z * f * tl.w * 0.42;
        let bend = if tl.grad < 0.0 { 0.0 } else { 0.03 };
        let up = 0.014 * (1.0 - f.abs());
        strip(&mut m, r0 + tn * (0.006 + up), dir, tn, l, tl.w, segs, &tl.shape, bend, &|t| (tl.col)(t, f, false));
        strip(&mut m, r0 - tn * (0.004 + up), dir, -tn, l, tl.w, segs, &tl.shape, -bend, &|t| (tl.col)(t, f, true));
    }
    match s.extra {
        Extra::Rackets => for sd in [-1.0f32, 1.0] {
            // two long wires that end in small twisted flags
            let a = root + td * tl.len * 0.95 + Vec3::Z * sd * 0.16;
            let c = a + td * 0.75 + Vec3::Z * sd * 0.10 + tn * 0.05;
            let e = c + td * 0.45 + Vec3::Z * sd * 0.02 + tn * 0.02;
            m.prism(root + td * 0.5 + Vec3::Z * sd * 0.08, a, 0.010, 0.009, 4, BLK, false);
            m.prism(a, c, 0.009, 0.008, 4, BLK, false);
            m.prism(c, e, 0.008, 0.008, 4, BLK, false);
            for q in [1.0f32, -1.0] {
                strip(&mut m, e - td * 0.05, (td + Vec3::Z * sd * 0.25).normalize(), (tn * 0.7 + Vec3::Z * 0.7) * q, 0.34, 0.13, 5, &|t| 0.4 + 0.8 * (t * PI).sin(), 0.10 * q, &|_| [0.10, 0.11, 0.17]);
            }
        },
        Extra::Streamers => for sd in [-1.0f32, 1.0] {
            for q in [1.0f32, -1.0] {
                strip(&mut m, root + td * tl.len * 0.7 + Vec3::Z * sd * 0.018, td, tn * q, 0.72, 0.050, 5, &|t| 1.0 - 0.75 * t, 0.0, &|_| [0.10, 0.36, 0.64]);
            }
        },
        Extra::Long(len, w, c, tip) => for sd in [-1.0f32, 1.0] {
            for q in [1.0f32, -1.0] {
                let d = (td + Vec3::Z * sd * 0.03 + if fly { Vec3::ZERO } else { Vec3::NEG_Y * 0.10 }).normalize();
                strip(&mut m, root + td * tl.len * 0.45 + Vec3::Z * sd * 0.025 + tn * 0.012 * q, d, tn * q, len, w, if hi { 14 } else { 5 }, &|t| 1.0 - 0.45 * t, 0.10 * q * if fly { 0.3 } else { 1.0 }, &|t| if t > 0.86 { tip } else { c });
            }
        },
        Extra::Flags(c) => for sd in [-1.0f32, 1.0] {
            let a = root + td * tl.len * 0.95 + Vec3::Z * sd * 0.03;
            let e = a + td * 0.34 + Vec3::Z * sd * 0.03;
            m.prism(a - td * 0.1, e, 0.011, 0.010, 4, mulc(c, 0.5), false);
            for q in [1.0f32, -1.0] { strip(&mut m, e - td * 0.02, td, tn * q, 0.24, 0.11, 4, &|t| 0.5 + 0.7 * (t * PI).sin(), 0.0, &|t| if t > 0.6 { BLK } else { c }); }
        },
        _ => {}
    }
    let sh = neck - d * 0.10 - b * s.fat * 0.08;
    if fly {
        if s.neck > 0.0 {
            for z in [-0.05f32, 0.05] {
                m.prism(vent + vec3(0.1, -0.06, z), vent + vec3(-(s.leg + 0.10), -0.05, z), 0.028, 0.018, 5, s.leg_c, true);
            }
        }
        return (m, hp, sh + Vec3::Z * s.fat * 0.62, hip);
    }
    // folded wings, lying close to the body
    let tip = vent - d * s.wing_ext - b * s.fat * 0.62;
    let ax = tip - sh;
    let wl = ax.length();
    let axn = ax / wl;
    let e = vec3(-axn.y, axn.x, 0.0);
    let e = if e.dot(b) > 0.0 { e } else { -e };
    for sd in [-1.0f32, 1.0] {
        let wat = |u: f32, v: f32| {
            let w = s.fat * 0.70 * (0.55 + 0.45 * smooth(u / 0.25)) * (1.0 - 0.82 * smooth((u - 0.45) / 0.6));
            let q = sh + ax * u + e * v * w;
            let t = (neck - q).dot(d);
            let off = (q - (neck - d * t)).dot(b);
            let r = rad(t.max(0.0));
            let z = r * 0.97 * (1.0 - (off / r).powi(2)).max(0.03).sqrt() + 0.030;
            vec3(q.x, q.y, z * sd)
        };
        let put = |m: &mut Mesh, u: f32, v: f32, len: f32, w: f32, lift: f32, c: C3, edc: C3| {
            let p = wat(u, v);
            let dir = (wat((u + 0.08).min(1.0), v) - wat(u - 0.02, v)).normalize_or_zero();
            let mut nrm = dir.cross(wat(u, v + 0.1) - wat(u, v - 0.1)).normalize_or_zero();
            if nrm.z * sd < 0.0 { nrm = -nrm; }
            feather(m, p + nrm * 0.008, dir, nrm, len, w, lift, c, edc);
        };
        let (nu, nv) = if hi { (12, 6) } else { (6, 3) };
        for i in 0..nu {
            for k in 0..nv {
                let g = |a: i32, c: i32| wat(a as f32 / nu as f32, c as f32 / nv as f32 * 2.0 - 1.0);
                let (u, v) = ((i as f32 + 0.5) / nu as f32, (k as f32 + 0.5) / nv as f32 * 2.0 - 1.0);
                let c = (s.wing)(u, v, if u > 0.66 { 2 } else if u > 0.30 { 1 } else { 0 }).0;
                let (p, q, r, t) = (g(i, k), g(i + 1, k), g(i + 1, k + 1), g(i, k + 1));
                m.quad(p, q, r, t, c);
            }
        }
        if !hi { continue; }
        for i in 0..7 {
            let v = -0.80 + i as f32 * 0.27;
            let (c, x) = (s.wing)(0.6, v, 2);
            put(&mut m, 0.56, v, wl * (0.50 - 0.025 * i as f32), s.fat * 0.20, 0.010, c, x);
        }
        for (row, (u, l)) in [(0.50f32, 0.30f32), (0.41, 0.26), (0.33, 0.21)].into_iter().enumerate() {
            for i in 0..8 {
                let v = (-0.92 + (i as f32 + 0.5 * (row % 2) as f32) * 0.25).min(0.95);
                let (c, x) = (s.wing)(u, v, 1);
                let k = 0.95 + 0.12 * hash2(i, row as i32 + 60);
                put(&mut m, u, v, wl * l, s.fat * 0.21, 0.016, mulc(c, k), x);
            }
        }
        for row in 0..7 {
            let u = 0.275 - row as f32 * 0.043;
            for i in 0..9 {
                let v = (-0.95 + (i as f32 + 0.5 * (row % 2) as f32) * 0.22).min(0.95);
                let (c, x) = (s.wing)(u, v, 0);
                put(&mut m, u, v, wl * 0.115, s.fat * 0.18, 0.018, mulc(c, 0.94 + 0.12 * hash2(i, row + 80)), x);
            }
        }
    }
    // legs, toes, claws
    let k = if s.leg > 0.38 { 0.030 } else { 0.026 } * s.lw;
    let ft = s.fat * 0.95;
    let lc = s.leg_c;
    for sd in [-1.0f32, 1.0] {
        let z = s.fat * 0.36 * sd;
        let top = vec3(-0.03, s.leg + s.fat * 0.10, z);
        let knee = vec3(-0.07 - s.leg * 0.12, s.leg * 0.55, z);
        let foot = vec3(0.0, 0.026, z);
        let sides = if hi { 6 } else { 3 };
        m.prism(top, knee, k * 1.9, k, sides, if s.leg > 0.30 && s.leg < 0.62 { (s.body)(0.8, 0.9, 0.3) } else { lc }, false);
        m.prism(knee, foot, k, k * 0.85, sides, lc, false);
        if !hi { continue; }
        for (dx, dz) in [(0.85f32, -0.36f32), (1.0, 0.0), (0.85, 0.36), (-0.62, 0.0)] {
            let (p, q) = (vec3(dx * ft * 0.45, 0.024, z + dz * ft * 0.45), vec3(dx * ft * 0.78, 0.004, z + dz * ft * 0.78));
            m.prism(foot, p, k * 0.75, k * 0.65, 5, lc, true);
            m.prism(p, q, k * 0.65, k * 0.45, 5, mulc(lc, 0.92), true);
            m.prism(q, q + vec3(dx.signum() * 0.03, -0.035, 0.0), k * 0.40, k * 0.05, 4, [0.12, 0.10, 0.11], false);
        }
    }
    (m, hp, sh, vent + d * 0.5)
}

/// spread right wing, shoulder at the origin, pointing to +z
fn open_wing(s: &Spec, hi: bool) -> Mesh {
    let mut m = Mesh::new();
    let sp = s.span;
    let bone = |x: f32| vec3(0.10 * (x * PI * 0.9).sin() - 0.10 * x * x, 0.05 * (x * PI).sin(), x * sp * 0.62);
    let ch = sp * 0.34;
    m.prism(bone(0.0), bone(0.5), 0.05, 0.035, 5, (s.fly)(0, 0.2, false), true);
    m.prism(bone(0.5), bone(1.0), 0.035, 0.018, 5, (s.fly)(0, 0.7, false), true);
    let seg = if hi { 4 } else { 2 };
    let inner = if hi { 10 } else { 6 };
    for un in [false, true] {
        let n = if un { -Vec3::Y } else { Vec3::Y };
        let o = n * 0.008;
        for i in 0..inner {
            let x = (i as f32 + 0.3) / inner as f32 * 0.62;
            let dir = vec3(-1.0, -0.05, 0.10 * x).normalize();
            strip(&mut m, bone(x) + o, dir, n, ch * (1.0 - 0.10 * x), sp * 0.62 / inner as f32 * 1.35, seg, &even, 0.05 * n.y, &|_| (s.fly)(1, x, un));
        }
        for i in 0..10 {
            let f = i as f32 / 9.0;
            let x = 0.60 + 0.40 * f;
            let an = 0.12 + f * 1.15;
            let dir = vec3(-an.cos(), -0.03, an.sin()).normalize();
            let l = sp * (0.36 + 0.10 * (f * 2.6).sin());
            strip(&mut m, bone(x) + o * (1.0 + 0.3 * f), dir, n, l, sp * 0.075, seg, &|t| 1.0 - 0.45 * t, 0.04 * n.y, &|t| (s.fly)(2, x + 0.3 * t * f, un));
        }
        let rows = if hi { 3 } else { 1 };
        for r in 0..rows {
            for i in 0..14 {
                let x = (i as f32 + 0.5 * (r % 2) as f32) / 14.0;
                let dir = vec3(-1.0, 0.0, 0.35 * x).normalize();
                strip(&mut m, bone(x) + o * (2.4 + 1.2 * r as f32), dir, n, ch * (0.42 - 0.11 * r as f32), sp * 0.07, 2, &even, 0.0, &|_| (s.fly)(0, x, un));
            }
        }
    }
    m
}

/// one unit of the model in metres
fn scale(s: &Spec) -> f32 {
    let total = 1.0 + s.tail.len + s.head * 1.5 + s.bill.len + s.neck * 0.7 + match s.extra { Extra::Streamers => 0.5, Extra::Flags(_) => 0.5, _ => 0.0 };
    s.cm / 100.0 / total
}
/// height of the middle of the body above the feet
pub fn middle(id: &str) -> f32 { let s = spec(id); let a = s.ang.to_radians(); (s.leg + 0.08 * a.sin() + 0.6 * s.fat * a.cos() + 0.22 * s.neck) * scale(&s) }
/// how deep the feet hang under water when it swims
pub fn draught(id: &str) -> f32 { let s = spec(id); (s.leg + 0.02) * scale(&s) }

pub fn build(id: &str, hi: bool) -> Parts {
    let s = spec(id);
    let (b, hp, _, mid) = body(&s, false, hi);
    let h = head(&s, hi);
    let (fb, fhp, fsh, _) = body(&s, true, hi);
    let w = open_wing(&s, hi);
    let k = scale(&s);
    let sc = |m: Mesh| {
        let mut o = Mesh::new();
        o.add(&m, Mat4::from_scale(Vec3::splat(k)));
        tone(&mut o, 0.88);
        o
    };
    Parts { body: sc(b), head: sc(h.clone()), pivot: hp * k, fly: sc(fb), fly_head: sc(h), fly_pivot: fhp * k, wing: sc(w), shoulder: fsh * k, mid: mid * k, len: s.cm / 100.0 }
}
