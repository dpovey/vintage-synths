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
const HATTED: [Drum; 3] = [Drum::Hat, Drum::Cymbal, Drum::Maracas];
const fn group(d: Drum) -> usize {
    match d { Drum::Bass => 0, Drum::Snare => 1, Drum::Rim => 2, Drum::Hat | Drum::Cymbal | Drum::Maracas => HATS, d => d as usize - 2 }
}
const SNARE: usize = group(Drum::Snare);
const BELL: usize = group(Drum::Bell);
const JINGLES: usize = group(Drum::Tambourine);
const GUIRO: usize = group(Drum::Guiro);
const METAL: usize = group(Drum::Metal);

#[derive(Clone, Copy)]
struct Life { awake: bool, quiet: u32 }
/// A group rests after this long below these amperes into the bus, which are far below a ten thousandth of a volt at the jacks.
const QUIET_A: f64 = 3e-10;
const QUIET_S: f64 = 0.08;
/// The same for the amplifier, in volts at the jacks, when all rest.
const QUIET_V: f64 = 1e-5;
/// How fast a voice's loudness follows a softer or harder stroke.
const TURN_S: f64 = 0.001;
/// Its share of a stroke when it has been told to end and has.
const ENDED: f64 = 1e-4;
/// How loud hi-hat, cymbal and maracas are together, when each has its own loudness: for each the amperes with which it opens the transistor that they share, and that loudness. A softer one adds
/// only what a louder one leaves it to add, since the transistor soon gives all it can: so a soft stroke takes nothing from what still sounds.
fn shared(mut of: [(f64, f64); 3]) -> f64 {
    if of[0].1 == of[1].1 && of[1].1 == of[2].1 { return of[0].1 }
    of.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
    let sums = [of[0].0, of[0].0 + of[1].0, of[0].0 + of[1].0 + of[2].0].map(tones::through);
    ((of[0].1 - of[1].1) * sums[0] + (of[1].1 - of[2].1) * sums[1]) / sums[2].max(1e-200) + of[2].1
}

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    settled: u32,
    turn: f64,
    hiss: noise::Hiss,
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
    bells: Bells,
    squares: Squares,
    /// Two amplifiers, where the original has one: what the rhythm strikes goes through the first and its fades. What a key strikes while that isn't open goes through the second, which always is.
    ways: Box<[Way; 2]>,
    past: [bool; DRUMS],
    /// How long each trigger still lasts, and the accent's. The tambourine's is the loud one's, then `soft`; the guiro scrapes fast where `fast` says so.
    left: [f64; DRUMS],
    soft: f64,
    fast: bool,
    accent: [f64; 2],
    goal: [f64; DRUMS],
    loud: [f64; DRUMS],
    life: [Life; GROUPS],
    /// Amperes with which hi-hat, cymbal and maracas each open their transistor.
    parts: [f64; 3],
    /// Which of them were struck since all were silent. The others' charge only follows that transistor's base.
    joined: [bool; 3],
    /// How loud the loudest of them has been since then.
    most: f64,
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
        use {gates::Kind as G, tones::Kind as T};
        Self {
            dt: 1.0 / sr, settled: (QUIET_S * sr) as u32, turn: 1.0 - (-1.0 / (TURN_S * sr)).exp(),
            hiss: noise::Hiss::new(sr), skins: std::array::from_fn(|i| Struck::skin(sr, i)), body: Struck::body(sr), claves: Struck::claves(sr), rim: Struck::rim(sr), hats: Hats::new(sr),
            gates: [G::Hat, G::Cymbal, G::Maracas, G::Snare, G::Bell, G::Metal].map(|k| Opens::new(sr, k)), jingle_gate: Jingles::new(sr),
            snare: Sounds::new(sr, T::Snare), jingles: Sounds::new(sr, T::Jingles), guiro: Sounds::new(sr, T::Scrape), bell: Sounds::new(sr, T::Bell), metal: Sounds::new(sr, T::Metal),
            scrape: Scrape::new(sr), bells: Bells::new(sr), squares: Squares::new(sr), ways: Box::new(std::array::from_fn(|_| Way::new(sr))), past: [false; DRUMS],
            left: [0.0; DRUMS], soft: 0.0, fast: false, accent: [0.0; 2], goal: [1.0; DRUMS], loud: [1.0; DRUMS],
            life: [Life { awake: false, quiet: 0 }; GROUPS], parts: [0.0; 3], joined: [false; 3], most: 0.0,
            #[cfg(test)]
            tone: None,
        }
    }
    /// A trigger that lasts so many seconds. `second`: the tambourine's soft stroke, and the guiro's fast scrape. `loud`: 1 as the original plays it. `past`: past the fades.
    pub fn hit(&mut self, d: Drum, second: bool, seconds: f64, loud: f32, past: bool) {
        let i = d as usize;
        // what has been told to end is over when the next stroke comes, or that would begin as softly as the other ends
        if self.life[group(d)].awake && Drum::ALL.iter().all(|o| group(*o) != group(d) || self.goal[*o as usize] == 0.0) { self.rest(group(d)) }
        let life = &mut self.life[group(d)];
        // what is no longer heard has the new loudness at once; among those that share their sound that may be while another goes on
        let hatted = HATTED.iter().position(|h| *h == d);
        if !life.awake || hatted.is_some_and(|h| self.parts[h] < 1e-6) { self.loud[i] = loud as f64 }
        if let Some(h) = hatted { self.joined[h] = true }
        *life = Life { awake: true, quiet: 0 };
        self.goal[i] = loud as f64;
        if let Some(gate) = GATED.iter().position(|g| *g == d) { self.gates[gate].strike() }
        if d == Drum::Guiro { self.fast = second }
        if d == Drum::Tambourine { self.jingle_gate.strike() }
        if d == Drum::Tambourine && second { self.soft = seconds } else { self.left[i] = seconds }
        self.past[i] = past;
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
        let sounds = self.life.map(|l| l.awake);
        for d in Drum::ALL { self.past[d as usize] |= sounds[group(d)] }
        self.ways[1].awake |= sounds.contains(&true);
        self.ways[1].swell.set(true);
        self.ways[0].swell.set(false);
        self.ways[0].hush();
    }
    /// Open at once. What had faded is gone.
    pub fn open(&mut self) {
        for g in 0..GROUPS { if self.life[g].awake && !Drum::ALL.iter().any(|d| group(*d) == g && self.past[*d as usize]) { self.rest(g) } }
        for i in 0..DRUMS { if !self.past[i] { (self.goal[i], self.loud[i]) = (0.0, 0.0) } }
        self.ways[0].swell.set(true);
        self.ways[0].hush();
    }
    /// Ends all that sounds, within a few milliseconds.
    pub fn silence(&mut self) { self.goal = [0.0; DRUMS] }
    #[cfg(test)]
    pub fn awake(&self) -> bool { self.ways.iter().any(|w| w.awake) }
    /// One sample at the jacks, LOW and HIGH.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS], fades: Fades) -> [f32; 2] {
        let [slider, tambourine, guiro, metal, accent, volume] = k.map(|k| k.clamp(0.0, 1.0) as f64);
        let dt = self.dt;
        let mut on = |left: &mut f64| { let on = *left > 0.5 * dt; *left = (*left - dt).max(0.0); on };
        let pins: [bool; DRUMS] = self.left.each_mut().map(&mut on);
        let (soft, accented) = (on(&mut self.soft), self.accent.each_mut().map(&mut on));
        let ohms = [swell::IN[fades.each[0].min(2)], swell::OUT[fades.each[1].min(2)]];
        let [first, second] = &mut *self.ways;
        let gains = [first.swell.next(accented[0], accent, fades.up, ohms, first.awake), if second.awake || accented[1] { second.swell.next(accented[1], accent, true, ohms, true) } else { 0.0 }];
        if !(first.awake || second.awake) { return [0.0; 2] }
        for (l, g) in self.loud.iter_mut().zip(&self.goal) { *l += (g - *l) * self.turn }
        let pin = |d: Drum| if pins[d as usize] { DOWN } else { SUPPLY };
        let loud = self.loud;
        let of = |d: Drum| loud[d as usize];
        let [to_bass, to_hats] = amp::balance(slider);
        #[allow(unused_mut)]
        let (mut hiss, mut bells, mut squares) = (self.hiss.next(), if self.life[BELL].awake { self.bells.next() } else { 0.0 }, if self.life[METAL].awake { self.squares.next() } else { 0.0 });
        #[cfg(test)]
        if let Some(x) = self.tone { (hiss, bells, squares) = ([x; 4], x, x) }
        let (mut bass, mut bus) = (0.0, [0.0; GROUPS]);
        // how much of each goes past the fades
        let mut past = [0.0; GROUPS];
        for d in Drum::ALL { if group(d) != HATS { past[group(d)] = self.past[d as usize] as u8 as f64 } }
        // for those with a transistor that shuts; of the rest the current says it
        let mut sounds = [false; GROUPS];
        let awake = self.life.map(|l| l.awake);
        for (i, d) in [Drum::Bass, Drum::HighBongo, Drum::LowBongo, Drum::Conga].into_iter().enumerate() {
            if !awake[group(d)] { continue }
            let y = of(d) * self.skins[i].next(pin(d));
            if i == 0 { bass = y } else { bus[group(d)] = y }
        }
        if awake[SNARE] {
            let d = Drum::Snare;
            let [opens, _] = self.gates[3].next(pin(d), self.snare.goes());
            let struck = self.body.next(pin(d));
            sounds[SNARE] = self.snare.open() || struck.abs() > QUIET_A;
            bus[SNARE] = of(d) * (struck + self.snare.next(opens, hiss[1]));
        }
        if awake[group(Drum::Claves)] { bus[group(Drum::Claves)] = of(Drum::Claves) * self.claves.next(pin(Drum::Claves)) }
        if awake[group(Drum::Rim)] { bus[group(Drum::Rim)] = of(Drum::Rim) * self.rim.next(pin(Drum::Rim)) }
        if awake[HATS] {
            let goes = self.hats.goes();
            let [[hat, _], [short, long], [maracas, _]] = std::array::from_fn(|i| self.gates[i].next(pin(GATED[i]), goes));
            // one that has run down stands at the 0.7 V of that transistor's base, and sends nothing
            let over = |volts: f64| (volts - 0.7).max(0.0);
            self.parts = [over(hat) / 1.5e6, over(short) / 470e3 + over(long) / 4.7e6, over(maracas) / 1e6];
            for (x, joined) in self.parts.iter_mut().zip(self.joined) { if !joined { *x = 0.0 } }
            let parts: [_; 3] = std::array::from_fn(|i| (self.parts[i], if self.joined[i] { of(HATTED[i]) } else { 0.0 }, self.past[HATTED[i] as usize]));
            // as loud as the loudest since they last were silent; those that are softer open the transistor less
            self.most = if HATTED.iter().all(|d| self.goal[*d as usize] == 0.0) { self.most * (1.0 - self.turn) } else { parts.iter().fold(self.most, |m, p| m.max(p.1)) };
            let [turned, apart] = [shared(parts.map(|(x, loud, _)| (x, loud))), shared(parts.map(|(x, loud, past)| (x, if past { loud } else { 0.0 })))];
            past[HATS] = if turned > 0.0 { (apart / turned).min(1.0) } else { 0.0 };
            let less = (turned < self.most).then(|| (self.parts.iter().sum(), turned / self.most));
            bus[HATS] = self.most * self.hats.next([hat, short, long, maracas], hiss[0], to_hats, less);
            sounds[HATS] = self.hats.open();
        }
        // a slider is a divider for the small current that a voice's last capacitor lets through
        let share = |at: f64| SLIDER * at / (SLIDER * at + 33e3 + BUS);
        if awake[BELL] {
            let [opens, _] = self.gates[4].next(pin(Drum::Bell), self.bell.goes());
            bus[BELL] = of(Drum::Bell) * self.bell.next(opens, bells);
            sounds[BELL] = self.bell.open();
        }
        if awake[METAL] {
            let [opens, _] = self.gates[5].next(pin(Drum::Metal), self.metal.goes());
            bus[METAL] = share(metal) * of(Drum::Metal) * self.metal.next(opens, squares);
            sounds[METAL] = self.metal.open();
        }
        if awake[JINGLES] {
            let opens = self.jingle_gate.next([pin(Drum::Tambourine), if soft { DOWN } else { SUPPLY }], self.jingles.goes());
            bus[JINGLES] = share(tambourine) * of(Drum::Tambourine) * self.jingles.next(opens, hiss[2]);
            sounds[JINGLES] = self.jingles.open();
        }
        if awake[GUIRO] {
            let [opens, foot] = self.scrape.next(pins[Drum::Guiro as usize], self.fast);
            self.guiro.stand(foot);
            bus[GUIRO] = share(guiro) * of(Drum::Guiro) * self.guiro.next(opens, hiss[3]);
            sounds[GUIRO] = self.guiro.open();
        }
        let all: f64 = bus.iter().sum();
        let over: f64 = bus.iter().zip(&past).map(|(y, p)| y * p).sum();
        let (sums, basses) = ([all - over, over], if past[0] > 0.0 { [0.0, bass] } else { [bass, 0.0] });
        // the bass drum's volts through its two resistors
        bus[0] = bass / 45e3;
        for g in 0..GROUPS {
            let l = &mut self.life[g];
            if !l.awake { continue }
            let gated = matches!(g, SNARE | HATS | BELL | METAL | JINGLES | GUIRO);
            l.quiet = if sounds[g] || !gated && bus[g].abs() > QUIET_A { 0 } else { l.quiet + 1 };
            let struck = soft && g == JINGLES || Drum::ALL.iter().any(|d| group(*d) == g && pins[*d as usize]);
            let ended = Drum::ALL.iter().all(|d| group(*d) != g || self.goal[*d as usize] == 0.0 && loud[*d as usize] < ENDED);
            if struck && !ended { l.quiet = 0 } else if ended || l.quiet > self.settled { self.rest(g) }
        }
        let (mut out, volume) = ([0.0; 2], amp::volume(volume));
        for (i, way) in self.ways.iter_mut().enumerate() {
            if !way.awake { continue }
            let y = way.amp.next(basses[i], sums[i], gains[i], to_bass, volume);
            let sounds = (0..GROUPS).any(|g| self.life[g].awake && (if i == 0 { 1.0 - past[g] } else { past[g] }) > 1e-3);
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
    /// One group as when it was switched on, for when it has fallen silent.
    fn rest(&mut self, g: usize) {
        self.life[g] = Life { awake: false, quiet: 0 };
        for d in Drum::ALL { if group(d) == g { self.left[d as usize] = 0.0 } }
        for (i, d) in [Drum::Bass, Drum::HighBongo, Drum::LowBongo, Drum::Conga].into_iter().enumerate() { if group(d) == g { self.skins[i].settle() } }
        for (i, d) in GATED.into_iter().enumerate() { if group(d) == g { self.gates[i].settle() } }
        match g {
            SNARE => { self.body.settle(); self.snare.settle() }
            HATS => { self.hats.settle(); (self.parts, self.joined, self.most) = ([0.0; 3], [false; 3], 0.0) }
            BELL => self.bell.settle(),
            METAL => self.metal.settle(),
            JINGLES => { self.soft = 0.0; self.jingle_gate.settle(); self.jingles.settle() }
            GUIRO => { self.scrape.settle(); self.guiro.settle() }
            _ if g == group(Drum::Claves) => self.claves.settle(),
            _ if g == group(Drum::Rim) => self.rim.settle(),
            _ => {}
        }
    }
    fn hush(&mut self) {
        for g in 0..GROUPS { if self.life[g].awake { self.rest(g) } }
        for w in self.ways.iter_mut() { w.hush() }
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for g in 0..GROUPS { self.rest(g) }
        self.hush();
        for w in self.ways.iter_mut() { w.swell.settle() }
        self.hiss.renew();
        self.bells.renew();
        self.squares.renew();
        (self.accent, self.fast, self.goal, self.loud, self.past) = ([0.0; 2], false, [1.0; DRUMS], [1.0; DRUMS], [false; DRUMS]);
    }
    /// Without taking memory, unlike `missed`.
    #[cfg(test)]
    pub fn any_missed(&self) -> bool {
        self.skins.iter().chain([&self.body, &self.claves, &self.rim]).any(|s| s.missed() > 0) || self.gates.iter().any(|g| g.missed() > 0)
            || self.hats.missed() + self.jingle_gate.missed() + self.snare.missed() + self.jingles.missed() + self.guiro.missed() + self.bell.missed() + self.metal.missed() + self.scrape.missed()
                + self.bells.missed() + self.ways.iter().map(|w| w.amp.missed() + w.swell.missed()).sum::<usize>() > 0
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> Vec<(&'static str, usize)> {
        let mut all = vec![("body", self.body.missed()), ("claves", self.claves.missed()), ("rim", self.rim.missed()), ("hats", self.hats.missed()), ("jingle gate", self.jingle_gate.missed()),
            ("snare", self.snare.missed()), ("jingles", self.jingles.missed()), ("guiro", self.guiro.missed()), ("bell", self.bell.missed()), ("metal", self.metal.missed()), ("scrape", self.scrape.missed()),
            ("bells", self.bells.missed()), ("amps", self.ways.iter().map(|w| w.amp.missed()).sum()), ("swells", self.ways.iter().map(|w| w.swell.missed()).sum())];
        all.extend(self.skins.iter().map(|s| ("skin", s.missed())));
        all.extend(self.gates.iter().map(|g| ("gate", g.missed())));
        all.retain(|m| m.1 > 0);
        all
    }
}

#[cfg(test)]
mod tests;
