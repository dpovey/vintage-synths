//! A VU meter's needle: a mass on a spring that goes by the mean of the rectified sound. By the standard, IEC 60268-17, it is at 99 % of a sudden steady tone
//! after 0.3 s and swings past it by 1 to 1.5 %.

/// Its swing and how much it is braked, from those two numbers.
const TURN: f32 = 13.51;
const BRAKE: f32 = 0.8127;

#[derive(Clone, Copy)]
pub struct Needle {
    at: f32,
    speed: f32,
    seconds: f32,
}
impl Needle {
    /// What a sine's rectified mean is multiplied by to read as its root mean square.
    pub const SINE: f32 = 1.110_720_7;
    pub fn new(sample_rate: f32) -> Self {
        Self { at: 0.0, speed: 0.0, seconds: 1.0 / sample_rate }
    }
    /// `drive`: 1 is 0 VU.
    #[inline]
    pub fn step(&mut self, drive: f32) {
        // no further than a needle can go, so that it comes back at once
        self.speed += self.seconds * TURN * (TURN * (drive.min(8.0) - self.at) - 2.0 * BRAKE * self.speed);
        self.at += self.seconds * self.speed;
    }
    pub fn shown(&self) -> f32 {
        self.at.max(0.0)
    }
    pub fn clear(&mut self) {
        (self.at, self.speed) = (0.0, 0.0);
    }
}

#[cfg(test)]
#[test]
fn it_moves_as_the_standard_says() {
    let sr = 48e3;
    let mut needle = Needle::new(sr);
    let path: Vec<f32> = (0..48_000).map(|i| { needle.step(Needle::SINE * std::f32::consts::SQRT_2 * (std::f32::consts::TAU * 997.0 * i as f32 / sr).sin().abs()); needle.shown() }).collect();
    let there = path.iter().position(|x| *x > 0.99).unwrap() as f32 / sr;
    let most = path.iter().fold(0.0f32, |m, x| m.max(*x));
    println!("99 % after {there:.3} s, at most {most:.4}, then {:.4}", path[47_999]);
    assert!((there - 0.3).abs() < 0.01 && (1.01..1.015).contains(&most) && (path[47_999] - 1.0).abs() < 1e-3);
}
