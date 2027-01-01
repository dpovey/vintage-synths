//! The three toms: each has three triangle oscillators that a trigger starts afresh and an envelope bends down, and they share a burst of noise. One drawing with other capacitors for each.
//!
//! Divided as the snare drum is: `control` makes the envelopes, `Triangle` the oscillators, `body` rounds them, and `Hiss` is the noise that all three get.

use super::drawn::{Control, Drawn, S, SWING, Triangle, WITHIN, old_into_level, round, old_takes, track, turns_down};
use synth_dsp::{board::{Board, TRANSISTOR}, circuit::GROUND};

mod body_code;
mod control_code;
mod hiss_code;

/// LEVEL's track.
const LEVEL: f64 = 50e3;
/// What two of a 4069's inverters side by side add to the resistor that they charge the integrators through: an estimate.
const INVERTER: f64 = 750.0;
/// How far below ground the transistor across an integrator still holds it, `at` which volts: what it passes backwards for its base's current through R72, times R71.
/// The base is half a volt above its collector then, so it gets a little more the lower that is.
fn holds(at: f64) -> f64 { TRANSISTOR.2 * 10e3 * (14.38 - at) / 1.05e6 }

/// The capacitors in which the toms differ: the integrators', the one that lets the first oscillator past its resistor, the three envelopes'.
struct Parts { waves: [f64; 3], open: f64, first: f64, third: f64, decay: f64 }
const TOMS: [Parts; 3] = [
    Parts { waves: [0.022e-6, 0.033e-6, 0.012e-6], open: 0.01e-6, first: 0.22e-6, third: 0.056e-6, decay: 0.68e-6 },
    Parts { waves: [0.018e-6, 0.027e-6, 0.01e-6], open: 0.0068e-6, first: 0.15e-6, third: 0.056e-6, decay: 0.47e-6 },
    Parts { waves: [0.015e-6, 0.022e-6, 0.0082e-6], open: 0.0056e-6, first: 0.15e-6, third: 0.047e-6, decay: 0.47e-6 },
];

/// Numbers are the low tom's.
fn control(sr: f64, p: &Parts) -> Drawn<1> {
    let mut b = Board::new(&[("+15", 15.0)]);
    for n in ["trig", "charge"] { b.source(n); }
    b.r("trig", "b16", 22e3); // R93
    b.r("b16", "gnd", 10e3); // R94
    b.npn("t", "b16", "gnd"); // Q16
    b.r("t", "b15", 22e3); // R92
    b.r("+15", "b15", 10e3); // R90
    b.r("+15", "e15", 100.0); // R91
    b.pnp("pulse", "b15", "e15"); // Q15
    b.r("pulse", "gnd", 1e6 / 3.0); // R72, R74, R76, into three transistors' bases
    // Q17, which `Tom::charge` stands for, and R96
    b.r("charge", "c17", 100.0);
    b.d("c17", "g");
    // what empties it once the trigger is over: R198 and R200, behind the diode to `Hiss`
    b.r("g", "gnd", 200e3);
    // pitch, into an amplifier's input
    b.d("pulse", "slow"); // D15
    b.c("slow", "gnd", 0.1e-6); // C16
    b.r("slow", "gnd", 2.2e6); // R60
    b.d("pulse", "fast"); // D14
    b.c("fast", "gnd", 0.047e-6); // C17
    b.r("fast", "gnd", 470e3); // R61
    b.d("pulse", "open"); // D17
    b.c("open", "gnd", p.open); // C24
    b.r("open", "b18", 1e6); // R101
    b.d("g", "env1"); // D24
    b.c("env1", "gnd", p.first); // C22
    b.r("env1", "b19", 470e3); // R107
    b.d("g", "env3"); // D25
    b.c("env3", "gnd", p.third); // C25
    b.r("env3", "b21", 470e3); // R110
    b.d("g", "e21"); // D19
    b.c("e21", "gnd", p.decay); // C21
    let decay = b.moving("e21", "r111"); // VR11
    b.r("r111", "gnd", 56e3); // R111
    b.r("e21", "env2", 100e3); // R100
    b.c("env2", "gnd", p.decay); // C23
    b.r("env2", "b19", 220e3); // R108
    b.r("env2", "b20", 220e3); // R109
    for (n, reverse) in [("b18", TRANSISTOR.2), ("b19", S), ("b20", S), ("b21", S)] { old_takes(&mut b, n, reverse) }
    // each of the diodes has some 4 pF while it is shut. What these hold is gone within a sample or two
    for (n, farads) in [("pulse", WITHIN + 3.0 * 4e-12), ("g", WITHIN + 3.0 * 4e-12), ("t", WITHIN), ("c17", WITHIN), ("b18", WITHIN), ("b19", WITHIN), ("b20", WITHIN), ("b21", WITHIN)] {
        b.c(n, "gnd", farads);
        let n = b.at(n);
        b.c.emptied(n, GROUND);
    }
    Drawn::new(b, control_code::WRITTEN, &[("trig", 0.0), ("charge", 0.0)], &["pulse", "slow", "fast", "open", "env1", "env2", "env3", "g"], [(decay, track(500e3, 0.5))], sr)
}

