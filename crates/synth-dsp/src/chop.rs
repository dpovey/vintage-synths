//! What chops an envelope with a sound: a transistor with no supply but the envelope, which it pulls down to almost nothing whenever the sound at its
//! base allows. So the envelope is how loud it is, and the sound its timbre.

use crate::{
    board::Board,
    circuit::{Circuit, GROUND, Node},
    parts::Parts,
    solver::{In, Module},
};

#[derive(Clone, Copy)]
pub struct Chop {
    /// Ohms from 15 V to the base, which keep it conducting at rest.
    pub bias: f64,
    /// The sound comes through these.
    pub farads: f64,
    pub source: f64,
    /// Between its emitter and ground: `EMITTER`, or 0 where there is none.
    pub emitter: f64,
}
impl Chop {
    /// The emitter resistor that most have.
    pub const EMITTER: f64 = 100.0;
    pub const SUPPLY: f64 = 15.0;
    /// The transistor's saturation current, its gain, and its gain the wrong way round.
    pub const TRANSISTOR: [f64; 3] = [1e-14, 300.0, 4.0];
    /// What a small transistor has between its collector and its base.
    pub const WITHIN: f64 = 3e-12;
    /// The diode between the envelope and the collector: amperes, and volts for each factor e.
    pub const DIODE: [f64; 2] = [4e-12, 0.02585];
    /// Volts at the base while it rests. The capacitor before it starts with them, or it would take seconds to get there.
    pub const REST: f64 = 0.55;

    /// Its parts, for an envelope at `x`. Returns where the sound comes in, and the supply, which is to be `SUPPLY`. The first capacitor it adds is the
    /// one for `charged`.
    pub fn wire(self, c: &mut Circuit, x: Node) -> [In; 2] {
        let (sound, supply, base, collector) = (c.source(), c.source(), c.node(), c.node());
        let emitter = if self.emitter > 0.0 { c.node() } else { GROUND };
        let a = if self.source > 0.0 { c.node() } else { sound };
        c.capacitor(base, a, self.farads);
        if self.source > 0.0 { c.resistor(a, sound, self.source) }
        c.resistor(supply, base, self.bias);
        if self.emitter > 0.0 { c.resistor(emitter, GROUND, self.emitter) }
        c.capacitor(collector, base, Self::WITHIN);
        c.emptied(collector, base);
        c.emptied(x, GROUND);
        let [amperes, gain, reverse] = Self::TRANSISTOR;
        c.npn(base, collector, emitter, amperes, gain, reverse);
        c.diode(x, collector, Self::DIODE[0], Self::DIODE[1]);
        [In::Volts(sound), In::Volts(supply)]
    }
    /// The diode and the transistor of a circuit that has a list: on the board between the nets that the list has, and with the numbers of this module.
    pub fn take(list: &Parts, b: &mut Board, diode: &str, transistor: &str) {
        let (d, q) = (list.take(diode), list.take(transistor));
        assert!((d.kind, q.kind) == ("diode", "npn"), "{diode} and {transistor} are no chopper");
        let ([x, k], [base, collector, emitter]) = ([0, 1].map(|i| b.at(d.ends[i])), [0, 1, 2].map(|i| b.at(q.ends[i])));
        b.stray(q.ends[1], q.ends[0], Self::WITHIN);
        b.c.emptied(collector, base);
        let [amperes, gain, reverse] = Self::TRANSISTOR;
        b.c.npn(base, collector, emitter, amperes, gain, reverse);
        b.c.diode(x, k, Self::DIODE[0], Self::DIODE[1]);
    }
    /// `m`, whose capacitor `i` is the one before the base, as it is when the machine has been on for a while.
    pub fn charged<const S: usize, const B: usize, const E: usize, const O: usize>(self, m: Module<S, B, E, 0, O>, i: usize, sample_rate: f32) -> Module<S, B, E, 0, O> {
        Self::rested(m, self.farads, i, sample_rate)
    }
    /// The same for a capacitor of so many farads.
    pub fn rested<const S: usize, const B: usize, const E: usize, const O: usize>(mut m: Module<S, B, E, 0, O>, farads: f64, i: usize, sample_rate: f32) -> Module<S, B, E, 0, O> {
        m.charge(i, 2.0 * farads * sample_rate as f64 * Self::REST);
        m
    }
}
