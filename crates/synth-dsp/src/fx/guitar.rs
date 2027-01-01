//! The guitar in front of a pedal: its pickup's coil, its volume and tone pots, and the cable. It is part of the pedal's own circuit and solved with it, as the pedal's input
//! loads it. `notes/fuzz-da66.md` says where the values are from, and `notes/fuzz-ty75.md` the tone pot's.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Which};
#[cfg(test)]
use crate::{solver::Out, steps::Steps};

/// The pickup's wire and coil, the coil's own capacitance, the volume pot, and the cable after it. And the ohms beside the coil, with it and without.
const COIL: (f64, f64) = (6e3, 2.5);
const TURNS: f64 = 130e-12;
const CABLE: f64 = 500e-12;
pub(super) const GUITAR_POT: f64 = 250e3;
const PAST: [f64; 2] = [1e9, 10.0];
/// The tone pot and its capacitor, one after the other from the volume pot's live end to ground.
const TONE: (f64, f64) = (250e3, 22e-9);

/// Up to the pedal's jack: the inputs, the jack, the way past the coil if there is to be one, and the volume pot.
///
/// What a guitar gives into an input of a megohm is what its jack would give with nothing in it, and that is what comes in here. So the coil stands only in its way, with its
/// own capacitance beside it. The pots and the cable were in that sound too, so a current makes up for what they draw with both all the way up (`Unload`), and the open jack
/// then has just what came in. Turned down, the volume pot stands between the coil and the cable, as in a guitar.
fn strung(c: &mut Circuit, line: bool) -> (Vec<In>, [Node; 2], Option<Which>, [Which; 2]) {
    let input = c.source();
    let [coil, live, jack] = std::array::from_fn(|_| c.node());
    c.resistor(input, coil, COIL.0);
    c.inductor(coil, live, COIL.1);
    c.capacitor(input, live, TURNS);
    let past = line.then(|| c.swept(input, live, PAST[0]));
    let pot = [c.swept(live, jack, 0.5 * GUITAR_POT), c.swept(jack, GROUND, 0.5 * GUITAR_POT)];
    c.capacitor(jack, GROUND, CABLE);
    (vec![In::Volts(input), In::Amps(live)], [live, jack], past, pot)
}
/// A guitar without a tone pot, and a way past its coil.
pub(super) fn guitar(c: &mut Circuit) -> (Vec<In>, Node, Which, [Which; 2]) {
    let (inputs, [_, jack], past, pot) = strung(c, true);
    (inputs, jack, past.expect("it was asked for"), pot)
}
/// A guitar with one, the last of the three that move.
pub(super) fn guitar_with_tone(c: &mut Circuit) -> (Vec<In>, Node, [Which; 3]) {
    let (inputs, [live, jack], _, [top, rest]) = strung(c, false);
    let end = c.node();
    let tone = c.swept(live, end, 0.5 * TONE.0);
    c.capacitor(end, GROUND, TONE.1);
    // the solver needs a way for a steady current that isn't a pot
    c.resistor(end, GROUND, 1e9);
    (inputs, jack, [top, rest, tone])
}
/// What the halves of a pot conduct whose wiper is at this share.
pub(super) fn halves(share: f64, ohms: f64) -> [f64; 2] {
    let s = share.clamp(1e-4, 1.0 - 1e-4);
    [1.0 - s, s].map(|x| 1.0 / (ohms * x))
}
/// What the tone pot conducts with this share of it in the way.
pub(super) fn tone(share: f64) -> f64 {
    halves(share, TONE.0)[1]
}
/// What the way past the coil conducts: shut with `pickup` at 1, open at 0. By even factors between, as it goes over eight decades.
pub(super) fn past(pickup: f64) -> f64 {
    1.0 / (PAST[1] * (PAST[0] / PAST[1]).powf(pickup))
}

/// What the pots and the cable draw from a guitar that is all the way up, as the solver would step them: by the trapezoidal rule. For the cable that would swing on for ever
/// after a jump, so it forgets a hundredth each time, which nothing below 20 kHz shows.
#[derive(Clone, Copy, Default)]
pub(super) struct Unload {
    siemens: f64,
    before: [f64; 2],
    cable: [f64; 2],
    /// With a tone pot: half a step over its farads, in ohms; the volts on its capacitor; and what flows there.
    tone: Option<f64>,
    kept: [f64; 2],
    flows: [f64; 2],
}
impl Unload {
    const KEEPS: f64 = 0.99;
    pub(super) fn new(sample_rate: f64) -> Self {
        Self { siemens: (1.0 + Self::KEEPS) * sample_rate * CABLE, ..Self::default() }
    }
    pub(super) fn with_tone(sample_rate: f64) -> Self {
        Self { tone: Some(0.5 / (sample_rate * TONE.1)), ..Self::new(sample_rate) }
    }
    #[inline]
    pub(super) fn amperes(&mut self, l: usize, volts: f64) -> f64 {
        self.cable[l] = self.siemens * (volts - self.before[l]) - Self::KEEPS * self.cable[l];
        self.before[l] = volts;
        let mut all = self.cable[l] + volts / GUITAR_POT;
        if let Some(half) = self.tone {
            let flow = (volts - self.kept[l] - half * self.flows[l]) / (TONE.0 + half);
            self.kept[l] += half * (flow + self.flows[l]);
            self.flows[l] = flow;
            all += flow;
        }
        all
    }
    pub(super) fn clear(&mut self) {
        (self.before, self.cable, self.kept, self.flows) = Default::default();
    }
}
/// The guitar with nothing in its jack, whose volts come out; its volume pot lets through this share, and if it has a tone pot, so much of that is in the way.
#[cfg(test)]
pub(super) fn open_jack(share: f64, tone_pot: Option<f64>, sample_rate: f64) -> impl FnMut(f64) -> f64 {
    let mut c = Circuit::default();
    let mut sizes = halves(share, GUITAR_POT).to_vec();
    let (inputs, jack, moves) = if let Some(x) = tone_pot {
        sizes.push(tone(x));
        let (inputs, jack, moves) = guitar_with_tone(&mut c);
        (inputs, jack, moves.to_vec())
    } else {
        let (inputs, jack, _, pot) = guitar(&mut c);
        (inputs, jack, pot.to_vec())
    };
    let mut steps = Steps::<1>::new(&c, &inputs, &[Out::Volts(jack, GROUND)], sample_rate).unwrap();
    for (w, x) in moves.into_iter().zip(sizes) { steps.size(w, 0, x) }
    let mut unload = if tone_pot.is_some() { Unload::with_tone(sample_rate) } else { Unload::new(sample_rate) };
    move |x| {
        steps.input(0, 0, x);
        steps.input(1, 0, unload.amperes(0, x));
        steps.process();
        steps.output(0)[0]
    }
}
