//! Bass drum, cow bell, cymbal and hi-hats as the service notes draw them, part by part: every diode, transistor and capacitor between the pulse and the
//! amplifier that LEVEL belongs to. A knob is a resistor that moves, so one circuit does for all its places; `Steps` works out which sums that circuit needs, and the
//! `_code` files are those sums, compiled. Change a value here and they still fit; change a wire and the test `the_code_is_that_of_the_circuits` asks for new ones.
//!
//! Left out: a transistor's Early effect, the gate that lets the pulse onto a drum's line (it takes 2 % off the bass drum and under 1 % off the others), and base currents of
//! the output followers.

use synth_dsp::{
    board::{Board, END, halves},
    circuit::GROUND,
    solver::{In, Which},
    steps::{Steps, Written},
};
use super::{AMP, Knob, Metals, OP_AMP_HZ};

mod bass_code;
mod bell_code;
mod closed_code;
mod cymbal_code;
mod open_code;

/// The first two inputs are the supplies; what a drum gets follows.
const PULSE: usize = 2;
/// What a small transistor has between its collector and its base, for nodes that hang on nothing else while it is shut.
const WITHIN: f64 = 3e-12;

fn board() -> Board {
    Board::new(&[("+15", 15.0), ("-15", -15.0)])
}
fn track(ohms: f64, share: f32) -> f64 {
    1.0 / (ohms * share.clamp(0.0, 1.0) as f64 + END)
}

/// A circuit with its supply on, and the knobs as they were last set.
#[derive(Clone)]
pub struct Drawn<const K: usize> {
    pub steps: Steps<1>,
    parts: [Which; K],
    sizes: [f64; K],
}
impl<const K: usize> Drawn<K> {
    /// `inputs` and `out` by the names of their nodes; `knobs` with the siemens they have at rest.
    fn new(mut b: Board, written: Written<1>, inputs: &[&'static str], out: &[&'static str], knobs: [(Which, f64); K], sr: f32) -> Self {
        let inputs: Vec<_> = inputs.iter().map(|n| (In::Volts(b.at(n)), 0.0)).collect();
        let out: Vec<_> = out.iter().map(|n| b.volts(n)).collect();
        Self { steps: b.rested(written, &inputs, &out, &knobs, sr as f64), parts: knobs.map(|k| k.0), sizes: knobs.map(|k| k.1) }
    }
    #[inline]
    fn turn(&mut self, sizes: [f64; K]) {
        for i in 0..K { if sizes[i] != self.sizes[i] { self.steps.size(self.parts[i], 0, sizes[i]) } }
        self.sizes = sizes;
    }
    #[inline]
    fn next<const E: usize>(&mut self, x: [f64; E]) -> f32 {
        for (i, x) in x.into_iter().enumerate() { self.steps.input(PULSE + i, 0, x) }
        self.steps.process();
        self.steps.output(0)[0] as f32
    }
    /// As it is now is how `settle` leaves it: when the oscillators, which never stop, have charged what they come through. Takes memory.
    pub fn begins_here(&mut self) {
        self.steps.begins_here();
    }
    /// Silent, with everything on for a while.
    pub fn settle(&mut self) {
        self.steps.reset();
    }
}

