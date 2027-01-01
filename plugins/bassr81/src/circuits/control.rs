//! From the gate to two currents: the ladder's, which is the cutoff, and the amplifier's, which is the volume. With the envelope, the accent and its memory.

use super::{amplifier_s, control_code, END, SATURATION, VT, halves};
use synth_dsp::{
    board::Board,
    circuit::GROUND,
    parts::Parts,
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
/// An analogue switch of the 4066 that is off, in siemens.
const OFF: f64 = 1e-10;
/// Keeps nodes that only diodes and knobs lead to in reach of the solver; nothing beside 1 M.
const LEAK: f64 = 1e10;
/// The BA662A's control pin: volts for each factor e of its current. No source says what is inside it, and it decides how a note opens: Q32 empties C42 so far that
/// Q31 has to charge it again before it passes anything on, up to where this pin stands. Two junctions give a recorded TB-303's start, one a much harder one
/// (notes/bassr81.md).
const PIN: f64 = 2.0 * VT;
/// What trimmer TM3 has less here than on the list, in ohms, for the filter to ring at 500 Hz with CUT OFF FREQ in the middle, as the service notes ask: it
/// stands for the Early effect of Q11, which this leaves out. The list's 94 k does it in ngspice.
const EARLY: f64 = 2e3;

#[derive(Clone)]
struct Moving {
    decay: Which,
    short: Which,
    env_mod: [Which; 2],
    accented: Which,
    accent: [Which; 2],
    resonance: [Which; 2],
    cutoff: [Which; 2],
    /// A switch that is on, and the knobs' tracks.
    ohms: Ohms,
}
#[derive(Clone)]
struct Ohms {
    switch: f64,
    decay: f64,
    env_mod: f64,
    accent: f64,
    resonance: f64,
    cutoff: f64,
}
impl Moving {
    fn sizes(&self, k: &Knobs, accented: bool) -> [(Which, f64); 11] {
        let of = &self.ohms;
        let (cutoff, resonance) = (halves(of.cutoff, audio_taper(k.cutoff) as f64), halves(of.resonance, k.resonance as f64));
        let (env_mod, accent) = (halves(of.env_mod, audio_taper(k.env_mod) as f64), halves(of.accent, k.accent as f64));
        let switch = if accented { 1.0 / of.switch } else { OFF };
        [
            (self.decay, 1.0 / (of.decay * audio_taper(k.decay) as f64 + END)), (self.short, switch), (self.accented, switch),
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
        let [volume, _] = amplifier_s();
        let list = Parts::read(include_str!("../../../../circuits/bassr81/control.txt")).with(volume);
        let mut b = list.board();
        let (key, tail) = (b.source(list.edge("KEY")), b.source(list.edge("TAIL")));
        let coupling = list.take("C54");
        let edge = b.c(coupling.ends[0], coupling.ends[1], coupling.number());
        for name in ["Q41", "Q40"] { list.real_follower(&mut b, name); }
        // the knobs, and the two switches that an accent works
        let (decay, all_decay) = list.track(&mut b, "VR6", "A");
        let [(env_mod, all_env_mod), (accent, all_accent), (resonance, all_resonance), (cutoff, all_cutoff)] =
            [("VR5", "A"), ("VR7", "B"), ("VR4b", "B"), ("VR3", "A")].map(|(name, taper)| list.divider(&mut b, name, taper));
        let switch = |b: &mut Board, name: &str| {
            let it = list.take(name);
            let [from, to] = [0, 1].map(|i| b.at(it.ends[i]));
            (b.c.swept(from, to, it.number()), it.number())
        };
        let ((short, on), (accented, also)) = (switch(&mut b, "IC12c"), switch(&mut b, "IC12d"));
        assert!(on == also, "two switches of one chip");
        // the trimmer and the resistor after it
        let (trimmer, after) = (list.take("TM3"), list.take("R73"));
        b.r(trimmer.ends[0], after.ends[1], trimmer.number() * trimmer.at.expect("where TM3 stands") - EARLY + after.number());
        let gain = b.at(list.part("Q31").ends[1]);
        b.c.diode(gain, GROUND, SATURATION, PIN); // the control pin of IC15
        for hangs in ["vr6", "d28", "e41", "env", "vr7", "push", "ref", "e10", "d24", "e31", "gain"] { b.leak(hangs, "gnd", LEAK) }
        let ohms = Ohms { switch: on, decay: all_decay, env_mod: all_env_mod, accent: all_accent, resonance: all_resonance, cutoff: all_cutoff };
        let moving = Moving { decay, short, env_mod, accented, accent, resonance, cutoff, ohms };
        let [env, held, gate, push] = [list.edge("ENV"), list.part("C13").ends[0], list.edge("GATE"), list.edge("PUSH")].map(|n| b.volts(n));
        let across = Out::Volts(b.at(coupling.ends[0]), b.at(coupling.ends[1]));
        let outputs = [Out::Amps(tail), Out::Volts(gain, GROUND), env, held, gate, across, push];
        list.place(&mut b, &[]);
        // transistors short most of its capacitors, and the shortest time here is many samples
        b.c.all_emptied();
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
