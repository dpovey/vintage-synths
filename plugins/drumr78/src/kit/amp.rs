//! Where all voices meet: BALANCE, a first transistor, an amplifier whose gain is the accent and the fade, a second transistor, VOLUME and the two jacks.

use super::{code, drawn::*};
use synth_dsp::{board::{Board, END, VT, halves}, solver::In};

/// The slider's halves as siemens, for its middle is at ground: from the bass drum's wire, and from the one of hi-hat, cymbal and maracas. At 0 only the bass drum is left, at 1 only the others.
pub fn balance(at: f64) -> [f64; 2] { halves(50e3, at) }
pub(super) fn input(sr: f64) -> Drawn<1> {
    let mut b = Board::new(&[("+15", SUPPLY), ("half", SUPPLY / 2.0)]);
    let (bass, bus) = (In::Volts(b.source("bass")), In::Amps(b.at("bus")));
    b.r("bass", "pin36", 18e3); // R641
    b.r("pin36", "bus", 27e3); // R642
    let slider = b.moving("pin36", "gnd"); // VR70
    b.r("bus", "gnd", 12e3); // R701 to R703 with their sliders, in the middle
    b.r("bus", "i", 1e3); // R643
    b.c("i", "b", 0.47e-6); // C603
    b.r("kk", "b", 560e3); // R644
    b.c("kk", "b", 47e-12); // C565
    b.r("b", "gnd", 100e3); // R645
    amplifies(&mut b, "kk", "b", "e", AMPLIFIES); // Q512
    leaks(&mut b, "kk", "e", 0.31e-3);
    b.r("e", "gnd", 100.0); // R659
    b.r("kk", "t", 22e3); // R647
    b.c("t", "gnd", 47e-6); // C558
    b.r("t", "+15", 10e3); // R646
    b.c("kk", "c", 1e-6); // C559
    b.r("c", "three", 56e3); // R649
    b.r("three", "half", 1e3); // R650
    Drawn::new(b, code::input::WRITTEN, 2, &[(bass, 0.0), (bus, 0.0)], &["three"], [(slider, 1.0 / 25e3)], sr)
}
pub(super) fn output(sr: f64) -> Drawn<1> {
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let gained = In::Volts(b.source("gained"));
    b.c("gained", "i", 4.7e-6); // C561
    b.r("i", "b", 220e3); // R655
    b.r("kk", "b", 820e3); // R656
    npn(&mut b, "kk", "b", "e", AMPLIFIES); // Q513
    leaks(&mut b, "kk", "e", 2.6e-3);
    b.r("+15", "kk", 3.3e3); // R657
    b.r("e", "gnd", 220.0); // R658
    b.c("kk", "pin34", 4.7e-6); // C562
    let load = b.moving("pin34", "gnd"); // VR23 and the jacks
    Drawn::new(b, code::output::WRITTEN, 1, &[(gained, 0.0)], &["pin34"], [(load, 1e-4)], sr)
}

/// What the jacks go into, as page 3 has it: 10 k at LOW and 220 k at HIGH.
const INTO: [f64; 2] = [10e3, 220e3];
/// VOLUME with both jacks in use: the siemens that the amplifier sees, and the share of its volts at the wiper.
pub fn volume(at: f64) -> [f64; 2] {
    let low = 1.0 / (10e3 + INTO[0]);
    let high = 1.0 / (10e3 + 1.0 / (1.0 / 22e3 + 1.0 / (220e3 + INTO[1])));
    let under = 1.0 / (1.0 / (10e3 * at + END) + low + high);
    let all = 10e3 * (1.0 - at) + under;
    [1.0 / all, under / all]
}
/// `half`: what C700 holds half a sample on. The way to HIGH lets more of the treble through than of the rest: C700 beside R751.
#[derive(Clone)]
struct High { takes: f64, half: f64 }
/// R752 and R753, as volts and as what they have behind them; R751 into the load; C700.
const HIGH: (f64, f64, f64, f64) = (22.0 / 32.0, 6.875e3, 220e3, 250e-12);

/// The gain's transistors take in so many volts for each factor e, and give their current into R654.
const PAIR: f64 = 2.0 * VT;
const GAINED: f64 = 47e3;

#[derive(Clone)]
pub struct Amp { input: Drawn<1>, output: Drawn<1>, high: High }
impl Amp {
    pub fn new(sr: f64) -> Self {
        let ohms = 1.0 / (1.0 / HIGH.2 + 1.0 / (HIGH.1 + INTO[1]));
        let half = 0.5 / (ohms * HIGH.3 * sr);
        Self { input: input(sr), output: output(sr), high: High { takes: half / (1.0 + half), half: 0.0 } }
    }
    /// Volts at the jacks LOW and HIGH. `bass`: volts behind its resistor; `bus`: amperes of all others; `gain`: amperes from the accent and the fade; `volume`: as `volume` gives it.
    #[inline]
    pub fn next(&mut self, bass: f64, bus: f64, gain: f64, slider: f64, volume: [f64; 2]) -> [f64; 2] {
        self.input.turn([slider]);
        let [three] = self.input.next([bass, bus]);
        self.output.turn([volume[0]]);
        let [y] = self.output.next([GAINED * gain * ((three - SUPPLY / 2.0) / PAIR).tanh()]);
        let wiper = y * volume[1];
        // what the capacitor holds: all that the resistor would take at rest
        let (open, rest) = (wiper * HIGH.0, HIGH.2 / (HIGH.2 + HIGH.1 + INTO[1]));
        let goes = (open * rest - self.high.half) * self.high.takes;
        let held = self.high.half + goes;
        self.high.half = held + goes;
        [wiper * 0.5, (open - held) * INTO[1] / (INTO[1] + HIGH.1)]
    }
    pub fn settle(&mut self) {
        self.input.settle();
        self.output.settle();
        self.high.half = 0.0;
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.input.steps.missed + self.output.steps.missed }
}
