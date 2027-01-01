//! A bucket-brigade delay chip: a row of capacitors that hand a sound on at each tick of a clock. It samples at the clock's own rate, whatever the host's, so what
//! lies above half the clock folds back, images of the sound stand round the clock, and a clock that moves bends the pitch of what is inside, all as in the chip.
//!
//! It is the chip alone. Filters, feedback, a compander and what makes the clock are the caller's. In each sample, ask for what comes `out` first and then `put` in
//! what goes in: the two are never in the same sample's sums, so a circuit round the chip can feed one back into the other without solving for it.
//!
//! ```
//! use synth_dsp::bucket::{Buckets, Chip};
//! let mut chip = Buckets::<1>::new(&Chip::MN3007, 96_000.0);
//! let clock = chip.clock_for(5e-3);
//! let mut wet = [0.0];
//! for i in 0..1000 {
//!     wet = chip.out(clock);
//!     chip.put([(i as f32 * 0.01).sin() + 0.3 * wet[0]]);
//! }
//! ```
//!
//! Run it at double the host's rate or more: it passes what lies below 0.21 of its sample rate. Volts are the chip's own, round its best bias.
//!
//! The way from the host's samples to the clock's and back is the idea of Holters and Parker (DAFx 2018), with a fixed filter in place of the pedal's own, so that the
//! pedal's can be any circuit. What the chip does to a sound beside delaying it is after Raffel and Smith (DAFx 2010) and the makers' data sheets.
use crate::Noise;
use std::f64::consts::PI;
use std::sync::LazyLock;

/// What tells one chip from another.
#[derive(Clone, Copy, Debug)]
pub struct Chip {
    /// A sound takes half as many clock periods as there are stages.
    pub stages: usize,
    /// How many times louder a soft sound comes out.
    pub gain: f32,
    /// Volts from the best bias to where nothing more goes in, either way; and how sudden that is: an odd number, 3 the softest.
    pub window: f32,
    pub corner: u32,
    /// The even harmonics: this much of the square, for each volt.
    pub lean: f32,
    /// What all stages together leave behind for the next sample: at a slow clock, and how much more for each megahertz.
    pub spill: [f32; 2],
    /// Two rows in one case that take turns, each on the clock's other half. A tick is then one of either, `stages` are those of both, and the two outputs are mixed.
    pub twin: bool,
    /// Treble lost as a shelf that begins far below the clock: this share of a sound follows slowly, and keeps so much of itself from one sample to the next.
    pub lag: [f32; 2],
    /// Its noise in every sample of its clock, in volts rms. Spread over half the clock's rate, so a faster clock leaves less of it to hear.
    pub hiss: f32,
}
impl Chip {
    /// One of the two halves of a Reticon SAD1024; also an SAD512. Its loss is from the curve at 1 MHz; what is left at a slow clock, and the noise, are assumed. The gain is that
    /// without a load, behind 900 ohms.
    pub const SAD1024: Self = Self { stages: 512, twin: false, gain: 1.254, window: 1.886, corner: 3, lean: 0.0, spill: [0.05, 0.36], lag: [0.0; 2], hiss: 0.35e-3 };
    /// Panasonic's of 1024 stages, at 15 V.
    pub const MN3007: Self = Self { stages: 1024, twin: false, gain: 1.04, window: 3.312, corner: 5, lean: 0.0058, spill: [0.1, 0.0], lag: [0.0; 2], hiss: 0.39e-3 };
    /// 4096 stages, at 15 V.
    pub const MN3005: Self = Self { stages: 4096, twin: false, gain: 1.13, window: 2.487, corner: 11, lean: 0.0052, spill: [0.11, 0.0], lag: [0.0; 2], hiss: 0.6e-3 };
    /// 1024 stages, at 5 V. At 9 V its window is about twice as wide: `Chip { window: 1.9, ..Chip::MN3207 }`.
    pub const MN3207: Self = Self { stages: 1024, twin: false, gain: 1.2, window: 0.971, corner: 5, lean: 0.0166, spill: [0.13, 0.0], lag: [0.0; 2], hiss: 0.17e-3 };
    /// 512 stages, at 5 V.
    pub const MN3204: Self = Self { stages: 512, twin: false, gain: 1.01, window: 1.376, corner: 5, lean: 0.0134, spill: [0.08, 0.0], lag: [0.0; 2], hiss: 0.17e-3 };
    /// 4096 stages for a battery, at 5 V. Its treble is a fit to both curves of its sheet, within 0.6 dB up to half the clock.
    pub const MN3205: Self = Self { stages: 4096, twin: false, gain: 1.113, window: 0.923, corner: 5, lean: 0.0476, spill: [0.0; 2], lag: [0.376, 0.571], hiss: 0.3e-3 };

