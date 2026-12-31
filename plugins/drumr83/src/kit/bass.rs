//! The bass drum: a triangle oscillator that a trigger starts afresh and an envelope bends down, rounded by two diodes, and beside it a click of the trigger and some noise.
//!
//! Three pieces that only look at each other's voltages: `control` makes the envelopes, `Triangle` the oscillator, and `sound` all that is heard. What the
//! envelopes' transistors take is in both: `control` has their bases at a junction to ground, where the amplifier's input holds their emitters.

use super::drawn::{Drawn, S, SWING, Triangle, WITHIN, into_level, round, takes, track, turns_down};
use synth_dsp::{board::{Board, TRANSISTOR}, circuit::GROUND};

mod control_code;
mod sound_code;

const E3: usize = 0;
const HOLD: usize = 1;
const PULSE: usize = 2;
const E1: usize = 3;
const E2: usize = 4;

/// Pitch envelope, reset pulse, trigger pulse, and the envelopes of the body and of the click.
fn control(sr: f64) -> Drawn<2> {
    let mut b = Board::new(&[("+15", 15.0), ("+14", SWING)]);
    for n in ["trig", "acc"] { b.source(n); }
    b.r("trig", "b1", 22e3); // R1
    b.r("b1", "gnd", 10e3); // R2
    b.npn("t", "b1", "gnd"); // Q1
    b.d("k", "t"); // D4
    b.r("b2", "k", 100e3); // R3
    b.r("+15", "b2", 47e3); // R4
    b.r("k", "c6", 4.7e3); // R11
    b.c("c6", "gnd", 2200e-12); // C6
    b.pnp("pulse", "b2", "+15"); // Q2
    b.r("pulse", "gnd", 2.2e3); // R19
    b.c("t", "c1", 0.068e-6); // C1
    b.r("c1", "b7", 100e3); // R12
    b.r("+15", "b7", 47e3); // R13
    b.pnp("s", "b7", "+15"); // Q7
    b.c("s", "gnd", WITHIN);
    b.r("s", "b11", 330e3); // R47
    b.c("b11", "gnd", WITHIN);
    takes(&mut b, "b11", TRANSISTOR.2); // Q11
    // it also holds the Schmitt trigger high
    b.r("s", "d12", 22e3); // R48
    b.d("d12", "p13"); // D12
    b.r("+14", "p13", 100e3); // R49
    b.r("p13", "gnd", 47e3); // R50
    // pitch
    b.d("pulse", "d7"); // D7
    b.r("d7", "e3", 2.2e3); // R21
    b.c("e3", "gnd", 0.33e-6); // C9
    b.r("e3", "tune", 22e3); // R57
    let tune = b.moving("tune", "gnd"); // VR2
    b.r("e3", "gnd", 330e3); // R26, to an amplifier's input
    // body
    b.r("d6", "c7", 6.8e3); // R20
    b.d("pulse", "d6"); // D6
    b.c("c7", "gnd", 0.033e-6); // C7
    b.r("c7", "b3", 470e3); // R18
    b.r("b3", "gnd", 470e3); // R17
    b.npn("c3", "b3", "gnd"); // Q3
    b.r("c3", "b4", 47e3); // R32
    b.r("acc", "b4", 1e6); // R33
    b.pnp("c4", "b4", "acc"); // Q4
    b.r("c4", "z", 1.8e3); // R35
    b.d("z", "w"); // D8
    b.r("+15", "w", 47e3); // R36
    b.r("w", "gnd", 10e3); // R22
    b.d("z", "e1"); // D9
    b.c("e1", "gnd", 0.33e-6); // C8
    let decay = b.moving("e1", "r58"); // VR5
    b.r("r58", "gnd", 47e3); // R58
    b.r("e1", "b12", 470e3); // R54
    // click
    b.d("k5", "t"); // D5
    b.r("b5", "k5", 100e3); // R34
    b.r("acc", "b5", 1e6); // R39
    b.pnp("c5", "b5", "acc"); // Q5
    b.r("c5", "e2", 22e3); // R41
    b.c("e2", "gnd", 0.033e-6); // C12
    b.r("e2", "b6", 470e3); // R42
    b.r("b6", "gnd", 150e3); // R495
    for n in ["b12", "b6"] { takes(&mut b, n, S) }
    for n in ["t", "c4", "c3", "c5", "b12"] { b.c(n, "gnd", WITHIN); }
    Drawn::new(b, control_code::WRITTEN, 2, &[("trig", 0.0), ("acc", 5.0)], &["e3", "s", "pulse", "e1", "e2"], [(tune, track(100e3, 0.15)), (decay, track(1e6, 0.15))], sr)
}

