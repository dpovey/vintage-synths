//! Where all voices meet, VOLUME and the amplifier of the output; and what has no stroke: the noise, and the six oscillators that cymbal and hi-hats are made of.

use super::{code, drawn::*};
use synth_dsp::{Noise, board::END, circuit::Filter, parts::Parts, solver::In};

/// A voice's list, its last resistor, and what its knob hangs on: resistors behind a capacitor that is a wire to them, at an output with few ohms.
const HANGS: [(&str, &str, &[&str]); VOICES] = [
    ("bass", "R57", &["R56", "R60"]), ("snare", "R102", &["R110", "R111"]), ("toms", "R108", &["R326", "R327"]), ("cymbal", "R109", &["R204"]), ("hats", "R149", &[]),
];
pub const VOICES: usize = 5;
/// For each voice its last resistor, and the ohms in front of its knob.
#[derive(Clone, Copy)]
pub struct Loads([[f64; 2]; VOICES]);
impl Loads {
    pub fn new() -> Self {
        Self(HANGS.map(|(name, last, front)| {
            let l = listed(name);
            let siemens: f64 = front.iter().map(|r| 1.0 / l.part(r).number()).sum();
            [l.part(last).number(), if siemens > 0.0 { 1.0 / siemens } else { 0.0 }]
        }))
    }
    /// What the mixer's net has to ground, in siemens, with the voices' knobs this far up.
    pub fn of(&self, knobs: [f64; VOICES]) -> f64 {
        self.0.iter().zip(knobs).map(|([last, front], up)| {
            let (over, under) = (KNOB * (1.0 - up) + END + front, KNOB * up + END);
            1.0 / (last + over * under / (over + under))
        }).sum()
    }
}
/// Input: amperes into the mixer's net. It has one resistor more, which stands for what the voices are to it, and VOLUME.
pub fn mixer(sr: f64) -> Drawn<3> {
    let list = listed("output");
    let mut b = list.board();
    let net = list.edge("MIX");
    let inputs = [(In::Amps(b.at(net)), 0.0)];
    for ic in ["IC14a", "IC14b"] { amplifier(&list, &mut b, ic) }
    let (pot, ohms) = list.divider(&mut b, "VR8", "A");
    assert!(ohms == KNOB);
    for w in pot { b.c.goes(w, synth_dsp::board::halves(KNOB, 1.0)) }
    let (load, loads) = (b.moving(net, "gnd"), Loads::new());
    let most = loads.of([0.0; VOICES]).max(loads.of([1.0; VOICES]));
    b.c.goes(load, [0.3 * most, 1.2 * most]);
    list.place(&mut b, &[]);
    let v = volume(0.5);
    Drawn::new(b, code::mixer::WRITTEN, &inputs, &["jack"], [(pot[0], v[0]), (pot[1], v[1]), (load, loads.of([0.5; VOICES]))], sr)
}

/// What the notes set the noise to with TM3, on page 8.
const NOISE_V: f64 = 0.13;
const SEED: u32 = 606;
/// The noise of a transistor's junction, with the roll-off of its amplifier, 1M beside 22p.
#[derive(Clone)]
pub struct Hiss {
    source: Noise,
    /// A draw is held for so many samples: finer steps are to change what the circuits do with the noise, not the noise.
    hold: [u32; 2],
    turn: f64,
    gain: f64,
    low: f64,
    before: f64,
}
impl Hiss {
    pub fn new(sr: f64) -> Self {
        let list = listed("noise");
        let tau = list.take("R116").number() * list.take("C36").number();
        for name in ["R151", "C54", "R150", "Q31", "C53", "R119", "R148", "IC10b", "R117", "TM3", "C55"] { list.take(name); }
        list.spent();
        let hold = (sr / 96e3).round().max(1.0);
        let turn = 1.0 / (0.5 + tau * sr / hold);
        // three even draws have a mean square of 1, of which the mean of two and the pole keep turn / 2. Without that mean the noise had 1 dB too much at 7 kHz
        Self { source: Noise::new(SEED), hold: [0, hold as u32], turn, gain: NOISE_V * (2.0 / turn).sqrt(), low: 0.0, before: 0.0 }
    }
    pub fn renew(&mut self) { (self.source, self.hold[0], self.low, self.before) = (Noise::new(SEED), 0, 0.0, 0.0) }
    #[inline]
    pub fn next(&mut self) -> f64 {
        if self.hold[0] == 0 {
            self.hold[0] = self.hold[1];
            let x = (self.source.next() + self.source.next() + self.source.next()) as f64;
            self.low += (0.5 * (x + self.before) - self.low) * self.turn;
            self.before = x;
        }
        self.hold[0] -= 1;
        self.low * self.gain
    }
}

