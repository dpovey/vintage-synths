//! The three toms: each has three triangle oscillators that a trigger starts afresh and an envelope bends down, and they share a burst of noise. One drawing with other capacitors for each.
//!
//! Divided as the snare drum is: `control` makes the envelopes, `Triangle` the oscillators, `body` rounds them, and `Hiss` is the noise that all three get.

use super::drawn::{Control, Drawn, SWING, Triangle, WITHIN, beside, held, into_level, takes, track, within};
use synth_dsp::{board::VT, circuit::GROUND, parts::Parts};

mod body_code;
mod control_code;
mod hiss_code;

/// What two of a 4069's inverters side by side add to the resistor that they charge the integrators through: an estimate.
const INVERTER: f64 = 750.0;

/// Low, middle and high from 0.
pub fn list(which: usize) -> Parts {
    Parts::version(include_str!("../../../../circuits/drumr83/tom.txt"), ["low", "mid", "high"][which])
}
fn noise() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr83/tom-noise.txt"))
}
// What each circuit leaves to the others. R101, R107 to R110 with the transistors that they lead to are in both.
const ACCENT: (&str, &str) = ("IC18b R120 R119 R118", "the accent comes at the height that they make of it: `kit::lifted`");
const CHARGE: (&str, &str) = ("R97", "`Tom::charge`");
const WAVES: (&str, &str) = (
    "R113 VR10 R112 R66 R64 R67 R69 R73 C18 R71 R79 R81 R78 C19 R77 R85 R86 R75 C20 R84",
    "the oscillators go by their law: `Tom::next`",
);
const IDEAL: (&str, &str) = (
    "IC14a R68 IC14b R65 D16 D13 R62 R63 IC15a R70 IC16a IC16f IC15b Q13 D33 R89 R82 IC17a R80 IC16d IC16e IC17b Q14 D32 R88 R87 IC19a R83 IC16b IC16c IC19b Q22",
    "the oscillators' law has no number of theirs, but for Q13's type: op-amps are ideal, the inverters one resistor, and into op-amps and gates no current flows",
);
const SWITCH: (&str, &str) = ("R95 D18", "`Tom::charge` has no number of theirs: it takes R97 alone for what opens Q17");

/// The envelopes.
fn control(sr: f64, which: usize) -> Drawn<1> {
    let (list, mut b) = (list(which), list(which).board());
    let trig = list.edge("TRIG");
    for n in [trig, "charge"] { b.source(n); }
    // what it drives: three transistors' bases
    b.r("pulse", "gnd", beside(["R72", "R74", "R76"].map(|n| list.take(n).number())));
    // Q17, which `Tom::charge` and a diode stand for, and R96
    let (r96, q17, like) = (list.take("R96"), list.take("Q17"), list.part("D24"));
    b.r("charge", "e17", r96.number());
    let (from, gate) = (b.at(r96.other("height")), b.at(q17.ends[1]));
    b.c.diode(from, gate, like.of_type("is"), like.of_type("slope") * VT);
    // what empties it once the trigger is over, behind the diode to `Hiss`
    let noise = noise();
    b.r("gate", "gnd", ["R198", "R200"].map(|n| noise.part(n).number()).iter().sum::<f64>());
    // into an amplifier's input, which stays at ground
    for name in ["R60", "R61"] { let r = list.take(name); b.r(r.other("m14b"), "gnd", r.number()) }
    let (decay, all_decay) = list.track(&mut b, "VR11", "B");
    for q in ["Q18", "Q19", "Q20", "Q21"] { takes(&list, &mut b, q) }
    // each of the diodes has some 4 pF while it is shut. What these hold is gone within a sample or two
    for (n, farads) in [("pulse", WITHIN + 3.0 * 4e-12), ("gate", WITHIN + 3.0 * 4e-12), ("low", WITHIN), ("e17", WITHIN), ("b18", WITHIN), ("b19", WITHIN), ("b20", WITHIN), ("b21", WITHIN)] {
        b.stray(n, "gnd", farads);
        let n = b.at(n);
        b.c.emptied(n, GROUND);
    }
    list.place(&mut b, &[
        ACCENT, CHARGE, WAVES, IDEAL, SWITCH,
        ("R102 R103 D20 D21 R104 R99 R105 D22 D23 R106 R98 R117 D28 D27 R116 R115 R114 IC18a VR12", "what is heard: `body`"),
    ]);
    Drawn::new(b, control_code::WRITTEN, &[(trig, 0.0), ("charge", 0.0)], &["pulse", "slow", "fast", "open", "env1", "env2", "env3", "gate"], [(decay, track(all_decay, 0.5))], sr)
}

