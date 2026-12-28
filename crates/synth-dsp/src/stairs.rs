//! A staircase of any speed, such as a converter's output whose clock is the note, without what our own sampling would fold into it. Each step goes in at
//! the moment it happens, between two samples, as a short band-limited edge. What the staircase itself has above the note stays.

use std::f64::consts::PI;
use std::sync::OnceLock;

const TAPS: usize = 8;
const PHASES: usize = 128;
/// What is owed lies in a row, which moves back to the start now and then.
const ROOM: usize = 64;
/// The part of an edge still to come, by where in a sample it happens, then sample.
type Edges = [[f32; TAPS]; PHASES + 1];

fn edges() -> &'static Edges {
    static T: OnceLock<Box<Edges>> = OnceLock::new();
    T.get_or_init(|| {
        let half = TAPS as f64 / 2.0;
        let bessel = |x: f64| (1..32).fold((1.0, 1.0), |(sum, t), k| { let t = t * (x / (2.0 * k as f64)).powi(2); (sum + t, t) }).0;
        // up to 0.21 of the rate it is flat, and from 0.79 on, which folds to there, it is 80 dB down
        let h = |t: f64| {
            let sinc = if t == 0.0 { 1.0 } else { (PI * t).sin() / (PI * t) };
            sinc * bessel(6.6 * (1.0 - (t / half).powi(2)).max(0.0).sqrt())
        };
        const FINE: usize = 16;
        let n = TAPS * PHASES * FINE;
        let step = |i: usize| i as f64 / (PHASES * FINE) as f64 - half;
        let mut sum = vec![0.0; n + 1];
        for i in 0..n { sum[i + 1] = sum[i] + 0.5 * (h(step(i)) + h(step(i + 1))) }
        let all = sum[n];
        let mut out = Box::new([[0.0; TAPS]; PHASES + 1]);
        for (p, row) in out.iter_mut().enumerate() {
            // the edge is `p / PHASES` of a sample before the first of these
            for (k, v) in row.iter_mut().enumerate() { *v = (sum[(k * PHASES + p) * FINE] / all - 1.0) as f32 }
        }
        out
    })
}

#[derive(Clone)]
pub struct Stairs {
    edges: &'static Edges,
    /// What the edges so far still take from the samples to come.
    owed: [f32; ROOM],
    at: usize,
    now: f32,
}
impl Default for Stairs {
    fn default() -> Self {
        Self { edges: edges(), owed: [0.0; ROOM], at: 0, now: 0.0 }
    }
}

impl Stairs {
    /// How far it lags behind, in samples.
    pub const DELAY: f32 = TAPS as f32 / 2.0;

    /// The level it stands at.
    pub fn level(&self) -> f32 {
        self.now
    }
    /// It goes to this level, `ago` (0..1) of a sample before the one that `next` gives next.
    #[inline]
    pub fn step(&mut self, to: f32, ago: f32) {
        let by = to - self.now;
        self.now = to;
        let x = ago.clamp(0.0, 1.0) * PHASES as f32;
        let p = (x as usize).min(PHASES - 1);
        let x = x - p as f32;
        let (a, b) = (&self.edges[p], &self.edges[p + 1]);
        for ((o, a), b) in self.owed[self.at..self.at + TAPS].iter_mut().zip(a).zip(b) { *o += by * (a + (b - a) * x) }
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        let owed = std::mem::take(&mut self.owed[self.at]);
        self.at += 1;
        if self.at + TAPS > ROOM {
            self.owed.copy_within(self.at.., 0);
            self.owed[ROOM - self.at..].fill(0.0);
            self.at = 0;
        }
        self.now + owed
    }
    pub fn reset(&mut self) {
        (self.owed, self.now) = ([0.0; ROOM], 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_arrives_at_the_level_of_the_last_step() {
        let mut s = Stairs::default();
        s.step(0.5, 0.3);
        let y: Vec<f32> = (0..20).map(|_| s.next()).collect();
        assert!(y[0].abs() < 1e-3 && (y[8] - 0.5).abs() < 1e-6, "{y:?}");
        // halfway after its delay
        s.reset();
        s.step(1.0, 0.0);
        let y: Vec<f32> = (0..6).map(|_| s.next()).collect();
        assert!((y[Stairs::DELAY as usize] - 0.5).abs() < 1e-3, "{y:?}");
    }

    /// A square wave of odd harmonics only: whatever is between them has been folded there.
    #[test]
    fn what_folds_is_80_db_down() {
        let n = 1 << 14;
        // a whole number of turns in what is measured
        for turns in [311.0, 1013.0, 2459.0] {
            let mut s = Stairs::default();
            let by = 2.0 * turns / n as f64;
            let (mut at, mut up) = (0.0, false);
            let y: Vec<f32> = (0..2 * n).map(|_| {
                at += by;
                if at >= 1.0 {
                    at -= 1.0;
                    up = !up;
                    s.step(if up { 1.0 } else { -1.0 }, (at / by) as f32);
                }
                s.next()
            }).skip(n).collect();
            let level = |k: usize| {
                let (mut re, mut im) = (0.0, 0.0);
                for (i, y) in y.iter().enumerate() {
                    let a = 2.0 * PI * ((i * k) % n) as f64 / n as f64;
                    re += *y as f64 * a.cos();
                    im += *y as f64 * a.sin();
                }
                20.0 * ((re * re + im * im).sqrt() * 2.0 / n as f64).max(1e-9).log10()
            };
            // up to 20 kHz of a rate of 96 kHz
            let top = n * 20 / 96;
            let worst = (1..top).step_by(7).filter(|k| k % (turns as usize) != 0).map(level).fold(-200.0, f64::max);
            println!("{turns}: {:.2} dB, folded {worst:.1}", level(turns as usize));
            assert!((level(turns as usize) - 2.1).abs() < 0.1 && worst < -78.0, "{worst}");
        }
    }
}
