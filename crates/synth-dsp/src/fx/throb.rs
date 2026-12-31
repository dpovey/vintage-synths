//! A phaser of 1968 that throbs: four stages whose capacitors are far from alike, all moved by one light bulb. After the circuit and the
//! measurements of one unit that were published in 2019; `notes/phase-se68.md` says which value is from where, and what is ours.
//!
//! A stage adds what comes through a capacitor to what comes through a light sensor, upside down. The two aren't quite as loud as each other, and
//! another capacitor in series with the sensor keeps the bass back. So it isn't the pure turn of phase it looks like: the treble gets louder as the
//! lamp dims, and that is half of the throb.
use super::*;
use crate::lamp::{Cell, Lamp, Sensor};
use crate::oversample::Doubled;
use circuit::{Path, SERIES, THROUGH};

#[path = "throb_circuit.rs"]
mod circuit;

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
/// How long the circuit takes to come to rest: 100 dB down after full scale, and far enough after a sound that was too loud, which moves the preamplifier's bias.
pub const TAIL_S: f32 = 6.0;
/// The volume at which a sound whose two halves are in step is as loud as it came: an assumption, with room to turn it up.
const EVEN: f32 = 0.75;

/// The light sensor of each stage.
const CELLS: [Cell; 4] = [
    Cell { gain: 6.365e5, loss: 19.50, dark: 0.2495, least: 2770.0 },
    Cell { gain: 2.043e6, loss: 10.96, dark: 0.2080, least: 1620.0 },
    Cell { gain: 1.972e6, loss: 12.68, dark: 0.1171, least: 1670.0 },
    Cell { gain: 3.081e6, loss: 11.82, dark: 0.0599, least: 1720.0 },
];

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
        Self { turn: 0.0, lamp, sensors: CELLS.map(|c| Sensor::steady(c, lamp.light())) }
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

/// What digital full scale is at the jack: about where the stages run out of volts, and as much as a loud pickup gives. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;

struct Throb {
    rate: [Doubled; 2],
    path: Path,
    light: Light,
    /// What each sensor and its resistor conduct, and what is added to it each sample until the light moves on.
    siemens: [f64; 4],
    slope: [f64; 4],
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    /// The intensity, the volume and the switch as they glide.
    set: Option<[f32; 3]>,
    glide: f32,
    sr: f32,
}
impl Throb {
    fn new(sr: f32) -> Self {
        let light = Light::new();
        Self {
            rate: Default::default(), path: Path::new(2.0 * sr as f64), siemens: Self::conducted(light.ohms()), light, slope: [0.0; 4],
            left: 0, every: (sr / 3000.0).round().max(1.0) as usize, set: None, glide: pole(16.0, sr), sr,
        }
    }
    fn conducted(ohms: [f32; 4]) -> [f64; 4] {
        ohms.map(|r| 1.0 / (r as f64 + SERIES))
    }
}

impl Effect for Throb {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        const BACK: f32 = 1.0 / (FULL_V * THROUGH as f32 * EVEN);
        let goal = [v[1], v[2], if v[3] < 0.5 { 0.0 } else { 1.0 }];
        let set = self.set.get_or_insert(goal);
        for (l, r) in left.iter_mut().zip(right) {
            for (now, goal) in set.iter_mut().zip(goal) { *now += (goal - *now) * self.glide }
            let [intensity, volume, vibrato] = *set;
            if self.left == 0 {
                self.light.step(v[0], intensity, v[4] > 0.5, self.every as f32 / self.sr);
                let to = Self::conducted(self.light.ohms());
                self.slope = std::array::from_fn(|i| (to[i] - self.siemens[i]) / self.every as f64);
                self.left = self.every;
            }
            self.left -= 1;
            for (c, s) in self.siemens.iter_mut().zip(self.slope) { *c += s }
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
        self.light = Light::new();
        (self.siemens, self.slope, self.left, self.set) = (Self::conducted(self.light.ohms()), [0.0; 4], 0, None);
    }
}

#[cfg(test)]
#[path = "throb_tests.rs"]
mod tests;
