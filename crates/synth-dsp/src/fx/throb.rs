//! A phaser of 1968 that throbs: four stages whose capacitors are far from alike, all moved by one light bulb. After the circuit and the
//! measurements of one unit that were published in 2019; `notes/phase-se68.md` says which value is from where, and what is ours.
//!
//! A stage adds what comes through a capacitor to what comes through a light sensor, upside down. The two aren't quite as loud as each other, and
//! another capacitor in series with the sensor keeps the bass back. So it isn't the pure turn of phase it looks like: the treble gets louder as the
//! lamp dims, and that is half of the throb.
use super::*;
use crate::lamp::{Cell, Lamp, Sensor};
use crate::oversample::Doubled;

/// The slowest is calculated from the oscillator's parts, the fastest was measured.
pub const SPEED: [f32; 2] = [0.87, 7.6];

pub const INFO: Info = Info {
    id: "throb",
    name: "Throb",
    knobs: &[
        Knob { id: "speed", name: "Speed", min: SPEED[0], max: SPEED[1], default: 1.9, power: 2.0, unit: Unit::Hertz },
        Knob { id: "intensity", name: "Intensity", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
        Knob { id: "volume", name: "Volume", min: 0.0, max: 1.0, default: EVEN, power: 1.0, unit: Unit::Share },
        Knob { id: "vibrato", name: "Vibrato", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "cancel", name: "Cancel", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Throb::new(sr)),
};
/// With the lamp off, the second stage's capacitor takes this long to let go of what it holds.
pub const TAIL_S: f32 = 1.0;
/// The volume at which a sound whose two halves are in step is as loud as it came. The preamplifier makes it 4 times as loud, the mixer a third of that.
const EVEN: f32 = 0.75;

/// Dry and wet, for a sound that is as loud in both: 100 k from each into the 100 k of the volume knob, or the wet alone through 47 k with 220 k to ground.
const CHORUS: [f32; 2] = [0.5, 0.5];
const VIBRATO: [f32; 2] = [0.0, 0.891];

struct Stage {
    farads: f32,
    /// How loud the side through the sensor is, and the side through the capacitor.
    sides: [f32; 2],
    cell: Cell,
}
/// In series with each sensor.
const FARADS: f32 = 1e-6;
const OHMS: f32 = 4.7e3;
const STAGES: [Stage; 4] = [
    Stage { farads: 0.015e-6, sides: [1.01, 1.11], cell: Cell { gain: 6.365e5, loss: 19.50, dark: 0.2495, least: 2770.0 } },
    Stage { farads: 0.22e-6, sides: [0.98, 1.09], cell: Cell { gain: 2.043e6, loss: 10.96, dark: 0.2080, least: 1620.0 } },
    Stage { farads: 470e-12, sides: [0.97, 1.10], cell: Cell { gain: 1.972e6, loss: 12.68, dark: 0.1171, least: 1670.0 } },
    Stage { farads: 0.0047e-6, sides: [0.95, 1.09], cell: Cell { gain: 3.081e6, loss: 11.82, dark: 0.0599, least: 1720.0 } },
];
impl Stage {
    /// Its corner in radians a second, with the sensor at this resistance.
    fn corner(&self, ohms: f32) -> f32 {
        (FARADS + self.farads) / ((ohms + OHMS) * FARADS * self.farads)
    }
    /// How much of the low-passed input it adds to the input turned upside down.
    fn low(&self) -> f32 {
        (self.sides[0] + self.sides[1]) * FARADS / (FARADS + self.farads)
    }
}

/// The lamp's transistor: volts across its resistor at rest, that resistor, and the supply that the lamp hangs from.
const REST_V: f32 = 3.19;
const EMITTER: f32 = 150.0;
const SUPPLY_V: f32 = 21.0;
/// What the oscillator adds to those volts at the fastest speed and full intensity, as a peak.
const SWING_V: f32 = 2.598;
/// It gets stronger with its speed, as 1 - exp(-speed / this): at the slowest it has 57 % of its strength.
const RISE_HZ: f32 = 1.029;
/// Two capacitors on the way to the lamp keep slow movements back, below these corners.
const COUPLING_HZ: [f32; 2] = [0.3, 0.4];
/// The end of the intensity knob's travel where nothing moves yet: up to 1.8 on its scale of 10.
const DEAD: f32 = 0.1794;
/// The intensity knob is 50 k, and works into 37.
const LOAD: f32 = 50.0 / 37.0;

/// How far the lamp's volts swing.
fn swing(speed: f32, intensity: f32) -> f32 {
    let strength = |hz: f32| 1.0 - (-hz / RISE_HZ).exp();
    let kept: f32 = COUPLING_HZ.iter().map(|c| speed / speed.hypot(*c)).product();
    let k = ((intensity - DEAD) / (1.0 - DEAD)).max(0.0);
    SWING_V * strength(speed) / strength(SPEED[1]) * kept * k / (1.0 + k * (1.0 - k) * LOAD)
}

/// The oscillator, the lamp and the four sensors.
#[derive(Clone)]
pub(super) struct Light {
    turn: f32,
    lamp: Lamp,
    sensors: [Sensor; 4],
}
impl Light {
    pub(super) fn new() -> Self {
        let lamp = Lamp::steady(REST_V / EMITTER);
        Self { turn: 0.0, lamp, sensors: STAGES.map(|s| Sensor::steady(s.cell, lamp.light())) }
    }
    pub(super) fn step(&mut self, speed: f32, intensity: f32, cancel: bool, seconds: f32) {
        self.turn = (self.turn + speed * seconds).fract();
        let volts = REST_V + swing(speed, intensity) * (std::f32::consts::TAU * self.turn).sin();
        let most = SUPPLY_V / (self.lamp.ohms() + EMITTER);
        let amps = if cancel { 0.0 } else { (volts / EMITTER).clamp(0.0, most) };
        self.lamp.step(amps, seconds);
        let light = self.lamp.light();
        for s in &mut self.sensors { s.step(light, seconds) }
    }
    pub(super) fn ohms(&self) -> [f32; 4] {
        self.sensors.map(|s| s.ohms())
    }
}

/// Each stage's transistors clip, one side sooner. The paper used this curve; its settings are ours, and so is that full scale is where the original has run out of volts.
const BEND: f32 = 0.7;
const LEAN: f32 = 0.15;
#[inline]
fn curve(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}
/// What clipping adds to a sound: nothing for a soft one.
#[inline]
fn clipped(x: f32) -> f32 {
    // `curve` at LEAN, and one over its slope there
    const AT: f32 = LEAN * (27.0 + LEAN * LEAN) / (27.0 + 9.0 * LEAN * LEAN);
    const BACK: f32 = (27.0 + 9.0 * LEAN * LEAN) * (27.0 + 9.0 * LEAN * LEAN) / (729.0 - 162.0 * LEAN * LEAN + 9.0 * LEAN * LEAN * LEAN * LEAN) / BEND;
    (curve(BEND * x + LEAN) - AT) * BACK - x
}

#[derive(Clone, Default)]
struct Side {
    rate: Doubled,
    /// What each stage's capacitors hold, and the offset that its clipping makes.
    held: [f32; 4],
    offset: [f32; 4],
}

struct Throb {
    side: [Side; 2],
    light: Light,
    /// Each stage's corner as the double rate's filters want it, and what is added to it each sample until the light moves on.
    corner: [f32; 4],
    slope: [f32; 4],
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    low: [f32; 4],
    /// The intensity and the mixer's gains as they glide.
    set: Option<[f32; 3]>,
    glide: f32,
    settle: f32,
    sr: f32,
}
impl Throb {
    fn new(sr: f32) -> Self {
        let light = Light::new();
        let corner = Self::corners(&light, sr);
        Self {
            side: Default::default(), light, corner, slope: [0.0; 4], left: 0, every: (sr / 3000.0).round().max(1.0) as usize, low: STAGES.map(|s| s.low()),
            set: None, glide: pole(16.0, sr), settle: pole(5.0, 2.0 * sr), sr,
        }
    }
    fn corners(light: &Light, sr: f32) -> [f32; 4] {
        let ohms = light.ohms();
        std::array::from_fn(|i| STAGES[i].corner(ohms[i]) / (4.0 * sr))
    }
}

impl Effect for Throb {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let mix = if v[3] < 0.5 { CHORUS } else { VIBRATO };
        let goal = [v[1], mix[0] * v[2] / EVEN, mix[1] * v[2] / EVEN];
        let set = self.set.get_or_insert(goal);
        for (l, r) in left.iter_mut().zip(right) {
            for (now, goal) in set.iter_mut().zip(goal) { *now += (goal - *now) * self.glide }
            let [intensity, dry, wet] = *set;
            if self.left == 0 {
                self.light.step(v[0], intensity, v[4] > 0.5, self.every as f32 / self.sr);
                let to = Self::corners(&self.light, self.sr);
                self.slope = std::array::from_fn(|i| (to[i] - self.corner[i]) / self.every as f32);
                self.left = self.every;
            }
            self.left -= 1;
            for (c, s) in self.corner.iter_mut().zip(self.slope) { *c += s }
            let g = self.corner.map(|c| c / (1.0 + c));
            // both sides are in the same light, so the picture stays where it was
            for (io, side) in [l, r].into_iter().zip(&mut self.side) {
                let two = side.rate.up(*io).map(|x| {
                    let mut y = x;
                    for i in 0..4 {
                        // only what the clipping adds loses its offset: a filter in the sound's way would turn the bass
                        let added = clipped(y);
                        side.offset[i] += (added - side.offset[i]) * self.settle;
                        y += added - side.offset[i];
                        let step = (y - side.held[i]) * g[i];
                        let low = side.held[i] + step;
                        side.held[i] = low + step;
                        y = self.low[i] * low - STAGES[i].sides[1] * y;
                    }
                    dry * x + wet * y
                });
                *io = side.rate.down(two);
            }
        }
    }
    /// The mixer is part of it, and the dry sound has to go through the same filters as the wet.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        for s in &mut self.side {
            s.rate.clear();
            (s.held, s.offset) = ([0.0; 4], [0.0; 4]);
        }
        self.light = Light::new();
        (self.corner, self.slope, self.left, self.set) = (Self::corners(&self.light, self.sr), [0.0; 4], 0, None);
    }
}

#[cfg(test)]
#[path = "throb_tests.rs"]
mod tests;
