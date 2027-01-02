//! Keys that light up while they play, and controls while they move, for videos and lessons: whether they do, which the computer keeps once for all
//! synths, and how bright each one is and of which colour. The audio thread counts the strikes of each key, so none is missed between two looks.

use std::path::PathBuf;
use std::sync::RwLock;
use crate::clock::Instant;
use std::time::Duration;
use std::{env, fs, io};
use synth_surface::KEYS;

/// One of the two settings.
#[derive(Debug)]
pub struct What {
    pub label: &'static str,
    /// What the computer keeps it in.
    file: &'static str,
    /// `1` or `0` here takes the place of that, and nothing is written: for films and tests.
    force: &'static str,
}
pub static PLAYED_KEYS: What = What { label: "Glow on played keys", file: "glow-on-played-keys", force: "VINTAGE_SYNTHS_GLOW" };
pub static MOVED_CONTROLS: What = What { label: "Glow on moved controls", file: "glow-on-moved-controls", force: "VINTAGE_SYNTHS_GLOW_CONTROLS" };
/// The lowest and highest note of what a film plays, `36-88`: the keys then stay in the one octave that shows the most of it.
pub const PART: &str = "VINTAGE_SYNTHS_KEYS";
/// The time in seconds, for a host that doesn't draw in real time. It sets it again before each picture.
pub const CLOCK: &str = "VINTAGE_SYNTHS_CLOCK";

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

impl What {
    fn forced(&self) -> Option<bool> {
        match env::var(self.force).ok()?.as_str() { "1" => Some(true), "0" => Some(false), _ => None }
    }
    fn write(&self, on: bool) -> io::Result<()> {
        fs::create_dir_all(folder())?;
        fs::write(folder().join(self.file), if on { "on\n" } else { "off\n" })
    }
}

