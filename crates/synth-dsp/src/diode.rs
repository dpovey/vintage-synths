//! Four-pole low-pass made of a ladder of diodes. Unlike in a ladder of transistors, nothing stands between its stages, so each
//! loads the one before: the corner is soft, the slope reaches 24 dB per octave only far above it, and the filter has to be fed
//! back 17 times to ring. The capacitor at the bottom is half the size of the others.

use crate::filter::sat_gain;
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

/// The feedback at which the ladder alone would ring for ever. The capacitors in the loop take a little away, and more of it the
/// lower the cutoff.
pub const RINGS: f32 = 17.0;

/// The bass synth's ladder with the capacitors around it, which keep the bass out of the feedback and thin it in the sound. The same scheme as the
/// other filters here: trapezoidal integrators, solved without a delay in the loop, with each pair's tanh taken as a gain from the
/// previous sample. Run it oversampled.
#[derive(Clone)]
pub struct DiodeLadder {
    s: [f32; 4],
    v: [f32; 4],
    /// The difference at the input pair.
    u: f32,
    /// The capacitors around it, and how much of a step each passes at `rate`.
    held: [f32; 4],
    pass: [f32; 4],
    rate: f32,
}

/// Corners in Hz of the high-passes after the ladder: two in the sound and the feedback alike, then two in the feedback only.
const CORNERS: [f32; 4] = [578.1 / TAU, 20.0 / TAU, 97.5 / TAU, 7.41 / TAU];
const HEARD: usize = 2;

/// Solves a ladder's four stages against each other: each stage as (a, b) in `v[i] = a * v[i - 1] + b`, the first from the input.
/// `c`: what flows from each to the next per volt, and out of the last. `first`: how much faster the first one's capacitor charges.
#[inline]
fn climb(s: [f32; 4], c: [f32; 4], first: f32, input: f32) -> [(f32, f32); 4] {
    let d4 = 1.0 / (1.0 + c[2] + c[3]);
    let (a4, b4) = (c[2] * d4, s[3] * d4);
    let d3 = 1.0 / (1.0 + c[1] + c[2] * (1.0 - a4));
    let (a3, b3) = (c[1] * d3, (s[2] + c[2] * b4) * d3);
    let d2 = 1.0 / (1.0 + c[0] + c[1] * (1.0 - a3));
    let (a2, b2) = (c[0] * d2, (s[1] + c[1] * b3) * d2);
    let d1 = 1.0 / (1.0 + first * c[0] * (1.0 - a2));
    [(first * input * d1, (s[0] + first * c[0] * b2) * d1), (a2, b2), (a3, b3), (a4, b4)]
}

/// The feedback at which `EvenLadder` rings: its response is 1 / (s^4 + 19/3 s^3 + 35/3 s^2 + 6 s + 1/3), so at s = i * sqrt(18/19).
pub const EVEN_RINGS: f32 = 35.0 / 3.0 * 18.0 / 19.0 - (18.0 / 19.0) * (18.0 / 19.0) - 1.0 / 3.0;
/// The feedback of `EvenLadder` for its RESPONSE knob, 0..1: it rings by itself just past the middle, and from there on ever harder.
pub fn even_feedback(knob: f32) -> f32 {
    const LEAST: f32 = 0.5;
    const NEAR: f32 = 0.985;
    const PAST: f32 = 1.35;
    let u = 2.0 * knob;
    if u <= 1.0 { LEAST + (NEAR * EVEN_RINGS - LEAST) * (1.0 - (1.0 - u) * (1.0 - u)) } else { EVEN_RINGS * (NEAR + (PAST - NEAR) * (u - 1.0)) }
}
/// Its top's three diodes in a row.
const TOP: f32 = 3.0;

/// The ladder of the British matrix synths: four equal capacitors, three diodes in a row at the top, and no capacitors in the loop, so it
/// rings down to the lowest notes. What comes out is taken after the feedback's amplifier, so it keeps its level as the feedback rises.
#[derive(Clone, Default)]
pub struct EvenLadder {
    s: [f32; 4],
    v: [f32; 4],
    u: f32,
}

