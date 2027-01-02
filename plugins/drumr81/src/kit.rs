//! Drum-R81's seven drums, from five circuits that are solved from their parts, and the mixer and amplifier behind them. All in volts and amperes, as in the machine.

mod code;
mod drawn;
mod mixer;
mod voices;

use drawn::{Drawn, at, listed, track, volume};
use mixer::{Hiss, Loads, Metal, VOICES};
use synth_dsp::{copies::{self, COPIES, Gone, Pace, Ring}, made::Made};
use voices::{ACCENT, DATA, NOISE_RESTS};

pub const DRUMS: usize = 7;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drum { Bass, Snare, LowTom, HighTom, Cymbal, OpenHat, ClosedHat }
impl Drum {
    pub const ALL: [Self; DRUMS] = { use Drum::*; [Bass, Snare, LowTom, HighTom, Cymbal, OpenHat, ClosedHat] };
    /// The circuit that it is in, and which of that circuit's data lines is its own.
    const fn line(self) -> (Of, usize) {
        match self {
            Self::Bass => (Of::Bass, 0), Self::Snare => (Of::Snare, 0), Self::LowTom => (Of::Toms, 0), Self::HighTom => (Of::Toms, 1), Self::Cymbal => (Of::Cymbal, 0),
            Self::OpenHat => (Of::Hats, 0), Self::ClosedHat => (Of::Hats, 1),
        }
    }
}
/// The circuits, each with a knob.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of { Bass, Snare, Toms, Cymbal, Hats }

/// The five drums' knobs, in the circuits' order, and VOLUME; 0..1.
pub const KNOBS: usize = VOICES + 1;
/// What the circuits want of the knobs, worked out when one has moved.
#[derive(Clone, Copy)]
struct Set { of: [f32; KNOBS], levels: [[f64; 2]; VOICES], out: [f64; 3] }
impl Set {
    fn new(k: &[f32; KNOBS], loads: &Loads) -> Self {
        let up: [f64; KNOBS] = k.map(|k| k.clamp(0.0, 1.0) as f64);
        let levels = std::array::from_fn(|i| up[i]);
        let [over, under] = volume(up[VOICES]);
        Self { of: *k, levels: levels.map(at), out: [over, under, loads.of(levels)] }
    }
}

/// How long the trigger lasts: PI2 as the CPU's clock and program make it (F-1866).
const PULSE_S: f64 = 1.17e-3;
/// A tick of the tempo's clock lets this much through D1 and R6 into C41: for so many seconds, from so many volts behind them (F-2016).
const TICK_S: f64 = 2.9e-6;
const TICK_V: f64 = 4.2;
/// A circuit rests after this long below so many amperes into the mixer: of a few microvolts at the jack, and for those that are chopped of what always gets through the choppers.
const QUIET_A: [f64; VOICES] = [2e-10, 2e-9, 2e-10, 2e-9, 2e-9];
const QUIET_S: f64 = 0.08;
/// The same for the amplifier, in volts at the jack, when all rest.
const QUIET_V: f64 = 1e-5;
#[derive(Clone, Copy)]
struct Life {
    ring: Ring,
    quiet: u32,
    /// How long the stroke of each of its data lines still lasts, and the trigger's volts.
    left: [f64; 2],
    volts: f64,
}
const STILL: Life = Life { ring: Ring::STILL, quiet: 0, left: [0.0; 2], volts: 0.0 };

