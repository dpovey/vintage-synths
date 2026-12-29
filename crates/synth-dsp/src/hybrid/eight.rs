//! Eight ways to widen or move a sound: one channel in, two out.
use super::{Line, turn};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motion {
    /// 0..7, a place in `NAMES`.
    pub kind: usize,
    pub hz: f32,
    /// 0..1
    pub depth: f32,
    /// 0 is the dry sound alone, 1 the effect's alone, 0.5 both in full.
    pub balance: f32,
}
pub const NAMES: [&str; 8] = ["Chorus 1", "Chorus 2", "Flanger 1", "Flanger 2", "Feedback", "Tremolo", "Chor Trem", "Dimension"];

/// The delay in the middle of its sweep, how far it sweeps, how much is fed back, and how deep the level moves.
struct Kind { delay_s: f32, sweep_s: f32, back: f32, level: f32, apart: f32 }
const KINDS: [Kind; 8] = [
    Kind { delay_s: 7.0e-3, sweep_s: 2.1e-3, back: 0.0, level: 0.0, apart: 0.5 },
    Kind { delay_s: 14.0e-3, sweep_s: 3.5e-3, back: 0.0, level: 0.0, apart: 0.25 },
    Kind { delay_s: 1.9e-3, sweep_s: 1.7e-3, back: 0.55, level: 0.0, apart: 0.25 },
    Kind { delay_s: 3.6e-3, sweep_s: 1.2e-3, back: -0.72, level: 0.0, apart: 0.5 },
    Kind { delay_s: 11.0e-3, sweep_s: 4.0e-3, back: 0.5, level: 0.0, apart: 0.5 },
    Kind { delay_s: 0.0, sweep_s: 0.0, back: 0.0, level: 1.0, apart: 0.5 },
    Kind { delay_s: 8.0e-3, sweep_s: 3.0e-3, back: 0.0, level: 0.6, apart: 0.5 },
    Kind { delay_s: 10.0e-3, sweep_s: 0.8e-3, back: 0.0, level: 0.0, apart: 0.5 },
];
/// A delayed sound beside the sound itself, 3 dB down as on a D-550 (F-464).
const WET: f32 = 0.7;
/// However fast it sweeps, the pitch moves no more than this.
const BEND: f32 = 0.02;

pub struct Eight {
    line: Line,
    phase: f32,
    /// Smoothed: middle, sweep, back, level, dry, wet.
    now: Option<[f32; 6]>,
    apart: f32,
    /// The last sound out of the line, for feedback.
    last: f32,
    k: f32,
    sr: f32,
}
impl Eight {
    pub fn new(sr: f32) -> Self {
        Self { line: Line::new((0.024 * sr) as usize), phase: 0.0, now: None, apart: 0.5, last: 0.0, k: 1.0 - (-1.0 / (0.02 * sr)).exp(), sr }
    }
    pub fn clear(&mut self) {
        self.line.clear();
        (self.now, self.last) = (None, 0.0);
    }
    #[inline]
    pub fn next(&mut self, m: &Motion, x: f32) -> [f32; 2] {
        let kind = &KINDS[m.kind.min(7)];
        let sweep = (kind.sweep_s * m.depth).min(BEND / (std::f32::consts::TAU * m.hz));
        let goal = [kind.delay_s * self.sr, sweep * self.sr, kind.back, kind.level * m.depth, (2.0 - 2.0 * m.balance).min(1.0), if kind.delay_s > 0.0 { WET } else { 1.0 } * (2.0 * m.balance).min(1.0)];
        let now = self.now.get_or_insert(goal);
        for (n, g) in now.iter_mut().zip(goal) { *n += (g - *n) * self.k }
        self.apart += (kind.apart - self.apart) * self.k;
        let [middle, sweep, back, level, dry, wet] = *now;
        self.phase = (self.phase + m.hz / self.sr).fract();
        let waves = [turn(self.phase), turn(self.phase + self.apart)];
        self.line.push(x + back * self.last);
        let out = waves.map(|w| self.line.between(1.0 + middle + sweep * w));
        self.last = out[0];
        // the last kind: each side hears its own delay, and less of the other's turned over
        let out = if m.kind == 7 { [out[0] - 0.4 * out[1], out[1] - 0.4 * out[0]] } else { out };
        [0, 1].map(|i| dry * x + wet * out[i] * (1.0 - level * (0.5 - 0.5 * waves[i])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &Motion, hz: f32) -> Vec<[f32; 2]> {
        let mut e = Eight::new(48000.0);
        (0..96000).map(|i| e.next(m, turn((hz * i as f32 / 48000.0).fract()))).collect()
    }
    fn level(y: &[[f32; 2]], side: usize) -> f32 {
        (y.iter().map(|s| s[side] * s[side]).sum::<f32>() / y.len() as f32).sqrt()
    }

    #[test]
    fn at_no_balance_nothing_changes_and_each_kind_does_something() {
        for kind in 0..8 {
            let m = Motion { kind, hz: 1.0, depth: 0.8, balance: 0.0 };
            let y = run(&m, 440.0);
            assert!(y.iter().enumerate().all(|(i, s)| (s[0] - turn((440.0 * i as f32 / 48000.0).fract())).abs() < 1e-6 && s[0] == s[1]), "{kind}");
            let y = run(&Motion { balance: 0.5, ..m }, 440.0);
            let apart = y.iter().map(|s| (s[0] - s[1]).abs()).fold(0.0, f32::max);
            assert!(apart > 0.1, "{} is as wide as {apart}", NAMES[kind]);
        }
    }

    #[test]
    fn tremolo_moves_the_level_and_nothing_else() {
        let y = run(&Motion { kind: 5, hz: 1.0, depth: 1.0, balance: 1.0 }, 1000.0);
        let quarter = |n: usize, side| level(&y[48000 + 12000 * n - 2400..48000 + 12000 * n + 2400], side);
        assert!(quarter(1, 0) > 0.65 && quarter(3, 0) < 0.03, "{} {}", quarter(1, 0), quarter(3, 0));
        assert!(quarter(1, 1) < 0.03 && quarter(3, 1) > 0.65);
    }

    #[test]
    fn feedback_never_runs_away() {
        for kind in 0..8 {
            let m = Motion { kind, hz: 20.0, depth: 1.0, balance: 1.0 };
            assert!(run(&m, 263.0).iter().flatten().all(|x| x.abs() < 4.0), "{kind}");
        }
    }
}
