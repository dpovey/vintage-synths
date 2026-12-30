//! Keys that light up while they play, for videos and lessons: whether they do, which the computer keeps once for all synths, and how
//! bright each one is and of which colour. The audio thread counts the strikes of each key, so none is missed between two looks.

use std::path::PathBuf;
use std::sync::RwLock;
use crate::clock::Instant;
use std::time::Duration;
use std::{env, fs, io};
use synth_surface::KEYS;

/// `1` or `0` here takes the place of what the computer keeps, and nothing is written: for films and tests.
pub const FORCE: &str = "VINTAGE_SYNTHS_GLOW";
/// The time in seconds, for a host that doesn't draw in real time. It sets it again before each picture.
pub const CLOCK: &str = "VINTAGE_SYNTHS_CLOCK";
pub const LABEL: &str = "Glow on played keys";
const FILE: &str = "glow-on-played-keys";

static ELSEWHERE: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Where the synths and the app keep what belongs to the computer.
pub fn folder() -> PathBuf {
    if let Some(d) = ELSEWHERE.read().ok().and_then(|d| d.clone()) { return d }
    let home = |var: &str, rest: &str| env::var_os(var).map(|d| PathBuf::from(d).join(rest));
    let usual = if cfg!(target_os = "macos") {
        home("HOME", "Library/Application Support")
    } else if cfg!(windows) {
        home("APPDATA", "")
    } else {
        home("XDG_CONFIG_HOME", "").or_else(|| home("HOME", ".config"))
    };
    usual.unwrap_or_default().join("vintage-synths")
}
/// Another place for it, for this process.
pub fn keep_in(dir: PathBuf) {
    if let Ok(mut d) = ELSEWHERE.write() { *d = Some(dir) }
}

fn forced() -> Option<bool> {
    match env::var(FORCE).ok()?.as_str() { "1" => Some(true), "0" => Some(false), _ => None }
}
fn write(on: bool) -> io::Result<()> {
    fs::create_dir_all(folder())?;
    fs::write(folder().join(FILE), if on { "on\n" } else { "off\n" })
}

/// Off until somebody turns it on. Every open window looks again once a second, so they all follow.
#[derive(Default)]
pub struct Setting {
    on: bool,
    /// Turned on or off here, where it can't be kept or mustn't be.
    here: Option<bool>,
    looked: Option<Instant>,
}
impl Setting {
    pub fn on(&mut self) -> bool {
        if self.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            self.looked = Some(Instant::now());
            self.on = self.here.or_else(forced).unwrap_or_else(|| fs::read_to_string(folder().join(FILE)).is_ok_and(|t| t.trim() == "on"));
        }
        self.on
    }
    pub fn set(&mut self, on: bool) {
        self.here = (self.here.is_some() || forced().is_some() || write(on).is_err()).then_some(on);
        (self.on, self.looked) = (on, Some(Instant::now()));
    }
}

/// Seconds: from the strike down to the light of a held key, from letting go to dark, and how fast the colour follows the pressure.
const FLASH: f64 = 0.14;
const FADE: f64 = 0.22;
const FOLLOW: f64 = 0.04;
/// What is left of the light the moment a key is let go: the drop is what tells quick repeats apart.
const LEFT: f32 = 0.6;
/// The light of the softest note. From there it rises evenly with the velocity, which is also even to the eye, because the light is mixed
/// into the picture's own values.
const SOFT: f32 = 0.4;

/// What the audio thread last said.
pub struct Played {
    /// Bit n: key n sounds.
    pub down: u128,
    /// As `Shared::strikes` has them; none for a key that isn't being shown, whatever it plays.
    pub strikes: [Option<u32>; KEYS],
    /// As `Shared::pressures` has them.
    pub pressures: [f32; KEYS],
}

/// The light in a key, each 0..1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Light {
    /// How bright it is; 0 is dark.
    pub glow: f32,
    /// What is on top of that just after a strike.
    pub strike: f32,
    /// How far its colour has turned for the pressure.
    pub press: f32,
}

