//! A phaser of 1968 that throbs: four stages whose capacitors are far from alike, all moved by one light bulb. After the circuit and the
//! measurements of one unit that were published in 2019; `notes/phase-se68.md` says which value is from where, and what is ours.
//!
//! A stage adds what comes through a capacitor to what comes through a light sensor, upside down. The two aren't quite as loud as each other, and
//! another capacitor in series with the sensor keeps the bass back. So it isn't the pure turn of phase it looks like: the treble gets louder as the
//! lamp dims, and that is half of the throb.
use super::*;
use crate::lamp::{Cell, Lamp, Sensor};
use crate::oversample::Doubled;
use oscillator::Oscillator;
use circuit::{Path, SERIES, THROUGH};

#[path = "throb_circuit.rs"]
mod circuit;
#[path = "throb_oscillator.rs"]
mod oscillator;

/// The fastest was measured, and is where the circuit's pedal ends at full intensity. At its other end the circuit goes at 0.84.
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
/// How long the circuit takes to come to rest: 100 dB down after full scale, and far enough after a sound that was too loud, which moves the preamplifier's bias.
pub const TAIL_S: f32 = 6.0;
/// The volume at which a sound whose two halves are in step is as loud as it came: an assumption, with room to turn it up.
const EVEN: f32 = 0.75;

/// The light sensor of each stage.
const CELLS: [Cell; 4] = [
    Cell { gain: 9.284e6, loss: 31.72, dark: 0.2865, least: 2284.0 },
    Cell { gain: 2.178e7, loss: 11.23, dark: 0.05668, least: 2673.0 },
    Cell { gain: 8.120e7, loss: 47.23, dark: 0.1667, least: 3273.0 },
    Cell { gain: 7.186e7, loss: 22.02, dark: 0.009899, least: 2965.0 },
];

/// The end of the intensity knob's travel where nothing moves yet: up to 1.9 on its scale of 10.
const DEAD: f32 = 0.1872;

/// The oscillator, the lamp and the four sensors.
pub(super) struct Light {
    oscillator: Oscillator,
    lamp: Lamp,
    sensors: [Sensor; 4],
    seconds: f32,
}
impl Light {
    /// For steps of so many seconds, a third of a millisecond or so.
    pub(super) fn new(seconds: f32) -> Self {
        let mut it = Self { oscillator: Oscillator::new(1.0 / seconds as f64), lamp: Lamp::steady(0.02), sensors: [Sensor::steady(CELLS[0], 0.0); 4], seconds };
        it.sensors = CELLS.map(|c| Sensor::steady(c, it.lamp.light()));
        for _ in 0..(1.0 / seconds) as usize { it.step(INFO.knobs[0].default, INFO.knobs[1].default, false) }
        it
    }
    pub(super) fn step(&mut self, speed: f32, intensity: f32, cancel: bool) {
        let amps = self.oscillator.step(speed, ((intensity - DEAD) / (1.0 - DEAD)).max(0.0), cancel, self.lamp.ohms());
        self.lamp.step(amps, self.seconds);
        let light = self.lamp.light();
        for s in &mut self.sensors { s.step(light, self.seconds) }
    }
    pub(super) fn ohms(&self) -> [f32; 4] {
        self.sensors.map(|s| s.ohms())
    }
    /// As `from` is, without taking memory.
    fn take_over(&mut self, from: &Self) {
        self.oscillator.take_over(&from.oscillator);
        (self.lamp, self.sensors) = (from.lamp, from.sensors);
    }
}

/// What digital full scale is at the jack: about where the stages run out of volts, and as much as a loud pickup gives. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;

struct Throb {
    rate: [Doubled; 2],
    path: Path,
    light: Light,
    /// As it was made.
    started: Light,
    /// What each sensor and its resistor conduct, and what is added to it each sample until the light moves on.
    siemens: [f64; 4],
    slope: [f64; 4],
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    /// The intensity, the volume and the switch as they glide.
    set: Option<[f32; 3]>,
    glide: f32,
}
impl Throb {
    fn new(sr: f32) -> Self {
        let every = (sr / 3000.0).round().max(1.0) as usize;
        let [light, started] = [0; 2].map(|_| Light::new(every as f32 / sr));
        Self {
            rate: Default::default(), path: Path::new(2.0 * sr as f64), siemens: Self::conducted(light.ohms()), light, started, slope: [0.0; 4],
            left: 0, every, set: None, glide: pole(16.0, sr),
        }
    }
    /// Moves the light on by so many samples, no more than are left until its next step.
    #[inline]
    fn turn(&mut self, v: &[f32], intensity: f32, samples: usize) {
        if self.left == 0 {
            self.light.step(v[0], intensity, v[4] > 0.5);
            let to = Self::conducted(self.light.ohms());
            self.slope = std::array::from_fn(|i| (to[i] - self.siemens[i]) / self.every as f64);
            self.left = self.every;
        }
        self.left -= samples;
        for (c, s) in self.siemens.iter_mut().zip(self.slope) { *c += s * samples as f64 }
    }
    fn conducted(ohms: [f32; 4]) -> [f64; 4] {
        ohms.map(|r| 1.0 / (r as f64 + SERIES))
    }
}

impl Effect for Throb {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        const BACK: f32 = 1.0 / (FULL_V * THROUGH as f32 * EVEN);
        let goal = [v[1], v[2], if v[3] < 0.5 { 0.0 } else { 1.0 }];
        let mut set = self.set.unwrap_or(goal);
        for (l, r) in left.iter_mut().zip(right) {
            for (now, goal) in set.iter_mut().zip(goal) { *now += (goal - *now) * self.glide }
            let [intensity, volume, vibrato] = set;
            self.turn(v, intensity, 1);
            self.path.sensors(self.siemens);
            self.path.switch(vibrato as f64);
            // both sides are in the same light, so the picture stays where it was
            let [a, b] = [(&*l, 0), (&*r, 1)].map(|(x, i)| self.rate[i].up(if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 }));
            let mut out = [[0.0; 2]; 2];
            for k in 0..2 {
                let [c, v] = self.path.process([a[k], b[k]].map(|x| (x * FULL_V) as f64));
                for i in 0..2 { out[i][k] = ((1.0 - vibrato) * c[i] as f32 + vibrato * v[i] as f32) * volume * BACK }
            }
            (*l, *r) = (self.rate[0].down(out[0]), self.rate[1].down(out[1]));
        }
        self.set = Some(set);
    }
    fn rest(&mut self, v: &[f32], mut samples: usize) {
        // the knobs are where they are by the time there is sound again
        self.set = None;
        while samples > 0 {
            let some = samples.min(if self.left == 0 { self.every } else { self.left });
            self.turn(v, v[1], some);
            samples -= some;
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
        for r in &mut self.rate { r.clear() }
        self.path.clear();
        self.light.take_over(&self.started);
        (self.siemens, self.slope, self.left, self.set) = (Self::conducted(self.light.ohms()), [0.0; 4], 0, None);
    }
}

#[cfg(test)]
#[path = "throb_tests.rs"]
mod tests;