    /// Panasonic's with two rows of 512, at 15 V, as the A/DA Flanger has it: both rows get one sound, and their outputs are joined behind 32 kOhm each. Its clock here is twice that of a row.
    /// By its sheet, which ends at a row's clock of 200 kHz; what it loses above that is the caller's to say.
    pub const MN3010: Self = Self { stages: 1024, twin: true, gain: 0.88, window: 3.35, corner: 11, lean: 0.0064, spill: [0.04, 0.0], lag: [0.0; 2], hiss: 0.47e-3 };

    /// What one stage's worth of sound comes out as.
    #[inline]
    pub(crate) fn bend(&self, x: f32) -> f32 {
        let v = (x / self.window).clamp(-1.0, 1.0);
        let (mut left, mut square, mut power) = (self.corner / 2, v * v, v);
        while left > 0 {
            if left & 1 == 1 { power *= square }
            square *= square;
            left >>= 1;
        }
        let x = v * self.window;
        self.window * (v - power / self.corner as f32) + self.lean * x * x
    }
}

/// How many of the host's samples one of the clock's is made of, and the other way round.
const TAPS: usize = 12;
const PHASES: usize = 256;
/// Samples between putting something in and the earliest that it can come out.
const LEAST: f64 = TAPS as f64 + 0.5;

