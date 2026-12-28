//! Which notes sound. `NoteStack` for a mono synth: the newest key still down, or the lowest. `Allocator` for a poly synth: which
//! voice takes a note. `TwoNotes`: the lowest and the highest key. All let the sustain pedal hold released keys.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Held {
    pub note: u8,
    pub velocity: f32,
    down: bool,
}

#[derive(Clone)]
pub struct NoteStack {
    held: [Held; 128],
    n: usize,
    pedal: bool,
    lowest: bool,
}

impl Default for NoteStack {
    fn default() -> Self {
        Self { held: [Held { note: 0, velocity: 0.0, down: false }; 128], n: 0, pedal: false, lowest: false }
    }
}

impl NoteStack {
    /// The lowest key wins, as in keyboards that read the first closed contact along a resistor chain.
    pub fn lowest_first() -> Self {
        Self { lowest: true, ..Self::default() }
    }
    pub fn on(&mut self, note: u8, velocity: f32) {
        self.remove(|h| h.note == note);
        // a new key takes over from notes only the pedal is holding
        self.remove(|h| !h.down);
        if self.n < self.held.len() {
            self.held[self.n] = Held { note, velocity, down: true };
            self.n += 1;
        }
    }
    pub fn off(&mut self, note: u8) {
        if self.pedal {
            // the pedal holds the sounding note; keys underneath it are let go
            if let Some(top) = self.top().filter(|&i| self.held[i].note == note) {
                self.held[top].down = false;
                return;
            }
        }
        self.remove(|h| h.note == note);
    }
    pub fn pedal(&mut self, on: bool) {
        self.pedal = on;
        if !on {
            self.remove(|h| !h.down);
        }
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn current(&self) -> Option<Held> {
        self.top().map(|i| self.held[i])
    }
    /// A key is down; notes that only the pedal holds don't count.
    pub fn key_down(&self) -> bool {
        self.held[..self.n].iter().any(|h| h.down)
    }
    fn top(&self) -> Option<usize> {
        if self.lowest { (0..self.n).min_by_key(|&i| self.held[i].note) } else { self.n.checked_sub(1) }
    }
    fn remove(&mut self, gone: impl Fn(&Held) -> bool) {
        let mut w = 0;
        for r in 0..self.n {
            if !gone(&self.held[r]) {
                self.held[w] = self.held[r];
                w += 1;
            }
        }
        self.n = w;
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Use {
    Free,
    Down,
    /// Key up, held by the pedal.
    Held,
}

/// Hands notes to `n` voices in turn, as the early poly synths did. A repeated note goes back to its own voice; when
/// all are busy, a voice that is only ringing out is taken before one still held, the oldest first.
#[derive(Clone)]
pub struct Allocator {
    /// Use, note, and when that use began.
    slot: [(Use, u8, u32); Self::MAX],
    n: usize,
    clock: u32,
    pedal: bool,
}

impl Allocator {
    pub const MAX: usize = 16;

    pub fn new(n: usize) -> Self {
        Self { slot: [(Use::Free, 0xff, 0); Self::MAX], n: n.min(Self::MAX), clock: 0, pedal: false }
    }
    pub fn pedal_down(&self) -> bool {
        self.pedal
    }
    /// The voice for this note.
    pub fn on(&mut self, note: u8) -> usize {
        self.clock += 1;
        let v = (0..self.n)
            .min_by_key(|&i| {
                let (u, was, t) = self.slot[i];
                (was != note, u != Use::Free, u == Use::Down, t)
            })
            .unwrap_or(0);
        self.slot[v] = (Use::Down, note, self.clock);
        v
    }
    /// Voices to release, as bits.
    pub fn off(&mut self, note: u8) -> u32 {
        let to = if self.pedal { Use::Held } else { Use::Free };
        self.clock += 1;
        let mut gone = 0;
        for i in 0..self.n {
            if self.slot[i].0 == Use::Down && self.slot[i].1 == note {
                self.slot[i] = (to, note, self.clock);
                gone |= ((to == Use::Free) as u32) << i;
            }
        }
        gone
    }
    pub fn pedal(&mut self, on: bool) -> u32 {
        self.pedal = on;
        self.clock += 1;
        let mut gone = 0;
        for i in 0..self.n {
            if !on && self.slot[i].0 == Use::Held {
                (self.slot[i].0, self.slot[i].2) = (Use::Free, self.clock);
                gone |= 1 << i;
            }
        }
        gone
    }
    pub fn clear(&mut self) {
        let pedal = self.pedal;
        *self = Self { pedal, ..Self::new(self.n) };
    }
}

/// The two-note keyboard: hears the lowest and the highest key held. With all keys up it stays at the lowest one it last
/// heard, and the upper note falls back to it.
#[derive(Clone, Default)]
pub struct TwoNotes {
    down: u128,
    /// Keys down, or held by the pedal.
    held: u128,
    pedal: bool,
    low: u8,
}

impl TwoNotes {
    pub fn on(&mut self, note: u8) {
        // a new key takes over from notes only the pedal is holding
        self.down |= 1 << note;
        self.held = self.down;
        self.settle();
    }
    pub fn off(&mut self, note: u8) {
        self.down &= !(1 << note);
        if !self.pedal { self.held = self.down }
        self.settle();
    }
    pub fn pedal(&mut self, on: bool) {
        self.pedal = on;
        if !on { self.held = self.down }
        self.settle();
    }
    pub fn clear(&mut self) {
        *self = Self { low: self.low, pedal: self.pedal, ..Self::default() };
    }
    pub fn gate(&self) -> bool {
        self.held != 0
    }
    pub fn low(&self) -> u8 {
        self.low
    }
    /// Semitones from the lowest note to the highest; 0 with one key or none.
    pub fn interval(&self) -> u8 {
        if self.held == 0 { 0 } else { self.held.ilog2() as u8 - self.low }
    }
    fn settle(&mut self) {
        if self.held != 0 { self.low = self.held.trailing_zeros() as u8 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_notes_keep_the_pedal_through_a_clear() {
        let mut k = TwoNotes::default();
        k.pedal(true);
        k.clear();
        k.on(60);
        k.off(60);
        assert!(k.gate());
    }

    #[test]
    fn two_notes_are_the_outer_keys() {
        let mut k = TwoNotes::default();
        let now = |k: &TwoNotes| (k.low(), k.interval(), k.gate());
        for (n, want) in [(60, (60, 0, true)), (67, (60, 7, true)), (64, (60, 7, true)), (55, (55, 12, true))] {
            k.on(n);
            assert_eq!(now(&k), want);
        }
        for (n, want) in [(67, (55, 9, true)), (55, (60, 4, true)), (60, (64, 0, true)), (64, (64, 0, false))] {
            k.off(n);
            assert_eq!(now(&k), want);
        }
        k.on(48);
        k.on(127);
        k.pedal(true);
        k.off(48);
        k.off(127);
        assert_eq!(now(&k), (48, 79, true), "the pedal holds both");
        k.on(50);
        assert_eq!(now(&k), (50, 0, true));
        k.off(50);
        k.pedal(false);
        assert_eq!(now(&k), (50, 0, false));
    }

    #[test]
    fn voices_go_round_and_the_oldest_released_is_taken_first() {
        let mut a = Allocator::new(3);
        assert_eq!([60, 62, 64].map(|n| a.on(n)), [0, 1, 2]);
        assert_eq!(a.off(62), 0b010);
        assert_eq!(a.on(62), 1, "a repeated note keeps its voice");
        a.off(64);
        assert_eq!(a.on(70), 2, "the released voice, though it is not the oldest");
        assert_eq!(a.on(71), 0, "all held: the oldest");
        assert_eq!(a.off(60), 0, "a stolen note has nothing to release");
    }

    #[test]
    fn a_tail_that_just_started_is_not_cut_while_others_are_long_gone() {
        let mut a = Allocator::new(3);
        for n in [36, 60, 64] { a.on(n); }
        a.off(60);
        a.off(64);
        a.off(36); // held longest, so its tail is the newest
        assert_eq!(a.on(70), 1);
    }

    #[test]
    fn the_pedal_holds_until_it_comes_up() {
        let mut a = Allocator::new(3);
        a.on(60);
        a.on(64);
        a.pedal(true);
        assert_eq!(a.off(60), 0);
        assert_eq!(a.pedal(false), 0b01, "64 is still down");
    }

    #[test]
    fn the_lowest_key_wins_if_asked() {
        let mut s = NoteStack::lowest_first();
        let now = |s: &NoteStack| s.current().map(|h| h.note);
        for (n, want) in [(60, 60), (64, 60), (55, 55), (57, 55)] {
            s.on(n, 1.0);
            assert_eq!(now(&s), Some(want));
        }
        s.off(55);
        assert_eq!(now(&s), Some(57));
        s.pedal(true);
        s.off(57);
        assert_eq!(now(&s), Some(57), "the pedal holds what sounds");
        s.on(70, 1.0);
        assert_eq!(now(&s), Some(60), "a new key lets go of what only the pedal held");
        for n in [60, 64, 70] { s.off(n) }
        s.pedal(false);
        assert_eq!(now(&s), None);
    }
}