/// An op-amp whose feedback is a bridged T, as `super::bridged_t`; where it says so, one that stops at its supply.
fn bridged_t(b: &mut Board, [plus, minus, mid, out]: [&'static str; 4], r: f64, c1: f64, c2: f64, stops: bool) {
    let [p, m, o] = [plus, minus, out].map(|n| b.at(n));
    if stops {
        let inside = b.c.slow_amplifier(p, m, o, OP_AMP_HZ);
        b.c.limited(inside, AMP as f64, 0.02);
    } else { b.c.amplifier(p, m, o) }
    b.r(minus, out, r);
    b.c(minus, mid, c1);
    b.c(mid, out, c2);
}

/// The bass drum, page 9.
pub fn bass(sr: f32) -> Drawn<4> {
    let mut b = board();
    b.source("pulse");
    b.c("pulse", "plus", 0.015e-6); // C40
    b.r("pulse", "plus", 100e3); // R163
    b.r("plus", "gnd", 4.7e3); // R162
    b.d("gnd", "plus"); // D53
    // which empties C40 within a sample when the pulse ends: by the trapezoidal rule the drum would be struck again there, upwards
    let ends = [b.at("pulse"), b.at("plus")];
    b.c.emptied(ends[0], ends[1]);
    bridged_t(&mut b, ["plus", "minus", "mid", "out"], 1e6, 0.015e-6, 0.015e-6, true); // IC12, R167, C41, C42
    b.r("pulse", "b41", 8.2e3); // R157
    b.r("b41", "gnd", 2.7e3); // R158
    b.npn("c38", "b41", "gnd"); // Q41
    b.r("+15", "c38", 1e6); // R156
    b.c("c38", "gnd", 0.1e-6); // C38
    b.npn("c42", "c38", "gnd"); // Q42
    b.r("+15", "c42", 22e3); // R160
    b.r("c42", "b43", 100e3); // R159
    b.npn("leg", "b43", "gnd"); // Q43
    b.c("c42", "again", 0.033e-6); // C39
    b.d("again", "gnd"); // D52
    b.r("again", "mid", 1e6); // R161
    b.r("mid", "leg", 6.8e3); // R166
    b.r("leg", "gnd", 47e3); // R165
    b.c("leg", "gnd", WITHIN);
    b.c("b43", "leg", WITHIN);
    // R170 is printed as 470k. What it gives back is nearly all that the T loses, so at the end of DECAY one percent of it is a third of the drum's length: 465k rings as
    // long there as a recorded unit, 1.6 dB less every tenth of a second, where 470k takes 2.2 (F-892)
    b.r("back", "mid", 465e3);
    let (minus, back) = (b.at("m12"), b.at("back"));
    b.c.amplifier(GROUND, minus, back); // IC12
    b.r("out", "m12", 47e3); // R164
    b.r("m12", "back", 47e3); // R169
    let decay = b.moving("m12", "vr6"); // VR6
    b.c("vr6", "back", 33e-6); // C43
    b.r("out", "r171", 220.0); // R171
    let tone = b.moving("r171", "c45"); // VR5
    b.r("r171", "c45", 10e3); // R172
    b.c("c45", "gnd", 0.1e-6); // C45
    b.c("c45", "vr4", 0.47e-6); // C47
    let level = b.pot("vr4", "wiper", "gnd"); // VR4
    b.r("vr4", "gnd", 1e10);
    b.c("wiper", "r177", 0.47e-6); // C49
    b.r("r177", "b44", 82e3); // R177
    b.r("b44", "gnd", 100e3); // R176
    let (base, emitter) = (b.at("b44"), b.at("e44"));
    b.c.amplifier(base, emitter, emitter); // Q44
    b.c("e44", "jack", 1e-6); // C50
    b.r("jack", "gnd", 100e3); // R174
    let half = halves(100e3, 0.5);
    Drawn::new(b, bass_code::WRITTEN, &["pulse"], &["jack", "out"], [(decay, track(500e3, 0.5)), (tone, track(10e3, 0.5)), (level[0], half[0]), (level[1], half[1])], sr)
}
impl Drawn<4> {
    /// `tone`: `Knob::reversed`.
    #[inline]
    pub fn bass(&mut self, pulse: f32, tone: Knob, decay: Knob, level: Knob) -> f32 {
        let [above, below] = halves(100e3, level.audio as f64);
        self.turn([track(500e3, decay.at), track(10e3, tone.audio), above, below]);
        self.next([pulse as f64])
    }
}

/// What chops an envelope at `x` with a sound: a diode, and a transistor that is on by itself. `farads`: at the envelope and at the collector, and what the sound comes through.
fn chopper(b: &mut Board, [x, collector, base, emitter]: [&'static str; 4], sound: &'static str, bias: f64, farads: [f64; 3]) {
    b.d(x, collector);
    b.npn(collector, base, emitter);
    b.r(emitter, "gnd", 100.0);
    b.r("+15", base, bias);
    b.c(sound, base, farads[2]);
    b.c(x, "gnd", farads[0].max(WITHIN));
    b.c(collector, "gnd", farads[1].max(WITHIN));
    // the transistor shorts both within a sample
    for n in [x, collector] { let n = b.at(n); b.c.emptied(n, GROUND) }
}
/// Two capacitors, two resistors and an emitter follower.
fn high_pass(b: &mut Board, [x, mid, base, out]: [&'static str; 4], farads: f64, back: f64, down: f64) {
    b.c(x, mid, farads);
    b.c(mid, base, farads);
    b.r(mid, out, back);
    b.r(base, "gnd", down);
    b.follower(base, out);
    b.r(out, "-15", 22e3);
}
/// Into the amplifier with LEVEL, whose input stays at ground. What comes out is in volts for 100k, upside down.
fn into_level(b: &mut Board, x: &'static str) {
    let (x, out) = (b.at(x), b.at("sum"));
    b.c.amplifier(GROUND, x, out);
    b.c.resistor(x, out, 100e3);
}

/// The cow bell, page 13: two oscillators of 5 V chop one envelope.
pub fn bell(sr: f32) -> Drawn<2> {
    let mut b = board();
    for n in ["pulse", "osc1", "osc2"] { b.source(n); }
    b.r("pulse", "d2", 1e3); // R122
    b.d("d2", "e"); // D2
    b.c("e", "gnd", 0.47e-6); // C9
    b.r("e", "slow", 33e3); // R82
    b.c("slow", "gnd", 1e-6); // C34
    // R28, D3, Q15, R31, R30, C32, R62, R63, R26, C30; and R29, D4, Q14, R33, R32, C33, R64, R65, R27, C31
    for [x, k, base, em, q, osc, t] in [["x1", "k1", "b1", "e1", "q1", "osc1", "t1"], ["x2", "k2", "b2", "e2", "q2", "osc2", "t2"]] {
        b.r("e", x, 100e3);
        b.r(osc, q, 33e3);
        b.r(q, "gnd", 2.2e3);
        chopper(&mut b, [x, k, base, em], q, 470e3, [0.0, 0.0, 10e-6]);
        b.r(x, t, 10e3);
        b.c(t, "mid", 0.0022e-6);
    }
    bridged_t(&mut b, ["gnd", "minus", "mid", "out"], 470e3, 0.01e-6, 0.0033e-6, false); // IC2, R25, C28, C29
    b.r("mid", "gnd", 2.2e3); // R24
    b.c("out", "r116", 1e-6); // C75
    b.r("r116", "vr5", 8.2e3); // R116
    let level = b.pot("vr5", "wiper", "gnd"); // VR5
    b.r("vr5", "gnd", 1e10);
    b.c("wiper", "jack", 0.022e-6); // C76
    b.r("jack", "gnd", 22e3); // R117
    let half = halves(5e3, 0.5);
    Drawn::new(b, bell_code::WRITTEN, &["pulse", "osc1", "osc2"], &["jack"], [(level[0], half[0]), (level[1], half[1])], sr)
}
impl Drawn<2> {
    /// `on`: how high each oscillator is, 0 to 1. Between those it is in an edge, which `Metal` spreads over two samples and `shared` counts for its share.
    #[inline]
    pub fn bell(&mut self, pulse: f32, on: [f32; 2], level: Knob) -> f32 {
        self.turn(halves(5e3, level.audio as f64));
        self.steps.input(PULSE, 0, pulse as f64);
        let [a, b] = on.map(|x| x as f64);
        self.steps.shared([PULSE + 1, PULSE + 2], [([5.0, 5.0], a * b), ([5.0, 0.0], a * (1.0 - b)), ([0.0, 5.0], (1.0 - a) * b), ([0.0, 0.0], (1.0 - a) * (1.0 - b))]);
        self.steps.output(0)[0] as f32
    }
}

/// The cymbal, page 13.
pub fn cymbal(sr: f32) -> Drawn<3> {
    let mut b = board();
    for n in ["pulse", "high", "low"] { b.source(n); }
    b.r("+15", "charge", 100.0); // R86
    b.c("charge", "gnd", 47e-6); // C35
    b.r("charge", "c19", 100.0); // R85
    b.r("pulse", "b19", 10e3); // R84
    b.npn("c19", "b19", "top"); // Q19
    b.c("top", "gnd", 10.0 * WITHIN);
    // the first envelope and its band
    b.d("top", "c38"); // D6
    b.c("c38", "gnd", 1e-6); // C38
    b.r("c38", "c37", 22e3); // R87
    b.c("c37", "gnd", 2.2e-6); // C37
    b.r("c38", "x1", 39e3); // R94
    chopper(&mut b, ["x1", "k1", "b1", "e1"], "high", 2e6, [0.0015e-6, 0.0015e-6, 0.022e-6]); // D5, Q16, R95, R96 and R97, C47, C36, C42
    b.c("x1", "p", 0.0033e-6); // C49
    b.r("p", "gnd", 6.8e3); // R106
    // the second
    b.d("top", "c40"); // D7
    b.c("c40", "gnd", 1e-6); // C40
    b.r("c40", "c39", 33e3); // R88
    b.c("c39", "gnd", 0.47e-6); // C39
    b.r("c39", "x2", 33e3); // R90
    b.r("slow", "x2", 33e3); // R91
    chopper(&mut b, ["x2", "k2", "b2", "e2"], "high", 2e6, [0.0015e-6, 0.0015e-6, 0.022e-6]); // D11, Q17, R98, R99 and R100, C50, C43, C44
    // and the long one
    b.d("top", "c41"); // D8
    b.c("c41", "gnd", 1e-6); // C41
    b.r("c41", "vr2", 470e3); // R93
    let decay = b.moving("vr2", "gnd"); // VR2
    b.r("vr2", "gnd", 1e10);
    b.follower("c41", "e20"); // Q20
    b.r("e20", "slow", 33e3); // R92
    b.r("slow", "gnd", 10e3); // R89
    b.r("e20", "c45", 33e3); // R105
    b.c("c45", "gnd", 2.2e-6); // C45
    b.r("c45", "x3", 22e3); // R104
    chopper(&mut b, ["x3", "k3", "b3", "e3"], "low", 2e6, [0.0, 0.0, 0.022e-6]); // D12, Q18, R101, R102 and R103, C46
    // two high-passes with gain: IC5; C53, C54, R108 to R111; C51, C52, R107, R113 to R115
    for ([x, mid, plus, minus, out], down) in [(["p", "m1", "p1", "n1", "o1"], 22e3), (["x2", "m2", "p2", "n2", "o2"], 39e3)] {
        b.c(x, mid, 0.001e-6);
        b.c(mid, plus, 0.001e-6);
        b.r(plus, "gnd", 18e3);
        b.r(mid, out, 18e3);
        b.r(out, minus, 39e3);
        b.r(minus, "gnd", down);
        let [p, m, o] = [plus, minus, out].map(|n| b.at(n));
        b.c.amplifier(p, m, o);
    }
    high_pass(&mut b, ["x3", "m3", "b25", "o3"], 0.0015e-6, 22e3, 82e3); // C48, C59, R124, R127, Q25, R126
    b.c("o1", "c55", 0.01e-6); // C55
    b.r("c55", "bright", 22e3); // R112
    b.c("o2", "c56", 0.01e-6); // C56
    b.r("c56", "dark", 10e3); // R120
    b.c("o3", "c58", 0.01e-6); // C58
    b.r("c58", "c57", 100e3); // R123
    b.c("c57", "gnd", 0.0033e-6); // C57
    b.r("c57", "dark", 10e3); // R121
    // TONE shorts one end of VR4 or the other
    let (bright, below) = (b.moving("bright", "gnd"), b.moving("r125", "gnd"));
    b.r("r125", "dark", 2.2e3); // R125
    b.r("bright", "both", 22e3); // R119
    b.r("dark", "both", 15e3); // R129
    b.c("both", "level", 0.01e-6); // C90
    into_level(&mut b, "level");
    let half = track(20e3, 0.5);
    Drawn::new(b, cymbal_code::WRITTEN, &["pulse", "high", "low"], &["sum"], [(decay, track(2e6, 0.5)), (bright, half), (below, half)], sr)
}
impl Drawn<3> {
    #[inline]
    pub fn cymbal(&mut self, pulse: f32, m: Metals, tone: Knob, decay: Knob) -> f32 {
        self.turn([track(2e6, decay.at), track(20e3, tone.at), track(20e3, 1.0 - tone.at)]);
        self.next([pulse as f64, m.high as f64, m.low as f64])
    }
}

/// A hi-hat's envelope, charged by the pulse through one transistor. The original has one R136 and C61 for both hats; here each has its own, so two struck at once don't share
/// what C61 holds. It is a hundred times as large as what it fills.
fn charged(b: &mut Board, ohms: f64) {
    b.r("+15", "charge", 100.0); // R136
    b.c("charge", "gnd", 47e-6); // C61
    b.r("charge", "driver", 470.0); // R137, R138
    b.r("pulse", "base", ohms); // R135, R141
    b.npn("driver", "base", "e"); // Q24, Q28
    b.c("e", "gnd", 0.47e-6); // C62, C63
}
/// The open hi-hat, page 13. `choke` is the closed one's envelope.
pub fn open(sr: f32) -> Drawn<1> {
    let mut b = board();
    for n in ["pulse", "high", "choke"] { b.source(n); }
    charged(&mut b, 10e3);
    b.r("e", "gnd", 1e6); // R139
    b.r("e", "stop", 100e3); // R134
    b.npn("stop", "b22", "gnd"); // Q22
    b.npn("stop", "b23", "gnd"); // Q23
    b.c("stop", "gnd", 2.0 * WITHIN);
    b.r("choke", "b23", 330e3); // R173
    b.r("c60", "b22", 10e3); // R133
    b.r("pulse", "b21", 22e3); // R131
    b.r("b21", "gnd", 10e3); // R130
    b.npn("c60", "b21", "gnd"); // Q21
    b.c("c60", "gnd", 10e-6); // C60
    b.r("c60", "vr3", 100e3); // R132
    let decay = b.moving("vr3", "+15"); // VR3
    b.r("vr3", "+15", 1e10);
    b.r("e", "b29", 33e3); // R140
    b.follower("b29", "e29"); // Q29
    b.r("e29", "gnd", 33e3); // R143
    b.r("e29", "x", 33e3); // R144
    chopper(&mut b, ["x", "k", "b27", "e27"], "high", 2e6, [0.0015e-6, 0.0015e-6, 0.022e-6]); // D13, Q27, R145, R148 and R149, C64, C65, C67
    high_pass(&mut b, ["x", "m", "b26", "o"], 0.0015e-6, 2.7e3, 68e3); // C66, C68, R147, R146, Q26, R156
    b.c("o", "r160", 470e-12); // C80
    b.r("r160", "level", 39e3); // R160
    into_level(&mut b, "level");
    Drawn::new(b, open_code::WRITTEN, &["pulse", "high", "choke"], &["sum"], [(decay, track(2e6, 0.5))], sr)
}
impl Drawn<1> {
    #[inline]
    pub fn open(&mut self, pulse: f32, m: Metals, choke: f32, decay: Knob) -> f32 {
        self.turn([track(2e6, decay.at)]);
        self.next([pulse as f64, m.high as f64, choke as f64])
    }
}
/// The closed hi-hat, page 13. Its second output is its envelope, which stops the open one.
pub fn closed(sr: f32) -> Drawn<0> {
    let mut b = board();
    for n in ["pulse", "high"] { b.source(n); }
    charged(&mut b, 33e3);
    b.r("e", "b23", 330e3); // R173
    let base = b.at("b23");
    b.c.diode(base, GROUND, synth_dsp::board::TRANSISTOR.0, synth_dsp::board::VT); // Q23
    b.r("e", "x", 33e3); // R142
    chopper(&mut b, ["x", "k", "b30", "e30"], "high", 2e6, [0.0015e-6, 0.0015e-6, 0.022e-6]); // D14, Q30, R152, R150 and R151, C69, C70, C71
    high_pass(&mut b, ["x", "m", "b31", "o"], 0.001e-6, 2.7e3, 68e3); // C72, C73, R153, R155, Q31, R154
    b.c("o", "r162", 470e-12); // C74
    b.r("r162", "level", 33e3); // R162
    into_level(&mut b, "level");
    Drawn::new(b, closed_code::WRITTEN, &["pulse", "high"], &["sum", "e"], [], sr)
}
impl Drawn<0> {
    #[inline]
    pub fn closed(&mut self, pulse: f32, m: Metals) -> [f32; 2] {
        [self.next([pulse as f64, m.high as f64]), self.steps.output(1)[0] as f32]
    }
}

#[cfg(test)]
mod tests;
