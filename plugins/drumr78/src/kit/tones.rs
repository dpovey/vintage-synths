//! The transistors that let noise or tones through as far as a gate opens them, each with a coil or a resistor as its load.

use super::{code, drawn::*};
use synth_dsp::{board::Board, solver::In};

/// The small coils' losses, which no page gives: fitted to recordings of the hi-hat and the cymbal of one unit, tried on its maracas, and taken for the others, of which no recording is free (F-1272).
pub const COIL_OHMS: f64 = 170.0;
/// The tambourine's coil, L5, has no value on any page. This is the other small coils', so its pitch is a guess.
const JINGLE_HENRIES: f64 = 45e-3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Snare, Jingles, Scrape, Metal, Bell }
struct Tone {
    /// What the gate's charge comes through, and what sounds, through its own resistance and a capacitor.
    opens: f64,
    sounds: (f64, f64),
    base: [f64; 2],
    /// Collector: resistor, capacitor, coil with its wire.
    load: (f64, f64, [f64; 2]),
    out: (f64, f64),
}
const NO_COIL: [f64; 2] = [1.0, 1e9];
/// A slider of 10 k, as the voice's capacitor sees it.
pub const SLIDER: f64 = 10e3;
fn values(k: Kind) -> Tone {
    use super::noise::{SNARE, JINGLES, SCRAPE};
    match k {
        Kind::Snare => Tone { opens: 1.5e6, sounds: (SNARE.ohms(), 8.2e-9), base: [47e3, 470e3], load: (2.7e3, 5.6e-9, NO_COIL), out: (250e-12, 100e3 + BUS) },
        Kind::Jingles => Tone { opens: 2.2e6, sounds: (JINGLES.ohms(), 10e-9), base: [47e3, 470e3], load: (1e9, 33e-9, [JINGLE_HENRIES, COIL_OHMS]), out: (250e-12, SLIDER) },
        Kind::Scrape => Tone { opens: 2.2e6, sounds: (SCRAPE.ohms(), 22e-9), base: [47e3, 470e3], load: (1e9, 15e-9, [45e-3, COIL_OHMS]), out: (250e-12, SLIDER) },
        Kind::Metal => Tone { opens: 4.7e6, sounds: (super::bells::METAL_SUM, 15e-9), base: [100e3, 270e3], load: (10e3, 18e-9, [45e-3, COIL_OHMS]), out: (100e-12, SLIDER) },
        Kind::Bell => Tone { opens: 1.5e6, sounds: (super::bells::BELL_SUM, 18e-9), base: [100e3, 270e3], load: (1e3, 0.47e-6, [45e-3, COIL_OHMS]), out: (1e-9, 270e3 + BUS) },
    }
}
pub(super) fn tone(sr: f64, kind: Kind) -> Drawn<0> {
    let t = values(kind);
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let [opens, sounds, foot] = ["opens", "sounds", "foot"].map(|n| In::Volts(b.source(n)));
    b.r("opens", "g", t.opens);
    b.r("sounds", "s", t.sounds.0);
    b.c("s", "g", t.sounds.1);
    b.r("g", "b", t.base[0]);
    b.r("b", "foot", t.base[1]);
    amplifies(&mut b, "kk", "b", "foot", LIFTED);
    b.c("kk", "b", INSIDE);
    let (r, c, [henries, ohms]) = t.load;
    b.r("+15", "kk", r);
    b.c("+15", "kk", c);
    coil(&mut b, "+15", "w", "kk", [henries, ohms, c + t.out.0], sr);
    b.c("kk", "out", t.out.0);
    b.r("out", "gnd", t.out.1);
    let [opened, stands] = if kind == Kind::Scrape { super::scrape::rests(sr) } else { [0.0; 2] };
    Drawn::new(b, code::tone::WRITTEN, 1, &[(opens, opened), (sounds, 0.0), (foot, stands)], &["out", "g"], [], sr)
}
/// Hi-hat, cymbal and maracas have one between them, which goes to BALANCE: their charges come together through all four of their resistors.
const HATS: f64 = 1.0 / (1.0 / 1.5e6 + 1.0 / 470e3 + 1.0 / 4.7e6 + 1.0 / 1e6);
pub(super) fn hats(sr: f64) -> Drawn<1> {
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let [opens, sounds] = ["opens", "sounds"].map(|n| In::Volts(b.source(n)));
    b.r("opens", "g", HATS);
    b.r("sounds", "s", super::noise::HATS.ohms());
    b.c("s", "g", 8.2e-9); // C528
    b.r("g", "b", 33e3); // R531
    b.r("b", "gnd", 330e3); // R532
    amplifies(&mut b, "kk", "b", "gnd", LIFTED); // Q507
    b.c("kk", "b", INSIDE);
    coil(&mut b, "+15", "w", "kk", [45e-3, COIL_OHMS, 7.1e-9], sr); // L3
    b.c("+15", "kk", 6.8e-9); // C521
    b.c("kk", "pin37", 470e-12); // C522
    let balance = b.moving("pin37", "gnd"); // VR70's other half
    b.c("pin37", "out", 470e-12); // C523
    b.r("out", "gnd", BUS);
    Drawn::new(b, code::hats::WRITTEN, 1, &[(opens, 0.0), (sounds, 0.0)], &["out", "g"], [(balance, 1.0 / 25e3)], sr)
}

