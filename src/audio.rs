//! Sound. Real bird calls (with their authors in the data) come from the right direction: every call is kept as a
//! left and a right sound, and the loudness of both follows the head of the player. The music is real flute, played by people (names in FLUTE); all other sounds are made by code.
use crate::data::SPECIES;
use crate::mesh::Rng;
use macroquad::audio::*;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::future::Future;

const SR: usize = 44100;
include!(concat!(env!("OUT_DIR"), "/voices.rs"));

#[cfg(flute)]
macro_rules! piece { ($n:literal) => { include_bytes!(concat!("../assets/flute/", $n, ".ogg")) }; }
#[cfg(not(flute))]
macro_rules! piece { ($n:literal) => { &[] }; }
/// flute recordings from Hung's collection "Music with HH": player, file, length in seconds
pub const FLUTE: [(&str, &[u8], f32); 4] = [
    ("Anand Murdeshwar", piece!("1"), 392.3),
    ("Ronu Majumdar, 1998", piece!("3"), 366.8),
    ("Anand Murdeshwar, 1998", piece!("2"), 380.5),
    ("ChildOfHH, 1993", piece!("4"), 359.6),
];

pub struct Audio {
    snd: HashMap<String, (Sound, Sound)>,
    /// playing calls: name, seconds left
    pub live: Vec<(String, f32)>,
    looped: Option<String>,
    /// the piece now: number, sound, seconds played
    piece: Option<(usize, Sound, f32)>,
    coming: Option<(usize, std::sync::mpsc::Receiver<Vec<u8>>)>,
    loud: f32,
    /// browser: the piece now
    web: Option<usize>,
    motor: bool,
    /// the browser plays a voice now
    #[allow(dead_code)]
    said: bool,
    /// a voice that is read in the background: loudness and data; the voice now: sound and seconds
    say_in: Option<(f32, std::sync::mpsc::Receiver<(Vec<u8>, f32)>)>,
    say: Option<(Sound, f32)>,
    pub vol_music: f32,
    pub vol_sound: f32,
    pub log: Option<Vec<(f32, String, f32, f32)>>,
    pub now: f32,
}

fn wav(l: &[f32], r: &[f32]) -> Vec<u8> {
    let n = l.len() * 4;
    let mut o = Vec::with_capacity(n + 44);
    o.extend(b"RIFF"); o.extend((36 + n as u32).to_le_bytes()); o.extend(b"WAVEfmt "); o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes()); o.extend(2u16.to_le_bytes()); o.extend((SR as u32).to_le_bytes()); o.extend((SR as u32 * 4).to_le_bytes());
    o.extend(4u16.to_le_bytes()); o.extend(16u16.to_le_bytes()); o.extend(b"data"); o.extend((n as u32).to_le_bytes());
    for i in 0..l.len() { for v in [l[i], r[i]] { o.extend(((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()); } }
    o
}

/// answer of a future that is ready at once (loading from memory on a PC)
fn now<T>(f: impl std::future::Future<Output = Result<T, macroquad::Error>>) -> Option<T> {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) { std::task::Poll::Ready(r) => r.ok(), _ => None }
}
fn ogg_plain(d: &[u8]) -> Vec<f32> {
    let Ok(mut r) = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(d)) else { return vec![] };
    let ch = r.ident_hdr.audio_channels as usize;
    let mut v = vec![];
    while let Ok(Some(p)) = r.read_dec_packet_itl() { for f in p.chunks(ch) { v.push(f[0] as f32 / 32768.0); } }
    v
}

