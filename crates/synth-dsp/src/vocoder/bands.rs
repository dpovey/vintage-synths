//! A bank of 16 filters side by side: a low-pass, 14 band-passes a third of an octave apart and a high-pass. Each is three
//! second-order sections. A band's sections are tuned a little apart, which gives it a flat top and steep sides.

use std::f32::consts::{PI, TAU};

pub const BANDS: usize = 16;
pub type Levels = [f32; BANDS];

/// The highest band-pass, and the steps down from it to the lowest.
const TOP_HZ: f32 = 4100.0;
const BELOW_TOP: f32 = 13.0;
/// The two bands at the ends.
const LOW: (f32, f32) = (36.0, 129.0);
const HIGH: (f32, f32) = (16_900.0, 6047.0);

/// Where each band is: its middle, or for the outer two the corner next to the others.
pub fn centre_hz(band: usize) -> f32 {
    match band {
        0 => LOW.1,
        b if b == BANDS - 1 => HIGH.1,
        b => TOP_HZ * ((b as f32 - 1.0 - BELOW_TOP) / 3.0).exp2(),
    }
}

/// Above this the digital filters bend.
const EXACT_HZ: f32 = 8000.0;

/// (n2 s^2 + n1 s + n0) / (s^2 + s/q + 1), with s in units of the section's own frequency.
#[derive(Clone, Copy)]
pub(super) struct Section {
    pub(super) hz: f32,
    pub(super) q: f32,
    pub(super) n: [f32; 3],
}
impl Section {
    const THROUGH: Self = Self { hz: 1000.0, q: 0.5, n: [1.0, 2.0, 1.0] };
    pub(super) fn gain(&self, hz: f32) -> f32 {
        let s = hz / self.hz;
        let [n2, n1, n0] = self.n;
        (n0 - n2 * s * s).hypot(n1 * s) / (1.0 - s * s).hypot(s / self.q)
    }
}

/// What the bank listens with is a little sharper at the bottom than what it speaks with.
#[derive(Clone, Copy, PartialEq)]
pub enum Use {
    Listen,
    Speak,
}

fn sections(band: usize, usage: Use) -> [Section; 3] {
    match band {
        0 => {
            let q = if usage == Use::Listen { 3.9 } else { 1.77 };
            // a high-pass at 27 Hz and a low-pass at 48 Hz are one broad band-pass
            [Section { hz: LOW.0, q: 0.48, n: [0.0, 1.0 / 0.48, 0.0] }, Section { hz: LOW.1, q, n: [0.0, 0.0, 1.0] }, Section::THROUGH]
        }
        b if b == BANDS - 1 => {
            // s / (s + 1), written with one more pole and the zero that cancels it
            [Section { hz: HIGH.0, q: 0.5, n: [1.0, 1.0, 0.0] }, Section { hz: HIGH.1, q: 2.44, n: [1.0, 0.0, 0.0] }, Section::THROUGH]
        }
        b => {
            let k = centre_hz(b) / TOP_HZ;
            [
                Section { hz: 4159.0 * k, q: 3.13, n: [0.0, 1.0 / 3.13, 0.0] },
                Section { hz: 4509.0 * k, q: 3.13, n: [0.0, 1.0 / 3.13, 1.0] },
                Section { hz: 3695.0 * k, q: 3.05, n: [1.0, 1.0 / 3.05, 0.0] },
            ]
        }
    }
}

/// How much a band passes at `hz`, before the digital filter bends its top end. 1 at its loudest.
pub fn gain(band: usize, usage: Use, hz: f32) -> f32 {
    raw(band, usage, hz) / loudest(band, usage)
}
fn raw(band: usize, usage: Use, hz: f32) -> f32 {
    sections(band, usage).iter().map(|s| s.gain(hz)).product()
}
fn loudest(band: usize, usage: Use) -> f32 {
    (0..400).map(|i| raw(band, usage, 40.0 * (i as f32 / 400.0 * 8.6).exp2())).fold(0.0, f32::max)
}

