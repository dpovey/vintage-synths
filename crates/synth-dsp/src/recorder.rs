//! A sequencer that records what is played, in the player's own time: which key goes down and comes up when. A clock goes round at a
//! speed of its own; recording waits for the first note, and whatever the length was then, the clock's speed sets the tempo.

/// A key, and when it goes down and comes up, as shares of the longest sequence, 0..1.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Held {
    pub key: u8,
    pub start: f32,
    pub stop: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Heard {
    Down(u8),
    Up,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Still,
    /// Armed until the first note, then recording.
    Record,
    Play,
}
impl crate::value::Position for Mode {
    const ALL: &'static [Self] = &[Self::Still, Self::Record, Self::Play];
}

pub struct Recorder<const N: usize> {
    notes: [Held; N],
    len: usize,
    /// Where it starts again.
    end: f32,
    mode: Mode,
    /// 0..1 of the longest sequence. Doubles, or a slow clock would stand still.
    at: f64,
    /// Recording has begun, or is open for a note that hasn't come up.
    begun: bool,
    open: Option<usize>,
    /// The next note to play.
    next: usize,
    sounding: Option<usize>,
}

impl<const N: usize> Default for Recorder<N> {
    fn default() -> Self {
        Self { notes: [Held::default(); N], len: 0, end: 1.0, mode: Mode::Still, at: 0.0, begun: false, open: None, next: 0, sounding: None }
    }
}

