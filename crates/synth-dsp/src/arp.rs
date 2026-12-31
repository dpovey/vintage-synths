//! Arpeggiators for any synth: `Arp` or `OctaveArp` says which note is next, `Clock` when, in time with the host's song.

use crate::Noise;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Climb {
    Up,
    Down,
    /// The end notes play once, as in `Order::UpDown`.
    UpDown,
    Random,
}

/// An arpeggiator that plays the keys in the order they were pressed, then the same an octave up, for as many octaves as it is
/// given and never above its top note, though the keys themselves always play. Like `Arp`, it only counts keys.
#[derive(Clone)]
pub struct OctaveArp {
    /// The chord, first pressed first, and whether each key is still down.
    keys: [(u8, bool); Self::MAX],
    n: usize,
    hold: bool,
    /// Octave and key of the note that sounds.
    at: (usize, usize),
    /// The key that sounds was let go: `at` is the one that came after it, which has not been played.
    gone: bool,
    falling: bool,
    octaves: usize,
    top: u8,
    noise: Noise,
}

impl OctaveArp {
    /// Keys it hears at once.
    const MAX: usize = 32;

    pub fn new(octaves: usize, top: u8, seed: u32) -> Self {
        Self { keys: [(0, false); Self::MAX], n: 0, hold: false, at: (0, 0), gone: false, falling: false, octaves: octaves.max(1), top, noise: Noise::new(seed) }
    }
    /// True if this key starts a chord: no other key was down. A chord that was only held is then forgotten.
    pub fn on(&mut self, note: u8) -> bool {
        let first = !self.keys[..self.n].iter().any(|k| k.1);
        if first { self.n = 0 }
        if let Some(k) = self.keys[..self.n].iter_mut().find(|k| k.0 == note) {
            k.1 = true;
        } else if self.n < Self::MAX {
            self.keys[self.n] = (note, true);
            self.n += 1;
        }
        first
    }
    pub fn off(&mut self, note: u8) {
        self.keys[..self.n].iter_mut().filter(|k| k.0 == note).for_each(|k| k.1 = false);
        self.drop_released();
    }
    pub fn hold(&mut self, on: bool) {
        self.hold = on;
        self.drop_released();
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    /// How far it climbs from now on.
    pub fn climb(&mut self, octaves: usize) {
        self.octaves = octaves.max(1);
        self.at.0 = self.at.0.min(self.octaves - 1);
    }
    /// The chord as it was pressed, and whether each key is still down.
    pub fn keys(&self) -> impl Iterator<Item = (u8, bool)> + use<> {
        self.keys.into_iter().take(self.n)
    }
    /// The key that the note comes from which `start` or `next` gave last: itself, or one some octaves below.
    pub fn from(&self) -> u8 {
        self.keys[self.at.1].0
    }
    /// The first note of the pattern: the first key, for `Down` the last one that plays in the highest octave.
    pub fn start(&mut self, climb: Climb) -> Option<u8> {
        if self.n == 0 { return None }
        self.falling = climb == Climb::Down;
        self.gone = false;
        self.at = self.end(climb == Climb::Down);
        Some(self.note(self.at))
    }
    /// The next note.
    pub fn next(&mut self, climb: Climb) -> Option<u8> {
        if self.n == 0 { return None }
        let (below, above) = (self.beside(false), self.beside(true));
        self.at = match climb {
            Climb::Up => above.unwrap_or_else(|| self.end(false)),
            Climb::Down => below.unwrap_or_else(|| self.end(true)),
            Climb::UpDown => {
                if self.falling && below.is_none() { self.falling = false }
                if !self.falling && above.is_none() { self.falling = true }
                (if self.falling { below } else { above }).unwrap_or(self.at)
            }
            Climb::Random => {
                let all = self.n * self.octaves;
                let from = ((0.5 + 0.5 * self.noise.next()) * all as f32) as usize;
                let last = (!self.gone).then(|| self.note(self.at));
                // from a random place, the first that plays and is a new note
                (0..all).map(|i| self.place((from + i) % all)).find(|p| self.plays(*p) && Some(self.note(*p)) != last).unwrap_or(self.at)
            }
        };
        self.gone = false;
        Some(self.note(self.at))
    }

    /// The first or last place that plays.
    fn end(&self, last: bool) -> (usize, usize) {
        let all = self.n * self.octaves;
        (0..all).map(|i| self.place(if last { all - 1 - i } else { i })).find(|p| self.plays(*p)).unwrap_or((0, 0))
    }
    fn place(&self, i: usize) -> (usize, usize) {
        (i / self.n, i % self.n)
    }
    fn plays(&self, (octave, key): (usize, usize)) -> bool {
        octave == 0 || self.keys[key].0 as usize + 12 * octave <= self.top as usize
    }
    fn note(&self, (octave, key): (usize, usize)) -> u8 {
        self.keys[key].0 + 12 * octave as u8
    }
    fn beside(&self, up: bool) -> Option<(usize, usize)> {
        let (at, all) = (self.at.0 * self.n + self.at.1, self.n * self.octaves);
        if up { (at + !self.gone as usize..all).map(|i| self.place(i)).find(|p| self.plays(*p)) } else { (0..at).rev().map(|i| self.place(i)).find(|p| self.plays(*p)) }
    }
    fn drop_released(&mut self) {
        if self.hold { return }
        let (mut n, mut key) = (0, self.at.1);
        for i in 0..self.n {
            if self.keys[i].1 {
                self.keys[n] = self.keys[i];
                n += 1;
            } else if i < self.at.1 {
                key -= 1;
            } else if i == self.at.1 {
                self.gone = true;
            }
        }
        (self.n, self.at.1) = (n, key);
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
    /// What the first half of every so many steps gets beyond half of their time, 0..0.5, and how many those are: now, and from the next of them on.
    swing: Swing,
    swing_next: Swing,
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Swing {
    more: f64,
    steps: i64,
}
impl Swing {
    /// Whether these steps begin or end on a line.
    fn meets(&self, line: i64) -> bool {
        self.more == 0.0 || line.rem_euclid(self.steps) == 0
    }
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
        self.swing = self.swing_next;
        (self.step, self.last, self.since, self.jumped) = (step, self.count(self.beat, step), 0.0, false);
    }
    /// Of every `steps` steps, an even number, the first half become longer and the others shorter by as much: with 0 all stay even, and with 0.25
    /// the first are three times as long. Two sixteenths swing sixteenths, four swing eighths. It takes effect where the next such group begins, so
    /// that no step comes twice or not at all.
    pub fn swing(&mut self, more: f64, steps: u32) {
        // six to one, where the short ones are still longer than the gap that `next` keeps
        self.swing_next = Swing { more: more.clamp(0.0, 0.3572), steps: (steps as i64 / 2 * 2).max(2) };
    }
    /// From here on every line of a playing song counts, however close the next one is.
    pub fn join(&mut self) {
        self.since = f64::INFINITY;
    }
    /// The last grid line at or before this beat. A hair early rather than a sample late when the host's position is rounded.
    fn count(&self, beat: f64, step: f64) -> i64 {
        (self.steps(beat, step) + 1e-5).floor() as i64
    }
    /// How many steps there are up to a beat, and where a step begins.
    fn steps(&self, beat: f64, step: f64) -> f64 {
        if self.swing.more == 0.0 { return beat / step }
        let (all, long) = (self.swing.steps as f64, 0.5 + self.swing.more);
        let (x, half) = (beat / (all * step), all / 2.0);
        let (n, f) = (x.floor(), x - x.floor());
        all * n + if f < long { half * f / long } else { half + half * (f - long) / (1.0 - long) }
    }
    fn begin(&self, line: i64, step: f64) -> f64 {
        if self.swing.more == 0.0 { return line as f64 * step }
        let (all, long) = (self.swing.steps, 0.5 + self.swing.more);
        let (n, i, half) = (line.div_euclid(all) as f64, line.rem_euclid(all) as f64, all as f64 / 2.0);
        all as f64 * step * (n + if i < half { i / half * long } else { long + (i / half - 1.0) * (1.0 - long) })
    }
    /// One sample on; true on a tick.
    #[inline]
    pub fn next(&mut self, step: f64, sr: f32) -> bool {
        // Two ticks are never closer than this. So a chord a little ahead of the beat stands for that beat, and a line played
        // just before the song jumps isn't played again.
        let gap = (step / 4.0).min(0.1);
        if self.swing != self.swing_next {
            // in a group's first step, if that is where it then still is
            let was = std::mem::replace(&mut self.swing, self.swing_next);
            let here = self.swing.meets(self.last) && was.meets(self.last) && self.beat >= self.begin(self.last, step) && self.count(self.beat, step) == self.last;
            if !(here || self.jumped || step != self.step) { self.swing = was }
        }
        let now = self.count(self.beat, step);
        if step != self.step { (self.step, self.last) = (step, now) }
        if self.jumped {
            // tick only if it landed on a line, give or take the end of a block
            let past = self.beat - self.begin(now, step);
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
    /// The grid line it last passed, counted from the start of the song or, while that is stopped, from the last `restart`.
    pub fn line(&self) -> i64 {
        self.last
    }
    /// How long the step from that line to the next one is, in beats.
    pub fn length(&self) -> f64 {
        self.begin(self.last + 1, self.step) - self.begin(self.last, self.step)
    }
    /// How far it has come from that line to the next one, 0..1.
    pub fn progress(&self) -> f64 {
        if self.step > 0.0 { self.steps(self.beat, self.step) - self.last as f64 } else { 0.0 }
    }
    pub fn playing(&self) -> bool {
        self.playing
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

    fn climb(keys: &[u8], how: Climb, n: usize) -> Vec<u8> {
        let mut a = OctaveArp::new(4, 96, 1);
        for k in keys { a.on(*k); }
        (0..n).map(|i| if i == 0 { a.start(how).unwrap() } else { a.next(how).unwrap() }).collect()
    }

    #[test]
    fn it_climbs_fewer_octaves_from_the_next_note_on() {
        let mut a = OctaveArp::new(4, 96, 1);
        a.on(48);
        assert_eq!([a.start(Climb::Up), a.next(Climb::Up), a.next(Climb::Up)], [Some(48), Some(60), Some(72)]);
        a.climb(2);
        assert_eq!([(); 3].map(|_| a.next(Climb::Up)), [Some(48), Some(60), Some(48)]);
        a.climb(3);
        assert_eq!([(); 3].map(|_| a.next(Climb::Up)), [Some(60), Some(72), Some(48)]);
    }
    #[test]
    fn octaves_go_over_the_keys_as_they_were_pressed_up_to_the_top_note() {
        assert_eq!(climb(&[48], Climb::Up, 6), [48, 60, 72, 84, 48, 60]);
        assert_eq!(climb(&[48], Climb::Down, 6), [84, 72, 60, 48, 84, 72]);
        assert_eq!(climb(&[48], Climb::UpDown, 8), [48, 60, 72, 84, 72, 60, 48, 60]);
        // G is pressed after C, though E is between them
        assert_eq!(climb(&[60, 67, 64], Climb::Up, 11), [60, 67, 64, 72, 79, 76, 84, 91, 88, 96, 60]);
        assert_eq!(climb(&[60, 67, 64], Climb::Down, 11), [96, 88, 91, 84, 76, 79, 72, 64, 67, 60, 96]);
        assert_eq!(climb(&[100, 60], Climb::Up, 6), [100, 60, 72, 84, 96, 100], "a key above the top still plays");
        for how in [Climb::Up, Climb::Down, Climb::UpDown, Climb::Random] { assert_eq!(climb(&[96], how, 3), [96; 3]) }
    }

    #[test]
    fn random_uses_every_note_and_repeats_none_at_once() {
        let x = climb(&[60, 64, 67], Climb::Random, 400);
        assert!(x.windows(2).all(|w| w[0] != w[1]));
        let set: std::collections::BTreeSet<u8> = x.iter().copied().collect();
        assert_eq!(set.into_iter().collect::<Vec<_>>(), [60, 64, 67, 72, 76, 79, 84, 88, 91, 96]);
        assert_eq!(x[0], 60);
    }

    #[test]
    fn letting_go_of_the_key_that_sounds_skips_nothing() {
        for (climb, let_go, want) in [
            (Climb::Up, 48, [52, 55, 64]), (Climb::Up, 52, [55, 60, 67]), (Climb::Up, 55, [60, 64, 72]),
            (Climb::Down, 48, [55, 52, 0]), (Climb::Down, 52, [48, 0, 0]), (Climb::UpDown, 52, [55, 60, 67]),
        ] {
            let mut a = OctaveArp::new(4, 96, 1);
            for n in [48, 52, 55] { a.on(n); }
            let mut at = a.start(Climb::Up).unwrap();
            while at != let_go { at = a.next(Climb::Up).unwrap() }
            if climb == Climb::Down && let_go == 48 {
                // from the octave above, down over the gap
                while at != 60 { at = a.next(Climb::Up).unwrap() }
            }
            a.off(let_go);
            for w in want.into_iter().take_while(|w| *w != 0) { assert_eq!(a.next(climb), Some(w), "{climb:?} without {let_go}") }
        }
        // two let go at once, and at random the ones that are left
        let mut a = OctaveArp::new(1, 96, 1);
        for n in [48, 52, 55] { a.on(n); }
        a.start(Climb::Up);
        a.off(48);
        a.off(52);
        for climb in [Climb::Up, Climb::Down, Climb::UpDown, Climb::Random] {
            let mut a = a.clone();
            assert_eq!([a.next(climb), a.next(climb)], [Some(55); 2], "{climb:?}");
        }
    }

    #[test]
    fn down_starts_at_the_top_with_a_chord_already_held() {
        let mut a = OctaveArp::new(4, 96, 1);
        a.on(67);
        a.on(60);
        assert_eq!(a.start(Climb::Down), Some(96));
        assert_eq!([(); 3].map(|_| a.next(Climb::Down).unwrap()), [84, 91, 72]);
    }

    #[test]
    fn keys_leave_an_octave_pattern_and_hold_keeps_them() {
        let mut a = OctaveArp::new(4, 96, 1);
        for k in [48, 52, 55] { a.on(k); }
        a.start(Climb::Up);
        a.next(Climb::Up);
        a.next(Climb::Up);
        a.off(48); // before the one that sounds: the pattern goes on from there
        assert_eq!([(); 3].map(|_| a.next(Climb::Up).unwrap()), [64, 67, 76]);
        a.off(55);
        assert_eq!(a.next(Climb::Up), Some(88));
        a.hold(true);
        a.off(52);
        assert_eq!(a.next(Climb::Up), Some(52));
        assert!(a.on(50), "a new chord");
        assert_eq!(a.start(Climb::Up), Some(50));
        a.off(50);
        a.hold(false);
        assert!(a.is_empty() && a.next(Climb::Random).is_none());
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
    fn swing_moves_three_of_four_steps_and_never_the_first() {
        // 120 beats a minute at 48 kHz: 6000 samples to a sixteenth. Three to one is 9000, 9000, 3000, 3000
        for song in [false, true] {
            let mut c = Clock::default();
            c.swing(0.25, 4);
            c.follow(&Transport { tempo: 120.0, beat: song.then_some(0.0) });
            c.restart(0.25);
            let at: Vec<usize> = (0..60000).filter(|_| c.next(0.25, 48000.0)).collect();
            for (i, x) in at.iter().enumerate() {
                let i = i + 1;
                let want = 24000 * (i / 4) + [0, 9000, 18000, 21000][i % 4];
                assert!(x.abs_diff(want) <= 2, "{i}: {x} for {want}");
            }
            assert_eq!(at.len(), 9);
            // sixteenths: every other one is late
            c.swing(1.0 / 6.0, 2);
            c.follow(&Transport { tempo: 120.0, beat: song.then_some(0.0) });
            c.restart(0.25);
            let at: Vec<usize> = (0..30000).filter(|_| c.next(0.25, 48000.0)).collect();
            assert!(at.iter().zip([8000, 12000, 20000, 24000]).all(|(x, want)| x.abs_diff(want) <= 2) && at.len() == 4, "{at:?}");
        }
    }

    #[test]
    fn swing_changes_without_losing_or_repeating_a_step() {
        let mut rng = crate::Noise::new(3);
        let mut c = Clock::default();
        c.follow(&Transport { tempo: 140.0, beat: None });
        c.restart(0.25);
        let mut line = 0;
        for i in 0..2_000_000 {
            if i % 997 == 0 { c.swing(0.2 + 0.2 * rng.next() as f64, [2, 4, 8][i / 997 % 3]) }
            let tick = c.next(0.25, 48000.0);
            assert_eq!(c.line() - line, tick as i64, "{i}");
            line = c.line();
        }
        assert_eq!(line, (2_000_000.0f64 * 140.0 / 60.0 / 48000.0 / 0.25) as i64);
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
