//! Where a drum machine is in its patterns. A bar goes once through the steps of one of three: A, B, or the fill. Which bar and step it is comes
//! from the song's position, so wherever the song starts, jumps or repeats, the same beat plays the same step.

use crate::arp::{Clock, Transport};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Part {
    #[default]
    A,
    B,
    Fill,
}
/// Which of the first two plays: one of them, or both in turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Vary {
    #[default]
    A,
    Turns,
    B,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rhythm {
    /// Steps in a bar.
    pub len: usize,
    /// How long each is, in beats.
    pub beats: f64,
    pub vary: Vary,
    /// The last of this many bars is a fill; with 0 only the ones asked for are.
    pub every: u32,
}

/// Started in a playing song at most this far into a step, it still plays that step.
const LATE: f64 = 0.25;

#[derive(Clone, Default)]
pub struct Drummer {
    clock: Clock,
    on: bool,
    /// Just started: the first step may be due though no line was passed.
    fresh: bool,
    step: usize,
    bar: i64,
    part: Part,
    /// A fill is asked for, from the next bar on; and the bar that plays was asked for.
    asked: bool,
    filling: bool,
}

impl Drummer {
    /// Call it before each run of samples, with where the song is; without a beat, it keeps its own time at that tempo.
    pub fn follow(&mut self, t: &Transport) {
        self.clock.follow(t);
    }
    /// Of every `steps` steps the first half get longer: see `Clock::swing`. Call it before a start too.
    pub fn swing(&mut self, more: f64, steps: u32) {
        self.clock.swing(more, steps);
    }
    /// From the first step, or in a playing song from where that is.
    pub fn start(&mut self, r: &Rhythm) {
        if self.on { return }
        (self.on, self.fresh, self.filling) = (true, true, false);
        if self.clock.playing() { self.clock.join() } else { self.clock.restart(r.beats) }
    }
    pub fn stop(&mut self) {
        (self.on, self.asked) = (false, false);
    }
    pub fn running(&self) -> bool {
        self.on
    }
    /// The next bar is a fill. Before the start, the first one is.
    pub fn fill(&mut self) {
        self.asked = true;
    }
    /// What it is at while it runs, steps from 0.
    pub fn place(&self) -> Option<(Part, usize)> {
        self.on.then_some((self.part, self.step))
    }

