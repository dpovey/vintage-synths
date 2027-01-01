//! Eight ways to widen or move a sound: one channel in, two out.
use super::{Line, turn};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motion {
    /// 0..7, a place in `NAMES`.
    pub kind: usize,
    /// 0..100, as on the panel.
    pub rate: f32,
    /// 0..100, as on the panel.
    pub depth: f32,
    /// 0 is the dry sound alone, 1 the effect's alone, 0.5 the dry sound in full and the effect at its loudest.
    pub balance: f32,
    /// The lower tone's circuit: its echoes have the opposite signs to the upper's.
    pub lower: bool,
}
pub const NAMES: [&str; 8] = ["Chorus 1", "Chorus 2", "Flanger 1", "Flanger 2", "Feedback", "Tremolo", "Chor Trem", "Dimension"];

/// The rates go in steps of this, and the depths in steps of a sixteenth of a millisecond: measured on a D-550 (F-590).
const STEP_HZ: f32 = 100.0 / 1024.0;
const STEP_S: f32 = 1.0 / 16000.0;
/// What moves the delay.
#[derive(Clone, Copy)]
enum Sweep {
    /// Measured: two triangles added up, that push the left echo later while they pull the right one earlier. The echo is turned over on one
    /// side. For each triangle, the rate and the depth at which it is still in its slowest step and has not begun to move. `later`: how much
    /// of a turn the second is ahead.
    Triangles { rate: [f32; 2], depth: [f32; 2], later: f32 },
    /// Ours: a sine, up to so many seconds to either side.
    Sine(f32),
}
/// The delay at the left and the right in the middle of its sweep, how much is fed back, how deep the level moves, and how far the right is
/// ahead of the left in a sine's turn.
struct Kind { delay_s: [f32; 2], sweep: Sweep, back: f32, level: f32, apart: f32 }
const fn ours(delay_s: f32, sweep_s: f32, back: f32, level: f32, apart: f32) -> Kind {
    Kind { delay_s: [delay_s; 2], sweep: Sweep::Sine(sweep_s), back, level, apart }
}
const fn measured(delay_s: [f32; 2], rate: [f32; 2], depth: [f32; 2], later: f32) -> Kind {
    Kind { delay_s, sweep: Sweep::Triangles { rate, depth, later }, back: 0.0, level: 0.0, apart: 0.0 }
}
const KINDS: [Kind; 8] = [
    measured([15.53e-3; 2], [45.0, 36.0], [48.0, 49.0], 0.0),
    measured([28.52e-3, 19.50e-3], [31.0, 20.0], [45.0, 48.0], 0.0),
    ours(1.9e-3, 1.7e-3, 0.55, 0.0, 0.25),
    ours(3.6e-3, 1.2e-3, -0.72, 0.0, 0.5),
    ours(11.0e-3, 4.0e-3, 0.5, 0.0, 0.5),
    ours(0.0, 0.0, 0.0, 1.0, 0.29),
    ours(8.0e-3, 3.0e-3, 0.0, 0.6, 0.5),
    // its rate was measured at 41 alone, where both are in their slowest step (F-592)
    measured([3.56e-3; 2], [40.0, 40.0], [45.0, 46.0], 0.11),
];
const TREMOLO: usize = 5;
/// The measured kinds' echo at a balance of 0.5 and over, beside a dry sound of 1. This much puts as much at the sides as a D-550 has there. About
/// half of what is there follows the echo's path; the rest moves too, and was not explained (F-591).
const WET: f32 = 0.8;
/// The others', 3 dB down as Chorus 1 once seemed to be (F-464).
const OURS: f32 = 0.7;
/// However fast it sweeps, the pitch moves no more than this.
const BEND: f32 = 0.02;
/// No echo comes sooner.
const SOONEST_S: f32 = 1.0e-4;

