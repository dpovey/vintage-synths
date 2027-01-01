//! The fuzz pedal's whole sound path, part by part, as `muff` plays it: a stage that amplifies, two that amplify and clip with diodes from output to input, a
//! tone control that crosses over from a low-pass to a high-pass, and a stage that makes up for it. Four versions of it are one circuit with other
//! values. `notes/fuzz-eh70.md` says where each value is from.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "muff_written.rs"]
mod written;

pub(super) const SUPPLY_V: f64 = 9.0;
/// Each of the three pots.
const POT: f64 = 100e3;
/// 1N914: what the usual model of it has.
const DIODE: (f64, f64) = (2.52e-9, 1.752 * 0.02585);
/// 2N5088: amperes, gain, and gain the wrong way round.
const TRANSISTOR: (f64, f64, f64) = (5.9e-15, 600.0, 1.3);

/// One of the three stages that have a resistor and a small capacitor from collector to base: ohms and farads.
struct Stage {
    /// The resistor and the capacitor into the base.
    input: (f64, f64),
    base: f64,
    back: (f64, f64),
    collector: f64,
    emitter: f64,
}
pub(super) struct Version {
    first: Stage,
    /// From the first stage to the sustain pot, and what is left below that when it is turned down.
    coupling: f64,
    least: f64,
    /// The two that clip.
    clip: [Stage; 2],
    /// The capacitor in series with each one's diodes.
    diodes: f64,
    /// The tone control: capacitor and resistor of the high-pass, resistor and capacitor of the low-pass.
    high: (f64, f64),
    low: (f64, f64),
    /// The last stage: its base's resistors to the supply and to ground, its collector's and its emitter's; and the output's capacitor.
    last: [f64; 4],
    out: f64,
}
pub(super) const VERSIONS: [Version; 4] = [
    // the triangle, as made in 1972
    Version {
        first: Stage { input: (33e3, 0.1e-6), base: 82e3, back: (390e3, 560e-12), collector: 22e3, emitter: 82.0 },
        coupling: 0.1e-6, least: 820.0,
        clip: [
            Stage { input: (8.2e3, 0.1e-6), base: 82e3, back: (390e3, 560e-12), collector: 12e3, emitter: 150.0 },
            Stage { input: (8.2e3, 0.1e-6), base: 82e3, back: (390e3, 560e-12), collector: 22e3, emitter: 82.0 },
        ],
        diodes: 0.05e-6, high: (4e-9, 39e3), low: (39e3, 10e-9), last: [390e3, 100e3, 12e3, 2.7e3], out: 0.1e-6,
    },
    // the ram's head, as made in 1976
    Version {
        first: Stage { input: (39e3, 10e-6), base: 47e3, back: (470e3, 560e-12), collector: 10e3, emitter: 120.0 },
        coupling: 0.1e-6, least: 1e3,
        clip: [
            Stage { input: (10e3, 0.1e-6), base: 100e3, back: (470e3, 560e-12), collector: 10e3, emitter: 150.0 },
            Stage { input: (10e3, 0.1e-6), base: 100e3, back: (470e3, 560e-12), collector: 15e3, emitter: 150.0 },
        ],
        diodes: 1e-6, high: (3.9e-9, 22e3), low: (39e3, 10e-9), last: [430e3, 100e3, 15e3, 3.3e3], out: 1e-6,
    },
    // the black and red one of the later 1970s
    Version {
        first: Stage { input: (39e3, 10e-6), base: 47e3, back: (470e3, 470e-12), collector: 15e3, emitter: 100.0 },
        coupling: 1e-6, least: 1e3,
        clip: [
            Stage { input: (10e3, 0.1e-6), base: 100e3, back: (470e3, 470e-12), collector: 15e3, emitter: 150.0 },
            Stage { input: (10e3, 0.1e-6), base: 100e3, back: (470e3, 470e-12), collector: 15e3, emitter: 150.0 },
        ],
        diodes: 1e-6, high: (4e-9, 22e3), low: (39e3, 10e-9), last: [430e3, 100e3, 15e3, 3.3e3], out: 0.1e-6,
    },
    // the green Russian of the 1990s
    Version {
        first: Stage { input: (39e3, 0.1e-6), base: 100e3, back: (470e3, 470e-12), collector: 12e3, emitter: 390.0 },
        coupling: 0.1e-6, least: 1e3,
        clip: [
            Stage { input: (10e3, 0.1e-6), base: 100e3, back: (470e3, 470e-12), collector: 12e3, emitter: 390.0 },
            Stage { input: (10e3, 0.1e-6), base: 100e3, back: (470e3, 470e-12), collector: 12e3, emitter: 390.0 },
        ],
        diodes: 0.047e-6, high: (3.9e-9, 22e3), low: (20e3, 10e-9), last: [470e3, 100e3, 10e3, 2.7e3], out: 0.1e-6,
    },
];

