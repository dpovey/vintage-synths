//! An arpeggiator for any synth: `Arp` says which note is next, `Clock` when, in time with the host's song.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    Up,
    /// Up and down again; the end notes play once: C E G E C E G E.
    UpDown,
    Down,
}

/// The chord being arpeggiated: the keys that are down and, while hold is on, those let go since.
/// It only counts keys, so a synth can keep it up to date with the arpeggiator off and switch over at any time.
#[derive(Clone, Default)]
pub struct Arp {
    down: u128,
    chord: u128,
    hold: bool,
    at: u8,
    falling: bool,
}

impl Arp {
    /// True if this key starts a chord: no other key was down. A chord that was only held is then forgotten.
    pub fn on(&mut self, note: u8) -> bool {
        let first = self.down == 0;
        if first {
            self.chord = 0;
            self.start(note);
        }
        self.down |= 1 << (note & 127);
        self.chord |= self.down;
        first
    }
    pub fn off(&mut self, note: u8) {
        self.down &= !(1 << (note & 127));
        if !self.hold { self.chord = self.down }
    }
    pub fn hold(&mut self, on: bool) {
        self.hold = on;
        if !on { self.chord = self.down }
    }
    pub fn clear(&mut self) {
        (self.down, self.chord) = (0, 0);
    }
    pub fn is_empty(&self) -> bool {
        self.chord == 0
    }
    /// The pattern goes on from this note.
    pub fn start(&mut self, note: u8) {
        (self.at, self.falling) = (note & 127, false);
    }
    /// The next note. With one key it is that key again: a synth then just lets it sound.
    pub fn next(&mut self, order: Order) -> Option<u8> {
        if self.chord == 0 { return None }
        let above = self.chord & !(u128::MAX >> (127 - self.at));
        let below = self.chord & ((1 << self.at) - 1);
        let up = |set: u128| set.trailing_zeros() as u8;
        let down = |set: u128| 127 - set.leading_zeros() as u8;
        self.at = match order {
            Order::Up => up(if above != 0 { above } else { self.chord }),
            Order::Down => down(if below != 0 { below } else { self.chord }),
            Order::UpDown => {
                if self.falling && below == 0 { self.falling = false }
                if !self.falling && above == 0 { self.falling = true }
                match (self.falling, above, below) {
                    (false, _, _) => up(above),
                    (true, _, 0) => up(self.chord), // a single key
                    (true, _, _) => down(below),
                }
            }
        };
        Some(self.at)
    }
}

/// What the host says about its song.
#[derive(Clone, Copy, Debug)]
pub struct Transport {
    /// Beats (quarter notes) a minute.
    pub tempo: f64,
    /// Where the song is, in beats; none while it is stopped.
    pub beat: Option<f64>,
}
impl Default for Transport {
    fn default() -> Self {
        Self { tempo: 120.0, beat: None }
    }
}

/// Ticks on the song's grid while it plays, and at its tempo from the last `restart` while it is stopped.
#[derive(Clone, Default)]
pub struct Clock {
    tempo: f64,
    beat: f64,
    playing: bool,
    /// The last tick, counted in steps of this many beats from the start of the song.
    last: i64,
    step: f64,
    /// Beats since the last tick or restart.
    since: f64,
    jumped: bool,
}

/// How far the host's position may be from ours, in beats, before it counts as a jump: a cycle, a rewind, or the song starting.
const SLACK: f64 = 0.02;

