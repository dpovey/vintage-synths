//! The full-size vocoder's 22 bands: a low-pass, 20 band-passes of eight poles about a quarter of an octave apart, and a high-pass.
//! The centres, the slopes and what a band passes of its neighbour are the maker's figures of 1976; followers, slewing and the lift of the
//! treble are the 16-band sibling's. A `Listener` measures a voice, or passes it through as an equaliser; a `Speaker` gives a sound those levels.

use super::bands::{Row, Section, Shelf, step, tau};
use super::{Ears, Follow, Motion, Thin, lift};

pub const BANDS: usize = 22;
pub type Levels = [f32; BANDS];

/// The band-passes' centres as printed, but for the 19th, which the brochure leaves out: that one is midway between its neighbours.
const CENTRES: [f32; BANDS - 2] = [
    205.0, 249.0, 303.0, 367.0, 444.0, 539.0, 653.0, 791.0, 958.0, 1161.0, 1406.0, 1703.0, 2064.0, 2500.0, 3030.0, 3670.0, 4447.0, 5388.0, 6519.0, 7888.0,
];
/// Four equal sections with this resonance are 15.7 dB down at the neighbour's centre, for the 16 of the brochure, and fall by 24 dB an octave
/// in the end. It is also the resonance of two of the three sections of the sibling's band.
const Q: f32 = 3.13;
/// The outer two, a corner and the resonances of its two sections: chosen for the flattest sum with the bands beside them.
const LOW: (f32, [f32; 2]) = (176.4, [0.3154, 1.4003]);
const HIGH: (f32, [f32; 2]) = (9497.0, [0.4079, 1.1090]);
/// All bands open are this much quieter than what went in, for neighbours partly cancel.
const MAKE_UP: f32 = 1.45;
/// The inputs are coupled: a real unit was 4 to 5 dB down at 20 Hz.
const COUPLING_HZ: f32 = 22.0;

/// Where each band is: its middle, or for the outer two their corner.
pub fn centre_hz(band: usize) -> f32 {
    match band {
        0 => LOW.0,
        b if b == BANDS - 1 => HIGH.0,
        b => CENTRES[b - 1],
    }
}

/// How far each band of a real unit might be off its centre, in shares of the 3 % that the brochure allows: one draw of random numbers for the bank that
/// listens, and one for the bank that speaks.
const OFF: [Levels; 2] = [
    [0.0, 0.62, -0.81, 0.35, -0.12, 0.94, -0.47, 0.71, -0.93, 0.18, -0.58, 0.83, -0.26, 0.49, -0.99, 0.07, 0.77, -0.68, 0.41, -0.34, 0.90, 0.0],
    [0.0, -0.44, 0.88, -0.73, 0.21, -0.64, 0.97, 0.15, 0.56, -0.86, 0.39, -0.30, 0.79, -0.95, 0.66, -0.51, -0.09, 0.92, -0.77, 0.60, -0.23, 0.0],
];
const TOLERANCE: f32 = 0.03;

/// `off`: how far from its centre, as a share of it.
fn sections(band: usize, off: f32) -> [Section; 4] {
    const THROUGH: Section = Section { hz: 1000.0, q: 0.5, n: [1.0, 2.0, 1.0] };
    let pair = |(hz, q): (f32, [f32; 2]), n| [Section { hz, q: q[0], n }, Section { hz, q: q[1], n }, THROUGH, THROUGH];
    match band {
        0 => pair(LOW, [0.0, 0.0, 1.0]),
        b if b == BANDS - 1 => pair(HIGH, [1.0, 0.0, 0.0]),
        b => [Section { hz: CENTRES[b - 1] * (1.0 + off), q: Q, n: [0.0, 1.0 / Q, 0.0] }; 4],
    }
}
/// How much a band passes at `hz`, before the digital filter bends its top end. 1 at its centre.
pub fn gain(band: usize, hz: f32) -> f32 {
    sections(band, 0.0).iter().map(|s| s.gain(hz)).product()
}

fn rows(off: &Levels, sr: f32) -> [Row<BANDS>; 4] {
    std::array::from_fn(|row| Row::new(std::array::from_fn(|b| {
        let mut s = sections(b, off[b])[row];
        // a digital band-pass narrows towards the top of its range
        if (1..BANDS - 1).contains(&b) {
            let w = (std::f32::consts::TAU * s.hz / sr).min(2.8);
            s.q *= w.sin() / w;
            s.n[1] = 1.0 / s.q;
        }
        s
    }), sr))
}