/// For places between two samples: the weights of a value there, and what is still missing of a step there.
struct Tables {
    value: Box<[[f32; TAPS]; PHASES + 1]>,
    step: Box<[[f32; TAPS]; PHASES + 1]>,
}
static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let half = (TAPS / 2) as f64;
    let bessel = |x: f64| (1..30).fold((1.0, 1.0), |(sum, term), k| { let t = term * (x / 2.0 / k as f64).powi(2); (sum + t, t) }).0;
    // down by about 95 dB from 0.79 of the rate, where what would fold onto the lowest 0.21 begins
    let kernel = |t: f64| {
        if t.abs() >= half { return 0.0 }
        let sinc = if t == 0.0 { 1.0 } else { (PI * t).sin() / (PI * t) };
        sinc * bessel(9.6 * (1.0 - (t / half).powi(2)).sqrt()) / bessel(9.6)
    };
    // its integral, by Simpson's rule in the steps of the table
    let mut sums = vec![0.0; TAPS * PHASES + 1];
    for i in 1..sums.len() {
        let (a, b) = ((i - 1) as f64 / PHASES as f64 - half, i as f64 / PHASES as f64 - half);
        sums[i] = sums[i - 1] + (kernel(a) + 4.0 * kernel(0.5 * (a + b)) + kernel(b)) / (6.0 * PHASES as f64);
    }
    let whole = sums[TAPS * PHASES];
    let mut t = Tables { value: Box::new([[0.0; TAPS]; PHASES + 1]), step: Box::new([[0.0; TAPS]; PHASES + 1]) };
    for p in 0..=PHASES {
        let at = p as f64 / PHASES as f64;
        let w: [f64; TAPS] = std::array::from_fn(|i| kernel(i as f64 - half + at));
        let sum: f64 = w.iter().sum();
        t.value[p] = w.map(|w| (w / sum) as f32);
        t.step[p] = std::array::from_fn(|i| (sums[(i + 1) * PHASES - p] / whole - 1.0) as f32);
    }
    t
});
#[inline]
fn between(rows: &[[f32; TAPS]; PHASES + 1], at: f64) -> [f32; TAPS] {
    let x = (at * PHASES as f64).clamp(0.0, PHASES as f64 - 1e-6);
    let (row, t) = (x as usize, x.fract() as f32);
    let (a, b) = (&rows[row], &rows[row + 1]);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Counts the ticks of a clock. The one at the chip's input runs some samples behind the one at its output, over the same periods.
#[derive(Clone, Copy, Default)]
struct Ticks {
    phase: f64,
    count: u32,
}

/// `C` equal chips on one clock: 2 for the two sides of a stereo sound.
#[derive(Clone)]
pub struct Buckets<const C: usize> {
    chip: Chip,
    rate: f64,
    fastest: f64,
    tables: &'static Tables,
    /// What was sampled, by the count of the clock's ticks.
    held: Box<[[f32; C]]>,
    ahead: Ticks,
    behind: Ticks,
    /// Clock periods in each of the last samples, for the clock that runs behind.
    periods: [f64; TAPS],
    /// The last samples that went in, twice over, so that they always lie in one piece; and what the steps of the output still lack in those to come.
    came: [[f32; C]; 2 * TAPS],
    lacks: [[f32; C]; TAPS],
    at: usize,
    now: [f32; C],
    /// What the newer of two rows gave at the last tick: at the next it is the older one.
    newer: [f32; C],
    /// The part of the sound that follows slowly.
    slow: [f32; C],
    /// The chip's volts at rest, off its best bias, and what comes out of that.
    bias: f32,
    rest: f32,
    hiss: Option<Noise>,
    leak: f32,
    high: bool,
}

impl<const C: usize> Buckets<C> {
    pub fn new(chip: &Chip, sample_rate: f64) -> Self {
        assert!(chip.stages % 2 == 0 && chip.stages >= 64 && chip.corner % 2 == 1 && chip.corner > 1);
        Self {
            chip: *chip,
            rate: sample_rate,
            fastest: (0.5 * chip.stages as f64 - 0.5) / LEAST,
            tables: &TABLES,
            held: vec![[0.0; C]; (chip.stages / 2 + 8).next_power_of_two()].into(),
            ahead: Ticks::default(),
            behind: Ticks::default(),
            periods: [0.0; TAPS],
            came: [[0.0; C]; 2 * TAPS],
            lacks: [[0.0; C]; TAPS],
            at: 0,
            now: [0.0; C],
            newer: [0.0; C],
            slow: [0.0; C],
            bias: 0.0,
            rest: 0.0,
            hiss: None,
            leak: 0.0,
            high: false,
        }
    }
    /// Seconds that a sound takes at this clock, in hertz.
    pub fn delay_at(&self, clock: f64) -> f64 { 0.5 * self.chip.stages as f64 / clock }
    /// The clock for a delay in seconds.
    pub fn clock_for(&self, delay: f64) -> f64 { 0.5 * self.chip.stages as f64 / delay }
    /// The fastest clock it follows, in hertz: a sound needs 12.5 samples to get through. A faster one counts as this.
    pub fn fastest(&self) -> f64 { self.fastest * self.rate }
    /// Volts by which the bias is off its best.
    pub fn bias(&mut self, volts: f32) {
        self.bias = volts;
        self.rest = self.chip.bend(volts);
    }
    /// Whether the chip's own noise is in the sound. It is there in silence too.
    pub fn hiss(&mut self, on: bool) {
        self.hiss = on.then(|| Noise::new(0x2f6e_2b1d));
    }
    /// The clock in what comes out: volts either way, when the two outputs aren't balanced. It costs as much again as the steps of the sound.
    pub fn leak(&mut self, volts: f32) {
        self.leak = volts;
    }

    /// The first half of a sample: what comes out, at a clock of so many hertz.
    #[inline]
    pub fn out(&mut self, clock: f64) -> [f32; C] {
        // in this order, as a clock that is no number has to become one too
        let periods = (clock / self.rate).max(1e-6).min(self.fastest);
        self.periods[self.at] = periods;
        let lost = self.chip.spill[0] + self.chip.spill[1] * (periods * self.rate * 1e-6) as f32;
        // what is left behind at one stage after another adds up to these shares of the samples before
        let share = [1.0, lost, lost * lost / 2.0, lost * lost * lost / 6.0];
        let scale = 1.0 / share.iter().sum::<f32>();
        let share = share.map(|x| x * scale);

        let (from, to) = (self.ahead.phase, self.ahead.phase + periods);
        let mask = self.held.len() - 1;
        // the two outputs take turns, and the next sample comes with the first of them
        let halves = 2.0 * from;
        let mut half = halves.floor() + 1.0;
        while half <= 2.0 * to {
            let next = half as u64 % 2 == 1;
            if next || self.leak != 0.0 {
                let mut goal = self.now;
                if next {
                    let newest = self.ahead.count.wrapping_add(half as u32 / 2 + 1).wrapping_sub(self.chip.stages as u32 / 2) as usize;
                    let row = |newest: usize, every: usize, c: usize| share.iter().enumerate().map(|(k, s)| s * self.held[newest.wrapping_sub(every * k) & mask][c]).sum::<f32>();
                    for (c, goal) in goal.iter_mut().enumerate() {
                        *goal = self.leak + if self.chip.twin {
                            // of two rows, the one whose turn it is, and the other still as it was, which has to be worked out anew only when the shares go by the clock
                            let now = row(newest, 2, c);
                            let was = if self.chip.spill[1] == 0.0 { self.newer[c] } else { row(newest.wrapping_sub(1), 2, c) };
                            self.newer[c] = now;
                            0.5 * (now + was)
                        } else { row(newest, 1, c) };
                    }
                    self.high = self.leak != 0.0;
                } else if self.high {
                    for goal in &mut goal { *goal -= 2.0 * self.leak }
                    self.high = false;
                }
                self.step((0.5 * half - from) / periods, goal);
            }
            half += 1.0;
        }
        let whole = to.floor();
        self.ahead = Ticks { phase: to - whole, count: self.ahead.count.wrapping_add(whole as u32) };
        let lacks = std::mem::replace(&mut self.lacks[self.at], [0.0; C]);
        std::array::from_fn(|c| self.now[c] + lacks[c])
    }
    /// The output goes to `goal`, `at` between the last sample and this one, six samples ahead.
    #[inline]
    fn step(&mut self, at: f64, goal: [f32; C]) {
        let missing = between(&self.tables.step, at);
        let by: [f32; C] = std::array::from_fn(|c| goal[c] - self.now[c]);
        for (i, m) in missing.iter().enumerate() {
            let mut to = self.at + i;
            if to >= TAPS { to -= TAPS }
            for (lack, by) in self.lacks[to].iter_mut().zip(by) { *lack += m * by }
        }
        self.now = goal;
    }
    /// The second half of a sample: volts that go in. What is no number counts as silence, or it would go round in a pedal with feedback for ever.
    #[inline]
    pub fn put(&mut self, x: [f32; C]) {
        let x = x.map(|x| if x.is_finite() { x } else { 0.0 });
        self.came[self.at] = x;
        self.came[self.at + TAPS] = x;
        self.at = (self.at + 1) % TAPS;
        // the oldest of them, 11 samples ago
        let periods = self.periods[self.at];
        let to = self.behind.phase + periods;
        let mask = self.held.len() - 1;
        let mut tick = 1.0;
        while tick <= to {
            let weights = between(&self.tables.value, (tick - self.behind.phase) / periods);
            let newest = &self.came[self.at..self.at + TAPS];
            let mut v = [0.0; C];
            for (w, x) in weights.iter().rev().zip(newest) {
                for (v, x) in v.iter_mut().zip(x) { *v += w * x }
            }
            let [share, stays] = self.chip.lag;
            for (v, slow) in v.iter_mut().zip(&mut self.slow) {
                *v = self.chip.gain * (self.chip.bend(*v + self.bias) - self.rest);
                if share != 0.0 {
                    *slow = *v + stays * (*slow - *v);
                    *v += share * (*slow - *v);
                }
                if let Some(noise) = &mut self.hiss { *v += self.chip.hiss * 1.732 * noise.next() }
            }
            self.held[self.behind.count.wrapping_add(tick as u32) as usize & mask] = v;
            tick += 1.0;
        }
        let whole = to.floor();
        self.behind = Ticks { phase: to - whole, count: self.behind.count.wrapping_add(whole as u32) };
    }
    /// A sample in which nobody listens: only the clock goes on, as in `out` and `put`. `clear` has to come before the next of those.
    pub fn idle(&mut self, clock: f64) {
        let on = |t: Ticks, by: f64| { let to = t.phase + by; Ticks { phase: to - to.floor(), count: t.count.wrapping_add(to.floor() as u32) } };
        self.periods[self.at] = (clock / self.rate).max(1e-6).min(self.fastest);
        self.ahead = on(self.ahead, self.periods[self.at]);
        self.at = (self.at + 1) % TAPS;
        self.behind = on(self.behind, self.periods[self.at]);
    }
    /// Forgets all sound. The clock goes on.
    pub fn clear(&mut self) {
        self.held.fill([0.0; C]);
        self.came = [[0.0; C]; 2 * TAPS];
        self.lacks = [[0.0; C]; TAPS];
        (self.now, self.newer, self.slow, self.high) = ([0.0; C], [0.0; C], [0.0; C], false);
    }
    /// As a new one with the same bias, noise and leak, without taking memory.
    pub fn renew(&mut self) {
        self.clear();
        (self.ahead, self.behind, self.periods, self.at) = (Ticks::default(), Ticks::default(), [0.0; TAPS], 0);
        self.hiss(self.hiss.is_some());
    }
}

#[cfg(test)]
#[path = "bucket_tests.rs"]
mod tests;
