//! Chorus-Bo79: the small chorus with two knobs, after the Boss CE-2: one delay chip whose clock follows a triangle, and the dry sound beside it. `pedal_chorus/circuits.rs` has its circuits, its
//! triangle and its clock; the chip is `bucket`. `notes/chorus-bo79.md` has the sources, and says what is assumed.
//!
//! It is one pedal with one input and one output, so a stereo sound goes in as the sum of its sides, and both sides get the same.
use crate::{bucket::Buckets, foot_switch::Foot, oversample::Doubled};
use circuits::{CHIP, Circuits, LATE, Triangle, period};
use std::sync::LazyLock;

mod circuits;

/// Volts at the jack for a full-scale host sample, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
pub const VOLTS: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// Seconds after its input ends until only what nobody hears is left.
pub const TAIL_S: f32 = 1.0;
static TRIANGLE: LazyLock<Triangle> = LazyLock::new(Triangle::new);

/// Hertz with RATE turned so far, 0 to 1.
pub fn hertz(turn: f64) -> f64 { TRIANGLE.hertz(turn.clamp(0.0, 1.0)) }
/// How far it is turned for so many hertz, as far as it goes.
pub fn turn(hz: f64) -> f64 {
    let [mut low, mut high] = [0.0, 1.0];
    for _ in 0..40 { let mid = 0.5 * (low + high); if hertz(mid) < hz { low = mid } else { high = mid } }
    if hz <= hertz(0.0) { 0.0 } else { high }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// How far RATE and DEPTH are turned.
    pub rate: f32,
    pub depth: f32,
    /// The foot switch. Off, the chorus is cut; the dry sound goes through the pedal all the same.
    pub on: bool,
}
impl Default for Settings {
    fn default() -> Self { Self { rate: 0.5, depth: 0.5, on: true } }
}

/// Samples of the pedal's own rate from one look at the triangle to the next.
const KNOT: usize = 16;
/// Seconds that both knobs take to get where they are turned to.
const KNOB_S: f64 = 8e-3;
/// The pedal's own rate is at least so many hertz, which the delay chip's sums ask for; what comes before the chip goes at least at the other, as an amplifier cuts off there.
const LEAST: f32 = 80e3;
const QUICK: f64 = 160e3;
/// Volts below which nothing is heard any more, and for how many seconds that has to last until the pedal rests: longer than a sound is on its way.
const HUSH: f32 = 2e-6;
const PATIENCE_S: f64 = 0.1;

/// Up by so many doublings, played, and down again.
fn raised(levels: &mut [Doubled], x: f32, play: &mut impl FnMut(f32) -> f32) -> f32 {
    let Some((first, more)) = levels.split_first_mut() else { return play(x) };
    let y = first.up(x).map(|x| raised(more, x, play));
    first.down(y)
}

pub struct PedalChorus {
    rate: f64,
    /// What a host below 80 kHz needs to get there.
    levels: Box<[Doubled]>,
    settings: Settings,
    /// Nothing played yet, or not for a while: everything is at once where the settings want it.
    fresh: bool,
    resting: bool,
    quiet: usize,
    /// Up once more for all that comes before the chip, and down for the dry sound; and down for what goes into the chip, so that both are as late.
    sharp: Option<[Doubled; 2]>,
    circuits: Circuits,
    chip: Buckets<1>,
    /// Volts at rest: of the first amplifier, the chip's input, the second low-pass, the jack.
    rests: [f64; 4],
    foot: Foot,
    still: bool,
    /// It swings on in silence, and while the chorus is off.
    triangle: Triangle,
    /// RATE and DEPTH, on their way to where they are turned.
    pots: [f64; 2],
    /// Seconds of the clock, and by how much more in the next sample.
    period: [f64; 2],
    at: usize,
    /// Volts after each stage, as the script's tables have them.
    #[cfg(test)]
    seen: [f32; 4],
}

