//! One half of an NE570 or NE571, the chip that squeezes a sound's loudness into half as many decibels before a noisy delay and spreads it out again after it: a rectifier that
//! listens, a capacitor that averages, a cell whose gain follows, and the amplifier that sums. `Expander` has the cell before the amplifier and `Compressor` in its feedback.
//!
//! It is the chip with the parts that every one of its circuits has: the capacitor at the rectifier, the one at the input, and what holds the compressor's amplifier at rest. Volts
//! are off the amplifier's rest, and both turn the sound over, as the chip does. What else a pedal has across the amplifier goes to `Compressor::beside`.
//!
//! ```
//! use synth_dsp::compander::{Compressor, Expander, Parts};
//! let parts = Parts { rectifier: 1e-6, ..Parts::default() };
//! let (mut before, mut after) = (Compressor::new(&parts, 96_000.0), Expander::new(&parts, 96_000.0));
//! let quiet = before.process(0.01);
//! let sound = after.process(quiet);
//! # assert!(sound.is_finite());
//! ```
//!
//! After the circuit in ON Semiconductor's data sheet and its note AND8159; `notes/compander.md` says how near it comes to their curves.

/// Ohms from an input to the rectifier, from it to the cell, and from the summing point to its own pin and to ground.
pub(crate) const TO_RECTIFIER: f32 = 10e3;
pub(crate) const TO_CELL: f32 = 20e3;
pub(crate) const FEEDBACK: f32 = 20e3;
const TO_GROUND: f32 = 30e3;
/// Between the capacitor and the mirror that reads it; the two diodes of that mirror and of the rectifier's come on top, 26 mV each over their current.
const AVERAGE: f32 = 10e3;
const TWO_DIODES: f32 = 2.0 * 25.85e-3;
/// Amperes that the cell can take either way.
const MOST: f32 = 140e-6;
/// Amperes that the rectifier takes in by itself: where the note's curve levels out, 64 dB below the 0 dBm of 775 mV.
const BIAS: f32 = 45e-9;
/// How the rectifier gives out, for the data sheet's curve of its accuracy: amperes at which it would give nothing more, and those that it stops at.
const FADE: f32 = 1.45e-3;
const STOP: f32 = 470e-6;
/// Hertz at which the amplifier's gain is one.
const AMPLIFIER_HZ: f32 = 1e6;

/// What stands round one half of the chip.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    /// Farads at the rectifier: with 10 kilohms they set how fast it follows.
    pub rectifier: f32,
    /// Farads before the rectifier and the cell, which share them.
    pub input: f32,
    /// The compressor's way back at rest: two resistors of so many ohms from the amplifier's output to its input, and the farads from between them to ground.
    pub rest: [f32; 2],
    /// Volts between the two pairs of the cell: it bends the sound by them. Those of one chip differ from the next's.
    pub offset: f32,
    /// How far the amplifier's output goes from its rest, down and up.
    pub rails: [f32; 2],
}
impl Default for Parts {
    /// 0.3 % of distortion at 0 dBm, the data sheet's typical one, and an amplifier that rests at 3 V of 9 and stops a volt from either end.
    fn default() -> Self {
        Self { rectifier: 1e-6, input: 10e-6, rest: [10e3, 10e-6], offset: 0.9e-3, rails: [-2.0, 5.0] }
    }
}

/// The rectifier, its capacitor and the cell.
#[derive(Clone)]
struct Cell {
    seconds: f32,
    /// Volts per ampere-second at the rectifier's capacitor in one sample, and how much of a volt the input's lets through in one.
    fill: f32,
    slip: f32,
    lean: f32,
    /// Amperes after the averaging, and volts across the input's capacitor.
    average: f32,
    across: f32,
}
impl Cell {
    fn new(parts: &Parts, rate: f64) -> Self {
        let seconds = (1.0 / rate) as f32;
        let ohms = TO_RECTIFIER * TO_CELL / (TO_RECTIFIER + TO_CELL);
        Self { seconds, fill: seconds / parts.rectifier, slip: 1.0 - (-seconds / (ohms * parts.input)).exp(), lean: (parts.offset / TWO_DIODES).tanh(), average: BIAS, across: 0.0 }
    }
    /// What the rectifier makes of these volts moves the average, and the input's capacitor follows.
    #[inline]
    fn listen(&mut self, volts: f32) {
        let x = volts - self.across;
        let i = (x / TO_RECTIFIER + BIAS).abs().min(STOP);
        let i = i * (1.0 - (i / FADE) * (i / FADE));
        // the less it carries, the more the diodes hold it up
        let step = self.fill / (AVERAGE + TWO_DIODES / self.average);
        self.average += (i - self.average) * step / (1.0 + step);
        self.across += x * self.slip;
    }
    /// Amperes into the summing point, and by how many they grow with a volt.
    #[inline]
    fn amperes(&self, volts: f32) -> [f32; 2] {
        let (x, tail) = ((volts - self.across) / (TO_CELL * MOST), 2.0 * self.average);
        let u = x.clamp(-1.0, 1.0);
        let d = 1.0 / (1.0 + u * self.lean);
        // two pairs of transistors with the same volts share their currents alike, but for the volts between them
        [tail * (u + self.lean) * d, if x == u { tail * (1.0 - self.lean * self.lean) * d * d / (TO_CELL * MOST) } else { 0.0 }]
    }
    /// How many times louder a sound comes out of the cell and 20 kilohms than it went in.
    fn gain(&self) -> f32 {
        2.0 * self.average / MOST
    }
    fn clear(&mut self) {
        (self.average, self.across) = (BIAS, 0.0);
    }
}

