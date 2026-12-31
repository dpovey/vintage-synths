//! A leveling amplifier of the mid 1960s: a glowing panel beside a light sensor turns the sound down, a side chain of three valves drives the panel, and four
//! more make up the level. After the circuit, solved part by part; `notes/comp-te65.md` says which value is from where, and what is ours.
//!
//! What goes in reaches the sensor through one resistor, so the sensor's ohms are the whole of the leveling. The side chain hears the sound behind it, after it was
//! turned down: a loop, which goes round once in a sample of the host's.
use super::*;
use crate::{glow::{Glow, Sensor}, oversample::Doubled, vu::Needle};
use circuit::{EMPHASIS, POT, Path, TRIMMER, TURNS};

#[path = "leveler_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "leveler",
    name: "Leveling Amplifier",
    knobs: &[
        Knob { id: "reduction", name: "Peak Reduction", min: 0.0, max: 1.0, default: 0.25, power: 1.0, unit: Unit::Share },
        Knob { id: "gain", name: "Gain", min: 0.0, max: 1.0, default: 0.25, power: 1.0, unit: Unit::Share },
        Knob { id: "limit", name: "Limit", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "emphasis", name: "Emphasis", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Share },
        Knob { id: "link", name: "Link", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
        Knob { id: "meter", name: "Meter", min: 0.0, max: 2.0, default: 1.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Leveler::new(sr)),
};
/// Until the sensor has forgotten the light so far that nobody hears it.
pub const TAIL_S: f32 = 20.0;

/// The peak of a sine at digital full scale, as a studio's converters are often set: +4 dBu, the usual level, is at -18 dB.
const FULL_V: f64 = 13.8;
/// Nothing louder goes in.
const MOST: f32 = 10.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
/// The input transformer: 600 Ohm to 60 kOhm.
const STEP_UP: f64 = 10.0;
/// R6, between it and the sensor.
const SERIES: f64 = 1.0 / 68e3;
/// R7, between the side chain's tap and the sensor: in the way for LIMIT, bridged for COMPRESS.
const TAP: f64 = 2.7e3;
/// Volts that a VU meter shows as 0 when it is set for +4 dBm.
const ZERO_VU: f64 = 1.228;

/// GAIN's and PEAK REDUCTION's pots. The second as the recorded unit's behaves: about the same number of dB for each mark, 7 % left in the middle. The drawing has
/// the same part for both.
fn taper(x: f32) -> f32 {
    const TOP: f32 = 200.0;
    (TOP.powf(x) - 1.0) / (TOP - 1.0)
}
/// The resistors round the sensor: what the side chain and what the amplifier get of a volt behind the transformer.
fn divided(sensor: f64, tap: f64) -> [f64; 2] {
    let below = sensor + 1.0 / POT;
    let share = 1.0 / (1.0 + tap * below);
    let side = SERIES / (SERIES + 1.0 / POT + below * share);
    [side, side * share]
}

struct Leveler {
    /// Volts at digital full scale.
    full: f64,
    /// R7, from the side chain's tap to the sensor.
    tap: f64,
    /// To twice the host's rate and back, unless that is high already.
    rate: Option<[Doubled; 2]>,
    amplifier: Path,
    chain: Path,
    glows: [Glow; 2],
    cells: [Sensor; 2],
    /// Seconds of a sample of the host's.
    step: f32,
    /// Reduction, gain, limit, emphasis and link on their way to where the knobs are.
    hands: Option<[f32; 5]>,
    glide: f32,
    needle: Needle,
    reduction: f32,
}
impl Leveler {
    fn new(sr: f32) -> Self {
        Self::with(sr, TRIMMER, FULL_V)
    }
    /// With C4 somewhere else, and another peak for digital full scale: as a recorded unit may have had it.
    fn with(sr: f32, trimmer: f64, full: f64) -> Self {
        let twice = sr < 80e3;
        let rate = sr as f64 * if twice { 2.0 } else { 1.0 };
        Self {
            rate: twice.then(Default::default), full, tap: TAP, amplifier: Path::trimmed(trimmer, rate), chain: Path::chain(rate), glows: [Glow::new(rate); 2], cells: [Sensor::dark(); 2], step: 1.0 / sr,
            hands: None, glide: pole(HAND_HZ, sr), needle: Needle::new(sr), reduction: 0.0,
        }
    }
}

impl Effect for Leveler {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to: [f32; 5] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        let (shown, full, tap) = (v[5].round(), self.full, self.tap);
        let dark = divided(0.0, 0.0)[1];
        let mut fresh = self.hands.is_none();
        let hands = self.hands.get_or_insert(to);
        for (l, r) in left.iter_mut().zip(right) {
            if fresh || *hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                let up = taper(hands[1]) as f64;
                self.amplifier.ohms(POT * up * (1.0 - up));
                self.chain.ohms(EMPHASIS * hands[3] as f64);
                fresh = false;
            }
            let (peak, up, link) = (taper(hands[0]) as f64, taper(hands[1]) as f64, 0.5 * hands[4] as f64);
            let x = [&*l, &*r].map(|x| if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 });
            // the sensors hold still for a sample of the host's
            let shares: [[f64; 2]; 2] = std::array::from_fn(|i| divided(self.cells[i].siemens() as f64, tap * hands[2] as f64));
            let mut light = [0.0f32; 2];
            let (amplifier, chain, glows) = (&mut self.amplifier, &mut self.chain, &mut self.glows);
            let mut play = |x: [f32; 2], light: &mut [f32; 2], steps: f32| {
                let volts = x.map(|x| x as f64 * full * STEP_UP);
                let side: [f64; 2] = std::array::from_fn(|i| volts[i] * shares[i][0] * peak);
                // two units with their stereo terminals joined: each second stage gets the mean of both first ones
                let panel = chain.process([side[0] + (side[1] - side[0]) * link, side[1] + (side[0] - side[1]) * link]);
                for ((light, glow), v) in light.iter_mut().zip(&mut *glows).zip(panel) { *light += glow.light(v as f32) / steps }
                amplifier.process(std::array::from_fn(|i| volts[i] * shares[i][1] * up)).map(|y| (y / (TURNS * full)) as f32)
            };
            let y = match &mut self.rate {
                Some([a, b]) => {
                    let (p, q) = (a.up(x[0]), b.up(x[1]));
                    let first = play([p[0], q[0]], &mut light, 2.0);
                    let second = play([p[1], q[1]], &mut light, 2.0);
                    [a.down([first[0], second[0]]), b.down([first[1], second[1]])]
                }
                None => play(x, &mut light, 1.0),
            };
            for (cell, light) in self.cells.iter_mut().zip(light) { cell.step(light, self.step) }
            [*l, *r] = y;
            // the more it turns down, the further the needle falls from 0
            let loud = y[0].abs().max(y[1].abs()) as f64 * full / ZERO_VU;
            let least = shares[0][1].min(shares[1][1]) / dark;
            self.needle.step(if shown < 0.5 { loud as f32 * Needle::SINE } else if shown < 1.5 { least as f32 } else { loud as f32 * Needle::SINE * 0.501 });
            self.reduction = least as f32;
        }
    }
    fn wake(&mut self) {
        self.hands = None;
    }
    /// It replaces the dry sound.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        TAIL_S
    }
    fn clear(&mut self) {
        if let Some(rate) = &mut self.rate { for r in rate { r.clear() } }
        self.amplifier.clear();
        self.chain.clear();
        for g in &mut self.glows { g.clear() }
        self.cells = [Sensor::dark(); 2];
        (self.hands, self.reduction) = (None, 1.0);
        self.needle.clear();
    }
    fn reduction(&self) -> f32 {
        (-20.0 * self.reduction.max(1e-6).log10()).max(0.0)
    }
    fn needle(&self) -> f32 {
        self.needle.shown()
    }
}

#[cfg(test)]
#[path = "leveler_tests.rs"]
mod tests;