/// All of a stage but what leads into its base. Gives its collector.
fn stage(c: &mut Circuit, base: Node, supply: Node, s: &Stage) -> Node {
    let [collector, emitter] = std::array::from_fn(|_| c.node());
    c.resistor(base, GROUND, s.base);
    c.resistor(collector, base, s.back.0);
    c.capacitor(collector, base, s.back.1);
    c.resistor(supply, collector, s.collector);
    c.npn(base, collector, emitter, TRANSISTOR.0, TRANSISTOR.1, TRANSISTOR.2);
    c.resistor(emitter, GROUND, s.emitter);
    collector
}
/// The pots' halves, each from the live end to the wiper and from there on: `[sustain, sustain, tone, tone]`; and the last clipping stage's collector.
///
/// As drawn, a steady current runs from that collector through TONE to ground, so that the volts at its wiper depend on where it stands, and turning it thumps. If `still`,
/// two more inputs take that away without changing anything else: what TONE's ground is at, for the collector's own volts, and a current into the collector, for the one that
/// TONE no longer takes. Both ends of TONE are then at the same volts at rest, and as its parts are linear, what sounds is the same (`the_tone_control_is_only_quieter`).
fn sound_path(v: &Version, still: bool) -> (Circuit, Vec<In>, [Out; 1], [Which; 4], Node) {
    let mut c = Circuit::default();
    let (input, supply) = (c.source(), c.source());
    let [coupled, base] = std::array::from_fn(|_| c.node());
    c.resistor(input, coupled, v.first.input.0);
    c.capacitor(coupled, base, v.first.input.1);
    let amplified = stage(&mut c, base, supply, &v.first);

    let [top, wiper, bottom] = std::array::from_fn(|_| c.node());
    c.capacitor(amplified, top, v.coupling);
    let sustain = [c.swept(top, wiper, 0.5 * POT), c.swept(wiper, bottom, 0.5 * POT)];
    c.resistor(bottom, GROUND, v.least);

    let mut from = wiper;
    for s in &v.clip {
        let [coupled, base] = std::array::from_fn(|_| c.node());
        c.capacitor(from, coupled, s.input.1);
        c.resistor(coupled, base, s.input.0);
        let collector = stage(&mut c, base, supply, s);
        let middle = c.node();
        c.capacitor(base, middle, v.diodes);
        c.diode(middle, collector, DIODE.0, DIODE.1);
        c.diode(collector, middle, DIODE.0, DIODE.1);
        // the solver needs a way for a steady current that isn't a diode; theirs is a hundred times as easy
        c.resistor(middle, collector, 1e9);
        from = collector;
    }

    let clipped = from;
    let mut inputs = vec![In::Volts(input), In::Volts(supply)];
    let ground = if still { c.source() } else { GROUND };
    if still { inputs.extend([In::Volts(ground), In::Amps(clipped)]) }
    let [high, low, mixed] = std::array::from_fn(|_| c.node());
    c.capacitor(from, high, v.high.0);
    c.resistor(high, ground, v.high.1);
    c.resistor(from, low, v.low.0);
    c.capacitor(low, ground, v.low.1);
    let tone = [c.swept(high, mixed, 0.5 * POT), c.swept(mixed, low, 0.5 * POT)];

    let [base, collector, emitter, out] = std::array::from_fn(|_| c.node());
    c.capacitor(mixed, base, 0.1e-6);
    c.resistor(supply, base, v.last[0]);
    c.resistor(base, GROUND, v.last[1]);
    c.resistor(supply, collector, v.last[2]);
    c.npn(base, collector, emitter, TRANSISTOR.0, TRANSISTOR.1, TRANSISTOR.2);
    c.resistor(emitter, GROUND, v.last[3]);
    c.capacitor(collector, out, v.out);
    c.resistor(out, GROUND, POT);
    (c, inputs, [Out::Volts(out, GROUND)], [sustain[0], sustain[1], tone[0], tone[1]], clipped)
}
/// What the halves of the pots conduct. `turned`: how far SUSTAIN and TONE are, 0 to 1; the pots are linear.
fn siemens(turned: [f64; 2]) -> [f64; 4] {
    let [s, t] = turned.map(|x| x.clamp(1e-4, 1.0 - 1e-4));
    [1.0 - s, s, 1.0 - t, t].map(|x| 1.0 / (POT * x))
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    pots: [Which; 4],
}
impl Path {
    pub(super) fn new(version: usize, sample_rate: f64) -> Self {
        let v = &VERSIONS[version];
        let whole = "every node has a way through fixed parts";
        let (c, inputs, _, _, clipped) = sound_path(v, false);
        let mut drawn = Steps::<1>::at_rest(None, &c, &inputs, &[Out::Volts(clipped, GROUND)], sample_rate, &[0.0, SUPPLY_V]).expect(whole);
        drawn.process();
        let level = drawn.output(0)[0];
        let (c, inputs, outputs, pots, _) = sound_path(v, true);
        // no steady current runs through either pot, so where they stand moves none of the volts at rest
        let given = [0.0, SUPPLY_V, level, -level / (v.low.0 + POT + v.high.1)];
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &given).expect(whole);
        steps.opens_at(1e-7);
        Self { steps, pots }
    }
    #[inline]
    pub(super) fn turn(&mut self, turned: [f64; 2]) {
        for (which, x) in self.pots.into_iter().zip(siemens(turned)) { for l in 0..2 { self.steps.size(which, l, x) } }
    }
    /// Volts at the jack, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    /// As it is drawn.
    #[cfg(test)]
    pub(super) fn drawn(version: usize, sample_rate: f64) -> Self {
        let (c, inputs, outputs, pots, _) = sound_path(&VERSIONS[version], false);
        Self { steps: Steps::at_rest(None, &c, &inputs, &outputs, sample_rate, &[0.0, SUPPLY_V]).unwrap(), pots }
    }
    #[cfg(test)]
    pub(super) fn netlist(version: usize, turned: [f64; 2]) -> String {
        let (mut c, inputs, outputs, pots, _) = sound_path(&VERSIONS[version], false);
        for (which, x) in pots.into_iter().zip(siemens(turned)) { c.resize(which, x) }
        c.netlist(&inputs, &outputs, &[0.0, SUPPLY_V])
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