/// The six oscillators in the order in which the list's sum has them: the inverter, its resistor and its capacitor.
const OSCILLATORS: [[&str; 3]; 6] = [["IC16a", "R226", "C99"], ["IC16f", "R244", "C107"], ["IC16e", "R245", "C108"], ["IC16d", "R246", "C109"], ["IC16b", "R225", "C98"], ["IC16c", "R224", "C97"]];
/// Where each is as the machine has been on for a while: anywhere, and never all at one place.
const PHASES: [f64; 6] = [0.0, 0.31, 0.67, 0.12, 0.83, 0.45];
/// Six square waves that never stop, and two bands of their sum.
#[derive(Clone)]
pub struct Metal {
    phase: [f64; 6],
    hz: [f64; 6],
    /// How much of a cycle they are high, and the volts that one of them adds to the sum.
    duty: f64,
    adds: f64,
    dt: f64,
    bands: Filter<1, 2>,
}
/// Rounds a jump of 1 that was `t` cycles ago, or is `-t` ahead, so that it folds back little.
#[inline]
fn round_edge(t: f64, dt: f64) -> f64 {
    let t = if t > 0.5 { t - 1.0 } else { t };
    if t.abs() >= dt { return 0.0 }
    let x = t / dt;
    if x >= 0.0 { -0.5 * (1.0 - x) * (1.0 - x) } else { 0.5 * (1.0 + x) * (1.0 + x) }
}
/// From serial number 148400 on, or before.
pub fn metal_list(late: bool) -> Parts { Parts::version(include_str!("../../../../circuits/drumr81/metal.txt"), if late { "late" } else { "early" }) }
impl Metal {
    pub fn new(sr: f64) -> Self {
        let [oscillators, sum, bands] = metal_list(true).cut([
            "C99 IC16a R226 C107 IC16f R244 C108 IC16e R245 C109 IC16d R246 C98 IC16b R225 C97 IC16c R224", "R229 R232 R231 R230 R228 R227 R210",
            "C96 R211 IC15a R212 C95 C94 R223 R215 R209 C92 R221 IC15b R220 C91 C90 R222 R214 R213",
        ], &[]);
        let chip = oscillators.part("IC16a");
        let [high, up, down] = ["high", "up", "down"].map(|k| chip.of_type(k));
        let (rises, falls) = (((high - down) / (high - up)).ln(), (up / down).ln());
        let hz = OSCILLATORS.map(|[ic, r, c]| { oscillators.take(ic); 1.0 / (oscillators.take(r).number() * oscillators.take(c).number() * (rises + falls)) });
        oscillators.spent();
        let to_ground = 1.0 / sum.take("R210").number();
        let each = ["R229", "R232", "R231", "R230", "R228", "R227"].map(|r| 1.0 / sum.take(r).number());
        assert!(each.iter().all(|s| *s == each[0]), "one sum does for all six only if they have the same resistor");
        sum.spent();
        let mut b = bands.board();
        let (x, out) = (b.source("summed"), ["HIGH", "LOW"].map(|e| b.at(bands.edge(e))));
        // what drives the bands is the six resistors beside the one to ground
        b.r("summed", bands.part("C96").other("c96"), 1.0 / (to_ground + 6.0 * each[0]));
        for ic in ["IC15a", "IC15b"] { bands.slow(&mut b, ic); }
        bands.place(&mut b, &[]);
        Self { phase: PHASES, hz, duty: rises / (rises + falls), adds: high * each[0] / (to_ground + 6.0 * each[0]), dt: 1.0 / sr, bands: b.c.build([x], out, sr) }
    }
    pub fn renew(&mut self) { self.phase = PHASES; self.bands.reset() }
    /// The high band and the low one, in volts.
    #[inline]
    pub fn next(&mut self) -> [f64; 2] {
        let mut x = -6.0 * self.duty;
        for (phase, hz) in self.phase.iter_mut().zip(self.hz) {
            let dt = hz * self.dt;
            *phase += dt;
            if *phase >= 1.0 { *phase -= 1.0 }
            let fall = *phase - self.duty;
            x += (*phase < self.duty) as u8 as f64 + round_edge(*phase, dt) - round_edge(if fall < 0.0 { fall + 1.0 } else { fall }, dt);
        }
        self.filtered(x * self.adds)
    }
    /// What both bands make of these volts at the sum.
    #[inline]
    pub fn filtered(&mut self, x: f64) -> [f64; 2] { self.bands.process([x as f32]).map(|y| y as f64) }
    #[cfg(test)]
    pub fn pitches(&self) -> [f64; 6] { self.hz }
}