impl<const N: usize> Recorder<N> {
    pub fn notes(&self) -> &[Held] {
        &self.notes[..self.len]
    }
    pub fn end(&self) -> f32 {
        self.end
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    /// Where the clock is, 0..1 of the longest sequence.
    pub fn at(&self) -> f32 {
        self.at as f32
    }
    /// Puts this in place of what there is, also of a recording that isn't finished: notes in the order they start.
    pub fn load(&mut self, notes: impl Iterator<Item = Held>, end: f32) {
        if self.mode == Mode::Record { (self.mode, self.begun, self.open) = (Mode::Still, false, None) }
        self.len = 0;
        for n in notes.take(N) {
            self.notes[self.len] = n;
            self.len += 1;
        }
        self.end = end.clamp(1e-6, 1.0);
        self.rewind();
    }
    /// Back to the beginning, unless it records: the notes would no longer be in order.
    pub fn rewind(&mut self) {
        if self.mode != Mode::Record { self.start() }
    }
    fn start(&mut self) {
        (self.at, self.next, self.sounding) = (0.0, 0, None);
    }
    /// Record empties it. Play after recording ends the sequence there, and starts it from its beginning.
    pub fn set(&mut self, mode: Mode) {
        if mode == self.mode { return }
        if self.mode == Mode::Record { self.stop() }
        self.mode = mode;
        if mode == Mode::Record { (self.len, self.end, self.begun, self.open) = (0, 1.0, false, None) }
        self.start();
    }
    /// Recording is over, here.
    fn stop(&mut self) {
        self.up();
        if self.begun { self.end = (self.at as f32).max(1e-6) }
        self.begun = false;
    }
    /// A key goes down while recording; the one before it comes up.
    pub fn down(&mut self, key: u8) {
        if self.mode != Mode::Record { return }
        self.up();
        self.begun = true;
        if self.len == N { return }
        self.notes[self.len] = Held { key, start: self.at as f32, stop: self.at as f32 };
        self.open = Some(self.len);
        self.len += 1;
    }
    pub fn up(&mut self) {
        if let Some(i) = self.open.take() { self.notes[i].stop = self.at as f32 }
    }
    /// One step of the clock, `step` of the longest sequence. What there is to hear, at most two things in their order. A recording that
    /// gets to the end plays from there on.
    #[inline]
    pub fn next(&mut self, step: f64) -> [Option<Heard>; 2] {
        let mut heard = [None, None];
        match self.mode {
            Mode::Still => {}
            Mode::Record => {
                if !self.begun { return heard }
                self.at = (self.at + step).min(1.0);
                if self.at >= 1.0 {
                    self.set(Mode::Play);
                }
            }
            Mode::Play => {
                if self.sounding.is_some_and(|i| self.at as f32 >= self.notes[i].stop) {
                    self.sounding = None;
                    heard[0] = Some(Heard::Up);
                }
                // on the last step it would have no time to come up
                if self.next < self.len && self.at as f32 >= self.notes[self.next].start && ((self.at + step) as f32) < self.end {
                    self.sounding = Some(self.next);
                    heard[1] = Some(Heard::Down(self.notes[self.next].key));
                    self.next += 1;
                }
                self.at += step;
                if self.at as f32 >= self.end {
                    if self.sounding.is_some() { heard[1] = Some(Heard::Up) }
                    self.start();
                }
            }
        }
        heard
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type R = Recorder<8>;
    const STEP: f64 = 1e-3;
    /// (step, what is heard) for this many steps.
    fn run(r: &mut R, n: usize) -> Vec<(usize, Heard)> {
        (0..n).flat_map(|i| r.next(STEP).into_iter().flatten().map(move |h| (i, h))).collect()
    }

    #[test]
    fn plays_back_what_was_played_from_the_first_note_on() {
        let mut r = R::default();
        r.set(Mode::Record);
        assert!(run(&mut r, 50).is_empty() && r.at() == 0.0, "it waits for the first note");
        r.down(60);
        run(&mut r, 100);
        r.up();
        run(&mut r, 100);
        r.down(64);
        run(&mut r, 50);
        // legato: the first comes up as the second goes down
        r.down(67);
        run(&mut r, 50);
        r.set(Mode::Play);
        assert!((r.end() - 0.3).abs() < 1e-3, "{}", r.end());
        use Heard::*;
        let got = run(&mut r, 600);
        let keys: Vec<Heard> = got.iter().map(|g| g.1).collect();
        assert_eq!(keys, [Down(60), Up, Down(64), Up, Down(67), Up, Down(60), Up, Down(64), Up, Down(67), Up]);
        for ((at, _), want) in got.iter().zip([0, 100, 200, 250, 250, 299, 300, 400, 500, 550, 550, 599]) {
            assert!((*at as i32 - want).abs() <= 2, "{at} for {want} in {got:?}");
        }
    }

    #[test]
    fn a_faster_clock_plays_it_faster_and_a_full_one_drops_the_rest() {
        let mut r = R::default();
        r.set(Mode::Record);
        for k in 0..12 {
            r.down(50 + k);
            run(&mut r, 10);
        }
        assert_eq!(r.notes().len(), 8);
        r.set(Mode::Play);
        let starts = (0..121).filter(|_| r.next(2.0 * STEP).iter().flatten().any(|h| matches!(h, Heard::Down(_)))).count();
        assert!((16..=17).contains(&starts), "twice round: {starts}");
    }

    #[test]
    fn a_recording_that_runs_out_of_time_starts_to_play() {
        let mut r = R::default();
        r.set(Mode::Record);
        r.down(40);
        run(&mut r, 1001);
        assert_eq!((r.mode(), r.end(), r.notes()[0].stop), (Mode::Play, 1.0, 1.0));
        r.set(Mode::Record);
        assert!(r.notes().is_empty(), "record empties it");
        r.set(Mode::Play);
        assert!(run(&mut r, 100).is_empty() && r.end() == 1.0, "nothing was recorded");
    }

    #[test]
    fn a_rewind_leaves_a_recording_alone_and_a_load_ends_it() {
        let mut r = R::default();
        r.set(Mode::Record);
        r.down(60);
        run(&mut r, 100);
        r.rewind();
        r.down(62);
        run(&mut r, 100);
        assert!((r.notes()[1].start - 0.1).abs() < 1e-3 && r.at() > 0.19);
        r.load([Held { key: 70, start: 0.0, stop: 0.1 }].into_iter(), 0.5);
        r.down(64);
        r.set(Mode::Play);
        assert_eq!((r.notes().len(), r.end()), (1, 0.5));
    }

    #[test]
    fn every_key_that_goes_down_comes_up() {
        for start in [0.0, 0.0970, 0.0985, 0.0995, 0.1] {
            let mut r = R::default();
            r.load([Held { key: 60, start, stop: 0.1 }].into_iter(), 0.1);
            r.set(Mode::Play);
            let got = run(&mut r, 1000);
            assert!(got.chunks(2).all(|c| c.len() < 2 || (c[0].1, c[1].1) == (Heard::Down(60), Heard::Up)), "{start}: {got:?}");
        }
    }

    #[test]
    fn loads_and_starts_again() {
        let mut r = R::default();
        r.load([Held { key: 60, start: 0.0, stop: 0.01 }].into_iter(), 0.02);
        assert!(run(&mut r, 100).is_empty(), "still until it is asked to play");
        r.set(Mode::Play);
        assert_eq!(run(&mut r, 5).len(), 1);
        r.rewind();
        assert_eq!(run(&mut r, 1), [(0, Heard::Down(60))]);
    }
}