impl EvenLadder {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    /// `x`: in units of the input pair's tanh. `hz`: where it rings. `feedback`: the amplifier's gain, which rings from `EVEN_RINGS`.
    #[inline]
    pub fn process(&mut self, x: f32, hz: f32, feedback: f32, sample_rate: f32) -> f32 {
        const AT: f32 = 1.027_402_4; // sqrt(19 / 18)
        let g = AT * (PI * hz.clamp(1.0, 0.45 * sample_rate) / sample_rate).tan();
        let [v1, v2, v3, v4] = self.v;
        let c = [g * sat_gain(v1 - v2), g * sat_gain(v2 - v3), g * sat_gain(v3 - v4), g / TOP * sat_gain(v4 / TOP)];
        let [(a1, b1), (a2, b2), (a3, b3), (a4, b4)] = climb(self.s, c, 1.0, g * sat_gain(self.u));
        let (a, b) = (a1 * a2 * a3 * a4, ((b1 * a2 + b2) * a3 + b3) * a4 + b4);
        let u = (x - feedback * b) / (1.0 + feedback * a);
        self.u = u;
        let v1 = a1 * u + b1;
        let v2 = a2 * v1 + b2;
        let v3 = a3 * v2 + b3;
        let v4 = a4 * v3 + b4;
        self.v = [v1, v2, v3, v4];
        for (s, v) in self.s.iter_mut().zip(self.v) { *s = 2.0 * v - *s }
        feedback * v4
    }
}

/// `EvenLadder` for feedback many times `EVEN_RINGS`, where the input pair is a switch that turns over within a step. Its current is taken as the mean over
/// the step, or singing would lock to whole samples far below the top octave; and all is in double precision, so that singing begins by itself from very little beside a steady
/// voltage across the ladder.
#[derive(Clone)]
pub struct HardLadder {
    s: [f64; 4],
    v: [f64; 4],
    /// The difference at the input pair.
    u: f64,
    /// The pair's mean current over the last step.
    pull: f64,
}

fn ln_cosh(u: f64) -> f64 {
    let far = u.abs();
    far + (-2.0 * far).exp().ln_1p() - std::f64::consts::LN_2
}

/// The `u` at which u + k * (the mean of tanh from `u0` to u) = r, and that mean. `guess`: the mean of the step before.
#[inline]
fn turn(u0: f64, k: f64, r: f64, guess: f64) -> (f64, f64) {
    // rising in u, so it is held between two bounds that close in; where Newton's steps don't get on, it is halved
    let (mut low, mut high, mut before) = (r - k, r + k, f64::INFINITY);
    let (mut u, mut pull) = (r - k * guess, guess);
    for _ in 0..12 {
        let far = u - u0;
        let (mean, rise) = if far.abs() < 0.05 {
            let t = (0.5 * (u + u0)).tanh();
            (t, 0.5 * (1.0 - t * t))
        } else {
            let mean = (ln_cosh(u) - ln_cosh(u0)) / far;
            (mean, (u.tanh() - mean) / far)
        };
        let miss = u + k * mean - r;
        if miss > 0.0 { high = u } else { low = u }
        let step = miss / (1.0 + k * rise);
        pull = mean - rise * step;
        let next = u - step;
        if step.abs() < 1e-5 { return (next, pull) }
        u = if next >= low && next <= high && miss.abs() < 0.5 * before { next } else { 0.5 * (low + high) };
        before = miss.abs();
    }
    (u, pull)
}

