//! The whole sound path of an octave fuzz of the 1970s, part by part, as `octave` plays it: three transistors with a feedback loop round them, a transformer with a tap in the
//! middle, and a diode at each of its ends, which between them turn every swing of the sound the same way up. Before it stands the guitar. `notes/fuzz-ty75.md` says where each
//! value is from.
use super::super::guitar::{GUITAR_POT, Unload, guitar_with_tone, halves, tone};
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "octave_written.rs"]
mod octave_written;

/// The battery's plus is at ground.
const SUPPLY_V: f64 = -9.0;
/// The boost pot, a rheostat, and the ohm that is left of it when it is all the way up.
const BOOST: (f64, f64) = (1e3, 1.0);
/// The second diode's ohms with the octave and without.
const DIODE_OHMS: [f64; 2] = [1.0, 1e9];

struct Transistor {
    amperes: f64,
    gain: f64,
    /// The gain with collector and emitter the other way round.
    back: f64,
    /// Farads from collector to base and from base to emitter.
    farads: [f64; 2],
}
/// The maker's drawing has the first transistor the wrong way round, and so its gain that way counts. No sheet gives it: 12 is fitted to the four volts on his drawing.
const MPSA18: Transistor = Transistor { amperes: 7.6e-14, gain: 850.0, back: 12.0, farads: [1.7e-12, 9e-12] };
const MPS6519: Transistor = Transistor { amperes: 2e-14, gain: 350.0, back: 4.0, farads: [4e-12, 10e-12] };
/// A germanium diode: amperes, and volts for each e-fold of its current.
const GERMANIUM: (f64, f64) = (2e-7, 1.3 * 0.02585);

/// The transformer: turns of the whole winding with the tap for each one of the other, the henries and the ohms of the other, and the ohms of the whole one.
const TURNS: f64 = 3.0;
const HENRIES: f64 = 1.0;
const OHMS: [f64; 2] = [180.0, 1600.0];

/// From one winding to the two halves of another, whose middle is at ground. The coils share all of their field, and so there is only one coil here, at `core`, and the halves
/// have its volts times their turns behind their ohms. Such a source that also draws its share from the core is symmetric, and so it can be written down with resistors alone;
/// the ones that come out negative are as they should be, and together they give nothing that the core didn't.
fn transformer(c: &mut Circuit, from: Node) -> [Node; 2] {
    let core = c.node();
    c.resistor(from, core, OHMS[0]);
    c.inductor(core, GROUND, HENRIES);
    let (ratio, ohms) = (0.5 * TURNS, 0.5 * OHMS[1]);
    c.resistor(core, GROUND, 0.5 * ohms / (ratio * ratio));
    [ratio, -ratio].map(|n| {
        let end = c.node();
        c.resistor(core, end, ohms / n);
        c.resistor(end, GROUND, ohms / (1.0 - n));
        end
    })
}

