//! Which notes sound. `NoteStack` for a mono synth: the newest key still down, the lowest or the highest. `Allocator` for a poly synth: which
//! voice takes a note. `Assigner`: four ways to share a few voices, unison among them. `TwoNotes`: the lowest and the highest
//! key. All let the sustain pedal hold released keys.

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
    first: First,
}

/// Which key goes first.
#[derive(Clone, Copy, PartialEq)]
enum First {
    Newest,
    Lowest,
    Highest,
}

impl Default for NoteStack {
    fn default() -> Self {
        Self { held: [Held { note: 0, velocity: 0.0, down: false }; 128], n: 0, pedal: false, first: First::Newest }
    }
}

impl NoteStack {
    /// The lowest key wins, as in keyboards that read the first closed contact along a resistor chain.
    pub fn lowest_first() -> Self {
        Self { first: First::Lowest, ..Self::default() }
    }
    pub fn highest_first() -> Self {
        Self { first: First::Highest, ..Self::default() }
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
        match self.first {
            First::Newest => self.n.checked_sub(1),
            First::Lowest => (0..self.n).min_by_key(|&i| self.held[i].note),
            First::Highest => (0..self.n).max_by_key(|&i| self.held[i].note),
        }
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

/// How an `Assigner` shares its voices.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Assign {
    /// All on the lowest key.
    Lowest,
    /// Evenly over the keys, so one key gets them all and as many keys as voices get one each.
    Spread,
    /// The next voice in turn, even for a key that is repeated.
    Rotate,
    /// The first that is not held.
    First,
}

/// What a key or the pedal did to an `Assigner`'s voices, as bits.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Changes {
    /// These begin a note.
    pub start: u32,
    /// These go on to another note without a new attack.
    pub moved: u32,
    /// These let go.
    pub stop: u32,
}

/// Shares `n` voices out among the keys, in a way that can be switched. A voice that only the pedal holds counts as free. When
/// more keys are down than there are voices, a new one takes the voice held longest.
#[derive(Clone)]
pub struct Assigner {
    how: Assign,
    /// Use, note, and when that use began.
    slot: [(Use, u8, u32); Self::MAX],
    n: usize,
    clock: u32,
    turn: usize,
    pedal: bool,
    /// Keys down, and those the pedal keeps besides: for `Lowest`.
    down: u128,
    held: u128,
}

impl Assigner {
    pub const MAX: usize = 16;

    pub fn new(n: usize, how: Assign) -> Self {
        Self { how, slot: [(Use::Free, 0xff, 0); Self::MAX], n: n.clamp(1, Self::MAX), clock: 0, turn: 0, pedal: false, down: 0, held: 0 }
    }
    pub fn how(&self) -> Assign {
        self.how
    }
    pub fn pedal_down(&self) -> bool {
        self.pedal
    }
    /// The note this voice was last given.
    pub fn note(&self, voice: usize) -> u8 {
        self.slot[voice].1
    }
    /// All voices let go, and the notes are shared out this way from now on.
    pub fn switch(&mut self, how: Assign) -> Changes {
        let stop = self.busy();
        *self = Self { pedal: self.pedal, turn: self.turn, ..Self::new(self.n, how) };
        Changes { stop, ..Changes::default() }
    }
    /// All voices are free; the pedal stays as it is.
    pub fn clear(&mut self) {
        self.switch(self.how);
    }

    pub fn on(&mut self, note: u8) -> Changes {
        let note = note & 127;
        self.clock += 1;
        self.down |= 1 << note;
        self.held = self.down;
        let down = |s: &(Use, u8, u32)| s.0 == Use::Down;
        let voice = match self.how {
            Assign::Lowest => {
                let low = self.held.trailing_zeros() as u8;
                let was = self.slot[0];
                // a key above the lowest changes nothing, unless it is what the pedal held below that gave way
                return if low == note || was.1 != low { self.all(low, true) } else { Changes::default() };
            }
            Assign::Spread => return self.spread(note),
            Assign::Rotate => (0..self.n).map(|i| (self.turn + i) % self.n).find(|i| !down(&self.slot[*i])),
            Assign::First => (0..self.n).find(|i| !down(&self.slot[*i])),
        };
        let voice = voice.unwrap_or_else(|| self.oldest());
        self.turn = (voice + 1) % self.n;
        self.slot[voice] = (Use::Down, note, self.clock);
        Changes { start: 1 << voice, ..Changes::default() }
    }
    pub fn off(&mut self, note: u8) -> Changes {
        self.down &= !(1 << (note & 127));
        if !self.pedal { self.held = self.down }
        if self.how == Assign::Lowest { return self.lower() }
        let to = if self.pedal { Use::Held } else { Use::Free };
        self.let_go(to, |s| s.0 == Use::Down && s.1 == note)
    }
    /// The key goes to another keyboard half: its voices let go even if the pedal is down.
    pub fn cut(&mut self, note: u8) -> Changes {
        self.down &= !(1 << (note & 127));
        self.held &= !(1 << (note & 127));
        if self.how == Assign::Lowest { return self.lower() }
        self.let_go(Use::Free, |s| s.0 != Use::Free && s.1 == note)
    }
    /// A key that already sounds comes from another half, `down` or only held by the pedal. Unlike a new key it takes nothing from
    /// what the pedal holds here.
    pub fn take(&mut self, note: u8, down: bool) -> Changes {
        let bit = 1 << (note & 127);
        if self.how == Assign::Lowest {
            self.held |= bit;
            if down { self.down |= bit }
            let low = self.held.trailing_zeros() as u8;
            return if self.slot[0].0 == Use::Free || self.slot[0].1 != low { self.all(low, true) } else { Changes::default() };
        }
        // `on` takes the voices in turn, also one that the pedal holds
        let next = |s: &Self, used| (0..s.n).map(|i| (s.turn + i) % s.n).find(|i| s.slot[*i].0 == used);
        if let Some(voice) = next(self, Use::Free).or_else(|| next(self, Use::Held)) { self.turn = voice }
        let c = self.on(note);
        if !down { self.off(note); }
        c
    }
    /// The keys that count for `Assign::Lowest`: those that are down, and what the pedal holds besides.
    pub fn held(&self) -> u128 {
        self.held
    }
    pub fn pedal(&mut self, on: bool) -> Changes {
        self.pedal = on;
        if on { return Changes::default() }
        self.held = self.down;
        if self.how == Assign::Lowest { return self.lower() }
        self.let_go(Use::Free, |s| s.0 == Use::Held)
    }

