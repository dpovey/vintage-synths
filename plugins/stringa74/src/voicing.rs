//! The original's fixed filters, as drawn in its service information (1979): each group of ten keys has its own low-pass, and each
//! register its own network after that. The stages load each other, so they are kept as circuits. The three transistors of the brass bend, and are solved.

use synth_dsp::{
    board::Board,
    circuit::Filter,
    parts::{LeftOut, Parts},
    solver::{In, Out},
    steps::Steps,
};

mod eight_code;

pub const GROUPS: usize = 5;
/// The resistor to ground in each group, the lowest keys' first: the keys' current comes in where it stands.
const EIGHT: [&str; GROUPS] = ["R29", "R27", "R25", "R23", "R21"];
const FOUR: [&str; GROUPS] = ["R85", "R83", "R81", "R79", "R77"];

/// The diodes before the groups.
const GATES: LeftOut = ("D43 D41 D39 D37 D35 D105 D103 D101 D99 D97", "the keys' current comes in behind them, and they only keep the gates from loading each other");

/// Why a tab is a wire.
const HEARD: &str = "what is heard of a register is in `voice`";

/// The 8' filters with the viola's tab, and the 4' ones with the violin's.
fn tabs() -> [Parts; 2] {
    Parts::read(include_str!("../../../circuits/stringa74/tabs.txt")).cut([
        "R29 C30 R44 R27 C28 R42 R25 C26 R40 R23 C24 R38 R21 C22 R36 C32 R34 R47 C31 R33 R45 R46 VIOLA",
        "R85 C86 R106 R83 C84 R104 R81 C82 R102 R79 C80 R100 R77 C78 R98 C107 R87 R111 C112 C108 R88 R109 C110 VIOLIN",
    ], &[GATES])
}
/// What the tabs work into, the brass's preamplifier, and the amplifier that `swell` plays.
pub fn amplifier() -> [Parts; 3] {
    Parts::read(include_str!("../../../circuits/stringa74/amplifier.txt")).cut(["R58 C49 R59 C50", "R156 C153 R154 R142 TR6 R155 R143 C145 R144 R76", "IC60 R65 C67 R145 R73 C74 R72"], &[
        ("TR3 C66 R68", "`Swell::path` is what TR3 conducts, without what it adds to loud sounds"),
        ("R55 R56 R71 C75 C54 TR2 R53", "the filter in front of the delay lines is in `Ensemble`"),
    ])
}
/// A register with what hangs on the tabs behind its own.
fn loaded(register: Parts, tab: &str) -> Parts {
    let [end] = Parts::read(include_str!("../../../circuits/stringa74/bass.txt")).cut(["VOL R57 C48"], &[
        ("IC4 R7 bR8 bR3 C5 bR6 bR14 C13", "the clipper: the bass's tone comes from the clock"),
        ("R10 bR15 D16 bR17 C34 R19 bTR1 R22 C24 bR20 R23 R21 TR5 TR4 R35 C36 R35a R38 C37 D27 R32 C30", "the divider and the gates: the clock has both octaves"),
        ("TR2 R25 R28 R11 C29 R33 TR3 R31 R26", "the envelope, in `voice` with times of its own"),
        ("C1 R13 D2 rR14 rR3 CELLO C4 rR15 D5 R16 R16a CONTRABASS", "the spikes, in `voice` with a formula of their own"),
        ("rR17 C7 rR6 R18 rR8 R9 R12 C19 C10 rTR1 rR20 C11", "the bass's filter, in `voice` with a formula of its own"),
    ]);
    let [load, ..] = amplifier();
    let mut all = register.with(load).with(end);
    all.as_wire(tab, HEARD);
    all.as_wire("C49", "47 uF pass everything that a key makes");
    all
}
/// The bass's way in as a load: R57, and behind it VOLUME BASS, which never lets go of ground.
fn bass(list: &Parts, b: &mut Board) {
    let (r, slider) = (list.take("R57"), list.take("VOL"));
    // `SLIDER` stands for its curve, and `voice` squares the knob
    assert_eq!(slider.taper(), "A");
    b.r(r.other(slider.ends[1]), "gnd", r.number() + SLIDER * slider.number());
}
/// How much of its track stands between its wiper and ground: a quarter in the middle, nothing at the ends, and this for all places.
const SLIDER: f64 = 0.2;

/// A transistor's Early voltage, which is an estimate, and what flows through the three at rest, in amperes.
const EARLY: f64 = 100.0;
const STEADY: [(&str, f64); 3] = [("TR4", 0.7e-3), ("TR5", 3.8e-3), ("TR6", 0.7e-3)];
/// A contact's ohms when it is shut, and a tab's when it is off.
const SHUT: f64 = 1.0;
const OFF: f64 = 1e9;

/// The 8' filters, which start as they are at rest.
#[derive(Clone)]
pub struct Eight {
    net: Steps<1>,
    rest: [f64; 2],
}

