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
use synth_dsp::made::Made;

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
    noise: [f64; 2],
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
            of: *k, balance: amp::balance(balance), volume: amp::volume(volume), gain: amp::gain(gain), noise: amp::gain(noise), knobs, sliders: [quijada, guiro, tambourine].map(amp::slider),
            moves: Moves::new([cymbal1, cymbal2, tone], knobs[2][0], knobs[0][0]), trimmers: [0.0, 0.0, hat, snare1, snare2, tam, 0.0],
        }
    }
}

#[derive(Clone, Copy)]
struct Life { awake: bool, quiet: u32 }
/// A voice rests after this long below these amperes into the bus, which are far below a ten thousandth of a volt at the jack.
const QUIET_A: f64 = 3e-10;
const QUIET_S: f64 = 0.08;
/// The same for the amplifier, in volts at the jack, when all rest.
const QUIET_V: f64 = 1e-5;
/// How fast a voice's loudness follows a softer or harder stroke.
const TURN_S: f64 = 0.001;
/// Its share of a stroke when it has been told to end and has.
const ENDED: f64 = 1e-4;
/// Volts of a gate's charge from where nothing more is heard of its voice: 0.36 above what the emitters stand on, which opens a transistor for a hundredth of a microampere, and it begins with
/// a tenth of a milliampere and more.
const SHUT_V: f64 = 1.56;

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    settled: u32,
    turn: f64,
    set: Set,
    rings: [Struck; 7],
    gates: [Opens; GATES],
    noises: Box<Noises>,
    hiss: Hiss,
    quijada: Quijada,
    /// Volts at its collector, for the others' circuit.
    edges: f64,
    guiro: Guiro,
    amp: Amp,
    awake: bool,
    quiet: u32,
    /// How long each stroke still lasts.
    left: [f64; DRUMS],
    goal: [f64; DRUMS],
    loud: [f64; DRUMS],
    life: [Life; DRUMS],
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
        let by = |l: synth_dsp::parts::Parts, names: &[&str]| names.iter().map(|n| l.part(n).number()).collect::<Vec<_>>();
        Self {
            dt: 1.0 / rate, settled: (QUIET_S * rate) as u32, turn: 1.0 - (-1.0 / (TURN_S * rate)).exp(), set: Set::new(&HALF),
            rings: [
                Struck::new(struck::bass, &by(listed("bass"), &["RBD7"]), rate), Struck::new(struck::conga, &by(listed("conga"), &["RCO6"]), rate),
                Struck::new(struck::small_bongo, &by(listed("small-bongo"), &["RSB4"]), rate), Struck::new(struck::large_bongo, &by(listed("large-bongo"), &["RLB5"]), rate),
                Struck::new(struck::claves, &by(listed("claves"), &["RCL4"]), rate), Struck::new(struck::rim, &by(listed("rim"), &["RRS5"]), rate),
                Struck::new(struck::cow_bell, &by(listed("cow-bell"), &["RCB6", "RCB7"]), rate),
            ],
            gates: Gate::ALL.map(|g| Opens::new(rate, g)), noises: Box::new(Noises::new(rate)), hiss: Hiss::new(rate), quijada: Quijada::new(rate), edges: EDGES, guiro: Guiro::new(rate), amp: Amp::new(rate),
            awake: false, quiet: 0, left: [0.0; DRUMS], goal: [1.0; DRUMS], loud: [1.0; DRUMS], life: [Life { awake: false, quiet: 0 }; DRUMS],
            #[cfg(test)]
            tone: None,
        }
    }
    pub fn new(sr: f32) -> Self {
        static MADE: Made<Kit> = Made::new();
        MADE.at(sr, Self::made)
    }
    /// A stroke that lasts so many seconds. `loud`: 1 as the original plays it.
    pub fn hit(&mut self, d: Drum, seconds: f64, loud: f32) {
        let i = d as usize;
        let life = &mut self.life[i];
        if !life.awake { self.loud[i] = loud as f64 }
        *life = Life { awake: true, quiet: 0 };
        self.goal[i] = loud as f64;
        if let Some(g) = d.gate() { self.gates[g as usize].strike() }
        self.left[i] = seconds;
        (self.awake, self.quiet) = (true, 0);
    }
    /// Ends all that sounds, within a few milliseconds.
    pub fn silence(&mut self) { self.goal = [0.0; DRUMS] }
    #[cfg(test)]
    pub fn awake(&self) -> bool { self.awake }
    /// One sample at the jack HIGH.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS]) -> f32 {
        if !self.awake { return 0.0 }
        if *k != self.set.of { self.set = Set::new(k) }
        let (set, dt) = (self.set, self.dt);
        let pins: [bool; DRUMS] = self.left.each_mut().map(|left| { let on = *left > 0.5 * dt; *left = (*left - dt).max(0.0); on });
        for (l, g) in self.loud.iter_mut().zip(&self.goal) { *l += (g - *l) * self.turn }
        let loud = self.loud;
        let volts = |d: Drum| if pins[d as usize] { STRIKES } else { RESTS };
        // what each sends, in amperes: into CT, into BT, and the rest into the bus
        let mut sends = [0.0; DRUMS];
        for (i, d) in RINGS.into_iter().enumerate() {
            if self.life[d as usize].awake { sends[d as usize] = loud[d as usize] * self.rings[i].next(volts(d)) }
        }
        let mut open = [0.0; GATES];
        if GATED.iter().any(|d| self.life[*d as usize].awake) {
            let bases = self.noises.bases();
            for (i, d) in GATED.into_iter().enumerate() {
                if self.life[d as usize].awake { open[i] = self.gates[i].next(volts(d), bases[i], set.trimmers[i]) }
            }
            #[allow(unused_mut)]
            let mut hiss = self.hiss.next(set.noise);
            #[cfg(test)]
            if let Some(x) = self.tone { hiss = x }
            let edges = if self.life[Drum::Quijada as usize].awake { self.quijada.next(k[12] as f64) } else { EDGES };
            self.edges = edges;
            let [cymbals, hat, snare1, snare2, tambourine, quijada] = self.noises.next(open, hiss, edges, &set.moves);
            let of = |d: Drum| loud[d as usize];
            // the two share their coil, so each counts for its part in what comes out of it
            let [one, two] = [open[0].max(0.0), open[1].max(0.0)];
            let (one, two) = (one / (one + two + 1e-15), two / (one + two + 1e-15));
            sends[Drum::Cymbal1 as usize] = one * of(Drum::Cymbal1) * cymbals;
            sends[Drum::Cymbal2 as usize] = two * of(Drum::Cymbal2) * cymbals;
            sends[Drum::Hat as usize] = of(Drum::Hat) * hat;
            sends[Drum::Snare1 as usize] = of(Drum::Snare1) * snare1;
            sends[Drum::Snare2 as usize] = of(Drum::Snare2) * snare2;
            sends[Drum::Tambourine as usize] = of(Drum::Tambourine) * tambourine * set.knobs[2][1] / ON[2];
            sends[Drum::Quijada as usize] = of(Drum::Quijada) * quijada * set.knobs[0][1] / ON[0];
        }
        if self.life[Drum::Guiro as usize].awake {
            sends[Drum::Guiro as usize] = loud[Drum::Guiro as usize] * self.guiro.next(pins[Drum::Guiro as usize], k[14] as f64, set.knobs[1][0]) * set.knobs[1][1] / ON[1];
        }
        let treble = sends[Drum::Cymbal1 as usize] + sends[Drum::Cymbal2 as usize] + sends[Drum::Hat as usize];
        let bass = sends[Drum::Bass as usize];
        let bus = sends.iter().sum::<f64>() - treble - bass;
        for d in Drum::ALL {
            let i = d as usize;
            if !self.life[i].awake { continue }
            let sounds = match d.gate() { Some(g) => self.gates[g as usize].held > SHUT_V, None => sends[i].abs() > QUIET_A };
            let ended = self.goal[i] == 0.0 && loud[i] < ENDED;
            let l = &mut self.life[i];
            l.quiet = if sounds || pins[i] { 0 } else { l.quiet + 1 };
            if ended || l.quiet > self.settled { self.rest(d) }
        }
        let y = self.amp.next([treble, bass, bus], set.balance, set.gain, set.volume, &set.sliders);
        self.quiet = if y.abs() < QUIET_V && self.life.iter().all(|l| !l.awake) { self.quiet + 1 } else { 0 };
        if self.quiet > self.settled { self.hush() }
        y as f32
    }
    /// One voice as when it was switched on, for when it has fallen silent.
    fn rest(&mut self, d: Drum) {
        (self.life[d as usize], self.left[d as usize]) = (Life { awake: false, quiet: 0 }, 0.0);
        if let Some(i) = RINGS.iter().position(|r| *r == d) { self.rings[i].settle() }
        if d == Drum::Guiro { self.guiro.settle() }
        if let Some(g) = d.gate() {
            self.gates[g as usize].settle();
            if GATED.iter().all(|d| !self.life[*d as usize].awake) { self.noises.settle() }
        }
    }
    fn hush(&mut self) {
        self.amp.settle();
        (self.awake, self.quiet) = (false, 0);
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for d in Drum::ALL { self.rest(d) }
        self.hush();
        self.hiss.renew();
        self.quijada.settle();
        self.edges = EDGES;
        (self.goal, self.loud) = ([1.0; DRUMS], [1.0; DRUMS]);
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> Vec<(String, usize)> {
        let mut all = vec![("noises".to_string(), self.noises.missed()), ("hiss".into(), self.hiss.missed()), ("quijada".into(), self.quijada.missed()), ("guiro".into(), self.guiro.missed()), ("amp".into(), self.amp.missed())];
        all.extend(self.rings.iter().zip(RINGS).map(|(s, d)| (format!("{d:?}"), s.missed())));
        all.extend(self.gates.iter().zip(GATED).map(|(g, d)| (format!("{d:?}'s gate"), g.missed())));
        all.retain(|m| m.1 > 0);
        all
    }
}

#[cfg(test)]
mod tests;
