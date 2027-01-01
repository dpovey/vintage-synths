//! Drum-R81's seven drums, from five circuits that are solved from their parts, and the mixer and amplifier behind them. All in volts and amperes, as in the machine.

mod code;
mod drawn;
mod mixer;
mod voices;

use drawn::{Drawn, at, listed, track, volume};
use mixer::{Hiss, Loads, Metal, VOICES};
use synth_dsp::made::Made;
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
/// How fast a voice's loudness follows a softer or harder stroke.
const TURN_S: f64 = 0.001;
/// Its share of a stroke when it has been told to end and has.
const ENDED: f64 = 1e-4;

#[derive(Clone, Copy)]
struct Life {
    awake: bool,
    quiet: u32,
    /// How long the stroke of each of its data lines still lasts, and the trigger's volts.
    left: [f64; 2],
    volts: f64,
    /// How loud each line's drum is to be, and is. 1: as the original plays it.
    goal: [f64; 2],
    loud: [f64; 2],
}
const STILL: Life = Life { awake: false, quiet: 0, left: [0.0; 2], volts: 0.0, goal: [1.0; 2], loud: [1.0; 2] };
/// How loud a sound is that two drums have made together: each as its own stroke, by its part in what opens the way for it.
#[inline]
fn shared(loud: [f64; 2], of: [f64; 2]) -> f64 {
    if loud[0] == loud[1] { return loud[0] }
    let [a, b] = of.map(|x| x.max(1e-9));
    (a * loud[0] + b * loud[1]) / (a + b)
}
/// How fast the envelope of the toms' noise falls, by its parts: C313, and what it runs down through.
fn room_s() -> f64 {
    let l = listed("swell");
    l.part("C313").number() * (l.part("R338").number() + l.part("R339").number())
}

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    settled: u32,
    turn: f64,
    loads: Loads,
    set: Set,
    bass: Drawn<2>,
    snare: Drawn<2>,
    toms: Drawn<0>,
    level: Drawn<2>,
    /// Volts at their op-amps with nothing struck.
    stands: [f64; 2],
    swell: Drawn<0>,
    /// What the toms' gates gave in the sample before.
    struck: [f64; 2],
    /// How much of each one's stroke is left in the envelope of the noise that they share, and how fast that goes.
    room: [f64; 2],
    fades: f64,
    cymbal: Drawn<2>,
    hats: Drawn<2>,
    /// Volts at C41, and whether the clock has ticked.
    counted: f64,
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
    life: [Life; VOICES],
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
        let mut toms = voices::toms(rate);
        let [low, high, _, _] = toms.next([0.0; 4]);
        toms.settle();
        let mut kit = Self {
            dt: 1.0 / rate, settled: (QUIET_S * rate) as u32, turn: 1.0 - (-1.0 / (TURN_S * rate)).exp(), set: Set::new(&HALF, &loads), loads,
            bass: voices::bass(rate), snare: voices::snare(rate), toms, level: voices::level(rate), stands: [low, high], swell: voices::swell(rate), struck: [0.0; 2], room: [0.0; 2], fades: (-1.0 / (room_s() * rate)).exp(), cymbal: voices::cymbal(rate), hats: voices::hats(rate),
            counted: 0.0, ticked: false, hiss: Hiss::new(rate), metal: Metal::new(rate), mixer: mixer::mixer(rate), by, plain, accents, awake: false, quiet: 0, life: [STILL; VOICES],
            #[cfg(test)]
            tone: None,
        };
        // the machine has been on for a while: what the choppers have made of the noise and the oscillators has charged the capacitors before them
        for _ in 0..(0.15 * rate) as usize {
            let (white, [high, low]) = (kit.hiss.next(), kit.metal.next());
            let [_] = kit.snare.next([0.0, 0.0, white]);
            let [_, _] = kit.swell.next([0.0, 0.0, NOISE_RESTS + white]);
            let [_] = kit.cymbal.next([0.0, 0.0, high, low]);
            let [_, _, _, _] = kit.hats.next([0.0, 0.0, 0.0, high, 0.0]);
        }
        for s in [&mut kit.snare.steps, &mut kit.swell.steps, &mut kit.cymbal.steps, &mut kit.hats.steps] { s.begins_here() }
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
    /// A stroke by a trigger of so many volts. `loud`: 1 as the original plays it.
    pub fn hit(&mut self, d: Drum, volts: f64, loud: f32) {
        let (of, line) = d.line();
        // what has been told to end is over when the next stroke comes, or that would begin as softly as the other ends
        if self.life[of as usize].goal == [0.0; 2] { self.rest(of as usize) }
        let life = &mut self.life[of as usize];
        if !life.awake { (life.goal, life.loud) = ([loud as f64; 2], [loud as f64; 2]) }
        life.goal[line] = loud as f64;
        (life.awake, life.quiet, life.volts) = (true, 0, volts);
        life.left[line] = PULSE_S;
        (self.awake, self.quiet) = (true, 0);
    }
    /// The tempo's clock, 48 times a beat, which is what ends an open hi-hat.
    pub fn tick(&mut self) { self.ticked = true }
    /// Ends all that sounds, within a few milliseconds.
    pub fn silence(&mut self) { for l in &mut self.life { l.goal = [0.0; 2] } }
    /// The same for what shares a knob with this drum.
    pub fn end(&mut self, d: Drum) { self.life[d.line().0 as usize].goal = [0.0; 2] }
    /// Whether anything sounds.
    pub fn awake(&self) -> bool { self.awake }
    /// One sample at the output jack.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS]) -> f32 {
        let ticked = std::mem::take(&mut self.ticked);
        if !self.awake { return 0.0 }
        if *k != self.set.of { self.set = Set::new(k, &self.loads) }
        let (set, dt, turn) = (self.set, self.dt, self.turn);
        let on = |of: Of, life: &[Life; VOICES]| life[of as usize].awake;
        // each circuit's data lines and trigger, and how much of it is heard
        let mut lines = [[0.0; 3]; VOICES];
        for (l, x) in self.life.iter_mut().zip(&mut lines) {
            for (loud, goal) in l.loud.iter_mut().zip(l.goal) { *loud += (goal - *loud) * turn }
            let pulses = l.left.each_mut().map(|left| { let on = *left > 0.5 * dt; *left = (*left - dt).max(0.0); on });
            *x = [pulses[0] as u8 as f64 * DATA, pulses[1] as u8 as f64 * DATA, if pulses[0] || pulses[1] { l.volts } else { 0.0 }];
        }
        #[cfg(test)]
        let tone = self.tone;
        #[cfg(not(test))]
        let tone = None;
        let white = if on(Of::Snare, &self.life) || on(Of::Toms, &self.life) { tone.unwrap_or_else(|| self.hiss.next()) } else { 0.0 };
        let [high, low] = if on(Of::Cymbal, &self.life) || on(Of::Hats, &self.life) { match tone { Some(x) => self.metal.filtered(x), None => self.metal.next() } } else { [0.0; 2] };
        let (mut volts, mut loud) = ([0.0; VOICES], self.life.map(|l| l.loud[0]));
        if on(Of::Bass, &self.life) {
            let [data, _, trigger] = lines[Of::Bass as usize];
            self.bass.turn(set.levels[Of::Bass as usize]);
            [volts[0]] = self.bass.next([data, trigger]);
        }
        if on(Of::Snare, &self.life) {
            let [data, _, trigger] = lines[Of::Snare as usize];
            self.snare.turn(set.levels[Of::Snare as usize]);
            [volts[1]] = self.snare.next([data, trigger, white]);
        }
        if on(Of::Toms, &self.life) {
            let [low, high, trigger] = lines[Of::Toms as usize];
            let [swell, room] = self.swell.next([self.struck[0], self.struck[1], NOISE_RESTS + white]);
            let [l, h, a, b] = self.toms.next([low, high, trigger, swell]);
            self.struck = [a, b];
            for (r, line) in self.room.iter_mut().zip([low, high]) { *r = if line > 0.0 { 1.0 } else { *r * self.fades } }
            let of = self.life[Of::Toms as usize].loud;
            self.level.turn(set.levels[Of::Toms as usize]);
            [volts[2]] = self.level.next([(l - self.stands[0]) * of[0], (h - self.stands[1]) * of[1], room * shared(of, self.room)]);
            loud[2] = 1.0;
        }
        if on(Of::Cymbal, &self.life) {
            let [data, _, trigger] = lines[Of::Cymbal as usize];
            self.cymbal.turn(set.levels[Of::Cymbal as usize]);
            [volts[3]] = self.cymbal.next([data, trigger, high, low]);
        }
        if on(Of::Hats, &self.life) {
            let [open, closed, trigger] = lines[Of::Hats as usize];
            let charge = if ticked { (TICK_V - self.counted).max(0.0) / CLOCK_R * TICK_S } else { 0.0 };
            self.hats.turn(set.levels[Of::Hats as usize]);
            let (opened, shut);
            [volts[4], self.counted, opened, shut] = self.hats.next([open, closed, trigger, high, charge / dt]);
            // the circuit adds them up: either is as loud as its envelope is above the half volt that its diode keeps back
            let of = self.life[Of::Hats as usize].loud;
            loud[4] = if of[0] == of[1] { of[0] } else { shared(of, [opened, shut].map(|x| (1.0 + ((x - 0.5) / 0.04).min(100.0).exp()).ln())) };
        }
        let mut sum = 0.0;
        for i in 0..VOICES {
            let l = &mut self.life[i];
            if !l.awake { continue }
            let amperes = volts[i] * self.by[i];
            sum += amperes * loud[i];
            // a knob that is down hides what sounds
            let (sounds, struck) = (amperes.abs() > QUIET_A[i] * (self.set.of[i] as f64).max(1e-3), l.left != [0.0; 2]);
            l.quiet = if sounds || struck { 0 } else { l.quiet + 1 };
            if l.goal == [0.0; 2] && l.loud.iter().all(|l| *l < ENDED) || l.quiet > self.settled { self.rest(i) }
        }
        self.mixer.turn(set.out);
        let [y] = self.mixer.next([sum]);
        self.quiet = if y.abs() < QUIET_V && self.life.iter().all(|l| !l.awake) { self.quiet + 1 } else { 0 };
        if self.quiet > self.settled { self.hush() }
        y as f32
    }
    /// One circuit as when it was switched on, for when it has fallen silent.
    fn rest(&mut self, i: usize) {
        self.life[i] = STILL;
        match i {
            0 => self.bass.settle(),
            1 => self.snare.settle(),
            2 => { self.toms.settle(); self.level.settle(); self.swell.settle(); (self.struck, self.room) = ([0.0; 2], [0.0; 2]) }
            3 => self.cymbal.settle(),
            _ => { self.hats.settle(); self.counted = 0.0 }
        }
    }
    fn hush(&mut self) {
        self.mixer.settle();
        (self.awake, self.quiet) = (false, 0);
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for i in 0..VOICES { self.rest(i) }
        self.hush();
        self.hiss.renew();
        self.metal.renew();
        self.ticked = false;
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> [usize; 8] { [&self.bass.steps, &self.snare.steps, &self.toms.steps, &self.level.steps, &self.swell.steps, &self.cymbal.steps, &self.hats.steps, &self.mixer.steps].map(|s| s.missed) }
}
/// R6.
const CLOCK_R: f64 = 15e3;
/// Steps a second that bring the trigger's circuit to rest in a few of them.
const SLOW_HZ: f64 = 20.0;

#[cfg(test)]
mod tests;