/// What of it moves: the guitar's volume pot and its tone pot, the boost, and the second diode's way.
struct Moves {
    guitar: [Which; 3],
    boost: Which,
    second: Which,
}
/// The inputs are the sound, the current for the guitar's pots, and the supply.
fn pedal() -> (Circuit, Vec<In>, [Out; 1], Moves, Node) {
    let mut c = Circuit::default();
    let (mut inputs, jack, guitar) = guitar_with_tone(&mut c);
    let supply = c.source();
    inputs.push(In::Volts(supply));
    let [base, half, first, tamed, foot, loop_, wiper, second, third, collector, primary, other, out] = std::array::from_fn(|_| c.node());
    c.capacitor(jack, base, 0.1e-6);
    c.capacitor(base, GROUND, 150e-12);
    c.resistor(base, GROUND, 680e3);
    c.resistor(base, half, 820e3);
    c.resistor(half, supply, 180e3);
    c.capacitor(half, GROUND, 33e-6);
    // its emitter at the 220 k, as drawn
    c.npn(base, foot, first, MPSA18.amperes, MPSA18.gain, MPSA18.back);
    c.resistor(first, GROUND, 220e3);
    c.resistor(first, tamed, 220.0);
    c.capacitor(tamed, GROUND, 1e-9);
    c.resistor(foot, loop_, 1e3);
    c.capacitor(loop_, wiper, 100e-6);
    let boost = c.swept(wiper, GROUND, 0.5 * BOOST.0);
    // the solver needs a way for a steady current that isn't a pot or a switch
    for n in [wiper, other] { c.resistor(n, GROUND, 1e9) }
    c.resistor(loop_, collector, 47e3);
    c.pnp(first, supply, second, MPS6519.amperes, MPS6519.gain, MPS6519.back);
    c.resistor(second, GROUND, 22e3);
    c.pnp(second, collector, third, MPS6519.amperes, MPS6519.gain, MPS6519.back);
    c.resistor(third, GROUND, 470.0);
    c.capacitor(third, GROUND, 220e-6);
    c.resistor(collector, supply, 1.2e3);
    c.capacitor(collector, primary, 33e-6);
    for (t, [b, k, e]) in [(&MPSA18, [base, foot, first]), (&MPS6519, [first, supply, second]), (&MPS6519, [second, collector, third])] {
        c.capacitor(k, b, t.farads[0]);
        c.capacitor(b, e, t.farads[1]);
    }
    let [up, down] = transformer(&mut c, primary);
    c.diode(up, out, GERMANIUM.0, GERMANIUM.1);
    let way = c.swept(down, other, DIODE_OHMS[0]);
    c.diode(other, out, GERMANIUM.0, GERMANIUM.1);
    c.resistor(out, GROUND, 500e3);
    (c, inputs, [Out::Volts(out, GROUND)], Moves { guitar, boost, second: way }, primary)
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    unload: Unload,
}
const GIVEN: [f64; 3] = [0.0, 0.0, SUPPLY_V];
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, moves, _) = pedal();
        let mut steps = Steps::at_rest(Some(octave_written::WRITTEN), &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        steps.opens_at(1e-5);
        Self { steps, moves, unload: Unload::with_tone(sample_rate) }
    }
    /// `boost`: the share of the boost pot that is out of the way. `guitar`: the share of its sound that the guitar's volume pot lets through, and `tone`: the share of its tone
    /// pot that is in the way of the capacitor. `octave`: 1 with the second diode, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, boost: f64, guitar: f64, tone_pot: f64, octave: f64) {
        let [top, rest] = halves(guitar, GUITAR_POT);
        let way = DIODE_OHMS[1] * (DIODE_OHMS[0] / DIODE_OHMS[1]).powf(octave);
        let [a, b, t] = self.moves.guitar;
        for (which, size) in [(a, top), (b, rest), (t, tone(tone_pot)), (self.moves.boost, 1.0 / (BOOST.0 * (1.0 - boost) + BOOST.1)), (self.moves.second, 1.0 / way)] {
            for l in 0..2 { self.steps.size(which, l, size) }
        }
    }
    /// Volts of the guitar, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() {
            self.steps.input(0, l, x);
            let amperes = self.unload.amperes(l, x);
            self.steps.input(1, l, amperes);
        }
        self.steps.process();
        self.steps.output(0)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
        self.unload.clear();
    }
    /// The same circuit, heard before the transformer, where a small sound is still one.
    #[cfg(test)]
    pub(super) fn before_the_transformer(sample_rate: f64) -> Self {
        let (c, inputs, _, moves, primary) = pedal();
        let steps = Steps::at_rest(None, &c, &inputs, &[Out::Volts(primary, GROUND)], sample_rate, &GIVEN).unwrap();
        Self { steps, moves, unload: Unload::with_tone(sample_rate) }
    }
    #[cfg(test)]
    pub(super) fn netlist() -> String {
        let (c, inputs, outputs, _, _) = pedal();
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    /// Volts at rest: collector, base and emitter of each transistor.
    #[cfg(test)]
    pub(super) fn at_rest() -> Vec<f64> {
        let (c, inputs, ..) = pedal();
        let nodes: Vec<Node> = c.known.iter().filter(|k| k.1.len() == 3).flat_map(|k| k.1.clone()).collect();
        let outputs: Vec<Out> = nodes.iter().map(|n| Out::Volts(*n, GROUND)).collect();
        let mut s = Steps::<1>::at_rest(None, &c, &inputs, &outputs, 48e3, &GIVEN).unwrap();
        s.process();
        (0..nodes.len()).map(|i| s.output(i)[0]).collect()
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
