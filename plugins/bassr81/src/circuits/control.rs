//! From the gate to two currents: the ladder's, which is the cutoff, and the amplifier's, which is the volume. With the envelope, the accent and its memory.

use super::{control_code, Board, END, SATURATION, VT, halves};
use synth_dsp::{
    circuit::GROUND,
    solver::{In, Out, Which},
    steps::Steps,
    taper::audio_taper,
};

/// The knobs, 0..1 as they turn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Knobs {
    pub cutoff: f32,
    pub resonance: f32,
    pub env_mod: f32,
    pub decay: f32,
    pub accent: f32,
}

/// The processor's outputs, in volts, and what the ladder's foot is at.
const HIGH: f64 = 5.0;
const FOOT: f64 = 4.7;
/// An analogue switch of the 4066, on and off, in siemens.
const ON: f64 = 1e-2;
const OFF: f64 = 1e-10;
/// Keeps nodes that only diodes and knobs lead to in reach of the solver; nothing beside 1 M.
const LEAK: f64 = 1e10;
/// C62, which the envelope is on. 1 uF is printed. With that the shortest decay takes 168 ms to a tenth, where the same service notes say 200, and a recorded accent
/// falls more slowly still (F-684). A fifth more makes it 200.
const ENVELOPE_FARADS: f64 = 1.2e-6;
/// The BA662A's control pin: volts for each factor e of its current. No source says what is inside it, and it decides how a note opens: Q32 empties C42 so far that
/// Q31 has to charge it again before it passes anything on, up to where this pin stands. Two junctions give a recorded TB-303's start, one a much harder one
/// (notes/bassr81.md).
const PIN: f64 = 2.0 * VT;
/// Trimmer TM3, of 470 k, where the filter rings at 500 Hz with CUT OFF FREQ in the middle, as the service notes ask.
/// 94 k does it in ngspice; 2 k less stand for the Early effect of Q11, which this leaves out.
pub const TRIM: f64 = 92e3;

#[derive(Clone)]
struct Moving {
    decay: Which,
    short: Which,
    env_mod: [Which; 2],
    accented: Which,
    accent: [Which; 2],
    resonance: [Which; 2],
    cutoff: [Which; 2],
}
impl Moving {
    fn sizes(&self, k: &Knobs, accented: bool) -> [(Which, f64); 11] {
        let (cutoff, resonance, env_mod, accent) = (halves(50e3, audio_taper(k.cutoff) as f64), halves(50e3, k.resonance as f64), halves(50e3, audio_taper(k.env_mod) as f64), halves(50e3, k.accent as f64));
        let switch = if accented { ON } else { OFF };
        [
            (self.decay, 1.0 / (1e6 * audio_taper(k.decay) as f64 + END)), (self.short, switch), (self.accented, switch),
            (self.env_mod[0], env_mod[0]), (self.env_mod[1], env_mod[1]), (self.accent[0], accent[0]), (self.accent[1], accent[1]),
            (self.resonance[0], resonance[0]), (self.resonance[1], resonance[1]), (self.cutoff[0], cutoff[0]), (self.cutoff[1], cutoff[1]),
        ]
    }
}

#[derive(Clone)]
pub struct Control {
    pub steps: Steps<1>,
    moving: Moving,
    knobs: Option<(Knobs, bool)>,
    /// C54, and what is on it while the gate is shut.
    edge: usize,
    edge_volts: f64,
}

/// What goes in after the supplies.
const GATE: usize = 2;

