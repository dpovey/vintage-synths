//! What lets an outside sound play a synth, after the KLM-129 board of 1978: an amplifier that clips, a band-pass, an envelope follower, a
//! trigger with a threshold, and a converter from frequency to voltage. Signals are in volts. The values are those of the service manual's
//! schematic; notes/findings.md has what was calculated from them.
//!
//! The converter counts: each time the sound crosses zero it gives a pulse of fixed length, and the pulses' mean is the voltage. So an
//! overtone that adds a crossing raises the pitch, low notes leave a ripple, and with no sound the voltage falls to zero.

use std::f32::consts::{PI, TAU};

/// Where the amplifiers on a supply of 15 V clip.
const RAIL: f32 = 13.5;
const SUPPLY: f32 = 15.0;
const DIODE: f32 = 0.6;
/// Voltage dividers at the jacks.
const AMP_JACK: f32 = 2.7 / 24.7;
const FILTER_JACK: f32 = 2.7 / 12.7;
const TRIGGER_OFF: f32 = (RAIL - DIODE) * 2.7 / 7.0;
/// And the one before the band-pass.
const PAD: f32 = 1.0 / 1.68;
/// The second stage's gain, and the high-pass at its input.
const SECOND: f32 = 22.0;
const COUPLING_HZ: f32 = 15.9;
/// The follower's capacitor, charged through 1 kilohm and emptied through 22.
const ATTACK_S: f32 = 0.001;
const RELEASE_S: f32 = 0.022;
/// The follower's voltage, before the divider at its jack, that lights the peak lamp.
const PEAK: f32 = 11.0;
/// The converter's comparator changes over this far from zero.
const EDGE: f32 = 0.066;
/// The potentiometer that trims the output leaves this much at its top.
const TOP: f32 = 11.0 / 11.47;

/// Volts for each hertz with the trim at its top, which play the oscillators of its synth in unison.
pub const VOLTS_PER_HZ: f32 = 8.0 / 1046.502;
/// How long a pulse is for that. The trimmer in the circuit reaches from 185 to 308 microseconds.
const PULSE_S: f32 = VOLTS_PER_HZ / (2.0 * SUPPLY * TOP);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Follow {
    /// The circuit's pulse counter.
    Count,
    /// Ours: times whole waves, takes the middle one of three, and holds its voltage when the sound ends.
    Hold,
}

/// All knobs are a potentiometer's travel, 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Knobs {
    pub level: f32,
    pub low_cut: f32,
    pub high_cut: f32,
    pub trim: f32,
    pub threshold: f32,
    pub follow: Follow,
}

/// The volts at its jacks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jacks {
    pub amp: f32,
    pub filter: f32,
    pub pitch: f32,
    pub envelope: f32,
    /// 0 V is on.
    pub trigger: f32,
}
impl Jacks {
    /// With no sound.
    pub const REST: Self = Self { amp: 0.0, filter: 0.0, pitch: 0.0, envelope: 0.0, trigger: TRIGGER_OFF };
}

/// The first stage's gain at a setting of its knob, a potentiometer of 1 megohm between input and output, and the frequency above which it falls.
pub fn first_stage(knob: f32) -> (f32, f32) {
    let back = 1e6 * knob / (1.0 + knob);
    let into = 2.2e3 + 1e6 * (1.0 - knob);
    (back / into, 1.0 / (TAU * back.max(1e3) * 100e-12))
}
/// 47 Hz to 2.4 kHz.
pub fn low_cut_hz(knob: f32) -> f32 {
    47.3 * 51f32.powf(knob)
}
/// 104 Hz to 5.3 kHz.
pub fn high_cut_hz(knob: f32) -> f32 {
    104.0 * 51f32.powf(knob)
}
/// The two poles that smooth the pulses hang on the low cut's knob too: 26 Hz at 0, 284 at 10.
pub fn smoothing_hz(low_cut: f32) -> f32 {
    let r = 1.0 / (TAU * low_cut_hz(low_cut) * 0.033e-6) + 8e3;
    1.0 / (TAU * r * 0.056e-6)
}
/// How much of the pitch the trim lets through: an audio-taper potentiometer over 1 kilohm.
fn trim(knob: f32) -> f32 {
    (1.0 + 10.0 * knob.powf(2.7)) / 11.0
}
/// Where the trigger turns on and off, at the follower's own output, twice the jack's volts.
pub fn thresholds(knob: f32) -> (f32, f32) {
    let below = 0.82 + 10.0 * (1.0 - knob);
    let (volts, r) = (SUPPLY * below / 11.5, 3.3 + below * (11.5 - below) / 11.5);
    let at = |out: f32| (100.0 * volts + r * out) / (100.0 + r);
    (at(RAIL), at(-RAIL))
}

