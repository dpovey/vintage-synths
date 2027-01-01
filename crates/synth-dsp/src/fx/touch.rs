//! An envelope filter of 1972: how hard you play lights a lamp, and two light sensors tune a filter by it. After its circuit, the sound path solved part by
//! part; `notes/filter-mu72.md` says which value is from where, and what is ours.
use super::*;
use crate::{oversample::Raised, taper::audio_taper};
use circuit::{First, Mover, POTS, Path};

#[path = "touch_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "touch",
    name: "Filter Touch",
    knobs: &[
        Knob { id: "gain", name: "Gain", min: 0.0, max: 1.0, default: 0.6, power: 1.0, unit: Unit::Share },
        Knob { id: "peak", name: "Peak", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        // low, band, high
        Knob { id: "mode", name: "Mode", min: 0.0, max: 2.0, default: 1.0, power: 1.0, unit: Unit::Step },
        // low, high
        Knob { id: "range", name: "Range", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
        // down, up
        Knob { id: "drive", name: "Drive", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
        Knob { id: "sweep", name: "Sweep", min: 0.0, max: 1.0, default: 0.33, power: 1.0, unit: Unit::Share },
        Knob { id: "level", name: "Level", min: -36.0, max: 12.0, default: -6.0, power: 1.0, unit: Unit::Decibels },
    ],
    make: |sr| Box::new(Touch::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
const HAND_HZ: f32 = 16.0;
/// How fast the RANGE switch goes over.
const SWITCH_HZ: f32 = 60.0;
const DOUBLINGS: usize = 1;
/// The resistor under the lamp, which the maker chose for each lamp and wrote no value of: from one that hardly lights it to the smallest that a builder names.
/// A third of the way is 3.9 k.
fn under_lamp(sweep: f32) -> f32 {
    10e3 * (560.0f32 / 10e3).powf(sweep)
}

struct Touch {
    rate: Raised,
    steps: usize,
    path: Path,
    mover: Mover,
    /// The first chip while the effect is off: the original's foot switch leaves it and the lamp in.
    aside: First,
    siemens: f32,
    /// What the first chip gave in the last sample, the mean of both sides.
    sound: f32,
    /// The same when it went to rest: a voltage that stood at the input and is still in the first chip's capacitor.
    stood: f32,
    /// Where the hands are: GAIN, PEAK, low, band, high, SWEEP, level; and the RANGE switch.
    hands: Option<[f32; 7]>,
    /// Nothing has played since it was made or cleared: the light is yet to be what it is at rest, which DRIVE decides.
    fresh: bool,
    /// Samples since the last that wasn't silent, and how much of what the circuit then still says is let out. With GAIN down its first capacitor takes half a minute to empty, which nobody
    /// hears, and which would keep it from ever resting.
    silent: usize,
    open: f32,
    tail: usize,
    /// How many samples of silence it still listens to while it is off.
    hush: usize,
    low: f32,
    glide: f32,
    switch: f32,
}
impl Touch {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        Self {
            steps: (rate.hertz() / sr as f64).round() as usize, path: Path::new(rate.hertz()), rate, mover: Mover::new(sr), aside: First::new(sr), siemens: 0.0, sound: 0.0, stood: 0.0, hands: None, fresh: true, silent: 0, open: 1.0, tail: (TAIL_S * sr) as usize, hush: (0.05 * sr) as usize, low: 0.0,
            glide: pole(HAND_HZ, sr), switch: pole(SWITCH_HZ, sr),
        }
    }
}

impl Effect for Touch {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let share = |i: usize| v[i].clamp(0.0, 1.0);
        let is = |mode: f32| (v[2].round() == mode) as u8 as f32;
        let to = [share(0), share(1), is(0.0), is(1.0), is(2.0), share(5), 10f32.powf(v[6] / 20.0) / FULL_V];
        let (low, down) = ((v[3] < 0.5) as u8 as f32, v[4] < 0.5);
        if self.hands.is_none() {
            self.low = low;
            if std::mem::take(&mut self.fresh) { self.mover.clear(down, under_lamp(to[5])) }
            self.siemens = self.mover.next(0.0, down, under_lamp(to[5]));
            self.path.range(low as f64);
        }
        let hands = self.hands.get_or_insert(to);
        let pots = |hands: &[f32; 7]| [POTS[0] * audio_taper(1.0 - hands[0]), POTS[1] * audio_taper(hands[1])].map(f64::from);
        self.path.pots(pots(hands));
        let mut ohms = under_lamp(hands[5]);
        for (l, r) in left.iter_mut().zip(right) {
            if *hands != to {
                for (h, to) in hands.iter_mut().zip(to) { *h += (to - *h) * self.glide; if (*h - to).abs() < 1e-5 { *h = to } }
                self.path.pots(pots(hands));
                ohms = under_lamp(hands[5]);
            }
            if self.low != low {
                self.low += (low - self.low) * self.switch;
                if (self.low - low).abs() < 1e-3 { self.low = low }
                self.path.range(self.low as f64);
            }
            let was = self.siemens;
            self.siemens = self.mover.next(self.sound, down, ohms);
            let (mut step, by) = (0.0, 1.0 / self.steps as f32);
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let (path, now, mut sound) = (&mut self.path, self.siemens, 0.0);
            let y = self.rate.through(x, |x| {
                step += by;
                path.light((was + (now - was) * step) as f64, low > 0.5);
                let [high, band, below, first] = path.process(x.map(|x| (x * FULL_V) as f64));
                sound += (first[0] + first[1]) as f32 * 0.5 * by;
                std::array::from_fn(|l| hands[2] * below[l] as f32 + hands[3] * band[l] as f32 + hands[4] * high[l] as f32)
            });
            self.sound = sound;
            if l.abs().max(r.abs()) < HUSH { self.silent += 1 } else { (self.silent, self.open) = (0, 1.0) }
            if self.silent > self.tail { self.open = (self.open - 1e-3).max(0.0) }
            [*l, *r] = y.map(|y| y * hands[6] * self.open);
        }
    }
    fn wake(&mut self) {
        self.hands = None;
        // what was left in the circuit could no longer be heard
        if self.open < 1.0 { self.path.clear(); self.rate.clear() } else { self.mover.shift(self.stood); self.sound += self.stood }
        self.stood = 0.0;
        (self.silent, self.open) = (0, 1.0);
    }
    /// The filter goes on moving after the sound has ended: stopped, it would still be where the last note left it when the next one comes.
    fn rest(&mut self, v: &[f32], samples: usize) {
        // it would fade over seconds, which the envelope doesn't hear; gone at once, it would be a loud note
        self.mover.shift(-self.sound);
        self.stood += std::mem::take(&mut self.sound);
        let (down, ohms) = (v[4] < 0.5, under_lamp(v[5].clamp(0.0, 1.0)));
        if self.fresh || self.mover.rests(down, ohms) { return }
        for _ in 0..samples { self.mover.next(0.0, down, ohms); }
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        self.off();
        (self.siemens, self.sound, self.fresh) = (0.0, 0.0, true);
    }
    /// What is heard is forgotten; the envelope, the lamp and the sensors go on from where they are.
    fn off(&mut self) {
        self.rate.clear();
        self.path.clear();
        self.aside.clear();
        (self.stood, self.hands, self.silent, self.open) = (0.0, None, 0, 1.0);
    }
    /// Past the foot switch the first chip still hears the sound, and the lamp follows it. In silence it all comes to rest and then costs nothing.
    fn pass(&mut self, v: &[f32], left: &[f32], right: &[f32]) {
        // a moment of silence is part of the sound, as it is while the effect is on
        if left.iter().chain(right).any(|x| !(x.abs() < HUSH)) { self.silent = 0 } else { self.silent = self.silent.saturating_add(left.len()) }
        if self.silent > self.hush {
            self.rest(v, left.len());
            self.aside.clear();
            self.stood = 0.0;
            return;
        }
        let (gain, down, ohms) = (POTS[0] * audio_taper(1.0 - v[0].clamp(0.0, 1.0)), v[4] < 0.5, under_lamp(v[5].clamp(0.0, 1.0)));
        if std::mem::take(&mut self.fresh) { self.mover.clear(down, ohms) }
        for (l, r) in left.iter().zip(right) {
            let mut x = [*l, *r];
            door::let_in(&mut x);
            let y = self.aside.next(x.map(|x| x.clamp(-MOST, MOST) * FULL_V), gain);
            self.sound = (y[0] + y[1]) * 0.5;
            self.mover.next(self.sound, down, ohms);
        }
    }
    fn follows(&self) -> bool { true }
}

#[cfg(test)]
#[path = "touch_tests.rs"]
mod tests;
