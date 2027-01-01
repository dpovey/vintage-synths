//! A phaser of 1974 in a small orange box: four alike stages whose transistors are swept by a slow oscillator of one chip. After the circuit, solved part by part;
//! `notes/phase-mx74.md` says which value is from where, and what is ours.
//!
//! A stage passes every pitch as loud as it came, and turns the high ones over. Mixed with the sound as it came, four of them cancel two pitches, which move up and
//! down together. The later version feeds the last stage back to the second: one notch is then narrow and the other shallow, with a peak between them.
use super::*;
use crate::oversample::Doubled;
use circuit::Path;
use oscillator::Oscillator;

#[path = "ninety_circuit.rs"]
pub(super) mod circuit;
#[path = "ninety_oscillator.rs"]
pub(super) mod oscillator;

pub(super) const SUPPLY_V: f64 = 9.0;
/// Half the supply, as two builders measured it; and how much its zener diode gives way.
const HALF_V: f64 = 4.32;
const ZENER_OHMS: f64 = 443.0;
/// What the mixer takes of half the supply, so that it is `HALF_V` with it, as it was where it was measured.
const LOAD_A: f64 = 38.2e-6;

/// What the later version's pot goes from and to; and where the older one's stops.
pub const SPEED: [f32; 2] = [0.134, 10.07];
pub const OLDER_FASTEST: f32 = 5.42;

pub const INFO: Info = Info {
    id: "ninety",
    name: "Phase",
    knobs: &[
        Knob { id: "speed", name: "Speed", min: SPEED[0], max: SPEED[1], default: 0.6, power: 3.0, unit: Unit::Hertz },
        Knob { id: "version", name: "Version", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Ninety::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
pub(super) const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;

pub(super) struct Ninety {
    rate: [Doubled; 2],
    pub(super) path: Path,
    /// The speed it starts with.
    usual: f32,
    oscillator: Oscillator,
    /// As it was made.
    started: Oscillator,
    /// The oscillator's volts, and what is added to them each sample until it moves on.
    volts: f64,
    slope: f64,
    /// The gates' volts above half the supply by the oscillator's own circuit, and whether the sound path's have yet to follow, as it wasn't worked out.
    gates: f64,
    rested: bool,
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    /// The version, as its switch goes over.
    block: Option<f32>,
    glide: f32,
    /// Samples since the last that wasn't silent, and how much of what the circuit then still says is let out: the sweep itself comes through at -85 dB or less, and would keep it
    /// from ever resting.
    silent: usize,
    open: f32,
    tail: usize,
}
impl Ninety {
    fn new(sr: f32) -> Self {
        Self::of(sr, INFO.knobs[0].default, |rate, hz| Oscillator::new(rate, hz), Path::new)
    }
    /// Moves the sweep on by so many samples, no more than are left until the oscillator's next step.
    #[inline]
    fn turn(&mut self, hz: f32, block: f32, samples: usize) {
        if self.left == 0 {
            let [volts, gates] = self.oscillator.step(hz, block);
            (self.slope, self.gates, self.left) = ((volts - self.volts) / self.every as f64, gates, self.every);
        }
        self.left -= samples;
        self.volts += self.slope * samples as f64;
    }
    /// Another pedal of this kind, by its oscillator, which is made for so many steps a second and a speed, and its sound path, which gets the trimmer's and the oscillator's volts.
    pub(super) fn of(sr: f32, usual: f32, oscillator: impl Fn(f64, f32) -> Oscillator, path: impl Fn([f64; 2], f64) -> Path) -> Self {
        let every = (sr / 3000.0).round().max(1.0) as usize;
        let [mut oscillator, mut started] = [0; 2].map(|_| oscillator((sr / every as f32) as f64, usual));
        started.take_over(&oscillator);
        let volts = oscillator.step(usual, 1.0)[0];
        oscillator.take_over(&started);
        Self { rate: Default::default(), path: path([oscillator.wiper(), volts], 2.0 * sr as f64), usual, oscillator, started, volts, slope: 0.0, gates: 0.0, rested: false, left: 0, every, block: None, glide: pole(16.0, sr), silent: 0, open: 1.0, tail: (TAIL_S * sr) as usize }
    }
}

/// 0 for the older version, 1 for the later. A pedal without the switch has nothing that holds its speed back either.
fn version(v: &[f32]) -> f32 {
    if v.get(1).is_some_and(|x| *x < 0.5) { 0.0 } else { 1.0 }
}

impl Effect for Ninety {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to = version(v);
        for (l, r) in left.iter_mut().zip(right) {
            if self.block != Some(to) {
                let mut now = self.block.unwrap_or(to);
                now += (to - now) * self.glide;
                if (to - now).abs() < 1e-4 { now = to }
                self.block = Some(now);
                self.path.version(now as f64);
            }
            self.turn(v[0], self.block.unwrap_or(to), 1);
            self.path.sweep(self.oscillator.wiper(), self.volts);
            let [a, b] = [(&*l, 0), (&*r, 1)].map(|(x, i)| self.rate[i].up(if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 }));
            let mut out = [[0.0; 2]; 2];
            for k in 0..2 {
                let y = self.path.process([a[k], b[k]].map(|x| (x * FULL_V) as f64));
                for i in 0..2 { out[i][k] = y[i] as f32 / FULL_V }
            }
            if l.abs().max(r.abs()) < HUSH { self.silent += 1 } else { (self.silent, self.open) = (0, 1.0) }
            if self.silent > self.tail { self.open = (self.open - 1e-3).max(0.0) }
            (*l, *r) = (self.rate[0].down(out[0]) * self.open, self.rate[1].down(out[1]) * self.open);
        }
    }
    fn rest(&mut self, v: &[f32], mut samples: usize) {
        // the switch is over by the time there is sound again
        (self.block, self.rested) = (None, true);
        while samples > 0 {
            let some = samples.min(if self.left == 0 { self.every } else { self.left });
            self.turn(v[0], version(v), some);
            samples -= some;
        }
    }
    fn wake(&mut self) {
        if std::mem::take(&mut self.rested) { self.path.gates(self.gates) }
    }
    /// The mixer is part of the circuit.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        for r in &mut self.rate { r.clear() }
        self.path.clear();
        self.oscillator.take_over(&self.started);
        self.volts = self.oscillator.step(self.usual, 1.0)[0];
        self.oscillator.take_over(&self.started);
        (self.slope, self.left, self.block, self.rested, self.silent, self.open) = (0.0, 0, None, false, 0, 1.0);
    }
}

#[cfg(test)]
#[path = "ninety_tests.rs"]
mod tests;