impl PedalChorus {
    pub fn new(sample_rate: f32) -> Self {
        let mut doublings = 0;
        while sample_rate * ((1 << doublings) as f32) < LEAST && doublings < 6 { doublings += 1 }
        let rate = sample_rate as f64 * (1 << doublings) as f64;
        let fine = if rate < QUICK { 2 } else { 1 };
        let circuits = Circuits::at(rate, fine);
        Self {
            rate, levels: (0..doublings).map(|_| Doubled::default()).collect(),
            settings: Settings::default(), fresh: true, resting: true, quiet: 0,
            sharp: (fine == 2).then(Default::default),
            rests: circuits.rests(), circuits, chip: Buckets::new(&CHIP, rate), foot: circuits::foot(), still: false,
            triangle: *TRIANGLE, pots: [0.5; 2], period: [period(4.5), 0.0], at: 0,
            #[cfg(test)]
            seen: [0.0; 4],
        }
    }
    /// As a new one, without taking memory. The knobs are at once where the next settings want them.
    pub fn clear(&mut self) {
        self.hush();
        (self.triangle, self.pots) = (*TRIANGLE, [0.5; 2]);
        self.period = [period(self.triangle.volts), 0.0];
        self.at = 0;
    }
    /// Nothing sounds any more; the triangle swings on.
    fn hush(&mut self) {
        self.levels.iter_mut().chain(self.sharp.iter_mut().flatten()).for_each(Doubled::clear);
        for s in self.circuits.all() { s.reset() }
        self.chip.renew();
        (self.quiet, self.fresh, self.resting) = (0, true, true);
    }
    fn goal(&self) -> [f64; 2] { [self.settings.rate, self.settings.depth].map(|x| x.clamp(0.0, 1.0) as f64) }
    fn begin(&mut self) {
        self.pots = self.goal();
        self.foot.set(self.settings.on);
        self.circuits.open(self.foot.siemens());
        (self.fresh, self.still) = (false, true);
    }
    /// The triangle and the clock, sixteen samples on.
    fn swing(&mut self, goal: [f64; 2]) {
        let seconds = KNOT as f64 / self.rate;
        let ease = 1.0 - (-seconds / KNOB_S).exp();
        for (x, to) in self.pots.iter_mut().zip(goal) { *x += (to - *x) * ease }
        self.triangle.step(self.pots[0], self.pots[1], seconds);
        self.period[1] = (period(self.triangle.volts) - self.period[0]) / KNOT as f64;
    }

    /// One sample of the pedal's own rate: volts at the jack, the same way up as what came in.
    #[inline]
    fn step(&mut self, volts: f32, goal: [f64; 2]) -> f32 {
        if self.at == 0 { self.swing(goal) }
        self.at = (self.at + 1) % KNOT;
        if !self.still {
            let siemens = self.foot.next(self.settings.on, 1.0 / self.rate);
            self.circuits.open(siemens);
            self.still = self.foot.stands(self.settings.on);
        }

        let (circuits, rests) = (&mut self.circuits, self.rests);
        let mut first = |volts: f32| {
            circuits.input.input(0, 0, volts as f64);
            circuits.input.process();
            let lifted = circuits.input.output(0)[0];
            circuits.before.input(0, 0, lifted);
            circuits.before.process();
            [(lifted - rests[0]) as f32, (circuits.before.output(0)[0] - rests[1]) as f32]
        };
        let [lifted, into] = match &mut self.sharp {
            Some([dry, wet]) => { let [a, b] = dry.up(volts).map(&mut first); [dry.down([a[0], b[0]]), wet.down([a[1], b[1]])] }
            None => first(volts),
        };

        self.period[0] += self.period[1];
        let [late] = self.chip.out(1.0 / self.period[0]);
        self.chip.put([into]);
        self.circuits.after.input(0, 0, LATE + late as f64);
        self.circuits.after.process();
        let wet = self.circuits.after.output(0)[0] - self.rests[2];
        self.circuits.mix(wet, lifted as f64);
        self.circuits.output.process();
        let out = (self.circuits.output.output(0)[0] - self.rests[3]) as f32;
        #[cfg(test)]
        { self.seen = [lifted, into, wet as f32, out] }
        self.quiet = if volts.abs().max(out.abs()).max(wet.abs() as f32) > HUSH { 0 } else { self.quiet + 1 };
        out
    }

    /// One of the host's samples while it rests: the triangle goes as far on as if it had played.
    fn idle(&mut self, goal: [f64; 2]) {
        for _ in 0..1 << self.levels.len() {
            if self.at == 0 { self.swing(goal) }
            self.at = (self.at + 1) % KNOT;
            self.period[0] += self.period[1];
        }
    }

    pub fn process(&mut self, settings: &Settings, left: &mut [f32], right: &mut [f32]) {
        if *settings != self.settings { (self.settings, self.still) = (*settings, false) }
        let (goal, patience) = (self.goal(), (PATIENCE_S * self.rate) as usize);
        // whether it rests is asked at every sample, as the host's blocks mustn't decide where the chip's clock starts
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let x = (0.5 * VOLTS * (*l + *r)).clamp(-MOST, MOST);
            if self.resting {
                if x.abs() <= HUSH {
                    self.idle(goal);
                    (*l, *r) = (0.0, 0.0);
                    continue;
                }
                self.resting = false;
            }
            if self.fresh { self.begin() }
            let mut levels = std::mem::take(&mut self.levels);
            let y = raised(&mut levels, x, &mut |x| self.step(x, goal)) / VOLTS;
            self.levels = levels;
            (*l, *r) = (y, y);
            if self.quiet > patience { self.hush() }
        }
    }

    /// Samples that each circuit has not found.
    #[cfg(test)]
    fn missed(&self) -> [usize; 4] { let c = &self.circuits; [&c.input, &c.before, &c.after, &c.output].map(|s| s.missed) }
}

#[cfg(test)]
#[path = "pedal_chorus/tests.rs"]
mod tests;