    fn busy(&self) -> u32 {
        (0..self.n).filter(|i| self.slot[*i].0 != Use::Free).fold(0, |b, i| b | 1 << i)
    }
    fn oldest(&self) -> usize {
        (0..self.n).min_by_key(|i| self.slot[*i].2).unwrap_or(0)
    }
    fn let_go(&mut self, to: Use, which: impl Fn(&(Use, u8, u32)) -> bool) -> Changes {
        let mut stop = 0;
        for (i, s) in self.slot[..self.n].iter_mut().enumerate().filter(|(_, s)| which(s)) {
            s.0 = to;
            stop |= ((to == Use::Free) as u32) << i;
        }
        Changes { stop, ..Changes::default() }
    }
    fn all(&mut self, note: u8, start: bool) -> Changes {
        self.slot[..self.n].fill((Use::Down, note, self.clock));
        let bits = (1 << self.n) - 1;
        if start { Changes { start: bits, ..Changes::default() } } else { Changes { moved: bits, ..Changes::default() } }
    }
    /// For `Lowest`, after a key came up.
    fn lower(&mut self) -> Changes {
        match self.held {
            0 => self.let_go(Use::Free, |s| s.0 != Use::Free),
            held if held.trailing_zeros() as u8 != self.slot[0].1 => self.all(held.trailing_zeros() as u8, false),
            _ => Changes::default(),
        }
    }
    fn spread(&mut self, note: u8) -> Changes {
        let was = self.busy();
        for s in &mut self.slot[..self.n] {
            if s.0 == Use::Held || s.1 == note { s.0 = Use::Free }
        }
        let first = |s: &Self, i: usize| s.slot[i].0 == Use::Down && !s.slot[..i].iter().any(|o| o.0 == Use::Down && o.1 == s.slot[i].1);
        let keys = |s: &Self| (0..s.n).filter(|i| first(s, *i)).count();
        if keys(self) == self.n {
            let i = (0..self.n).min_by_key(|i| self.slot[*i].2).unwrap_or(0);
            self.slot[i].0 = Use::Free;
        }
        let each = self.n / (keys(self) + 1);
        // the others give up what is more than their share
        for i in 0..self.n {
            let (used, k, _) = self.slot[i];
            if used == Use::Down && self.slot[..i].iter().filter(|s| s.0 == Use::Down && s.1 == k).count() >= each { self.slot[i].0 = Use::Free }
        }
        let mut start = 0;
        for i in (0..self.n).filter(|i| self.slot[*i].0 == Use::Free).take(each) { start |= 1 << i }
        for i in 0..self.n {
            if start >> i & 1 == 1 { self.slot[i] = (Use::Down, note, self.clock) }
        }
        Changes { start, moved: 0, stop: was & !self.busy() }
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

    fn bits(c: Changes) -> [u32; 3] {
        [c.start, c.moved, c.stop]
    }

    #[test]
    fn lowest_puts_every_voice_on_the_lowest_key() {
        let mut a = Assigner::new(4, Assign::Lowest);
        assert_eq!(bits(a.on(60)), [15, 0, 0]);
        assert_eq!(bits(a.on(64)), [0, 0, 0]);
        assert_eq!((bits(a.on(55)), a.note(3)), ([15, 0, 0], 55));
        assert_eq!((bits(a.off(55)), a.note(0)), ([0, 15, 0], 60), "back to the next, without a new attack");
        a.pedal(true);
        a.off(60);
        assert_eq!((bits(a.off(64)), a.note(0)), ([0, 0, 0], 60));
        assert_eq!((bits(a.on(72)), a.note(0)), ([15, 0, 0], 72), "a new key takes over from what the pedal held");
        a.off(72);
        assert_eq!(bits(a.pedal(false)), [0, 0, 15]);
    }

    #[test]
    fn spread_shares_the_voices_evenly() {
        let mut a = Assigner::new(4, Assign::Spread);
        let notes = |a: &Assigner| [0, 1, 2, 3].map(|i| a.note(i));
        assert_eq!(bits(a.on(60)), [15, 0, 0]);
        assert_eq!((bits(a.on(64)), notes(&a)), ([12, 0, 0], [60, 60, 64, 64]));
        assert_eq!((bits(a.on(67)), a.note(1), a.note(0), a.note(2)), ([2, 0, 8], 67, 60, 64), "three keys leave one out");
        assert_eq!((bits(a.on(70)), notes(&a)), ([8, 0, 0], [60, 67, 64, 70]));
        assert_eq!((bits(a.on(72)), notes(&a)), ([1, 0, 0], [72, 67, 64, 70]), "a fifth takes the oldest");
        assert_eq!(bits(a.off(67)), [0, 0, 2]);
        for n in [64, 70] { a.off(n); }
        assert_eq!(bits(a.off(72)), [0, 0, 1]);
        a.pedal(true);
        a.on(50);
        a.off(50);
        assert_eq!((bits(a.on(52)), notes(&a)), ([15, 0, 0], [52; 4]), "what the pedal holds gives way");
        assert_eq!(bits(a.on(52)), [15, 0, 0], "the same key again");
    }

    #[test]
    fn rotate_goes_round_and_first_stays_at_the_first() {
        let mut a = Assigner::new(4, Assign::Rotate);
        let mut b = Assigner::new(4, Assign::First);
        for want in [1, 2, 4, 8, 1] {
            assert_eq!((a.on(60).start, a.off(60).stop), (want, want));
            assert_eq!((b.on(60).start, b.off(60).stop), (1, 1));
        }
        a.on(48); // the second voice, which keeps it
        assert_eq!([50, 50, 50, 50].map(|n| { let v = a.on(n).start; a.off(n); v }), [4, 8, 1, 4]);
        for a in [&mut a, &mut b] {
            a.clear();
            for n in 60..64 { a.on(n); }
            let oldest = (0..4).find(|i| a.note(*i) == 60).unwrap();
            assert_eq!(a.on(70).start, 1 << oldest);
        }
    }

    #[test]
    fn with_the_pedal_a_line_replaces_a_chord_one_voice_at_a_time_or_only_one_of_it() {
        for (how, want) in [(Assign::Rotate, [1, 2, 4, 8]), (Assign::First, [1; 4])] {
            let mut a = Assigner::new(4, how);
            for n in 60..64 { a.on(n); }
            a.pedal(true);
            for n in 60..64 { assert_eq!(a.off(n), Changes::default()); }
            assert_eq!([72, 74, 76, 77].map(|n| { let v = a.on(n).start; a.off(n); v }), want);
            assert_eq!(bits(a.pedal(false)), [0, 0, 15]);
        }
        let mut a = Assigner::new(4, Assign::First);
        a.on(60);
        assert_eq!(bits(a.switch(Assign::Lowest)), [0, 0, 1]);
        for (how, all) in [(Assign::Rotate, 1), (Assign::Lowest, 15)] {
            let mut a = Assigner::new(4, how);
            a.on(60);
            a.pedal(true);
            a.off(60);
            assert_eq!((bits(a.cut(60)), bits(a.pedal(false))), ([0, 0, all], [0; 3]), "what the pedal holds can be taken away");
        }
        let mut a = Assigner::new(4, Assign::Lowest);
        a.on(60);
        a.pedal(true);
        a.off(60);
        assert_eq!((bits(a.take(64, true)), bits(a.take(55, false))), ([0; 3], [15, 0, 0]), "and a key that joins them takes nothing away");
        a.off(64);
        assert_eq!(bits(a.pedal(false)), [0, 0, 15]);
        // in turn it would be the first voice's again
        let mut a = Assigner::new(4, Assign::Rotate);
        for n in [62, 70, 71, 72] { a.on(n); }
        [70, 71, 72].map(|n| a.off(n));
        a.pedal(true);
        a.off(62);
        assert_eq!(bits(a.take(55, true)), [2, 0, 0], "a free voice goes before one that the pedal holds");
    }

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
    fn the_highest_key_wins_if_asked() {
        let mut s = NoteStack::highest_first();
        let now = |s: &NoteStack| s.current().map(|h| h.note);
        for (n, want) in [(60, 60), (67, 67), (64, 67)] {
            s.on(n, 1.0);
            assert_eq!(now(&s), Some(want));
        }
        s.off(67);
        assert_eq!(now(&s), Some(64));
        s.off(64);
        s.off(60);
        assert_eq!(now(&s), None);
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
