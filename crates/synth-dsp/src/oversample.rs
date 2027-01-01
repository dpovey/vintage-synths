//! Two samples in, one out: a linear-phase low-pass that removes what lies above the host's Nyquist frequency. And `Doubled`, for effects: there and
//! back in two chains of all-pass filters, which delay a sound far less but turn its highest pitches. `Raised` is up to three of those in a row, for circuits that clip.

#[derive(Clone)]
pub struct Decimate2 {
    /// A 0, and the taps.
    h: [f32; Decimate2::ROOM],
    /// Everything twice, so that wherever the oldest is, all lie in a row from there.
    z: [f32; 2 * Decimate2::ROOM],
    /// Where the oldest is, and the next goes.
    at: usize,
}

/// A linear-phase low-pass for so many `steps` to a sample of the host's, over as much of the host's time whatever their number.
fn low_pass(h: &mut [f32], steps: usize) {
    let mid = (h.len() / 2) as f64;
    let mut sum = 0.0;
    for (i, c) in h.iter_mut().enumerate() {
        let t = i as f64 - mid;
        let pi = std::f64::consts::PI;
        let ends = 0.92 / steps as f64;
        let sinc = if t == 0.0 { ends } else { (pi * ends * t).sin() / (pi * t) };
        let w = 0.42 + 0.5 * (pi * t / (mid + 1.0)).cos() + 0.08 * (2.0 * pi * t / (mid + 1.0)).cos();
        *c = (sinc * w) as f32;
        sum += sinc * w;
    }
    h.iter_mut().for_each(|c| *c /= sum as f32);
}
/// So many are added up side by side: one sum would wait for each addition before the next.
pub(crate) const LANES: usize = 8;
/// What a filter gives: the sounds in a row, each by its tap. As many of both, a multiple of `LANES`.
#[inline]
pub(crate) fn filtered(z: &[f32], taps: impl Iterator<Item = [f32; LANES]>) -> f32 {
    let mut sums = [0.0; LANES];
    for (z, h) in z.as_chunks::<LANES>().0.iter().zip(taps) {
        sums = std::array::from_fn(|l| sums[l] + z[l] * h[l]);
    }
    let [a, b, c, d]: [f32; LANES / 2] = std::array::from_fn(|l| sums[l] + sums[l + LANES / 2]);
    (a + c) + (b + d)
}

impl Default for Decimate2 {
    fn default() -> Self {
        let mut h = [0.0f32; Self::ROOM];
        low_pass(&mut h[1..], 2);
        Self { h, z: [0.0; 2 * Self::ROOM], at: 0 }
    }
}

impl Decimate2 {
    pub const TAPS: usize = 47;
    const ROOM: usize = Self::TAPS + 1;
    /// Delay at the host's sample rate.
    pub const DELAY: f32 = (Self::TAPS / 2) as f32 / 2.0;

    #[inline]
    fn push(&mut self, x: f32) {
        (self.z[self.at], self.z[self.at + Self::ROOM]) = (x, x);
        self.at = (self.at + 1) % Self::ROOM;
    }
    #[inline]
    pub fn process(&mut self, x0: f32, x1: f32) -> f32 {
        self.push(x0);
        self.push(x1);
        filtered(&self.z[self.at..self.at + Self::ROOM], self.h.as_chunks().0.iter().copied())
    }
    pub fn reset(&mut self) {
        self.z = [0.0; 2 * Self::ROOM];
    }
}

/// The same for any number of samples in to one out: with 2 it is `Decimate2`, and with more a sound comes out at the same time and as bright.
#[derive(Clone)]
pub struct Decimate {
    /// As in `Decimate2`.
    h: Box<[f32]>,
    z: Box<[f32]>,
    at: usize,
}
impl Decimate {
    pub fn new(steps: usize) -> Self {
        // the middle is 12 of the host's samples before the first step of the one that comes next
        let mut h = vec![0.0; 24 * steps].into_boxed_slice();
        low_pass(&mut h[1..], steps);
        Self { z: vec![0.0; 2 * h.len()].into(), h, at: 0 }
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        let n = self.h.len();
        (self.z[self.at], self.z[self.at + n]) = (x, x);
        self.at += 1;
        if self.at == n { self.at = 0 }
    }
    /// Once all of a sample's steps are in.
    #[inline]
    pub fn value(&self) -> f32 { filtered(&self.z[self.at..self.at + self.h.len()], self.h.as_chunks().0.iter().copied()) }
    pub fn reset(&mut self) { self.z.fill(0.0) }
}

