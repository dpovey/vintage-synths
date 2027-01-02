//! Drum-K66's fifteen voices, each a circuit solved from its parts, on the two ends and the middle of BALANCE, and the preamplifier after that. All in volts and amperes, as in the machine.

mod amp;
mod code;
mod drawn;
mod gates;
mod noises;
mod scrapes;
mod struck;

use amp::{Amp, Hiss};
use drawn::{RESTS, STRIKES, knob, listed};
use gates::{GATES, Gate, Opens};
use noises::{Moves, Noises};
use scrapes::{EDGES, Guiro, Quijada};
use struck::Struck;
use synth_dsp::{copies::{self, COPIES, Gone, Pace, Ring}, made::Made};

pub const DRUMS: usize = 15;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drum { Bass, Snare1, Snare2, Rim, Hat, Cymbal1, Cymbal2, CowBell, Conga, LargeBongo, SmallBongo, Claves, Quijada, Guiro, Tambourine }
impl Drum {
    pub const ALL: [Self; DRUMS] = {
        use Drum::*;
        [Bass, Snare1, Snare2, Rim, Hat, Cymbal1, Cymbal2, CowBell, Conga, LargeBongo, SmallBongo, Claves, Quijada, Guiro, Tambourine]
    };
    /// What opens it, if it is one of those that are solved together.
    const fn gate(self) -> Option<Gate> {
        Some(match self {
            Self::Cymbal1 => Gate::Cymbal1, Self::Cymbal2 => Gate::Cymbal2, Self::Hat => Gate::Hat, Self::Snare1 => Gate::Snare1, Self::Snare2 => Gate::Snare2,
            Self::Tambourine => Gate::Tambourine, Self::Quijada => Gate::Quijada, _ => return None,
        })
    }
}
const GATED: [Drum; GATES] = [Drum::Cymbal1, Drum::Cymbal2, Drum::Hat, Drum::Snare1, Drum::Snare2, Drum::Tambourine, Drum::Quijada];
/// Whose loudness a drum has: the two cymbals sound through one coil.
const fn own(d: Drum) -> usize { match d { Drum::Cymbal2 => Drum::Cymbal1 as usize, d => d as usize } }
const RINGS: [Drum; 7] = [Drum::Bass, Drum::Conga, Drum::SmallBongo, Drum::LargeBongo, Drum::Claves, Drum::Rim, Drum::CowBell];

/// Where the sliders are, and the trimmers inside; 0..1 of their travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    /// 0 has the bass drum loudest, 1 hi-hat and cymbals.
    pub balance: f32,
    pub volume: f32,
    pub quijada: f32,
    pub guiro: f32,
    pub tambourine: f32,
    /// How loud cymbal 1, cymbal 2, hi-hat, snare 1, snare 2, tambourine and the noise itself are.
    pub loud: [f32; 7],
    /// The quijada's speed and tone, and the guiro's speed.
    pub scrapes: [f32; 3],
    /// PRE GAIN.
    pub gain: f32,
}
pub const KNOBS: usize = 16;
impl Panel {
    pub fn knobs(&self) -> [f32; KNOBS] {
        let (l, s) = (self.loud, self.scrapes);
        [self.balance, self.volume, self.quijada, self.guiro, self.tambourine, l[0], l[1], l[2], l[3], l[4], l[5], l[6], s[0], s[1], s[2], self.gain]
    }
}
/// What the circuits want of the knobs, worked out when one has moved.
#[derive(Clone, Copy)]
struct Set {
    of: [f32; KNOBS],
    balance: [f64; 2],
    volume: [f64; 2],
    gain: [f64; 2],
    noise: f64,
    /// Quijada, guiro, tambourine: siemens, and the share at the wiper.
    knobs: [[f64; 2]; 3],
    /// The same three, as their halves.
    sliders: [[f64; 2]; 3],
    moves: Moves,
    trimmers: [f64; GATES],
}
/// From the wipers of quijada, guiro and tambourine to the bus.
const ON: [f64; 3] = [33e3, 68e3, 100e3];
const SLIDER: f64 = 50e3;
impl Set {
    fn new(k: &[f32; KNOBS]) -> Self {
        let [balance, volume, quijada, guiro, tambourine, cymbal1, cymbal2, hat, snare1, snare2, tam, noise, _, tone, _, gain] = k.map(|k| k.clamp(0.0, 1.0) as f64);
        let knobs: [[f64; 2]; 3] = std::array::from_fn(|i| knob(SLIDER, ON[i], [quijada, guiro, tambourine][i]));
        Self {
            of: *k, balance: amp::balance(balance), volume: amp::volume(volume), gain: amp::gain(gain), noise, knobs, sliders: [quijada, guiro, tambourine].map(amp::slider),
            moves: Moves::new([cymbal1, cymbal2, tone], knobs[2][0], knobs[0][0]), trimmers: [0.0, 0.0, hat, snare1, snare2, tam, 0.0],
        }
    }
}

