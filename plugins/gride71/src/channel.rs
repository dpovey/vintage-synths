//! An output channel from the VCS3's parts: EMS's drawing "Output channel amplifiers", board A. notes/gride71.md says what is assumed.
//!
//! A follower drives the tone network. Of what comes out a sixth goes to the amplifier, which makes it as much louder as the field-effect transistor from there to 0 V conducts.
//! That transistor's gate follows a current, the sum of LEVEL's and the column's. So the loudness goes evenly with the voltage, not by decibels. With no current it is shut,
//! and what still gets past it is taken away again by R42, but for the bends of loud sounds.
//!
//! Besides the tone network only C19 remembers anything. It stands between the amplifier and the transistor, and a loud sound through a channel that is nearly shut charges it, for
//! the transistor then conducts one way more than the other. The rest is worked out directly, the gate's current from a table.

use std::sync::OnceLock;
use synth_dsp::matrix_tone::{Tone, ToneParts};

/// The transistor in the control: its thermal voltage and saturation current, and the diode's volts at its base.
const VT: f32 = 0.02585;
const SATURATION: f32 = 1e-14;
const BASE: f32 = -0.575;
/// What brings it current: the column's pin and R302, R303 from LEVEL's 12 V, and R39 from the sound, which straightens the field-effect transistor's bend.
const CONTROL: f32 = 1.0 / 12.7e3;
const LEVEL: f32 = 12.0 / 56e3;
const SOUND: f32 = 1.0 / 220e3;
const INTO: f32 = CONTROL + 1.0 / 56e3 + SOUND;
/// R40 with the trimmer across it, from the 9 V supply.
const COLLECTOR: f32 = 46.1e3;
const MINUS: f32 = -9.0;

/// The field-effect transistor: where it shuts, and how well it conducts when it is wide open.
const PINCH: f32 = 3.5;
const OPEN: f32 = 1.0e-3;
/// R46 and R45, R42 and R48.
const PART: f32 = 3.0 / 18.0;
const AROUND: f32 = 470e3;
const BACK: f32 = 100e3;
/// C19, 16 uF on the sheet and 22 in the parts of the service manual's board.
const C19: f32 = 22e-6;
/// Where the follower stops: R35 to the 9 V supply can't draw more from C16 and the tone network behind it.
const FOLLOWS: f32 = -4.6;
/// Where PR4 puts the gate with LEVEL at 0 and no voltage: least sound at 1 V.
const SHUT: f32 = -3.525;
/// The output's limits from where it rests, 1.7 V.
const HIGHEST: f32 = 9.0;
const LOWEST: f32 = -9.4;

/// Amperes to the gate's resistor for amperes that come in, from `FROM` on.
const FROM: f32 = -100e-6;
const STEP: f32 = 1e-6;
const PLACES: usize = 512;
fn currents() -> &'static [f32; PLACES] {
    static TABLE: OnceLock<[f32; PLACES]> = OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|i| {
        let wanted = FROM + STEP * i as f32;
        // it takes what comes in less what the resistors take at the emitter's volts
        let (mut low, mut high) = (-60.0f32, -5.0f32);
        for _ in 0..60 {
            let mid = 0.5 * (low + high);
            let i = mid.exp();
            if i + INTO * (BASE + VT * (i / SATURATION).ln()) > wanted { high = mid } else { low = mid }
        }
        low.exp()
    }))
}

/// The share of 12 V that LEVEL's wiper gives.
pub fn share(knob: f32) -> f32 {
    knob * knob
}

