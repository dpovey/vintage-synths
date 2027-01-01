//! The distortion pedal's sound path, part by part, as `rat` plays it: a chip that is asked to amplify 2300 times, two diodes that clip what comes out, a filter
//! of one pot and one capacitor, and a transistor that follows. `notes/drive-pc79.md` says where each value is from.
use crate::breadboard::{Channel, Chip, Diode, Kind::{self, *}, List, part};
use crate::solver::Which;
use crate::steps::Steps;

#[path = "rat_written.rs"]
pub(crate) mod written;

/// Each of the three pots.
pub(super) const POT: f64 = 100e3;

/// The drawing, with the numbers that `scripts/rat_circuit.py` gives its parts. The circuit that sounds is made from it, and so can a page or a modified one be.
/// Its pots are DISTORTION and FILTER, in this order; what is left of them in ohms is what counts. The names of parts and nets are in saved projects: see `List`.
///
/// 1N914: what the usual model of it has. 2N5458: within its data sheet's range, and so that its source rests at the 1.6 V that a builder measured. LM308: by its data sheet, with the
/// 30 pF that hang on it, less a tenth of its speed for the lower supply; how far its output goes is fitted to a simulation of all its transistors.
pub fn parts() -> List {
    let typed = |t: Option<Kind>| t.expect("a type that the breadboard has");
    let clips = typed(Diode::called("1N914").map(Kind::Diode));
    List {
        input: "input".into(),
        output: "output".into(),
        old: &[],
        parts: vec![
            part("SUPPLY", Supply(9.0), "supply ground"),
            part("BIAS", Supply(4.5), "half-supply ground"),
            // what goes in, and a little less of its highest treble
            part("R17", Resistor(1e6), "input ground"),
            part("C1", Capacitor(22e-9), "input coupled"),
            part("R1", Resistor(1e6), "coupled half-supply"),
            part("R2", Resistor(1e3), "coupled chip-plus"),
            part("C2", Capacitor(1e-9), "chip-plus ground"),
            // the chip amplifies by the pot over two resistors, each of which lets go in the bass: 60 Hz and 1.5 kHz
            part("U1", typed(Chip::called("LM308").map(Kind::Chip)), "chip-plus chip-minus chip-out supply"),
            part("DISTORTION", Pot(POT), "chip-out chip-minus"),
            part("C3", Capacitor(100e-12), "chip-out chip-minus"),
            part("R4", Resistor(560.0), "chip-minus low-foot"),
            part("C5", Capacitor(4.7e-6), "low-foot ground"),
            part("R5", Resistor(47.0), "chip-minus high-foot"),
            part("C6", Capacitor(2.2e-6), "high-foot ground"),
            // the clipper
            part("R6", Resistor(1e3), "chip-out driven"),
            part("C7", Capacitor(4.7e-6), "driven clipped"),
            part("D1", clips, "clipped ground"),
            part("D2", clips, "ground clipped"),
            // the filter, whose pot turns the treble down
            part("FILTER", Pot(POT), "clipped filter-pot"),
            part("R8", Resistor(1.5e3), "filter-pot filtered"),
            part("C8", Capacitor(3.3e-9), "filtered ground"),
            // the follower
            part("C9", Capacitor(22e-9), "filtered gate"),
            part("R9", Resistor(1e6), "gate ground"),
            part("J1", typed(Channel::called("2N5458").map(Kind::NChannel)), "gate supply source"),
            part("R10", Resistor(10e3), "source ground"),
            part("C10", Capacitor(1e-6), "source output"),
            // VOLUME is a factor after it
            part("R11", Resistor(POT), "output ground"),
        ],
    }
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    pots: Vec<Which>,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        Self::of(&parts(), sample_rate)
    }
    fn of(list: &List, sample_rate: f64) -> Self {
        let w = list.wired(&[]).expect("the drawing is whole");
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &w.circuit, &w.inputs, &w.outputs, sample_rate, &w.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        Self { steps, pots: w.pots.iter().map(|p| p.1).collect() }
    }
    /// With a chip that is faster or slower.
    #[cfg(test)]
    pub(super) fn with(hertz: f64, sample_rate: f64) -> Self {
        let mut list = parts();
        for p in &mut list.parts { if let Kind::Chip(t) = p.kind { p.kind = Kind::Chip(Box::leak(Box::new(Chip { hertz, ..*t }))) } }
        Self::of(&list, sample_rate)
    }
    /// How many ohms are left of the pots of distortion and filter.
    #[inline]
    pub(super) fn ohms(&mut self, ohms: [f64; 2]) {
        for (which, x) in self.pots.iter().copied().zip(ohms) { for l in 0..2 { self.steps.size(which, l, 1.0 / x.max(1.0)) } }
    }
    /// Volts at the jack, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(ohms: [f64; 2]) -> String {
        let mut w = parts().wired(&[]).unwrap();
        for (pot, x) in w.pots.iter().zip(ohms) { w.circuit.resize(pot.1, 1.0 / x) }
        w.circuit.netlist(&w.inputs, &w.outputs, &w.given)
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