/// The five circuits once: strokes of one loudness go here.
#[derive(Clone)]
struct Copy {
    bass: Drawn<2>,
    snare: Drawn<2>,
    toms: Drawn<0>,
    level: Drawn<2>,
    /// Volts at their op-amps with nothing struck.
    stands: [f64; 2],
    swell: Drawn<0>,
    /// What the toms' gates gave in the sample before.
    struck: [f64; 2],
    cymbal: Drawn<2>,
    hats: Drawn<2>,
    /// Volts at C41, and at what a closed stroke fills to end the open one.
    counted: f64,
    choke: f64,
    life: [Life; VOICES],
}
/// What all copies share in a sample: the seconds that it lasts, the noise, the oscillators' two bands, whether the clock ticks, and the most volts that end an open
/// hi-hat.
struct Shared { dt: f64, white: f64, high: f64, low: f64, ticked: bool, choke: f64 }
impl Copy {
    fn new(rate: f64) -> Self {
        let mut toms = voices::toms(rate);
        let [low, high, _, _] = toms.next([0.0; 4]);
        toms.settle();
        Self {
            bass: voices::bass(rate), snare: voices::snare(rate), toms, level: voices::level(rate), stands: [low, high], swell: voices::swell(rate), struck: [0.0; 2], cymbal: voices::cymbal(rate),
            hats: voices::hats(rate), counted: 0.0, choke: 0.0, life: [STILL; VOICES],
        }
    }
    fn awake(&self, of: Of) -> bool { self.life[of as usize].ring.awake }
    /// Volts of each circuit at the resistor into the mixer.
    #[inline]
    fn next(&mut self, set: &Set, s: &Shared) -> [f64; VOICES] {
        // each circuit's data lines and trigger
        let mut lines = [[0.0; 3]; VOICES];
        for (l, x) in self.life.iter_mut().zip(&mut lines) {
            let pulses = l.left.each_mut().map(|left| { let on = *left > 0.5 * s.dt; *left = (*left - s.dt).max(0.0); on });
            *x = [pulses[0] as u8 as f64 * DATA, pulses[1] as u8 as f64 * DATA, if pulses[0] || pulses[1] { l.volts } else { 0.0 }];
        }
        let mut volts = [0.0; VOICES];
        if self.awake(Of::Bass) {
            let [data, _, trigger] = lines[Of::Bass as usize];
            self.bass.turn(set.levels[Of::Bass as usize]);
            [volts[0]] = self.bass.next([data, trigger]);
        }
        if self.awake(Of::Snare) {
            let [data, _, trigger] = lines[Of::Snare as usize];
            self.snare.turn(set.levels[Of::Snare as usize]);
            [volts[1]] = self.snare.next([data, trigger, s.white]);
        }
        if self.awake(Of::Toms) {
            let [low, high, trigger] = lines[Of::Toms as usize];
            let [swell, room] = self.swell.next([self.struck[0], self.struck[1], NOISE_RESTS + s.white]);
            let [l, h, a, b] = self.toms.next([low, high, trigger, swell]);
            self.struck = [a, b];
            self.level.turn(set.levels[Of::Toms as usize]);
            [volts[2]] = self.level.next([l - self.stands[0], h - self.stands[1], room]);
        }
        if self.awake(Of::Cymbal) {
            let [data, _, trigger] = lines[Of::Cymbal as usize];
            self.cymbal.turn(set.levels[Of::Cymbal as usize]);
            [volts[3]] = self.cymbal.next([data, trigger, s.high, s.low]);
        }
        if self.awake(Of::Hats) {
            let [open, closed, trigger] = lines[Of::Hats as usize];
            let charge = if s.ticked { (TICK_V - self.counted).max(0.0) / CLOCK_R * TICK_S } else { 0.0 };
            // a closed hi-hat in any copy ends the open one in all, as if they shared its capacitor C42
            let more = (s.choke - self.choke).max(0.0) / CHOKE_R;
            self.hats.turn(set.levels[Of::Hats as usize]);
            [volts[4], self.counted, self.choke] = self.hats.next([open, closed, trigger, s.high, charge / s.dt, more]);
        }
        volts
    }
    /// One circuit as when it was switched on, for when it has fallen silent.
    fn rest(&mut self, i: usize) {
        self.life[i] = STILL;
        self.settle(i);
    }
    fn settle(&mut self, i: usize) {
        match i {
            0 => self.bass.settle(),
            1 => self.snare.settle(),
            2 => { self.toms.settle(); self.level.settle(); self.swell.settle(); self.struck = [0.0; 2] }
            3 => self.cymbal.settle(),
            _ => { self.hats.settle(); (self.counted, self.choke) = (0.0, 0.0) }
        }
    }
}

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    settled: u32,
    pace: Pace,
    loads: Loads,
    set: Set,
    /// The machine has one of each.
    copies: Box<[Copy]>,
    gone: Gone,
    /// So many of them take strokes.
    room: usize,
    ticked: bool,
    hiss: Hiss,
    metal: Metal,
    mixer: Drawn<3>,
    /// What makes amperes of each circuit's volts.
    by: [f64; VOICES],
    /// The trigger's volts without an accent, and with one at so many places of ACCENT.
    plain: f64,
    accents: [f64; PLACES + 1],
    awake: bool,
    quiet: u32,
    /// Volts in place of the noise and of the oscillators' sum.
    #[cfg(test)]
    tone: Option<f64>,
}
const PLACES: usize = 32;
const HALF: [f32; KNOBS] = [0.5; KNOBS];
impl Kit {
    fn made(sr: f32) -> Self {
        let rate = sr as f64;
        let loads = Loads::new();
        let by = [("bass", "R57"), ("snare", "R102"), ("toms", "R108"), ("cymbal", "R109"), ("hats", "R149")].map(|(list, r)| 1.0 / listed(list).part(r).number());
        let mut line = voices::trigger(SLOW_HZ);
        let mut height = |accent: f64, up: f64| {
            line.turn([track(ACCENT, 1.0 - up)]);
            (0..40).fold(0.0, |_, _| { let [y] = line.next([5.0, accent]); y })
        };
        let plain = height(0.0, 0.5);
        let accents = std::array::from_fn(|i| height(5.0, i as f64 / PLACES as f64));
        let mut one = Copy::new(rate);
        let mut kit = Self {
            dt: 1.0 / rate, settled: (QUIET_S * rate) as u32, pace: Pace::new(rate), set: Set::new(&HALF, &loads), loads, copies: Box::new([]), gone: Gone::default(), room: COPIES,
            ticked: false, hiss: Hiss::new(rate), metal: Metal::new(rate), mixer: mixer::mixer(rate), by, plain, accents, awake: false, quiet: 0,
            #[cfg(test)]
            tone: None,
        };
        // the machine has been on for a while: what the choppers have made of the noise and the oscillators has charged the capacitors before them
        for _ in 0..(0.15 * rate) as usize {
            let (white, [high, low]) = (kit.hiss.next(), kit.metal.next());
            let [_] = one.snare.next([0.0, 0.0, white]);
            let [_, _] = one.swell.next([0.0, 0.0, NOISE_RESTS + white]);
            let [_] = one.cymbal.next([0.0, 0.0, high, low]);
            let [_, _, _] = one.hats.next([0.0, 0.0, 0.0, high, 0.0, 0.0]);
        }
        for s in [&mut one.snare.steps, &mut one.swell.steps, &mut one.cymbal.steps, &mut one.hats.steps] { s.begins_here() }
        kit.copies = vec![one; COPIES].into_boxed_slice();
        kit.hiss.renew();
        kit.metal.renew();
        kit
    }
    pub fn new(sr: f32) -> Self {
        static MADE: Made<Kit> = Made::new();
        MADE.at(sr, Self::made)
    }
    /// The trigger's volts for a plain step, and for one with an accent, ACCENT being this far up.
    pub fn trigger(&self, accent: f32) -> [f64; 2] {
        let place = accent.clamp(0.0, 1.0) as f64 * PLACES as f64;
        let i = (place as usize).min(PLACES - 1);
        [self.plain, self.accents[i] + (self.accents[i + 1] - self.accents[i]) * (place - i as f64)]
    }
    /// How many copies take strokes from now on. What rings in the others rings on.
    pub fn room(&mut self, copies: usize) { self.room = copies.clamp(1, self.copies.len()) }
    /// A stroke by a trigger of so many volts. `loud`: 1 as the original plays it.
    pub fn hit(&mut self, d: Drum, volts: f64, loud: f32) {
        let (of, line) = d.line();
        let of = of as usize;
        let (i, gone) = copies::take(&mut self.copies[..self.room], |c| &mut c.life[of].ring, loud as f64, 0);
        if let Some((last, _)) = gone {
            // without a step, and the stroke sounds at once
            self.gone.add(last);
            self.copies[i].settle(of);
            self.copies[i].life[of] = Life { ring: self.copies[i].life[of].ring, ..STILL };
        }
        let life = &mut self.copies[i].life[of];
        (life.quiet, life.volts, life.left[line]) = (0, volts, PULSE_S);
        (self.awake, self.quiet) = (true, 0);
    }
    /// The tempo's clock, 48 times a beat, which is what ends an open hi-hat.
    pub fn tick(&mut self) { self.ticked = true }
    /// Ends all that sounds, within a few milliseconds.
    pub fn silence(&mut self) { for l in self.copies.iter_mut().flat_map(|c| &mut c.life) { l.ring.end() } }
    /// The same for what shares a knob with this drum.
    pub fn end(&mut self, d: Drum) { for c in &mut self.copies { c.life[d.line().0 as usize].ring.end() } }
    /// Whether anything sounds.
    #[cfg(test)]
    pub fn awake(&self) -> bool { self.awake }
    /// One sample at the output jack.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS]) -> f32 {
        let ticked = std::mem::take(&mut self.ticked);
        if !self.awake { return 0.0 }
        if *k != self.set.of { self.set = Set::new(k, &self.loads) }
        let set = self.set;
        let on = |of: Of| self.copies.iter().any(|c| c.awake(of));
        #[cfg(test)]
        let tone = self.tone;
        #[cfg(not(test))]
        let tone = None;
        let white = if on(Of::Snare) || on(Of::Toms) { tone.unwrap_or_else(|| self.hiss.next()) } else { 0.0 };
        let [high, low] = if on(Of::Cymbal) || on(Of::Hats) { match tone { Some(x) => self.metal.filtered(x), None => self.metal.next() } } else { [0.0; 2] };
        let shared = Shared { dt: self.dt, white, high, low, ticked, choke: self.copies.iter().fold(0.0, |most, c| most.max(c.choke)) };
        let mut sum = self.gone.next(&self.pace);
        for c in &mut self.copies {
            if c.life.iter().all(|l| !l.ring.awake) { continue }
            let volts = c.next(&set, &shared);
            for i in 0..VOICES {
                let l = &mut c.life[i];
                if !l.ring.awake { continue }
                let amperes = volts[i] * self.by[i];
                sum += l.ring.heard(amperes, &self.pace);
                // a knob that is down hides what sounds
                let (sounds, struck) = (amperes.abs() * l.ring.weighs() > QUIET_A[i] * (set.of[i] as f64).max(1e-3), l.left != [0.0; 2]);
                l.quiet = if sounds || struck { 0 } else { l.quiet + 1 };
                if l.ring.ended() || l.quiet > self.settled { c.rest(i) }
            }
        }
        self.mixer.turn(set.out);
        let [y] = self.mixer.next([sum]);
        self.quiet = if y.abs() < QUIET_V && self.copies.iter().flat_map(|c| &c.life).all(|l| !l.ring.awake) { self.quiet + 1 } else { 0 };
        if self.quiet > self.settled { self.hush() }
        y as f32
    }
    fn hush(&mut self) {
        self.mixer.settle();
        (self.awake, self.quiet) = (false, 0);
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for c in &mut self.copies { for i in 0..VOICES { c.rest(i) } }
        self.gone = Gone::default();
        self.hush();
        self.hiss.renew();
        self.metal.renew();
        self.ticked = false;
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> [usize; 8] {
        let mut all = [0; 8];
        for c in &self.copies { for (n, s) in all.iter_mut().zip([&c.bass, &c.snare]) { *n += s.steps.missed } for (n, s) in all[2..].iter_mut().zip([&c.toms.steps, &c.level.steps, &c.swell.steps, &c.cymbal.steps, &c.hats.steps]) { *n += s.missed } }
        all[7] = self.mixer.steps.missed;
        all
    }
}
/// R6.
const CLOCK_R: f64 = 15e3;
/// R135, from C42 to the transistor that ends the open hi-hat.
const CHOKE_R: f64 = 330e3;
/// Steps a second that bring the trigger's circuit to rest in a few of them.
const SLOW_HZ: f64 = 20.0;

#[cfg(test)]
mod tests;
