//! Echo-Bo81: an echo from one delay chip for a battery, with a compander round it, after the Boss DM-2 in the form it had from 1982 on. `pedal_echo/circuits.rs` has its circuits, its
//! foot switch and its clock; the chips are `bucket` and `compander`. `notes/echo-bo81.md` has the sources, and says what is assumed.
//!
//! It is one pedal with one input, so a stereo sound goes in as the sum of its sides.
use crate::{bucket::Buckets, compander::{Compressor, Expander}, foot_switch::Foot, oversample::Doubled};
use circuits::{AMPLIFIER, CHIP, Circuits, Clock, LATE};
use std::sync::LazyLock;

mod circuits;

/// Volts at the jack for a full-scale host sample, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
pub const VOLTS: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// Clock periods on the way through the chip.
const PERIODS: f64 = 0.5 * CHIP.stages as f64;
static CLOCK: LazyLock<Clock> = LazyLock::new(Clock::new);

/// Seconds of delay with REPEAT RATE turned so far, 0 to 1: the further, the shorter.
pub fn delay(turn: f64) -> f64 { PERIODS * CLOCK.period(CLOCK.pot * (1.0 - turn.clamp(0.0, 1.0))) }
/// How far it is turned for so many seconds, as far as it goes.
pub fn turn(seconds: f64) -> f64 { 1.0 - CLOCK.ohms(seconds / PERIODS) / CLOCK.pot }
/// The time nearest to so many `seconds` that the knob has: that, or half or double it and so on, which still is in time. It reaches every length so.
pub fn in_time(seconds: f64) -> f64 {
    let (mut time, [most, least]) = (seconds.clamp(1e-3, 1e3), [0.0, 1.0].map(delay));
    while time > most { time /= 2.0 }
    while time < least { time *= 2.0 }
    time
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Seconds of delay, which REPEAT RATE sets.
    pub time: f64,
    /// How far INTENSITY and ECHO are turned.
    pub intensity: f32,
    pub echo: f32,
    /// The foot switch. Off, the echo is cut before both knobs, so it ends at once and nothing goes round.
    pub on: bool,
}
impl Default for Settings {
    fn default() -> Self { Self { time: 0.25, intensity: 0.4, echo: 0.7, on: true } }
}

/// Samples of the pedal's own rate from one look at the clock to the next.
const KNOT: usize = 16;
/// Seconds that INTENSITY and ECHO take to get where they are turned to, and REPEAT RATE.
const KNOB_S: f64 = 8e-3;
const RATE_S: f64 = 20e-3;
/// The pedal's own rate is at least so many hertz, which the delay chip's sums ask for; what comes before the chips goes at least at the other, as two amplifiers cut off there.
const LEAST: f32 = 80e3;
const QUICK: f64 = 160e3;
/// Volts below which nothing is heard any more, and for how many seconds that has to last until the pedal rests: longer than a sound can be on its way.
const HUSH: f32 = 2e-6;
const PATIENCE_S: f64 = 0.5;
/// Seconds of delay, and what INTENSITY sends back where the echo begins to go on by itself: the longer the delay, the more treble the slow clock takes at each round.
const ONSET: [(f64, f32); 5] = [(0.018, 0.3), (0.06, 0.33), (0.12, 0.41), (0.2, 0.47), (0.3, 0.625)];
fn onset(time: f64) -> f32 {
    let i = ONSET.iter().rposition(|o| o.0 <= time).unwrap_or(0).min(ONSET.len() - 2);
    let ((a, from), (b, to)) = (ONSET[i], ONSET[i + 1]);
    from + (to - from) * ((time - a) / (b - a)).clamp(0.0, 1.0) as f32
}

/// What INTENSITY sends back, as a share of what it does all the way up: on the way there its wiper has ohms of its own before the 22 k.
fn sent(turn: f32) -> f32 {
    let x = turn.clamp(0.0, 1.0);
    x * 22.0 / (22.0 + 50.0 * x * (1.0 - x))
}
/// Up by so many doublings, played, and down again.
fn raised(levels: &mut [Doubled], x: f32, play: &mut impl FnMut(f32) -> f32) -> f32 {
    let Some((first, more)) = levels.split_first_mut() else { return play(x) };
    let y = first.up(x).map(|x| raised(more, x, play));
    first.down(y)
}

