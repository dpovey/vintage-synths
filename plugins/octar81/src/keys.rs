//! Who plays which key: whole, split or dual, four ways to share the voices of a half, HOLD, and the arpeggio.

use synth_dsp::{
    arp::{Climb, Clock, OctaveArp, Transport},
    notes::{Assign, Assigner, Changes, NoteStack},
};

pub const VOICES: usize = 8;
pub const LOWER: usize = 0;
pub const UPPER: usize = 1;
/// The arpeggio climbs no further.
const HIGHEST: u8 = 120;

/// How the keyboard is shared.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Play {
    /// All voices play this half's patch, on every key.
    Whole(usize),
    /// The upper half begins at this key.
    Split(u8),
    Dual,
}
impl Play {
    /// The keys that play a half, as bits.
    fn keys(self, half: usize) -> u128 {
        match self {
            Play::Whole(h) => if h == half { u128::MAX } else { 0 },
            Play::Split(at) => {
                let below = (1 << (at & 127)) - 1;
                if half == LOWER { below } else { !below }
            }
            Play::Dual => u128::MAX,
        }
    }
    /// The voices of a half: the first, and how many.
    fn voices(self, half: usize) -> (usize, usize) {
        match self {
            Play::Whole(h) => (0, if h == half { VOICES } else { 0 }),
            _ => (half * VOICES / 2, VOICES / 2),
        }
    }
    /// In a split the arpeggio is the lower half's.
    fn arpeggiates(self, half: usize) -> bool {
        self.keys(half) != 0 && !(matches!(self, Play::Split(_)) && half == UPPER)
    }
}

/// ASSIGN MODE.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// One voice, on the newest key.
    Solo,
    /// All voices, shared out evenly among the keys.
    Unison,
    /// The voices in turn.
    Poly1,
    /// The first voice that is free.
    Poly2,
}

/// What the buttons say.
#[derive(Clone, Copy, Debug)]
pub struct Buttons {
    pub play: Play,
    pub how: [How; 2],
    pub hold: [bool; 2],
    pub arp: Option<Climb>,
    pub octaves: usize,
    /// The arpeggio follows the song.
    pub ext: bool,
    /// Beats between the song's ticks.
    pub ext_step: f64,
}

/// What one voice is told.
#[derive(Clone, Copy)]
pub struct Slot {
    pub key: u8,
    pub velocity: f32,
    pub gate: bool,
    /// Its envelopes start: cleared by whoever starts them.
    pub struck: bool,
    /// Whose patch it plays, until it is given another note.
    pub half: usize,
    /// It began as one patch on all voices, so nothing that is for two reaches it.
    pub alone: bool,
}

/// The voices of a half.
struct Crew {
    how: How,
    assign: Assigner,
    solo: NoteStack,
}
impl Crew {
    fn new(how: How, voices: usize) -> Self {
        let share = match how {
            How::Unison => Assign::Spread,
            How::Poly2 => Assign::First,
            How::Poly1 | How::Solo => Assign::Rotate,
        };
        Self { how, assign: Assigner::new(voices, share), solo: NoteStack::default() }
    }
    fn note(&self, voice: usize) -> u8 {
        if self.how == How::Solo { self.solo.current().map_or(60, |h| h.note) } else { self.assign.note(voice) }
    }
    fn on(&mut self, note: u8) -> Changes {
        if self.how != How::Solo { return self.assign.on(note) }
        self.solo.on(note, 1.0);
        Changes { start: 1, ..Changes::default() }
    }
    /// The one voice goes back to an older key without a new start.
    fn alone(&mut self, change: impl FnOnce(&mut NoteStack)) -> Changes {
        let was = self.solo.current().map(|h| h.note);
        change(&mut self.solo);
        match (was, self.solo.current().map(|h| h.note)) {
            (Some(_), None) => Changes { stop: 1, ..Changes::default() },
            (was, now) if was != now => Changes { moved: 1, ..Changes::default() },
            _ => Changes::default(),
        }
    }
    fn off(&mut self, note: u8) -> Changes {
        if self.how == How::Solo { self.alone(|s| s.off(note)) } else { self.assign.off(note) }
    }
    fn pedal(&mut self, on: bool) -> Changes {
        if self.how == How::Solo { self.alone(|s| s.pedal(on)) } else { self.assign.pedal(on) }
    }
}

