//! What stands around the filter, as formulas in the circuit's volts. The numbers are ngspice's (`scripts/sem_circuit.py`); the tests hold the formulas to them.

use synth_dsp::unit::{Host, Hz, Octaves, Rate, Secs};

/// The LFO's peak, in volts.
pub const LFO: f32 = 4.10;
/// Octaves for a volt at a modulation switch with the knob right to the left: 105 k over the 1 M of A2's input, behind the knob.
pub const PITCH: f32 = 0.105;
/// Volts at A5 for one there with the knob right to the right: 100 k over 47 k.
pub const WIDTH: f32 = 100.0 / 47.0;

/// What comes through a knob with an earthed middle and a 50 k track, turned `r` of the way from there to one end, when the wiper brings the source and the end
/// goes to a load. 22 k stand before the wiper.
pub fn sent(r: f32, load: f32) -> f32 {
    let on = (1.0 - r) * 25e3 + load;
    let z = beside(r * 25e3, on);
    z / (22e3 + z) * load / on
}
/// The same knob the other way round: the source at the end, and 220 k at the wiper.
pub fn taken(r: f32) -> f32 {
    tapped(r, 0.0, 220e3)
}
fn tapped(r: f32, before: f32, load: f32) -> f32 {
    let z = beside(r * 25e3, load);
    z / (z + (1.0 - r) * 25e3 + before)
}
/// Octaves of the filter for a volt at its modulation switch. The LFO comes through 4.7 k more.
pub fn filter_depth(r: f32, lfo: bool) -> f32 {
    100.0 / 150.0 * tapped(r, if lfo { 4.7e3 } else { 0.0 }, 150e3)
}
fn beside(a: f32, b: f32) -> f32 {
    a * b / (a + b)
}

/// The share of a cycle that the pulse is high, and how much of the pulse is left where it closes. `knob`: 0..1; `volts`: at A5 from the modulation. The comparator is
/// late by a share of the cycle that grows with the frequency.
pub fn width(knob: f32, volts: f32, hz: Hz) -> (f32, f32) {
    // the saw goes from 0.95 to 10.67 V, and is higher than this for the rest of its cycle
    let high = 1.0 - (1.62 + 8.33 * knob + volts - 0.95) / 9.72 - 9.2e-6 * hz.0;
    (high.clamp(0.02, 0.98), (high.min(1.0 - high) / 0.02).clamp(0.0, 1.0))
}

/// Octaves above 1282 Hz for every half volt more at the filter's control: past two volts the second transistor needs so much current that the resistors before the
/// CA3080s take what is left.
const BEND: [f32; 11] = [0.0, 0.510, 1.015, 1.513, 2.001, 2.477, 2.934, 3.368, 3.773, 4.010, 4.013];
/// Volts at the control for which the filter goes no higher: the frequency knob's right end.
pub const TOP: f32 = 4.75;
/// The filter's frequency for the volts at its control, which are octaves as long as it is low.
pub fn curve(volts: f32) -> Hz {
    // the table is for the trimmer as drawn; this sets it to an octave a volt
    const TRIM: f32 = 1.043;
    let up = if volts <= 0.0 {
        volts.max(-7.5)
    } else {
        let at = (volts / TRIM * 2.0).min(9.999);
        let i = at as usize;
        BEND[i] + (BEND[i + 1] - BEND[i]) * (at - i as f32)
    };
    Hz(1282.0).up(Octaves(up))
}

/// Seconds that its capacitor's resistors make, and the volts it holds.
#[derive(Clone, Copy, Debug)]
pub struct Contour {
    pub attack: Secs,
    pub fall: Secs,
    pub sustain: f32,
}
/// How far a sample goes.
#[derive(Clone, Copy)]
pub struct Shares {
    attack: f32,
    fall: f32,
    sustain: f32,
}
impl Contour {
    /// The envelopes' capacitor, and what stands in the attack's way with its knob at 0. The other one's last ohms are an estimate.
    const FARADS: f32 = 4.7e-6;
    const FIRST: f32 = 470.0;
    const LAST: f32 = 200.0;
    /// Time constants from 0 V to the attack's end.
    const RISE: f32 = 1.533;
    /// How many it takes until 1 % is left.
    const FALL: f32 = 4.6;