#[derive(Clone, Copy)]
struct Life { awake: bool, quiet: u32, /** The most that its gate has let through since the stroke, in `Noises`' units. */ top: f64, /** Samples since the stroke. */ age: u32, /** One of `OPENERS` has moved since. */ moved: bool }
/// A voice rests after this long below these amperes into the bus, which are far below a ten thousandth of a volt at the jack.
const QUIET_A: f64 = 3e-10;
const QUIET_S: f64 = 0.08;
/// The same for the amplifier, in volts at the jack, when all rest.
const QUIET_V: f64 = 1e-5;
/// Volts of a gate's charge above which its voice sounds on: 0.36 above what the emitters stand on, which opens a transistor for a hundredth of a microampere, and it begins with a tenth of a
/// milliampere and more. Below that it sounds on for as long as it gives more than `HEARD` of its loudest: the noise, and above all the quijada's edges, come to the base on top of the charge and
/// go on opening it, down to 0.65 V of charge (F-2076). Below `EMPTY_V` a voice rests, whatever it gives; only the
/// quijada can still be heard there, with its tone far up, and only once a knob has moved does that matter.
const SHUT_V: f64 = 1.56;
const EMPTY_V: f64 = 0.5;
const HEARD: f64 = 0.0005;
/// The knobs that settle how much a charge lets through: the cymbals' trimmers, the noise, the quijada's speed and tone. What one of them silences can come back when it is turned again, so
/// once one has moved since the stroke, a voice sounds on for as long as any does, wherever they stand. The quijada's slow edges draw its charge below `EMPTY_V` between teeth that are still loud, so
/// for it only the time counts then, and longer.
const OPENERS: [usize; 5] = [5, 6, 11, 12, 13];
const LONGEST_S: f64 = 3.0;
const QUIJADA_LONGEST_S: f64 = 5.0;

const STILL: Life = Life { awake: false, quiet: 0, top: 0.0, age: 0, moved: false };