#[derive(Clone)]
pub struct Channel {
    tone: Tone,
    parts: ToneParts,
    currents: &'static [f32; PLACES],
    /// PR4, set for the least sound with LEVEL at 0.
    trim: f32,
    /// Volts on C19, and what an ampere adds to them in a step.
    c19: f32,
    adds: f32,
}
impl Channel {
    /// What a pin's 2.7 k leaves at R33.
    pub const PIN: f32 = 10.0 / 12.7;
    pub fn new(sr: f32) -> Self {
        let mut it = Self { tone: Tone::default(), parts: ToneParts::new(sr, 16e3, 1.0), currents: currents(), trim: 1.0, c19: 0.0, adds: 1.0 / (C19 * sr) };
        it.trim = SHUT / it.collector(0.0);
        it
    }
    pub fn settle(&mut self) {
        (self.tone, self.c19) = (Tone::default(), 0.0);
    }
    #[inline]
    fn collector(&self, into: f32) -> f32 {
        let at = ((into - FROM) / STEP).clamp(0.0, (PLACES - 1) as f32);
        let i = (at as usize).min(PLACES - 2);
        let (a, b) = (self.currents[i], self.currents[i + 1]);
        (MINUS + COLLECTOR * (a + (b - a) * (at - i as f32))).min(0.0)
    }
    /// Volts at the amplifier's output, for those at the follower behind its capacitor. `tone`: the output filter's knob, 0..1. `level`: LEVEL's share of 12 V. `volts`: in the
    /// column that sets the loudness.
    #[inline]
    pub fn next(&mut self, x: f32, tone: f32, level: f32, volts: f32) -> f32 {
        let x = self.tone.next(x.max(FOLLOWS), tone, &self.parts);
        let open = PINCH + self.trim * self.collector(volts * CONTROL + level * LEVEL + x * SOUND);
        let e = x * PART;
        let drain = e - self.c19;
        // from either end, whichever is the lower
        let (a, b) = (open.max(0.0), (open - drain).max(0.0));
        let through = OPEN / (2.0 * PINCH) * (a * a - b * b) - (x - drain) / AROUND;
        self.c19 += self.adds * through;
        round(e + BACK * through)
    }
}
/// The amplifier's limits, with corners a little rounded.
#[inline]
fn round(y: f32) -> f32 {
    const SOFT: f32 = 0.25;
    let near = |over: f32| if over <= -SOFT { 0.0 } else if over >= SOFT { over } else { (over + SOFT) * (over + SOFT) / (4.0 * SOFT) };
    y - near(y - HIGHEST) + near(LOWEST - y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth_dsp::bench;

    fn played(volts: f64, hz: f64, tone: f32, level: f32, control: f32) -> [f64; 3] {
        at(192e3, volts, hz, tone, level, control)
    }
    fn at(sr: f64, volts: f64, hz: f64, tone: f32, level: f32, control: f32) -> [f64; 3] {
        let mut c = Channel::new(sr as f32);
        bench::harmonics(sr, hz, volts, 0.6, |x| c.next(x as f32, tone, level, control) as f64)
    }
    /// Against ngspice (`scripts/vcs3_channel_circuit.py`): the output over the input for 0.1 V at 1 kHz.
    #[test]
    fn its_loudness_follows_the_control() {
        for (level, volts, want) in [
            (0.05, 0.0, 0.291), (0.1, 0.0, 0.688), (0.25, 0.0, 1.958), (0.5, 0.0, 4.151), (0.75, 0.0, 6.374), (1.0, 0.0, 7.845), (0.0, 0.25, 0.622), (0.0, 0.5, 1.388),
            (0.0, 1.0, 2.982), (0.0, 1.5, 4.605), (0.1, 0.5, 2.250), (0.1, 1.5, 5.494),
        ] {
            // the plug-in's rate for a host at 44.1 kHz, and a fine one
            for sr in [88_200.0, 192e3] {
                let got = at(sr, 0.1, 1000.0, 0.5, level, volts)[0] / 0.1;
                println!("{level} {volts}: {got:.3} for {want}");
                assert!((got / want - 1.0).abs() < 0.03, "LEVEL {level}, {volts} V: {got:.3} for {want}");
            }
        }
        for (level, volts) in [(0.0, 0.0), (0.0, -1.0), (0.1, -1.0)] { assert!(played(0.1, 1000.0, 0.5, level, volts)[0] < 1e-3) }
    }
    /// Harmonics in volts, from quiet to where the amplifier stops.
    #[test]
    fn it_bends_loud_sounds_as_its_circuit() {
        for (volts, level, want) in [
            (2.0, 0.0, [0.028, 0.019, 0.015]), (4.0, 0.0, [0.210, 0.087, 0.079]), (8.0, 0.0, [0.640, 0.086, 0.090]), (4.0, 0.05, [1.133, 0.086, 0.021]), (8.0, 0.05, [1.984, 0.202, 0.094]),
            (4.0, 0.25, [7.815, 0.008, 0.006]), (8.0, 0.25, [10.873, 0.322, 2.051]), (2.0, 0.5, [8.299, 0.007, 0.001]), (4.0, 0.5, [11.458, 0.498, 3.226]),
        ] {
            let got = played(volts, 1000.0, 0.5, level, 0.0);
            println!("{volts} {level}: {got:.3?} for {want:?}");
            let slack = 0.12 * want[0] + 0.01;
            assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < slack), "{volts} V, LEVEL {level}: {got:.3?} for {want:?}");
        }
    }
    /// A loud sound through a shut channel charges C19, which is heard as a thump when the channel opens, and `settle` takes that away.
    #[test]
    fn a_loud_sound_charges_c19() {
        let mut c = Channel::new(96e3);
        let run = |c: &mut Channel, secs: f32, volts: f32, level: f32| {
            let n = (96e3 * secs) as usize;
            (0..n).map(|i| c.next(volts * (std::f32::consts::TAU * (i % 96) as f32 / 96.0).sin(), 0.5, level, 0.0)).sum::<f32>() / n as f32
        };
        run(&mut c, 3.0, 2.0, 0.0);
        let mut fresh = c.clone();
        let thump = run(&mut c, 0.01, 0.0, 0.25).abs();
        assert!(thump > 0.3, "{thump}");
        assert!(run(&mut c, 1.0, 0.0, 0.25).abs() < 0.1 && run(&mut c, 0.01, 0.0, 0.25).abs() < 0.01);
        fresh.settle();
        assert!(run(&mut fresh, 0.01, 0.0, 0.25).abs() < 1e-3);
    }
    #[test]
    fn its_filter_is_the_network() {
        // the numbers are from before the trimmer was set finely, all 0.7 % louder
        for (tone, hz, want) in [(0.0, 100.0, 2.488), (0.0, 1000.0, 1.404), (0.0, 8000.0, 0.055), (0.5, 100.0, 2.114), (0.5, 8000.0, 1.589), (1.0, 100.0, 0.229), (1.0, 1000.0, 1.377), (1.0, 8000.0, 1.715)] {
            let got = played(0.1, hz, tone, 0.25, 0.0)[0] / 0.1;
            println!("{tone} {hz}: {got:.3} for {want}");
            assert!((got - want).abs() < 0.05 * want + 0.01, "filter {tone}, {hz} Hz: {got:.3} for {want}");
        }
    }
}