impl Clock {
    /// Call it before notes and before each run of samples, with where the song is at that sample.
    pub fn follow(&mut self, t: &Transport) {
        self.tempo = t.tempo;
        self.playing = t.beat.is_some();
        if let Some(b) = t.beat {
            self.jumped |= (b - self.beat).abs() > SLACK;
            self.beat = b;
        }
    }
    /// A note starts the pattern now. In a playing song the ticks stay on its grid.
    pub fn restart(&mut self, step: f64) {
        if !self.playing { self.beat = 0.0 }
        (self.step, self.last, self.since, self.jumped) = (step, Self::count(self.beat, step), 0.0, false);
    }
    /// The last grid line at or before this beat. A hair early rather than a sample late when the host's position is rounded.
    fn count(beat: f64, step: f64) -> i64 {
        (beat / step + 1e-5).floor() as i64
    }
    /// One sample on; true on a tick.
    #[inline]
    pub fn next(&mut self, step: f64, sr: f32) -> bool {
        // Two ticks are never closer than this. So a chord a little ahead of the beat stands for that beat, and a line played
        // just before the song jumps isn't played again.
        let gap = (step / 4.0).min(0.1);
        let now = Self::count(self.beat, step);
        if step != self.step { (self.step, self.last) = (step, now) }
        if self.jumped {
            // tick only if it landed on a line, give or take the end of a block
            let past = self.beat - now as f64 * step;
            self.last = if past < SLACK.min(gap) && self.since > past + gap { now - 1 } else { now };
            self.jumped = false;
        }
        let tick = now > self.last && self.since >= gap;
        self.last = now;
        if tick { self.since = 0.0 }
        let by = self.tempo / 60.0 / sr as f64;
        self.beat += by;
        self.since += by;
        tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(a: &mut Arp, order: Order, n: usize) -> Vec<u8> {
        (0..n).map(|_| a.next(order).unwrap()).collect()
    }

    #[test]
    fn patterns_go_over_the_held_keys() {
        for (order, want) in [
            (Order::Up, [64, 67, 60, 64, 67, 60]), (Order::Down, [67, 64, 60, 67, 64, 60]), (Order::UpDown, [64, 67, 64, 60, 64, 67]),
        ] {
            let mut a = Arp::default();
            assert!(a.on(60));
            assert!(!a.on(67) && !a.on(64));
            assert_eq!(play(&mut a, order, 6), want, "{order:?}");
        }
    }

    #[test]
    fn one_key_two_keys_and_the_ends_of_the_range() {
        for order in [Order::Up, Order::Down, Order::UpDown] {
            for n in [0, 60, 127] {
                let mut a = Arp::default();
                a.on(n);
                assert_eq!(play(&mut a, order, 3), [n; 3]);
            }
            let mut a = Arp::default();
            a.on(0);
            a.on(127);
            assert_eq!(play(&mut a, order, 4), [127, 0, 127, 0], "{order:?}");
        }
    }

    #[test]
    fn a_key_let_go_leaves_the_pattern() {
        let mut a = Arp::default();
        for n in [60, 64, 67] { a.on(n); }
        a.next(Order::UpDown);
        a.off(64);
        assert_eq!(play(&mut a, Order::UpDown, 3), [67, 60, 67]);
        a.off(60);
        assert_eq!(play(&mut a, Order::UpDown, 2), [67, 67]);
        a.off(67);
        assert_eq!(a.next(Order::UpDown), None);
    }

    #[test]
    fn hold_keeps_the_chord_until_the_next_one() {
        let mut a = Arp::default();
        a.hold(true);
        a.on(60);
        a.on(64);
        a.off(60);
        a.off(64);
        assert_eq!(play(&mut a, Order::Up, 2), [64, 60]);
        assert!(a.on(50), "a new chord");
        a.on(53);
        assert_eq!(play(&mut a, Order::Up, 3), [53, 50, 53]);
        a.off(50);
        a.hold(false);
        assert_eq!(play(&mut a, Order::Up, 2), [53, 53]);
        a.off(53);
        assert!(a.is_empty());
    }

    /// Ticks as sample numbers, over blocks of 512 as a host sends them.
    fn ticks(c: &mut Clock, step: f64, from: Option<f64>, samples: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for at in (0..samples).step_by(512) {
            // hosts round the position
            let beat = from.map(|b| ((b + at as f64 / 24000.0) * 1e7).round() / 1e7);
            c.follow(&Transport { tempo: 120.0, beat });
            for i in at..(at + 512).min(samples) {
                if c.next(step, 48000.0) { out.push(i) }
            }
        }
        out
    }

    #[test]
    fn ticks_stay_on_the_song() {
        for (step, n) in [(0.25, 6000), (1.0 / 3.0, 8000), (1.0 / 6.0, 4000)] {
            let mut c = Clock::default();
            c.follow(&Transport { tempo: 120.0, beat: Some(8.0) });
            c.restart(step);
            let got = ticks(&mut c, step, Some(8.0), 48000);
            assert_eq!(got.len(), 48000 / n - 1, "{step}");
            for (k, t) in got.iter().enumerate() { assert!(t.abs_diff((k + 1) * n) <= 1, "{step}: {t}") }
        }
    }

    #[test]
    fn a_chord_early_or_late_does_not_move_the_grid() {
        // 16ths; the chord comes 0.02 beats before beat 4, then 0.1 after it
        for (at, first) in [(3.98, 0.27), (4.1, 0.15)] {
            let mut c = Clock::default();
            c.follow(&Transport { tempo: 120.0, beat: Some(at) });
            c.restart(0.25);
            let got = ticks(&mut c, 0.25, Some(at), 24000);
            assert!((got[0] as f64 / 24000.0 - first).abs() < 1e-3, "{at}: {got:?}");
        }
    }

    #[test]
    fn stopped_it_runs_from_the_chord_and_a_cycle_starts_on_a_tick() {
        let mut c = Clock::default();
        c.follow(&Transport::default());
        c.restart(0.5);
        assert_eq!(ticks(&mut c, 0.5, None, 40000), [12000, 24000, 36000]);
        // the song starts at beat 0, plays on into beat 1, and the cycle goes back to 0
        assert_eq!(ticks(&mut c, 0.5, Some(0.0), 30208)[0], 0);
        assert_eq!(ticks(&mut c, 0.5, Some(0.0), 12500), [0, 12000]);
    }

    #[test]
    fn a_cycle_that_wraps_inside_a_block_does_not_step_twice() {
        // 16ths over beats 0 to 4 in blocks that don't fit: the host only says so at the next block
        let mut c = Clock::default();
        let at = |i: usize| (i as f64 / 24000.0) % 4.0;
        c.follow(&Transport { tempo: 120.0, beat: Some(0.0) });
        c.restart(0.25);
        let mut ticks = Vec::new();
        for start in (0..400_000).step_by(1000) {
            c.follow(&Transport { tempo: 120.0, beat: Some(at(start)) });
            for i in start..start + 1000 {
                if c.next(0.25, 48000.0) { ticks.push(i) }
            }
        }
        for (k, t) in ticks.iter().enumerate() { assert!(t.abs_diff((k + 1) * 6000) <= 1, "tick {k} at {t}") }
        // a jump into the middle of a step waits for the next line
        c.follow(&Transport { tempo: 120.0, beat: Some(1.1) });
        let n = (0..24000i32).find(|_| c.next(0.25, 48000.0)).unwrap();
        assert!(n.abs_diff(3600) <= 1, "{n}");
    }

    #[test]
    fn a_chord_off_the_beat_gets_the_next_beat() {
        for (at, wait) in [(0.5, 0.5), (0.75, 0.25), (0.95, 1.05)] {
            let mut c = Clock::default();
            c.follow(&Transport { tempo: 120.0, beat: Some(at) });
            c.restart(1.0);
            let n = (0..48000).find(|_| c.next(1.0, 48000.0)).unwrap();
            assert!((n as f64 / 24000.0 - wait).abs() < 1e-3, "{at}: {n}");
        }
    }
}
