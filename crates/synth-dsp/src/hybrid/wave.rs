//! A pulse wave whose edges are half cosines, and get wider as the cutoff comes down: they take up the low part first, so that at the note's own
//! frequency a sine is left, whatever the pulse's width, and below that it fades. Resonance adds a sine at the cutoff that starts anew at each edge and
//! dies away. A sawtooth is that pulse multiplied by a cosine at the note's frequency, so that an even pulse gives a sawtooth an octave up.
use super::{halved, turn};

/// The wave for one moment. All numbers may move in a straight line from one moment to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// The cutoff as a multiple of the note's frequency, 1 or more.
    ratio: f32,
    /// The high part of the pulse, 0..1.
    duty: f32,
    gain: f32,
    /// The resonance's sine at an edge, and how many times it halves in a cycle of the note.
    ring: f32,
    loss: f32,
}

impl Shape {
    /// `cutoff` and `note` in Hz, `highest` the cutoff that the sample rate allows, `duty` 0.5..0.97, `resonance` 0..1.
    pub fn new(cutoff: f32, note: f32, highest: f32, duty: f32, resonance: f32) -> Self {
        let ratio = cutoff.min(highest) / note;
        let gain = if ratio < 1.0 { ratio.max(0.0).powi(3) } else { 1.0 };
        let ratio = ratio.max(1.0);
        // sharper rings longer
        let r = resonance.clamp(0.0, 1.0);
        Self { ratio, duty, gain, ring: RING * r, loss: ratio * (2.2 * (1.0 - r) + 0.1) }
    }
    /// What to add for each of `n` steps on the way to `to`.
    pub fn toward(&self, to: &Self, n: f32) -> Self {
        let s = |a: f32, b: f32| (b - a) / n;
        Self { ratio: s(self.ratio, to.ratio), duty: s(self.duty, to.duty), gain: s(self.gain, to.gain), ring: s(self.ring, to.ring), loss: s(self.loss, to.loss) }
    }
    #[inline]
    pub fn step(&mut self, by: &Self) {
        self.ratio += by.ratio;
        self.duty += by.duty;
        self.gain += by.gain;
        self.ring += by.ring;
        self.loss += by.loss;
    }
    /// It can't be heard, now or ever if it stays like this.
    pub fn silent(&self) -> bool {
        self.gain < 1e-5
    }

