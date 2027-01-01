//! The voices that ring by themselves when a pulse strikes them: bass drum, bongos and conga, the snare's body, and the two coils of claves and rim shot.

use super::{code, drawn::*};
use synth_dsp::{board::Board, solver::In};

/// A pulse's way in: the trigger's wire falls by 15 V, and a capacitor and a diode let only that edge through.
fn pulse(b: &mut Board, to: &'static str) -> In {
    let pin = b.source("pin");
    b.c("pin", "k", 27e-9);
    b.r("k", "gnd", 270e3);
    b.d(to, "k");
    In::Volts(pin)
}
/// From the bus the amplifier sees a current: what goes through the last resistor.
struct Skin { into: f64, c: [f64; 4], pitch: f64, decay: f64, out: f64, load: f64 }
/// Each with its two trimmers, a pitch resistor and the one that sets how near it comes to ringing for ever, where they give page 15's pitch and length.
const SKINS: [Skin; 4] = [
    Skin { into: 150e3, c: [82e-9, 82e-9, 68e-9, 68e-9], pitch: 10e3 + 6406.0, decay: 100.0 + 304.0, out: 27e-9, load: 7.56e3 },
    Skin { into: 390e3, c: [8.2e-9, 8.2e-9, 6.8e-9, 6.8e-9], pitch: 10e3 + 5469.0, decay: 100.0 + 242.0, out: 2.2e-9, load: 1.5e6 + BUS },
    Skin { into: 390e3, c: [18e-9, 12e-9, 12e-9, 10e-9], pitch: 10e3 + 470.0, decay: 100.0 + 242.0, out: 8.2e-9, load: 680e3 + BUS },
    Skin { into: 390e3, c: [27e-9, 22e-9, 22e-9, 22e-9], pitch: 10e3 + 1719.0, decay: 100.0 + 211.0, out: 10e-9, load: 560e3 + BUS },
];
pub(super) fn skin(sr: f64, which: usize) -> Drawn<0> {
    let s = &SKINS[which];
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let pin = pulse(&mut b, "a");
    b.r("a", "m", s.into);
    b.r("m", "gnd", 56e3);
    b.r("m", "n1", 15e3);
    b.c("kk", "n1", s.c[0]);
    b.c("n1", "n2", s.c[1]);
    b.r("n2", "gnd", s.pitch);
    b.c("n2", "n3", s.c[2]);
    b.r("n3", "gnd", 15e3);
    b.c("n3", "b", s.c[3]);
    b.r("kk", "b", 1.5e6);
    b.r("+15", "kk", 10e3);
    npn(&mut b, "kk", "b", "e", AMPLIFIES);
    leaks(&mut b, "kk", "e", 1.03e-3);
    b.r("e", "gnd", s.decay);
    b.c("kk", "out", s.out);
    b.r("out", "gnd", s.load);
    Drawn::new(b, code::skin::WRITTEN, 1, &[(pin, SUPPLY)], &["out"], [], sr)
}
pub(super) fn body(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let pin = pulse(&mut b, "a"); // C508, R506, D506
    b.r("a", "m", 220e3); // R507
    b.r("m", "gnd", 68e3); // R517
    b.r("m", "n1", 15e3); // R516
    b.c("kk", "n1", 10e-9); // C509
    b.c("n1", "n2", 10e-9); // C510
    b.r("n2", "gnd", 15e3); // R518
    b.c("n2", "b", 5.6e-9); // C511
    b.c("kk", "b", 100e-12); // C512
    b.r("kk", "b", 1e6); // R519
    b.r("+15", "kk", 4.7e3); // R520
    npn(&mut b, "kk", "b", "gnd", AMPLIFIES); // Q505
    leaks(&mut b, "kk", "gnd", 2e-3);
    b.c("kk", "out", 22e-9); // C513
    b.r("out", "gnd", 1.5e6 + BUS); // R522
    // the noise's gate hangs on the same pulse: D507, R508, R523 and Q514's base
    b.d("a2", "k");
    b.r("a2", "b2", 470e3);
    b.r("b2", "+15", 820e3);
    b.d("b2", "gnd");
    Drawn::new(b, code::body::WRITTEN, 1, &[(pin, SUPPLY)], &["out"], [], sr)
}

/// The large coils' losses, which no page gives: fitted to how long the claves ring in a recording of one unit (F-1272).
const COIL_OHMS: f64 = 140.0;
pub(super) fn claves(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[]);
    let pin = pulse(&mut b, "a"); // C500, R500, D500
    b.r("a", "gnd", 2.2e6); // R501
    b.r("a", "t", 47e3); // R502
    b.c("t", "gnd", 4.7e-9); // C501
    b.c("t", "l", 2.2e-9); // C502
    coil(&mut b, "l", "w", "gnd", [0.7, COIL_OHMS, 6.45e-9], sr); // L1
    b.c("l", "gnd", 4.7e-9); // C506
    b.c("l", "o", 250e-12); // C503
    b.c("o", "gnd", 5.6e-9); // C505
    b.c("o", "out", 1e-9); // C504
    b.r("out", "gnd", BUS);
    Drawn::new(b, code::claves::WRITTEN, 0, &[(pin, SUPPLY)], &["out"], [], sr)
}
pub(super) fn rim(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[]);
    let pin = pulse(&mut b, "a"); // C590, R503, D501
    b.r("a", "l", 47e3); // R504
    b.r("l", "gnd", 47e3); // R505
    coil(&mut b, "l", "w", "gnd", [0.7, COIL_OHMS, 17e-9], sr); // L2
    b.c("l", "gnd", 16.5e-9); // C591, C592
    b.c("l", "out", 470e-12); // C593
    b.r("out", "gnd", BUS);
    Drawn::new(b, code::rim::WRITTEN, 0, &[(pin, SUPPLY)], &["out"], [], sr)
}

/// One of them, and what turns its volts at `out` into the current that it gives the bus; the bass drum's stay volts, for it goes to BALANCE first.
#[derive(Clone)]
pub struct Struck(Drawn<0>, f64);
impl Struck {
    pub fn skin(sr: f64, which: usize) -> Self { Self(skin(sr, which), if which == 0 { 1.0 } else { 1.0 / SKINS[which].load }) }
    pub fn body(sr: f64) -> Self { Self(body(sr), 1.0 / (1.5e6 + BUS)) }
    pub fn claves(sr: f64) -> Self { Self(claves(sr), 1.0 / BUS) }
    pub fn rim(sr: f64) -> Self { Self(rim(sr), 1.0 / BUS) }
    /// `pin`: volts of its trigger's wire.
    #[inline]
    pub fn next(&mut self, pin: f64) -> f64 {
        let [y] = self.0.next([pin]);
        y * self.1
    }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.steps.missed }
}
