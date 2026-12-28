//! Repeats that get softer and a little duller and thinner each time.
use super::*;

pub const INFO: Info = Info {
    id: "echo",
    name: "Echo",
    knobs: &[
        Knob { id: "time", name: "Time", min: 0.03, max: 1.2, default: 0.35, power: 2.0, unit: Unit::Seconds },
        Knob { id: "repeats", name: "Repeats", min: 0.0, max: MOST, default: 0.35, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.25, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Echo {
        lines: [0, 1].map(|_| Line::new((1.21 * sr) as usize)), low: [0.0; 2], bass: [0.0; 2], delay: None, next: 0, fade: 0.0, repeats: 0.0,
        duller: pole(4500.0, sr), thinner: pole(120.0, sr), k: pole(16.0, sr), step: 1.0 / (0.03 * sr), sr,
    }),
};
/// How much of each repeat the loudest setting keeps: it always dies away.
const MOST: f32 = 0.9;
/// Sound cut short in the line comes in over this many samples.
const EDGE: f32 = 256.0;

struct Echo {
    lines: [Line; 2],
    /// Per side: the repeat below the treble cut, and what is below the bass cut.
    low: [f32; 2],
    bass: [f32; 2],
    delay: Option<usize>,
    /// The delay being faded to, and how far along.
    next: usize,
    fade: f32,
    repeats: f32,
    duller: f32,
    thinner: f32,
    k: f32,
    step: f32,
    sr: f32,
}
impl Effect for Echo {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let goal = (v[0] * self.sr) as usize;
        if self.delay.is_none() { self.repeats = v[1] }
        let delay = self.delay.get_or_insert(goal);
        if self.fade == 0.0 && goal != *delay {
            self.next = goal;
            self.fade = self.step;
            // what the old time has already played must not come back at a longer one
            for l in &mut self.lines { l.filled = l.filled.min(*delay + EDGE as usize) }
        }
        for (l, r) in left.iter_mut().zip(right) {
            self.repeats += (v[1] - self.repeats) * self.k;
            for (i, x) in [l, r].into_iter().enumerate() {
                let line = &mut self.lines[i];
                let tap = |d: usize| line.read(d) * ((line.filled as f32 - d as f32) / EDGE).clamp(0.0, 1.0);
                let mut y = tap(*delay);
                if self.fade > 0.0 { y += (tap(self.next) - y) * self.fade }
                self.low[i] += (y - self.low[i]) * self.duller;
                self.bass[i] += (self.low[i] - self.bass[i]) * self.thinner;
                line.push(*x + self.repeats * (self.low[i] - self.bass[i]));
                *x = y;
            }
            if self.fade > 0.0 {
                self.fade += self.step;
                if self.fade >= 1.0 { (*delay, self.fade) = (self.next, 0.0) }
            }
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[2], 1.0 / (1.0 - v[1] * v[1]))
    }
    fn gap_s(&self, v: &[f32]) -> f32 {
        v[0]
    }
    fn clear(&mut self) {
        self.lines.iter_mut().for_each(Line::clear);
        (self.low, self.bass, self.delay, self.fade) = ([0.0; 2], [0.0; 2], None, 0.0);
    }
}
