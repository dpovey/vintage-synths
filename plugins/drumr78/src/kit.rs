//! Drum-R78's fourteen voices, each a circuit solved from its parts, on the bus that leads them into one amplifier and out at two jacks. All in volts and amperes, as in the machine.

mod amp;
mod bells;
mod code;
mod drawn;
mod gates;
mod noise;
mod scrape;
mod struck;
mod swell;
mod tones;

use amp::Amp;
use bells::{Bells, Squares};
use drawn::{BUS, DOWN, SUPPLY};
use gates::{Jingles, Opens};
use scrape::Scrape;
use struck::Struck;
use swell::Swell;
use synth_dsp::copies::{self, COPIES, Gone, Pace, Ring};
use tones::{Hats, SLIDER, Sounds};

pub const DRUMS: usize = 14;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drum { Bass, Snare, Rim, Hat, Cymbal, Maracas, Claves, Bell, HighBongo, LowBongo, Conga, Tambourine, Guiro, Metal }
impl Drum {
    pub const ALL: [Self; DRUMS] = {
        use Drum::*;
        [Bass, Snare, Rim, Hat, Cymbal, Maracas, Claves, Bell, HighBongo, LowBongo, Conga, Tambourine, Guiro, Metal]
    };
}

/// Where the knobs, sliders and switches are; 0..1 of their travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    /// 0 is only bass drum, 1 only hi-hat, cymbal and maracas, beside all others.
    pub balance: f32,
    pub tambourine: f32,
    pub guiro: f32,
    pub metal: f32,
    pub accent: f32,
    pub volume: f32,
}
pub const KNOBS: usize = 6;
impl Panel {
    pub fn knobs(&self) -> [f32; KNOBS] { [self.balance, self.tambourine, self.guiro, self.metal, self.accent, self.volume] }
}
/// FADE IN and FADE OUT, off, short or long, and whether the gate that they move is up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fades { pub up: bool, pub each: [usize; 2] }
impl Default for Fades { fn default() -> Self { Self { up: true, each: [0; 2] } } }

/// What sleeps and wakes together: hi-hat, cymbal and maracas share their sound.
const GROUPS: usize = 12;
const HATS: usize = 3;
const fn group(d: Drum) -> usize {
    match d { Drum::Bass => 0, Drum::Snare => 1, Drum::Rim => 2, Drum::Hat | Drum::Cymbal | Drum::Maracas => HATS, d => d as usize - 2 }
}
const SNARE: usize = group(Drum::Snare);
const BELL: usize = group(Drum::Bell);
const JINGLES: usize = group(Drum::Tambourine);
const GUIRO: usize = group(Drum::Guiro);
const METAL: usize = group(Drum::Metal);

