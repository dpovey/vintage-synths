//! The envelope shaper's way for the sound, from the VCS3's parts: EMS's drawing "Envelope shaper", board B. notes/gride71.md says what is assumed.
//!
//! An amplifier of two transistors takes a forty-sixth of the sound and makes it as much louder as the field-effect transistor from its emitter to 0 V conducts. The trapezoid
//! sets that, so the loudness goes evenly with the envelope's volts, not by decibels. What the amplifier lets past with that transistor shut is taken away again by PR7.

/// What the trapezoid has inside, in volts, where it rests and where it is all the way up: the breakdown of Q40's emitter, and its other junction.
const REST: f32 = 6.76;
const UP: f32 = -0.7;
/// Its row, past Q44: 0.79 times that, less the 1.86 V of R138 and R139 and a junction.
const ROW: [f32; 2] = [2.8, -3.05];

/// R151 of R152 and R151.
const PART: f32 = 220.0 / 10_220.0;
/// The field-effect transistor: where it shuts, and how well it conducts when it is wide open.
const PINCH: f32 = 2.75;
const OPEN: f32 = 1.5e-3;
/// PR13, set so that it has just shut where the trapezoid rests, and the volts at which D28 holds its gate.
const TRIM: f32 = 0.415;
/// What D28's leak takes off across PR13.
const LEAK: f32 = 0.024;
const HELD: f32 = -0.08;
/// R155 round the amplifier, R154 to the supply, and PR7, set for the least sound at rest.
const BACK: f32 = 47e3;
const FOOT: f32 = 1.0 / 120e3;
const ZERO: f32 = 1.0 / 1.55e6;
/// What the amplifier makes of an ampere at its emitter, in volts, and that emitter's own ohms.
const GAIN: f32 = 241e3;
const EMITTER: f32 = 400.0;
const C50: f32 = 16e-6;
/// The output's limits from where it rests.
const HIGHEST: f32 = 11.0;
const LOWEST: f32 = -5.6;

/// Volts of the trapezoid's row for its height, 0..1.
pub fn row(height: f32) -> f32 {
    ROW[0] + (ROW[1] - ROW[0]) * height
}

#[derive(Clone)]
pub struct Shaper {
    c50: f32,
    /// What an ampere adds to C50's volts in a step.
    adds: f32,
}
impl Shaper {
    /// What a pin's 2.7 k leaves at R152.
    pub const PIN: f32 = 10.22 / 12.92;
    pub fn new(sr: f32) -> Self {
        Self { c50: 0.0, adds: 1.0 / (C50 * sr) }
    }
    pub fn settle(&mut self) {
        self.c50 = 0.0;
    }
    /// Volts at the output for those at the input. `height` of the envelope, 0..1.
    #[inline]
    pub fn next(&mut self, x: f32, height: f32) -> f32 {
        let (y, c50) = self.look(x, height);
        self.c50 = c50;
        y
    }
    /// The same, and what C50 would hold, without going on.
    #[inline]
    pub fn look(&self, x: f32, height: f32) -> (f32, f32) {
        let gate = (TRIM * (REST + (UP - REST) * height) - LEAK).max(HELD);
        let open = (PINCH - gate).max(0.0);
        // the emitter follows the base, less what the current through it drops
        let whole = 1.0 + BACK * (OPEN / PINCH * open + FOOT + ZERO);
        let e = x * PART / (1.0 + EMITTER * whole / (GAIN + BACK));
        let drain = e - self.c50;
        // from either end, whichever is the lower
        let (a, b) = (open, (open + drain).max(0.0));
        let through = OPEN / (2.0 * PINCH) * (b * b - a * a);
        let y = (e + BACK * (through + e * (FOOT + ZERO) - x * ZERO)) / (1.0 + BACK / GAIN);
        (y.clamp(LOWEST, HIGHEST), self.c50 + self.adds * through)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth_dsp::bench;

    /// The height for volts inside.
    fn height(volts: f32) -> f32 {
        (volts - REST) / (UP - REST)
    }
    fn played(sr: f64, volts: f64, hz: f64, inside: f32) -> [f64; 3] {
        let mut c = Shaper::new(sr as f32);
        bench::harmonics(sr, hz, volts, 0.6, |x| c.next(x as f32, height(inside)) as f64)
    }
    /// Against ngspice (`scripts/vcs3_shaper_circuit.py`): the output over the input for 0.1 V at 1 kHz, by the trapezoid's volts inside.
    #[test]
    fn its_loudness_goes_evenly_with_the_envelope() {
        for (inside, want) in [(-0.7, 1.194), (0.0, 1.164), (0.5, 1.092), (1.0, 1.010), (2.0, 0.842), (3.0, 0.670), (4.0, 0.494), (5.0, 0.314), (6.0, 0.130), (6.4, 0.054), (6.75, 0.001)] {
            for sr in [88_200.0, 192e3] {
                let got = played(sr, 0.1, 1000.0, inside)[0] / 0.1;
                println!("{inside} V: {got:.3} for {want}");
                assert!((got - want).abs() < 0.02 * want + 0.002, "{inside} V: {got:.3} for {want}");
            }
        }
    }
    /// Harmonics in volts.
    #[test]
    fn it_bends_loud_sounds_as_its_circuit() {
        for (volts, inside, want) in [
            (4.0, -0.7, [4.735, 0.093, 0.016]), (8.0, -0.7, [7.608, 1.506, 0.583]), (4.0, 2.0, [3.357, 0.054, 0.003]), (8.0, 2.0, [6.349, 0.483, 0.216]), (4.0, 5.0, [1.252, 0.039, 0.0]),
            (8.0, 5.0, [2.475, 0.155, 0.0]), (4.0, 6.4, [0.190, 0.039, 0.0]), (8.0, 6.4, [0.269, 0.122, 0.019]), (8.0, 6.75, [0.063, 0.042, 0.022]),
        ] {
            let got = played(96e3, volts, 1000.0, inside);
            println!("{volts} V, {inside}: {got:.3?} for {want:?}");
            assert!(got.iter().zip(want).all(|(g, w): (&f64, f64)| (g - w).abs() < 0.08 * want[0] + 0.01), "{volts} V, {inside}: {got:.3?} for {want:?}");
        }
    }
    #[test]
    fn c50_takes_the_lowest_notes_down() {
        for (hz, inside, want) in [(20.0, -0.7, 0.814), (100.0, -0.7, 0.990), (20.0, 4.0, 0.956)] {
            let got = played(96e3, 0.1, hz, inside)[0] / played(96e3, 0.1, 1000.0, inside)[0];
            println!("{hz} Hz, {inside}: {got:.3} for {want}");
            assert!((got - want).abs() < 0.03);
        }
    }
    #[test]
    fn looking_ahead_changes_nothing() {
        let mut c = Shaper::new(96e3);
        for i in 0..1000 {
            let x = (i as f32 * 0.1).sin();
            let seen = c.look(x, 0.7).0;
            assert_eq!(seen, c.next(x, 0.7));
        }
    }
}