pub struct Keys {
    pub slots: [Slot; VOICES],
    /// A half's first key went down since this was last cleared: its LFO's delay begins.
    pub phrase: [bool; 2],
    now: Buttons,
    crews: [Crew; 2],
    down: u128,
    /// Those of a half that are down, and the ones that HOLD or the pedal keeps.
    held: [u128; 2],
    /// By the pedal or the button.
    holding: [bool; 2],
    pedal: bool,
    /// How hard each key was last played, and the last one.
    touch: [f32; 128],
    /// When each key last went down, as a count of keys.
    when: [u32; 128],
    presses: u32,
    velocity: f32,
    arp: OctaveArp,
    /// The arpeggio's note.
    step: Option<u8>,
    trigger: f32,
    clock: Clock,
    /// The keys the arpeggio has struck since the panel last asked.
    pub fresh: u128,
}

fn notes(set: u128) -> impl Iterator<Item = u8> {
    (0..128).filter(move |n| set >> n & 1 == 1)
}
fn bit(note: u8) -> u128 {
    1 << (note & 127)
}

impl Keys {
    pub fn new() -> Self {
        let now = Buttons { play: Play::Whole(LOWER), how: [How::Poly1; 2], hold: [false; 2], arp: None, octaves: 1, ext: false, ext_step: 0.25 };
        Self {
            slots: [Slot { key: 60, velocity: 1.0, gate: false, struck: false, half: LOWER, alone: true }; VOICES],
            phrase: [true; 2],
            now,
            crews: [0, 1].map(|h| Crew::new(How::Poly1, now.play.voices(h).1)),
            down: 0,
            held: [0; 2],
            holding: [false; 2],
            pedal: false,
            touch: [1.0; 128],
            when: [0; 128],
            presses: 0,
            velocity: 1.0,
            arp: OctaveArp::new(1, HIGHEST, 0x3c6e_f372),
            step: None,
            trigger: 0.0,
            clock: Clock::default(),
            fresh: 0,
        }
    }
    pub fn sounding(&self) -> u128 {
        self.slots.iter().filter(|v| v.gate).fold(0, |k, v| k | bit(v.key))
    }
    /// These keys, first pressed first.
    fn in_order(&self, set: u128) -> impl Iterator<Item = u8> + use<> {
        let (mut all, mut n) = ([0; 128], 0);
        for key in notes(set) { (all[n], n) = (key, n + 1) }
        all[..n].sort_unstable_by_key(|k| self.when[*k as usize]);
        all.into_iter().take(n)
    }
    /// Whether any key can play this half.
    pub fn plays(&self, half: usize) -> bool {
        self.now.play.keys(half) != 0
    }
    pub fn follow(&mut self, t: &Transport) {
        self.clock.follow(t);
    }

    /// Whether the arpeggio plays this half.
    fn driven(&self, h: usize) -> bool {
        self.now.arp.is_some() && self.now.play.arpeggiates(h)
    }
    /// Whether the arpeggio keeps the keys that are let go.
    fn keeps(&self) -> bool {
        (0..2).any(|h| self.driven(h) && self.holding[h])
    }
    fn apply(&mut self, h: usize, c: Changes) {
        let (first, voices) = self.now.play.voices(h);
        let mine = first..first + voices;
        if c.start != 0 && !self.driven(h) && !self.slots.iter().any(|v| v.gate && v.half == h) { self.phrase[h] = true }
        for (i, v) in self.slots[mine].iter_mut().enumerate() {
            let is = |bits: u32| bits >> i & 1 == 1;
            if is(c.stop) { v.gate = false }
            if is(c.start | c.moved) {
                (v.key, v.gate) = (self.crews[h].note(i), true);
                (v.half, v.alone) = (h, matches!(self.now.play, Play::Whole(_)));
            }
            if is(c.start) { (v.struck, v.velocity) = (true, self.velocity) }
        }
    }
    fn start(&mut self, h: usize, note: u8) {
        let c = self.crews[h].on(note);
        self.apply(h, c);
    }
    fn stop(&mut self, h: usize, note: u8) {
        let c = self.crews[h].off(note);
        self.apply(h, c);
    }