/// How much of all the noise that the hats' transistor can give comes through, for the amperes that open it, and the other way round: next to nothing below 1.3 uA, and half at 2.7. Read off our
/// circuit with steady volts.
const OPENS: (f64, f64, f64) = (1.8e-6, 0.25e-6, 0.9e-6);
pub fn through(amperes: f64) -> f64 {
    let (from, bend, half) = OPENS;
    let over = ((amperes - from) / bend).clamp(-500.0, 500.0).exp().ln_1p() * bend;
    over / (over + half)
}
fn amperes(through: f64) -> f64 {
    let (from, bend, half) = OPENS;
    let over = half * through / (1.0 - through);
    from + bend * (over / bend).min(500.0).exp_m1().max(1e-200).ln()
}

/// Volts at which so little comes through a junction that what its capacitance lets past is as much: a hundred decibels below a stroke.
const SHUT: f64 = 0.3;

#[derive(Clone)]
pub struct Sounds { circuit: Drawn<0>, per_volt: f64, rests: [f64; 2], foot: f64, g: f64 }
impl Sounds {
    pub fn new(sr: f64, kind: Kind) -> Self {
        let mut circuit = tone(sr, kind);
        let [foot, g] = if kind == Kind::Scrape {
            let [opens, foot] = super::scrape::rests(sr);
            let [_, g] = circuit.next([opens, 0.0, foot]);
            circuit.settle();
            [foot, g]
        } else {
            [0.0; 2]
        };
        Self { circuit, per_volt: 1.0 / values(kind).out.1, rests: [foot, g], foot, g }
    }
    /// The current into what follows, for the volts that open it and that sound. `goes`: where the gate's charge runs to.
    #[inline]
    pub fn next(&mut self, opens: f64, sounds: f64) -> f64 {
        let [y, g] = self.circuit.next([opens, sounds, self.foot]);
        self.g = g;
        y * self.per_volt
    }
    /// Volts at its emitter, which the guiro's scrape moves.
    pub fn stand(&mut self, foot: f64) { self.foot = foot }
    pub fn goes(&self) -> f64 { self.g }
    /// Whether its transistor conducts so much that it can be heard.
    pub fn open(&self) -> bool { self.g > self.foot + SHUT }
    pub fn settle(&mut self) { self.circuit.settle(); [self.foot, self.g] = self.rests }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.circuit.steps.missed }
}
#[cfg(test)]
#[test]
fn amperes_are_through_the_other_way_round() {
    for x in [1.5e-6, 2e-6, 3e-6, 1e-5, 3e-5] { assert!((amperes(through(x)) / x - 1.0).abs() < 1e-6, "{x}") }
    // and nothing at all pulls no base far below ground
    let mut hats = Hats::new(96e3);
    for share in [0.0, 1e-9, 0.5] { for all in [0.0, 1e-6, 1e-5] { for _ in 0..96 { hats.next([15.0, 0.0, 0.0, 0.0], 0.0, 4e-5, Some((all, share))); assert!(hats.goes() > -1.0, "{share} {all}: {}", hats.goes()) } } }
}
#[derive(Clone)]
pub struct Hats { circuit: Drawn<1>, g: f64 }
impl Hats {
    pub fn new(sr: f64) -> Self { Self { circuit: hats(sr), g: 0.0 } }
    /// `holds`: volts of the capacitors of hi-hat, cymbal (two) and maracas. `balance`: siemens from their wire to ground. `less`: the amperes
    /// that open its transistor, and the share of their sound that is to come through: the circuit itself is opened less far then, or a stroke that is to be soft would still begin with a full tick.
    #[inline]
    pub fn next(&mut self, [hat, short, long, maracas]: [f64; 4], noise: f64, balance: f64, less: Option<(f64, f64)>) -> f64 {
        let mut opens = HATS * (hat / 1.5e6 + short / 470e3 + long / 4.7e6 + maracas / 1e6);
        if let Some((all, share)) = less { opens -= HATS * (all - amperes(share * through(all)).clamp(0.0, all)) }
        self.circuit.turn([balance]);
        let [y, g] = self.circuit.next([opens, noise]);
        self.g = g;
        y / BUS
    }
    pub fn goes(&self) -> f64 { self.g }
    pub fn open(&self) -> bool { self.g > SHUT }
    pub fn settle(&mut self) { self.circuit.settle(); self.g = 0.0 }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.circuit.steps.missed }
}
