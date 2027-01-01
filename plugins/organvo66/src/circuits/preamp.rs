//! What all keys share: from the buses through the footage drawbars into an amplifier, from there through the two tone drawbars into another one, and on to the
//! swell pedal. Both amplify with one transistor, whose output feeds its input back, and either runs out of volts if many keys play with the drawbars out.
//!
//! The drawbars' wipers slide on two rows of eight resistors. What the first row does to four buses is worked out as one current and one resistance; the second
//! row lies between two transistors, and is in the circuit as the six resistances between its three ends and ground.

use super::preamp_code;
use synth_dsp::{
    circuit::{Circuit, GROUND},
    solver::{In, Out, Which},
    steps::Steps,
};

/// The regulator's transistor follows a Zener diode of 8.2 V, so it gives one junction less.
pub const SUPPLY_V: f64 = 7.5;
/// Between a generator's output and each key's contact: assumed, as in `card`.
pub const ISOLATOR: f64 = 100e3;
/// Either row of resistors, from ground up: a drawbar's places 1 to 8 are their upper ends.
const ROW: [f64; 8] = [1e3, 330.0, 1e3, 1.5e3, 2.2e3, 3.3e3, 4.7e3, 5.6e3];
/// A wiper's own resistance.
const TOUCH: f64 = 0.5;
/// The trimmer beside the second amplifier, and what is in series with it.
const TRIMMER: (f64, f64) = (250e3, 4.7e3);
/// Amperes, gain, and gain the wrong way round: a 2N2924.
const TRANSISTOR: (f64, f64, f64) = (1e-14, 200.0, 4.0);
/// The swell pedal's pot of 100 k with 68 k beside it.
const BOX: f64 = 1.0 / (1.0 / 68e3 + 1.0 / 100e3);
/// What reaches the pot's upper end, behind 56 k.
pub const PEDAL: f64 = BOX / (56e3 + BOX);

/// What four buses bring to the first amplifier: how much of each one's current, and the conductance beside it.
/// `buses`: where each drawbar is, 0 to 8, and what the closed contacts on it conduct.
pub fn footage(buses: [(usize, f64); 4]) -> ([f64; 4], f64) {
    // from ground up: at every place, what is below it acts as one current and one conductance
    let (mut beside, mut share) = (0.0, [0.0; 4]);
    for (i, ohms) in ROW.into_iter().enumerate() {
        let kept = 1.0 / (1.0 + beside * ohms);
        beside = if i == 0 { 1.0 / ohms } else { beside * kept };
        for s in &mut share { *s *= kept }
        for (s, (at, conducts)) in share.iter_mut().zip(buses) { if at == i + 1 { (*s, beside) = (1.0, beside + conducts) } }
    }
    (share, beside)
}
/// The conductances of the second row between its top, the flutes' wiper, the reeds' wiper and ground: top to flutes, top to reeds, flutes to reeds, and each to ground.
fn tones(at: [usize; 2]) -> [f64; 6] {
    // ground, eight places, two wipers: all but four of them are taken out one by one
    const N: usize = 11;
    let mut g = [[0.0f64; N]; N];
    let mut join = |a: usize, b: usize, x: f64| { g[a][b] += x; g[b][a] += x };
    for (i, ohms) in ROW.into_iter().enumerate() { join(i, i + 1, 1.0 / ohms) }
    for (i, at) in at.into_iter().enumerate() { join(9 + i, at, 1.0 / TOUCH) }
    for out in 1..8 {
        let row = g[out];
        let sum: f64 = row.iter().sum();
        for a in 0..N { for b in 0..N { if a != b && a != out && b != out { g[a][b] += row[a] * row[b] / sum } } }
        for i in 0..N { (g[out][i], g[i][out]) = (0.0, 0.0) }
    }
    [g[8][9], g[8][10], g[9][10], g[8][0], g[9][0], g[10][0]].map(|x| x.max(1e-9))
}