/// decode a call and bring it to 44100 Hz, one channel
fn ogg(d: &[u8]) -> Vec<f32> {
    let Ok(mut r) = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(d)) else { return vec![] };
    let (sr, ch) = (r.ident_hdr.audio_sample_rate as f32, r.ident_hdr.audio_channels as usize);
    let mut v = vec![];
    while let Ok(Some(p)) = r.read_dec_packet_itl() { for f in p.chunks(ch) { v.push(f.iter().map(|x| *x as f32 / 32768.0).sum::<f32>() / ch as f32); } }
    let n = (v.len() as f32 * SR as f32 / sr) as usize;
    let mut o: Vec<f32> = (0..n).map(|i| { let x = i as f32 * sr / SR as f32; let k = x as usize; let f = x - k as f32; let a = v.get(k).copied().unwrap_or(0.0); a + (v.get(k + 1).copied().unwrap_or(a) - a) * f }).collect();
    let peak = o.iter().fold(0.01f32, |a, b| a.max(b.abs()));
    let e = SR / 20;
    for i in 0..n { let k = (i.min(n - 1 - i) as f32 / e as f32).min(1.0); o[i] *= 0.9 / peak * k; }
    o
}

fn note(o: &mut [f32], t: f32, hz: f32, len: f32, amp: f32, kind: u8) {
    let a = (t * SR as f32) as usize;
    let n = (len * SR as f32) as usize;
    let total = o.len();
    for i in 0..n {
        let x = i as f32 / SR as f32;
        let p = TAU * hz * x;
        let v = match kind {
            // soft plucked string
            0 => (p.sin() + 0.45 * (2.0 * p).sin() * (-x * 5.0).exp() + 0.22 * (3.0 * p).sin() * (-x * 9.0).exp()) * (-x * 2.6).exp(),
            // bamboo flute
            1 => (p + 0.18 * (TAU * 5.0 * x).sin() * (x * 2.0).min(1.0)).sin() * (x * 9.0).min(1.0) * ((len - x) * 5.0).min(1.0) * 0.8 + 0.12 * (2.0 * p).sin() * (x * 6.0).min(1.0) * ((len - x) * 5.0).min(1.0),
            // warm ground tone
            2 => (p.sin() * 0.7 + (p * 1.003).sin() * 0.5) * (x * 0.8).min(1.0) * ((len - x) * 0.8).min(1.0),
            // little bell
            _ => (p.sin() + 0.5 * (2.76 * p).sin() * (-x * 6.0).exp()) * (-x * 4.0).exp(),
        };
        o[(a + i) % total] += v * amp;
    }
}

/// which of the sounds of nature belongs to a place
pub fn bed(kind: usize) -> u8 { [0, 1, 2, 0, 0, 2, 1, 0, 2, 2, 0][kind] }
/// wind, waves, brook, night insects: 14 s loops
fn nature(kind: u8) -> Vec<u8> {
    let n = SR * 14;
    let mut g = Rng(91 + kind as u32);
    let mut mk = |ph: f32| {
        let (mut a, mut b, mut c) = (0.0f32, 0.0f32, 0.0f32);
        (0..n).map(|i| {
            let t = i as f32 / SR as f32;
            let w = g.f() * 2.0 - 1.0;
            let cyc = |k: f32| (TAU * k * t / 14.0 + ph).sin();
            match kind {
                0 => { a += (w - a) * 0.020; b += (a - b) * 0.05; b * 3.2 * (0.55 + 0.30 * cyc(2.0) + 0.15 * cyc(5.0)) }
                1 => { a += (w - a) * 0.09; b += (w - b) * 0.012; let k = (0.5 + 0.5 * cyc(2.0)).powf(2.2); a * 0.42 * k + b * 1.1 * (0.35 + 0.3 * k) }
                2 => { a += (w - a) * 0.32; b += (a - b) * 0.05; c += ((a - b) - c) * 0.35; c * 0.26 * (0.8 + 0.2 * cyc(7.0)) }
                _ => { let p = (t * 2.0 + ph).fract(); let e = if p < 0.42 { (p * 24.0 * std::f32::consts::PI).sin().max(0.0) } else { 0.0 }; (TAU * 4150.0 * t).sin() * e * 0.05 + (TAU * 3320.0 * t).sin() * (((t * 1.5).fract() * 18.0).sin().max(0.0)) * if (t * 1.5).fract() < 0.35 { 0.03 } else { 0.0 } }
            }
        }).collect::<Vec<f32>>()
    };
    let (l, r) = (mk(0.0), mk(0.6));
    wav(&l, &r)
}

