//! A step sequencer for one voice. A step is a note, a tie, which lets the note before it sound on, or a rest; a note may be accented,
//! and may slide, which holds the gate open into the next note and glides to that instead of starting it.
//!
//! Its place comes from the song's position, not from counting: wherever the song starts, jumps or repeats, step 1 falls on the same beat.

use crate::arp::{Clock, Transport};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Time {
    #[default]
    Note,
    Tie,
    Rest,
}
/// As Bass-R81's switch has them.
impl crate::value::Position for Time {
    const ALL: &'static [Self] = &[Self::Rest, Self::Note, Self::Tie];
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Step {
    /// Semitones from the pattern's key.
    pub note: i8,
    pub accent: bool,
    pub slide: bool,
    pub time: Time,
}
pub const STEPS: usize = 16;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pattern {
    pub steps: [Step; STEPS],
    /// How many of them play.
    pub len: usize,
    /// How long each is, in beats.
    pub beats: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Start { note: i8, accent: bool },
    /// The note that sounds glides here.
    Slide { note: i8 },
    End,
}

/// The gate is open for 7/12 of a step.
pub const GATE: f64 = 7.0 / 12.0;
/// Started in a playing song at most this far into a step, it still plays that step.
const LATE: f64 = 0.25;

#[derive(Clone, Default)]
pub struct Player {
    clock: Clock,
    on: bool,
    /// Just started: the first step may be due though no line was passed.
    fresh: bool,
    at: usize,
    gate: bool,
    /// The note that sounds is marked to slide, or a tie after it is.
    marked: bool,
    /// It was still open when its step ended, to slide.
    sliding: bool,
}

impl Player {
    /// Call it before each run of samples, with where the song is; without a beat, it keeps its own time at that tempo.
    pub fn follow(&mut self, t: &Transport) {
        self.clock.follow(t);
    }
    /// From step 1, or in a playing song from where that is.
    pub fn start(&mut self, p: &Pattern) {
        if self.on { return }
        (self.on, self.fresh) = (true, true);
        if self.clock.playing() { self.clock.join() } else { self.clock.restart(p.beats) }
    }
    pub fn stop(&mut self) -> Option<Event> {
        self.on = false;
        self.end()
    }
    pub fn running(&self) -> bool {
        self.on
    }
    /// The step it is at, from 0, while it runs.
    pub fn step(&self) -> Option<usize> {
        self.on.then_some(self.at)
    }
    /// Something else ended the note that sounded.
    pub fn cut(&mut self) {
        (self.gate, self.sliding) = (false, false);
    }
    fn end(&mut self) -> Option<Event> {
        self.sliding = false;
        std::mem::take(&mut self.gate).then_some(Event::End)
    }

    /// One sample on, also while it is stopped.
    #[inline]
    pub fn next(&mut self, p: &Pattern, sr: f32) -> Option<Event> {
        let gone = self.clock.progress();
        let tick = self.clock.next(p.beats, sr);
        if !self.on { return None }
        let len = p.len.clamp(1, STEPS);
        let at = self.clock.line().rem_euclid(len as i64) as usize;
        let late = std::mem::take(&mut self.fresh) && self.clock.progress() < LATE;
        if tick || late {
            self.at = at;
            return self.play(&p.steps[at]);
        }
        if at != self.at {
            // the song jumped into the middle of a step
            self.at = at;
            return self.end();
        }
        if self.gate && !self.sliding && gone >= GATE - 1e-5 {
            let next = p.steps[(at + 1) % len].time;
            if next == Time::Tie { return None }
            if next == Time::Rest || !self.marked { return self.end() }
            self.sliding = true;
        }
        None
    }

