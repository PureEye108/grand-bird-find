//! The program saves by itself: a small text file in the user's folder.
use crate::data::*;
use crate::people::Look;

#[derive(Clone)]
pub struct Save {
    pub lang: usize, pub name: String, pub look: Look, pub coins: i32,
    /// per species: pictures, best stars
    pub seen: Vec<(u32, u8)>,
    pub lens: Vec<bool>, pub bino: Vec<bool>, pub lens_i: usize, pub bino_i: usize,
    pub open: [bool; crate::place::NP], pub place: usize, pub hour: f32, pub month: usize,
    pub music: f32, pub sound: f32, pub mouse: f32, pub quality: usize, pub help: bool, pub full: bool, pub tips: u32,
    /// mission now, species and things counted for it, steps of the first lesson done
    pub mis: usize, pub mgot: Vec<usize>, pub mcnt: u32, pub hint: u32, /// the lesson about the camera is done; settings
    pub cam: bool, /// music off, sounds off
    pub mute: [bool; 2], pub dial: crate::outing::Dial,
}
impl Save {
    pub fn new() -> Save {
        let mut lens = vec![false; LENSES.len()];
        let mut bino = vec![false; BINOS.len()];
        lens[0] = true;
        bino[0] = true;
        Save { lang: crate::lang::system(), name: String::new(), look: Look::default(), coins: 0, seen: vec![(0, 0); SPECIES.len()], lens, bino, lens_i: 0, bino_i: 0,
            open: std::array::from_fn(|i| i == 0), place: 0, hour: 6.4, month: month_now(), music: 0.5, sound: 0.8, mouse: 1.0, quality: 0, help: true, full: false, tips: 0, mis: 0, mgot: vec![], mcnt: 0, hint: 0, cam: false, mute: [false; 2], dial: crate::outing::Dial { manual: false, sh: 3, ap: 3, iso: 2 } }
    }
    pub fn dir() -> std::path::PathBuf {
        let b = std::env::var("GBF_DIR").or_else(|_| std::env::var("APPDATA").map(|a| a + "/GrandBirdFind")).or_else(|_| std::env::var("HOME").map(|a| a + "/.grandbirdfind")).unwrap_or(".".into());
        std::path::PathBuf::from(b)
    }
    pub fn found(&self) -> usize { self.seen.iter().filter(|s| s.0 > 0).count() }
    pub fn store(&self) {
        let l = self.look;
        let bits = |v: &[bool]| v.iter().map(|b| if *b { '1' } else { '0' }).collect::<String>();
        let seen: Vec<String> = SPECIES.iter().zip(&self.seen).filter(|(_, s)| s.0 > 0).map(|(p, s)| format!("{}:{}:{}", p.id, s.0, s.1)).collect();
        let s = format!("lang={}\nname={}\nlook={},{},{},{},{}\ncoins={}\nseen={}\nlens={}\nbino={}\nuse={},{}\nopen={}\nplace={}\nhour={}\nmonth={}\nmusic={}\nsound={}\nmouse={}\nquality={}\nhelp={}\nfull={}\ntips={}\nmission={}\nmgot={}\nmcnt={}\nhint={}\ncam={},{},{},{},{}\nmute={},{}\n",
            self.lang, self.name.replace('\n', " "), l.who, l.shirt, l.pants, l.hat, l.hatc, self.coins, seen.join(";"), bits(&self.lens), bits(&self.bino), self.lens_i, self.bino_i, bits(&self.open),
            self.place, self.hour, self.month, self.music, self.sound, self.mouse, self.quality, self.help as u8, self.full as u8, self.tips, self.mis, self.mgot.iter().map(|i| SPECIES[*i].id).collect::<Vec<_>>().join(";"), self.mcnt, self.hint, self.cam as u8, self.dial.manual as u8, self.dial.sh, self.dial.ap, self.dial.iso, self.mute[0] as u8, self.mute[1] as u8);
        crate::plat::write("save.txt", s.as_bytes());
    }
    pub fn load() -> Option<Save> {
        let txt = String::from_utf8(crate::plat::read("save.txt")?).ok()?;
        let mut s = Save::new();
        let nums = |v: &str| v.split(',').filter_map(|x| x.parse::<usize>().ok()).collect::<Vec<_>>();
        for l in txt.lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let f = || v.parse::<f32>().ok().filter(|x| x.is_finite());
            match k {
                "lang" => s.lang = v.parse().unwrap_or(0).min(crate::lang::LANGS.len() - 1),
                "name" => s.name = v.chars().take(16).collect(),
                "look" => if let [a, b, c, d, e] = nums(v)[..] { s.look = Look { who: a % 6, shirt: b % 8, pants: c % 6, hat: d % 4, hatc: e % 8 } },
                "coins" => s.coins = v.parse().unwrap_or(0).max(0),
                "seen" => for e in v.split(';') { let p: Vec<&str> = e.split(':').collect(); if let (3, Some(i)) = (p.len(), SPECIES.iter().position(|x| x.id == p[0])) { s.seen[i] = (p[1].parse().unwrap_or(1), p[2].parse().unwrap_or(1)); } },
                "lens" => for (i, c) in v.chars().enumerate().take(s.lens.len()) { s.lens[i] |= c == '1'; },
                "bino" => for (i, c) in v.chars().enumerate().take(s.bino.len()) { s.bino[i] |= c == '1'; },
                "use" => if let [a, b] = nums(v)[..] { s.lens_i = a.min(LENSES.len() - 1); s.bino_i = b.min(BINOS.len() - 1); },
                "open" => for (i, c) in v.chars().enumerate().take(crate::place::NP) { s.open[i] |= c == '1'; },
                "place" => s.place = v.parse().unwrap_or(0).min(crate::place::NP - 1),
                "hour" => s.hour = f().unwrap_or(6.4).rem_euclid(24.0),
                "month" => s.month = v.parse().unwrap_or(0).min(11),
                "music" => s.music = f().unwrap_or(0.5).clamp(0.0, 1.0),
                "sound" => s.sound = f().unwrap_or(0.8).clamp(0.0, 1.0),
                "mouse" => s.mouse = f().unwrap_or(1.0).clamp(0.2, 3.0),
                "quality" => s.quality = v.parse().unwrap_or(0).min(2),
                "help" => s.help = v == "1",
                "full" => s.full = v == "1",
                "mission" => s.mis = v.parse().unwrap_or(0),
                "mgot" => s.mgot = v.split(';').filter_map(|e| SPECIES.iter().position(|x| x.id == e)).collect(),
                "mcnt" => s.mcnt = v.parse().unwrap_or(0),
                "hint" => s.hint = v.parse().unwrap_or(0),
                "cam" => if let [c, m, a, b, e] = nums(v)[..] { s.cam = c == 1; s.dial = crate::outing::Dial { manual: m == 1 && c == 1, sh: a.min(8), ap: b.min(8), iso: e.min(8) }; },
                "mute" => if let [a, b] = nums(v)[..] { s.mute = [a == 1, b == 1]; },
                "tips" => s.tips = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        if !s.lens[s.lens_i] { s.lens_i = 0; }
        if !s.bino[s.bino_i] { s.bino_i = 0; }
        if !s.open[s.place] { s.place = 0; }
        Some(s)
    }
}
/// real month of the year now, 0..11
fn month_now() -> usize {
    let days = (macroquad::miniquad::date::now() / 86400.0) as i64;
    let z = days + 719468;
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    ((if mp < 10 { mp + 3 } else { mp - 9 }) - 1) as usize
}
