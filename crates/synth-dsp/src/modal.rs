//! Tens of thousands of decaying sines that lie close together, struck by one input and heard at two places: a large plate as the sum of its modes.
//! [`WIDE`] neighbours share a loss, so it isn't for a bell or a bar, whose few modes each have their own.
//!
//! What it gives is, for an input x, the sum over the modes of Re(gain * sum of x(k) * pole^(n - k)), with pole = exp((-loss + i * angular frequency) / rate).
//! Worked out as it stands that takes every mode at every sample. Here the input is cut into narrow bands, each band's modes turn only once in [`STEP_S`], and
//! their sum is put together again with a second filter like the first. Aliases are 100 dB down, and the two filters' own shape is taken out of the modes' gains,
//! so the sound that rings on is the same. Only at its start the filters blur it. That difference lasts 8 ms, is worked out once from the sum as it stands, and is
//! added as a short filter of its own (`Head`): so the whole is exact from the first sample on, and nothing comes late.
//!
//! The losses may change while it sounds: what rings then dies away faster or slower from there on, as it would in the steel.
use std::{f64::consts::TAU, sync::Arc};

/// How often a mode turns: 32 samples at 48 kHz.
pub const STEP_S: f64 = 32.0 / 48_000.0;
/// Modes that share a loss, next to each other in frequency.
pub const WIDE: usize = 8;
/// The bands take turns, this many samples apart, so that a step at a high sample rate isn't all the work of one short block.
const SLICE: usize = 32;
/// A filter's length in steps.
const LONG: usize = 6;
/// Bands in the width that a step's rate covers.
const BANDS: usize = 3;
/// The filters' shape (Kaiser's window): this one is over 100 dB down from where the next alias lies.
const BETA: f64 = 14.0;
/// Below -400 dB a mode stands still.
const STILL: f32 = 1e-20;

/// A mode: its frequency, and how much of it is heard at each of two places, as complex numbers.
#[derive(Clone, Copy)]
pub struct Mode {
    pub hz: f64,
    /// About how fast it will die away, per second. With another loss its phase is out by a few thousandths of a radian.
    pub loss: f64,
    pub gain: [[f64; 2]; 2],
}

type Lanes = [f32; WIDE];
/// What `WIDE` modes do in a step: how far they turn, and the gains of their two outputs, real and imaginary parts apart.
struct Group {
    turn: [Lanes; 2],
    gain: [[Lanes; 2]; 2],
}
struct Band {
    groups: std::ops::Range<usize>,
    /// The filters' taps, latest sample last for the way in, first sample first for the way out.
    into: [Vec<f32>; 2],
    out: [Vec<f32>; 2],
}

/// What never changes, so that all plug-ins at one sample rate can share it.
pub struct Laid {
    step: usize,
    long: usize,
    rate: f64,
    groups: Vec<Group>,
    /// Each group's middle frequency.
    hz: Vec<f32>,
    bands: Vec<Band>,
    modes: Vec<(usize, Mode)>,
}

fn kaiser(n: usize) -> Vec<f64> {
    let bessel = |x: f64| { let (mut sum, mut t) = (1.0, 1.0); for k in 1..60 { t *= (x / (2.0 * k as f64)).powi(2); sum += t } sum };
    (0..n).map(|i| { let x = 2.0 * i as f64 / (n - 1) as f64 - 1.0; bessel(BETA * (1.0 - x * x).max(0.0).sqrt()) / bessel(BETA) }).collect()
}

