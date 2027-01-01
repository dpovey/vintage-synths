//! The ring modulator from the VCS3's parts, in `synth_dsp::matrix_ring`: EMS's drawing "Ring modulator", board B. notes/gride71.md says what is assumed.
//!
//! A bends as a pair of transistors does, early; B has a resistor at each emitter and is clean for longer. The Synthi 100 lets a loud B through; here a volt under B's pair keeps
//! it balanced to some 3 V.

use crate::ring_code;
use synth_dsp::{made::Made, matrix_ring::{MatrixRing, Parts}};

static PARTS: Parts = Parts {
    minus: 9.0,
    base: Some(220.0),
    feed: (12.0, 27e3),
    out: 1.2e3,
    level: 5e3,
    // what the Handbook says is left of either input, 50 dB below two sines as loud as it takes
    pair: 13.0,
    four: (50e3, 155.0),
    null: (-8e3, 3e3),
    written: ring_code::WRITTEN,
};

#[derive(Clone)]
pub struct Ring(MatrixRing);

impl Ring {
    /// What a pin's 2.7 k leaves of a row's volts across an input's 10 k.
    pub const PIN: f32 = 10.0 / 12.7;

    pub fn new(sample_rate: f32) -> Self {
        static MADE: Made<MatrixRing> = Made::new();
        Self(MADE.at(sample_rate, || MatrixRing::new(&PARTS, sample_rate)))
    }
    /// As it is after a while with nothing at its inputs.
    pub fn settle(&mut self) {
        self.0.settle();
    }
    pub fn renew(&mut self) { self.0.renew() }
    /// Volts at A and B, and at the top of its level knob. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: [f32; 2]) -> f32 {
        self.0.next(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// After a reset a copy is as a new one after its own, and it is as one that came to rest by itself at odd rates too.
    #[test]
    fn copies_start_anew_and_at_odd_rates() {
        let alone = |sr: f32| Ring(MatrixRing::new(&PARTS, sr));
        let play = |f: &mut Ring| -> Vec<f32> {
            let mut noise = synth_dsp::Noise::new(7);
            (0..3000).map(|i| f.next([5.0 * noise.next(), (0.05 * i as f32).sin()])).collect()
        };
        for sr in [2e3, 22.05e3, 96001.5, 1.536e6] {
            let (mut a, mut b) = (alone(sr), Ring::new(sr));
            assert!(play(&mut a) == play(&mut b), "{sr}");
            a.renew();
            b.renew();
            assert!(play(&mut a) == play(&mut b) && play(&mut Ring::new(sr)) == play(&mut alone(sr)), "{sr} after a reset");
        }
    }
    /// A copy is as one that came to rest by itself.
    #[test]
    fn copies_are_fresh() {
        synth_dsp::bench::copies_are_fresh(&[88.2e3, 96e3, 192e3], |sr| Ring(MatrixRing::new(&PARTS, sr)), Ring::new, |r| {
            let mut noise = synth_dsp::Noise::new(7);
            (0..5000).map(|i| r.next([5.0 * noise.next(), (0.05 * i as f32).sin()])).collect()
        });
    }
    /// For `vcs3_ring_circuit.py wiring`.
    #[test]
    fn netlist() {
        synth_dsp::bench::hand_over(&MatrixRing::netlist(&PARTS));
    }
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_ring_modulator() {
        synth_dsp::bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/ring_code.rs"), "ring.rs", |rate| MatrixRing::new(&PARTS, rate as f32).steps().clone());
    }
    /// Loud noise at both inputs, and whatever a column can hold.
    #[test]
    fn nothing_is_missed() {
        for sr in [88.2e3, 96e3, 384e3] { for level in [1.0, 5.0, 15.0] {
            let (mut r, mut noise) = (Ring::new(sr), synth_dsp::Noise::new(5));
            let (mut most, mut rounds) = (0.0f32, 0);
            for _ in 0..50_000 {
                most = most.max(r.next([level * noise.next(), level * noise.next()]).abs());
                rounds += r.0.rounds();
            }
            println!("{sr}, {level} V: {most} V, {:.2} rounds, {} strayed, {:?} missed", rounds as f32 / 5e4, r.0.steps().strayed, r.0.missed());
            assert!(r.0.missed() == (0, 0) && most > 0.5 && most < 14.0);
        } }
    }
    /// What isn't a number costs a sample and doesn't click.
    #[test]
    fn a_missed_sample_does_not_click() {
        let mut r = Ring::new(96e3);
        let mut most = 0.0f32;
        for i in 0..50_000 { most = most.max(r.next([if i == 500 { f32::NAN } else { 0.0 }, 0.0]).abs()) }
        assert!(r.0.missed().0 == 1 && most < 5e-3, "{:?} missed, {most} V", r.0.missed());
    }
    /// `cargo test --release -p gride71 what_a_ring -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn what_a_ring_modulator_costs() {
        let mut noise = synth_dsp::Noise::new(5);
        for (name, sine, loud) in [("at rest", 0.0, 0.0), ("sines of 1 V", 1.0, 0.0), ("sines of 5 V", 5.0, 0.0), ("the noise generator's", 0.0, 0.87), ("noise of 5 V", 0.0, 5.0), ("noise of 15 V", 0.0, 15.0)] {
            let mut r = Ring::new(96e3);
            let x: Vec<[f32; 2]> = (0..96_000).map(|i| [1000.0, 300.0].map(|hz| sine * (std::f64::consts::TAU * hz * i as f64 / 96e3).sin() as f32 + loud * noise.next())).collect();
            let start = std::time::Instant::now();
            for x in x { std::hint::black_box(r.next(x)); }
            println!("{name}: {:.1} % of a core at 48 kHz", 100.0 * start.elapsed().as_secs_f64());
        }
    }
    /// Against `scripts/vcs3_ring_circuit.py`: every 37th sample from the 7,200th of two sines from rest.
    #[test]
    fn the_ring_modulator_is_its_circuit() {
        const SR: f32 = 96000.0;
        let play = |a: f32, ha: f64, b: f32, hb: f64, seconds: f64| -> Vec<f32> {
            let mut r = Ring::new(SR);
            let sine = |v: f32, hz: f64, i: usize| v * (std::f64::consts::TAU * (hz * i as f64 / SR as f64).fract()).sin() as f32;
            (0..(seconds * SR as f64) as usize).map(|i| r.next([sine(a, ha, i), sine(b, hb, i)])).collect()
        };
        for (a, ha, b, hb, want) in [
            (0.2, 1000.0, 0.2, 300.0, [0.0001, 0.1762, -0.3897, 0.2672, -0.0240, 0.0848, -0.3373, 0.3437, -0.0860]),
            (1.0, 1000.0, 1.0, 300.0, [-0.0128, 3.2970, -4.5817, 4.2396, -0.5751, 1.8452, -4.5094, 4.7153, -1.9090]),
            (3.0, 1000.0, 3.0, 300.0, [-0.2101, 5.6393, -4.8087, 5.7357, -3.8428, 5.2184, -4.8190, 5.7374, -4.8328]),
            (8.0, 1000.0, 8.0, 300.0, [-3.7031, 6.5785, -3.9860, 6.5890, -4.0037, 6.4990, -4.0029, -3.9874, -3.9764]),
            (1.0, 100.0, 2.0, 5000.0, [-0.0253, -2.1187, -3.3528, -4.0984, -4.4878, -4.5912, -4.4311, 0.8480, 4.6273]),
            (0.0, 1000.0, 2.0, 300.0, [-0.0003, -0.0066, -0.0074, -0.0078, -0.0044, 0.0077, 0.0069, 0.0064, 0.0058]),
            (2.0, 1000.0, 0.0, 300.0, [-0.0003, 0.0082, -0.0072, 0.0110, -0.0055, -0.0073, 0.0101, -0.0070, 0.0090]),
        ] {
            let y = play(a, ha, b, hb, 0.08);
            let most = want.iter().fold(0.0f32, |m, w: &f32| m.max(w.abs()));
            for (i, w) in want.into_iter().enumerate() {
                let got = y[7200 + 37 * i];
                println!("{a} V, {b} V: {got:.4} for {w}");
                assert!((got - w).abs() < 0.0005 + 0.002 * most, "{a} V, {b} V: {got} for {w}");
            }
        }
        // the sum in volts, and in decibels below it: A, B, 3A + B and A + 3B
        for (a, b, sum, below) in [
            (0.05, 0.05, 0.0125, [-27.4, -28.0, -70.9, -78.7]),
            (0.4, 0.4, 0.7429, [-45.7, -46.5, -35.2, -41.1]),
            (0.75, 0.75, 2.1226, [-52.2, -52.7, -25.2, -26.5]),
            (1.0, 1.0, 2.9409, [-56.0, -55.5, -20.7, -18.9]),
            (3.0, 3.0, 4.1373, [-47.3, -36.3, -11.1, -10.2]),
            (0.05, 3.0, 0.2209, [-57.4, -28.0, -63.8, -10.4]),
            (3.0, 0.05, 0.2616, [-27.3, -56.1, -11.8, -78.1]),
            (5.0, 5.0, 3.0204, [-7.0, -4.6, -9.6, -3.6]),
        ] {
            let y = &play(a, 1000.0, b, 300.0, 0.3)[19_200..];
            let part = |hz: f64| {
                let (s, c) = y.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, y)| { let t = (std::f64::consts::TAU * (hz * i as f64 / SR as f64).fract()).sin_cos(); (s + *y as f64 * t.0, c + *y as f64 * t.1) });
                2.0 * s.hypot(c) / y.len() as f64
            };
            let whole = part(1300.0);
            assert!((whole / sum - 1.0).abs() < 0.01, "A {a}, B {b}: {whole} V for {sum}");
            for (hz, want) in [1000.0, 300.0, 3300.0, 1900.0].into_iter().zip(below) {
                let got = 20.0 * (part(hz) / whole).log10();
                println!("A {a}, B {b}: {hz} Hz {got:.1} dB for {want}");
                assert!(if want > -65.0 { (got - want as f64).abs() < 0.6 } else { got < -65.0 }, "A {a}, B {b}: {hz} Hz {got:.1} dB for {want}");
            }
        }
    }
}