/// From the triangles, the noise and the envelopes to the drum. The three toms have no other parts here.
fn body(sr: f64) -> Drawn<0> {
    let (list, mut b) = (list(0), list(0).board());
    let inputs = ["triangle1", "triangle2", "triangle3", list.edge("HISS"), "open", "env1", "env2", "env3"].map(|n| (n, 0.0));
    for (n, _) in inputs { b.source(n); }
    within(&mut b, &["b18", "b19", "b20", "b21"]);
    into_level(&list, &mut b, "IC18a", "VR12");
    let out = list.edge("OUT");
    list.place(&mut b, &[
        ACCENT, CHARGE, WAVES, IDEAL, SWITCH,
        ("R93 R94 Q16 R92 R90 R91 Q15 R96 Q17 D15 C16 R60 D14 C17 R61 R72 R74 R76 D17 C24 D24 C22 D25 C25 D19 C21 VR11 R111 R100 C23", "the envelopes: `control`"),
    ]);
    Drawn::new(b, body_code::WRITTEN, &inputs, &[out], [], sr)
}

/// The toms' noise.
#[derive(Clone)]
pub struct Hiss {
    circuit: Drawn<0>,
    /// Samples since a gate was open, and how many of those it goes on for. Shut it still lets some noise through, which is heard until the toms' third envelope is over: that falls with 26 ms.
    shut: u32,
    rests: u32,
}
impl Hiss {
    pub fn new(sr: f64) -> Self {
        let (list, mut b) = (noise(), noise().board());
        // the highest of the three gates and of the triggers, which is the one that its diode lets through
        let (gate, struck) = (list.edge("GATE-1"), list.part("R196").other("b34"));
        let inputs = [(list.edge("NOISE"), 7.5), (gate, 0.0), (struck, 0.0)];
        for (n, _) in inputs { b.source(n); }
        for name in ["IC27b", "IC27a"] { list.ideal(&mut b, name) }
        within(&mut b, &["c34", "b33"]);
        let out = list.edge("HISS");
        list.place(&mut b, &[("D44 D45", "the other two gates"), ("D1 D2 D3", "`next` takes their volts off the triggers")]);
        let circuit = Drawn::new(b, hiss_code::WRITTEN, &inputs, &[out], [], sr);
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

/// What a tom's oscillators and its charging transistor take from the parts. The three oscillators have the same, but for the integrators' capacitors.
#[derive(Clone, Copy)]
struct Law {
    /// The inverters' upper supply, TUNE down, and how much more it gets: R113, VR10 and R112.
    still: f64,
    tune: f64,
    /// What the lower one gets from each of two envelopes: R60 and R61 on R64.
    slow: f64,
    fast: f64,
    /// Where R71 with Q13 holds an integrator, in shares of its supply, and the share of the current that R71 gets then.
    rest: f64,
    share: f64,
    /// How far below ground that transistor still holds it: what it passes backwards for its base's current through R72, times R71.
    /// The base is half a volt above its collector then, so it gets a little more the lower that is.
    holds: f64,
    /// Where a Schmitt trigger turns, on both sides of ground: R67 and R69.
    turns: f64,
    decay: f64,
    /// Amperes that Q17 passes for each volt at its base's resistor, times the ohms of R96.
    most: f64,
}
impl Law {
    fn of(list: &Parts) -> Self {
        let of = |name: &str| list.part(name).number();
        let same = |names: [&str; 3]| { assert!(names.iter().all(|n| of(n) == of(names[0])), "{names:?} differ, and the oscillators go by one law"); of(names[0]) };
        let (hold, base, into) = (same(["R71", "R77", "R84"]), same(["R72", "R74", "R76"]), same(["R73", "R78", "R75"]) + INVERTER);
        let (ground, back) = (same(["R67", "R79", "R85"]), same(["R69", "R81", "R86"]));
        let whole = of("R113") + of("VR10") + of("R112");
        assert!(of("R64") == of("R66"), "the two supplies are alike");
        Self {
            still: 15.0 * of("R112") / whole, tune: 15.0 * of("VR10") / whole, slow: of("R64") / of("R60"), fast: of("R64") / of("R61"),
            rest: hold / into, share: into / hold, holds: list.part("Q13").of_type("reverse") * hold / (base + BASE),
            turns: SWING * ground / (ground + back), decay: of("VR11"), most: of("R96") * list.part("Q17").of_type("gain") / of("R97"),
        }
    }
    fn holds(&self, at: f64) -> f64 { self.holds * (14.38 - at) }
}
/// What a transistor's base adds to its resistor here, in ohms: fitted.
const BASE: f64 = 50e3;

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
    law: Law,
    /// What it opens the noise with, in volts; and a sample before.
    pub gate: f64,
    before: f64,
}
impl Tom {
    /// `which`: low, middle and high from 0.
    pub fn new(sr: f64, which: usize) -> Self {
        let list = list(which);
        let of = |name: &str| list.part(name).number();
        // each integrator's resistor and capacitor, and what holds it
        let waves = [["R73", "C18", "R71"], ["R78", "C19", "R77"], ["R75", "C20", "R84"]].map(|w| w.map(of));
        Self {
            control: Control::new(|sr| control(sr, which), sr), waves: Default::default(), body: body(sr), law: Law::of(&list),
            each: waves.map(|[r, c, _]| 1.0 / ((r + INVERTER) * c * sr)), held: waves.map(|[_, c, r]| held(r, c, sr)), gate: 0.0, before: 0.0,
        }
    }
    /// Volts behind R96 that charge the envelopes as Q17 does. The trigger's transistor takes current from its base through D18 and R97, and it passes its gain times that; once its
    /// collector has nearly come up to the accent, it is only R96. Solved as a transistor it stood between those two, and now and then the solver found no answer. 0.55 V are for the diode
    /// that keeps it from emptying anything.
    fn charge(&self, trigger: f64, accent: f64) -> f64 {
        if trigger < 2.0 { return 0.0 }
        // where the envelopes will be at the end of this sample
        let there = 2.0 * self.gate - self.before;
        (there + self.law.most * (accent - 1.25).max(0.0)).min(accent - 0.02) + 0.55
    }
    /// Volts at the output with LEVEL open. `accent`: at the emitters of the transistors that charge the envelopes; `hiss`: what `Hiss` gave last.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, hiss: f64, k: Knobs) -> f64 {
        let law = self.law;
        let [pulse, slow, fast, open, env1, env2, env3, gate] = self.control.next([trigger, self.charge(trigger, accent)], [track(law.decay, k.decay)]);
        (self.before, self.gate) = (self.gate, gate);
        // the inverters' supplies: R113, VR10 and R112, and that turned over with the envelopes added by R60, R61, R64 and R66
        let above = law.still + law.tune * k.tune as f64;
        let below = above + slow * law.slow + fast * law.fast;
        let tri: [f64; 3] = std::array::from_fn(|i| if pulse > 1.0 {
            self.waves[i].down = true;
            // R71 and Q13, which holds it below ground only with its small gain backwards
            let holds = law.holds(self.waves[i].volts);
            if self.waves[i].volts > -holds { self.waves[i].held(-above * law.rest, self.held[i]) } else {
                self.waves[i].volts -= (above - law.share * holds) * self.each[i];
                self.waves[i].volts
            }
        } else { self.waves[i].next(below * self.each[i], above * self.each[i], -law.turns, law.turns) });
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