impl Laid {
    /// `modes` in order of frequency, all below half the sample rate.
    pub fn new(rate: f64, modes: &[Mode]) -> Self {
        assert!(modes.windows(2).all(|m| m[0].hz <= m[1].hz) && modes.iter().all(|m| m.hz < 0.5 * rate));
        let step = ((rate * STEP_S / 32.0).round() as usize).max(1) * 32;
        let long = LONG * step;
        let window = kaiser(long);
        let width = rate / (step * BANDS) as f64;
        let middle = (long - 1) as f64 / 2.0;
        let (mut groups, mut hz, mut bands, mut of) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut left = modes;
        for b in 0.. {
            if left.is_empty() { break }
            let centre = (b as f64 + 0.5) * width;
            let (here, rest) = left.split_at(left.partition_point(|m| m.hz < centre + 0.5 * width));
            left = rest;
            let from = groups.len();
            for some in here.chunks(WIDE) {
                let mut g = Group { turn: [[0.0; WIDE]; 2], gain: [[[0.0; WIDE]; 2]; 2] };
                for (i, m) in some.iter().enumerate() {
                    let w = TAU * m.hz / rate;
                    let (s, c) = (w * step as f64).sin_cos();
                    (g.turn[0][i], g.turn[1][i]) = (c as f32, s as f32);
                    // what the window does to a sine this far from the band's middle, once on the way in and once on the way out
                    let off = w - TAU * centre / rate;
                    let passed = window.iter().enumerate().fold([0.0; 2], |[a, b], (j, h)| {
                        let t = j as f64 - middle;
                        let (h, (s, c)) = (h / step as f64 * (m.loss / rate * t).exp(), (off * t).sin_cos());
                        [a + h * c, b - h * s]
                    });
                    let (loud, (s, c)) = (passed[0].powi(2) + passed[1].powi(2), (off * (long - 1) as f64 - 2.0 * passed[1].atan2(passed[0])).sin_cos());
                    for (to, [re, im]) in g.gain.iter_mut().zip(m.gain) {
                        to[0][i] = ((re * c - im * s) / loud) as f32;
                        to[1][i] = ((re * s + im * c) / loud) as f32;
                    }
                    of.push((groups.len(), *m));
                }
                hz.push((some.iter().map(|m| m.hz).sum::<f64>() / some.len() as f64) as f32);
                groups.push(g);
            }
            if groups.len() == from { continue }
            let tap = |j: usize| { let (s, c) = (TAU * centre / rate * j as f64).sin_cos(); [window[j] * c, window[j] * s] };
            let taps = |part: usize, back: bool| (0..long).map(|j| tap(if back { long - 1 - j } else { j })[part] as f32).collect();
            bands.push(Band { groups: from..groups.len(), into: [taps(0, true), taps(1, true)], out: [taps(0, false), taps(1, false)] });
        }
        Self { step, long, rate, groups, hz, bands, modes: of }
    }
    /// Samples from one turn of the modes to the next.
    pub fn step(&self) -> usize {
        self.step
    }
    /// The middle frequency of each group of `WIDE` modes, for its loss.
    pub fn hz(&self) -> &[f32] {
        &self.hz
    }
    /// The first `n` samples of the sum as it stands after an impulse, with these losses per second: the exact thing that the bands are measured by.
    pub fn exact(&self, losses: &[f32], n: usize) -> [Vec<f32>; 2] {
        const MANY: usize = 64;
        let mut out = [vec![0.0f64; n], vec![0.0; n]];
        for some in self.modes.chunks(MANY) {
            let (mut z, mut p, mut g) = ([[0.0f64; MANY]; 2], [[0.0f64; MANY]; 2], [[[0.0f64; MANY]; 2]; 2]);
            for (i, (group, m)) in some.iter().enumerate() {
                let (s, c) = (TAU * m.hz / self.rate).sin_cos();
                let left = (-losses[*group] as f64 / self.rate).exp();
                (z[0][i], p[0][i], p[1][i]) = (1.0, left * c, left * s);
                for side in 0..2 { (g[side][0][i], g[side][1][i]) = (m.gain[side][0], m.gain[side][1]) }
            }
            for k in 0..n {
                let mut sums = [[0.0f64; 8]; 2];
                for i in 0..MANY {
                    let (re, im) = (z[0][i], z[1][i]);
                    for side in 0..2 { sums[side][i % 8] += re * g[side][0][i] - im * g[side][1][i] }
                    z[0][i] = re * p[0][i] - im * p[1][i];
                    z[1][i] = re * p[1][i] + im * p[0][i];
                }
                for side in 0..2 { out[side][k] += sums[side].iter().sum::<f64>() }
            }
        }
        out.map(|o| o.iter().map(|x| *x as f32).collect())
    }
    /// How many samples the bands blur the start for.
    pub fn head_len(&self) -> usize {
        2 * self.long
    }
    /// For these losses, what the bands lack at the start.
    pub fn head(self: &Arc<Self>, losses: &[f32]) -> Head {
        let n = self.head_len();
        let mut bank = Bank::new(self.clone());
        let mut head = self.exact(losses, n);
        // the bands answer an impulse a little differently by where in a step it falls: the mean over eight places in it
        const PLACES: usize = 8;
        for at in (0..self.step).step_by(self.step / PLACES) {
            bank.clear();
            bank.set_losses(losses);
            let (mut l, mut r) = (vec![0.0f32; n + at], vec![0.0f32; n + at]);
            l[at] = 1.0;
            bank.bands(&mut l, &mut r);
            for (head, y) in head.iter_mut().zip([&l, &r]) {
                for (h, y) in head.iter_mut().zip(&y[at..]) { *h -= y / PLACES as f32 }
            }
        }
        for h in &mut head { h.reverse() }
        Head(head)
    }
}