/// Twice as many decibels come out as go in: as loud at 0 dBm, 775 mV.
#[derive(Clone)]
pub struct Expander {
    cell: Cell,
    rails: [f32; 2],
}
impl Expander {
    pub fn new(parts: &Parts, sample_rate: f64) -> Self {
        Self { cell: Cell::new(parts, sample_rate), rails: parts.rails }
    }
    #[inline]
    pub fn process(&mut self, volts: f32) -> f32 {
        let volts = if volts.is_finite() { volts } else { 0.0 };
        self.cell.listen(volts);
        (-FEEDBACK * self.cell.amperes(volts)[0]).clamp(self.rails[0], self.rails[1])
    }
    /// By how much it lifts a small sound now.
    pub fn gain(&self) -> f32 {
        self.cell.gain()
    }
    /// As after a long silence.
    pub fn clear(&mut self) {
        self.cell.clear();
    }
}

/// Half as many decibels come out as go in.
#[derive(Clone)]
pub struct Compressor {
    cell: Cell,
    rails: [f32; 2],
    /// The resistors that hold it at rest, how fast the capacitor between them follows, and its volts.
    ohms: f32,
    slip: f32,
    middle: f32,
    /// What the amplifier's own speed comes to: amperes into its input for each volt that its output moves in a sample.
    inertia: f32,
    out: f32,
}
impl Compressor {
    pub fn new(parts: &Parts, sample_rate: f64) -> Self {
        let cell = Cell::new(parts, sample_rate);
        let [ohms, farads] = parts.rest;
        let load = 1.0 / FEEDBACK + 1.0 / TO_GROUND + 1.0 / ohms;
        Self { slip: 1.0 - (-2.0 * cell.seconds / (ohms * farads)).exp(), inertia: load / (std::f32::consts::TAU * AMPLIFIER_HZ * cell.seconds), cell, rails: parts.rails, ohms, middle: 0.0, out: 0.0 }
    }
    #[inline]
    pub fn process(&mut self, volts: f32) -> f32 {
        self.beside(volts, |_| [0.0, 0.0])
    }
    /// With more between the amplifier's output and its input: `more` says how many amperes go through that at so many volts of the output, and by how many they grow with a volt.
    /// They may not fall as the volts rise.
    #[inline]
    pub fn beside(&mut self, volts: f32, more: impl Fn(f32) -> [f32; 2]) -> f32 {
        let volts = if volts.is_finite() { volts } else { 0.0 };
        let given = volts / FEEDBACK + self.middle / self.ohms - self.inertia * self.out;
        // what flows into the summing point grows with the output's volts, so the answer lies between two places that close in on it
        let ([mut low, mut high], mut out) = (self.rails, self.out);
        for _ in 0..16 {
            let ([a, da], [b, db]) = (self.cell.amperes(out), more(out));
            let (sum, slope) = (given + a + b + self.inertia * out, da + db + self.inertia);
            if sum > 0.0 { high = out } else { low = out }
            let mut next = out - sum / slope;
            if next < low { next = if low == self.rails[0] { low } else { 0.5 * (low + high) } }
            if next > high { next = if high == self.rails[1] { high } else { 0.5 * (low + high) } }
            let off = (next - out).abs();
            out = next;
            if off < 2e-6 { break }
        }
        self.cell.listen(out);
        self.middle += (0.5 * out - self.middle) * self.slip;
        self.out = out;
        out
    }
    /// By how much it lifts a small sound now, but for what the amplifier can't.
    pub fn gain(&self) -> f32 {
        1.0 / self.cell.gain()
    }
    /// As after a long silence, to the last microvolt: the cell's offset holds the amplifier a little off, and what its capacitors make of that takes a second to settle after `clear`.
    pub fn rest(&mut self) {
        self.clear();
        // the cell's amperes at rest go through the two resistors, half the volts across each
        self.out = -4.0 * self.ohms * self.cell.average * self.cell.lean;
        (self.cell.across, self.middle) = (self.out, 0.5 * self.out);
    }
    /// As after a long silence.
    pub fn clear(&mut self) {
        self.cell.clear();
        (self.middle, self.out) = (0.0, 0.0);
    }
}

#[cfg(test)]
#[path = "compander_tests.rs"]
mod tests;