fn small(name: &str) -> Vec<f32> {
    let mut g = Rng(7);
    let mut o = vec![0.0; SR];
    let n = o.len();
    match name {
        "shutter" => for i in 0..n / 5 { let t = i as f32 / SR as f32; let e = (-t * 90.0).exp() + if t > 0.07 { 0.8 * (-(t - 0.07) * 110.0).exp() } else { 0.0 }; o[i] = (g.f() * 2.0 - 1.0) * e * 0.5; },
        "step" => { let mut a = 0.0; for i in 0..n / 8 { let t = i as f32 / SR as f32; a += (g.f() * 2.0 - 1.0 - a) * 0.12; o[i] = a * (-t * 38.0).exp() * 1.3; } }
        "star" => { note(&mut o, 0.0, 1046.5, 0.8, 0.28, 3); note(&mut o, 0.09, 1568.0, 0.8, 0.24, 3); }
        "coin" => { note(&mut o, 0.0, 987.8, 0.5, 0.25, 3); note(&mut o, 0.08, 1318.5, 0.8, 0.28, 3); }
        "right" => for (i, h) in [523.25f32, 659.3, 784.0, 1046.5].iter().enumerate() { note(&mut o, i as f32 * 0.09, *h, 0.6, 0.20, 3); },
        "wrong" => { note(&mut o, 0.0, 330.0, 0.4, 0.22, 0); note(&mut o, 0.15, 277.2, 0.6, 0.22, 0); }
        "wings" => { let mut a = 0.0; for i in 0..n / 2 { let t = i as f32 / SR as f32; a += (g.f() * 2.0 - 1.0 - a) * 0.10; o[i] = a * (TAU * 9.0 * t).sin().max(0.0) * (-t * 5.0).exp() * 1.4; } }
        "bell" => { note(&mut o, 0.0, 1760.0, 0.7, 0.2, 3); note(&mut o, 0.16, 1760.0, 0.7, 0.2, 3); }
        _ => note(&mut o, 0.0, 880.0, 0.15, 0.16, 3),
    }
    o
}

