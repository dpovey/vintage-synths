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
        lines: [0, 1].map(|_| Line::new(((LONGEST_S * SPARE + 0.01) * sr) as usize)), low: [0.0; 2], bass: [0.0; 2], delay: None, next: 0, fade: 0.0, tempo: false, repeats: 0.0,
        duller: pole(4500.0, sr), thinner: pole(120.0, sr), k: pole(16.0, sr), step: 1.0 / (0.03 * sr), sr,
    }),
};
/// The longest delay there is room for. The knob stops sooner; a slow song's half note does not.
pub const LONGEST_S: f32 = 4.0;
/// A note may be this much longer: a tempo that wavers around 60 must not halve a whole note now and then.
const SPARE: f32 = 1.01;
/// Delays as notes of a song, shortest first, and their lengths in beats: T is a triplet, D is dotted. New ones go at the end.
pub const NOTES: &[(&str, f64)] = &[
    ("1/32", 0.125), ("1/16T", 1.0 / 6.0), ("1/16", 0.25), ("1/8T", 1.0 / 3.0), ("1/16D", 0.375), ("1/8", 0.5), ("1/4T", 2.0 / 3.0),
    ("1/8D", 0.75), ("1/4", 1.0), ("1/2T", 4.0 / 3.0), ("1/4D", 1.5), ("1/2", 2.0), ("1/2D", 3.0), ("1/1", 4.0),
];
/// How long so many beats last at this tempo, in seconds. What is longer than the longest delay is halved until it fits: the echoes then
/// come more often, but still in time.
pub fn note_s(beats: f64, tempo: f64) -> f32 {
    let mut s = beats * 60.0 / tempo.clamp(1.0, 1000.0);
    while s > (LONGEST_S * SPARE) as f64 { s /= 2.0 }
    s as f32
}
/// How much of each repeat the loudest setting keeps: it always dies away.
const MOST: f32 = 0.9;
/// A tempo that moves the delay by less than this share of it at a time drifts; by more, it jumps. A host may tell the tempo only every 0.1 s.
const DRIFT: f32 = 0.02;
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
    /// The delay follows a tempo.
    tempo: bool,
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
            // What the old time has already played must not come back at a longer one. In a song that slows down bit by bit the
            // little that does goes unheard, and dropping it each time would make the echoes flutter.
            let drift = self.tempo && goal.saturating_sub(*delay) < (DRIFT * *delay as f32) as usize;
            if !drift { for l in &mut self.lines { l.filled = l.filled.min(*delay + EDGE as usize) } }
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
    fn follow(&mut self, tempo: bool) {
        self.tempo = tempo;
    }
    fn clear(&mut self) {
        self.lines.iter_mut().for_each(Line::clear);
        (self.low, self.bass, self.delay, self.fade) = ([0.0; 2], [0.0; 2], None, 0.0);
    }
}