/// A short filter for each of the two places, its last tap first.
#[derive(Clone)]
pub struct Head(pub [Vec<f32>; 2]);
impl Head {
    /// Makes this one `a` and `b` in these parts.
    pub fn between(&mut self, a: &Head, b: &Head, share: f32) {
        for side in 0..2 {
            for ((x, a), b) in self.0[side].iter_mut().zip(&a.0[side]).zip(&b.0[side]) { *x = a + (b - a) * share }
        }
    }
    pub fn add(&mut self, a: &Head, b: &Head, share: f32) {
        for side in 0..2 {
            for ((x, a), b) in self.0[side].iter_mut().zip(&a.0[side]).zip(&b.0[side]) { *x += (b - a) * share }
        }
    }
}

/// The modes as they ring.
pub struct Bank {
    laid: Arc<Laid>,
    z: Vec<[Lanes; 2]>,
    /// For each group, what is left after a step, and how much of the input it takes.
    left: Vec<f32>,
    takes: Vec<f32>,
    /// The latest samples, twice over, so that the last `long` always lie side by side.
    heard: Vec<f32>,
    at: usize,
    /// What the steps so far have put in the samples to come, round and round.
    ahead: [Vec<f32>; 2],
    /// Samples since the last step.
    since: usize,
    steps: usize,
}