/// From the triangle, the envelopes, the trigger's pulse and the noise to the drum.
fn sound(sr: f64) -> Drawn<1> {
    let mut b = Board::new(&[("+15", 15.0), ("-15", -15.0)]);
    for n in ["tri", "e1", "e2", "pulse", "noise"] { b.source(n); }
    b.r("tri", "x", 10e3); // R52
    round(&mut b, "x"); // D10, D11
    b.r("x", "y", 2.2e3); // R53
    b.r("y", "gnd", 47.0); // R43
    b.r("e1", "b12", 470e3); // R54
    turns_down(&mut b, "y", "b12", "sum", S); // Q12
    // the click: the pulse through a follower and a band-pass
    b.r("pulse", "b8", 100e3); // R5
    b.r("+15", "b8", 22e3); // R6
    b.follower("b8", "p8"); // Q8
    let p8 = b.at("p8");
    b.c("p8", "gnd", 0.0068e-6); // C5
    b.c.emptied(p8, GROUND);
    b.r("p8", "gnd", 22e3); // R14
    b.c("p8", "c2", 0.0033e-6); // C2
    b.r("c2", "n", 100e3); // R7
    b.r("n", "gnd", 100e3); // R15
    b.r("n", "b9", 39e3); // R16
    b.c("b9", "gnd", 100e-12); // C4
    b.c("n", "e9", 0.0047e-6); // C3
    b.follower("b9", "e9"); // Q9
    b.r("e9", "-15", 10e3); // R8
    b.c("e9", "c11", 0.47e-6); // C11
    b.r("c11", "mix", 22e3); // R44
    // the noise through a low-pass
    b.r("noise", "n1", 12e3); // R10
    b.r("n1", "gnd", 4.7e3); // R9
    b.c("n1", "c15", 0.47e-6); // C15
    b.r("c15", "n2", 4.7e3); // R46
    b.c("n2", "gnd", 0.1e-6); // C13
    b.r("n2", "mix", 4.7e3); // R45
    b.r("mix", "gnd", 330.0); // R56
    let attack = b.moving("mix", "k"); // VR3
    b.r("k", "gnd", 47.0); // R55
    b.r("e2", "b6", 470e3); // R42
    b.r("b6", "gnd", 150e3); // R495
    turns_down(&mut b, "k", "b6", "sum", S); // Q6
    into_level(&mut b, "sum", LEVEL); // IC11a, VR4
    Drawn::new(b, sound_code::WRITTEN, 2, &[("tri", 0.0), ("e1", 0.0), ("e2", 0.0), ("pulse", 0.0), ("noise", 7.5)], &["out"], [(attack, track(500.0, 0.5))], sr)
}
/// LEVEL's track.
const LEVEL: f64 = 100e3;

#[derive(Clone)]
pub struct Bass {
    control: Drawn<2>,
    wave: Triangle,
    sound: Drawn<1>,
    each: f64,
    /// How much of the way the integrator's capacitor goes in a sample while it is held.
    held: f64,
}
/// The knobs as shares of their tracks, tapers done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub attack: f32, pub decay: f32 }

impl Bass {
    pub fn new(sr: f64) -> Self {
        Self { control: control(sr), wave: Triangle::default(), sound: sound(sr), each: 1.0 / sr, held: 1.0 - (-1.0 / (2.2e3 * 0.033e-6 * sr)).exp() }
    }
    /// Volts at the output with LEVEL open. `trigger` in volts, and `accent` at the emitters of the transistors that charge the envelopes.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, noise: f64, k: Knobs) -> f64 {
        self.control.turn([track(100e3, k.tune), track(1e6, k.decay)]);
        let c: [f64; 5] = self.control.next([trigger, accent]);
        // IC12a adds up R26 and R27 on R28; IC12b turns that over as the Schmitt trigger says, for IC13a with R59 and C14
        let bend = 150e3 / 330e3 * c[E3] + 150e3 / 1.5e6 * 15.0;
        let slope = bend / (47e3 * 0.033e-6) * self.each;
        const TURNS: f64 = SWING * 47.0 / 147.0; // R49, R50
        // R51 and Q11
        let tri = if c[HOLD] > 1.0 {
            self.wave.down = false;
            self.wave.held(bend * 2.2 / 47.0, self.held)
        } else { self.wave.next(slope, slope, -TURNS, TURNS) };
        let [y] = self.sound.next([tri, c[E1], c[E2], c[PULSE], noise]);
        y
    }
    pub fn settle(&mut self) {
        self.control.settle();
        self.sound.settle();
        self.wave = Triangle::default();
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.control.steps.missed + self.sound.steps.missed }
}

#[cfg(test)]
mod tests;