/// Every voice's circuits once. Strokes of one drum that are as loud as each other go into the same.
#[derive(Clone)]
struct Copy {
    rings: [Struck; 7],
    gates: [Opens; GATES],
    noises: Box<Noises>,
    guiro: Guiro,
    /// How long each stroke still lasts.
    left: [f64; DRUMS],
    life: [Life; DRUMS],
    /// By `own`.
    sounds: [Ring; DRUMS],
}
/// What all copies share in a sample: the seconds that it lasts, the noise, and the volts at the quijada's collector.
struct Shared { dt: f64, hiss: f64, edges: f64 }
impl Copy {
    fn new(rate: f64) -> Self {
        let by = |l: synth_dsp::parts::Parts, names: &[&str]| names.iter().map(|n| l.part(n).number()).collect::<Vec<_>>();
        Self {
            rings: [
                Struck::new(struck::bass, &by(listed("bass"), &["RBD7"]), rate), Struck::new(struck::conga, &by(listed("conga"), &["RCO6"]), rate),
                Struck::new(struck::small_bongo, &by(listed("small-bongo"), &["RSB4"]), rate), Struck::new(struck::large_bongo, &by(listed("large-bongo"), &["RLB5"]), rate),
                Struck::new(struck::claves, &by(listed("claves"), &["RCL4"]), rate), Struck::new(struck::rim, &by(listed("rim"), &["RRS5"]), rate),
                Struck::new(struck::cow_bell, &by(listed("cow-bell"), &["RCB6", "RCB7"]), rate),
            ],
            gates: Gate::ALL.map(|g| Opens::new(rate, g)), noises: Box::new(Noises::new(rate)), guiro: Guiro::new(rate), left: [0.0; DRUMS], life: [STILL; DRUMS], sounds: [Ring::STILL; DRUMS],
        }
    }
    fn awake(&self, d: Drum) -> bool { self.life[d as usize].awake }
    fn gated(&self) -> bool { GATED.iter().any(|d| self.awake(*d)) }
    /// What each drum sends, in amperes, added to what the others' copies do.
    #[inline]
    fn next(&mut self, set: &Set, s: &Shared, pace: &Pace, settled: u32, sums: &mut [f64; DRUMS]) {
        let pins: [bool; DRUMS] = self.left.each_mut().map(|left| { let on = *left > 0.5 * s.dt; *left = (*left - s.dt).max(0.0); on });
        let volts = |d: Drum| if pins[d as usize] { STRIKES } else { RESTS };
        let (mut sends, mut through) = ([0.0; DRUMS], [0.0; GATES]);
        for (i, d) in RINGS.into_iter().enumerate() { if self.awake(d) { sends[d as usize] = self.rings[i].next(volts(d)) } }
        if self.gated() {
            let (bases, mut open) = (self.noises.bases(), [0.0; GATES]);
            for (i, d) in GATED.into_iter().enumerate() { if self.awake(d) { open[i] = self.gates[i].next(volts(d), bases[i], set.trimmers[i]) } }
            let [cymbals, hat, snare1, snare2, tambourine, quijada] = self.noises.next(open, s.hiss, s.edges, &set.moves);
            through = [cymbals, cymbals, hat, snare1, snare2, tambourine, quijada];
            sends[Drum::Cymbal1 as usize] = cymbals;
            sends[Drum::Hat as usize] = hat;
            sends[Drum::Snare1 as usize] = snare1;
            sends[Drum::Snare2 as usize] = snare2;
            sends[Drum::Tambourine as usize] = tambourine * set.knobs[2][1] / ON[2];
            sends[Drum::Quijada as usize] = quijada * set.knobs[0][1] / ON[0];
        }
        if self.awake(Drum::Guiro) { sends[Drum::Guiro as usize] = self.guiro.next(pins[Drum::Guiro as usize], set.of[14] as f64, set.knobs[1][0]) * set.knobs[1][1] / ON[1] }
        // the noises' circuit still gives something for a voice that has come to rest: its coil rings out, or the quijada's transistor lets through what rattles for another copy. None of it is heard
        for i in 0..DRUMS {
            sends[i] = if self.sounds[i].awake { self.sounds[i].heard(sends[i], pace) } else { 0.0 };
            sums[i] += sends[i];
        }
        for d in Drum::ALL {
            let i = d as usize;
            if !self.life[i].awake { continue }
            let l = &mut self.life[i];
            let sounds = match d.gate() {
                Some(g) => {
                    let (held, y) = (self.gates[g as usize].held, through[g as usize].abs());
                    l.top = l.top.max(y);
                    l.age += 1;
                    held > SHUT_V + self.sounds[own(d)].sooner() || match (l.moved, d) {
                        (true, Drum::Quijada) => l.age as f64 * s.dt < QUIJADA_LONGEST_S,
                        (moved, _) => held > EMPTY_V && (y > HEARD * l.top || moved && l.age as f64 * s.dt < LONGEST_S),
                    }
                }
                None => sends[i].abs() > QUIET_A,
            };
            l.quiet = if sounds || pins[i] { 0 } else { l.quiet + 1 };
            if self.sounds[own(d)].ended() || l.quiet > settled { self.rest(d) }
        }
    }
    /// One voice as when it was switched on, for when it has fallen silent.
    fn rest(&mut self, d: Drum) {
        (self.life[d as usize], self.left[d as usize]) = (STILL, 0.0);
        if Drum::ALL.iter().all(|o| own(*o) != own(d) || !self.awake(*o)) { self.sounds[own(d)] = Ring::STILL }
        if let Some(i) = RINGS.iter().position(|r| *r == d) { self.rings[i].settle() }
        if d == Drum::Guiro { self.guiro.settle() }
        if let Some(g) = d.gate() {
            self.gates[g as usize].settle();
            if !self.gated() { self.noises.settle() }
        }
    }
}

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    settled: u32,
    pace: Pace,
    set: Set,
    copies: Box<[Copy]>,
    /// So many sounds ring at once, in all copies together.
    most: usize,
    /// What had to give way, of each drum.
    gone: [Gone; DRUMS],
    hiss: Hiss,
    /// One swings for all copies, and the volts at its collector.
    quijada: Quijada,
    edges: f64,
    amp: Amp,
    awake: bool,
    quiet: u32,
    /// Volts in place of the noise.
    #[cfg(test)]
    tone: Option<f64>,
}
const HALF: [f32; KNOBS] = [0.5; KNOBS];
impl Kit {
    fn made(sr: f32) -> Self {
        let rate = sr as f64;
        let a = listed("amplifier");
        for (i, (pot, on)) in [("VRVQ", "RVQ1"), ("VRVG", "RVG1"), ("VRVT", "RVT1")].into_iter().enumerate() { assert!(a.part(pot).number() == SLIDER && a.part(on).number() == ON[i]) }
        Self {
            dt: 1.0 / rate, settled: (QUIET_S * rate) as u32, pace: Pace::new(rate), set: Set::new(&HALF), copies: vec![Copy::new(rate); COPIES].into_boxed_slice(), most: usize::MAX, gone: [Gone::default(); DRUMS],
            hiss: Hiss::new(rate), quijada: Quijada::new(rate), edges: EDGES, amp: Amp::new(rate), awake: false, quiet: 0,
            #[cfg(test)]
            tone: None,
        }
    }
    pub fn new(sr: f32) -> Self {
        static MADE: Made<Kit> = Made::new();
        MADE.at(sr, Self::made)
    }
    /// So many sounds ring at once from the next stroke on, in all copies together. One of each drum always can.
    pub fn most(&mut self, sounds: usize) { self.most = sounds }
    /// A stroke that lasts so many seconds. `loud`: 1 as the original plays it.
    pub fn hit(&mut self, d: Drum, seconds: f64, loud: f32) {
        let (to, gone) = copies::take(&mut self.copies, |c| &mut c.sounds[own(d)], loud as f64, 0);
        let c = &mut self.copies[to];
        if let Some((last, _)) = gone {
            // without a step, and the stroke sounds at once
            self.gone[own(d)].add(last);
            let sounds = c.sounds[own(d)];
            for o in Drum::ALL { if own(o) == own(d) { c.rest(o) } }
            c.sounds[own(d)] = sounds;
        }
        c.life[d as usize] = Life { awake: true, quiet: 0, top: 0.0, age: 0, moved: false };
        if let Some(g) = d.gate() { c.gates[g as usize].strike() }
        c.left[d as usize] = seconds;
        (self.awake, self.quiet) = (true, 0);
        while let Some(m) = copies::spare(self.copies.iter().flat_map(|c| c.sounds.iter().enumerate()), self.most, to * DRUMS + own(d)) { self.cut(m / DRUMS, m % DRUMS) }
    }
    /// Cuts off what rings in one copy, by `own`, without a step.
    fn cut(&mut self, copy: usize, sound: usize) {
        let c = &mut self.copies[copy];
        self.gone[sound].add(c.sounds[sound].cut());
        for o in Drum::ALL { if own(o) == sound { c.rest(o) } }
    }
    /// Ends all that sounds, within a few milliseconds.
    pub fn silence(&mut self) { for r in self.copies.iter_mut().flat_map(|c| &mut c.sounds) { r.end() } }
    #[cfg(test)]
    pub fn awake(&self) -> bool { self.awake }
    /// How many sounds ring, and how many of them are this drum's, just struck and so loud.
    #[cfg(test)]
    pub fn ringing(&self, d: Drum, loud: f32) -> [usize; 2] {
        [self.copies.iter().flat_map(|c| &c.sounds).filter(|r| r.awake).count(), self.copies.iter().filter(|c| c.sounds[own(d)].awake && c.sounds[own(d)].weighs() == loud as f64 && c.life[d as usize].awake && c.left[d as usize] > 0.0049).count()]
    }
    /// What the only one of this drum that rings has in it.
    #[cfg(test)]
    pub fn ring(&self, d: Drum) -> String { self.copies.iter().map(|c| &c.sounds[own(d)]).filter(|r| r.awake).map(|r| format!("{r:?}")).collect() }
    /// One sample at the jack HIGH.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS]) -> f32 {
        if !self.awake { return 0.0 }
        if *k != self.set.of {
            if OPENERS.iter().any(|i| k[*i] != self.set.of[*i]) { for l in self.copies.iter_mut().flat_map(|c| &mut c.life) { l.moved = l.age > 0 } }
            self.set = Set::new(k);
        }
        let (set, dt) = (self.set, self.dt);
        #[allow(unused_mut)]
        let mut hiss = if self.copies.iter().any(|c| c.gated()) { self.hiss.next(set.noise) } else { 0.0 };
        #[cfg(test)]
        if let Some(x) = self.tone { hiss = x }
        self.edges = if self.copies.iter().any(|c| c.awake(Drum::Quijada)) { self.quijada.next(k[12] as f64) } else { EDGES };
        // what each sends, in amperes: into CT, into BT, and the rest into the bus
        let mut sends = self.gone.each_mut().map(|g| g.next(&self.pace));
        let shared = Shared { dt, hiss, edges: self.edges };
        for c in &mut self.copies { if c.life.iter().any(|l| l.awake) { c.next(&set, &shared, &self.pace, self.settled, &mut sends) } }
        let treble = sends[Drum::Cymbal1 as usize] + sends[Drum::Cymbal2 as usize] + sends[Drum::Hat as usize];
        let bass = sends[Drum::Bass as usize];
        let bus = sends.iter().sum::<f64>() - treble - bass;
        let y = self.amp.next([treble, bass, bus], set.balance, set.gain, set.volume, &set.sliders);
        self.quiet = if y.abs() < QUIET_V && self.copies.iter().flat_map(|c| &c.life).all(|l| !l.awake) { self.quiet + 1 } else { 0 };
        if self.quiet > self.settled { self.hush() }
        y as f32
    }
    fn hush(&mut self) {
        self.amp.settle();
        self.gone = [Gone::default(); DRUMS];
        (self.awake, self.quiet) = (false, 0);
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for c in &mut self.copies { for d in Drum::ALL { c.rest(d) } }
        self.hush();
        self.hiss.renew();
        self.quijada.settle();
        self.edges = EDGES;
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> Vec<(String, usize)> {
        let mut all = vec![("hiss".to_string(), self.hiss.missed()), ("quijada".into(), self.quijada.missed()), ("amp".into(), self.amp.missed())];
        for c in &self.copies {
            all.extend([("noises".into(), c.noises.missed()), ("guiro".into(), c.guiro.missed())]);
            all.extend(c.rings.iter().zip(RINGS).map(|(s, d)| (format!("{d:?}"), s.missed())));
            all.extend(c.gates.iter().zip(GATED).map(|(g, d)| (format!("{d:?}'s gate"), g.missed())));
        }
        all.retain(|m| m.1 > 0);
        all
    }
}

#[cfg(test)]
mod tests;