impl Control {
    /// It allocates.
    pub fn new(sample_rate: f64) -> Self {
        Self::trimmed(TRIM, ENVELOPE_FARADS, sample_rate)
    }
    pub fn trimmed(trim: f64, envelope: f64, sample_rate: f64) -> Self {
        let mut b = Board::new();
        let (key, tail) = (b.source("key"), b.source("tail"));
        // the gate, and a short trigger from its edge
        b.r("key", "b37", 22e3); // R146
        b.r("b37", "gnd", 10e3); // R144
        b.npn("c37", "b37", "gnd");
        b.r("b36", "c37", 10e3); // R143
        b.r("+12", "b36", 10e3); // R142
        b.c("+12", "b36", 10e-6); // C72
        b.r("+12", "e36", 22.0); // R147
        b.pnp("gate", "b36", "e36");
        b.r("gate", "gnd", 10e3); // R145
        let edge = b.c("c37", "c54", 0.047e-6); // C54
        b.r("c54", "b38", 10e3); // R148
        b.r("+12", "b38", 10e3); // R149
        b.pnp("trig", "b38", "e38");
        b.r("+12", "e38", 22.0); // R150
        b.c("e38", "gnd", 47e-6); // C55
        b.r("trig", "gnd", 22e3); // R151
        // the filter's envelope
        b.d("trig", "d37");
        b.r("d37", "env0", 100.0); // R152
        b.c("env0", "gnd", envelope); // C62
        b.r("env0", "r138", 68e3); // R138
        let decay = b.moving("r138", "vr6");
        let short = b.moving("r138", "vr6"); // IC12, pins 3 and 4
        b.r("vr6", "gnd", LEAK);
        b.d("vr6", "d28");
        b.r("d28", "gnd", LEAK);
        b.d("d28", "d27");
        b.d("d27", "gnd"); // D26
        b.r("+5.3", "d27", 22e3); // R117
        b.follower("env0", "e41");
        b.r("e41", "gnd", LEAK);
        b.follower("e41", "env");
        let (gate, drain) = (b.at("gnd"), b.at("env"));
        b.c.n_channel(gate, drain, gate, 2e-3, 1.6); // Q39
        b.r("env", "gnd", LEAK);
        // what sets the cutoff
        let env_mod = b.pot("env", "vr5", "r61"); // VR5
        b.r("r61", "ref", 10e3); // R61
        b.r("vr5", "base", 220e3); // R63
        let accented = b.moving("env", "vr7"); // IC12, pins 1 and 2
        b.r("vr7", "gnd", LEAK);
        let accent = b.pot("vr7", "push", "gnd"); // VR7
        b.r("push", "gnd", LEAK);
        b.d("push", "d24");
        b.r("d24", "sweep", 47e3); // R46
        let resonance = b.pot("held", "vr4", "sweep"); // the second half of VR4
        b.c("held", "gnd", 1e-6); // C13
        b.r("base", "vr4", 100e3); // R72
        b.r("base", "ref", 2.2e3); // R71
        let cutoff = b.pot("+12", "vr3", "r47"); // VR3
        b.r("r47", "ref", 10e3); // R47
        b.r("vr3", "e10", trim + 100e3); // TM3 and R73
        b.pnp("ref", "base", "e10");
        b.npn("tail", "e10", "ref"); // Q11
        b.pnp("gnd", "b9", "ref");
        b.r("+5.3", "b9", 10e3); // R65
        b.r("b9", "gnd", 10e3); // R64
        for hangs in ["ref", "e10", "d24"] { b.r(hangs, "gnd", LEAK) }
        // the volume's envelope
        b.d("trig", "d36");
        b.r("d36", "b32", 22e3); // R134
        b.c("b32", "gnd", 0.1e-6); // C41
        b.npn("c32", "b32", "e32");
        b.r("e32", "gnd", 100.0); // R130
        b.r("c32", "body", 100.0); // R132
        b.r("+12", "body", 1.5e6); // R123
        b.c("body", "gnd", 1e-6); // C42
        b.d("gate", "d35");
        b.r("d35", "r133", 2.2e3); // R133
        b.r("r133", "e31", 220e3); // R131
        b.r("e31", "gnd", LEAK);
        b.pnp("gain", "body", "e31");
        b.r("push", "c36", 47e3); // R119
        b.c("c36", "gnd", 0.033e-6); // C36
        b.r("c36", "r120", 22e3); // R120
        b.d("r120", "gain");
        let gain = b.at("gain");
        b.c.diode(gain, GROUND, SATURATION, PIN); // the control pin of IC15
        b.r("gain", "gnd", LEAK);
        // transistors short most of its capacitors, and the shortest time here is many samples
        b.c.all_emptied();

        let moving = Moving { decay, short, env_mod, accented, accent, resonance, cutoff };
        let outputs = [Out::Amps(tail), b.volts("gain"), b.volts("env"), b.volts("held"), b.volts("gate"), Out::Volts(b.at("c37"), b.at("c54")), b.volts("push")];
        let still = Knobs { cutoff: 0.5, resonance: 0.5, env_mod: 0.5, decay: 0.5, accent: 0.5 };
        let mut steps = b.rested(control_code::WRITTEN, &[(In::Volts(key), 0.0), (In::Volts(tail), FOOT)], &outputs, &moving.sizes(&still, false), sample_rate);
        steps.process();
        let edge_volts = steps.output(5)[0];
        Self { steps, moving, knobs: None, edge, edge_volts }
    }
    /// A note starts. The original's sequencer leaves its gate shut for long enough that C54 is ready for the next edge; a key may come sooner after the last.
    pub fn strike(&mut self) {
        self.steps.charge(self.edge, 0, self.edge_volts);
    }
    /// Amperes that Q11 draws from the ladder, and that go into the BA662A's control pin.
    #[inline]
    pub fn next(&mut self, gate: bool, accented: bool, k: &Knobs) -> [f64; 2] {
        if self.knobs != Some((*k, accented)) {
            for (which, x) in self.moving.sizes(k, accented) { self.steps.size(which, 0, x) }
            self.knobs = Some((*k, accented));
        }
        self.steps.input(GATE, 0, if gate { HIGH } else { 0.0 });
        self.steps.process();
        [self.steps.output(0)[0], SATURATION * ((self.steps.output(1)[0] / PIN).exp() - 1.0).max(0.0)]
    }
}
