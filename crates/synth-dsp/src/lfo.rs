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
        };
        (v, wrapped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
