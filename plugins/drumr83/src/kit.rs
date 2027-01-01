//! Drum-R83's eleven drums on ten channels: when each one's trigger comes and with how much accent, and one sample of all that are awake.
//!
//! The analogue ones are circuits solved from their parts; the metal ones are played from memory as the original does it. All in volts, as at the machine's own jacks.

mod bass;
mod clap;
mod drawn;
pub mod metal;
mod rim;
mod snare;
mod toms;

use drawn::{Bits, SWING};
use metal::{Cymbal, Metal};
use std::sync::LazyLock;
use synth_dsp::taper::audio_taper;

pub const CHANNELS: usize = 10;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Channel { Bass, Snare, LowTom, MidTom, HighTom, Rim, Clap, Hat, Crash, Ride }
impl Channel {
    pub const ALL: [Self; CHANNELS] = [Self::Bass, Self::Snare, Self::LowTom, Self::MidTom, Self::HighTom, Self::Rim, Self::Clap, Self::Hat, Self::Crash, Self::Ride];
}

/// Where the knobs are, 0..1 of their travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub level: [f32; CHANNELS],
    pub bass_tune: f32,
    pub bass_attack: f32,
    pub bass_decay: f32,
    pub snare_tune: f32,
    pub snare_tone: f32,
    pub snappy: f32,
    pub tom_tune: [f32; 3],
    pub tom_decay: [f32; 3],
    pub closed_decay: f32,
    pub open_decay: f32,
    pub crash_tune: f32,
    pub ride_tune: f32,
}
/// How many numbers that is.
pub const KNOBS: usize = CHANNELS + 16;
impl Sound {
    /// As shares of the potentiometers' tracks, which is what glides when a knob moves. Three are of the kind that begins slowly.
    pub fn tracks(&self) -> [f32; KNOBS] {
        let mut t = [0.0; KNOBS];
        t[..CHANNELS].copy_from_slice(&self.level);
        let ([a, b, c], [d, e, f]) = (self.tom_tune, self.tom_decay);
        t[CHANNELS..].copy_from_slice(&[
            audio_taper(self.bass_tune), 1.0 - self.bass_attack, audio_taper(self.bass_decay), self.snare_tune, self.snare_tone, self.snappy,
            a, b, c, d, e, f, self.closed_decay, audio_taper(self.open_decay), self.crash_tune, self.ride_tune,
        ]);
        t
    }
}

/// A trigger's volts and length.
const TRIGGER: (f64, f64) = (5.0, 2e-3);
/// Volts from the accent converters of a plain step, which a step with accent raises to 5: the notes' pictures of the bass drum with and without fit this. The metal
/// voices' converters must get another number: by their circuit this one would leave them 16 dB below an accented stroke, and the pictures show 5.
const PLAIN: f64 = 1.65;
const PLAIN_METAL: f64 = 4.04;
const FULL: f64 = 5.0;
/// Each analogue drum has an amplifier for the accent: how many times larger it makes that, and how many volts more the hand clap and the toms get.
static LIFTS: LazyLock<[(f64, f64); CHANNELS]> = LazyLock::new(|| Channel::ALL.map(|c| {
    let (list, [ground, back], below) = match c {
        Channel::Bass => (bass::list(), ["R38", "R37"], None),
        Channel::Snare => (snare::list(), ["R240", "R241"], None),
        Channel::LowTom | Channel::MidTom | Channel::HighTom => (toms::list(c as usize - Channel::LowTom as usize), ["R120", "R119"], Some("R118")),
        Channel::Rim => (rim::list(), ["R397", "R406"], None),
        Channel::Clap => (clap::list(), ["R206", "R212"], Some("R496")),
        Channel::Hat | Channel::Crash | Channel::Ride => return (1.0, 0.0),
    };
    let of = |name: &str| list.part(name).number();
    (1.0 + of(back) / of(ground), below.map_or(0.0, |r| 15.0 * of(back) / of(r)))
}));
fn lifted(c: Channel, volts: f64) -> f64 {
    let (times, more) = LIFTS[c as usize];
    (volts * times + more).min(SWING)
}