#[derive(Clone, Copy)]
struct Life { ring: Ring, quiet: u32 }
const STILL: Life = Life { ring: Ring::STILL, quiet: 0 };
/// A group rests after this long below these amperes into the bus, which are far below a ten thousandth of a volt at the jacks.
const QUIET_A: f64 = 3e-10;
const QUIET_S: f64 = 0.08;
/// The same for the amplifier, in volts at the jacks, when all rest.
const QUIET_V: f64 = 1e-5;
/// Every voice's circuits once: strokes of one loudness go here, and of one way out.
#[derive(Clone)]
struct Copy {
    skins: [Struck; 4],
    body: Struck,
    claves: Struck,
    rim: Struck,
    hats: Hats,
    /// Hi-hat, cymbal, maracas, snare, cow bell, metallic beat.
    gates: [Opens; 6],
    jingle_gate: Jingles,
    snare: Sounds,
    jingles: Sounds,
    guiro: Sounds,
    bell: Sounds,
    metal: Sounds,
    scrape: Scrape,
    /// How long each trigger still lasts. The tambourine's is the loud one's, then `soft`; the guiro scrapes fast where `fast` says so.
    left: [f64; DRUMS],
    soft: f64,
    fast: bool,
    life: [Life; GROUPS],
}
/// What all copies share in a sample: the seconds that it lasts, what sounds, and the siemens and shares that the knobs make.
struct Shared { dt: f64, hiss: [f64; 4], bells: f64, squares: f64, to_hats: f64, metal: f64, tambourine: f64, guiro: f64 }
impl Copy {
    fn new(sr: f64) -> Self {
        use {gates::Kind as G, tones::Kind as T};
        Self {
            skins: std::array::from_fn(|i| Struck::skin(sr, i)), body: Struck::body(sr), claves: Struck::claves(sr), rim: Struck::rim(sr), hats: Hats::new(sr),
            gates: [G::Hat, G::Cymbal, G::Maracas, G::Snare, G::Bell, G::Metal].map(|k| Opens::new(sr, k)), jingle_gate: Jingles::new(sr),
            snare: Sounds::new(sr, T::Snare), jingles: Sounds::new(sr, T::Jingles), guiro: Sounds::new(sr, T::Scrape), bell: Sounds::new(sr, T::Bell), metal: Sounds::new(sr, T::Metal),
            scrape: Scrape::new(sr), left: [0.0; DRUMS], soft: 0.0, fast: false, life: [STILL; GROUPS],
        }
    }
    fn awake(&self, g: usize) -> bool { self.life[g].ring.awake }
    /// Each group's current into the bus, the bass drum's volts in the first place, added to those of its way out.
    #[inline]
    fn next(&mut self, s: &Shared, pace: &Pace, settled: u32, sums: &mut [[f64; GROUPS]; 2]) {
        let dt = s.dt;
        let mut on = |left: &mut f64| { let on = *left > 0.5 * dt; *left = (*left - dt).max(0.0); on };
        let pins: [bool; DRUMS] = self.left.each_mut().map(&mut on);
        let soft = on(&mut self.soft);
        let pin = |d: Drum| if pins[d as usize] { DOWN } else { SUPPLY };
        let mut bus = [0.0; GROUPS];
        // for those with a transistor that shuts; of the rest the current says it
        let mut sounds = [false; GROUPS];
        let awake = self.life.map(|l| l.ring.awake);
        for (i, d) in [Drum::Bass, Drum::HighBongo, Drum::LowBongo, Drum::Conga].into_iter().enumerate() { if awake[group(d)] { bus[group(d)] = self.skins[i].next(pin(d)) } }
        if awake[SNARE] {
            let d = Drum::Snare;
            let [opens, _] = self.gates[3].next(pin(d), self.snare.goes());
            let struck = self.body.next(pin(d));
            sounds[SNARE] = self.snare.open(self.life[SNARE].ring.sooner()) || struck.abs() > QUIET_A;
            bus[SNARE] = struck + self.snare.next(opens, s.hiss[1]);
        }
        if awake[group(Drum::Claves)] { bus[group(Drum::Claves)] = self.claves.next(pin(Drum::Claves)) }
        if awake[group(Drum::Rim)] { bus[group(Drum::Rim)] = self.rim.next(pin(Drum::Rim)) }
        if awake[HATS] {
            let goes = self.hats.goes();
            let [[hat, _], [short, long], [maracas, _]] = std::array::from_fn(|i| self.gates[i].next(pin(GATED[i]), goes));
            bus[HATS] = self.hats.next([hat, short, long, maracas], s.hiss[0], s.to_hats);
            sounds[HATS] = self.hats.open(self.life[HATS].ring.sooner());
        }
        if awake[BELL] {
            let [opens, _] = self.gates[4].next(pin(Drum::Bell), self.bell.goes());
            bus[BELL] = self.bell.next(opens, s.bells);
            sounds[BELL] = self.bell.open(self.life[BELL].ring.sooner());
        }
        if awake[METAL] {
            let [opens, _] = self.gates[5].next(pin(Drum::Metal), self.metal.goes());
            bus[METAL] = s.metal * self.metal.next(opens, s.squares);
            sounds[METAL] = self.metal.open(self.life[METAL].ring.sooner());
        }
        if awake[JINGLES] {
            let opens = self.jingle_gate.next([pin(Drum::Tambourine), if soft { DOWN } else { SUPPLY }], self.jingles.goes());
            bus[JINGLES] = s.tambourine * self.jingles.next(opens, s.hiss[2]);
            sounds[JINGLES] = self.jingles.open(self.life[JINGLES].ring.sooner());
        }
        if awake[GUIRO] {
            let [opens, foot] = self.scrape.next(pins[Drum::Guiro as usize], self.fast);
            self.guiro.stand(foot);
            bus[GUIRO] = s.guiro * self.guiro.next(opens, s.hiss[3]);
            sounds[GUIRO] = self.guiro.open(self.life[GUIRO].ring.sooner());
        }
        for g in 0..GROUPS {
            let l = &mut self.life[g];
            if !l.ring.awake { continue }
            let y = l.ring.heard(bus[g], pace);
            sums[l.ring.way][g] += y;
            let gated = matches!(g, SNARE | HATS | BELL | METAL | JINGLES | GUIRO);
            let struck = soft && g == JINGLES || Drum::ALL.iter().any(|d| group(*d) == g && pins[*d as usize]);
            l.quiet = if struck || sounds[g] || !gated && (if g == 0 { y / BASS_OHMS } else { y }).abs() > QUIET_A { 0 } else { l.quiet + 1 };
            if l.ring.ended() || l.quiet > settled { self.rest(g) }
        }
    }
    /// One group as when it was switched on, for when it has fallen silent.
    fn rest(&mut self, g: usize) {
        self.life[g] = STILL;
        for d in Drum::ALL { if group(d) == g { self.left[d as usize] = 0.0 } }
        for (i, d) in [Drum::Bass, Drum::HighBongo, Drum::LowBongo, Drum::Conga].into_iter().enumerate() { if group(d) == g { self.skins[i].settle() } }
        for (i, d) in GATED.into_iter().enumerate() { if group(d) == g { self.gates[i].settle() } }
        match g {
            SNARE => { self.body.settle(); self.snare.settle() }
            HATS => self.hats.settle(),
            BELL => self.bell.settle(),
            METAL => self.metal.settle(),
            JINGLES => { self.soft = 0.0; self.jingle_gate.settle(); self.jingles.settle() }
            GUIRO => { self.scrape.settle(); self.guiro.settle() }
            _ if g == group(Drum::Claves) => self.claves.settle(),
            _ if g == group(Drum::Rim) => self.rim.settle(),
            _ => {}
        }
    }
}
/// The bass drum's volts go through two resistors.
const BASS_OHMS: f64 = 45e3;

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    settled: u32,
    pace: Pace,
    hiss: noise::Hiss,
    copies: Box<[Copy]>,
    /// What had to give way, in each way out: the bass drum's volts, and the others' amperes.
    gone: [[Gone; 2]; 2],
    bells: Bells,
    squares: Squares,
    /// Two amplifiers, where the original has one: what the rhythm strikes goes through the first and its fades. What a key strikes while that isn't open goes through the second, which always is.
    ways: Box<[Way; 2]>,
    /// How long the accent's trigger still lasts.
    accent: [f64; 2],
    /// Volts in place of the noise, the bells and the squares.
    #[cfg(test)]
    tone: Option<f64>,
}
#[derive(Clone)]
struct Way { amp: Amp, swell: Swell, awake: bool, quiet: u32 }
impl Way {
    fn new(sr: f64) -> Self { Self { amp: Amp::new(sr), swell: Swell::new(sr), awake: false, quiet: 0 } }
    fn hush(&mut self) {
        self.amp.settle();
        self.awake = false;
    }
}
/// Which gate is whose.
const GATED: [Drum; 6] = [Drum::Hat, Drum::Cymbal, Drum::Maracas, Drum::Snare, Drum::Bell, Drum::Metal];
impl Kit {
    pub fn new(sr: f32) -> Self {
        let sr = sr as f64;
        Self {
            dt: 1.0 / sr, settled: (QUIET_S * sr) as u32, pace: Pace::new(sr), hiss: noise::Hiss::new(sr), copies: vec![Copy::new(sr); COPIES].into_boxed_slice(), gone: Default::default(),
            bells: Bells::new(sr), squares: Squares::new(sr), ways: Box::new(std::array::from_fn(|_| Way::new(sr))), accent: [0.0; 2],
            #[cfg(test)]
            tone: None,
        }
    }
    /// A trigger that lasts so many seconds. `second`: the tambourine's soft stroke, and the guiro's fast scrape. `loud`: 1 as the original plays it. `past`: past the fades.
    pub fn hit(&mut self, d: Drum, second: bool, seconds: f64, loud: f32, past: bool) {
        let (i, g) = (d as usize, group(d));
        let (to, gone) = copies::take(&mut self.copies, |c| &mut c.life[g].ring, loud as f64, past as usize);
        let c = &mut self.copies[to];
        if let Some((last, way)) = gone {
            // without a step, and the stroke sounds at once
            self.gone[way][(g > 0) as usize].add(last);
            let ring = c.life[g].ring;
            c.rest(g);
            c.life[g].ring = ring;
        }
        c.life[g].quiet = 0;
        if let Some(gate) = GATED.iter().position(|g| *g == d) { c.gates[gate].strike() }
        if d == Drum::Guiro { c.fast = second }
        if d == Drum::Tambourine { c.jingle_gate.strike() }
        if d == Drum::Tambourine && second { c.soft = seconds } else { c.left[i] = seconds }
        let way = &mut self.ways[past as usize];
        (way.awake, way.quiet) = (true, 0);
    }
    /// The accent's trigger, for all that sounds there.
    pub fn accent(&mut self, seconds: f64, past: bool) { self.accent[past as usize] = seconds }
    /// The fades have nothing more to bring up.
    pub fn full(&self) -> bool { self.ways[0].swell.full() }
    /// They have gone down so far that nothing is heard.
    pub fn faded(&self) -> bool { self.ways[0].swell.silent() }
    /// Shut at once, for a rhythm that fades in. What still sounds goes on past it: as it is, if the second amplifier is free to change places with the first.
    pub fn shut(&mut self) {
        if !self.ways[1].awake {
            self.ways.swap(0, 1);
            self.accent.swap(0, 1);
        }
        for r in self.copies.iter_mut().flat_map(|c| &mut c.life).map(|l| &mut l.ring).filter(|r| r.awake) { (r.way, self.ways[1].awake) = (1, true) }
        let gone = std::mem::take(&mut self.gone[0]);
        for (to, from) in self.gone[1].iter_mut().zip(gone) { to.join(from) }
        self.ways[1].swell.set(true);
        self.ways[0].swell.set(false);
        self.ways[0].hush();
    }
    /// Open at once. What had faded is gone.
    pub fn open(&mut self) {
        for c in &mut self.copies { for g in 0..GROUPS { if c.awake(g) && c.life[g].ring.way == 0 { c.rest(g) } } }
        self.gone[0] = Default::default();
        self.ways[0].swell.set(true);
        self.ways[0].hush();
    }
    /// Ends all that sounds, within a few milliseconds.
    pub fn silence(&mut self) { for l in self.copies.iter_mut().flat_map(|c| &mut c.life) { l.ring.end() } }
    #[cfg(test)]
    pub fn awake(&self) -> bool { self.ways.iter().any(|w| w.awake) }
    /// One sample at the jacks, LOW and HIGH.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS], fades: Fades) -> [f32; 2] {
        let [slider, tambourine, guiro, metal, accent, volume] = k.map(|k| k.clamp(0.0, 1.0) as f64);
        let dt = self.dt;
        let accented = self.accent.each_mut().map(|left| { let on = *left > 0.5 * dt; *left = (*left - dt).max(0.0); on });
        let ohms = [swell::IN[fades.each[0].min(2)], swell::OUT[fades.each[1].min(2)]];
        let [first, second] = &mut *self.ways;
        let gains = [first.swell.next(accented[0], accent, fades.up, ohms, first.awake), if second.awake || accented[1] { second.swell.next(accented[1], accent, true, ohms, true) } else { 0.0 }];
        if !(first.awake || second.awake) { return [0.0; 2] }
        let [to_bass, to_hats] = amp::balance(slider);
        let on = |g: usize| self.copies.iter().any(|c| c.awake(g));
        #[allow(unused_mut)]
        let (mut hiss, mut bells, mut squares) = (self.hiss.next(), if on(BELL) { self.bells.next() } else { 0.0 }, if on(METAL) { self.squares.next() } else { 0.0 });
        #[cfg(test)]
        if let Some(x) = self.tone { (hiss, bells, squares) = ([x; 4], x, x) }
        // a slider is a divider for the small current that a voice's last capacitor lets through
        let share = |at: f64| SLIDER * at / (SLIDER * at + 33e3 + BUS);
        let shared = Shared { dt, hiss, bells, squares, to_hats, metal: share(metal), tambourine: share(tambourine), guiro: share(guiro) };
        // of each way out, by groups
        let mut all = [[0.0; GROUPS]; 2];
        for c in &mut self.copies { if c.life.iter().any(|l| l.ring.awake) { c.next(&shared, &self.pace, self.settled, &mut all) } }
        let (mut out, volume) = ([0.0; 2], amp::volume(volume));
        for (i, way) in self.ways.iter_mut().enumerate() {
            if !way.awake { continue }
            let [bass, sum] = self.gone[i].each_mut().map(|g| g.next(&self.pace));
            let y = way.amp.next(all[i][0] + bass, all[i][1..].iter().sum::<f64>() + sum, gains[i], to_bass, volume);
            let sounds = self.copies.iter().flat_map(|c| &c.life).any(|l| l.ring.awake && l.ring.way == i);
            way.quiet = if y[0].abs() < QUIET_V && !sounds { way.quiet + 1 } else { 0 };
            if way.quiet > self.settled {
                way.hush();
                // nobody asks the second one's until the next key
                if i == 1 { way.swell.settle() }
            }
            for (sum, y) in out.iter_mut().zip(y) { *sum += y as f32 }
        }
        out
    }
    fn hush(&mut self) {
        for c in &mut self.copies { for g in 0..GROUPS { if c.awake(g) { c.rest(g) } } }
        self.gone = Default::default();
        for w in self.ways.iter_mut() { w.hush() }
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for c in &mut self.copies { for g in 0..GROUPS { c.rest(g) }; c.fast = false }
        self.hush();
        for w in self.ways.iter_mut() { w.swell.settle() }
        self.hiss.renew();
        self.bells.renew();
        self.squares.renew();
        self.accent = [0.0; 2];
    }
    /// Without taking memory, unlike `missed`.
    #[cfg(test)]
    pub fn any_missed(&self) -> bool {
        self.copies.iter().any(|c| c.skins.iter().chain([&c.body, &c.claves, &c.rim]).any(|s| s.missed() > 0) || c.gates.iter().any(|g| g.missed() > 0)
            || c.hats.missed() + c.jingle_gate.missed() + c.snare.missed() + c.jingles.missed() + c.guiro.missed() + c.bell.missed() + c.metal.missed() + c.scrape.missed() > 0)
            || self.bells.missed() + self.ways.iter().map(|w| w.amp.missed() + w.swell.missed()).sum::<usize>() > 0
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> Vec<(&'static str, usize)> {
        let mut all = vec![("bells", self.bells.missed()), ("amps", self.ways.iter().map(|w| w.amp.missed()).sum()), ("swells", self.ways.iter().map(|w| w.swell.missed()).sum())];
        for c in &self.copies {
            all.extend([("body", c.body.missed()), ("claves", c.claves.missed()), ("rim", c.rim.missed()), ("hats", c.hats.missed()), ("jingle gate", c.jingle_gate.missed()), ("snare", c.snare.missed()),
                ("jingles", c.jingles.missed()), ("guiro", c.guiro.missed()), ("bell", c.bell.missed()), ("metal", c.metal.missed()), ("scrape", c.scrape.missed())]);
            all.extend(c.skins.iter().map(|s| ("skin", s.missed())));
            all.extend(c.gates.iter().map(|g| ("gate", g.missed())));
        }
        all.retain(|m| m.1 > 0);
        all
    }
}

#[cfg(test)]
mod tests;