/// Out come the viola and the brass behind its preamplifier. The horn is the trumpet with four more parts switched in.
/// `alone`: the viola's tab is off, so its filter ends in nothing and takes less from the brass.
fn drawn(horn: bool, alone: bool) -> (Board, [In; GROUPS], [Out; 2]) {
    let brass = Parts::read(include_str!("../../../circuits/stringa74/brass.txt"));
    let [eight, _] = tabs();
    let [_, preamplifier, _] = amplifier();
    let mut list = loaded(eight.with(brass).with(preamplifier), "VIOLA");
    list.as_wire("TRUMPET", HEARD);
    let mut b = list.board();
    let keys = EIGHT.map(|r| In::Amps(b.at(list.part(r).other("gnd"))));
    let viola = list.take("R46");
    b.r(viola.ends[0], viola.ends[1], if alone { OFF } else { viola.number() });
    bass(&list, &mut b);
    // each of HORN's contacts has a resistor beside it, which is all that is left while it is open
    for r in ["R140a", "R0", "R1"] {
        let r = list.take(r);
        b.r(r.ends[0], r.ends[1], if horn { SHUT } else { r.number() });
    }
    for (name, amperes) in STEADY {
        let t = list.part(name);
        b.r(t.ends[1], t.ends[2], EARLY / amperes);
    }
    let (to, out) = (list.take("R76"), list.part("R144").other("gnd"));
    b.r(out, "gnd", to.number());
    let outputs = [b.volts(list.edge("STRINGS")), b.volts(out)];
    list.place(&mut b, &[("HORNa HORNb HORNc HORNd", "the first does what TRUMPET does, and the others are one with the resistors beside them")]);
    (b, keys, outputs)
}

impl Eight {
    /// It allocates.
    pub fn new(horn: bool, alone: bool, sample_rate: f32) -> Self {
        let (b, keys, outputs) = drawn(horn, alone);
        let mut net = b.rested(eight_code::WRITTEN, &keys.map(|k| (k, 0.0)), &outputs, &[], sample_rate as f64);
        net.process();
        let rest = [net.output(0)[0], net.output(1)[0]];
        net.reset();
        Self { net, rest }
    }
    /// At rest, as new.
    pub fn settle(&mut self) { self.net.reset() }
    /// Takes over from another of the four: the capacitors keep their charge.
    pub fn take_over(&mut self, other: &Self) { self.net.take_over(&other.net) }
    /// From the current into each group, in amperes, the viola and the brass behind its preamplifier, in volts. The keys draw current out.
    #[inline]
    pub fn process(&mut self, amperes: [f32; GROUPS]) -> [f32; 2] {
        // the first input is the supply
        for (i, x) in amperes.into_iter().enumerate() { self.net.input(1 + i, 0, x as f64) }
        self.net.process();
        let [viola, brass] = [0, 1].map(|i| self.net.output(i)[0]);
        [(viola - self.rest[0]) as f32, (brass - self.rest[1]) as f32]
    }
}