/// The parts that slide.
struct Moves { buses: Which, tones: [Which; 6], trimmer: Which }
fn circuit() -> (Circuit, [In; 2], [Out; 2], Moves) {
    let mut c = Circuit::default();
    let supply = c.source();
    let [pink, white, flutes, reeds, f1, f2, r1, r2, yellow, last] = std::array::from_fn(|_| c.node());
    let buses = c.swept(pink, GROUND, 1.0 / footage([(0, 0.0); 4]).1);
    let ends = [(white, flutes), (white, reeds), (flutes, reeds), (white, GROUND), (flutes, GROUND), (reeds, GROUND)];
    let row = tones([8, 8]);
    let tones = std::array::from_fn(|i| c.swept(ends[i].0, ends[i].1, 1.0 / row[i]));
    // twice the same amplifier
    for (input, output) in [(pink, white), (yellow, last)] {
        let [base, collector, fed] = std::array::from_fn(|_| c.node());
        c.capacitor(input, base, 10e-6);
        c.resistor(collector, base, 1e6);
        c.npn(base, collector, GROUND, TRANSISTOR.0, TRANSISTOR.1, TRANSISTOR.2);
        c.resistor(fed, collector, 4.7e3);
        c.resistor(supply, fed, 470.0);
        c.capacitor(fed, GROUND, 50e-6);
        c.capacitor(collector, output, 10e-6);
    }
    c.resistor(white, pink, 6.8e3);
    let trim = c.node();
    c.resistor(last, trim, TRIMMER.1);
    let trimmer = c.swept(trim, yellow, 0.5 * TRIMMER.0);
    // the flutes: three resistors with two capacitors between them
    c.resistor(flutes, f1, 10e3);
    c.capacitor(f1, GROUND, 0.05e-6);
    c.resistor(f1, f2, 10e3);
    c.capacitor(f2, GROUND, 0.05e-6);
    c.resistor(f2, yellow, 10e3);
    // the reeds: only softer
    c.resistor(reeds, r1, 10e3);
    c.resistor(r1, GROUND, 47e3);
    c.resistor(r1, r2, 10e3);
    c.resistor(r2, GROUND, 47e3);
    c.resistor(r2, yellow, 10e3);
    c.resistor(last, GROUND, 56e3 + BOX);
    (c, [In::Amps(pink), In::Volts(supply)], [Out::Volts(last, GROUND), Out::Volts(white, GROUND)], Moves { buses, tones, trimmer })
}

/// Siemens of everything that slides.
#[derive(Clone, Copy)]
struct Slid { buses: f64, tones: [f64; 6], trimmer: f64 }

pub struct Preamp {
    pub steps: Steps<1>,
    moves: Moves,
    now: Option<Slid>,
    /// Where the tone drawbars are to go, and what `tones` says for that.
    asked: [usize; 2],
    goal: [f64; 6],
    glide: f64,
}
impl Preamp {
    pub fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, moves) = circuit();
        // whatever slides lies between capacitors, so it moves none of the volts at rest
        let mut steps = Steps::at_rest(Some(preamp_code::WRITTEN), &c, &inputs, &outputs, sample_rate, &[0.0, SUPPLY_V]).expect("every node is held");
        steps.opens_at(1e-7);
        Self { steps, moves, now: None, asked: [8, 8], goal: tones([8, 8]), glide: 1.0 - (-1.0 / (0.002 * sample_rate)).exp() }
    }
    /// For each step: what is beside the first amplifier's input, from `footage`; where the flutes' and the reeds' drawbars are, 0 to 8; and the trimmer, 0 to 1.
    /// Everything gets there in some milliseconds.
    #[inline]
    pub fn slide(&mut self, buses: f64, tone: [usize; 2], trimmer: f64) {
        if tone != self.asked { (self.asked, self.goal) = (tone, tones(tone)) }
        let to = Slid { buses, tones: self.goal, trimmer: 1.0 / (TRIMMER.0 * trimmer.clamp(0.0, 1.0) + 10.0) };
        let mut moved = self.now.is_none();
        let now = self.now.get_or_insert(to);
        let k = self.glide;
        let mut go = |x: &mut f64, to: f64| {
            if *x == to { return }
            moved = true;
            *x += (to - *x) * k;
            if (to - *x).abs() < 1e-4 * to { *x = to }
        };
        go(&mut now.buses, to.buses);
        for (x, to) in now.tones.iter_mut().zip(to.tones) { go(x, to) }
        go(&mut now.trimmer, to.trimmer);
        if !moved { return }
        self.steps.size(self.moves.buses, 0, now.buses);
        for (which, x) in self.moves.tones.into_iter().zip(now.tones) { self.steps.size(which, 0, x) }
        self.steps.size(self.moves.trimmer, 0, now.trimmer);
    }
    /// Amperes from the footage drawbars; volts at the swell pedal's box.
    #[inline]
    pub fn process(&mut self, amperes: f64) -> f64 {
        self.steps.input(0, 0, amperes);
        self.steps.process();
        self.steps.output(0)[0]
    }
    /// As it is when nothing has played for long.
    pub fn clear(&mut self) {
        self.steps.reset();
        self.now = None;
    }
}

#[cfg(test)]
#[path = "preamp_tests.rs"]
mod tests;