/// One pole; `g` is `rise` of its frequency.
#[derive(Clone, Copy, Default)]
struct Pole(f32);
impl Pole {
    #[inline]
    fn low(&mut self, x: f32, g: f32) -> f32 {
        let v = (x - self.0) * g;
        let y = v + self.0;
        self.0 = y + v;
        y
    }
    #[inline]
    fn high(&mut self, x: f32, g: f32) -> f32 {
        x - self.low(x, g)
    }
}
fn rise(hz: f32, sr: f32) -> f32 {
    let g = (PI * hz.min(0.45 * sr) / sr).tan();
    g / (1.0 + g)
}

pub struct External {
    sr: f32,
    smooth: crate::Smooth<9>,
    dull: Pole,
    coupling: Pole,
    low_cut: [Pole; 2],
    high_cut: [Pole; 4],
    /// The follower's capacitor.
    held: f32,
    on: bool,
    /// The comparator's state and its input one step ago.
    up: bool,
    last: f32,
    /// What is left of the pulse, in seconds.
    pulse: f32,
    ripple: [Pole; 2],
    timer: Timer,
    follow: Option<Follow>,
}

impl External {
    /// For a sample rate, which should be well above the sound's.
    pub fn new(sr: f32) -> Self {
        Self {
            sr, smooth: crate::Smooth::new(sr), dull: Pole(0.0), coupling: Pole(0.0), low_cut: Default::default(), high_cut: Default::default(),
            held: 0.0, on: false, up: false, last: 0.0, pulse: 0.0, ripple: Default::default(), timer: Timer::default(), follow: None,
        }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.sr);
    }
    /// What `next` needs of the knobs; once a block will do.
    pub fn set(&self, k: &Knobs) -> Set {
        let (gain, dull) = first_stage(k.level);
        let (on, off) = thresholds(k.threshold);
        let r = |hz| rise(hz, self.sr);
        Set {
            goal: [gain, r(dull), r(low_cut_hz(k.low_cut)), r(high_cut_hz(k.high_cut)), r(smoothing_hz(k.low_cut)), trim(k.trim), on, off, r(COUPLING_HZ)],
            follow: k.follow,
            attack: 1.0 - (-1.0 / (ATTACK_S * self.sr)).exp(),
            release: (-1.0 / (RELEASE_S * self.sr)).exp(),
        }
    }
    /// The peak lamp.
    pub fn peak(&self) -> bool {
        2.0 * self.held > PEAK
    }
    /// The trigger's.
    pub fn on(&self) -> bool {
        self.on
    }

    #[inline]
    pub fn next(&mut self, volts: f32, s: &Set) -> Jacks {
        let dt = 1.0 / self.sr;
        let [gain, dull, low, high, slow, trim, on, off, coupling] = self.smooth.next(&s.goal);
        let clip = |x: f32| x.clamp(-RAIL, RAIL);
        let x = clip(gain * self.dull.low(volts, dull));
        let amp = clip(SECOND * self.coupling.high(x, coupling));

        // a diode, so only the upper half of the wave counts
        let gap = amp - DIODE - self.held;
        if gap > 0.0 { self.held += gap * s.attack }
        self.held *= s.release;
        let envelope = (2.0 * self.held).min(RAIL);
        self.on = envelope > if self.on { off } else { on };

        let x = self.low_cut.iter_mut().fold(PAD * amp, |x, p| p.high(x, low));
        let x = self.high_cut.iter_mut().fold(x, |x, p| p.low(x, high));

        // the converter: a crossing starts the pulse anew, so above 1.9 kHz it never ends
        let mut full = self.pulse.min(dt);
        self.pulse -= full;
        if (x > EDGE && !self.up) || (x < -EDGE && self.up) {
            self.up = !self.up;
            // how much of this step came after it
            let edge = if self.up { EDGE } else { -EDGE };
            let rest = ((x - edge) / (x - self.last)).clamp(0.0, 1.0) * dt;
            full = full.min(dt - rest) + rest;
            self.pulse = PULSE_S - rest;
        }
        self.last = x;
        let counted = self.ripple.iter_mut().fold(SUPPLY * full * self.sr, |x, p| p.low(x, slow)).min(RAIL);
        let timed = self.timer.next(x, dt);
        if self.follow.is_some_and(|f| f != s.follow) && s.follow == Follow::Hold { self.timer.start(counted) }
        self.follow = Some(s.follow);
        let pitch = if s.follow == Follow::Count { counted } else { timed };

        Jacks {
            amp: AMP_JACK * amp,
            filter: FILTER_JACK * x,
            pitch: TOP * trim * pitch,
            envelope: 0.5 * envelope,
            trigger: if self.on { 0.0 } else { TRIGGER_OFF },
        }
    }
}

