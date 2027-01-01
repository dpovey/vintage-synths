//! The hand clap: four comparators make a saw of an envelope, three teeth and a long tail, and it sets how much of the noise an amplifier passes; beside it a slower envelope lets
//! a darker part of the noise through, for the room.
//!
//! The comparators only ever pull a node to -15 V or let it go, and between those moments every capacitor goes up or down by itself, so they are plain sums here. What is heard is solved.

use super::drawn::{Drawn, S, old_into_level, turns_down};
use synth_dsp::{board::Board, circuit::GROUND};

mod sound_code;

/// LEVEL's track.
const LEVEL: f64 = 50e3;
/// Where the trimmer leaves the second base of the pair that sets the amplifier, below ground. The notes have it turned until the last clap is 2 V from top to bottom with LEVEL in the middle.
const TRIM: f64 = 0.468;
/// Where a comparator pulls to: 0.1 V above its supply, behind some 60 ohms, against the resistor to ground on its output.
const fn pulled(load: f64) -> f64 { -14.9 * load / (load + 60.0) }
const DOWN: f64 = pulled(10e3);
/// A transistor's base above -15 V.
const BASE: f64 = -14.4;
const VT: f64 = 0.02585;

fn sound(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", 15.0)]);
    for n in ["noise", "passed", "room"] { b.source(n); }
    b.r("noise", "m", 47e3); // R208
    b.r("m", "gnd", 10e3); // R209
    b.c("m", "i", 0.0047e-6); // C42
    b.c("m", "band", 0.0047e-6); // C43
    b.r("i", "band", 150e3); // R207
    let (i, band) = (b.at("i"), b.at("band"));
    b.c.amplifier(GROUND, i, band); // IC26b
    b.c("band", "c56", 0.022e-6); // C56
    b.r("c56", "in", 39e3); // R202
    b.r("in", "gnd", 1e3); // R201
    // IC30's current into R237 is the same as this many volts behind it
    b.r("passed", "ota", 82e3); // R237
    b.c("ota", "sum", 0.001e-6); // C58
    b.c("band", "c55", 0.47e-6); // C55
    b.r("c55", "q", 1e3); // R204
    b.c("q", "gnd", 0.47e-6); // C57
    b.r("q", "s", 3.3e3); // R205
    b.r("s", "gnd", 47.0); // R203
    b.r("room", "b37", 470e3); // R234
    turns_down(&mut b, "s", "b37", "sum", S); // Q37
    old_into_level(&mut b, "sum", LEVEL); // IC28a, VR20
    Drawn::new(b, sound_code::WRITTEN, &[("noise", 7.5), ("passed", 0.0), ("room", 0.0)], &["out", "in"], [], sr)
}

/// The capacitors' volts.
#[derive(Clone, Copy, Debug)]
struct Charges {
    /// C62, which counts the time in which the teeth come.
    window: f64,
    /// C65, the saw.
    saw: f64,
    /// C63, across the comparator that ends a tooth.
    tooth: f64,
    /// C64, whose far end hits the last tooth when the window closes.
    last: f64,
    /// C59 and C61.
    before: f64,
    room: f64,
    /// What the pair passed on last, in amperes, for its base's current.
    passes: f64,
    /// The window is open.
    open: bool,
    /// The fourth comparator has let go.
    up: bool,
    /// Volts at the amplifier's input in the last sample.
    input: f64,
}

impl Charges {
    /// Long after the last clap: the fourth comparator holds its end of C63 down, and C64 has given its charge to Q40's base.
    const REST: Self = Self { window: 0.0, saw: 0.0, tooth: -DOWN, last: BASE, before: 0.0, room: 0.0, passes: 0.0, open: false, up: false, input: 0.0 };
}

#[derive(Clone)]
pub struct Clap {
    sound: Drawn<0>,
    at: Charges,
    dt: f64,
}
impl Clap {
    pub fn new(sr: f64) -> Self {
        Self { sound: sound(sr), at: Charges::REST, dt: 1.0 / sr }
    }
    /// Volts at the output with LEVEL open. `accent`: at the emitters that the envelopes' height comes from.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, noise: f64) -> f64 {
        let dt = self.dt;
        let c = &mut self.at;
        // Q35 and Q36: the first comparator empties C62 while the trigger lasts, R229 fills it
        let struck = trigger > 1.5;
        if struck { c.window = pulled(1e6) } else { c.window -= c.window * dt / (1e6 * 0.027e-6) }
        // the second, against R219, R217 and R214
        let was = std::mem::replace(&mut c.open, c.window < -5.0);
        if was && !c.open { c.last += 14.8 }
        if c.open && !was { c.last = -15.5 }
        c.last += (BASE - c.last) * dt / (70.7e3 * 0.001e-6);
        // the third lets C65 rise through R220 and D54 while the window is open; R224 and R238 always do
        if c.open { c.saw += (-0.45 - c.saw).max(0.0) * dt / (82e3 * 0.47e-6) }
        // the fourth, against R227 and R228. Released it goes to where R222 and R221 hold it, and C63 takes its other input along
        let against = if c.open { pulled(8.3e3) * 5.6 / 8.3 } else { 0.0 };
        const HIGH: f64 = BASE / 18e3 / (1.0 / 10e3 + 1.0 / 18e3);
        let out = |up: bool| if up { HIGH } else { DOWN };
        // its other input goes along with it, so where it is decides when it turns
        c.up = c.tooth + out(c.up) > against;
        c.tooth += (c.saw - c.tooth - out(c.up)) * dt / (1e6 * 220e-12);
        // Q40 empties C65 through R223: its base's current from R221 and from R226
        let base = if c.up { 0.55e-3 } else { ((c.last - BASE) / 68e3).max(0.0) - 0.025e-3 };
        let falls = ((c.saw + 14.95) / 330.0).min(300.0 * base).max(0.0);
        let foot = c.saw - 330.0 * falls;
        c.saw -= (falls + c.saw / 485e3) * dt / 0.47e-6;
        // Q38: R235 divides between the two as their bases say
        let whole = (accent + TRIM.max(0.4) - 0.62).max(0.0) / 15e3;
        for _ in 0..3 {
            let x = (foot * 15.0 / 485.0 + c.passes / 300.0 * 14.5e3 + TRIM) / VT;
            c.passes += 0.5 * (whole / (1.0 + x.min(60.0).exp()) - c.passes);
        }
        // D52 charges C59, R233 hands it to C61, D53 stops that below ground and R234 takes from it
        if struck { c.before += (accent - 0.6 - c.before).max(0.0) * (dt / 100e-6).min(1.0) }
        let on = (c.before - c.room) / 470e3;
        c.before -= on * dt / 0.1e-6;
        c.room += (on - (c.room - 0.55).max(0.0) / 470e3) * dt / 0.1e-6;
        let passed = -c.passes * (c.input / (2.0 * VT)).tanh() * 82e3;
        let [y, input] = self.sound.next([noise, passed, c.room]);
        self.at.input = input;
        y
    }
    pub fn settle(&mut self) {
        self.sound.settle();
        self.at = Charges::REST;
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.sound.steps.missed }
}

#[cfg(test)]
mod tests;