#[derive(Clone, Copy)]
struct Key {
    down: bool,
    strikes: Option<u32>,
    /// How hard the last one was.
    hard: f32,
    struck: f64,
    left: f64,
    press: f32,
}
/// How bright each key is, by a clock that is passed in.
pub struct Keys {
    keys: [Key; KEYS],
    now: f64,
}
impl Default for Keys {
    fn default() -> Self {
        Self { keys: [Key { down: false, strikes: None, hard: 0.0, struck: f64::NEG_INFINITY, left: f64::NEG_INFINITY, press: 0.0 }; KEYS], now: f64::NEG_INFINITY }
    }
}
impl Keys {
    pub fn play(&mut self, p: &Played, now: f64) {
        // a film that starts again
        if now < self.now { *self = Self::default() }
        let near = (1.0 - ((self.now - now) / FOLLOW).exp()) as f32;
        self.now = now;
        for (n, k) in self.keys.iter_mut().enumerate() {
            let is = p.down >> n & 1 == 1;
            // what was struck before the first look is long gone, unless it still sounds
            let struck = is && !k.down || k.strikes.is_some() && p.strikes[n].is_some_and(|s| Some(s) != k.strikes);
            if struck { (k.struck, k.hard, k.press) = (now, (p.strikes[n].unwrap_or(0) & 0xff) as f32 / 255.0, p.pressures[n]) }
            // the whole note may lie between two looks
            if !is && (k.down || struck) { k.left = now }
            if is {
                let to = p.pressures[n] - k.press;
                k.press = if to.abs() < 0.004 { p.pressures[n] } else { k.press + to * near };
            }
            (k.down, k.strikes) = (is, p.strikes[n]);
        }
    }
    pub fn light(&self, key: u8) -> Light {
        let k = &self.keys[key as usize % KEYS];
        let on = SOFT + (1.0 - SOFT) * k.hard;
        if k.down || k.struck == self.now {
            return Light { glow: on, strike: on * (1.0 - (self.now - k.struck) / FLASH).clamp(0.0, 1.0) as f32, press: k.press };
        }
        let gone = ((self.now - k.left) / FADE).clamp(0.0, 1.0) as f32;
        if gone == 1.0 { Light::default() } else { Light { glow: on * LEFT * (1.0 - gone), strike: 0.0, press: k.press } }
    }
    /// How hard it was last struck.
    pub fn hard(&self, key: u8) -> f32 {
        self.keys[key as usize % KEYS].hard
    }
    /// The brightest of these.
    pub fn brightest(&self, keys: u128) -> Light {
        let bright = |l: &Light| l.glow + l.strike;
        (0..KEYS as u8).filter(|n| keys >> n & 1 == 1).map(|n| self.light(n)).fold(Light::default(), |a, b| if bright(&b) > bright(&a) { b } else { a })
    }
    fn digest(&self, now: &mut Vec<u32>) {
        let fine = |x: f32| (x * 96.0).round() as u32;
        now.extend((0..KEYS as u8).filter_map(|n| {
            let l = self.light(n);
            (l.glow > 0.0).then_some((n as u32) << 24 | fine(l.glow) << 16 | fine(l.strike) << 8 | fine(l.press))
        }));
    }
}