/// The 4' register, the violin.
pub fn four(sample_rate: f32) -> Filter<GROUPS, 1> {
    let [_, violin] = tabs();
    let list = loaded(violin, "VIOLIN");
    let mut b = list.board();
    bass(&list, &mut b);
    let out = list.edge("STRINGS");
    // to three figures, as it was before it came from the list: 1580 ohms for 1579.5, which is under 0.003 dB
    list.as_one(&mut b, "R58 R59", [out, "gnd"], |r| (r[0] * r[1] / (r[0] + r[1]) / 10.0).round() * 10.0);
    let inputs = FOUR.map(|r| b.at(list.part(r).other("gnd")));
    let out = b.at(out);
    list.place(&mut b, &[]);
    b.c.build(inputs, [out], sample_rate as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;
    /// So many keys on the same note of 220 Hz.
    fn spikes(keys: f32, i: usize) -> [f32; GROUPS] { [0.0, 0.0, -1e-4 * keys * (-((220 * i % SR as usize) as f32 / SR) / 0.1).exp(), 0.0, 0.0] }
    fn played(eight: &mut Eight, x: impl Fn(usize) -> [f32; GROUPS], n: usize) -> Vec<[f32; 2]> { (0..n).map(|i| eight.process(x(i))).collect() }

    /// One code for all four: only the values of five parts differ.
    #[test]
    fn the_code_is_that_of_the_circuit() {
        let all = [(false, false), (true, false), (false, true), (true, true)].map(|(horn, alone)| move |rate| Eight::new(horn, alone, rate as f32).net);
        synth_dsp::bench::code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/voicing/eight_code.rs"), "voicing.rs", all);
    }
    /// `STEADY`, which the Early effect hangs on.
    #[test]
    fn its_steady_currents_are_those_of_the_parts() {
        let (brass, [_, preamplifier, _]) = (Parts::read(include_str!("../../../circuits/stringa74/brass.txt")), amplifier());
        let (mut b, keys, _) = drawn(false, false);
        let emitters = [brass.part("TR4"), brass.part("TR5"), preamplifier.part("TR6")].map(|t| b.volts(t.ends[2]));
        let mut s = b.rested(eight_code::WRITTEN, &keys.map(|k| (k, 0.0)), &emitters, &[], 96e3);
        s.process();
        // all of it flows through the resistor at the emitter
        let ohms = [brass.part("R93"), brass.part("R139"), preamplifier.part("R143")].map(|r| r.number());
        for (i, (name, amperes)) in STEADY.into_iter().enumerate() {
            let is = s.output(i)[0] / ohms[i];
            assert!((is / amperes - 1.0).abs() < 0.05, "{name}: {is}, not {amperes}");
        }
    }
    #[test]
    fn it_starts_at_rest_and_stays_there() {
        for (horn, alone) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut e = Eight::new(horn, alone, SR);
            let most = played(&mut e, |_| [0.0; GROUPS], 96_000).iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(most < 1e-6 && e.net.missed == 0, "{most}, {} missed", e.net.missed);
        }
    }
    /// Every 40th sample from the 9000th, from a calculation that shares no code with the solver: volts for 0.1 mA.
    #[test]
    fn the_brass_is_the_drawn_circuit_solved_another_way() {
        for (horn, keys, want) in [
            (false, 0.01, [-2.442, -1.825, -1.304, -0.8748, -0.5236, 22.86, -2.816, -5.976, -5.022, -3.939, -3.1]),
            (false, 1.0, [-244.3, -182.5, -130.4, -87.46, -52.33, 2302.0, -276.6, -597.7, -502.6, -394.1, -310.0]),
            (false, 8.0, [-1940.0, -1444.0, -1027.0, -683.4, -402.1, 18870.0, -2007.0, -4759.0, -4013.0, -3142.0, -2467.0]),
            (true, 0.01, [-3.881, -1.629, -0.929, -1.218, -0.2529, 47.92, -18.51, -8.442, 2.102, -9.672, -0.2345]),
            (true, 1.0, [-388.2, -163.1, -93.22, -121.7, -25.43, 4777.0, -1852.0, -846.4, 208.3, -966.9, -24.48]),
            (true, 8.0, [-3091.0, -1289.0, -772.2, -950.7, -206.3, 35810.0, -14980.0, -6551.0, 1306.0, -7572.0, -277.7]),
        ] {
            let mut e = Eight::new(horn, false, SR);
            let y = played(&mut e, |i| spikes(keys, i), 9440);
            // that calculation had no R144, which makes it quieter, and by a little less where it is bright
            const R144: f64 = 0.9425;
            let most = want.iter().fold(0.0f64, |m, x: &f64| m.max(x.abs()));
            for (k, w) in want.iter().enumerate() {
                let is = y[9000 + 40 * k][1] as f64 / 1e-4 / R144;
                assert!((is - w).abs() < 0.008 * most, "horn {horn}, {keys} keys, {k}: {is}, not {w}");
            }
            assert_eq!(e.net.missed, 0);
        }
    }
    /// The capacitors keep what the notes have put on them. The switched resistors move the output at once, by up to a third here.
    #[test]
    fn the_horn_goes_on_from_the_trumpet() {
        for horn in [false, true] {
            let (mut a, mut b) = (Eight::new(horn, false, SR), Eight::new(!horn, false, SR));
            let before = played(&mut a, |i| spikes(8.0, i), 20_150)[20_149][1];
            let cold = b.clone().process(spikes(8.0, 20_150))[1];
            b.take_over(&a);
            let on = b.process(spikes(8.0, 20_150))[1];
            assert!((on - before).abs() < 0.5 * (cold - before).abs(), "horn {horn}: from {before} to {on}, or {cold} without");
        }
    }
    #[test]
    fn a_nudge_stays_a_nudge() {
        for horn in [false, true] {
            let (mut a, mut b) = (Eight::new(horn, false, SR), Eight::new(horn, false, SR));
            let nudged = |i| spikes(8.0, i).map(|x| x + if i == 100 { 1e-7 } else { 0.0 });
            let (a, b) = (played(&mut a, |i| spikes(8.0, i), 20_000), played(&mut b, nudged, 20_000));
            let off = |k: std::ops::Range<usize>| k.map(|i| (a[i][1] - b[i][1]).abs()).fold(0.0, f32::max);
            assert!(off(0..20_000) < 4e-3 && off(19_000..20_000) < 1.4e-4, "{} then {}", off(0..20_000), off(19_000..20_000));
        }
    }
    #[test]
    fn far_more_keys_than_fingers_are_solved() {
        for horn in [false, true] {
            let mut e = Eight::new(horn, false, SR);
            let y = played(&mut e, |i| spikes(49.0, i).map(|x| x - 5e-4 * ((i / 30) % 2) as f32), 48_000);
            assert!(e.net.missed == 0 && y.iter().flatten().all(|x| x.is_finite()), "{} missed", e.net.missed);
        }
    }
}