impl Bank {
    pub fn new(laid: Arc<Laid>) -> Self {
        let n = laid.head_len();
        let many = laid.groups.len();
        Self { z: vec![[[0.0; WIDE]; 2]; many], left: vec![0.0; many], takes: vec![0.0; many], heard: vec![0.0; 2 * n], at: 0, ahead: [vec![0.0; n], vec![0.0; n]], since: 0, steps: 0, laid }
    }
    pub fn laid(&self) -> &Arc<Laid> {
        &self.laid
    }
    /// Samples to the next step. A change of the losses counts from there.
    pub fn until_step(&self) -> usize {
        (self.laid.step - self.since) % self.laid.step
    }
    pub fn clear(&mut self) {
        self.z.fill([[0.0; WIDE]; 2]);
        self.heard.fill(0.0);
        for a in &mut self.ahead { a.fill(0.0) }
        (self.at, self.since, self.steps) = (0, 0, 0);
    }
    /// How fast each group dies away, per second (6.9 over its decay time). Up to 125, or 0.055 s for 60 dB: beyond that the short series below goes wrong.
    pub fn set_losses(&mut self, losses: &[f32]) {
        let step = (self.laid.step as f64 / self.laid.rate) as f32;
        // the two filters hear a mode as it was half their length ago, when it was louder
        let ago = ((self.laid.long - 1) as f64 / self.laid.rate) as f32;
        debug_assert!(losses.iter().all(|loss| (0.0..=125.0).contains(loss)), "too fast for the series");
        // up to 0.5, which is 125 per second, within 0.00002 of the exponential itself
        let exp = |x: f32| 1.0 - x * (1.0 - x * (0.5 - x * (1.0 / 6.0 - x * (1.0 / 24.0 - x * (1.0 / 120.0)))));
        for ((left, takes), loss) in self.left.iter_mut().zip(&mut self.takes).zip(losses) {
            *left = exp(loss * step);
            *takes = exp(loss * ago);
        }
    }
    /// Takes the sound in `left` and puts the two places' in its stead. All it does is in whole steps, so it comes out the same however the sound is cut up.
    pub fn run(&mut self, head: &Head, left: &mut [f32], right: &mut [f32]) {
        self.pass(Some(head), left, right);
    }
    /// Without the head.
    fn bands(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.pass(None, left, right);
    }
    fn pass(&mut self, head: Option<&Head>, left: &mut [f32], right: &mut [f32]) {
        let n = self.laid.head_len();
        for (l, r) in left.iter_mut().zip(right) {
            (self.heard[self.at], self.heard[self.at + n]) = (*l, *l);
            if self.since % SLICE == 0 { self.step(self.since / SLICE) }
            self.since = (self.since + 1) % self.laid.step;
            let last = &self.heard[self.at + 1..self.at + 1 + n];
            for (y, side) in [l, r].into_iter().zip(0..2) {
                *y = std::mem::take(&mut self.ahead[side][self.at]);
                if let Some(Head(h)) = head { *y += dot(last, &h[side]) }
            }
            self.at = (self.at + 1) % n;
        }
    }
    /// The modes of every so many bands go on by a step; the latest sample is at `at`.
    fn step(&mut self, slice: usize) {
        let Self { laid, z, left, takes, heard, at, ahead, steps, .. } = self;
        let n = laid.head_len();
        let latest = &heard[*at + n + 1 - laid.long..*at + n + 1];
        for band in laid.bands.iter().skip(slice).step_by(laid.step / SLICE) {
            let x = [dot(latest, &band.into[0]), dot(latest, &band.into[1])];
            let g = band.groups.clone();
            let y = turn(x, &laid.groups[g.clone()], &mut z[g.clone()], &left[g.clone()], &takes[g]);
            for (ahead, [re, im]) in ahead.iter_mut().zip(y) {
                // round the end of the ring
                let first = laid.long.min(n - *at);
                for (range, taps) in [(*at..*at + first, 0..first), (0..laid.long - first, first..laid.long)] {
                    for ((a, c), s) in ahead[range].iter_mut().zip(&band.out[0][taps.clone()]).zip(&band.out[1][taps]) { *a += re * c - im * s }
                }
            }
        }
        if slice > 0 { return }
        // a few at a time: modes that have died away are stopped before their numbers get so small that some processors slow down
        const ROUND: usize = 64;
        for z in z.iter_mut().skip(*steps % ROUND).step_by(ROUND) {
            for x in z.iter_mut().flatten() { if x.abs() < STILL { *x = 0.0 } }
        }
        *steps = steps.wrapping_add(1);
    }
}

/// One band's modes go on by a step; gives the sums at the two places.
#[inline(never)]
fn turn(x: [f32; 2], groups: &[Group], z: &mut [[Lanes; 2]], left: &[f32], takes: &[f32]) -> [[f32; 2]; 2] {
    let mut sums = [[[0.0f32; WIDE]; 2]; 2];
    for (((g, z), left), takes) in groups.iter().zip(z).zip(left).zip(takes) {
        let (xr, xi) = (x[0] * takes, x[1] * takes);
        for i in 0..WIDE {
            let (re, im) = (z[0][i], z[1][i]);
            let (c, s) = (g.turn[0][i], g.turn[1][i]);
            let (re, im) = ((re * c - im * s) * left + xr, (re * s + im * c) * left + xi);
            (z[0][i], z[1][i]) = (re, im);
            for side in 0..2 {
                let [a, b] = [g.gain[side][0][i], g.gain[side][1][i]];
                sums[side][0][i] += re * a - im * b;
                sums[side][1][i] += re * b + im * a;
            }
        }
    }
    sums.map(|s| s.map(|l| l.iter().sum()))
}

