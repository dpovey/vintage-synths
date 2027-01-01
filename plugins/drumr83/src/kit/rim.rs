//! The rim shot: three amplifiers with a bridged T around each ring from one trigger, clip, and are clipped once more together; an envelope turns the sum down.

use super::drawn::{Drawn, S, SWING, WITHIN, round, track, turns_down};
use synth_dsp::{board::Board, circuit::GROUND};

mod rim_code;

/// LEVEL's track.
const LEVEL: f64 = 100e3;
/// An M5218's gain times bandwidth, and how fast it moves in volts a second.
const OP_AMP: (f64, f64) = (7e6, 2.2e6);

fn rim(sr: f64) -> Drawn<1> {
    let mut b = Board::new(&[("+15", 15.0)]);
    for n in ["trig", "acc"] { b.source(n); }
    b.c("trig", "a", 0.018e-6); // C111
    b.d("a", "a2"); // D89
    b.r("a2", "b", 22e3); // R396
    b.r("b", "gnd", 22e3); // R395
    b.r("a", "b63", 22e3); // R399
    b.r("b63", "gnd", 10e3); // R398
    b.npn("c63", "b63", "gnd"); // Q63
    b.d("k90", "c63"); // D90
    b.r("b64", "k90", 47e3); // R400
    b.r("acc", "b64", 1e6); // R402
    b.pnp("c64", "b64", "acc"); // Q64
    b.r("c64", "env", 2.7e3); // R401
    b.c("env", "gnd", 0.047e-6); // C119
    b.r("env", "b65", 1e6); // R403
    for n in ["c63", "k90", "c64"] { b.c(n, "gnd", WITHIN); }
    // IC48a, R407, C113, C112, R394, R408; IC49a, R414, C116, C115, R411, R415; IC49b, R416, C118, C117, R404, R417, which is 3.3k from serial number 415300 on and was 12k
    for ([minus, mid, out], r, c, on) in [(["m1", "t1", "o1"], 470e3, 0.01e-6, 12e3), (["m2", "t2", "o2"], 330e3, 0.027e-6, 12e3), (["m3", "t3", "o3"], 470e3, 0.0047e-6, 3.3e3)] {
        let [p, m, o] = ["b", minus, out].map(|n| b.at(n));
        b.c.op_amp(p, m, o, OP_AMP.0, OP_AMP.1, SWING);
        b.r(minus, out, r);
        b.c(minus, mid, c);
        b.c(mid, out, c);
        b.r(mid, "gnd", 2.2e3);
        b.r(out, "x", on);
    }
    round(&mut b, "x"); // D91, D92
    b.r("x", "y", 12e3); // R423
    b.r("y", "gnd", 680.0); // R418
    turns_down(&mut b, "y", "b65", "sum", S); // Q65
    let (sum, o) = (b.at("sum"), b.at("o50"));
    b.c.amplifier(GROUND, sum, o); // IC50a
    let level = b.moving("sum", "o50"); // VR19
    b.c("sum", "o50", 220e-12); // C120
    b.c("o50", "h", 0.01e-6); // C121
    b.c("h", "i", 0.01e-6); // C122
    b.r("i", "gnd", 220e3); // R420
    let [i, n, out] = ["i", "n", "out"].map(|n| b.at(n));
    b.c.amplifier(i, n, out); // IC50b
    b.r("n", "gnd", 4.7e3); // R419
    b.r("n", "out", 4.7e3); // R421
    b.r("h", "n", 22e3); // R422
    Drawn::new(b, rim_code::WRITTEN, 1, &[("trig", 0.0), ("acc", 5.0)], &["out"], [(level, track(LEVEL, 0.5))], sr)
}

#[derive(Clone)]
pub struct Rim(Drawn<1>);
impl Rim {
    pub fn new(sr: f64) -> Self { Self(rim(sr)) }
    /// Volts at the output. `accent`: at the emitter of the transistor that charges the envelope; `level`: the knob's share of its track, which is in the circuit here.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, level: f32) -> f64 {
        self.0.turn([track(LEVEL, level)]);
        let [y] = self.0.next([trigger, accent]);
        y
    }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.steps.missed }
}

#[cfg(test)]
mod tests;
