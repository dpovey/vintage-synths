//! Oscillators whose shape is a knob: a sine that bends into a row of arches, and a triangle that leans until it is a saw, with a
//! rectangle as wide as its rise. Like `Vco`, they put every step and corner at its exact time between samples and are one sample late.

use crate::vco::Smear;
use std::f32::consts::{FRAC_PI_2, PI};

const HIGHEST: f32 = 0.45;

/// A sine and a saw from one cycle.
#[derive(Clone, Default)]
pub struct Bent {
    phase: f32,
    last: [f32; 3],
}

/// The sine is a triangle whose tips a circuit rounds off. Off centre, one tip gets rounder and the other stays sharp: -1..1 from the
/// triangle's -1..1, always reaching both ends, and its slope there.
#[inline]
fn bent(tri: f32, bend: f32) -> (f32, f32) {
    let off = -0.5 * bend;
    let wide = 1.0 - off.abs();
    let x = FRAC_PI_2 * (tri * wide + off);
    // from one end of the arch to the other
    let (lo, hi) = ((FRAC_PI_2 * (off - wide)).sin(), (FRAC_PI_2 * (off + wide)).sin());
    let scale = 2.0 / (hi - lo);
    ((x.sin() - lo) * scale - 1.0, x.cos() * FRAC_PI_2 * wide * scale)
}

impl Bent {
    /// The mean that a bent sine has, for whoever wants it without.
    pub fn mean(bend: f32) -> f32 {
        let off = -0.5 * bend;
        let wide = 1.0 - off.abs();
        let ((lo, a), (hi, b)) = ((FRAC_PI_2 * (off - wide)).sin_cos(), (FRAC_PI_2 * (off + wide)).sin_cos());
        ((a - b) / (PI * wide) - lo) * 2.0 / (hi - lo) - 1.0
    }
    pub fn at_phase(phase: f32) -> Self {
        Self { phase, ..Self::default() }
    }
    /// The sine and the rising saw, -1..1. `dt`: frequency over sample rate. `bend`: 0 is a pure sine, 1 has its sharp tips at the top,
    /// -1 at the bottom.
    #[inline]
    pub fn next(&mut self, dt: f32, bend: f32) -> [f32; 2] {
        let dt = dt.clamp(1e-9, HIGHEST);
        let mut out = self.last;
        let mut s = Smear::new(&mut out);
        self.phase += dt;
        let half = self.phase - dt < 0.5 && self.phase >= 0.5;
        // the triangle turns at the top half way, and at the bottom where the saw drops
        if half { s.corner(0, -8.0 * dt * bent(1.0, bend).1, (self.phase - 0.5) / dt) }
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            let d = self.phase / dt;
            s.corner(0, 8.0 * dt * bent(-1.0, bend).1, d);
            s.step(1, -2.0, d);
        }
        let mut after = s.after;
        let tri = if self.phase < 0.5 { 4.0 * self.phase - 1.0 } else { 3.0 - 4.0 * self.phase };
        after[0] += bent(tri, bend).0;
        after[1] += 2.0 * self.phase - 1.0;
        self.last = after;
        [out[0], out[1]]
    }
    /// The same, with the cycle started again `sync` samples before the newest one (0..1), if there is that.
    #[inline]
    pub fn synced(&mut self, dt: f32, bend: f32, sync: Option<f32>) -> [f32; 2] {
        let Some(d) = sync else { return self.next(dt, bend) };
        let (dt, d) = (dt.clamp(1e-9, HIGHEST), d.clamp(0.0, 1.0));
        let mut out = self.last;
        let mut s = Smear::new(&mut out);
        self.advance(1.0 - d, d, dt, bend, &mut s);
        // everything goes to where a cycle begins: the bottom of the triangle and of the saw
        let (tri, up) = if self.phase < 0.5 { (4.0 * self.phase - 1.0, 1.0) } else { (3.0 - 4.0 * self.phase, -1.0) };
        let ((was, slope), foot) = (bent(tri, bend), bent(-1.0, bend).1);
        s.step(0, -1.0 - was, d);
        s.corner(0, 4.0 * dt * (foot - up * slope), d);
        s.step(1, -2.0 * self.phase, d);
        self.phase = 0.0;
        self.advance(d, 0.0, dt, bend, &mut s);
        let mut after = s.after;
        let tri = if self.phase < 0.5 { 4.0 * self.phase - 1.0 } else { 3.0 - 4.0 * self.phase };
        after[0] += bent(tri, bend).0;
        after[1] += 2.0 * self.phase - 1.0;
        self.last = after;
        [out[0], out[1]]
    }
    /// Part of a sample, `len` long and ending `rest` before the newest one, with its turns.
    #[inline]
    fn advance(&mut self, len: f32, rest: f32, dt: f32, bend: f32, s: &mut Smear) {
        let was = self.phase;
        self.phase += dt * len;
        if was < 0.5 && self.phase >= 0.5 { s.corner(0, -8.0 * dt * bent(1.0, bend).1, rest + (self.phase - 0.5) / dt) }
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            let d = rest + self.phase / dt;
            s.corner(0, 8.0 * dt * bent(-1.0, bend).1, d);
            s.step(1, -2.0, d);
        }
    }
}