fn body(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", 15.0)]);
    for n in ["tri1", "tri2", "tri3", "hiss", "open", "env1", "env2", "env3"] { b.source(n); }
    // R103, D20, D21, R104, R99; R105, D22, D23, R106, R98; R117, D27, D28, R116, R115
    for [tri, x, y] in [["tri1", "x1", "y1"], ["tri2", "x2", "y2"], ["tri3", "x3", "y3"]] {
        b.r(tri, x, 10e3);
        round(&mut b, x);
        b.r(x, y, 2.2e3);
        b.r(y, "gnd", 47.0);
    }
    // the first one's stroke comes past its resistor
    b.r("tri1", "c18", 1e3); // R102
    b.r("open", "b18", 1e6); // R101
    b.npn("c18", "b18", "x1"); // Q18
    b.c("b18", "gnd", WITHIN);
    b.r("hiss", "y3", 22e3); // R114
    b.r("env1", "b19", 470e3); // R107
    b.r("env2", "b19", 220e3); // R108
    b.r("env2", "b20", 220e3); // R109
    b.r("env3", "b21", 470e3); // R110
    for (y, base) in [("y1", "b19"), ("y2", "b20"), ("y3", "b21")] { turns_down(&mut b, y, base, "sum", S); }
    old_into_level(&mut b, "sum", LEVEL); // IC18a, VR12
    Drawn::new(b, body_code::WRITTEN, &["tri1", "tri2", "tri3", "hiss", "open", "env1", "env2", "env3"].map(|n| (n, 0.0)), &["out"], [], sr)
}

/// The toms' noise. R194 and C54 as they are from serial number 426700 on; before, 47k and 2200p.
#[derive(Clone)]
pub struct Hiss {
    circuit: Drawn<0>,
    /// Samples since a gate was open, and how many of those it goes on for. Shut it still lets some noise through, which is heard until the toms' third envelope is over: that falls with 26 ms.
    shut: u32,
    rests: u32,
}
impl Hiss {
    pub fn new(sr: f64) -> Self {
        let mut b = Board::new(&[("+15", 15.0)]);
        for n in ["noise", "g", "trig"] { b.source(n); }
        b.r("noise", "a", 22e3); // R190
        b.c("a", "gnd", 0.0047e-6); // C161
        b.c("a", "b", 0.0047e-6); // C51
        b.c("b", "c", 0.0047e-6); // C52
        b.r("c", "gnd", 220e3); // R192
        let (c, high) = (b.at("c"), b.at("high"));
        b.c.amplifier(c, high, high); // IC27b
        b.r("b", "high", 10e3); // R191
        b.c("high", "c53", 0.047e-6); // C53
        b.r("c53", "y", 1e3); // R195
        b.r("y", "gnd", 47.0); // R199
        b.r("high", "sum", 100e3); // R194
        b.d("g", "held"); // D26, D44, D45
        b.c("held", "gnd", 0.0047e-6); // C54
        b.r("held", "c34", 100e3); // R198
        b.r("c34", "b33", 100e3); // R200
        b.r("trig", "b34", 22e3); // R196, after D1 to D3
        b.r("b34", "gnd", 10e3); // R197
        b.npn("c34", "b34", "gnd"); // Q34
        b.c("c34", "gnd", WITHIN);
        turns_down(&mut b, "y", "b33", "sum", S); // Q33
        old_into_level(&mut b, "sum", 22e3); // IC27a, R193
        let circuit = Drawn::new(b, hiss_code::WRITTEN, &[("noise", 7.5), ("g", 0.0), ("trig", 0.0)], &["out"], [], sr);
        Self { circuit, shut: 0, rests: (0.08 * sr) as u32 }
    }
    /// Volts of noise for the toms. `gate`: the highest of their `Tom::gate`, and `trigger` of their triggers.
    #[inline]
    pub fn next(&mut self, noise: f64, gate: f64, trigger: f64) -> f64 {
        // half a volt opens nothing behind D26
        self.shut = if gate > 0.5 || trigger > 0.0 { 0 } else { self.shut.saturating_add(1) };
        if self.shut > self.rests { return 0.0 }
        let [y] = self.circuit.next([noise, gate, (trigger - 0.6).max(0.0)]);
        y
    }
    pub fn settle(&mut self) { (self.shut, _) = (0, self.circuit.settle()) }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.circuit.steps.missed }
}

