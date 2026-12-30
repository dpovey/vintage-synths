//! A spring reverb. A spring passes low notes sooner than high ones, up to a frequency above which it passes next to nothing, so
//! each echo is a chirp, and longer with every trip. Each spring here is a loop of a delay and a chain of all-pass filters that
//! does that, with a filter for the loss. notes/findings.md says what is known of the springs and what is only plausible.
//!
//! The all-passes are the known way to do it: Parker and Bilbao, DAFx 2009; Välimäki, Parker and Abel, JAES 2010.

use std::f32::consts::TAU;

/// All-passes in a chain, and how strongly each bends the delay.
const STAGES: usize = 60;
const BEND: f32 = 0.68;
/// Nothing much gets through a spring above this.
const TOP_HZ: f32 = 4600.0;
/// Nor below this through its transducers.
const FOOT_HZ: f32 = 90.0;

/// Two springs side by side. They run at any rate that puts `TOP_HZ` well inside; the cost grows with it, so give them the host's
/// rate and not an oversampled one.
pub struct Springs {
    /// Samples between an all-pass's input and its echo: half a wave at the top frequency.
    k: usize,
    /// The all-passes' memories, `k` rounds of them.
    chain: Vec<[[f32; 2]; STAGES]>,
    at: usize,
    line: [Vec<f32>; 2],
    pos: [usize; 2],
    /// Where the far end is, within the line.
    far: [usize; 2],
    back: [f32; 2],
    dull: [f32; 2],
    dull_k: f32,
    foot: f32,
    foot_k: f32,
    top: [f32; 2],
    top_k: f32,
}

impl Springs {
    /// `pass_s`: how long a low note takes from one end of each spring to the other. `decay_s`: to fall by 60 dB.
    pub fn new(sr: f32, pass_s: [f32; 2], decay_s: f32) -> Self {
        let k = ((sr / (2.0 * TOP_HZ)).round() as usize).max(1);
        // what the chain delays a low note by
        let bent = STAGES as f32 * k as f32 * (1.0 - BEND) / (1.0 + BEND);
        let samples = |s: f32| (s * sr - bent).round().max(1.0) as usize;
        let pole = |hz: f32| 1.0 - (-TAU * hz / sr).exp();
        Self {
            k,
            chain: vec![[[0.0; 2]; STAGES]; k],
            at: 0,
            // there and back
            line: pass_s.map(|s| vec![0.0; samples(2.0 * s)]),
            pos: [0; 2],
            far: pass_s.map(samples),
            back: pass_s.map(|s| 10f32.powf(-3.0 * 2.0 * s / decay_s)),
            dull: [0.0; 2],
            dull_k: pole(9000.0),
            foot: 0.0,
            foot_k: pole(FOOT_HZ),
            top: [0.0; 2],
            top_k: pole(TOP_HZ),
        }
    }
    /// The same springs through transducers that reach further, down to `foot_hz` and up to `top_hz`: from 30 Hz to 12 kHz they are 2 dB down at 32 Hz and 7 at 12 kHz.
    /// `TOP_HZ` still sets how the echoes smear.
    pub fn reaching(mut self, foot_hz: f32, top_hz: f32, sr: f32) -> Self {
        let pole = |hz: f32| 1.0 - (-TAU * hz.min(0.45 * sr) / sr).exp();
        // the rest of the 6 dB is the springs' own loss
        (self.foot_k, self.top_k) = (pole(foot_hz), pole(1.6 * top_hz));
        self
    }
    pub fn clear(&mut self) {
        self.chain.iter_mut().for_each(|c| *c = [[0.0; 2]; STAGES]);
        self.line.iter_mut().for_each(|l| l.fill(0.0));
        (self.dull, self.foot, self.top) = ([0.0; 2], 0.0, [0.0; 2]);
    }
    /// The sum of what comes out of the two, without the dry sound.
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        self.foot += (x - self.foot) * self.foot_k;
        let x = x - self.foot;
        let mut v = [0, 1].map(|i| {
            let home = self.line[i][self.pos[i]];
            self.dull[i] += (home - self.dull[i]) * self.dull_k;
            // the far end turns the wave over
            x - self.back[i] * self.dull[i]
        });
        for w in &mut self.chain[self.at] {
            for i in 0..2 {
                let into = v[i] - BEND * w[i];
                v[i] = BEND * into + w[i];
                w[i] = into;
            }
        }
        self.at = (self.at + 1) % self.k;
        let mut sum = 0.0;
        for i in 0..2 {
            let line = &mut self.line[i];
            line[self.pos[i]] = v[i];
            let n = line.len();
            sum += line[(self.pos[i] + n - self.far[i]) % n];
            self.pos[i] = (self.pos[i] + 1) % n;
        }
        for t in &mut self.top {
            *t += (sum - *t) * self.top_k;
            sum = *t;
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    fn hit(secs: f32) -> Vec<f32> {
        let mut s = Springs::new(SR, [0.025, 0.030], 2.0);
        (0..(secs * SR) as usize).map(|i| s.next(if i == 0 { 1.0 } else { 0.0 })).collect()
    }
    fn power(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum::<f32>()
    }
    /// The part of `x` around a frequency: a resonator.
    fn band(x: &[f32], hz: f32) -> Vec<f32> {
        let (r, w) = (0.98, TAU * hz / SR);
        let (mut a, mut b) = (0.0, 0.0);
        x.iter().map(|v| { let y = v + 2.0 * r * w.cos() * a - r * r * b; (b, a) = (a, y); y * (1.0 - r) }).collect()
    }

    #[test]
    fn low_notes_arrive_when_they_should_and_high_ones_later() {
        let x = hit(0.2);
        let peak = |hz: f32| band(&x[..(0.045 * SR) as usize], hz).iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap().0 as f32 / SR;
        assert!(power(&x[..(0.023 * SR) as usize]) < 1e-3 * power(&x), "nothing before the first arrival");
        assert!((0.024..0.034).contains(&peak(500.0)), "{}", peak(500.0));
        assert!(peak(3500.0) > peak(500.0) + 0.002, "{} and {}", peak(3500.0), peak(500.0));
    }

    #[test]
    fn dies_away_in_its_time_and_is_dark() {
        let x = hit(2.5);
        let part = |s: f32| power(&x[(s * SR) as usize..((s + 0.4) * SR) as usize]);
        let fall = 10.0 * (part(0.2) / part(1.2)).log10();
        assert!((25.0..40.0).contains(&fall), "{fall} dB in a second");
        assert!(power(&band(&x, 1000.0)) > 30.0 * power(&band(&x, 9000.0)));
    }

    #[test]
    fn is_silent_once_cleared_and_never_grows() {
        let mut s = Springs::new(SR, [0.025, 0.030], 2.0);
        let mut n = crate::Noise::new(9);
        let most = (0..400_000).map(|_| s.next(n.next()).abs()).fold(0.0, f32::max);
        assert!(most.is_finite() && most < 12.0, "{most}");
        s.clear();
        assert!((0..5000).all(|_| s.next(0.0) == 0.0));
    }
}