#[derive(Clone)]
struct Bank([Row<BANDS>; 4]);
impl Bank {
    fn new(off: &Levels, sr: f32) -> Self {
        Self(rows(off, sr))
    }
    /// Each band's own sound in, and out.
    #[inline]
    fn pass(&mut self, mut y: Levels) -> Levels {
        for r in &mut self.0 { r.next(&mut y) }
        y
    }
    fn retune(&mut self, off: &Levels, sr: f32) {
        for (old, new) in self.0.iter_mut().zip(rows(off, sr)) { old.retune(new) }
    }
    fn clear(&mut self) {
        for r in &mut self.0 { r.clear() }
    }
}
fn off(bank: usize, loose: bool) -> Levels {
    OFF[bank].map(|o| if loose { TOLERANCE * o } else { 0.0 })
}

/// Splits a voice into the bands and follows each.
#[derive(Clone)]
pub struct Listener {
    sr: f32,
    coupling: Thin,
    lift: Shelf,
    bank: Bank,
    follow: Follow<BANDS>,
    bands: Levels,
    /// Takes the lift off again.
    settle: Shelf,
}
impl Listener {
    pub fn new(sr: f32) -> Self {
        // the bands at the sibling's frequencies, or nearest to them
        let ears = Ears { voiced: &[0, 1, 3, 6, 8, 11], unvoiced: &[19, 20, 21], trim: UNVOICED_TRIM };
        Self {
            sr,
            coupling: Thin { low: 0.0, k: step(tau(COUPLING_HZ), sr) },
            lift: lift(sr),
            bank: Bank::new(&off(0, false), sr),
            follow: Follow::new(std::array::from_fn(centre_hz), ears, sr),
            bands: [0.0; BANDS],
            settle: Shelf::new(1.0 / 0.97, 2680.0, 264.0, sr),
        }
    }
    #[inline]
    pub fn next(&mut self, voice: f32, motion: &Motion) {
        let x = self.lift.next(self.coupling.next(voice));
        self.bands = self.bank.pass([x; BANDS]);
        self.follow.next(x, self.bands.map(f32::abs), motion);
    }
    /// The voice itself through the bands at these levels: a graphic equaliser.
    #[inline]
    pub fn equalised(&mut self, levels: &Levels) -> f32 {
        self.settle.next(MAKE_UP * self.bands.iter().zip(levels).map(|(b, l)| b * l).sum::<f32>())
    }
    /// How loud each band is, after slewing or freezing.
    pub fn levels(&self) -> &Levels {
        &self.follow.levels
    }
    /// The last decision; it stands through silence.
    pub fn voiced(&self) -> bool {
        self.follow.voiced
    }
    /// Whether each band is a little off its centre, as in a real unit, or exactly on it.
    pub fn loosen(&mut self, loose: bool) {
        self.bank.retune(&off(0, loose), self.sr);
    }
    pub fn clear(&mut self) {
        self.hush();
        self.follow.clear();
    }
    /// Forgets the voice, but not how loud it made each band, which may be frozen.
    pub fn hush(&mut self) {
        self.coupling.low = 0.0;
        self.lift.clear();
        self.bank.clear();
        self.settle.clear();
        self.bands = [0.0; BANDS];
    }
}
/// How much the three highest bands count against the voiced ones. The circuit's own isn't known.
const UNVOICED_TRIM: f32 = 0.45;

/// Gives a sound the levels it is told. Each amplifier sits before its band's filter, which keeps what it does to the sound within the band.
#[derive(Clone)]
pub struct Speaker {
    sr: f32,
    coupling: Thin,
    lift: Shelf,
    bank: Bank,
    drop: Shelf,
}
impl Speaker {
    pub fn new(sr: f32) -> Self {
        Self {
            sr,
            coupling: Thin { low: 0.0, k: step(tau(COUPLING_HZ), sr) },
            lift: lift(sr),
            bank: Bank::new(&off(1, false), sr),
            drop: Shelf::new(1.0, 1064.0, 251.0, sr),
        }
    }
    #[inline]
    pub fn next(&mut self, x: f32, levels: &Levels) -> f32 {
        let x = MAKE_UP * self.lift.next(self.coupling.next(x));
        // all the same way up: neighbours cancel a little where they meet, and evenly, which gives the flattest sum
        let y = self.bank.pass(levels.map(|l| l * x));
        self.drop.next(y.iter().sum())
    }
    /// See `Listener::loosen`.
    pub fn loosen(&mut self, loose: bool) {
        self.bank.retune(&off(1, loose), self.sr);
    }
    pub fn clear(&mut self) {
        self.coupling.low = 0.0;
        self.lift.clear();
        self.bank.clear();
        self.drop.clear();
    }
}

#[cfg(test)]
mod tests;