#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0.0f32; 16];
    for (a, b) in a.as_chunks::<16>().0.iter().zip(b.as_chunks::<16>().0) {
        for i in 0..16 { sums[i] += a[i] * b[i] }
    }
    sums.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Some thousand sines from 20 Hz to 20 kHz with gains from a seed.
    fn some(rate: f64) -> Arc<Laid> {
        let mut n = crate::Noise::new(3);
        let mut hz: Vec<f64> = (0..3000).map(|_| 20.0 + (0.45 * rate - 20.0).min(19_980.0) * (0.5 + 0.5 * n.next() as f64)).collect();
        hz.sort_by(f64::total_cmp);
        let mut g = || [n.next() as f64, n.next() as f64];
        Arc::new(Laid::new(rate, &hz.iter().map(|hz| Mode { hz: *hz, loss: 1.5 + hz / 2000.0, gain: [g(), g()] }).collect::<Vec<_>>()))
    }
    fn answer(laid: &Arc<Laid>, losses: &[f32], at: usize, n: usize) -> [Vec<f32>; 2] {
        let (head, mut bank) = (laid.head(losses), Bank::new(laid.clone()));
        bank.set_losses(losses);
        let (mut l, mut r) = (vec![0.0; n + at], vec![0.0; n + at]);
        l[at] = 1.0;
        bank.run(&head, &mut l, &mut r);
        [l.split_off(at), r.split_off(at)]
    }

    #[test]
    fn the_bands_give_the_sum_as_it_stands() {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let laid = some(rate);
            let losses: Vec<f32> = laid.hz().iter().map(|hz| 1.5 + hz / 2000.0).collect();
            let n = (0.3 * rate) as usize;
            // the head lasts 8 ms
            let (begun, later) = (laid.head_len(), 10 * laid.head_len());
            let exact = laid.exact(&losses, n);
            for at in [0, 1, 17, 100] {
                let y = answer(&laid, &losses, at, n);
                for side in 0..2 {
                    for part in [0..begun, begun..later, later..n] {
                        let sum = |f: &dyn Fn(usize) -> f32| part.clone().map(|i| (f(i) as f64).powi(2)).sum::<f64>();
                        let off = 10.0 * (sum(&|i| y[side][i] - exact[side][i]) / sum(&|i| exact[side][i])).log10();
                        println!("{rate} Hz, at {at}, side {side}, samples {part:?}: {off:.1} dB");
                        // the start is the head, which is a mean over places in a step
                        assert!(off < if part.start == 0 { -70.0 } else { -84.0 });
                    }
                }
            }
        }
    }

    #[test]
    fn the_series_holds_up_to_the_fastest_loss_allowed() {
        let laid = some(48_000.0);
        let mut bank = Bank::new(laid.clone());
        for loss in [0.0, 12.0, 125.0] {
            bank.set_losses(&vec![loss; laid.hz().len()]);
            let ago = (laid.long - 1) as f32 / 48_000.0;
            assert!((bank.takes[0] - (-loss * ago).exp()).abs() < 3e-5 && (bank.left[0] - (-loss * 32.0 / 48_000.0).exp()).abs() < 1e-6);
        }
    }

    #[test]
    fn it_comes_out_the_same_however_it_is_cut() {
        let laid = some(48_000.0);
        let losses = vec![3.0; laid.hz().len()];
        let head = laid.head(&losses);
        let mut n = crate::Noise::new(5);
        let x: Vec<f32> = (0..5000).map(|_| n.next()).collect();
        let whole = |cut: usize| {
            let mut bank = Bank::new(laid.clone());
            bank.set_losses(&losses);
            let (mut l, mut r) = (x.clone(), x.clone());
            l.chunks_mut(cut).zip(r.chunks_mut(cut)).for_each(|(l, r)| bank.run(&head, l, r));
            [l, r]
        };
        let one = whole(5000);
        for cut in [1, 7, 32, 64, 100] { assert!(whole(cut) == one, "{cut}") }
    }
}