pub struct PedalEcho {
    rate: f64,
    /// What a host below 80 kHz needs to get there.
    levels: Box<[Doubled]>,
    settings: Settings,
    /// Nothing played yet, or not for a while: everything is at once where the settings want it.
    fresh: bool,
    resting: bool,
    quiet: usize,
    /// Up once more for all that comes before the chip, and down for the dry sound. What goes into the chip has no treble left.
    sharp: Option<Doubled>,
    circuits: Circuits,
    compressor: Compressor,
    chip: Buckets<1>,
    expander: Expander,
    /// Volts at rest: before the chip, after its filters, the compressor's and the expander's, which their offset makes, the jack, and the first amplifier's.
    rests: [f64; 6],
    /// Of the volts over R13, and what came back in the last two samples.
    share: f32,
    back: [f32; 2],
    foot: Foot,
    /// Ohms of REPEAT RATE, and shares of INTENSITY and ECHO, on their way to where they are turned.
    ohms: f64,
    pots: [f64; 2],
    still: bool,
    /// Seconds of the clock, and by how much more in the next sample.
    period: [f64; 2],
    at: usize,
    /// Volts after each stage, as the script's tables have them.
    #[cfg(test)]
    seen: [f32; 7],
}

impl PedalEcho {
    pub fn new(sample_rate: f32) -> Self {
        // read here, as its first use would else be while it plays, where nothing may take memory
        LazyLock::force(&CLOCK);
        let mut doublings = 0;
        while sample_rate * ((1 << doublings) as f32) < LEAST && doublings < 6 { doublings += 1 }
        let rate = sample_rate as f64 * (1 << doublings) as f64;
        let fine = if rate < QUICK { 2 } else { 1 };
        let circuits = Circuits::at(rate, fine);
        let [squeeze, spread] = [circuits::squeeze(), circuits::spread()];
        let (mut compressor, mut expander) = (Compressor::new(&squeeze, rate * fine as f64), Expander::new(&spread, rate));
        let of = |s: &crate::steps::Steps<1>, i: usize| { let mut s = s.clone(); s.process(); s.output(i)[0] };
        compressor.rest();
        let rests = [of(&circuits.before, 0), of(&circuits.after, 0), compressor.process(0.0) as f64, expander.process(0.0) as f64, of(&circuits.output, 1), of(&circuits.input, 0)];
        compressor.rest();
        expander.clear();
        Self {
            rate, levels: (0..doublings).map(|_| Doubled::default()).collect(),
            settings: Settings::default(), fresh: true, resting: true, quiet: 0,
            sharp: (fine == 2).then(Doubled::default),
            circuits, compressor, chip: Buckets::new(&CHIP, rate), expander, rests,
            share: circuits::back(), back: [0.0; 2], foot: circuits::foot(), ohms: 0.0, pots: [0.0; 2], still: false, period: [100e-6, 0.0], at: 0,
            #[cfg(test)]
            seen: [0.0; 7],
        }
    }
    /// As a new one, without taking memory: it rests until a sound comes, wherever INTENSITY stands. The knobs are at once where the next settings want them.
    pub fn clear(&mut self) {
        self.levels.iter_mut().chain(&mut self.sharp).for_each(Doubled::clear);
        self.circuits.reset();
        self.compressor.rest();
        self.expander.clear();
        self.chip.renew();
        (self.back, self.at, self.quiet, self.fresh, self.resting) = ([0.0; 2], 0, 0, true, true);
    }
    fn goal(&self) -> (f64, [f64; 2]) {
        (CLOCK.ohms(self.settings.time / PERIODS), [self.settings.intensity, self.settings.echo].map(|x| x.clamp(0.0, 1.0) as f64))
    }
    fn begin(&mut self) {
        (self.ohms, self.pots) = self.goal();
        self.foot.set(self.settings.on);
        self.circuits.turn(self.pots, self.foot.siemens());
        self.period = [CLOCK.period(self.ohms), 0.0];
        (self.fresh, self.still) = (false, true);
    }