impl HardLadder {
    /// At rest with a steady `last` across its top: every stage then carries the same current.
    pub fn resting(last: f32) -> Self {
        let last = last as f64;
        let u = last / TOP as f64;
        let v = [2.0, 5.0 / 3.0, 4.0 / 3.0, 1.0].map(|k| k * last);
        Self { s: v, v, u, pull: u.tanh() }
    }
    /// As `EvenLadder::process`, but gives what stands across the top, before the feedback's amplifier.
    #[inline]
    pub fn process(&mut self, x: f64, hz: f32, feedback: f64, sample_rate: f32) -> f64 {
        const AT: f32 = 1.027_402_4; // sqrt(19 / 18)
        let g = (AT * (PI * hz.clamp(1.0, 0.45 * sample_rate) / sample_rate).tan()) as f64;
        let gain = |d: f64| sat_gain(d as f32) as f64;
        let (s, top, u0) = (self.s, 1.0 / TOP as f64, self.u);
        let [v1, v2, v3, v4] = self.v;
        let c = [g * gain(v1 - v2), g * gain(v2 - v3), g * gain(v3 - v4), g * top * gain(v4 * top)];
        // each stage from the one before, the first from the pair's current
        let d4 = 1.0 / (1.0 + c[2] + c[3]);
        let (a4, b4) = (c[2] * d4, s[3] * d4);
        let d3 = 1.0 / (1.0 + c[1] + c[2] * (1.0 - a4));
        let (a3, b3) = (c[1] * d3, (s[2] + c[2] * b4) * d3);
        let d2 = 1.0 / (1.0 + c[0] + c[1] * (1.0 - a3));
        let (a2, b2) = (c[0] * d2, (s[1] + c[1] * b3) * d2);
        let d1 = 1.0 / (1.0 + c[0] * (1.0 - a2));
        let (a1, b1) = (2.0 * g * d1, (s[0] - g * self.pull + c[0] * b2) * d1);
        let (a, b) = (a1 * a2 * a3 * a4, ((b1 * a2 + b2) * a3 + b3) * a4 + b4);
        let (u, pull) = turn(u0, feedback * a, x - feedback * b, self.pull);
        self.u = u;
        let v1 = a1 * pull + b1;
        let v2 = a2 * v1 + b2;
        let v3 = a3 * v2 + b3;
        let v4 = a4 * v3 + b4;
        self.v = [v1, v2, v3, v4];
        for (s, v) in self.s.iter_mut().zip(self.v) { *s = 2.0 * v - *s }
        self.s[0] -= g * (pull - self.pull);
        self.pull = pull;
        v4
    }
}

impl Default for DiodeLadder {
    fn default() -> Self {
        Self { s: [0.0; 4], v: [0.0; 4], u: 0.0, held: [0.0; 4], pass: [1.0; 4], rate: 0.0 }
    }
}