/// -1 to 1 and back, straight.
#[inline]
fn triangle(x: f32) -> f32 {
    4.0 * (x - (x + 0.5).floor()).abs() - 1.0
}
/// How fast each of the two sweeps turns, and how far it goes to either side in seconds.
fn sweeps(m: &Motion) -> ([f32; 2], [f32; 2]) {
    match KINDS[m.kind.min(7)].sweep {
        Sweep::Triangles { rate, depth, .. } => {
            let hz = rate.map(|r| STEP_HZ * (m.rate - r).max(1.0));
            let far = depth.map(|d| STEP_S * (m.depth - d).max(0.0));
            let bend = 4.0 * (hz[0] * far[0] + hz[1] * far[1]);
            (hz, far.map(|f| f * (BEND / bend.max(BEND))))
        }
        Sweep::Sine(far) => {
            // twice as fast every twelve steps, as seven patches of a D-550 seemed to say (F-464); tremolo by its own steps (F-593)
            let hz = if m.kind == TREMOLO { STEP_HZ * (m.rate - 21.0).max(1.0) } else { 1.06 * ((m.rate - 51.0) / 12.0).exp2() };
            ([hz, 0.0], [(far * m.depth / 100.0).min(BEND / (std::f32::consts::TAU * hz)), 0.0])
        }
    }
}