/// A triangle and a rectangle that lean together.
#[derive(Clone, Default)]
pub struct Leaning {
    phase: f32,
    /// The rectangle is up. The rise can move past the phase between two samples.
    high: bool,
    last: [f32; 3],
}

impl Leaning {
    pub fn at_phase(phase: f32) -> Self {
        Self { phase, high: phase < 0.5, ..Self::default() }
    }
    /// The triangle and the rectangle, -1..1. `rise`: the share of the cycle for which the triangle rises and the rectangle is high,
    /// 0.01 to 0.99.
    #[inline]
    pub fn next(&mut self, dt: f32, rise: f32) -> [f32; 2] {
        let dt = dt.clamp(1e-9, HIGHEST);
        let w = rise.clamp(0.01, 0.99);
        let mut out = self.last;
        let mut s = Smear::new(&mut out);
        if (self.phase < w) != self.high {
            s.step(1, if self.high { -2.0 } else { 2.0 }, 1.0);
            self.high = !self.high;
        }
        let turn = 2.0 * dt * (1.0 / w + 1.0 / (1.0 - w));
        self.phase += dt;
        let top = |s: &mut Smear, at: f32| {
            let d = ((at - w) / dt).clamp(0.0, 1.0);
            s.corner(0, -turn, d);
            s.step(1, -2.0, d);
        };
        if self.high && self.phase >= w {
            top(&mut s, self.phase);
            self.high = false;
        }
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            let d = self.phase / dt;
            s.corner(0, turn, d);
            s.step(1, 2.0, d);
            // so fast that the next turn is in the same sample
            self.high = self.phase < w;
            if !self.high { top(&mut s, self.phase) }
        }
        let mut after = s.after;
        after[0] += if self.high { 2.0 * self.phase / w - 1.0 } else { 1.0 - 2.0 * (self.phase - w) / (1.0 - w) };
        after[1] += if self.high { 1.0 } else { -1.0 };
        self.last = after;
        [out[0], out[1]]
    }
    /// The same, with the cycle started again `sync` samples before the newest one (0..1), if there is that.
    #[inline]
    pub fn synced(&mut self, dt: f32, rise: f32, sync: Option<f32>) -> [f32; 2] {
        let Some(d) = sync else { return self.next(dt, rise) };
        let (dt, d, w) = (dt.clamp(1e-9, HIGHEST), d.clamp(0.0, 1.0), rise.clamp(0.01, 0.99));
        let mut out = self.last;
        let mut s = Smear::new(&mut out);
        if (self.phase < w) != self.high {
            s.step(1, if self.high { -2.0 } else { 2.0 }, 1.0);
            self.high = !self.high;
        }
        self.advance(1.0 - d, d, dt, w, &mut s);
        let height = |phase: f32| if phase < w { 2.0 * phase / w - 1.0 } else { 1.0 - 2.0 * (phase - w) / (1.0 - w) };
        s.step(0, -1.0 - height(self.phase), d);
        if !self.high {
            s.corner(0, 2.0 * dt * (1.0 / w + 1.0 / (1.0 - w)), d);
            s.step(1, 2.0, d);
        }
        (self.phase, self.high) = (0.0, true);
        self.advance(d, 0.0, dt, w, &mut s);
        let mut after = s.after;
        after[0] += height(self.phase);
        after[1] += if self.high { 1.0 } else { -1.0 };
        self.last = after;
        [out[0], out[1]]
    }
    /// Part of a sample, `len` long and ending `rest` before the newest one, with its turns.
    #[inline]
    fn advance(&mut self, len: f32, rest: f32, dt: f32, w: f32, s: &mut Smear) {
        let turn = 2.0 * dt * (1.0 / w + 1.0 / (1.0 - w));
        let mut left = dt * len;
        // a turn at the top, one at the foot, and perhaps the next top
        for _ in 0..3 {
            let to = if self.high { w } else { 1.0 };
            if self.phase + left < to { break }
            left = (left - (to - self.phase)).max(0.0);
            let d = (rest + left / dt).clamp(0.0, 1.0);
            let up = if self.high { -1.0 } else { 1.0 };
            s.corner(0, up * turn, d);
            s.step(1, 2.0 * up, d);
            self.phase = if self.high { w } else { 0.0 };
            self.high = !self.high;
        }
        self.phase = (self.phase + left).min(0.999_999);
    }
}

