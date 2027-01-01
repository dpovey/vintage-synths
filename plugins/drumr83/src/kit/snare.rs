//! The snare drum: two triangle oscillators that a trigger starts afresh and an envelope bends down, and noise in two bands.
//!
//! `control` makes the envelopes, `Triangle` the oscillators, `body` rounds them and `snares` has the noise. All that is heard ends at the input of one amplifier, which stays at
//! ground, so the two add up as numbers, and SNAPPY and LEVEL are numbers too. What the transistors' bases take is in `control` as well: a junction to ground for each.

use super::drawn::{Control, Drawn, S, SWING, Triangle, WITHIN, old_into_level, round, old_takes, track, turns_down};
use synth_dsp::{board::Board, circuit::GROUND};

mod body_code;
mod control_code;
mod snares_code;

/// LEVEL's track.
const LEVEL: f64 = 50e3;
/// SNAPPY's.
const SNAPPY: f64 = 10e3;
/// What the inverters add to the resistor that they charge the integrators through: an estimate for three of a 4069's side by side.
const INVERTER: f64 = 500.0;
/// The reverse gain of the two that open the noise, Q47 and Q48: fitted, since the recorded noise holds and then falls as with 20 to 100. They are 2SD1469 like those marked (S), which fit with `S`; why isn't known (F-1122).
const NAMED: f64 = 60.0;

/// What VR6 is as a source, between R287 and R284: ohms above its wiper and below.
fn wiper(tune: f32) -> [f64; 2] { [100e3 + 10e3 * (1.0 - tune as f64), 10e3 + 10e3 * tune as f64] }
fn beside([a, b]: [f64; 2]) -> f64 { a * b / (a + b) }

fn control(sr: f64) -> Drawn<2> {
    let mut b = Board::new(&[("+15", 15.0)]);
    for n in ["trig", "acc", "wiper", "neg"] { b.source(n); }
    b.r("trig", "b39", 22e3); // R239
    b.r("b39", "gnd", 10e3); // R242
    b.npn("t", "b39", "gnd"); // Q39
    b.r("t", "b40", 22e3); // R246
    b.r("+15", "b40", 10e3); // R244
    b.r("+15", "e40", 100.0); // R245
    b.pnp("pulse", "b40", "e40"); // Q40
    // the three transistors that empty the envelopes' bases hold it to ground: R265 and R266, R281 and R282, R292 and R296
    b.r("pulse", "gnd", 122e3 / 3.0);
    // pitch
    b.d("pulse", "d56"); // D56
    b.r("d56", "env1", 47e3); // R247
    b.c("env1", "gnd", 0.01e-6); // C66
    b.r("env1", "cv", 470e3); // R248
    let tune = b.moving("wiper", "cv"); // R249, and what VR6 adds
    // TONE's envelope, for the noise's low band
    b.r("b42", "k42", 1e6); // R256
    b.c("acc", "k42", 0.0068e-6); // C68
    b.d("k42", "t"); // D61
    b.pnp("c42", "b42", "acc"); // Q42
    b.d("c42", "env4"); // D60
    b.c("env4", "gnd", 0.47e-6); // C67
    b.d("gnd", "env4"); // D59
    let tone = b.moving("env4", "r254"); // VR7
    b.r("r254", "neg", 100e3); // R254
    b.r("env4", "b48", 220e3); // R297
    // the other three
    b.r("b41", "k41", 100e3); // R257
    b.d("k41", "t"); // D58
    b.pnp("g", "b41", "acc"); // Q41
    b.d("g", "env5"); // D64
    b.c("env5", "gnd", 470e-12); // C73
    b.r("env5", "b47", 220e3); // R280
    for (env, farads, r, f, small, to, base) in [("env3", 0.1e-6, 220e3, "f3", 0.0047e-6, 22e3, "b50"), ("env2", 0.047e-6, 220e3, "f2", 0.01e-6, 220e3, "b51")] {
        b.d("g", env); // D68, D67
        b.c(env, "gnd", farads); // C83, C82
        b.r(env, f, r); // R291, R295
        b.c(f, "gnd", small); // C70, C79
        b.r(f, base, to); // R290, R293
    }
    // Q43, Q46 and Q49 hold them down while the pulse lasts
    for (base, collector) in [("b43", "b47"), ("b46", "f3"), ("b49", "f2")] {
        b.r("pulse", base, 100e3);
        b.r(base, "gnd", 22e3);
        b.npn(collector, base, "gnd");
        let collector = b.at(collector);
        b.c.emptied(collector, GROUND);
    }
    for (n, reverse) in [("b48", NAMED), ("b47", NAMED), ("b50", S), ("b51", S)] { old_takes(&mut b, n, reverse) }
    for n in ["t", "k42", "k41", "c42", "g", "b47", "b48", "b50", "b51"] { b.c(n, "gnd", WITHIN); }
    Drawn::new(b, control_code::WRITTEN, &[("trig", 0.0), ("acc", 5.0), ("wiper", 1.8), ("neg", -0.5)], &["pulse", "cv", "env4", "env5", "f3", "f2"], [(tone, track(500e3, 0.5)), (tune, 1.0 / (100e3 + beside(wiper(0.5))))], sr)
}

