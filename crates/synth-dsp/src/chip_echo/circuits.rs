//! The amplifiers of Echo-Eh78: the first one with its LEVEL knob and where it stops, and the filters between it, the NE570, the delay chips and the BLEND knob.
//! `notes/echo-eh78.md` has the sources, and `scripts/chip_echo_circuit.py` the same in ngspice.
use crate::{circuit::{Circuit, Filter, GROUND, Node}, compander::Parts};

/// A 4558 stops a volt from either end of the 15.7 V, in whose middle it rests: an assumption, as no data sheet gives it for this load.
pub const RAIL: f32 = 6.85;
/// The two halves of the NE570. By its data sheet's 1.8 V and 30 k the compressor rests at 9.96 V of the supply and the expander at 7.95; both stop a volt from the lower end and two
/// from the upper.
pub const SQUEEZE: Parts = Parts { rectifier: 1e-6, input: 5e-6, rest: [68e3, 10e-6], offset: 0.9e-3, rails: [-8.96, 3.74] };
pub const SPREAD: Parts = Parts { rectifier: 1e-6, input: 4.7e-6, rest: [10e3, 10e-6], offset: 0.9e-3, rails: [-6.95 / LOUDER, 5.75 / LOUDER] };
/// 7.5 k in series with the expander's own 20 k on the way back.
pub const LOUDER: f32 = 27.5 / 20.0;
/// 68 k beside the 20 k at the compressor's input.
pub const BESIDE: f32 = 1.0 + 20.0 / 68.0;
/// FEEDBACK, and what its wiper sees on the way to the second amplifier.
const POT: f64 = 10e3;
const BACK: f32 = 100e3;

/// The first amplifier, turned over: 0.1 uF and 100 k into it, and back over LEVEL and 27 pF. Solved as it stands, because it may run into its ends.
#[derive(Clone, Copy, Default)]
pub struct Input {
    /// Volts across the two capacitors, and amperes through the small one.
    first: f32,
    across: f32,
    flow: f32,
}
impl Input {
    const OHMS: f32 = 100e3;
    /// How many times louder LEVEL can make a sound: it has 1 megohm, and 22 k before it.
    pub const GAINS: [f32; 2] = [0.22, 10.22];
    #[inline]
    pub fn next(&mut self, volts: f32, gain: f32, seconds: f32) -> f32 {
        let small = 2.0 * 27e-12 / seconds;
        let (back, held) = (1.0 / (Self::OHMS * gain) + small, small * self.across + self.flow);
        // the minus input at rest, unless the output can't follow
        let mut out = -((volts - self.first) / Self::OHMS + held) / back;
        let (across, amperes) = if out.abs() <= RAIL {
            (-out, (volts - self.first) / Self::OHMS)
        } else {
            out = out.clamp(-RAIL, RAIL);
            let across = ((volts - self.first - out) / Self::OHMS + held) / (back + 1.0 / Self::OHMS);
            (across, (volts - self.first - out - across) / Self::OHMS)
        };
        self.flow = small * (across - self.across) - self.flow;
        self.across = across;
        self.first += amperes * seconds / 0.1e-6;
        out
    }
}