impl DiodeLadder {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `x`: in units of the input pair's tanh. `hz`: where it rings. `feedback`: up to `RINGS`.
    #[inline]
    pub fn process(&mut self, x: f32, hz: f32, feedback: f32, sample_rate: f32) -> f32 {
        if self.rate != sample_rate {
            self.rate = sample_rate;
            self.pass = CORNERS.map(|hz| 1.0 / (1.0 + (PI * hz / sample_rate).tan()));
        }
        let g = FRAC_1_SQRT_2 * (PI * hz.clamp(5.0, 0.45 * sample_rate) / sample_rate).tan();
        let [v1, v2, v3, v4] = self.v;
        // the current from each stage to the next, per unit of the voltage between them
        let c = [v1 - v2, v2 - v3, v3 - v4, v4].map(|d| g * sat_gain(d));
        let [(a1, b1), (a2, b2), (a3, b3), (a4, b4)] = climb(self.s, c, 2.0, g * sat_gain(self.u));
        // so the last stage is a * u + b, and what comes back is h * v4 + r
        let (a, b) = (a1 * a2 * a3 * a4, ((b1 * a2 + b2) * a3 + b3) * a4 + b4);
        let (mut h, mut r) = (1.0, 0.0);
        for (held, pass) in self.held.iter().zip(self.pass) { (h, r) = (h * pass, (r - held) * pass) }
        let u = (x - feedback * (h * b + r)) / (1.0 + feedback * h * a);
        self.u = u;
        let v1 = a1 * u + b1;
        let v2 = a2 * v1 + b2;
        let v3 = a3 * v2 + b3;
        let v4 = a4 * v3 + b4;
        self.v = [v1, v2, v3, v4];
        for (s, v) in self.s.iter_mut().zip(self.v) { *s = 2.0 * v - *s }
        let (mut x, mut y) = (v4, 0.0);
        for (i, (held, pass)) in self.held.iter_mut().zip(self.pass).enumerate() {
            let step = (x - *held) * pass;
            *held += 2.0 * (x - *held - step);
            x = step;
            if i + 1 == HEARD { y = x }
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;

    /// Gain at a frequency for a small sine, once it has settled.
    fn gain(hz: f32, cutoff: f32, feedback: f32) -> f32 {
        let mut f = DiodeLadder::default();
        let n = SR as usize;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let a = std::f64::consts::TAU * (hz as f64 * i as f64 / SR as f64).fract();
            let y = f.process(1e-3 * a.sin() as f32, cutoff, feedback, SR) as f64;
            if i >= n { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
        }
        ((re * re + im * im).sqrt() * 2.0 / n as f64 * 1e3) as f32
    }
    type C = (f64, f64);
    fn mul(a: C, b: C) -> C { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
    fn size(a: C) -> f64 { a.0.hypot(a.1) }
    /// The published response of the ladder with its capacitors, at s = i*w: 1 / (s^4 + 6.727 s^3 + 14.142 s^2 + 9.514 s + 1), where the
    /// ringing is at 2^(1/4).
    fn published(hz: f32, cutoff: f32, feedback: f32) -> f64 {
        let w = hz as f64 / cutoff as f64 * 2f64.powf(0.25);
        let ladder = (w.powi(4) - 10.0 * 2f64.sqrt() * w * w + 1.0, 2f64.powf(3.25) * w - 2f64.powf(2.75) * w.powi(3));
        let high = |corners: &[f32]| corners.iter().fold((1.0, 0.0), |a, c| {
            let x = hz as f64 / *c as f64;
            mul(a, (x * x / (1.0 + x * x), x / (1.0 + x * x)))
        });
        let (o, b) = (high(&CORNERS[..HEARD]), high(&CORNERS[HEARD..]));
        let back = mul(o, b);
        size(o) / size((ladder.0 + feedback as f64 * back.0, ladder.1 + feedback as f64 * back.1))
    }

    #[test]
    fn answers_as_published() {
        for cutoff in [300.0, 1000.0, 3000.0] {
            for feedback in [0.0, 8.0, 15.0] {
                for hz in [50.0, 150.0, 500.0, 1000.0, 2000.0, 4000.0] {
                    let (got, want) = (gain(hz, cutoff, feedback) as f64, published(hz, cutoff, feedback));
                    let db = 20.0 * (got / want).log10();
                    assert!(db.abs() < 0.35, "{hz} Hz through {cutoff} with {feedback}: {got} for {want}, {db:.2} dB off");
                }
            }
        }
    }

    #[test]
    fn far_above_the_cutoff_it_falls_24_db_per_octave_and_near_it_less() {
        let fall = |hz: f32| 20.0 * (gain(hz, 500.0, 0.0) / gain(2.0 * hz, 500.0, 0.0)).log10();
        assert!((21.5..25.0).contains(&fall(4000.0)), "{}", fall(4000.0));
        assert!((9.0..17.0).contains(&fall(700.0)), "{}", fall(700.0));
    }

    /// The strongest frequency, by zero crossings, and the level of what is left after a knock.
    fn ring(cutoff: f32, feedback: f32) -> (f32, f32) {
        let mut f = DiodeLadder::default();
        let y: Vec<f32> = (0..2 * SR as usize).map(|i| f.process(if i < 4 { 1.0 } else { 0.0 }, cutoff, feedback, SR)).collect();
        let late = &y[SR as usize..];
        let ups: Vec<f32> = late.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
        let hz = if ups.len() > 2 { SR * (ups.len() - 1) as f32 / (ups[ups.len() - 1] - ups[0]) } else { 0.0 };
        (hz, late.iter().fold(0.0, |m, x| m.max(x.abs())))
    }

    #[test]
    fn rings_at_its_cutoff_only_past_the_feedback_it_needs() {
        for cutoff in [1000.0, 2500.0, 8000.0] {
            let (hz, level) = ring(cutoff, 1.4 * RINGS);
            assert!((hz / cutoff - 1.0).abs() < 0.08 && level > 0.02 && level < 4.0, "{cutoff}: {hz} at {level}");
            assert!(ring(cutoff, 0.97 * RINGS).1 < 1e-3, "{cutoff} rings by itself");
        }
    }

    #[test]
    fn stays_bounded_whatever_it_is_given() {
        let mut f = DiodeLadder::default();
        let mut noise = crate::Noise::new(3);
        for i in 0..400_000 {
            let (hz, k) = (20.0 * (0.5 + 0.5 * noise.next()).powi(2) * 1400.0, 0.5 + 0.5 * noise.next());
            let y = f.process(20.0 * noise.next(), if i % 50 < 25 { hz } else { 28000.0 }, 1.2 * RINGS * k, 88200.0);
            assert!(y.is_finite() && y.abs() < 40.0, "{y} at {i}");
        }
        for _ in 0..200_000 { f.process(0.0, 500.0, 0.0, 88200.0); }
        assert!(f.process(0.0, 500.0, 0.0, 88200.0).abs() < 1e-6);
    }

    fn even(hz: f32, cutoff: f32, feedback: f32) -> f64 {
        let mut f = EvenLadder::default();
        let n = SR as usize;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let a = std::f64::consts::TAU * (hz as f64 * i as f64 / SR as f64).fract();
            let y = f.process(1e-3 * a.sin() as f32, cutoff, feedback, SR) as f64;
            if i >= n { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
        }
        (re * re + im * im).sqrt() * 2.0 / n as f64 * 1e3
    }

    #[test]
    fn the_even_ladder_answers_as_its_equations_say() {
        for cutoff in [100.0, 1000.0, 3000.0] {
            for feedback in [0.5, 5.0, 9.0] {
                for hz in [20.0, 150.0, 1000.0, 2000.0, 6000.0] {
                    let w = hz as f64 / cutoff as f64 * (18f64 / 19.0).sqrt();
                    let below = (w.powi(4) - 35.0 / 3.0 * w * w + 1.0 / 3.0 + feedback as f64, 6.0 * w - 19.0 / 3.0 * w.powi(3));
                    let (got, want) = (even(hz, cutoff, feedback), feedback as f64 / size(below));
                    let db = 20.0 * (got / want).log10();
                    assert!(db.abs() < 0.6, "{hz} Hz through {cutoff} with {feedback}: {got} for {want}, {db:.2} dB off");
                }
            }
        }
    }

    #[test]
    fn the_even_ladder_rings_in_tune_from_its_feedback_on() {
        for cutoff in [30.0, 261.6, 1000.0, 8000.0] {
            let ring = |feedback: f32| {
                let mut f = EvenLadder::default();
                let y: Vec<f32> = (0..4 * SR as usize).map(|i| f.process(if i < 40 { 1.0 } else { 0.0 }, cutoff, feedback, SR)).collect();
                let late = &y[3 * SR as usize..];
                let ups: Vec<f32> = late.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
                let hz = if ups.len() > 2 { SR * (ups.len() - 1) as f32 / (ups[ups.len() - 1] - ups[0]) } else { 0.0 };
                (hz, late.iter().fold(0.0f32, |m, x| m.max(x.abs())))
            };
            let (hz, level) = ring(1.1 * EVEN_RINGS);
            assert!((hz / cutoff - 1.0).abs() < 0.03 && level > 0.2 && level < 4.0, "{cutoff}: {hz} at {level}");
            if cutoff > 100.0 { assert!(ring(0.97 * EVEN_RINGS).1 < 1e-2, "{cutoff} rings by itself") }
        }
    }

    #[test]
    fn the_hard_ladder_is_the_even_one_where_that_holds_and_stays_bounded() {
        // the same answer to little signals
        for (hz, feedback) in [(150.0, 0.5), (1000.0, 5.0), (2000.0, 9.0)] {
            let (mut f, n, mut top) = (HardLadder::resting(0.0), SR as usize, 0.0f64);
            for i in 0..2 * n {
                let y = f.process(1e-3 * (std::f64::consts::TAU * hz * i as f64 / SR as f64).sin(), 1000.0, feedback, SR) * feedback;
                if i >= n { top = top.max(y.abs()) }
            }
            let off = 20.0 * (1e3 * top / even(hz as f32, 1000.0, feedback as f32)).log10();
            assert!(off.abs() < 0.05, "{hz} Hz with {feedback}: {off} dB off");
        }
        // a steady voltage stays as it is, wherever the cutoff goes; anything else stays within bounds
        let (mut still, mut f, mut noise) = (HardLadder::resting(-0.15), HardLadder::resting(-0.15), crate::Noise::new(3));
        for i in 0..400_000 {
            let (hz, k) = (if i % 50 < 25 { 20.0 * (0.5 + 0.5 * noise.next()).powi(2) * 1400.0 } else { 28000.0 }, 400.0 * (0.5 + 0.5 * noise.next()) as f64);
            // short of singing, which would grow out of any rounding
            let y = still.process(-0.15 * (1.0 / 3.0 + 0.02 * k), hz, 0.02 * k, 88200.0);
            assert!((y + 0.15).abs() < 1e-5, "{y} at {i}");
            let y = f.process(20.0 * noise.next() as f64, hz, k, 88200.0);
            assert!(y.is_finite() && y.abs() < 200.0, "{y} at {i}");
        }
    }

    #[test]
    fn the_hard_pair_finds_its_answer() {
        let mut noise = crate::Noise::new(5);
        let mut any = |top: f64| top * noise.next() as f64;
        for _ in 0..1_000_000 {
            let (u0, k, r, guess) = (any(60.0), any(1.0).powi(4) * 200.0, any(60.0), any(1.0));
            let (u, pull) = turn(u0, k, r, guess);
            let (mut low, mut high) = (r - k, r + k);
            for _ in 0..60 {
                let m = 0.5 * (low + high);
                let mean = if (m - u0).abs() < 1e-3 { (0.5 * (m + u0)).tanh() } else { (ln_cosh(m) - ln_cosh(u0)) / (m - u0) };
                if m + k * mean > r { high = m } else { low = m }
            }
            assert!((u - low).abs() < 2e-3 * (1.0 + k), "{u} for {low} from {u0} with {k}, {r}, {guess}");
            assert!((k * pull - (r - low)).abs() < 2e-3 * (1.0 + k), "{pull} for {} from {u0} with {k}, {r}, {guess}", (r - low) / k);
        }
    }

    #[test]
    fn the_even_ladder_stays_bounded() {
        let mut f = EvenLadder::default();
        let mut noise = crate::Noise::new(3);
        for i in 0..400_000 {
            let (hz, k) = (20.0 * (0.5 + 0.5 * noise.next()).powi(2) * 1400.0, 0.5 + 0.5 * noise.next());
            let y = f.process(20.0 * noise.next(), if i % 50 < 25 { hz } else { 28000.0 }, 1.4 * EVEN_RINGS * k, 88200.0);
            assert!(y.is_finite() && y.abs() < 200.0, "{y} at {i}");
        }
    }
}