    /// One sample of the pedal's own rate: volts at the jack, the same way up as what came in.
    #[inline]
    fn step(&mut self, volts: f32, ohms: f64, pots: [f64; 2], ease: f64) -> f32 {
        if self.at == 0 {
            let seconds = KNOT as f64 / self.rate;
            self.ohms = if (self.ohms - ohms).abs() < 1.0 { ohms } else { self.ohms + (ohms - self.ohms) * (1.0 - (-seconds / RATE_S).exp()) };
            self.period[1] = (CLOCK.period(self.ohms) - self.period[0]) / KNOT as f64;
        }
        self.at = (self.at + 1) % KNOT;
        let on = self.settings.on;
        if !self.still {
            for (x, to) in self.pots.iter_mut().zip(pots) { *x = if (*x - to).abs() < 1e-5 { to } else { *x + (to - *x) * ease } }
            let foot = self.foot.next(on, 1.0 / self.rate);
            self.circuits.turn(self.pots, foot);
            self.still = self.pots == pots && self.foot.stands(on);
        }

        // what came back a sample ago goes in: the chip is a thousand samples and more late anyway
        let [from, to] = self.back;
        let (circuits, compressor, mut into) = (&mut self.circuits, &mut self.compressor, 0.0);
        let rests = self.rests;
        #[cfg(test)]
        let mut small = 0.0;
        let mut first = |volts: f32, back: f32| {
            circuits.input.input(0, 0, volts as f64);
            circuits.input.process();
            let pressed = compressor.process(circuits.input.output(1)[0] as f32 + back) as f64 - rests[2];
            circuits.before.input(0, 0, AMPLIFIER + pressed);
            circuits.before.process();
            into = (circuits.before.output(0)[0] - rests[0]) as f32;
            #[cfg(test)]
            { small = pressed as f32 }
            (circuits.input.output(0)[0] - rests[5]) as f32
        };
        let lifted = match &mut self.sharp {
            // nothing that comes back lies above 5 kHz, so a straight line will do between its samples
            Some(d) => { let [a, b] = d.up(volts); let y = [first(a, 0.5 * (from + to)), first(b, to)]; d.down(y) }
            None => first(volts, to),
        };

        self.period[0] += self.period[1];
        let [late] = self.chip.out(1.0 / self.period[0]);
        self.chip.put([into]);
        for i in 0..2 { self.circuits.after.input(i, 0, LATE + late as f64) }
        self.circuits.after.process();
        let late = (self.circuits.after.output(0)[0] - self.rests[1]) as f32;
        let big = self.expander.process(late) as f64 - self.rests[3];
        let output = &mut self.circuits.output;
        output.input(0, 0, AMPLIFIER + big);
        output.input(1, 0, self.rests[5] + lifted as f64);
        output.process();
        self.back = [to, self.share * output.output(0)[0] as f32];
        let out = (output.output(1)[0] - self.rests[4]) as f32;
        #[cfg(test)]
        { self.seen = [lifted, small, into, late, big as f32, output.output(0)[0] as f32, out] }
        self.quiet = if volts.abs().max(out.abs()).max(big.abs() as f32) > HUSH { 0 } else { self.quiet + 1 };
        out
    }

    pub fn process(&mut self, settings: &Settings, left: &mut [f32], right: &mut [f32]) {
        if *settings != self.settings { (self.settings, self.still) = (*settings, false) }
        let ((ohms, pots), ease, patience) = (self.goal(), 1.0 - (-1.0 / (KNOB_S * self.rate)).exp(), (PATIENCE_S * self.rate) as usize);
        // whether it rests is asked at every sample, as the host's blocks mustn't decide where the chip's clock starts
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let x = (0.5 * VOLTS * (*l + *r)).clamp(-MOST, MOST);
            if self.resting {
                if x.abs() <= HUSH {
                    (*l, *r) = (0.0, 0.0);
                    continue;
                }
                self.resting = false;
            }
            if self.fresh { self.begin() }
            let mut levels = std::mem::take(&mut self.levels);
            let y = raised(&mut levels, x, &mut |x| self.step(x, ohms, pots, ease)) / VOLTS;
            self.levels = levels;
            (*l, *r) = (y, y);
            if self.quiet > patience { self.clear() }
        }
    }

    /// Samples that each circuit has not found.
    #[cfg(test)]
    fn missed(&self) -> [usize; 4] { let c = &self.circuits; [&c.input, &c.before, &c.after, &c.output].map(|s| s.missed) }

    /// How many seconds the sound goes on after the input ends; none if it doesn't end by itself.
    pub fn tail_s(&self) -> Option<f32> {
        let s = &self.settings;
        if !s.on { return Some(0.6) }
        let again = sent(s.intensity) / onset(s.time);
        if again > 0.97 { return None }
        // until it is 72 dB softer, and what the capacitors still hold
        Some(1.0 + 1.1 * s.time as f32 * (1.0 + if again > 0.01 { -8.3 / again.ln() } else { 0.0 }))
    }
}

#[cfg(test)]
#[path = "pedal_echo/tests.rs"]
mod tests;