#[derive(Clone)]
pub struct Kit {
    dt: f64,
    noise: Bits,
    bass: bass::Bass,
    snare: snare::Snare,
    toms: [toms::Tom; 3],
    hiss: toms::Hiss,
    rim: rim::Rim,
    clap: clap::Clap,
    metal: [Cymbal; 3],
    /// How long each trigger still lasts, and the accent that came with it.
    left: [f64; CHANNELS],
    accent: [f64; CHANNELS],
}
impl Kit {
    pub fn new(sr: f32) -> Self {
        let sr = sr as f64;
        // `hit` needs it, and reads no list
        LazyLock::force(&LIFTS);
        Self {
            dt: 1.0 / sr, noise: Bits::new(sr), bass: bass::Bass::new(sr), snare: snare::Snare::new(sr), toms: std::array::from_fn(|i| toms::Tom::new(sr, i)), hiss: toms::Hiss::new(sr),
            rim: rim::Rim::new(sr), clap: clap::Clap::new(sr), metal: [Metal::Hat, Metal::Crash, Metal::Ride].map(|m| Cymbal::new(sr, m)),
            left: [0.0; CHANNELS], accent: std::array::from_fn(|c| lifted(Channel::ALL[c], FULL)),
        }
    }
    /// `accent`: 0 for a plain stroke, 1 for one with all of it. `shut`: which of the hi-hats.
    pub fn hit(&mut self, c: Channel, accent: f32, shut: bool) {
        let volts = |plain: f64| plain + (FULL - plain) * accent.clamp(0.0, 1.0) as f64;
        match c {
            Channel::Hat | Channel::Crash | Channel::Ride => self.metal[c as usize - Channel::Hat as usize].hit(volts(PLAIN_METAL), shut),
            _ => (self.left[c as usize], self.accent[c as usize]) = (TRIGGER.1, lifted(c, volts(PLAIN))),
        }
    }
    /// One sample of the channels that are `awake`, the others give 0. `k`: `Sound::tracks`.
    #[inline]
    pub fn next(&mut self, k: &[f32; KNOBS], awake: &[bool; CHANNELS]) -> [f32; CHANNELS] {
        let [bass_tune, attack, bass_decay, snare_tune, tone, snappy, t0, t1, t2, d0, d1, d2, closed, open, crash, ride] = std::array::from_fn(|i| k[CHANNELS + i]);
        let trigger: [f64; CHANNELS] = std::array::from_fn(|c| {
            let on = self.left[c] > 0.5 * self.dt;
            self.left[c] = (self.left[c] - self.dt).max(0.0);
            if on { TRIGGER.0 } else { 0.0 }
        });
        let a = &self.accent;
        let mut y = [0.0; CHANNELS];
        let noise = self.noise.next();
        if awake[0] { y[0] = self.bass.next(trigger[0], a[0], noise, bass::Knobs { tune: bass_tune, attack, decay: bass_decay }) }
        if awake[1] { y[1] = self.snare.next(trigger[1], a[1], noise, snare::Knobs { tune: snare_tune, tone, snappy }) }
        if awake[2] || awake[3] || awake[4] {
            let most = |x: [f64; 3]| x.into_iter().fold(0.0, f64::max);
            let hiss = self.hiss.next(noise, most(self.toms.each_ref().map(|t| t.gate)), most([trigger[2], trigger[3], trigger[4]]));
            for (i, (tune, decay)) in [(t0, d0), (t1, d1), (t2, d2)].into_iter().enumerate() {
                if awake[2 + i] { y[2 + i] = self.toms[i].next(trigger[2 + i], a[2 + i], hiss, toms::Knobs { tune, decay }) }
            }
        }
        // its LEVEL is in the circuit
        if awake[5] { y[5] = self.rim.next(trigger[5], a[5], k[5]) }
        if awake[6] { y[6] = self.clap.next(trigger[6], a[6], noise) }
        for (i, tune) in [0.0, crash, ride].into_iter().enumerate() {
            if awake[7 + i] { y[7 + i] = self.metal[i].next(metal::Knobs { tune, open, closed }) }
        }
        std::array::from_fn(|c| (y[c] * if c == 5 { 1.0 } else { k[c] as f64 }) as f32)
    }
    /// One channel as when it was switched on, for when it has fallen silent.
    pub fn rest(&mut self, c: usize) {
        self.left[c] = 0.0;
        match c {
            0 => self.bass.settle(),
            1 => self.snare.settle(),
            2..=4 => self.toms[c - 2].settle(),
            5 => self.rim.settle(),
            6 => self.clap.settle(),
            _ => self.metal[c - 7].settle(),
        }
    }
    /// Everything back to how a new one is.
    pub fn settle(&mut self) {
        for c in 0..CHANNELS { self.rest(c) }
        self.hiss.settle();
        self.noise.renew();
    }
    /// Samples that the solver found no answer for.
    #[cfg(test)]
    pub fn missed(&self) -> usize {
        self.bass.missed() + self.snare.missed() + self.toms.iter().map(|t| t.missed()).sum::<usize>() + self.hiss.missed() + self.rim.missed() + self.clap.missed()
    }
}

#[cfg(test)]
mod tests;