/// Off until somebody turns it on. Every open window looks again once a second, so they all follow.
pub struct Setting {
    what: &'static What,
    on: bool,
    /// Turned on or off here, where it can't be kept or mustn't be.
    here: Option<bool>,
    looked: Option<Instant>,
}
impl Setting {
    pub fn of(what: &'static What) -> Self { Self { what, on: false, here: None, looked: None } }
    pub fn label(&self) -> &'static str { self.what.label }
    pub fn on(&mut self) -> bool {
        if self.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            self.looked = Some(Instant::now());
            self.on = self.here.or_else(|| self.what.forced()).unwrap_or_else(|| fs::read_to_string(folder().join(self.what.file)).is_ok_and(|t| t.trim() == "on"));
        }
        self.on
    }
    pub fn set(&mut self, on: bool) {
        self.here = (self.here.is_some() || self.what.forced().is_some() || self.what.write(on).is_err()).then_some(on);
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
    /// How many octaves from `home`, the panel's own lowest and highest key, its keys are to stand so that what plays is on them, if they are `by` from it
    /// now. They only move for a note that isn't there, and not if that would take away one of the last few seconds: what plays needs more keys then than there are.
    /// After a while of silence they are where they belong again.
    fn octave(&self, home: (u8, u8), by: i8) -> i8 {
        let wanted = |recent: f64| (0..KEYS).filter(move |n| { let k = &self.keys[*n]; k.down || self.now - k.struck <= recent }).map(|n| n as i32);
        let span = |mut all: Box<dyn Iterator<Item = i32> + '_>| all.next().map(|a| all.fold((a, a), |s, n| (s.0.min(n), s.1.max(n))));
        let shows = |by: i8, part: (i32, i32)| { let k = standing(home, by); k.0 <= part.0 && part.1 <= k.1 };
        if self.keys.iter().all(|k| !k.down && self.now - k.struck.max(k.left) > SILENCE) { return 0 }
        match span(Box::new(wanted(0.0))) {
            Some(now) if !shows(by, now) => {
                let all = span(Box::new(wanted(RECENT))).unwrap_or(now);
                octaves(home).filter(|o| shows(*o, all)).min_by_key(|o| (o.abs(), (o - by).abs())).unwrap_or(by)
            }
            _ => by,
        }
    }
    /// The brightest light of the keys below this one, or above it, and which key that is.
    pub fn beyond(&self, key: u8, above: bool) -> Option<(u8, Light)> {
        let bright = |l: &Light| l.glow + l.strike;
        let keys = if above { key as usize + 1..KEYS } else { 0..key as usize };
        keys.map(|n| (n as u8, self.light(n as u8))).filter(|k| k.1.glow > 0.0).max_by(|a, b| bright(&a.1).total_cmp(&bright(&b.1)))
    }
    fn digest(&self, now: &mut Vec<u32>) {
        let fine = |x: f32| (x * 96.0).round() as u32;
        now.extend((0..KEYS as u8).filter_map(|n| {
            let l = self.light(n);
            (l.glow > 0.0).then_some((n as u32) << 24 | fine(l.glow) << 16 | fine(l.strike) << 8 | fine(l.press))
        }));
    }
}

/// How long a note counts when the keys look for an octave that has them all, in seconds.
const RECENT: f64 = 4.0;
/// How long nothing plays before they go back to their own.
const SILENCE: f64 = 10.0;

/// The lowest and highest key, this many octaves from where the panel has them.
pub(crate) fn standing(home: (u8, u8), by: i8) -> (i32, i32) {
    (home.0 as i32 + 12 * by as i32, home.1 as i32 + 12 * by as i32)
}
/// Where they can stand.
fn octaves(home: (u8, u8)) -> impl Iterator<Item = i8> {
    (-10..=10).filter(move |by| { let k = standing(home, *by); k.0 >= 0 && k.1 < KEYS as i32 })
}
/// Where they show the most of a part from its lowest to its highest note, and of those places the nearest to their own.
fn octave_for(home: (u8, u8), part: (u8, u8)) -> i8 {
    let seen = |by: i8| { let k = standing(home, by); (part.1 as i32).min(k.1) - (part.0 as i32).max(k.0) };
    octaves(home).max_by_key(|by| (seen(*by), -by.abs())).unwrap_or(0)
}
fn part(text: &str) -> Option<(u8, u8)> {
    let (a, b) = text.split_once('-')?;
    let (a, b) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (a <= b && (b as usize) < KEYS).then_some((a, b))
}

/// A control's light after a move: how bright it is at once, how long it takes to be all there, how long it stays after the last move, and how long
/// it fades. Automation writes many times in `STAY`, so a control that it moves all the time has a steady light.
const AT_ONCE: f32 = 0.45;
const RISE: f64 = 0.07;
const STAY: f64 = 0.45;
const DIM: f64 = 0.6;
/// A smaller step isn't a move, but several add up to one. Of a control's whole travel.
const STEP: f32 = 0.0005;
/// So many controls that start to move between two looks weren't moved by hand: something was loaded. If they go on moving it is automation.
const MANY: usize = 12;
/// What is loaded may take this long, before and after we hear of it, to reach all the controls. One that rested for less hasn't just started to move.
const SETTLES: f64 = 0.2;

#[derive(Clone, Copy)]
struct Move {
    control: usize,
    /// When it began, and how bright the control was then.
    began: f64,
    from: f32,
    last: f64,
}
impl Move {
    fn light(&self, now: f64) -> f32 {
        let on = self.from.max(AT_ONCE);
        let on = on + (1.0 - on) * ((now - self.began) / RISE).clamp(0.0, 1.0) as f32;
        on * (1.0 - (now - self.last - STAY) / DIM).clamp(0.0, 1.0) as f32
    }
}
/// Which controls were moved a moment ago, whoever moved them, by a clock that is passed in.
pub struct Controls {
    /// Where each one is, and when it last moved.
    seen: Vec<(f32, f64)>,
    loads: u32,
    moves: Vec<Move>,
    /// Until then, what changes was loaded.
    quiet: f64,
    now: f64,
}
impl Default for Controls {
    fn default() -> Self {
        Self { seen: Vec::new(), loads: 0, moves: Vec::new(), quiet: f64::NEG_INFINITY, now: f64::NEG_INFINITY }
    }
}
impl Controls {
    /// `values`: where every control is, 0..1. `loads`: a number that changes with each patch or project that is loaded.
    pub fn look(&mut self, values: impl Iterator<Item = f32>, loads: u32, now: f64) {
        let first = self.seen.is_empty() || now < self.now;
        if first { *self = Self { loads, ..Self::default() } }
        self.now = now;
        self.moves.retain(|m| m.light(now) > 0.0);
        let mut moved = Vec::new();
        let mut new = 0;
        for (i, v) in values.enumerate() {
            if first { self.seen.push((v, f64::NEG_INFINITY)) } else if (v - self.seen[i].0).abs() > STEP {
                if now - self.seen[i].1 > SETTLES && self.light(i) == 0.0 { new += 1 }
                self.seen[i] = (v, now);
                moved.push(i);
            }
        }
        if loads != self.loads || new >= MANY {
            (self.loads, self.quiet) = (loads, now + SETTLES);
            self.moves.retain(|m| now - m.began > SETTLES);
        }
        if now < self.quiet { return }
        for i in moved {
            let from = self.light(i);
            match self.moves.iter_mut().find(|m| m.control == i) {
                Some(m) if from > 0.0 => {
                    // one that was fading comes back from where it was
                    if now - m.last > STAY { (m.began, m.from) = (now, from) }
                    m.last = now;
                }
                _ => self.moves.push(Move { control: i, began: now, from: 0.0, last: now }),
            }
        }
    }
    pub fn light(&self, control: usize) -> f32 {
        self.moves.iter().find(|m| m.control == control).map_or(0.0, |m| m.light(self.now))
    }
    pub fn any(&self) -> bool { !self.moves.is_empty() }
    /// How long until a light changes that isn't touched again.
    fn wait(&self) -> Option<f64> {
        self.moves.iter().map(|m| if m.light(self.now) < 1.0 { 0.0 } else { (m.last + STAY - self.now).max(0.0) }).min_by(f64::total_cmp)
    }
    fn digest(&self, now: &mut Vec<u32>) {
        now.extend(self.moves.iter().map(|m| (m.control as u32) << 8 | (m.light(self.now) * 96.0).round() as u32));
    }
}

/// A window's share of it.
pub(crate) struct Glow {
    pub setting: Setting,
    pub keys: Keys,
    /// What the setting said at the last look.
    pub on: bool,
    /// How many octaves the panel's keys stand from where they belong, so that what plays is on them.
    pub by: i8,
    pub moving: Setting,
    pub controls: Controls,
    pub moving_on: bool,
    began: Option<Instant>,
}
impl Default for Glow {
    fn default() -> Self {
        Self { setting: Setting::of(&PLAYED_KEYS), keys: Keys::default(), on: false, by: 0, moving: Setting::of(&MOVED_CONTROLS), controls: Controls::default(), moving_on: false, began: None }
    }
}
impl Glow {
    /// On or off whatever the computer keeps, for the tests.
    pub fn fixed(on: bool, moving_on: bool) -> Self {
        let fixed = |what, on| Setting { here: Some(on), ..Setting::of(what) };
        Self { setting: fixed(&PLAYED_KEYS, on), on, moving: fixed(&MOVED_CONTROLS, moving_on), moving_on, ..Default::default() }
    }
    fn now(&mut self) -> f64 {
        let began = *self.began.get_or_insert_with(Instant::now);
        let now = env::var(CLOCK).ok().and_then(|t| t.parse().ok()).filter(|t: &f64| t.is_finite());
        now.unwrap_or_else(|| began.elapsed().as_secs_f64())
    }
    /// `home`: the panel's own lowest and highest key, if they may stand in another octave just now.
    pub fn look(&mut self, played: impl FnOnce() -> Played, home: Option<(u8, u8)>) {
        let was = std::mem::replace(&mut self.on, self.setting.on());
        if !self.on {
            if was { (self.keys, self.by) = (Keys::default(), 0) }
            return;
        }
        let now = self.now();
        self.keys.play(&played(), now);
        if let Some(home) = home {
            self.by = env::var(PART).ok().and_then(|t| part(&t)).map_or_else(|| self.keys.octave(home, self.by), |p| octave_for(home, p));
        }
    }
    /// Gives how long until a light changes by itself.
    pub fn watch(&mut self, values: impl Iterator<Item = f32>, loads: u32) -> Option<f64> {
        self.moving_on = self.moving.on();
        if !self.moving_on {
            self.forget();
            return None;
        }
        let now = self.now();
        self.controls.look(values, loads, now);
        self.controls.wait()
    }
    /// The controls are out of sight: what they do until they are back isn't shown.
    pub fn forget(&mut self) { self.controls = Controls::default() }
    /// Changes when anything that is drawn does.
    pub fn digest(&self, now: &mut Vec<u32>) {
        now.extend([self.on as u32 | (self.moving_on as u32) << 1, self.by as u32]);
        if self.on { self.keys.digest(now) }
        if self.moving_on { self.controls.digest(now) }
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

    /// A synth with 37 keys from C3, as most here have them.
    const HOME: (u8, u8) = (48, 84);
    /// Plays these, each for its length, and gives where the keys stood after each.
    fn octaves_for(part: &[(u8, f64)]) -> Vec<i8> {
        let (mut h, mut k, mut t, mut by) = (Hands::new(), Keys::default(), 0.0, 0);
        part.iter().map(|(n, long)| {
            h.on(*n, 1.0);
            h.seen(&mut k, t);
            by = k.octave(HOME, by);
            let on = standing(HOME, by);
            assert!((on.0..=on.1).contains(&(*n as i32)) || [k.beyond(on.1 as u8, true), k.beyond(on.0 as u8, false)].iter().flatten().any(|b| b.0 == *n), "{n} shows nowhere");
            h.off(*n);
            h.seen(&mut k, t + 0.9 * long);
            t += long;
            by
        }).collect()
    }

    #[test]
    fn the_keys_move_for_a_note_that_is_not_there_and_otherwise_stay() {
        assert_eq!(octaves_for(&[(48, 0.5), (84, 0.5), (60, 0.5)]), [0, 0, 0], "all there");
        // a tune that is mostly above the keys: once up, and there it stays
        let tune: Vec<(u8, f64)> = [(61, 0.4), (86, 0.5), (85, 2.0)].repeat(8);
        let by = octaves_for(&tune);
        assert!(by[0] == 0 && by[1..].iter().all(|b| *b == 1), "{by:?}");
        // wider than the keys, again and again: they don't jump to and fro, and the ends say what plays there
        let by = octaves_for(&[(40, 0.3), (99, 0.3)].repeat(8));
        assert!(by.windows(2).all(|w| w[0] == w[1]), "{by:?}");
        // the next part, much later, moves them again, and no farther than it has to
        assert_eq!(octaves_for(&[(96, 9.0), (47, 9.0), (36, 9.0), (24, 9.0), (84, 9.0)]), [1, -1, -1, -2, 0]);
        // no octave has 127, which is then told at the end
        assert_eq!(octaves_for(&[(127, 9.0), (0, 9.0)]), [0, -4]);
    }

    #[test]
    fn after_a_silence_the_keys_are_where_they_belong() {
        let (mut h, mut k) = (Hands::new(), Keys::default());
        h.on(96, 1.0);
        for t in [0.0, 30.0] { h.seen(&mut k, t); assert_eq!(k.octave(HOME, 1), 1, "a held note is no silence") }
        h.off(96);
        for (t, by) in [(30.1, 1), (39.0, 1), (40.5, 0)] { h.seen(&mut k, t); assert_eq!(k.octave(HOME, 1), by, "{t}") }
        // a key they have keeps them where they are
        h.on(60, 1.0);
        h.seen(&mut k, 41.0);
        assert_eq!(k.octave(HOME, 1), 1);
    }

    #[test]
    fn a_film_says_which_notes_it_plays() {
        assert_eq!(["61-86", " 36 - 40", "60-60", "60-200", "70-60", "", "x-3"].map(part), [Some((61, 86)), Some((36, 40)), Some((60, 60)), None, None, None, None]);
        // the least that shows it all, else what shows the most of it
        for (p, by) in [((61, 86), 1), ((60, 72), 0), ((36, 40), -1), ((30, 110), 0), ((88, 99), 2), ((120, 127), 3)] { assert_eq!(octave_for(HOME, p), by, "{p:?}") }
    }

    /// What a window sees of its controls.
    struct Panel(Vec<f32>, u32, Controls);
    impl Panel {
        fn new() -> Self {
            let mut p = Self(vec![0.5; 40], 0, Controls::default());
            p.at(0.0);
            p
        }
        fn at(&mut self, t: f64) { self.2.look(self.0.iter().copied(), self.1, t) }
        fn lit(&self) -> Vec<usize> { (0..40).filter(|i| self.2.light(*i) > 0.0).collect() }
    }

    #[test]
    fn a_control_that_moves_lights_at_once_and_fades_when_it_has_stopped() {
        let mut p = Panel::new();
        assert!(!p.2.any() && p.2.wait().is_none());
        p.0[3] = 0.6;
        p.at(1.0);
        assert!(p.lit() == [3] && p.2.light(3) >= AT_ONCE);
        // moved all the time, at any rate, its light is steady
        for i in 1..=196 {
            p.0[3] = 0.6 + 0.3 * (i as f32 * 0.4).sin();
            if i % 7 == 0 { p.at(1.0 + i as f64 / 60.0) }
            if i > 14 { assert_eq!(p.2.light(3), 1.0, "look {i}") }
        }
        let stop = 1.0 + 196.0 / 60.0;
        p.at(stop + 0.4);
        assert!(p.2.light(3) == 1.0 && p.2.wait().is_some_and(|w| (0.04..0.06).contains(&w)), "it looks again when the light goes: {:?}", p.2.wait());
        let fade = [0.5, 0.7, 0.9, 1.04, 1.06].map(|t| { p.at(stop + t); p.2.light(3) });
        assert!(fade.windows(2).all(|w| w[1] < w[0]) && fade[3] > 0.0 && fade[4] == 0.0 && !p.2.any(), "{fade:?}");
        // and comes back from where it was
        p.0[3] = 0.1;
        p.at(10.0);
        p.at(10.7);
        let was = p.2.light(3);
        p.0[3] = 0.2;
        p.at(10.71);
        assert!(was > AT_ONCE && (p.2.light(3) - was).abs() < 0.03, "{was} to {}", p.2.light(3));
    }

    #[test]
    fn what_was_loaded_or_was_there_before_does_not_light() {
        let mut p = Panel::new();
        // a patch that changes little, heard of before its values come, and after
        for first in [true, false] {
            let t = p.2.now + 5.0;
            if first { p.1 += 1; p.at(t) }
            p.0[5] = 1.0 - p.0[5] * 0.9;
            p.at(t + 0.03);
            p.0[6] = 1.0 - p.0[6] * 0.9;
            if !first { p.1 += 1 }
            p.at(t + 0.06);
            assert!(p.lit().is_empty(), "{first}: {:?}", p.lit());
            p.at(t + 1.0);
            p.0[7] = 1.0 - p.0[7] * 0.9;
            p.at(t + 1.1);
            assert_eq!(p.lit(), [7], "a hand after it does");
        }
        // what was moving before it goes on
        p.1 += 1;
        p.at(p.2.now + 0.3);
        assert_eq!(p.lit(), [7]);
        // a project, which nobody tells of
        let t = p.2.now + 5.0;
        for v in &mut p.0 { *v = 0.9 * *v }
        p.at(t);
        assert!(p.lit().is_empty());
        // ten hands do light
        for v in &mut p.0[..10] { *v = 0.9 * *v }
        p.at(t + 1.0);
        assert_eq!(p.lit().len(), 10);
        // the film starts again
        p.at(1.0);
        assert!(p.lit().is_empty());
    }

    #[test]
    fn many_controls_that_go_on_moving_are_automation() {
        let mut p = Panel::new();
        for i in 0..60 {
            let t = 1.0 + i as f64 / 60.0;
            // a hand joins them
            for v in &mut p.0[..if i < 20 { 14 } else { 15 }] { *v += 0.004 }
            p.at(t);
            if i < 11 { assert!(p.lit().is_empty(), "as if loaded: {t}") }
            if i == 18 { assert_eq!(p.lit().len(), 14, "{t}") }
            if i >= 20 { assert_eq!(p.lit().len(), 15, "{t}") }
        }
    }

    #[test]
    fn a_load_does_not_light_what_was_fading() {
        let mut p = Panel::new();
        p.0[3] = 0.6;
        p.at(1.0);
        p.at(1.8);
        let was = p.2.light(3);
        (p.0[3], p.0[4], p.1) = (0.1, 0.1, 1);
        for (t, less) in [(1.82, 1.0), (1.9, 0.85)] {
            p.at(t);
            assert!(p.lit() == [3] && p.2.light(3) < less * was, "it goes on fading: {was} to {}", p.2.light(3));
        }
        p.at(2.1);
        assert!(p.lit().is_empty());
    }

    #[test]
    fn a_step_too_small_to_see_is_none_until_they_add_up() {
        let mut p = Panel::new();
        for i in 1..20 {
            p.0[0] += 0.00011;
            p.at(2.0 * i as f64);
            assert_eq!(p.lit().is_empty(), i % 5 != 0, "step {i}");
        }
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
        let set = |v: &str| unsafe { env::set_var(PLAYED_KEYS.force, v) };
        set("");
        assert!(!Setting::of(&PLAYED_KEYS).on(), "off until it is turned on");
        let mut a = Setting::of(&PLAYED_KEYS);
        a.set(true);
        assert!(a.on() && Setting::of(&PLAYED_KEYS).on(), "the next window, and the next start");
        set("0");
        assert!(!Setting::of(&PLAYED_KEYS).on());
        let mut film = Setting::of(&PLAYED_KEYS);
        film.set(true);
        assert!(film.on());
        set("1");
        film.set(false);
        set("");
        assert!(Setting::of(&PLAYED_KEYS).on(), "what is forced is not kept");
        a.set(false);
        assert!(!Setting::of(&PLAYED_KEYS).on());
        Setting::of(&MOVED_CONTROLS).set(true);
        assert!(Setting::of(&MOVED_CONTROLS).on() && !Setting::of(&PLAYED_KEYS).on(), "each has its own");
        fs::remove_dir_all(&dir).unwrap();
        // a place that can't be written: it holds for this window
        fs::write(&dir, "").unwrap();
        a.set(true);
        a.looked = None;
        assert!(a.on() && !Setting::of(&PLAYED_KEYS).on());
        fs::remove_file(&dir).unwrap();
    }
}
