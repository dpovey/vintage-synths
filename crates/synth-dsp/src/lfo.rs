use crate::Noise;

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