/// One section of every band: state-variable filters with trapezoidal integrators.
#[derive(Clone)]
pub(super) struct Row<const N: usize> {
    a1: [f32; N],
    a2: [f32; N],
    a3: [f32; N],
    /// The output from the input and the two states.
    m0: [f32; N],
    m1: [f32; N],
    m2: [f32; N],
    s1: [f32; N],
    s2: [f32; N],
}
impl<const N: usize> Row<N> {
    pub(super) fn new(of: [Section; N], sr: f32) -> Self {
        let mut r = Self { a1: [0.0; N], a2: [0.0; N], a3: [0.0; N], m0: [0.0; N], m1: [0.0; N], m2: [0.0; N], s1: [0.0; N], s2: [0.0; N] };
        for (i, s) in of.iter().enumerate() {
            // exact at the section's own frequency, or within the band if that is above it
            let exact = s.hz.min(EXACT_HZ).min(0.45 * sr);
            let g = (PI * exact / sr).tan() * s.hz / exact;
            let k = 1.0 / s.q;
            let [n2, n1, n0] = s.n;
            r.a1[i] = 1.0 / (1.0 + g * (g + k));
            r.a2[i] = g * r.a1[i];
            r.a3[i] = g * r.a2[i];
            // the high-pass is the input less the other two
            (r.m0[i], r.m1[i], r.m2[i]) = (n2, n1 - n2 * k, n0 - n2);
        }
        r
    }
    /// A notch at each frequency, as broad as a twin T's.
    pub(super) fn notches(hz: &[f32; N], sr: f32) -> Self {
        Self::new(hz.map(|hz| Section { hz, q: 0.25, n: [1.0, 0.0, 1.0] }), sr)
    }
    #[inline]
    pub(super) fn next(&mut self, x: &mut [f32; N]) {
        for (i, x) in x.iter_mut().enumerate() {
            let v3 = *x - self.s2[i];
            let v1 = self.a1[i] * self.s1[i] + self.a2[i] * v3;
            let v2 = self.s2[i] + self.a2[i] * self.s1[i] + self.a3[i] * v3;
            self.s1[i] = 2.0 * v1 - self.s1[i];
            self.s2[i] = 2.0 * v2 - self.s2[i];
            *x = self.m0[i] * *x + self.m1[i] * v1 + self.m2[i] * v2;
        }
    }
    /// Takes the other's tuning and goes on from where it is.
    pub(super) fn retune(&mut self, to: Self) {
        *self = Self { s1: self.s1, s2: self.s2, ..to };
    }
    pub(super) fn clear(&mut self) {
        (self.s1, self.s2) = ([0.0; N], [0.0; N]);
    }
}

#[derive(Clone)]
pub struct Bank {
    rows: [Row<BANDS>; 3],
    scale: Levels,
}
impl Bank {
    pub fn new(usage: Use, sr: f32) -> Self {
        Self {
            rows: std::array::from_fn(|row| Row::new(std::array::from_fn(|b| sections(b, usage)[row]), sr)),
            scale: std::array::from_fn(|b| 1.0 / loudest(b, usage)),
        }
    }
    /// The sound split into its bands.
    #[inline]
    pub fn split(&mut self, x: f32) -> Levels {
        let mut y = self.scale.map(|s| s * x);
        for r in &mut self.rows { r.next(&mut y) }
        y
    }
    /// The bands at these levels, together. The amplifiers sit after the first section, so the others smooth what they do.
    /// Every other band is turned over: neighbours then add where they meet instead of cancelling. The outer two are turned the way that leaves no hole beside them.
    #[inline]
    pub fn shape(&mut self, x: f32, levels: &Levels) -> f32 {
        let mut y = self.scale.map(|s| s * x);
        self.rows[0].next(&mut y);
        for (y, l) in y.iter_mut().zip(levels) { *y *= l }
        self.rows[1].next(&mut y);
        self.rows[2].next(&mut y);
        let inner: f32 = y[1..BANDS - 1].chunks_exact(2).map(|p| p[0] - p[1]).sum();
        inner + y[0] - y[BANDS - 1]
    }
    pub fn clear(&mut self) {
        for r in &mut self.rows { r.clear() }
    }
}

/// A gentle step in the tone: `low` below `zero_hz`, and louder or quieter by pole / zero above both.
#[derive(Clone)]
pub struct Shelf {
    b: [f32; 2],
    a: f32,
    z: f32,
}
impl Shelf {
    pub fn new(low: f32, zero_hz: f32, pole_hz: f32, sr: f32) -> Self {
        // matched where the step is, not at half the sample rate
        let mid = (zero_hz * pole_hz).sqrt().min(0.45 * sr);
        let k = 1.0 / (PI * mid / sr).tan();
        let (z, p) = (k * mid / zero_hz, k * mid / pole_hz);
        let a0 = 1.0 + p;
        Self { b: [low * (1.0 + z) / a0, low * (1.0 - z) / a0], a: (1.0 - p) / a0, z: 0.0 }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z;
        self.z = self.b[1] * x - self.a * y;
        y
    }
    pub fn clear(&mut self) {
        self.z = 0.0;
    }
}

/// A first-order smoother's step for this time constant.
#[inline]
pub(super) fn step(tau_s: f32, sr: f32) -> f32 {
    1.0 - (-1.0 / (tau_s * sr)).exp()
}
/// The time constant of a corner.
pub(super) fn tau(hz: f32) -> f32 {
    1.0 / (TAU * hz)
}