fn body(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", 15.0)]);
    // R283, D65, D66, R288, R289, R290, Q50; and R305, D69, D70, R304, R303, R293, Q51
    for ([tri, x, y, env, base], down, on) in [(["tri1", "x1", "y1", "f3", "b50"], 1.5e3, 22e3), (["tri2", "x2", "y2", "f2", "b51"], 2.2e3, 220e3)] {
        b.source(tri);
        b.source(env);
        b.r(tri, x, 10e3);
        round(&mut b, x);
        b.r(x, y, down);
        b.r(y, "gnd", 47.0);
        b.r(env, base, on);
        turns_down(&mut b, y, base, "sum", S);
    }
    old_into_level(&mut b, "sum", LEVEL); // IC40b, VR8
    Drawn::new(b, body_code::WRITTEN, &[("tri1", 0.0), ("f3", 0.0), ("tri2", 0.0), ("f2", 0.0)], &["out"], [], sr)
}

/// Out of a second amplifier of its own, for the resistor that leads into the first.
fn snares(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", 15.0)]);
    for n in ["noise", "env4", "env5"] { b.source(n); }
    b.r("noise", "a", 10e3); // R286
    b.r("a", "gnd", 3.3e3); // R285
    b.c("a", "b", 0.015e-6); // C85
    b.r("b", "gnd", 220e3); // R302
    b.r("b", "c", 22e3); // R301
    b.r("c", "d", 22e3); // R300
    b.c("d", "gnd", 220e-12); // C84
    let (d, low) = (b.at("d"), b.at("low"));
    b.c.amplifier(d, low, low); // IC40a
    b.c("c", "low", 0.0033e-6); // C81
    b.c("low", "c80", 0.022e-6); // C80
    b.r("c80", "y48", 4.7e3); // R299
    b.r("y48", "gnd", 47.0); // R298
    b.r("env4", "b48", 220e3); // R297
    turns_down(&mut b, "y48", "b48", "n", NAMED); // Q48
    b.c("low", "h", 0.0022e-6); // C76
    b.c("h", "i", 0.0022e-6); // C75
    b.r("i", "gnd", 47e3); // R277
    let (i, high) = (b.at("i"), b.at("high"));
    b.c.amplifier(i, high, high); // IC39a
    b.r("h", "high", 6.8e3); // R276
    b.r("high", "y47", 2.2e3); // R278
    b.r("y47", "gnd", 47.0); // R279
    b.r("env5", "b47", 220e3); // R280
    turns_down(&mut b, "y47", "b47", "n", NAMED); // Q47
    let (n, o) = (b.at("n"), b.at("o39"));
    b.c.amplifier(GROUND, n, o); // IC39b
    b.r("n", "o39", SNAPPY); // VR9
    b.c("n", "o39", 10e-12); // C77
    b.c("o39", "c78", 0.47e-6); // C78
    b.r("c78", "sum", 47e3); // R294
    old_into_level(&mut b, "sum", LEVEL); // IC40b, VR8
    Drawn::new(b, snares_code::WRITTEN, &[("noise", 7.5), ("env4", 0.0), ("env5", 0.0)], &["out"], [], sr)
}

/// The knobs as shares of their tracks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub tone: f32, pub snappy: f32 }

#[derive(Clone)]
pub struct Snare {
    control: Control<2, 6>,
    waves: [Triangle; 2],
    body: Drawn<0>,
    snares: Drawn<0>,
    /// What an oscillator's integrator goes in a sample for each volt, and the share of the way it goes while it is held.
    each: [f64; 2],
    held: [f64; 2],
}
/// C69 and C71.
const FARADS: [f64; 2] = [0.01e-6, 0.0068e-6];

/// The lower threshold of a Schmitt trigger that is down, when so many are: through R274 or R275 and its diode it pulls at the line that the pulse was on, which 40.7k hold to ground.
fn threshold(down: f64) -> f64 {
    const LINE: f64 = 1.0 / (10e3 + 122e3 / 3.0);
    let line = if down > 1.0 { 1.0 / (10e3 + 2.0 * 122e3 / 3.0) } else { LINE };
    // R260 from the output, R262 to ground
    -(SWING / 100e3 + 0.45 * line) / (2.0 / 100e3 + line)
}

impl Snare {
    pub fn new(sr: f64) -> Self {
        Self {
            control: Control::new(control, sr), waves: Default::default(), body: body(sr), snares: snares(sr),
            each: FARADS.map(|c| 1.0 / ((47e3 + INVERTER) * c * sr)), held: FARADS.map(|c| 1.0 - (-1.0 / (10e3 * c * sr)).exp()),
        }
    }
    /// Volts at the output with LEVEL open. `accent`: at the emitters of the transistors that charge the envelopes.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, noise: f64, k: Knobs) -> f64 {
        let [above, below] = wiper(k.tune);
        let [pulse, cv, env4, env5, f3, f2] = self.control.next([trigger, accent, 15.0 * below / (above + below), -0.1 * accent], [track(500e3, k.tone), 1.0 / (100e3 + beside([above, below]))]);
        let struck = pulse > 1.0;
        let down = self.waves.map(|w| w.down as u8 as f64);
        let low = threshold(down[0] + down[1]);
        let tri: [f64; 2] = std::array::from_fn(|i| {
            let step = cv * self.each[i];
            if struck {
                self.waves[i].down = false;
                self.waves[i].held(cv * 10.0 / 47.5, self.held[i])
            } else { self.waves[i].next(step, step, low, SWING / 2.0) }
        });
        let [body] = self.body.next([tri[0], f3, tri[1], f2]);
        // Q43 is on while the pulse is above what R265 and R266 make of a diode's volts
        let [snares] = self.snares.next([noise, env4, if pulse > 3.4 { 0.0 } else { env5 }]);
        // the second amplifier turned it over
        body + k.snappy as f64 * snares
    }
    pub fn settle(&mut self) {
        self.control.settle();
        self.body.settle();
        self.snares.settle();
        self.waves = Default::default();
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.control.missed() + self.body.steps.missed + self.snares.steps.missed }
}

#[cfg(test)]
mod tests;