/// The knobs in the form `External::next` wants.
#[derive(Clone, Copy)]
pub struct Set {
    goal: [f32; 9],
    follow: Follow,
    attack: f32,
    release: f32,
}

/// Times whole waves. Its comparator follows the level of each half of the wave, which may differ, so that small wiggles
/// of an overtone don't count.
#[derive(Clone, Default)]
struct Timer {
    /// How far it has lately gone below zero, and above.
    tops: [f32; 2],
    up: bool,
    last: f32,
    /// Seconds since the last upward crossing.
    since: f32,
    waves: [f32; 3],
    goal: f32,
    out: f32,
}
impl Timer {
    /// The lowest note it takes for one, and the highest.
    const HZ: (f32, f32) = (25.0, 1700.0);
    const LAG_S: f32 = 0.003;

    fn start(&mut self, volts: f32) {
        (self.goal, self.out) = (volts, volts);
    }
    /// Volts on the scale of the pulses' mean.
    #[inline]
    fn next(&mut self, x: f32, dt: f32) -> f32 {
        for (top, x) in self.tops.iter_mut().zip([-x, x]) { *top = (*top * (1.0 - dt / 0.05)).max(x) }
        self.since += dt;
        let [low, edge] = self.tops.map(|top| (0.35 * top).max(EDGE));
        if self.up && x < -low { self.up = false }
        if !self.up && x > edge {
            self.up = true;
            let rest = ((x - edge) / (x - self.last)).clamp(0.0, 1.0) * dt;
            let wave = self.since - rest;
            self.since = rest;
            if wave * Self::HZ.0 > 1.0 {
                // the first crossing of a new note
                self.waves = [0.0; 3];
            } else if wave * Self::HZ.1 > 1.0 {
                self.waves = [self.waves[1], self.waves[2], wave];
                let [a, b, c] = self.waves;
                if a > 0.0 { self.goal = 2.0 * SUPPLY * PULSE_S / a.min(b).max(a.max(b).min(c)) }
            }
        }
        self.last = x;
        self.out += (self.goal - self.out) * (dt / Self::LAG_S).min(1.0);
        self.out
    }
}

#[cfg(test)]
mod tests;
