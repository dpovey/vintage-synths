//! ADSR with the exponential curves of a capacitor charging through a resistor.

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Release,
}

#[derive(Clone, Copy, Debug)]
pub struct Adsr {
    pub attack_s: f32,
    pub decay_s: f32,
    pub sustain: f32,
    pub release_s: f32,
}

#[derive(Clone)]
pub struct Env {
    stage: Stage,
    v: f32,
}

/// The attack charges towards this and stops at 1, which gives it its curve.
const ATTACK_TARGET: f32 = 1.3;

#[inline]
fn coef(tc_s: f32, sr: f32) -> f32 {
    1.0 - (-1.0 / (tc_s.max(1e-5) * sr)).exp()
}

impl Default for Env {
    fn default() -> Self {
        Self { stage: Stage::Idle, v: 0.0 }
    }
}

impl Env {
    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }
    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }
    pub fn active(&self) -> bool {
        self.stage != Stage::Idle
    }
    /// Attack time is 0 to full; decay and release times are to within 1 % of their target.
    #[inline]
    pub fn next(&mut self, p: &Adsr, sr: f32) -> f32 {
        match self.stage {
            Stage::Idle => self.v = 0.0,
            Stage::Attack => {
                // ln(1.3 / 0.3): time constants from 0 to 1 on the way to 1.3
                self.v += (ATTACK_TARGET - self.v) * coef(p.attack_s / 1.466, sr);
                if self.v >= 1.0 {
                    self.v = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => self.v += (p.sustain - self.v) * coef(p.decay_s / 4.6, sr),
            Stage::Release => {
                self.v -= self.v * coef(p.release_s / 4.6, sr);
                if self.v < 1e-5 {
                    self.v = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.v
    }
}
