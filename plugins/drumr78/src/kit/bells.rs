//! What never stops sounding: the cow bell's two transistors that oscillate, and the metallic beat's three pairs of inverters.

use super::{code, drawn::*};
use synth_dsp::{board::Board, solver::In};

/// R678, R680 and R679: what the two bells' sum has behind it, and how much of each is in it.
pub const BELL_SUM: f64 = 1.0 / (1.0 / 150e3 + 1.0 / 100e3 + 1.0 / 2.7e3);
/// R578 to R581: the same of the three squares.
pub const METAL_SUM: f64 = 1.0 / (3.0 / 470e3 + 1.0 / 10e3);
/// VR67 and VR68 trimmed to page 15's 800 and 555 Hz, in ngspice.
struct Bell { c: [f64; 3], pitch: f64, out: f64 }
const BELLS: [Bell; 2] = [Bell { c: [8.2e-9; 3], pitch: 2.2e3 + 4.273e3, out: 150e3 }, Bell { c: [18e-9, 10e-9, 10e-9], pitch: 2.2e3 + 3.11e3, out: 100e3 }];
pub(super) fn bell(sr: f64, which: usize) -> Drawn<0> {
    let o = &BELLS[which];
    let mut b = Board::new(&[("+5", 5.0)]);
    let nudge = In::Amps(b.at("b"));
    b.c("kk", "l", o.c[0]);
    b.c("l", "r", o.c[1]);
    b.c("r", "b", o.c[2]);
    b.r("l", "gnd", o.pitch);
    b.r("r", "gnd", 4.7e3);
    b.r("kk", "b", 1.5e6);
    b.r("+5", "kk", 8.2e3);
    npn(&mut b, "kk", "b", "gnd", SWITCHES);
    leaks(&mut b, "kk", "gnd", 0.33e-3);
    b.r("kk", "gnd", o.out + BELL_SUM);
    Drawn::new(b, code::bell::WRITTEN, 1, &[(nudge, 0.0)], &["kk"], [], sr)
}
#[derive(Clone)]
pub struct Bells([Drawn<0>; 2]);
impl Bells {
    /// They swing for half a second first, which takes long: once for each rate.
    pub fn new(sr: f64) -> Self { synth_dsp::rested::kept(format!("drumr78 bells {sr:?}"), || Some(Self::swinging(sr))).expect("they are made") }
    fn swinging(sr: f64) -> Self {
        Self([0, 1].map(|i| {
            let mut b = bell(sr, i);
            // at rest it would stay there; as the power comes on, nothing is
            let _: [f64; 1] = b.next([1e-6]);
            for _ in 0..(0.5 * sr) as usize { let _: [f64; 1] = b.next([0.0]); }
            b.steps.begins_here();
            b
        }))
    }
    /// As new ones, in the middle of their swing.
    pub fn renew(&mut self) { for b in &mut self.0 { b.settle() } }
    /// Volts of their sum.
    #[inline]
    pub fn next(&mut self) -> f64 {
        let [[a], [b]]: [[f64; 1]; 2] = self.0.each_mut().map(|b| b.next([0.0]));
        BELL_SUM * (a / BELLS[0].out + b / BELLS[1].out)
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.iter().map(|b| b.steps.missed).sum() }
}

/// Trimmed to page 15's pitches (VR64 to VR66).
const SQUARES_HZ: [f64; 3] = [6170.0, 5620.0, 4080.0];
/// Where in their turns they begin.
const APART: [f64; 3] = [0.0, 0.3, 0.7];
#[derive(Clone)]
pub struct Squares { at: [f64; 3], each: [f64; 3] }
impl Squares {
    pub fn new(sr: f64) -> Self { Self { at: APART, each: SQUARES_HZ.map(|hz| hz / sr) } }
    pub fn renew(&mut self) { self.at = APART }
    /// Volts of their sum: inverters on 5 V, each edge where it falls between samples. A step is drawn over two samples, which keeps what folds down.
    #[inline]
    pub fn next(&mut self) -> f64 {
        let mut sum = 0.0;
        for (at, each) in self.at.iter_mut().zip(self.each) {
            *at = (*at + each).fract();
            let edge = |t: f64| if t < each { let x = t / each - 1.0; -x * x } else if t > 1.0 - each { let x = (t - 1.0) / each + 1.0; x * x } else { 0.0 };
            sum += if *at < 0.5 { 1.0 } else { -1.0 } + edge(*at) - edge((*at + 0.5).fract());
        }
        sum * 2.5 * METAL_SUM / 470e3
    }
}