/// A window's share of it.
#[derive(Default)]
pub(crate) struct Glow {
    pub setting: Setting,
    pub keys: Keys,
    /// What the setting said at the last look.
    pub on: bool,
    began: Option<Instant>,
}
impl Glow {
    /// On or off whatever the computer keeps, for the tests.
    pub fn fixed(on: bool) -> Self {
        Self { setting: Setting { here: Some(on), ..Default::default() }, on, ..Default::default() }
    }
    pub fn look(&mut self, played: impl FnOnce() -> Played) {
        self.on = self.setting.on();
        if !self.on {
            if self.began.take().is_some() { self.keys = Keys::default() }
            return;
        }
        let began = *self.began.get_or_insert_with(Instant::now);
        let now = env::var(CLOCK).ok().and_then(|t| t.parse().ok()).filter(|t: &f64| t.is_finite());
        self.keys.play(&played(), now.unwrap_or_else(|| began.elapsed().as_secs_f64()));
    }
    /// Changes when anything that is drawn does.
    pub fn digest(&self, now: &mut Vec<u32>) {
        now.push(self.on as u32);
        if self.on { self.keys.digest(now) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: u8 = 60;
    /// What an audio thread would say: keys go down this hard, and up.
    #[derive(Clone)]
    struct Hands(u128, [u32; KEYS], [f32; KEYS]);
    impl Hands {
        fn new() -> Self { Self(0, [0; KEYS], [0.0; KEYS]) }
        fn on(&mut self, key: u8, hard: f32) {
            self.0 |= 1 << key;
            let s = &mut self.1[key as usize];
            *s = (*s & !0xff) + 0x100 + (hard * 255.0).round() as u32;
        }
        fn off(&mut self, key: u8) { self.0 &= !(1 << key) }
        fn seen(&self, k: &mut Keys, at: f64) { k.play(&Played { down: self.0, strikes: self.1.map(Some), pressures: self.2 }, at) }
    }

    #[test]
    fn a_key_comes_on_at_once_stays_while_it_is_held_and_fades() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        h.seen(&mut k, 0.0);
        assert_eq!(k.light(C), Light::default());
        h.on(C, 1.0);
        h.seen(&mut k, 1.0);
        assert_eq!(k.light(C), Light { glow: 1.0, strike: 1.0, press: 0.0 });
        for t in [1.2, 60.0] {
            h.seen(&mut k, t);
            assert_eq!(k.light(C), Light { glow: 1.0, strike: 0.0, press: 0.0 });
        }
        h.off(C);
        let fade = [0.0, 0.05, 0.1, 0.15, 0.2, 0.25].map(|t| { h.seen(&mut k, 61.0 + t); k.light(C).glow });
        assert!(fade[0] < 0.7 && fade.windows(2).all(|w| w[1] < w[0] || w[1] == 0.0), "{fade:?}");
        assert!(fade[3] > 0.1 && fade[5] == 0.0, "dark 150 to 250 ms after: {fade:?}");
    }

    #[test]
    fn harder_is_brighter_in_even_steps_and_soft_is_not_dark() {
        let at = |hard: f32| {
            let (mut h, mut k) = (Hands::new(), Keys::default());
            h.on(C, hard);
            h.seen(&mut k, 0.0);
            k.light(C).glow
        };
        let steps = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(at);
        assert!(steps[0] == SOFT && steps[5] == 1.0);
        assert!(steps.windows(2).all(|w| (w[1] - w[0] - 0.2 * (1.0 - SOFT)).abs() < 1e-3), "{steps:?}");
    }

    #[test]
    fn repeats_are_strikes_of_their_own_even_between_two_looks() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        for n in 0..4 {
            let t = n as f64 * 0.1;
            h.on(C, 1.0);
            h.seen(&mut k, t);
            assert_eq!(k.light(C).strike, 1.0, "strike {n}");
            h.seen(&mut k, t + 0.033);
            assert!(k.light(C).strike < 0.8);
            // every other time it is let go and struck again before the next look
            if n % 2 == 0 {
                h.off(C);
                h.seen(&mut k, t + 0.067);
                assert!(k.light(C).glow < 0.61 && k.light(C).strike == 0.0);
            }
        }
        // a whole note between two looks shows once, and fades
        let (mut h, mut k) = (Hands::new(), Keys::default());
        h.seen(&mut k, 0.0);
        h.on(C, 0.5);
        h.off(C);
        h.seen(&mut k, 0.033);
        assert!(k.light(C).strike > 0.5);
        h.seen(&mut k, 0.067);
        assert!(k.light(C).strike == 0.0 && k.light(C).glow > 0.2);
        h.seen(&mut k, 0.4);
        assert_eq!(k.light(C), Light::default());
    }