#[cfg(test)]
fn harmonic(x: &[f32], cycles: f64, n: f64) -> f64 {
    let len = x.len() as f64;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
        let a = std::f64::consts::TAU * cycles * n * i as f64 / len;
        (re + *v as f64 * a.cos(), im + *v as f64 * a.sin())
    });
    2.0 * (re * re + im * im).sqrt() / len
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 96000;
    const HZ: f64 = 440.0;
    fn bent_at(bend: f32) -> [Vec<f32>; 2] {
        let mut o = Bent::default();
        let x: Vec<_> = (0..N).map(|_| o.next(HZ as f32 / N as f32, bend)).collect();
        [0, 1].map(|i| x.iter().map(|v| v[i]).collect())
    }
    fn leaning_at(rise: f32, hz: f64) -> [Vec<f32>; 2] {
        let mut o = Leaning::default();
        let x: Vec<_> = (0..N).map(|_| o.next(hz as f32 / N as f32, rise)).collect();
        [0, 1].map(|i| x.iter().map(|v| v[i]).collect())
    }
    fn ends(x: &[f32]) -> (f32, f32) {
        x.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)))
    }

    #[test]
    fn the_sine_is_pure_in_the_middle_and_gains_even_harmonics_either_way() {
        let x = &bent_at(0.0)[0];
        for n in 2..9 { assert!(harmonic(x, HZ, n as f64) < 2e-4, "harmonic {n}: {}", harmonic(x, HZ, n as f64)) }
        for bend in [-1.0, 1.0] {
            let x = &bent_at(bend)[0];
            let h = [1.0, 2.0, 3.0].map(|n| harmonic(x, HZ, n));
            assert!(h[0] > 0.7 && h[1] > 0.1, "{h:?}");
            let (lo, hi) = ends(x);
            assert!((lo + 1.0).abs() < 0.02 && (hi - 1.0).abs() < 0.02, "still reaches both ends: {lo} {hi}");
            // the sharp tip is where it is briefest
            let share = x.iter().filter(|v| **v > 0.0).count() as f32 / N as f32;
            assert!(if bend > 0.0 { share < 0.4 } else { share > 0.6 }, "above the middle for {share}");
        }
    }

    #[test]
    fn the_triangle_leans_to_a_saw_and_the_rectangle_widens_with_it() {
        for rise in [0.02, 0.25, 0.5, 0.9] {
            let [tri, rect] = leaning_at(rise, 100.0);
            let high = rect.iter().filter(|v| **v > 0.0).count() as f32 / N as f32;
            assert!((high - rise).abs() < 0.005, "high for {high} at {rise}");
            let rising = tri.windows(2).filter(|w| w[1] > w[0]).count() as f32 / N as f32;
            assert!((rising - rise).abs() < 0.01, "rising for {rising} at {rise}");
            let (lo, hi) = ends(&tri);
            assert!(lo > -1.02 && lo < -0.9 && hi < 1.02 && hi > 0.9, "{lo} {hi}");
        }
        assert!(harmonic(&leaning_at(0.5, HZ)[0], HZ, 2.0) < 1e-3, "an even triangle has no even harmonics");
    }

    #[test]
    fn what_folds_back_stays_low() {
        // 5001 Hz at 96 kHz: whatever is not a multiple of it has folded
        let hz = 5001.0;
        let mut o = Bent::default();
        let sine: Vec<f32> = (0..N).map(|_| o.next(hz as f32 / N as f32, 1.0)[0]).collect();
        for (name, x) in [("bent", sine), ("triangle", leaning_at(0.03, hz)[0].clone()), ("rectangle", leaning_at(0.2, hz)[1].clone())] {
            for n in 20..26 {
                let folded = N as f64 - n as f64 * hz;
                if folded.abs() > 20_000.0 { continue }
                let bin: f64 = harmonic(&x, folded.abs(), 1.0);
                assert!(bin < 6e-3, "{name}: harmonic {n} is back at {folded} Hz with {bin}");
            }
        }
    }

    #[test]
    fn nothing_breaks_at_the_ends() {
        let (mut a, mut b) = (Bent::default(), Leaning::default());
        let mut n = crate::Noise::new(4);
        for _ in 0..200_000 {
            let dt = n.next().abs() * 2.0;
            for v in a.next(dt, n.next()).into_iter().chain(b.next(dt, n.next())) { assert!(v.is_finite() && v.abs() < 40.0, "{v}") }
        }
    }

    #[test]
    fn started_again_by_another_it_has_the_others_pitch_and_little_folds_back() {
        // 3 cycles and a bit for each of the other's: only its multiples of 701 Hz are left
        let (slave, master) = (2317.0f32, 701.0f64);
        for (name, bend) in [("bent", 0.4), ("leaning", 0.3)] {
            let (mut a, mut b) = (Bent::default(), Leaning::default());
            let mut phase = 0.0f64;
            let x: Vec<[f32; 2]> = (0..N).map(|_| {
                phase += master / N as f64;
                let sync = (phase >= 1.0).then(|| { phase -= 1.0; (phase * N as f64 / master) as f32 });
                if name == "bent" { a.synced(slave / N as f32, bend, sync) } else { b.synced(slave / N as f32, bend, sync) }
            }).collect();
            for wave in 0..2 {
                let y: Vec<f32> = x.iter().map(|v| v[wave]).collect();
                let own = (1..12).map(|n| harmonic(&y, master, n as f64)).fold(0.0, f64::max);
                assert!(own > 0.2, "{name} {wave}: {own}");
                for n in 110..135 {
                    let folded = (N as f64 - n as f64 * master).abs();
                    let bin = harmonic(&y, folded, 1.0);
                    assert!(bin < 6e-3, "{name} {wave}: {bin} at {folded} Hz");
                }
                assert!(y.iter().all(|v| v.abs() < 1.3), "{name} {wave}");
            }
        }
    }

    #[test]
    fn started_again_at_any_time_nothing_breaks() {
        let (mut a, mut b) = (Bent::default(), Leaning::default());
        let mut n = crate::Noise::new(4);
        for _ in 0..200_000 {
            let (dt, sync) = (n.next().abs() * 0.6, (n.next() > 0.0).then(|| n.next().abs()));
            for v in a.synced(dt, n.next(), sync).into_iter().chain(b.synced(dt, n.next().abs(), sync)) { assert!(v.is_finite() && v.abs() < 40.0, "{v}") }
        }
    }

    /// A step that isn't smoothed is 2 high from one sample to the next.
    #[test]
    fn a_rise_that_is_moved_makes_no_raw_steps() {
        let mut o = Leaning::default();
        let mut last = 0.0;
        for i in 0..48000 {
            let y = o.next(100.3 / 48000.0, 0.5 + 0.45 * (i as f32 * 0.31).sin())[1];
            assert!((y - last).abs() < 1.8, "{i}: {last} to {y}");
            last = y;
        }
    }
}
