//! The ring modulators from their parts (32/00/2), in `synth_dsp::matrix_ring`.
//!
//! A bends as a pair of transistors does. B has a resistor at each emitter and is clean for longer, until its pair has no volts left: its bases rest at 0 V and its collectors
//! hardly above. Past some 2 V at B it conducts straight through, and B itself comes out.

use super::ring_code;
use synth_dsp::{made::Made, matrix_ring::{MatrixRing, Parts}};

static PARTS: Parts = Parts {
    minus: 12.0,
    base: None,
    feed: (0.0, 8.2e3),
    out: 680.0,
    // which isn't on this drawing
    level: 10e3,
    // a little of A and of B is left
    pair: 5.5,
    four: (1.25e6, 120e3),
    null: (-8e3, 2e3),
    written: ring_code::WRITTEN,
};

#[derive(Clone)]
pub struct Ring(MatrixRing);

impl Ring {
    /// Makes the sum and the difference of two sines of a volt fill the row as the other modules do; the original has a level control.
    pub const LOUD: f32 = 0.188;

    pub fn new(sample_rate: f32) -> Self {
        static MADE: Made<MatrixRing> = Made::new();
        Self(MADE.at(sample_rate, || MatrixRing::new(&PARTS, sample_rate)))
    }
    /// As it is after a while with nothing at its inputs.
    pub fn settle(&mut self) {
        self.0.settle();
    }
    pub fn renew(&mut self) { self.0.renew() }
    /// Volts at A and B, and at the output amplifier. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: [f32; 2]) -> f32 {
        Self::LOUD * self.0.next(x)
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
    /// For `synthi_ring_circuit.py wiring`.
    #[test]
    fn netlist() {
        synth_dsp::bench::hand_over(&MatrixRing::netlist(&PARTS));
    }
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_ring_modulator() {
        synth_dsp::bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/ring_code.rs"), "ring.rs", |rate| MatrixRing::new(&PARTS, rate as f32).steps().clone());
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
            assert!(r.0.missed() == (0, 0) && most > 0.1 && most < 5.0);
        } }
    }
    /// What isn't a number costs a sample and doesn't click.
    #[test]
    fn a_missed_sample_does_not_click() {
        let mut r = Ring::new(96e3);
        let mut most = 0.0f32;
        for i in 0..50_000 { most = most.max(r.next([if i == 500 { f32::NAN } else { 0.0 }, 0.0]).abs()) }
        assert!(r.0.missed().0 == 1 && most < 1e-3, "{:?} missed, {most} V", r.0.missed());
    }
    /// `cargo test --release -p deske71 what_a_ring -- --ignored --nocapture`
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
}