impl Audio {
    pub fn new() -> Audio {
        Audio { snd: HashMap::new(), live: vec![], looped: None, piece: None, coming: None, loud: 0.0, web: None, motor: false, said: false, say_in: None, say: None, vol_music: 0.5, vol_sound: 0.8, log: None, now: 0.0 }
    }
    async fn add(&mut self, name: &str, l: Vec<u8>, r: Vec<u8>) {
        if let Ok(d) = std::env::var("DUMP") { let _ = std::fs::write(format!("{d}/{name}.wav"), if r.is_empty() { &l } else { &r }); }
        let Ok(a) = load_sound_from_bytes(&l).await else { return };
        let b = if r.is_empty() { a.clone() } else { match load_sound_from_bytes(&r).await { Ok(b) => b, _ => return } };
        self.snd.insert(name.to_string(), (a, b));
    }
    async fn mono(&mut self, name: &str, v: Vec<f32>) {
        if v.is_empty() { return; }
        let z = vec![0.0; v.len()];
        self.add(name, wav(&v, &z), wav(&z, &v)).await;
    }
    pub async fn start(&mut self) {
        for n in ["shutter", "step", "star", "coin", "right", "wrong", "wings", "bell", "click"] { self.mono(n, small(n)).await; }
        // a soft little engine, one second that repeats without a break
        let mut g = Rng(5);
        let mut low = 0.0f32;
        let v: Vec<f32> = (0..SR).map(|i| { let t = i as f32 / SR as f32; let p = (t * 46.0).fract(); low += (g.f() * 2.0 - 1.0 - low) * 0.10; ((TAU * 92.0 * t).sin() * 0.5 + (TAU * 46.0 * t).sin() * 0.6 + (TAU * 184.0 * t).sin() * 0.16) * (0.45 + 0.55 * (1.0 - p).powi(2)) * 0.34 + low * 0.10 }).collect();
        self.add("engine", wav(&v, &v), vec![]).await;
    }
    /// another place begins with its own piece
    pub fn change(&mut self, first: usize) {
        self.web = Some(first % FLUTE.len());
        if self.log.is_some() || self.piece.as_ref().map_or(false, |p| p.0 == first) { return; }
        if let Some(p) = self.piece.take() { stop_sound(&p.1); }
        self.order(first % FLUTE.len());
    }
    pub async fn place(&mut self, kind: usize) {
        for k in [bed(kind), 3] { let n = format!("nature{k}"); if !self.snd.contains_key(&n) { self.add(&n, nature(k), vec![]).await; } }
        for s in SPECIES.iter() { if s.month[kind].iter().any(|x| *x > 0.0) && !s.call.is_empty() && !self.snd.contains_key(s.id) { self.mono(s.id, ogg(s.call)).await; } }
    }
    /// the engine: 0 = off
    pub fn engine(&mut self, v: f32) {
        let v = v * self.vol_sound;
        if let Some((a, _)) = self.snd.get("engine") {
            if v > 0.0 && !self.motor { self.motor = true; play_sound(a, PlaySoundParams { looped: true, volume: v }); }
            else if v <= 0.0 && self.motor { self.motor = false; stop_sound(a); }
            else if self.motor { set_sound_volume(a, v); }
        }
    }
    /// before another person begins: everything is silent
    pub fn quiet_all(&mut self) {
        self.stop_voice();
        if let Some(p) = self.piece.take() { stop_sound(&p.1); }
        for (a, b) in self.snd.values() { stop_sound(a); stop_sound(b); }
        self.looped = None; self.motor = false;
    }
    pub fn play(&mut self, name: &str, vol: f32) { self.play_lr(name, vol, vol); }
    fn play_lr(&mut self, name: &str, l: f32, r: f32) {
        let k = self.vol_sound;
        if let Some(g) = &mut self.log { g.push((self.now, name.to_string(), l * k, r * k)); }
        if let Some((a, b)) = self.snd.get(name) {
            play_sound(a, PlaySoundParams { looped: false, volume: l * k });
            play_sound(b, PlaySoundParams { looped: false, volume: r * k });
        }
    }
    /// Anni or Nam speaks. Nothing happens when this text has no voice yet
    pub fn voice(&mut self, id: &str, vol: f32) {
        self.stop_voice();
        if self.log.is_some() { self.log.as_mut().unwrap().push((self.now, format!("voice {id}"), vol, vol)); return; }
        let v = vol * if self.vol_sound > 0.0 { (self.vol_sound * 1.2).clamp(0.3, 1.0) } else { 0.0 };
        if v <= 0.0 { return; }
        #[cfg(target_arch = "wasm32")]
        { crate::plat::voice(id, v); self.said = true; return; }
        #[cfg(not(target_arch = "wasm32"))]
        {
        let Ok(i) = VOICES.binary_search_by(|x| x.0.cmp(id)) else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || { let v = ogg(VOICES[i].1); let s = v.len() as f32 / SR as f32; let _ = tx.send((wav(&v, &v), s)); });
        self.say_in = Some((v, rx));
        }
    }
    pub fn voices(&self) -> usize { VOICES.len() }
    pub fn stop_voice(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if self.said { self.said = false; crate::plat::voice("", 0.0); }
        self.say_in = None; if let Some((s, _)) = self.say.take() { stop_sound(&s); } }
    /// how long the voice lasts, once it is known
    pub fn voice_len(&mut self) -> Option<f32> {
        #[cfg(target_arch = "wasm32")]
        if self.said { let n = crate::plat::voice_len(); return if n > 0.0 { Some(n) } else { None }; }
        if let Some((v, rx)) = &self.say_in { if let Ok((b, s)) = rx.try_recv() { let v = *v; self.say_in = None; if let Some(q) = now(load_sound_from_bytes(&b)) { play_sound(&q, PlaySoundParams { looped: false, volume: v }); self.say = Some((q, s)); } } }
        self.say.as_ref().map(|s| s.1)
    }
    /// call of a bird: loudness left and right
    pub fn call(&mut self, id: &str, l: f32, r: f32) {
        self.play_lr(id, l, r);
        self.live.retain(|x| x.0 != id);
        self.live.push((id.to_string(), 3.7));
    }
    pub fn turn(&self, id: &str, l: f32, r: f32) {
        if let Some((a, b)) = self.snd.get(id) { set_sound_volume(a, l * self.vol_sound); set_sound_volume(b, r * self.vol_sound); }
    }
    fn swap(&self, old: &Option<String>, new: &str, vol: f32) {
        if let Some(o) = old { if let Some((a, _)) = self.snd.get(o) { stop_sound(a); } }
        if let Some((a, _)) = self.snd.get(new) { play_sound(a, PlaySoundParams { looped: true, volume: vol }); }
    }
    /// start reading a piece in the background; it takes a second or two
    fn order(&mut self, n: usize) {
        if FLUTE[n].1.is_empty() { return; }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || { let v = ogg_plain(FLUTE[n].1); let _ = tx.send(wav(&v, &v)); });
        self.coming = Some((n, rx));
    }
    /// flute and sound of nature for this moment; quiet = camera or binoculars in use
    pub fn mood(&mut self, first: usize, nature: Option<&str>, quiet: bool, dt: f32) {
        if self.log.is_none() {
            // the next piece follows when one ends
            let over = self.piece.as_ref().map_or(false, |p| p.2 > FLUTE[p.0].2 + 4.0);
            if over { let n = (self.piece.take().unwrap().0 + 1) % FLUTE.len(); self.order(n); }
            if self.piece.is_none() && self.coming.is_none() { self.order(first % FLUTE.len()); }
            let got = self.coming.as_ref().and_then(|c| c.1.try_recv().ok().map(|b| (c.0, b)));
            if let Some((n, b)) = got {
                self.coming = None;
                if let Some(s) = now(load_sound_from_bytes(&b)) { play_sound(&s, PlaySoundParams { looped: false, volume: 0.0 }); self.loud = 0.0; self.piece = Some((n, s, 0.0)); }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let n = self.web.unwrap_or(first % FLUTE.len());
            self.web = Some(if crate::plat::flute(n, self.loud) { (n + 1) % FLUTE.len() } else { n });
        }
        let want = self.vol_music * if quiet { 0.40 } else { 0.95 };
        self.loud += (want - self.loud) * (dt * 1.2).min(1.0);
        if let Some(p) = &mut self.piece { p.2 += dt; set_sound_volume(&p.1, self.loud); }
        let vn = self.vol_sound * 0.45;
        match nature {
            Some(n) => {
                if self.looped.as_deref() != Some(n) && self.snd.contains_key(n) { self.swap(&self.looped, n, vn); self.looped = Some(n.to_string()); }
                if let Some((a, _)) = self.snd.get(n) { set_sound_volume(a, vn); }
            }
            None => if let Some(o) = self.looped.take() { if let Some((a, _)) = self.snd.get(&o) { stop_sound(a); } },
        }
    }
    pub fn flute(&self) -> String { self.piece.as_ref().map_or("none".into(), |p| format!("{} played {:.0} s, loudness {:.2}", FLUTE[p.0].0, p.2, self.loud)) }
    pub fn tick(&mut self, dt: f32) { self.now += dt; for l in &mut self.live { l.1 -= dt; } self.live.retain(|l| l.1 > 0.0); }
}
