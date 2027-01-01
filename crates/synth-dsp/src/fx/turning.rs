//! An organ's rotating loudspeaker for any sound: a valve amplifier, a horn that turns above and a drum that turns below, and two microphones. All of it is `rotary`, which
//! Organ-H55 plays through too; here are only its knobs, and how loud it is. `notes/rotor-le63.md` says what is the original's and what is ours.
use super::*;
use crate::oversample::Raised;
use crate::rotary::{Amplifier, Mics, Rotors, Turning};

pub const INFO: Info = Info {
    id: "rotor",
    name: "Rotating Speaker",
    knobs: &[
        Knob { id: "speed", name: "Speed", min: 0.0, max: 2.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "drive", name: "Drive", min: 0.0, max: 1.0, default: 0.4, power: 1.0, unit: Unit::Share },
        Knob { id: "distance", name: "Mic Distance", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "width", name: "Mic Width", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "balance", name: "Balance", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "level", name: "Level", min: -24.0, max: 12.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
    ],
    make: |sr| Box::new(Cabinet::new(sr)),
};
/// What the speed's steps say.
pub const SPEEDS: [Turning; 3] = [Turning::Slow, Turning::Still, Turning::Fast];
/// How long it goes on after a loud sound: the walls' echoes are over after 0.1 s, and the valves' capacitors take the rest.
pub const TAIL_S: f32 = 1.0;
/// Digital full scale, in volts across the line: an assumption. An organ with its pedal down gives some 20 at most.
pub const FULL_V: f32 = 40.0;

/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// The trimmer on the chassis, as a share of its ohms, with the drive at 0. At 1 it is all the way up.
const LEAST: f64 = 0.02;
/// How often its clean volts are in the amplifier's output, by the trimmer, whose ohms stand behind 20 k of the line's.
const TIMES: f32 = 7.84;
const BEFORE: f32 = 0.2;
/// The volts that it doesn't go much beyond, as a mean (rms), and a sound of ordinary loudness, by which the level is held whatever the drive: -18 dB below full scale.
const MOST_V: f32 = 27.0;
const USUAL: f32 = 0.126;
/// The cabinet's own, so that pink noise and a chord come out about as loud as they went in.
const CABINET: f32 = 0.78;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 12.0;
/// The amplifier runs at four times 44.1 or 48 kHz, and at twice a host's rate from 88.2 on: a growl of high notes folds back.
const DOUBLINGS: usize = 2;
/// Samples between two places of the knobs, however the host cuts its blocks.
const LOOK: usize = 16;

/// The microphones' distance from the axis, which goes by ratios.
pub fn metres(distance: f32) -> f32 {
    0.3 * (distance * 10f32.ln()).exp()
}
/// The other way round, for a distance that somebody types.
pub fn share(metres: f32) -> Option<f32> {
    (metres > 0.0).then(|| ((metres / 0.3).ln() / 10f32.ln()).clamp(0.0, 1.0))
}
/// How loud the horn and the drum are: in the middle both are as they are, and to either side the other one goes away.
fn loud(balance: f32) -> [f32; 2] {
    [(2.0 * balance).min(1.0), (2.0 - 2.0 * balance).min(1.0)]
}
fn trimmer(drive: f32) -> f64 {
    LEAST * (-LEAST.ln() * drive as f64).exp()
}
/// What makes up for the amplifier: a soft sound gets the less the more it was turned up, and an ordinary one stays about as loud.
fn made_up(drive: f32) -> f32 {
    let at = trimmer(drive) as f32;
    let times = FULL_V * TIMES * at / (at + BEFORE);
    (1.0 + (times * USUAL / MOST_V).powi(2)).sqrt() / times * CABINET
}

struct Cabinet {
    amplifier: Amplifier,
    rate: Raised,
    rotors: Rotors,
    /// Where the knobs after the speed are on their way to.
    hands: Option<[f32; 5]>,
    glide: f32,
    /// What the amplifier gives is multiplied by this, as it is and by how much it goes on.
    gain: f32,
    step: f32,
    /// Where that gets to by the next look.
    aim: f32,
    mics: Mics,
    /// Samples until the knobs are looked at again.
    until: usize,
    /// As the switch last was.
    speed: Turning,
    /// From a new start both stand at the speed they are set to.
    settled: bool,
}
impl Cabinet {
    fn new(sr: f32) -> Self {
        let rate = Raised::new(sr, DOUBLINGS);
        Self {
            amplifier: Amplifier::new(rate.hertz()), rate, rotors: Rotors::new(sr), hands: None, glide: pole(HAND_HZ, sr / LOOK as f32), gain: 0.0, step: 0.0, aim: 0.0,
            mics: Mics { metres: 1.0, apart: 0.0 }, until: 0, speed: Turning::Slow, settled: false,
        }
    }
    /// The knobs go on towards where they were put, for the next `LOOK` samples.
    fn turn(&mut self, to: [f32; 5]) {
        self.until = LOOK;
        // exactly there: rounding doesn't add up
        (self.gain, self.step) = (self.aim, 0.0);
        let from = self.hands;
        if from == Some(to) { return }
        let hands = from.map_or(to, |h| std::array::from_fn(|i| {
            let hand = h[i] + (to[i] - h[i]) * self.glide;
            if (to[i] - hand).abs() < 1e-4 { to[i] } else { hand }
        }));
        self.amplifier.volume(trimmer(hands[0]));
        self.rotors.balance(loud(hands[3]));
        self.mics = Mics { metres: metres(hands[1]), apart: 0.5 * hands[2] };
        self.aim = made_up(hands[0]) * 10f32.powf(hands[4] / 20.0);
        if from.is_some() { self.step = (self.aim - self.gain) / LOOK as f32 } else { self.gain = self.aim }
        self.hands = Some(hands);
    }
    /// What comes next has the knobs where they are then.
    fn jump(&mut self) {
        (self.hands, self.until) = (None, 0);
    }
    fn switch(&mut self, v: &[f32]) {
        self.speed = SPEEDS[v[0].round().clamp(0.0, 2.0) as usize];
        if !std::mem::replace(&mut self.settled, true) { self.rotors.settle(self.speed) }
    }
}

impl Effect for Cabinet {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        self.switch(v);
        let to: [f32; 5] = std::array::from_fn(|i| v[i + 1].clamp(INFO.knobs[i + 1].min, INFO.knobs[i + 1].max));
        for (l, r) in left.iter_mut().zip(right) {
            if self.until == 0 { self.turn(to) }
            self.until -= 1;
            // one amplifier, so both sides go in as one
            let x = 0.5 * (l.clamp(-MOST, MOST) + r.clamp(-MOST, MOST));
            let amplifier = &mut self.amplifier;
            let [y, _] = self.rate.through([x, 0.0], |[x, _]| [amplifier.process((x * FULL_V) as f64) as f32, 0.0]);
            self.gain += self.step;
            // before the air, whose echoes left with the gain of their own time
            [*l, *r] = self.rotors.process(y * self.gain, self.speed, self.mics);
        }
    }
    /// The cabinet is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        TAIL_S
    }
    /// What turns goes on turning.
    fn clear(&mut self) {
        self.amplifier.clear();
        self.rate.clear();
        self.rotors.clear();
        self.jump();
    }
    fn renew(&mut self) {
        self.clear();
        self.rotors.reset();
        self.settled = false;
    }
    /// The knobs moved on while nothing played.
    fn wake(&mut self) {
        self.jump();
    }
    /// The motors run whether anything sounds or not.
    fn rest(&mut self, v: &[f32], samples: usize) {
        self.switch(v);
        self.rotors.rest(self.speed, samples);
    }
    /// Nor does the switch for the sound stop them.
    fn pass(&mut self, v: &[f32], left: &[f32], _: &[f32]) {
        self.rest(v, left.len());
    }
    fn points(&self) -> [f32; 2] {
        self.rotors.points()
    }
}

#[cfg(test)]
#[path = "turning_tests.rs"]
mod tests;