/// The knobs as shares of their tracks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub decay: f32 }

#[derive(Clone)]
pub struct Tom {
    control: Control<1, 8>,
    waves: [Triangle; 3],
    body: Drawn<0>,
    /// What an oscillator's integrator goes in a sample for each volt, and the share of the way it goes while it is held.
    each: [f64; 3],
    held: [f64; 3],
    /// What it opens the noise with, in volts; and a sample before.
    pub gate: f64,
    before: f64,
}
impl Tom {
    /// `which`: low, middle and high from 0.
    pub fn new(sr: f64, which: usize) -> Self {
        let p = &TOMS[which];
        Self {
            control: Control::new(|sr| control(sr, p), sr), waves: Default::default(), body: body(sr),
            each: p.waves.map(|c| 1.0 / ((47e3 + INVERTER) * c * sr)), held: p.waves.map(|c| 1.0 - (-1.0 / (10e3 * c * sr)).exp()), gate: 0.0, before: 0.0,
        }
    }
    /// Volts behind R96 that charge the envelopes as Q17 does. The trigger's transistor takes current from its base through D18 and R97, and it passes `TRANSISTOR.1` times that; once its
    /// collector has nearly come up to the accent, it is only R96. Solved as a transistor it stood between those two, and now and then the solver found no answer. 0.55 V are for the diode
    /// that keeps it from emptying anything.
    fn charge(&self, trigger: f64, accent: f64) -> f64 {
        if trigger < 2.0 { return 0.0 }
        let most = TRANSISTOR.1 * (accent - 1.25).max(0.0) / 100e3;
        // where the envelopes will be at the end of this sample
        let there = 2.0 * self.gate - self.before;
        (there + 100.0 * most).min(accent - 0.02) + 0.55
    }
    /// Volts at the output with LEVEL open. `accent`: at the emitters of the transistors that charge the envelopes; `hiss`: what `Hiss` gave last.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, hiss: f64, k: Knobs) -> f64 {
        let [pulse, slow, fast, open, env1, env2, env3, gate] = self.control.next([trigger, self.charge(trigger, accent)], [track(500e3, k.decay)]);
        (self.before, self.gate) = (self.gate, gate);
        // the inverters' supplies: R113, VR10 and R112, and that turned over with the envelopes added by R60, R61, R64 and R66
        let above = 15.0 * (10e3 + 10e3 * k.tune as f64) / 88e3;
        let below = above + slow * 100.0 / 2200.0 + fast * 100.0 / 470.0;
        let tri: [f64; 3] = std::array::from_fn(|i| if pulse > 1.0 {
            self.waves[i].down = true;
            // R71 and Q13, which holds it below ground only with its small gain backwards
            let holds = holds(self.waves[i].volts);
            if self.waves[i].volts > -holds { self.waves[i].held(-above * 10.0 / 47.75, self.held[i]) } else {
                self.waves[i].volts -= (above - 4.775 * holds) * self.each[i];
                self.waves[i].volts
            }
        } else { self.waves[i].next(below * self.each[i], above * self.each[i], -SWING / 2.0, SWING / 2.0) });
        let [y] = self.body.next([tri[0], tri[1], tri[2], hiss, open, env1, env2, env3]);
        y
    }
    pub fn settle(&mut self) {
        self.control.settle();
        self.body.settle();
        self.waves = Default::default();
        (self.gate, self.before) = (0.0, 0.0);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.control.missed() + self.body.steps.missed }
}

#[cfg(test)]
mod tests;
