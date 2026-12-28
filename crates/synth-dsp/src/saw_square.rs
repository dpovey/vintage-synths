//! An oscillator that is a saw, and a square that one transistor makes from that saw. The transistor switches on a slope, so the
//! square's width drifts with the pitch, and the capacitor that feeds it lets its top sink.

use crate::vco::Vco;

#[derive(Clone, Default)]
pub struct SawSquare(Vco);

/// The share of the cycle the square is high: a little under half at 65 Hz, less the higher it plays.
#[inline]
pub fn width(hz: f32) -> f32 {
    (0.48 - 0.046 * (hz / 65.4).log2()).clamp(0.2, 0.6)
}
/// Where the top is after this many seconds, from 1.
#[inline]
fn sunk(s: f32) -> f32 {
    0.6 + 0.4 * (-s / 0.007).exp()
}
/// The square's height in saws.
const HEIGHT: f32 = 0.55;

impl SawSquare {
    /// Within -1..1; run it oversampled.
    #[inline]
    pub fn next(&mut self, hz: f32, square: bool, sample_rate: f32) -> f32 {
        let dt = hz / sample_rate;
        if !square { return self.0.next(dt, 0.5, None).saw }
        let w = width(hz);
        // the oscillator is a sample late, so this is where the value it gives belongs
        let phase = self.0.phase();
        let pulse = 0.5 * (self.0.next(dt, w, None).pulse + 2.0 * w);
        // low, the top's height does not matter, but it is back before the next one
        let top = if phase < w + 2.0 * dt { sunk(phase.min(w) / hz) } else { 1.0 };
        HEIGHT * 2.0 * (pulse * top - 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;
    fn cycles(hz: f32, square: bool) -> Vec<f32> {
        let mut o = SawSquare::default();
        (0..SR as usize).map(|_| o.next(hz, square, SR)).collect()
    }

    #[test]
    fn the_square_narrows_upwards_and_its_top_sinks() {
        for (hz, wide) in [(65.4, 0.48), (110.0, 0.445), (440.0, 0.354)] {
            let y = cycles(hz, true);
            let high = y.iter().filter(|x| **x > -0.2).count() as f32 / y.len() as f32;
            assert!((high - wide).abs() < 0.01, "{hz}: {high}");
        }
        let y = cycles(50.0, true);
        let up = y.windows(2).position(|w| w[0] < -0.4 && w[1] > -0.4).unwrap();
        let end = up + (0.47 * SR / 50.0) as usize;
        assert!(y[up + 4] > 0.5 && (0.20..0.25).contains(&y[end]), "{} then {}", y[up + 4], y[end]);
        // no spike at either edge
        assert!(y.iter().all(|x| (-0.57..0.57).contains(x)));
    }

    #[test]
    fn aliases_stay_low() {
        // 1661 Hz: no harmonic falls on 700 Hz
        for square in [false, true] {
            let y = cycles(1661.0, square);
            let level = |hz: f64| {
                let (re, im) = y.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
                    let a = std::f64::consts::TAU * hz * i as f64 / SR as f64;
                    let w = *v as f64 * (1.0 - (std::f64::consts::TAU * i as f64 / y.len() as f64).cos());
                    (re + w * a.cos(), im + w * a.sin())
                });
                re.hypot(im)
            };
            let worst = (1..80).map(|i| 101.0 * i as f64).filter(|hz| { let k = (hz / 1661.0).round(); (hz - k * 1661.0).abs() > 40.0 && *hz > 40.0 }).map(level).fold(0.0, f64::max);
            assert!(20.0 * (worst / level(1661.0)).log10() < -60.0, "{square}: {}", 20.0 * (worst / level(1661.0)).log10());
        }
    }
}