pub struct Eight {
    line: Line,
    phase: [f32; 2],
    /// Smoothed: the two middles, the two sweeps, back, level, dry, left's and right's wet, apart.
    now: Option<[f32; 10]>,
    /// The last sound out of the line, for feedback.
    last: f32,
    k: f32,
    sr: f32,
}
impl Eight {
    pub fn new(sr: f32) -> Self {
        Self { line: Line::new((0.04 * sr) as usize), phase: [0.0; 2], now: None, last: 0.0, k: 1.0 - (-1.0 / (0.02 * sr)).exp(), sr }
    }
    pub fn clear(&mut self) {
        self.line.clear();
        (self.now, self.last) = (None, 0.0);
    }
    /// As a new one, without taking memory.
    pub fn renew(&mut self) {
        self.clear();
        self.phase = [0.0; 2];
    }
    #[inline]
    pub fn next(&mut self, m: &Motion, x: f32) -> [f32; 2] {
        let kind = &KINDS[m.kind.min(7)];
        let (hz, far) = sweeps(m);
        let effect = (2.0 * m.balance).min(1.0);
        let wet = match kind.sweep {
            Sweep::Triangles { .. } => if m.lower { [WET, -WET] } else { [-WET, WET] },
            Sweep::Sine(_) => [if m.kind == TREMOLO { 1.0 } else { OURS }; 2],
        };
        let sr = self.sr;
        let goal = [
            kind.delay_s[0] * sr, kind.delay_s[1] * sr, far[0] * sr, far[1] * sr, kind.back, kind.level * m.depth / 100.0,
            (2.0 - 2.0 * m.balance).min(1.0), wet[0] * effect, wet[1] * effect, kind.apart,
        ];
        let now = self.now.get_or_insert(goal);
        for (n, g) in now.iter_mut().zip(goal) { *n += (g - *n) * self.k }
        let [left, right, far0, far1, back, level, dry, wet_left, wet_right, apart] = *now;
        for (p, hz) in self.phase.iter_mut().zip(hz) { *p = (*p + hz / sr).fract() }
        let mut waves = [0.0; 2];
        let moves = match kind.sweep {
            Sweep::Triangles { later, .. } => {
                let h = far0 * triangle(self.phase[0]) + far1 * triangle(self.phase[1] + later);
                [h, -h]
            }
            Sweep::Sine(_) => {
                waves = [turn(self.phase[0]), turn(self.phase[0] + apart)];
                waves.map(|w| far0 * w)
            }
        };
        self.line.push(x + back * self.last);
        let soonest = if m.kind == TREMOLO { 0.0 } else { SOONEST_S * sr };
        let out = [self.line.between(1.0 + (left + moves[0]).max(soonest)), self.line.between(1.0 + (right + moves[1]).max(soonest))];
        self.last = out[0];
        [0, 1].map(|i| dry * x + [wet_left, wet_right][i] * out[i] * (1.0 - level * (0.5 - 0.5 * waves[i])))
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
            let m = Motion { kind, rate: 50.0, depth: 80.0, balance: 0.0, lower: false };
            let y = run(&m, 440.0);
            assert!(y.iter().enumerate().all(|(i, s)| (s[0] - turn((440.0 * i as f32 / 48000.0).fract())).abs() < 1e-6 && s[0] == s[1]), "{kind}");
            let y = run(&Motion { balance: 0.5, ..m }, 440.0);
            let apart = y.iter().map(|s| (s[0] - s[1]).abs()).fold(0.0, f32::max);
            assert!(apart > 0.1, "{} is as wide as {apart}", NAMES[kind]);
        }
    }

    #[test]
    fn tremolo_moves_the_level_and_nothing_else() {
        let y = run(&Motion { kind: 5, rate: 21.0 + 10.24, depth: 100.0, balance: 1.0, lower: false }, 1000.0);
        // once a second: the left is loudest after a quarter of one, the right 0.29 of one sooner
        let at = |s: f32, side| { let i = 48000 + (s * 48000.0) as usize; level(&y[i - 1200..i + 1200], side) };
        assert!(at(0.25, 0) > 0.65 && at(0.75, 0) < 0.03, "{} {}", at(0.25, 0), at(0.75, 0));
        assert!(at(0.96, 1) > 0.65 && at(0.46, 1) < 0.03, "{} {}", at(0.96, 1), at(0.46, 1));
    }

    #[test]
    fn feedback_never_runs_away() {
        for kind in 0..8 {
            let m = Motion { kind, rate: 100.0, depth: 100.0, balance: 1.0, lower: false };
            assert!(run(&m, 263.0).iter().flatten().all(|x| x.abs() < 4.0), "{kind}");
        }
    }

    /// Where the echo of a click comes out at the left and the right, in milliseconds, and how loud.
    fn echo(m: &Motion, after_s: f32) -> [(f32, f32); 2] {
        let mut e = Eight::new(48000.0);
        for _ in 0..(after_s * 48000.0) as usize { e.next(m, 0.0); }
        let y: Vec<_> = (0..2400).map(|i| e.next(m, if i == 0 { 1.0 } else { 0.0 })).collect();
        [0, 1].map(|side| {
            let (sum, at) = y[1..].iter().enumerate().fold((0.0, 0.0), |(s, a), (i, v)| (s + v[side], a + v[side] * (i + 1) as f32));
            (at / sum / 48.0, sum)
        })
    }

    #[test]
    fn the_measured_kinds_echo_when_and_as_loud_as_a_d_550() {
        for (kind, middle) in [(0, [15.53, 15.53]), (1, [28.52, 19.50]), (7, [3.56, 3.56])] {
            for lower in [false, true] {
                let m = Motion { kind, rate: 50.0, depth: 40.0, balance: 0.3, lower };
                let [l, r] = echo(&m, 0.0);
                assert!((l.0 - middle[0]).abs() < 0.02 && (r.0 - middle[1]).abs() < 0.02, "{kind}: {l:?} {r:?}");
                let sign = if lower { 1.0 } else { -1.0 };
                assert!((l.1 - 0.48 * sign).abs() < 1e-3 && (r.1 + 0.48 * sign).abs() < 1e-3, "{kind}: {l:?} {r:?}");
            }
        }
    }

    #[test]
    fn two_triangles_push_one_side_and_pull_the_other() {
        // 0.489 and 1.367 Hz, 0.375 and 0.3125 ms
        let m = Motion { kind: 0, rate: 50.0, depth: 54.0, balance: 0.5, lower: false };
        for s in [0.0, 0.3, 0.7, 1.1, 1.9] {
            let [l, r] = echo(&m, s);
            // where the sweep has got to when the echo comes out
            let h = |ms: f32| { let s = s + ms / 1000.0; 0.375 * triangle(0.48828 * s) + 0.3125 * triangle(1.36719 * s) };
            assert!((l.0 - 15.53 - h(l.0)).abs() < 0.01 && (r.0 - 15.53 + h(r.0)).abs() < 0.01, "{s}: {l:?} {r:?}");
        }
    }
}