    /// -1..1 without resonance. `phase` 0..1, from the start of the rising edge.
    #[inline]
    pub fn at(&self, phase: f32, saw: bool) -> f32 {
        let k = 2.0 * self.ratio;
        // the falling edge and the rising one after it need their time
        let d = self.duty.min(1.0 - 1.0 / k);
        let edge = |t: f32| {
            let x = t * k;
            if x <= 0.0 { 0.0 } else if x >= 1.0 { 1.0 } else { 0.5 - 0.5 * turn(0.5 * x + 0.25) }
        };
        let pulse = 2.0 * (1.0 + edge(phase) - edge(phase - d) - edge(phase + 1.0 - d)) - 1.0;
        let mut y = pulse;
        if self.ring > 1e-4 {
            let (t, length, sign) = if phase < d { (phase, d, 1.0) } else { (phase - d, 1.0 - d, -1.0) };
            // gone when the next edge comes, so that nothing jumps
            y += sign * self.ring * turn(self.ratio * t) * halved(self.loss * t) * (1.0 - t / length).max(0.0);
        }
        // both have an offset of their own unless the pulse is even: the saw's is what the pulse and the cosine have in common
        self.gain * if saw {
            let w = 1.0 / k;
            let blunt = if w > 0.499 { std::f32::consts::FRAC_PI_4 } else { turn(0.5 * w + 0.25) / (1.0 - 4.0 * w * w) };
            y * turn(phase - 0.5 * w + 0.25) - turn(d) * blunt * std::f32::consts::FRAC_1_PI
        } else { y - (2.0 * d - 1.0) }
    }
}
const RING: f32 = 1.1;

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 4096;
    /// The level of each harmonic, from a whole cycle.
    fn harmonics(s: &Shape, saw: bool, count: usize) -> Vec<f32> {
        let y: Vec<f32> = (0..N).map(|i| s.at(i as f32 / N as f32, saw)).collect();
        (0..=count).map(|h| {
            let (mut a, mut b) = (0.0f64, 0.0f64);
            for (i, y) in y.iter().enumerate() {
                let w = std::f64::consts::TAU * (h * i % N) as f64 / N as f64;
                a += *y as f64 * w.cos();
                b += *y as f64 * w.sin();
            }
            ((a * a + b * b).sqrt() * 2.0 / N as f64) as f32
        }).collect()
    }

    #[test]
    fn a_wide_open_pulse_is_a_square_and_a_closed_one_a_sine_that_fades() {
        let h = harmonics(&Shape::new(30000.0, 100.0, 1e6, 0.5, 0.0), false, 5);
        for (n, want) in [(1, 1.273), (2, 0.0), (3, 0.424), (4, 0.0), (5, 0.2546)] { assert!((h[n] - want).abs() < 0.01, "{n}: {h:?}") }
        assert!(h[0].abs() < 1e-3, "no offset");
        let h = harmonics(&Shape::new(100.0, 100.0, 1e6, 0.5, 0.0), false, 5);
        assert!(h[1] > 0.95 && h[2..].iter().all(|x| *x < 0.01), "{h:?}");
        let low = harmonics(&Shape::new(50.0, 100.0, 1e6, 0.5, 0.0), false, 5);
        assert!((h[1] / low[1] - 8.0).abs() < 0.1, "18 dB for an octave");
    }

    #[test]
    fn the_cutoff_takes_the_top_harmonics_first() {
        let (open, shut) = (harmonics(&Shape::new(1e5, 100.0, 1e6, 0.5, 0.0), false, 30), harmonics(&Shape::new(1000.0, 100.0, 1e6, 0.5, 0.0), false, 30));
        assert!(shut[1] / open[1] > 0.95 && shut[5] / open[5] > 0.6);
        assert!(shut[25] / open[25] < 0.15, "{}", shut[25] / open[25]);
    }

    #[test]
    fn resonance_lifts_the_harmonics_at_the_cutoff() {
        let at = |r| harmonics(&Shape::new(900.0, 100.0, 1e6, 0.5, r), false, 40);
        let (flat, sharp) = (at(0.0), at(1.0));
        assert!(sharp[9] > 2.5 * flat[9], "{} {}", sharp[9], flat[9]);
        assert!((sharp[1] / flat[1] - 1.0).abs() < 0.2);
    }

    #[test]
    fn a_saw_from_an_even_pulse_is_an_octave_up_and_a_narrow_pulse_brings_the_note_back() {
        let h = harmonics(&Shape::new(1e5, 100.0, 1e6, 0.5, 0.0), true, 6);
        assert!(h[1] < 0.01 && h[3] < 0.01, "{h:?}");
        assert!((h[4] / h[2] - 0.4).abs() < 0.02, "{h:?}");
        for (duty, cutoff) in [(0.75, 1e5), (0.6, 300.0), (0.97, 130.0), (0.8, 140.0)] {
            let h = harmonics(&Shape::new(cutoff, 100.0, 1e6, duty, 0.0), true, 6);
            assert!(h[1] > 0.1 && h[0].abs() < 2e-3, "{duty} {cutoff}: {h:?}");
        }
    }

    /// On a D-550's Soundtrack, of the greatest width, held harmonics are 0, -4, -9, -22, -31 and -33 dB at one key and 0, -11, -29, -52 and -42 at another: what
    /// is left of the pulse's low part is its two edges, so the cutoff alone gives all of them.
    #[test]
    fn at_a_low_cutoff_the_edges_are_all_that_is_left_of_the_low_part() {
        for (ratio, want) in [(2.3, [0.0, -2.8, -9.7, -23.0, -33.0]), (1.37, [0.0, -11.0, -30.0, -47.0, -41.0])] {
            let [wide, wider] = [0.88, 0.97].map(|duty| harmonics(&Shape::new(100.0 * ratio, 100.0, 1e6, duty, 0.0), false, 5));
            for n in 1..=5 {
                let db = 20.0 * (wide[n] / wide[1]).log10();
                assert!((db - want[n - 1]).abs() < 2.0, "{ratio} {n}: {db}");
                assert!((wide[n] - wider[n]).abs() < 1e-4, "{ratio} {n}");
            }
        }
        // at the note's own frequency even a narrow pulse is a sine at full level, and the saw one an octave up
        let shut = Shape::new(100.0, 100.0, 1e6, 0.97, 0.0);
        let (square, saw) = (harmonics(&shut, false, 4), harmonics(&shut, true, 4));
        assert!(square[1] > 0.95 && square[2] < 1e-3 && saw[1] < 1e-3 && saw[2] > 0.45, "{square:?} {saw:?}");
    }

    #[test]
    fn it_never_jumps_and_never_breaks() {
        for duty in [0.5, 0.7, 0.97] {
            for (cutoff, resonance) in [(100.0, 0.0), (400.0, 1.0), (3000.0, 0.5), (0.0, 1.0)] {
                for saw in [false, true] {
                    let s = Shape::new(cutoff, 100.0, 1e6, duty, resonance);
                    let y: Vec<f32> = (0..=20000).map(|i| s.at((i % 20000) as f32 / 20000.0, saw)).collect();
                    let jump = y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
                    assert!(jump < 0.03 && y.iter().all(|x| x.abs() < 3.2), "{duty} {cutoff} {resonance} {saw}: {jump}");
                }
            }
        }
    }
}