    /// How long the attack takes with its knob turned so far, 0..1. The parts list doesn't give the knobs' curves; this one spreads the times evenly to the ear.
    pub fn attack_s(knob: f32) -> f32 {
        Self::RISE * Self::FARADS * (Self::FIRST + 1e6 * taper(knob))
    }
    /// And how long until 1 % is left, for the decay and the release.
    pub fn fall_s(knob: f32) -> f32 {
        Self::FALL * Self::FARADS * (Self::LAST + 1e6 * taper(knob))
    }
    pub fn new(attack: f32, fall: f32, sustain: f32) -> Self {
        Self { attack: Secs(Self::attack_s(attack) / Self::RISE), fall: Secs(Self::fall_s(fall) / Self::FALL), sustain: held(sustain) }
    }
    pub fn shares(&self, rate: Rate<Host>) -> Shares {
        let of = |s: Secs| 1.0 - (-1.0 / (s.0 * rate.hz())).exp();
        Shares { attack: of(self.attack), fall: of(self.fall), sustain: self.sustain }
    }
}
fn taper(knob: f32) -> f32 {
    knob * knob * knob
}
/// Volts for the sustain knob, 0..1: 22 k and 7.5 k load its 50 k.
fn held(knob: f32) -> f32 {
    let down = beside(50e3 * knob, 29.5e3);
    (0.9787 * 15.0 * down / (down + 50e3 * (1.0 - knob)) * 22.0 / 29.5 - 0.01).max(0.0)
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Stage {
    #[default]
    Release,
    Attack,
    Decay,
}
/// An envelope, in volts at its output.
#[derive(Clone, Default)]
pub struct Envelope {
    stage: Stage,
    v: f32,
}
impl Envelope {
    /// The attack charges towards the first and ends at the second.
    const TOWARDS: f32 = 14.09;
    pub const PEAK: f32 = 11.05;
    /// Where it is when nothing is played: the follower's own offset.
    const REST: f32 = -0.077;

    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }
    pub fn release(&mut self) {
        self.stage = Stage::Release;
    }
    pub fn volts(&self) -> f32 {
        self.v
    }
    #[inline]
    pub fn next(&mut self, s: &Shares) -> f32 {
        match self.stage {
            Stage::Attack => {
                self.v += (Self::TOWARDS - self.v) * s.attack;
                if self.v >= Self::PEAK { (self.v, self.stage) = (Self::PEAK, Stage::Decay) }
            }
            Stage::Decay => self.v += (s.sustain - self.v) * s.fall,
            Stage::Release => self.v += (Self::REST - self.v) * s.fall,
        }
        self.v
    }
}

/// A triangle that a CA3080 rounds.
#[derive(Clone, Default)]
pub struct Lfo {
    /// Where in its cycle, from its top.
    phase: f32,
}
impl Lfo {
    /// The peak at the CA3080, over twice the volts of a junction.
    const DRIVE: f32 = 1.628;

    /// A trigger takes it to the top.
    pub fn restart(&mut self) {
        self.phase = 0.0;
    }
    #[inline]
    pub fn next(&mut self, hz: Hz, rate: Rate<Host>) -> f32 {
        let triangle = 4.0 * (self.phase - 0.5).abs() - 1.0;
        self.phase = (self.phase + hz.0 / rate.hz()).fract();
        LFO * (Self::DRIVE * triangle).tanh() / Self::DRIVE.tanh()
    }
}

/// The CA3080 at the output, its current from the envelope through one transistor.
#[derive(Clone)]
pub struct Amplifier {
    /// Gain for every step of the envelope's volts.
    by_volts: Vec<f32>,
}
impl Amplifier {
    const VT: f32 = 0.02585;
    /// Gain for a volt over the 47 k.
    const PER_VOLT: f32 = 0.0879;
    /// Volts there for which its junction would have none.
    const UNIT: f32 = 1.0e-9;
    const STEPS: f32 = 64.0;
    /// Volts at a CA3080's input for one at the 100 k, over twice the volts of a junction.
    const IN: f32 = 220.0 / 100_220.0 / (2.0 * Self::VT);

    pub fn new() -> Self {
        // the junction's volts and the resistor's add up to the envelope's
        let gain = |volts: f32| {
            let (mut lo, mut hi) = (1e-12f32, volts.max(1e-11));
            for _ in 0..60 {
                let mid = (lo * hi).sqrt();
                if mid + Self::VT * (mid / Self::UNIT).ln() < volts { lo = mid } else { hi = mid }
            }
            Self::PER_VOLT * lo
        };
        Self { by_volts: (0..=(12.0 * Self::STEPS) as usize + 1).map(|i| gain(i as f32 / Self::STEPS)).collect() }
    }
    #[inline]
    pub fn gain(&self, volts: f32) -> f32 {
        let at = (volts * Self::STEPS).clamp(0.0, self.by_volts.len() as f32 - 1.001);
        let i = at as usize;
        self.by_volts[i] + (self.by_volts[i + 1] - self.by_volts[i]) * (at - i as f32)
    }
    /// What the pair at its input makes of a voltage.
    #[inline]
    pub fn bent(x: f32) -> f32 {
        (Self::IN * x).tanh() / Self::IN
    }
}

/// What a knob of the LFO's rate does: 1 M from the triangle's square wave to 4.7 k, into 390 k.
#[cfg(test)]
pub fn lfo_hz(knob: f32) -> f32 {
    let down = 4.7e3 + 1e6 * knob;
    let share = down / 1004.7e3;
    let behind = beside(down, 1e6 * (1.0 - knob) + 1.0);
    13.44 * share / (390e3 + behind) / (4.0 * 0.15e-6 * 4.07)
}
