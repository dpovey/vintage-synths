//! A room: eight delay lines of different lengths that keep feeding each other through a mixing matrix that loses nothing, so only
//! the filter on each line decides how fast the sound dies away. All-passes in front blur the first echoes.
use super::*;
use std::f32::consts::TAU;

pub const INFO: Info = Info {
    id: "reverb",
    name: "Reverb",
    knobs: &[
        Knob { id: "decay", name: "Decay", min: 0.3, max: 12.0, default: 2.0, power: 2.5, unit: Unit::Seconds },
        Knob { id: "tone", name: "Tone", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.25, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Reverb::new(sr)),
};

const N: usize = 8;
const LINES_S: [f32; N] = [0.0443, 0.0521, 0.0589, 0.0653, 0.0727, 0.0811, 0.0893, 0.0997];
/// Per side.
const BLURS_S: [[f32; 4]; 2] = [[0.0047, 0.0079, 0.0121, 0.0183], [0.0053, 0.0071, 0.0131, 0.0173]];
const BLUR: f32 = 0.6;
const BEFORE_S: f32 = 0.012;
/// The lines' lengths waver by this much, which keeps long tails from ringing.
const WAVER_S: f32 = 0.25e-3;
/// Which lines each side hears turned over.
const SIGNS: [[f32; N]; 2] = [[1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0], [1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0]];
/// How much of the blurred input is heard directly.
const EARLY: f32 = 0.3;
/// The treble's decay time is a share of the whole, here.
const TREBLE_HZ: f32 = 6000.0;

/// For each line, how much is left after a pass and how much of the last output its filter keeps; and the level going in.
#[derive(Clone, Copy)]
struct Loss {
    left: [f32; N],
    dull: [f32; N],
    level: f32,
}
impl Loss {
    fn new(decay_s: f32, tone: f32, sr: f32) -> Self {
        let treble_s = decay_s * (0.1 + 0.8 * tone);
        let (mut left, mut dull, mut kept) = ([0.0; N], [0.0; N], 0.0);
        for (i, len) in LINES_S.iter().enumerate() {
            let after = |t: f32| 10f32.powf(-3.0 * len / t);
            left[i] = after(decay_s);
            // a one-pole low-pass that has fallen by the ratio at TREBLE_HZ
            let q = (after(treble_s) / left[i]).powi(2).max(0.01);
            let a = 1.0 - q * (TAU * TREBLE_HZ / sr).cos();
            dull[i] = (a - (a * a - (1.0 - q) * (1.0 - q)).sqrt()) / (1.0 - q);
            let b = dull[i];
            // its power at 1 kHz
            kept += left[i] * left[i] * (1.0 - b) * (1.0 - b) / (1.0 - 2.0 * b * (TAU * 1000.0 / sr).cos() + b * b) / N as f32;
        }
        Self { left, dull, level: ((1.0 - kept) / kept).sqrt() }
    }
}

struct Reverb {
    before: [Line; 2],
    blurs: [[Line; 4]; 2],
    lines: [Line; N],
    lens: [f32; N],
    blur_lens: [[usize; 4]; 2],
    before_len: usize,
    waver: f32,
    /// Two slow turning pointers.
    turns: [[f32; 2]; 2],
    speeds: [[f32; 2]; 2],
    low: [f32; N],
    bass: [f32; 2],
    knobs: [f32; 2],
    goal: Loss,
    loss: Loss,
    fresh: bool,
    cut: f32,
    k: f32,
    sr: f32,
}
/// Where the pointers start.
const TURNS: [[f32; 2]; 2] = [[1.0, 0.0]; 2];
impl Reverb {
    fn new(sr: f32) -> Self {
        let samples = |s: f32| (s * sr).round();
        let line = |s: f32| Line::new(samples(s + WAVER_S) as usize + 2);
        let loss = Loss::new(2.0, 0.5, sr);
        Self {
            before: [0, 1].map(|_| line(BEFORE_S)), blurs: BLURS_S.map(|b| b.map(line)), lines: LINES_S.map(line), lens: LINES_S.map(samples),
            blur_lens: BLURS_S.map(|b| b.map(|s| samples(s) as usize)), before_len: samples(BEFORE_S) as usize, waver: WAVER_S * sr,
            turns: TURNS, speeds: [0.31, 0.47].map(|hz| { let a = TAU * hz / sr; [a.cos(), a.sin()] }),
            low: [0.0; N], bass: [0.0; 2], knobs: [2.0, 0.5], goal: loss, loss, fresh: true, cut: pole(90.0, sr), k: pole(16.0, sr), sr,
        }
    }
}
impl Effect for Reverb {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        if self.knobs != v[..2] {
            self.knobs = [v[0], v[1]];
            self.goal = Loss::new(v[0], v[1], self.sr);
        }
        if std::mem::take(&mut self.fresh) { self.loss = self.goal }
        let k = self.k;
        for (l, r) in left.iter_mut().zip(right) {
            let (to, loss) = (&self.goal, &mut self.loss);
            for i in 0..N {
                loss.left[i] += (to.left[i] - loss.left[i]) * k;
                loss.dull[i] += (to.dull[i] - loss.dull[i]) * k;
            }
            loss.level += (to.level - loss.level) * k;

            let mut blurred = [*l, *r];
            for (side, x) in blurred.iter_mut().enumerate() {
                self.bass[side] += (*x - self.bass[side]) * self.cut;
                let now = *x - self.bass[side];
                *x = self.before[side].read(self.before_len);
                self.before[side].push(now);
                for (line, len) in self.blurs[side].iter_mut().zip(self.blur_lens[side]) {
                    let was = line.read(len);
                    let into = *x - BLUR * was;
                    line.push(into);
                    *x = was + BLUR * into;
                }
            }

            for (t, s) in self.turns.iter_mut().zip(self.speeds) { *t = [t[0] * s[0] - t[1] * s[1], t[0] * s[1] + t[1] * s[0]] }
            let [a, b] = self.turns;
            let waver = [a[0], b[0], a[1], b[1], -a[0], -b[0], -a[1], -b[1]];
            let mut heard = [0.0; N];
            for i in 0..N {
                heard[i] = self.lines[i].read_between(self.lens[i] + self.waver * waver[i]);
            }
            for (side, out) in [l, r].into_iter().enumerate() {
                *out = EARLY * blurred[side] + heard.iter().zip(SIGNS[side]).map(|(x, s)| x * s).sum::<f32>() * 0.125f32.sqrt();
            }
            // the matrix: a fast Hadamard transform
            for span in [1, 2, 4] {
                for i in (0..N).filter(|i| i & span == 0) {
                    (heard[i], heard[i + span]) = (heard[i] + heard[i + span], heard[i] - heard[i + span]);
                }
            }
            // the loss comes before the lines, so that they hold about as much at any setting and a jump to a longer decay is safe
            for i in 0..N {
                let y = heard[i] * 0.125f32.sqrt() + loss.level * blurred[i % 2];
                self.low[i] = y + (self.low[i] - y) * loss.dull[i];
                self.lines[i].push(self.low[i] * loss.left[i]);
            }
        }
        // rounding would let the pointers grow or shrink
        for t in &mut self.turns {
            let fix = 1.5 - 0.5 * (t[0] * t[0] + t[1] * t[1]);
            *t = t.map(|x| x * fix);
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[2], 1.0)
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.2
    }
    /// What is turned while nothing plays is there when the next note comes.
    fn wake(&mut self) { self.fresh = true }
    fn clear(&mut self) {
        self.before.iter_mut().chain(self.blurs.iter_mut().flatten()).chain(&mut self.lines).for_each(Line::clear);
        (self.low, self.bass, self.fresh) = ([0.0; N], [0.0; 2], true);
    }
    fn renew(&mut self) {
        self.clear();
        self.turns = TURNS;
    }
}
