//! The guiro's scrape: two transistors that switch each other on and off for as long as the trigger lasts, slowly for a long scrape and faster for a short one.

use super::{code, drawn::*};
use synth_dsp::{board::Board, solver::In};

/// VR59, which sets both speeds.
const SPEED: f64 = 40e3;
/// Behind R671 and R677: volts while it rests and while it scrapes. Behind R670: slow and fast.
const HELD: (f64, f64) = (DOWN * 0.18, SUPPLY * 18.0 / 110.0);
pub(super) fn scrape(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let [scrapes, fast] = ["scrapes", "fast"].map(|n| In::Volts(b.source(n)));
    b.r("+15", "foot", 10e3); // R549
    b.r("foot", "gnd", 820.0); // R550
    b.c("foot", "gnd", 100e-6); // C507
    b.r("scrapes", "s", 14.9e3); // R669, R671, R677
    b.d("b1", "s"); // D519
    b.r("fast", "f", 10e3); // R670
    b.d("f", "fk"); // D527
    b.r("fk", "m", 47e3); // R672
    b.r("b1", "m", 82e3); // R543
    b.r("b2", "m", 56e3); // R544
    b.r("m", "+15", 56e3 + SPEED); // R545, VR59
    b.r("+15", "r", 3.9e3); // R676
    b.r("r", "k1", 5.6e3); // R673
    b.r("r", "d", 15e3); // R674
    b.r("r", "k2", 10e3); // R675
    npn(&mut b, "k1", "b1", "foot", SWITCHES); // Q520
    npn(&mut b, "k2", "b2", "foot", SWITCHES); // Q521
    b.c("k1", "b2", 68e-9); // C529
    b.c("d", "b1", 68e-9); // C530
    b.d("d", "k2"); // D520
    Drawn::new(b, code::scrape::WRITTEN, 1, &[(scrapes, HELD.0), (fast, DOWN)], &["k2", "foot"], [], sr)
}
/// Volts that it gives its tone while it rests: what opens that, and the foot that they share. What flows through Q521 lifts the foot from the 1.14 that R549 and R550 would give.
pub(super) fn rests(sr: f64) -> [f64; 2] { scrape(sr).next([HELD.0, DOWN]) }
#[derive(Clone)]
pub struct Scrape {
    circuit: Drawn<0>,
    /// For a sample in which the two switch at once and no answer is found: the same in steps a sixteenth as long.
    fine: Drawn<0>,
}
const FINER: usize = 16;
impl Scrape {
    pub fn new(sr: f64) -> Self { Self { circuit: scrape(sr), fine: scrape(FINER as f64 * sr) } }
    /// Volts that open its tone, and those at its foot.
    #[inline]
    pub fn next(&mut self, scrapes: bool, fast: bool) -> [f64; 2] {
        let x = [if scrapes { HELD.1 } else { HELD.0 }, if fast { SUPPLY } else { DOWN }];
        let was = self.circuit.steps.missed;
        let y = self.circuit.next(x);
        if self.circuit.steps.missed == was { return y }
        // the capacitors still have what they had before it
        self.circuit.steps.missed = was;
        self.fine.steps.take_over(&self.circuit.steps);
        // between two of these the switching may still have no answer. That is over by the last, and the capacitors wait for it
        let was = self.fine.steps.missed;
        for _ in 1..FINER { self.fine.next::<2, 2>(x); }
        self.fine.steps.missed = was;
        let y = self.fine.next(x);
        self.circuit.steps.take_over(&self.fine.steps);
        y
    }
    pub fn settle(&mut self) { self.circuit.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.circuit.steps.missed + self.fine.steps.missed }
}