/// Up to double the rate and back. What goes both ways has lost nothing below 0.45 of the host's rate and is turned in phase near the top, so a dry sound
/// that is to be mixed with it has to go the same way. The filters are those of `freq_shift`, as low-passes.
#[derive(Clone)]
pub struct Doubled {
    up: [Chain; 2],
    down: [Chain; 2],
}
const SECTIONS: usize = 10;
/// From the end of what passes to the end of what doesn't, as a share of the double rate.
const WIDTH: f64 = 0.05;

/// All-pass sections in a row.
#[derive(Clone)]
struct Chain {
    a: [f32; SECTIONS / 2],
    x: [f32; SECTIONS / 2],
    y: [f32; SECTIONS / 2],
}
impl Chain {
    #[inline]
    fn next(&mut self, mut x: f32) -> f32 {
        for ((a, last_x), last_y) in self.a.iter().zip(&mut self.x).zip(&mut self.y) {
            let y = a * (x - *last_y) + *last_x;
            (*last_x, *last_y) = (x, y);
            x = y;
        }
        x
    }
}
impl Default for Doubled {
    fn default() -> Self {
        let a = crate::freq_shift::coefficients::<SECTIONS>(WIDTH);
        let chain = |odd: usize| Chain { a: std::array::from_fn(|i| a[2 * i + odd] as f32), x: [0.0; SECTIONS / 2], y: [0.0; SECTIONS / 2] };
        Self { up: [chain(0), chain(1)], down: [chain(0), chain(1)] }
    }
}
impl Doubled {
    #[inline]
    pub fn up(&mut self, x: f32) -> [f32; 2] {
        // far below hearing: the chains must not run on in ever smaller numbers
        let x = x + 1e-18;
        [self.up[0].next(x), self.up[1].next(x)]
    }
    #[inline]
    pub fn down(&mut self, x: [f32; 2]) -> f32 {
        0.5 * (self.down[0].next(x[1]) + self.down[1].next(x[0]))
    }
    pub fn clear(&mut self) {
        for c in self.up.iter_mut().chain(&mut self.down) { (c.x, c.y) = ([0.0; SECTIONS / 2], [0.0; SECTIONS / 2]) }
    }
}