    /// One sample on, also while it is stopped. What to play, if a step begins here.
    #[inline]
    pub fn next(&mut self, r: &Rhythm, sr: f32) -> Option<(Part, usize)> {
        let tick = self.clock.next(r.beats, sr);
        if !self.on { return None }
        let (line, len) = (self.clock.line(), r.len.max(1) as i64);
        let (bar, step) = (line.div_euclid(len), line.rem_euclid(len) as usize);
        let fresh = std::mem::take(&mut self.fresh);
        let due = tick || fresh && self.clock.progress() < LATE;
        if bar != self.bar || fresh || due && step == 0 { self.filling = std::mem::take(&mut self.asked) }
        (self.bar, self.step) = (bar, step);
        let every = r.every as i64;
        self.part = match r.vary {
            _ if self.filling || every > 0 && bar.rem_euclid(every) == every - 1 => Part::Fill,
            Vary::A => Part::A,
            Vary::B => Part::B,
            Vary::Turns => if bar.rem_euclid(2) == 0 { Part::A } else { Part::B },
        };
        due.then_some((self.part, step))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Part::*;

    const SR: f32 = 48000.0;
    const R: Rhythm = Rhythm { len: 4, beats: 0.25, vary: Vary::A, every: 0 };
    type Played = Vec<(usize, Part, usize)>;
    /// What plays, and at which sample, in blocks as a host sends them. `beat`: the song's place at a sample, which hosts round.
    fn run(d: &mut Drummer, r: &Rhythm, block: usize, samples: std::ops::Range<usize>, tempo: f64, beat: impl Fn(usize) -> Option<f64>) -> Played {
        let mut out = Vec::new();
        for from in samples.clone().step_by(block) {
            d.follow(&Transport { tempo, beat: beat(from).map(|b| (b * 1e7).round() / 1e7) });
            if !d.running() { d.start(r) }
            for i in from..(from + block).min(samples.end) { out.extend(d.next(r, SR).map(|(p, s)| (i, p, s))) }
        }
        out
    }
    /// 120 beats a minute from this beat: 6000 samples to a sixteenth.
    fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
    fn steps(p: &Played) -> Vec<(Part, usize)> { p.iter().map(|x| (x.1, x.2)).collect() }
    fn on_the_grid(p: &Played, each: f64) {
        for (i, x) in p.iter().enumerate() { assert!((x.0 as f64 - i as f64 * each).abs() <= 1.5, "{i}: {x:?}") }
    }

    #[test]
    fn by_itself_it_starts_at_the_first_step_and_keeps_time() {
        let got = run(&mut Drummer::default(), &R, 100, 0..59000, 120.0, |_| None);
        assert_eq!(steps(&got), [0, 1, 2, 3, 0, 1, 2, 3, 0, 1].map(|s| (A, s)));
        on_the_grid(&got, 6000.0);
        // a minute at 97: no drift
        let got = run(&mut Drummer::default(), &Rhythm { len: 16, ..R }, 512, 0..60 * 48000, 97.0, |_| None);
        assert_eq!(got.len(), 97 * 4);
        on_the_grid(&got, 60.0 * 48000.0 / (97.0 * 4.0));
    }

    #[test]
    fn swing_makes_the_second_of_two_late_and_none_changes_nothing() {
        for song in [false, true] {
            let at = |i: usize| song.then_some(i as f64 / 24000.0);
            let plain = run(&mut Drummer::default(), &R, 256, 0..96000, 120.0, at);
            let mut d = Drummer::default();
            d.swing(0.0, 4);
            assert_eq!(run(&mut d, &R, 256, 0..96000, 120.0, at), plain);
            // two thirds: of 12000 samples the first sixteenth gets 8000, or of 24000 the first two get 16000
            for (steps, want) in [(2, [0, 8000, 12000, 20000]), (4, [0, 8000, 16000, 20000])] {
                let mut d = Drummer::default();
                d.swing(1.0 / 6.0, steps);
                let got = run(&mut d, &R, 256, 0..96000, 120.0, at);
                assert_eq!(self::steps(&got), self::steps(&plain));
                for (i, x) in got.iter().enumerate() { assert!(x.0.abs_diff(24000 * (i / 4) + want[i % 4]) <= 2, "{i}: {x:?}") }
            }
        }
    }

    #[test]
    fn a_song_says_which_bar_and_step_it_is_however_long_the_blocks() {
        let r = Rhythm { vary: Vary::Turns, every: 4, ..R };
        let want = [[A; 4], [B; 4], [A; 4], [Fill; 4], [A; 4]].concat();
        let first = run(&mut Drummer::default(), &r, 512, 0..5 * 24000, 120.0, song(0.0));
        assert_eq!(first.iter().map(|x| x.1).collect::<Vec<_>>(), want);
        on_the_grid(&first, 6000.0);
        for block in [1, 31, 64, 1000, 4096] {
            let got = run(&mut Drummer::default(), &r, block, 0..5 * 24000, 120.0, song(0.0));
            assert_eq!(steps(&got), steps(&first));
            on_the_grid(&got, 6000.0);
        }
        // started later it is where it would have been: a hair into a step still plays it, further in waits for the next
        let got = run(&mut Drummer::default(), &r, 256, 0..9000, 120.0, song(3.26));
        assert_eq!(got.iter().map(|x| (x.1, x.2)).collect::<Vec<_>>(), [(Fill, 1), (Fill, 2)]);
        assert_eq!(got[0].0, 0);
        let got = run(&mut Drummer::default(), &r, 256, 0..9000, 120.0, song(3.35));
        assert_eq!((got[0].1, got[0].2), (Fill, 2));
        // before the song's start as well
        let got = run(&mut Drummer::default(), &r, 256, 0..12000, 120.0, song(-0.5));
        assert_eq!(steps(&got), [(Fill, 2), (Fill, 3)]);
    }

    #[test]
    fn a_cycle_plays_its_first_step_once_each_time() {
        // two bars round and round, with a length that fits no block
        let around = 48000;
        for block in [64, 512, 1024] {
            let got = run(&mut Drummer::default(), &Rhythm { vary: Vary::Turns, ..R }, block, 0..4 * around, 120.0, |i| Some((i % around) as f64 / 24000.0));
            assert_eq!(got.len(), 32, "{block}");
            for (i, x) in got.iter().enumerate() { assert_eq!((x.1, x.2), (if i / 4 % 2 == 0 { A } else { B }, i % 4)) }
        }
    }

    #[test]
    fn a_change_of_tempo_moves_no_step_off_the_beat() {
        // 120 for two beats, then 90
        let beat = |i: usize| Some(if i < 48128 { i as f64 / 24000.0 } else { 48128.0 / 24000.0 + (i - 48128) as f64 / 32000.0 });
        let mut d = Drummer::default();
        let mut got = run(&mut d, &R, 512, 0..48128, 120.0, beat);
        got.extend(run(&mut d, &R, 512, 48128..112128, 90.0, beat));
        assert_eq!(steps(&got), (0..got.len()).map(|i| (A, i % 4)).collect::<Vec<_>>());
        for (i, x) in got.iter().enumerate() { assert!((beat(x.0).unwrap() - 0.25 * i as f64).abs() < 1e-4, "{i}") }
    }

    #[test]
    fn a_fill_that_is_asked_for_is_the_next_bar_only() {
        let mut d = Drummer::default();
        let mut got = run(&mut d, &R, 100, 0..14000, 120.0, |_| None);
        d.fill();
        got.extend(run(&mut d, &R, 100, 14000..72000, 120.0, |_| None));
        assert_eq!(got.iter().map(|x| x.1).collect::<Vec<_>>(), [[A; 4], [Fill; 4], [A; 4]].concat());
        // stopping forgets one that is still to come
        d.fill();
        d.stop();
        assert_eq!(d.place(), None);
        assert!(run(&mut d, &R, 100, 0..20000, 120.0, |_| None).iter().all(|x| x.1 == A));
        // before the start, it starts with it
        let mut d = Drummer::default();
        d.fill();
        assert_eq!(steps(&run(&mut d, &R, 100, 0..25000, 120.0, |_| None)), [(Fill, 0), (Fill, 1), (Fill, 2), (Fill, 3), (A, 0)]);
    }

    #[test]
    fn whatever_is_changed_while_it_plays_it_stays_in_the_pattern() {
        let mut rng = crate::Noise::new(5);
        let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
        let (mut d, mut at) = (Drummer::default(), 0.0);
        for _ in 0..20000 {
            let r = Rhythm { len: 1 + dice(16), beats: [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125][dice(4)], vary: [Vary::A, Vary::B, Vary::Turns][dice(3)], every: [0, 1, 2, 16][dice(4)] };
            match dice(20) { 0 => at = dice(1000) as f64 * 0.1, 1 => d.stop(), 2 => d.fill(), _ => {} }
            let tempo = 40.0 + dice(260) as f64;
            d.follow(&Transport { tempo, beat: (dice(30) != 0).then_some(at) });
            d.start(&r);
            let mut n = 0;
            for _ in 0..64 {
                if let Some((_, s)) = d.next(&r, SR) { n += 1; assert!(s < r.len) }
                at += tempo / 60.0 / SR as f64;
            }
            assert!(n <= 1);
        }
    }
}
