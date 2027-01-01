//! A flanger of the late 1970s with a very wide sweep: its chip's delay goes from 15 ms to 0.4, 37 times. Part of the delayed sound goes round again; a switch turns it over, which leaves the even
//! harmonics of a note or the odd ones; and a threshold quiets it while nothing plays. After the circuit; `notes/flange-an79.md` says which value is from where, and what is ours.
use super::*;
use crate::{bucket::{Buckets, Chip}, oversample::Raised};
use circuit::{Gate, Path};
use sweep::Sweep;

#[path = "widest_circuit.rs"]
mod circuit;
#[path = "widest_sweep.rs"]
mod sweep;

/// What the pot goes from and to, in turns a second.
pub const SPEED: [f32; 2] = [0.0405, 10.0];

pub const INFO: Info = Info {
    id: "widest",
    name: "Flanger",
    knobs: &[
        Knob { id: "threshold", name: "Threshold", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "manual", name: "Manual", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "range", name: "Range", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "speed", name: "Speed", min: SPEED[0], max: SPEED[1], default: 0.15, power: 3.0, unit: Unit::Hertz },
        Knob { id: "enhance", name: "Enhance", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        // from 0: even, odd
        Knob { id: "harmonics", name: "Harmonics", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Widest::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound, with ENHANCE all the way up at the longest delay.
pub const TAIL_S: f32 = 6.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// How long HARMONICS takes to go over. A real one clicks.
const OVER_S: f32 = 0.01;
/// How fast ENHANCE follows its knob, in hertz. RANGE and MANUAL go through the circuit's own filter, and THRESHOLD and SPEED only change how fast something goes.
const HAND_HZ: f32 = 16.0;
/// Where a row's clock has taken 3 dB of the chip's gain. Its data sheet has half a decibel at 100 kHz and 1.4 at 200, where it ends and which this fits; the pedal goes on to 650 kHz, and there it is a guess.
const GAIN_HZ: f64 = 324e3;

/// What of the sound the chip still passes, at the clock of both its rows.
fn passes(clock: f64) -> f32 {
    (1.0 / (1.0 + (0.5 * clock / GAIN_HZ).powi(2)).sqrt()) as f32
}

struct Widest {
    raised: Raised,
    path: Path,
    gate: Gate,
    /// Whether the threshold's circuit runs as fast as the sound's: at the host's rate it does, unless that is so slow that the loudest noise loses it.
    quick: bool,
    sweep: Sweep,
    chip: Buckets<2>,
    /// How many of the chip's samples are in one of the host's.
    times: usize,
    /// What the first op-amp gave last, for the threshold.
    first: [f64; 2],
    /// ENHANCE's wiper and HARMONICS' contact on their way.
    at: Option<[f32; 2]>,
    glide: f32,
    over: f32,
}
impl Widest {
    fn new(sr: f32) -> Self {
        let (raised, quick) = (Raised::new(sr, 3), sr < 40e3);
        Self {
            path: Path::new(raised.hertz()), gate: Gate::new(if quick { raised.hertz() } else { sr as f64 }), quick, sweep: Sweep::new(sr as f64), chip: Buckets::new(&Chip::MN3010, raised.hertz()), times: (raised.hertz() / sr as f64).round() as usize, raised,
            first: [0.0; 2], at: None, glide: pole(HAND_HZ, sr), over: 1.0 / (OVER_S * sr),
        }
    }
}

impl Effect for Widest {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let share = |x: f32| x.clamp(0.0, 1.0);
        let (enhance, even) = (share(v[4]), if v[5] < 0.5 { 1.0 } else { 0.0 });
        self.gate.turn(share(v[0]) as f64);
        for (l, r) in left.iter_mut().zip(right) {
            let was = self.at;
            let [e, s] = was.unwrap_or([enhance, even]);
            // at its goal it stays there, and the circuit has nothing to work out anew
            let near = |x: f32, to: f32| if (x - to).abs() < 1e-5 { to } else { x };
            let now = [near(e + (enhance - e) * self.glide, enhance), s + (even - s).clamp(-self.over, self.over)];
            if was != Some(now) {
                self.at = Some(now);
                self.path.turn(now[0] as f64, now[1] as f64);
            }
            if !self.quick { self.path.gate(self.gate.process(self.first)) }
            let clock = self.sweep.step(v[3] as f64, share(v[1]) as f64, share(v[2]) as f64);
            let passes = passes(clock);
            let (path, gate, chip, first, quick) = (&mut self.path, &mut self.gate, &mut self.chip, &mut self.first, self.quick);
            [*l, *r] = self.raised.through([*l, *r].map(|x| x.clamp(-MOST, MOST)), |x| {
                if quick { path.gate(gate.process(*first)) }
                let wet = chip.out(clock).map(|y| (y * passes) as f64);
                let [out, into, loud] = path.process(x.map(|x| (x * FULL_V) as f64), wet);
                chip.put(into.map(|x| x as f32));
                *first = loud;
                out.map(|y| y as f32 / FULL_V)
            });
        }
    }
    /// The sweep goes on, and the chip's clock with it. When a rest begins and ends is up to the host's blocks, and where the clock then stands mustn't be.
    fn rest(&mut self, v: &[f32], samples: usize) {
        for _ in 0..samples {
            let clock = self.sweep.step(v[3] as f64, v[1].clamp(0.0, 1.0) as f64, v[2].clamp(0.0, 1.0) as f64);
            for _ in 0..self.times { self.chip.idle(clock) }
        }
    }
    /// The chip begins empty. The circuits are left as they were, as the capacitor at the four diodes keeps its charge for long after a loud sound. The knobs moved on, and are there when the next note comes.
    fn wake(&mut self) {
        self.chip.clear();
        self.at = None;
    }
    /// The mixer is part of the circuit.
    fn levels(&self, _: &[f32]) -> [f32; 2] { [0.0, 1.0] }
    /// Until the threshold has shut: a rest leaves it where it is.
    fn gap_s(&self, _: &[f32]) -> f32 { 1.0 }
    fn clear(&mut self) {
        self.raised.clear();
        self.path.clear();
        self.gate.clear();
        self.chip.renew();
        self.sweep.clear();
        (self.first, self.at) = ([0.0; 2], None);
    }
}

#[cfg(test)]
#[path = "widest_tests.rs"]
mod tests;