/// Left and right up to a rate at which a circuit that clips folds little back, and down again: by `Doubled`, up to three times over.
#[derive(Clone)]
pub struct Raised {
    sides: [[Doubled; Self::MOST]; 2],
    doublings: usize,
    hertz: f64,
}
impl Raised {
    pub const MOST: usize = 3;
    /// `doublings` is how many a host at 44.1 or 48 kHz needs, up to `MOST`. At double that rate it is one fewer and so on, but one is always left.
    pub fn new(sr: f32, doublings: usize) -> Self {
        assert!((1..=Self::MOST).contains(&doublings));
        let fewer = if sr < 50e3 { 0 } else if sr < 100e3 { 1 } else { 2 };
        let doublings = doublings.saturating_sub(fewer).max(1);
        Self { sides: Default::default(), doublings, hertz: sr as f64 * (1 << doublings) as f64 }
    }
    /// The rate that the circuit runs at.
    pub fn hertz(&self) -> f64 {
        self.hertz
    }
    /// One sample of the host's, through as many of the circuit's as it takes.
    #[inline]
    pub fn through(&mut self, x: [f32; 2], mut play: impl FnMut([f32; 2]) -> [f32; 2]) -> [f32; 2] {
        let mut v = [[0.0f32; 1 << Self::MOST]; 2];
        for (steps, (v, x)) in self.sides.iter_mut().zip(v.iter_mut().zip(x)) {
            v[0] = x;
            for (d, step) in steps[..self.doublings].iter_mut().enumerate() {
                let before = *v;
                for i in 0..1 << d { [v[2 * i], v[2 * i + 1]] = step.up(before[i]) }
            }
        }
        for i in 0..1 << self.doublings { [v[0][i], v[1][i]] = play([v[0][i], v[1][i]]) }
        for (steps, v) in self.sides.iter_mut().zip(&mut v) {
            for (d, step) in steps[..self.doublings].iter_mut().enumerate().rev() {
                for i in 0..1 << d { v[i] = step.down([v[2 * i], v[2 * i + 1]]) }
            }
        }
        [v[0][0], v[1][0]]
    }
    pub fn clear(&mut self) {
        for s in self.sides.iter_mut().flatten() { s.clear() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At the double rate, over whole turns.
    fn level(x: &[f32], turns: f64) -> f32 {
        let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| {
            let (s, c) = (std::f64::consts::TAU * turns * i as f64).sin_cos();
            (a + *x as f64 * s, b + *x as f64 * c)
        });
        20.0 * ((a.hypot(b) * 2.0 / x.len() as f64).max(1e-12) as f32).log10()
    }
    #[test]
    fn any_number_of_steps_sounds_like_two() {
        let mut noise = crate::Noise::new(7);
        let (mut two, mut any) = (Decimate2::default(), Decimate::new(2));
        for _ in 0..500 {
            let x = [noise.next(), noise.next()];
            x.iter().for_each(|x| any.push(*x));
            assert_eq!(two.process(x[0], x[1]), any.value());
        }
        for steps in [2, 4, 8] {
            for (share, least, most) in [(0.01, -0.01, 0.01), (0.4, -0.53, -0.49), (0.7, -200.0, -60.0), (0.9, -200.0, -60.0)] {
                let mut d = Decimate::new(steps);
                let y: Vec<f32> = (0..20_000).map(|i| {
                    (0..steps).for_each(|k| d.push((std::f64::consts::TAU * share * (i as f64 + k as f64 / steps as f64)).sin() as f32));
                    d.value()
                }).collect();
                let got = level(&y[10_000..], if share > 0.5 { 1.0 - share } else { share });
                assert!((least..=most).contains(&got), "{steps} steps, {share} of the rate: {got} dB");
            }
        }
    }
    /// Nothing of what was before comes out after a reset, wherever in its ring it was. Everything is there twice.
    #[test]
    fn a_reset_forgets_all_that_went_in() {
        for before in 0..=Decimate2::ROOM {
            let (mut two, mut any) = (Decimate2::default(), Decimate::new(4));
            for _ in 0..before { two.push(1.0); any.push(1.0) }
            two.process(1.0, 1.0);
            for _ in 0..200 { any.push(1.0) }
            two.reset();
            any.reset();
            assert_eq!(any.value(), 0.0, "after {before}");
            for i in 0..2 * Decimate2::ROOM { any.push(0.0); assert_eq!((two.process(0.0, 0.0), any.value()), (0.0, 0.0), "after {before}, at {i}") }
        }
    }
    #[test]
    fn doubled_passes_the_band_and_stops_what_would_fold() {
        const N: usize = 40_000;
        for share in [0.01, 0.1, 0.2, 0.3, 0.4, 0.445] {
            // as shares of the double rate: the pitch, its image above, and one that would fold to where the pitch is
            let (at, image) = (share / 2.0, 1.0 - share / 2.0 - 0.5);
            let mut d = Doubled::default();
            let up: Vec<f32> = (0..N).flat_map(|i| d.up((std::f64::consts::TAU * share * i as f64).sin() as f32)).collect();
            let back: Vec<f32> = up.chunks(2).map(|x| d.down([x[0], x[1]])).collect();
            let folds: Vec<f32> = (0..2 * N).map(|i| (std::f64::consts::TAU * image * i as f64).sin() as f32).collect();
            let mut d = Doubled::default();
            let folded: Vec<f32> = folds.chunks(2).map(|x| d.down([x[0], x[1]])).collect();
            let got = [level(&up[N..], at), level(&up[N..], image), level(&back[N / 2..], share), level(&folded[N / 2..], share)];
            println!("{share}: {got:.2?} dB");
            assert!(got[0].abs() < 0.05 && got[1] < -80.0 && got[2].abs() < 0.05 && got[3] < -80.0, "{share}: {got:?}");
        }
    }
    /// What goes up and comes back is as loud as it was, whatever the host's rate, and the two sides don't mix.
    #[test]
    fn raised_gives_back_what_goes_in() {
        for (sr, doublings, times) in [(44.1e3, 3, 8), (48e3, 3, 8), (96e3, 3, 4), (192e3, 3, 2), (48e3, 2, 4), (96e3, 2, 2), (48e3, 1, 2), (192e3, 1, 2)] {
            let mut r = Raised::new(sr, doublings);
            assert_eq!(r.hertz(), sr as f64 * times as f64);
            for share in [0.01, 0.2, 0.4, 0.445] {
                r.clear();
                let mut steps = 0;
                let y: Vec<[f32; 2]> = (0..20_000).map(|i| {
                    let x = (std::f64::consts::TAU * share * i as f64).sin() as f32;
                    r.through([x, 0.0], |x| { steps += 1; [x[0], 0.5 * x[0]] })
                }).collect();
                assert_eq!(steps, 20_000 * times);
                for (side, theirs) in [(0, 0.0), (1, -6.02)] {
                    let got = level(&y[10_000..].iter().map(|y| y[side]).collect::<Vec<_>>(), share);
                    assert!((got - theirs).abs() < 0.1, "{sr}, {doublings} doublings, {share}: {got} dB");
                }
            }
        }
    }
}