    #[test]
    fn what_was_played_before_the_first_look_is_dark_unless_it_sounds() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        for n in [C, 64] { h.on(n, 1.0) }
        h.off(C);
        h.seen(&mut k, 5.0);
        assert!(k.light(C) == Light::default() && k.light(64).glow == 1.0);
    }

    #[test]
    fn a_key_that_is_not_shown_does_not_flash_when_it_is_again() {
        // a pattern shows its written note, struck as another key is
        let mut k = Keys::default();
        let mut look = |down: Option<(u8, u32)>, raw: Option<u32>, at: f64| {
            let mut p = Played { down: 0, strikes: [raw; KEYS], pressures: [0.0; KEYS] };
            if let Some((key, n)) = down { (p.down, p.strikes[key as usize]) = (1 << key, Some(n)) }
            k.play(&p, at);
            (0..128).filter(|n| k.light(*n).strike > 0.0).collect::<Vec<_>>()
        };
        assert!(look(None, Some(0x1ff), 0.0).is_empty());
        assert_eq!(look(Some((C, 0x5ff)), None, 1.0), [C]);
        assert_eq!(look(Some((C, 0x6ff)), None, 2.0), [C]);
        assert!(look(None, None, 3.0).is_empty());
        assert!(look(None, Some(0x9ff), 4.0).is_empty(), "the pattern ends");
        assert_eq!(look(None, Some(0xaff), 5.0).len(), 128);
    }

    #[test]
    fn pressure_turns_the_colour_without_a_jump_and_a_key_let_go_keeps_it() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        for n in [C, 64] { h.on(n, 1.0) }
        h.seen(&mut k, 0.0);
        h.2[C as usize] = 1.0;
        let mut was = 0.0;
        for i in 1..30 {
            h.seen(&mut k, i as f64 / 60.0);
            let now = k.light(C).press;
            assert!(now >= was && now - was < 0.4, "{was} to {now}");
            was = now;
        }
        assert!(was == 1.0 && k.light(64).press == 0.0);
        h.off(C);
        h.2[C as usize] = 0.0;
        h.seen(&mut k, 0.6);
        assert_eq!(k.light(C).press, 1.0);
        h.on(C, 1.0);
        h.seen(&mut k, 0.7);
        assert_eq!(k.light(C).press, 0.0, "a new strike has its own");
    }

    #[test]
    fn the_others_stay_dark_and_a_chord_is_one_by_one() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        for n in [C, 63] { h.on(n, 1.0) }
        h.seen(&mut k, 0.0);
        h.off(63);
        h.on(127, 1.0);
        h.seen(&mut k, 0.1);
        let lit: Vec<u8> = (0..128).filter(|n| k.light(*n).glow > 0.0).collect();
        assert_eq!(lit, [C, 63, 127]);
        assert!(k.light(127).strike > k.light(C).strike && k.light(C).glow > k.light(63).glow);
        assert_eq!(k.brightest(1 << 63 | 1 << 127), k.light(127));
    }

    #[test]
    fn at_rest_nothing_changes_so_nothing_is_painted() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        let digest = |k: &Keys| { let mut d = Vec::new(); k.digest(&mut d); d };
        h.on(C, 0.8);
        h.2[C as usize] = 0.5;
        h.seen(&mut k, 0.0);
        let struck = digest(&k);
        h.seen(&mut k, 1.0);
        let held = digest(&k);
        h.seen(&mut k, 2.0);
        assert!(struck != held && digest(&k) == held);
        h.off(C);
        h.seen(&mut k, 3.0);
        h.seen(&mut k, 4.0);
        assert!(digest(&k).is_empty());
    }

    #[test]
    fn a_clock_that_goes_back_starts_afresh() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        h.on(C, 1.0);
        h.seen(&mut k, 50.0);
        h.seen(&mut k, 1.0);
        assert_eq!(k.light(C).strike, 1.0);
        h.off(C);
        h.seen(&mut k, 51.0);
        h.seen(&mut k, 1.0);
        assert_eq!(k.light(C), Light::default());
    }

    /// One test, because the place and the environment belong to the process.
    #[test]
    fn the_computer_keeps_it_and_the_environment_goes_first() {
        let dir = env::temp_dir().join(format!("glow-{}", std::process::id()));
        keep_in(dir.clone());
        let set = |v: &str| unsafe { env::set_var(FORCE, v) };
        set("");
        assert!(!Setting::default().on(), "off until it is turned on");
        let mut a = Setting::default();
        a.set(true);
        assert!(a.on() && Setting::default().on(), "the next window, and the next start");
        set("0");
        assert!(!Setting::default().on());
        let mut film = Setting::default();
        film.set(true);
        assert!(film.on());
        set("1");
        film.set(false);
        set("");
        assert!(Setting::default().on(), "what is forced is not kept");
        a.set(false);
        assert!(!Setting::default().on());
        fs::remove_dir_all(&dir).unwrap();
        // a place that can't be written: it holds for this window
        fs::write(&dir, "").unwrap();
        a.set(true);
        a.looked = None;
        assert!(a.on() && !Setting::default().on());
        fs::remove_file(&dir).unwrap();
    }
}