    pub fn on(&mut self, note: u8, velocity: f32, b: &Buttons) {
        self.settle(b);
        let note = note & 127;
        (self.touch[note as usize], self.velocity) = (velocity, velocity);
        self.presses = self.presses.wrapping_add(1);
        self.when[note as usize] = self.presses;
        self.down |= bit(note);
        let mut first = false;
        for h in 0..2 {
            if self.now.play.keys(h) & bit(note) == 0 { continue }
            self.held[h] = if self.holding[h] { self.held[h] } else { self.down & self.now.play.keys(h) } | bit(note);
            if self.driven(h) { first = true } else { self.start(h, note) }
        }
        if first && self.arp.on(note) { self.begin() }
    }
    pub fn off(&mut self, note: u8, b: &Buttons) {
        self.settle(b);
        let note = note & 127;
        self.down &= !bit(note);
        let mut arp = false;
        for h in 0..2 {
            if self.now.play.keys(h) & bit(note) == 0 { continue }
            if !self.holding[h] { self.held[h] &= !bit(note) }
            if self.driven(h) { arp = true } else { self.stop(h, note) }
        }
        if arp {
            self.arp.off(note);
            if self.arp.is_empty() { self.end() }
        }
    }
    pub fn pedal(&mut self, on: bool, b: &Buttons) {
        self.pedal = on;
        self.settle(b);
    }
    pub fn all_off(&mut self) {
        for h in 0..2 { self.dismiss(h) }
        (self.down, self.held, self.step) = (0, [0; 2], None);
        self.arp.clear();
        self.slots.iter_mut().for_each(|v| (v.gate, v.struck) = (false, false));
    }

    /// As a new one, but the pedal stays as it is: `settle` finds it.
    pub fn renew(&mut self) {
        *self = Self { pedal: self.pedal, ..Self::new() };
    }