    fn play(&mut self, s: &Step) -> Option<Event> {
        let slides = std::mem::take(&mut self.sliding) && self.gate;
        match s.time {
            Time::Note => {
                (self.gate, self.marked) = (true, s.slide);
                Some(if slides { Event::Slide { note: s.note } } else { Event::Start { note: s.note, accent: s.accent } })
            }
            Time::Tie => {
                self.marked |= s.slide;
                None
            }
            Time::Rest => self.end(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::*;

    const SR: f32 = 48000.0;
    const N: Step = Step { note: 0, accent: false, slide: false, time: Time::Note };
    const TIE: Step = Step { time: Time::Tie, ..N };
    const REST: Step = Step { time: Time::Rest, ..N };
    /// Its notes are the steps' numbers.
    fn pattern(steps: &[Step]) -> Pattern {
        let mut p = Pattern { steps: [N; STEPS], len: steps.len(), beats: 0.25 };
        for (i, (to, s)) in p.steps.iter_mut().zip(steps).enumerate() { *to = Step { note: i as i8, ..*s } }
        p
    }
    /// What happens, and at which sample, in blocks as a host sends them. `beat`: the song's place at a sample, which hosts round.
    fn run(q: &mut Player, p: &Pattern, block: usize, samples: std::ops::Range<usize>, tempo: f64, beat: impl Fn(usize) -> Option<f64>) -> Vec<(usize, Event)> {
        let mut out = Vec::new();
        for from in samples.clone().step_by(block) {
            q.follow(&Transport { tempo, beat: beat(from).map(|b| (b * 1e7).round() / 1e7) });
            if !q.running() { q.start(p) }
            for i in from..(from + block).min(samples.end) { out.extend(q.next(p, SR).map(|e| (i, e))) }
        }
        out
    }
    /// 120 beats a minute from this beat: 6000 samples to a sixteenth.
    fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
    fn near(got: &[(usize, Event)], want: &[(usize, Event)]) {
        assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| g.1 == w.1 && g.0.abs_diff(w.0) <= 1), "{got:?}\nfor {want:?}");
    }
    fn on(note: i8) -> Event { Start { note, accent: false } }

    #[test]
    fn notes_ties_rests_and_slides() {
        let slide = Step { slide: true, ..N };
        let p = pattern(&[N, TIE, REST, slide, N, slide, REST, Step { accent: true, slide: true, ..N }, TIE, N]);
        let got = run(&mut Player::default(), &p, 512, 0..60000, 120.0, |_| None);
        near(&got, &[
            (0, on(0)), (9500, End), (18000, on(3)), (24000, Slide { note: 4 }), (27500, End),
            // nothing to slide to
            (30000, on(5)), (33500, End),
            // the slide comes after the tie
            (42000, Start { note: 7, accent: true }), (54000, Slide { note: 9 }), (57500, End),
        ]);
    }

    #[test]
    fn slides_and_ties_go_on_round_the_end() {
        let p = pattern(&[N, REST, REST, Step { slide: true, ..N }]);
        let got = run(&mut Player::default(), &p, 100, 0..30000, 120.0, |_| None);
        near(&got, &[(0, on(0)), (3500, End), (18000, on(3)), (24000, Slide { note: 0 }), (27500, End)]);
        let got = run(&mut Player::default(), &pattern(&[TIE, N]), 100, 0..20000, 120.0, |_| None);
        near(&got, &[(6000, on(1)), (15500, End), (18000, on(1))]);
        // one step that slides into itself, and ties alone
        assert_eq!(run(&mut Player::default(), &pattern(&[Step { slide: true, ..N }]), 100, 0..12100, 120.0, |_| None).len(), 3);
        assert_eq!(run(&mut Player::default(), &pattern(&[TIE, TIE]), 100, 0..30000, 120.0, |_| None), []);
    }

    #[test]
    fn blocks_do_not_change_the_time() {
        let p = pattern(&[N, Step { slide: true, ..N }, N, TIE, REST, N, N]);
        for (from, tempo) in [(0.0, 120.0), (7.3, 133.7), (1021.9, 97.1)] {
            let beat = |i: usize| Some(from + i as f64 * tempo / 60.0 / SR as f64);
            let one = run(&mut Player::default(), &p, 1, 0..400_000, tempo, beat);
            for block in [32, 441, 1024, 4096] {
                near(&run(&mut Player::default(), &p, block, 0..400_000, tempo, beat), &one);
            }
            // each start is where its step is in the song, but for the first, which may be late
            for (i, e) in &one[1..] {
                if let Start { note, .. } = e {
                    let steps = beat(*i).unwrap() / 0.25;
                    assert!((steps - steps.round()).abs() < 1e-3 && steps.round() as i64 % 7 == *note as i64, "{note} at {steps}");
                }
            }
        }
    }

    #[test]
    fn a_change_of_tempo_moves_the_steps_with_the_song() {
        let p = pattern(&[N; 16]);
        let mut q = Player::default();
        run(&mut q, &p, 500, 0..12000, 120.0, song(0.0));
        // beat 0.5 at sample 12000, then half as fast
        let got = run(&mut q, &p, 500, 12000..60000, 60.0, |i| Some(0.5 + (i - 12000) as f64 / 48000.0));
        near(&got, &[(12000, on(2)), (19000, End), (24000, on(3)), (31000, End), (36000, on(4)), (43000, End), (48000, on(5)), (55000, End)]);
    }

    #[test]
    fn a_cycle_plays_its_first_step_once_and_leaves_no_note_open() {
        // four steps round and round, in blocks that end off the cycle; the host says so only at the next one
        let p = pattern(&[N, N, N, Step { slide: true, ..N }]);
        let got = run(&mut Player::default(), &p, 1000, 0..240_000, 120.0, |i| Some((i as f64 / 24000.0) % 1.0));
        let starts: Vec<_> = got.iter().filter(|e| e.1 != End).collect();
        assert_eq!(starts.len(), 40);
        for (k, (i, e)) in starts.into_iter().enumerate() {
            assert!(i.abs_diff(k * 6000) <= 1, "{k} at {i}");
            assert_eq!(*e, if k > 0 && k % 4 == 0 { Slide { note: 0 } } else { on(k as i8 % 4) });
        }
        // a jump out of a held note into the middle of another step ends it; the next line plays
        let mut q = Player::default();
        let held = pattern(&[N, TIE, TIE, TIE, N, N, N, N]);
        run(&mut q, &held, 500, 0..3000, 120.0, song(0.0));
        near(&run(&mut q, &held, 500, 3000..12000, 120.0, |i| Some(1.3 + (i - 3000) as f64 / 24000.0)), &[(3000, End), (7800, on(6)), (11300, End)]);
    }

    #[test]
    fn it_starts_where_the_song_is() {
        // before the song's start, on a line, a little late, and too late
        let p = pattern(&[N; 16]);
        for (from, first, note) in [(-0.5, 0, 14), (4.0, 0, 0), (4.05, 0, 0), (4.1, 3600, 1), (3.995, 120, 0)] {
            let got = run(&mut Player::default(), &p, 512, 0..12000, 120.0, song(from));
            assert!(got[0].0.abs_diff(first) <= 1 && got[0].1 == on(note), "from {from}: {got:?}");
        }
    }

    #[test]
    fn stopped_it_ends_its_note_and_starts_again_from_the_first() {
        let p = pattern(&[Step { slide: true, ..N }; 16]);
        let mut q = Player::default();
        run(&mut q, &p, 512, 0..20000, 120.0, |_| None);
        assert_eq!((q.stop(), q.stop(), q.step()), (Some(End), None, None));
        assert!((0..20000).all(|_| q.next(&p, SR).is_none()));
        assert_eq!(run(&mut q, &p, 512, 0..10, 120.0, |_| None), [(0, on(0))]);
    }

    #[test]
    fn a_song_that_stops_leaves_it_running_in_its_own_time() {
        let p = pattern(&[N; 4]);
        let mut q = Player::default();
        run(&mut q, &p, 500, 0..12000, 120.0, song(0.0));
        near(&run(&mut q, &p, 500, 12000..24100, 60.0, |_| None), &[(12000, on(2)), (19000, End), (24000, on(3))]);
    }

    #[test]
    fn any_edit_while_it_plays_leaves_every_note_ended() {
        let mut noise = crate::Noise::new(5);
        let mut r = move |n: usize| ((0.5 + 0.5 * noise.next()) * n as f32) as usize % n;
        let (mut q, mut p, mut open) = (Player::default(), pattern(&[N; 16]), false);
        let mut at = 0.0;
        for _ in 0..4000 {
            p.steps[r(16)] = Step { note: r(12) as i8, accent: r(2) == 0, slide: r(2) == 0, time: [Time::Note, Time::Tie, Time::Rest][r(3)] };
            if r(9) == 0 { p.len = 1 + r(16) }
            if r(20) == 0 { p.beats = [0.5, 0.25, 0.125, 1.0 / 6.0][r(4)] }
            if r(9) == 0 { at = r(64) as f64 / 7.0 }
            q.follow(&Transport { tempo: 140.0, beat: (r(30) != 0).then_some(at) });
            if r(40) == 0 { if q.stop().is_some() { assert!(std::mem::take(&mut open)) } assert!(!open) } else { q.start(&p) }
            for _ in 0..700 {
                match q.next(&p, SR) {
                    Some(Start { .. }) => open = true,
                    Some(Slide { .. }) => assert!(open),
                    Some(End) => assert!(std::mem::take(&mut open), "ended twice"),
                    None => {}
                }
                at += 140.0 / 60.0 / SR as f64;
            }
        }
        p.steps = [REST; STEPS];
        for _ in 0..40000 { if q.next(&p, SR) == Some(End) { open = false } }
        assert!(!open);
    }
}