/// Two resistors and two capacitors of 2.7 nF round an amplifier whose gain is 1 + `ohms[2]` / `ohms[3]`, above the corner of the `farads` under it.
fn smooth(c: &mut Circuit, from: Node, ohms: [f64; 4], farads: Option<f64>) -> Node {
    let (a, plus, minus, out) = (c.node(), c.node(), c.node(), c.node());
    c.resistor(from, a, ohms[0]);
    c.resistor(a, plus, ohms[1]);
    c.capacitor(plus, GROUND, 2.7e-9);
    c.capacitor(a, out, 2.7e-9);
    c.amplifier(plus, minus, out);
    c.resistor(out, minus, ohms[2]);
    let low = if let Some(farads) = farads { let low = c.node(); c.capacitor(low, GROUND, farads); low } else { GROUND };
    c.resistor(minus, low, ohms[3]);
    out
}
/// From the expander to the top of FEEDBACK.
pub fn back(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let big = c.source();
    let (a, top) = (c.node(), c.node());
    c.capacitor(big, a, 0.47e-6);
    c.resistor(a, top, 1e3);
    c.capacitor(top, GROUND, 47e-9);
    c.resistor(top, GROUND, POT);
    c.build([big], [top], rate)
}
/// What of FEEDBACK's top comes through its wiper: nearer its middle it has more ohms of its own.
pub fn wiper(share: f32) -> f32 {
    share * BACK / (BACK + POT as f32 * share * (1.0 - share))
}
/// 10 uF before BLEND's 10 k.
pub const TO_BLEND_S: f64 = 0.1;
/// From BLEND's wiper to the jack: 150 ohms and 4.7 nF to ground. The pot's own ohms are in the way too, most of them in its middle.
#[derive(Clone, Copy, Default)]
pub struct Jack(f32);
impl Jack {
    #[inline]
    pub fn next(&mut self, volts: f32, blend: f32, rate: f32) -> f32 {
        // tan(pi/8) / (pi/8): right at an eighth of the rate, which is 12 kHz for a host at 48
        let ohms = 150.0 + POT as f32 * blend * (1.0 - blend);
        let share = 1.0548 / (2.0 * 4.7e-9 * rate * ohms);
        let more = (volts - self.0) * share / (1.0 + share);
        let out = self.0 + more;
        self.0 = out + more;
        out
    }
}
/// The second amplifier: the dry sound, with more treble, and what comes back.
pub fn joined(rate: f64) -> Filter<2, 1> {
    let mut c = Circuit::default();
    let (dry, wiper) = (c.source(), c.source());
    let [plus, b, minus, low, up] = std::array::from_fn(|_| c.node());
    c.resistor(dry, plus, 100e3);
    c.capacitor(dry, plus, 1.2e-9);
    c.capacitor(wiper, b, 22e-9);
    c.resistor(b, plus, BACK as f64);
    c.amplifier(plus, minus, up);
    c.resistor(up, minus, 200e3);
    c.resistor(minus, low, 200e3);
    c.capacitor(low, GROUND, 1e-6);
    c.build([dry, wiper], [up], rate)
}
/// On to the compressor.
pub fn squeezed(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let (up, a) = (c.source(), c.node());
    c.capacitor(up, a, 0.22e-6);
    c.resistor(a, GROUND, 20e3 / BESIDE as f64);
    c.build([up], [a], rate)
}
/// From the compressor to the first chip.
pub fn before(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let small = c.source();
    let (a, b, d, chip) = (c.node(), c.node(), c.node(), c.node());
    // 24 k with 51 k to ground are as one source of 51/75 behind both side by side
    c.resistor(small, a, 24e3);
    c.resistor(a, GROUND, 51e3);
    c.resistor(a, b, 16e3);
    c.capacitor(b, GROUND, 2.7e-9);
    let (minus, out) = (c.node(), c.node());
    c.capacitor(a, out, 2.7e-9);
    c.amplifier(b, minus, out);
    c.resistor(out, minus, 33e3);
    c.resistor(minus, GROUND, 33e3);
    c.resistor(out, d, 1e3);
    c.capacitor(d, GROUND, 33e-9);
    c.capacitor(d, chip, 1.1e-6);
    c.resistor(chip, GROUND, 108e3);
    c.build([small], [chip], rate)
}
/// From the second chip to the expander.
pub fn after(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let late = c.source();
    let [a, minus, turned, low] = std::array::from_fn(|_| c.node());
    c.capacitor(late, a, 0.22e-6);
    c.resistor(a, minus, 680e3);
    c.resistor(minus, turned, 135e3);
    c.amplifier(GROUND, minus, turned);
    let first = smooth(&mut c, turned, [16e3, 16e3, 33.2e3, 24.3e3], Some(5e-6));
    c.resistor(first, low, 470.0);
    c.capacitor(low, GROUND, 47e-9);
    let out = smooth(&mut c, low, [15e3, 16e3, 15e3, 39e3], Some(5e-6));
    c.build([late], [out], rate)
}
/// The last amplifier, which the expander's sound goes through on its way to BLEND.
pub fn last(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let big = c.source();
    let [minus, plus, d, out] = std::array::from_fn(|_| c.node());
    c.resistor(big, minus, 240e3);
    c.resistor(minus, out, 180e3);
    c.resistor(minus, d, 330e3);
    c.capacitor(d, out, 120e-12);
    c.capacitor(minus, out, 150e-12);
    c.resistor(big, plus, 100e3);
    c.capacitor(plus, GROUND, 1e-6);
    c.amplifier(plus, minus, out);
    c.build([big], [out], rate)
}