    /// Lets a half's voices go and forgets its keys.
    fn dismiss(&mut self, h: usize) {
        let (first, voices) = self.now.play.voices(h);
        self.slots[first..first + voices].iter_mut().filter(|v| v.half == h).for_each(|v| v.gate = false);
        self.crews[h] = Crew::new(self.crews[h].how, voices);
        if !self.driven(h) { self.crews[h].pedal(self.holding[h]); }
    }
    /// The keys of a half that are down, and of those that are only held the ones that still sound.
    fn heard(&self, h: usize) -> u128 {
        let kept = if self.driven(h) {
            self.arp.keys().fold(0, |k, (n, _)| k | bit(n))
        } else {
            self.slots.iter().filter(|v| v.gate && v.half == h).fold(0, |k, v| k | bit(v.key))
        };
        (self.down | kept & self.held[h]) & self.now.play.keys(h)
    }
    /// Takes up a change of the buttons, the split point and the pedal. A half that nothing changed for plays on.
    pub fn settle(&mut self, b: &Buttons) {
        // each half has its own HOLD only in a split
        let hold = if matches!(b.play, Play::Split(_)) { b.hold } else { [b.hold[0] || b.hold[1]; 2] }.map(|h| h || self.pedal);
        for h in 0..2 {
            if hold[h] == self.holding[h] { continue }
            self.holding[h] = hold[h];
            if !hold[h] { self.held[h] = self.down & self.now.play.keys(h) }
            if self.driven(h) {
                self.arp.hold(self.keeps());
                if self.arp.is_empty() { self.end() }
            } else {
                let c = self.crews[h].pedal(hold[h]);
                self.apply(h, c);
            }
        }
        if b.octaves != self.now.octaves { self.arp.climb(b.octaves) }
        let was = self.now;
        let same = b.play == was.play && b.how == was.how && b.arp.is_some() == was.arp.is_some();
        (self.now.arp, self.now.octaves, self.now.ext, self.now.ext_step) = (if same { b.arp } else { was.arp }, b.octaves, b.ext, b.ext_step);
        if same { return }

        let before = [0, 1].map(|h| self.heard(h));
        let drove = [0, 1].map(|h| self.driven(h));
        let all = before[0] | before[1];
        let drives = [0, 1].map(|h| b.arp.is_some() && b.play.arpeggiates(h));
        let after = [0, 1].map(|h| all & b.play.keys(h) & if hold[h] { u128::MAX } else { self.down });
        // where only a few keys changed sides, the others go on
        let kept = [0, 1].map(|h| {
            let as_it_was = b.play.voices(h) == was.play.voices(h) && b.how[h] == was.how[h] && drives[h] == drove[h] && (matches!(b.play, Play::Whole(_)) == matches!(was.play, Play::Whole(_)));
            as_it_was && (before[h] == after[h] || drives[h] || b.how[h] != How::Solo)
        });
        for h in 0..2 { if !kept[h] { self.dismiss(h) } }
        self.now = *b;
        let last = self.velocity;
        for h in 0..2 {
            self.held[h] = after[h];
            if !kept[h] {
                self.crews[h] = Crew::new(b.how[h], b.play.voices(h).1);
                if !drives[h] { self.crews[h].pedal(hold[h]); }
            }
        }
        // first all that end, as a voice may go from one half to the other
        for h in (0..2).filter(|h| kept[*h] && !drives[*h]) {
            for n in notes(before[h] & !after[h]) {
                let c = self.crews[h].assign.cut(n);
                self.apply(h, c);
            }
        }
        for h in (0..2).filter(|h| !drives[*h]) {
            let mut new = if kept[h] { after[h] & !before[h] } else { after[h] };
            if kept[h] && before[h] != after[h] {
                // keys that had lost their voice get the ones that are free now, the newest first
                let (_, voices) = b.play.voices(h);
                let (mut busy, mut sounding) = (new.count_ones() as usize, 0);
                for v in self.slots.iter().filter(|v| v.gate && v.half == h) { (busy, sounding) = (busy + 1, sounding | bit(v.key)) }
                let mut lost = after[h] & before[h] & self.down & !sounding;
                for _ in busy..voices {
                    let Some(n) = notes(lost).max_by_key(|n| self.when[*n as usize]) else { break };
                    (lost, new) = (lost & !bit(n), new | bit(n));
                }
            }
            // keys that are down come last, as they matter more if voices run short
            for n in self.in_order(new & !self.down).chain(self.in_order(new & self.down)) {
                self.velocity = self.touch[n as usize];
                if kept[h] {
                    let c = self.crews[h].assign.take(n, self.down & bit(n) != 0);
                    self.apply(h, c);
                } else {
                    self.start(h, n);
                    if self.down & bit(n) == 0 { self.stop(h, n) }
                }
            }
        }
        self.velocity = last;

        if drives == [false; 2] {
            self.arp.clear();
            self.step = None;
            return;
        }
        let keys = (0..2).filter(|h| drives[*h]).fold(0, |k, h| k | after[h]);
        let had = self.arp.keys().fold(0, |k, (n, _)| k | bit(n));
        if drove != [false; 2] && keys == had && kept == [true; 2] { return }
        let goes_on = drove == drives && (0..2).all(|h| kept[h] || !drives[h]) && self.step.is_some() && keys != 0;
        self.arp.clear();
        self.arp.hold(true);
        // together, so that none of them forgets the others
        self.in_order(keys).for_each(|n| { self.arp.on(n); });
        notes(keys & !self.down).for_each(|n| self.arp.off(n));
        self.arp.hold(self.keeps());
        if keys == 0 || !goes_on { self.end() }
        if keys != 0 && !goes_on { self.begin() }
    }

    fn begin(&mut self) {
        for h in 0..2 { self.phrase[h] |= self.driven(h) }
        self.trigger = 0.0;
        self.clock.restart(self.now.ext_step);
        if let Some(n) = self.now.arp.and_then(|c| self.arp.start(c)) { self.play_step(n) }
    }
    fn end(&mut self) {
        let Some(n) = self.step.take() else { return };
        for h in 0..2 { if self.driven(h) { self.stop(h, n) } }
    }
    /// The arpeggio's next note; the last one ends where it begins.
    fn play_step(&mut self, n: u8) {
        let last = self.step.replace(n);
        self.velocity = self.touch[self.arp.from() as usize];
        for h in 0..2 {
            if !self.driven(h) { continue }
            if let Some(last) = last { self.stop(h, last) }
            self.start(h, n);
        }
        self.fresh |= bit(n);
    }
    /// One sample of the arpeggio's clocks. `step`: how much of its own beat passes.
    #[inline]
    pub fn tick(&mut self, step: f32, sr: f32) {
        let Some(climb) = self.now.arp else { return };
        self.trigger += step;
        let own = self.trigger >= 1.0;
        if own { self.trigger -= 1.0 }
        let song = self.clock.next(self.now.ext_step, sr);
        if if self.now.ext { song } else { own } {
            if let Some(n) = self.arp.next(climb) { self.play_step(n) }
        }
    }
}

#[cfg(test)]
mod tests;
