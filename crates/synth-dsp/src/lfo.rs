use crate::Noise;

/// The two-part circuit: an integrator that a square drives up and down between -1 and 1. Unlike `Lfo`'s, its triangle
/// can be sent back to the middle, which leaves the square, and so the direction, alone.
#[derive(Clone, Default)]
pub struct IntegratorLfo {
    tri: f32,
    /// The square is high while the triangle falls.
    high: bool,
}

impl IntegratorLfo {
    /// The triangle, the square, and whether the square just rose.
    #[inline]
    pub fn next(&mut self, hz: f32, sr: f32) -> (f32, bool, bool) {
        let step = (4.0 * hz / sr).min(1.0);
        self.tri += if self.high { -step } else { step };
        let mut rose = false;
        if self.tri.abs() >= 1.0 {
            // what is left over goes the other way
            self.tri = self.tri.signum() * 2.0 - self.tri;
            rose = !self.high;
            self.high = !self.high;
        }
        (self.tri, self.high, rose)
    }
    pub fn restart_triangle(&mut self) {
        self.tri = 0.0;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LfoShape {
    Triangle,
    Square,
    /// A new random level each cycle.
    Random,
    Noise,
    Sine,
    /// Rises, then drops back.
    Saw,
    /// Jumps up, then falls.
    Fall,
}

#[derive(Clone)]
pub struct Lfo {
    phase: f32,
    held: f32,
    noise: Noise,
}

impl Lfo {
    pub fn new(seed: u32) -> Self {
        let mut noise = Noise::new(seed);
        Self { phase: 0.0, held: noise.next(), noise }
    }
    /// A cycle starts now.
    pub fn restart(&mut self) {
        self.phase = 0.0;
        self.held = self.noise.next();
    }
    /// In the first half of its cycle, for a light.
    pub fn lit(&self) -> bool {
        self.phase < 0.5
    }
    /// The value, and whether a new cycle started on this sample.
    #[inline]
    pub fn next(&mut self, hz: f32, shape: LfoShape, sr: f32) -> (f32, bool) {
        self.phase += hz / sr;
        let wrapped = self.phase >= 1.0;
        if wrapped {
            self.phase -= 1.0;
            self.held = self.noise.next();
        }
        let v = match shape {
            LfoShape::Triangle => 1.0 - 4.0 * (((self.phase + 0.75) % 1.0) - 0.5).abs(),
            LfoShape::Square => if self.phase < 0.5 { 1.0 } else { -1.0 },
            LfoShape::Random => self.held,
            LfoShape::Noise => self.noise.next(),
            LfoShape::Sine => (std::f32::consts::TAU * self.phase).sin(),
            LfoShape::Saw => 2.0 * self.phase - 1.0,
            LfoShape::Fall => 1.0 - 2.0 * self.phase,
        };
        (v, wrapped)
    }
}

/// A generator whose triangle leans either way, to a saw at each end, with a rectangle that is high while the triangle falls.
#[derive(Clone, Default)]
pub struct Skewed {
    phase: f32,
}

impl Skewed {
    /// The shortest part of the cycle a ramp may take.
    const EDGE: f32 = 0.01;

    /// `lean`: 0 falls all the way, 0.5 is a triangle, 1 rises all the way. The triangle, -1..1, and the rectangle.
    #[inline]
    pub fn next(&mut self, hz: f32, lean: f32, sr: f32) -> (f32, bool) {
        self.phase = (self.phase + hz / sr).fract();
        let up = lean.clamp(Self::EDGE, 1.0 - Self::EDGE);
        let falls = self.phase >= up;
        (if falls { 1.0 - 2.0 * (self.phase - up) / (1.0 - up) } else { 2.0 * self.phase / up - 1.0 }, falls)
    }
}

/// Seconds before the LFO fades in and seconds the fade takes, at 0, 2.5, 5, 7.5 and 10 on the slider.
const DELAY: [(f32, f32); 5] = [(0.0, 0.0), (0.064, 0.053), (0.85, 0.188), (1.2, 0.348), (2.786, 1.0)];

/// The wait and the fade that a delay slider at `v`, 0..1, stands for, on a six-voice synth of 1982.
pub fn stepped_delay(v: f32) -> (f32, f32) {
    let x = v.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    let (a, b, t) = (DELAY[i], DELAY[i + 1], x - i as f32);
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// How far a delayed LFO has come in: nothing at first, half after `wait_s`, then soon all of it.
pub fn swell(since_s: f32, wait_s: f32) -> f32 {
    if wait_s < 1e-3 { 1.0 } else { (-49.0 * (-4.26 * since_s / wait_s).exp()).exp() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_and_saws_reach_both_ends_once_a_cycle() {
        for (shape, start, later) in [(LfoShape::Sine, 0.0, 1.0), (LfoShape::Saw, -1.0, -0.5), (LfoShape::Fall, 1.0, 0.5)] {
            let mut l = Lfo::new(1);
            let x: Vec<f32> = (0..48000).map(|_| l.next(4.0, shape, 48000.0).0).collect();
            assert!((x[0] - start).abs() < 1e-3 && (x[3000] - later).abs() < 1e-3, "{shape:?}: {} {}", x[0], x[3000]);
            let (lo, hi) = x.iter().fold((0.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
            assert!(lo < -0.999 && hi > 0.999 && x.iter().sum::<f32>().abs() < 10.0, "{shape:?}: {lo} {hi}");
        }
    }

    #[test]
    fn a_skewed_triangle_leans_and_its_rectangle_follows() {
        for (lean, high) in [(0.0, 0.99), (0.5, 0.5), (0.8, 0.2), (1.0, 0.01)] {
            let mut l = Skewed::default();
            let x: Vec<_> = (0..48000).map(|_| l.next(2.0, lean, 48000.0)).collect();
            let share = x.iter().filter(|v| v.1).count() as f32 / 48000.0;
            assert!((share - high).abs() < 0.002, "high for {share} of the cycle at {lean}");
            let (lo, hi) = x.iter().fold((0.0f32, 0.0f32), |(a, b), v| (a.min(v.0), b.max(v.0)));
            assert!(lo < -0.99 && hi > 0.99 && hi <= 1.0 && lo >= -1.0);
            assert!(x.windows(2).all(|w| w[0].1 != w[1].1 || (w[1].0 < w[0].0) == w[1].1), "falls while high");
        }
    }

    #[test]
    fn integrator_keeps_its_rate_and_restarts_only_its_triangle() {
        let mut l = IntegratorLfo::default();
        let run = |n: usize, l: &mut IntegratorLfo| (0..n).filter(|_| l.next(5.0, 48000.0).2).count();
        assert_eq!(run(480_000, &mut l), 50);
        while !l.next(5.0, 48000.0).1 {}
        l.next(5.0, 48000.0);
        l.restart_triangle();
        let (tri, high, rose) = l.next(5.0, 48000.0);
        assert!(high && !rose && tri < 0.0 && tri > -0.01, "{tri}");
        // a quarter of a cycle from the middle to the end, then it turns
        let turn = (0..48000).position(|_| !l.next(5.0, 48000.0).1).unwrap();
        assert!((turn as i32 - 2400).abs() < 5, "{turn}");
    }
}
