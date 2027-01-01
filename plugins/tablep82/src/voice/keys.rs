//! How the keyboard modes share out the eight voices. Voices 1, 3, 5 and 7 belong to group A and 2, 4, 6 and 8 to group B, but in the
//! modes that split the keyboard or play one group alone the group goes with the keys.

use synth_dsp::notes::{Allocator, NoteStack};

pub const VOICES: usize = 8;
/// As printed on the panel, from 0.
pub const MODES: usize = 9;
/// From this mode on the keyboard is split.
pub const SPLIT: u8 = 4;

/// Some of the voices, taking the keys of one part of the keyboard.
struct Zone {
    voices: &'static [u8],
    /// How many of them a key gets.
    each: usize,
    alloc: Allocator,
    /// With voices for only one key the newest wins, and letting it go brings back the one before.
    one: NoteStack,
}
/// Bits of voices.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Change {
    pub start: u8,
    pub moved: u8,
    pub stop: u8,
    pub note: u8,
}

impl Zone {
    fn new(voices: &'static [u8], each: usize) -> Self {
        Self { voices, each, alloc: Allocator::new(voices.len() / each), one: NoteStack::default() }
    }
    fn mono(&self) -> bool {
        self.each == self.voices.len()
    }
    fn bits(&self, slots: u32) -> u8 {
        self.voices.iter().enumerate().filter(|(i, _)| slots >> (i / self.each) & 1 == 1).fold(0, |b, (_, v)| b | 1 << v)
    }
    fn on(&mut self, note: u8) -> Change {
        if self.mono() {
            self.one.on(note, 1.0);
            return Change { start: self.bits(1), note, ..Change::default() };
        }
        let slot = self.alloc.on(note);
        Change { start: self.bits(1 << slot), note, ..Change::default() }
    }
    fn after(&mut self, act: impl FnOnce(&mut NoteStack)) -> Change {
        let was = self.one.current().map(|h| h.note);
        act(&mut self.one);
        match self.one.current().map(|h| h.note) {
            now if now == was => Change::default(),
            None => Change { stop: self.bits(1), ..Change::default() },
            Some(note) => Change { moved: self.bits(1), note, ..Change::default() },
        }
    }
    fn off(&mut self, note: u8) -> Change {
        if self.mono() { return self.after(|s| s.off(note)) }
        let gone = self.alloc.off(note);
        Change { stop: self.bits(gone), ..Change::default() }
    }
    fn pedal(&mut self, on: bool) -> Change {
        if self.mono() { return self.after(|s| s.pedal(on)) }
        let gone = self.alloc.pedal(on);
        Change { stop: self.bits(gone), ..Change::default() }
    }
    fn clear(&mut self) {
        self.alloc.clear();
        self.one.clear();
    }
}

pub struct Keys {
    mode: u8,
    /// The upper part of the keyboard, or all of it, and the lower part.
    zones: Vec<[Zone; 2]>,
    pedal: bool,
}

const ALL: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7];
const ODD: &[u8] = &[0, 2, 4, 6];
const EVEN: &[u8] = &[1, 3, 5, 7];

impl Keys {
    pub fn new() -> Self {
        let whole = |each| [Zone::new(ALL, each), Zone::new(ALL, each)];
        let zones = vec![
            whole(1), whole(2), whole(4), whole(8),
            [Zone::new(ODD, 1), Zone::new(EVEN, 1)],
            [Zone::new(ODD, 4), Zone::new(EVEN, 1)],
            [Zone::new(&[0, 2], 2), Zone::new(&[1, 3, 4, 5, 6, 7], 1)],
            [Zone::new(&[0, 2, 4, 5, 6, 7], 1), Zone::new(&[1, 3], 2)],
            [Zone::new(ODD, 4), Zone::new(EVEN, 4)],
        ];
        debug_assert_eq!(zones.len(), MODES);
        Self { mode: 0, zones, pedal: false }
    }
    pub fn mode(&self) -> u8 {
        self.mode
    }
    /// All keys are forgotten.
    pub fn switch(&mut self, mode: u8) {
        self.clear();
        self.mode = mode.min(MODES as u8 - 1);
        let on = self.pedal;
        self.now().iter_mut().for_each(|z| { z.pedal(on); });
    }
    fn now(&mut self) -> &mut [Zone; 2] {
        &mut self.zones[self.mode as usize]
    }
    pub fn clear(&mut self) {
        self.now().iter_mut().for_each(Zone::clear);
    }
    /// As a new one, but the pedal stays as it is. Takes no memory.
    pub fn renew(&mut self) {
        self.zones.iter_mut().flatten().for_each(Zone::clear);
        self.switch(0);
    }
    /// `split`: the lowest key of the upper part.
    pub fn on(&mut self, note: u8, split: u8) -> Change {
        let lower = self.mode >= SPLIT && note < split;
        self.now()[lower as usize].on(note)
    }
    /// In both parts, because the split may have moved since.
    pub fn off(&mut self, note: u8) -> [Change; 2] {
        self.now().each_mut().map(|z| z.off(note))
    }
    pub fn pedal(&mut self, on: bool) -> [Change; 2] {
        self.pedal = on;
        self.now().each_mut().map(|z| z.pedal(on))
    }
    /// 0 for A, 1 for B. `heard`: the one that mode 0 plays.
    pub fn group(&self, voice: usize, heard: usize) -> usize {
        match self.mode {
            0 => heard,
            m if m < SPLIT => voice % 2,
            m => self.zones[m as usize][1].voices.contains(&(voice as u8)) as usize,
        }
    }
    /// Voices to a key, for a voice.
    pub fn stack(&self, voice: usize) -> usize {
        let z = &self.zones[self.mode as usize];
        z[(self.mode >= SPLIT && z[1].voices.contains(&(voice as u8))) as usize].each
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(mode: u8) -> Keys {
        let mut k = Keys::new();
        k.switch(mode);
        k
    }

    #[test]
    fn a_key_gets_as_many_voices_as_the_mode_says() {
        for (mode, each) in [(0, 1), (1, 2), (2, 4), (3, 8)] {
            let mut k = with(mode);
            let mut all = 0;
            for n in 0..8 / each { 
                let c = k.on(48 + n as u8, 60);
                assert_eq!(c.start.count_ones(), each, "mode {mode}");
                assert_eq!(all & c.start, 0, "no voice twice");
                all |= c.start;
            }
            assert_eq!(all, 255);
        }
        // one voice of each group to a key
        let mut k = with(1);
        let c = k.on(60, 60);
        assert_eq!((0..8).filter(|v| c.start >> v & 1 == 1).map(|v| k.group(v, 0)).collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn a_split_keyboard_plays_a_above_and_b_below() {
        for (mode, upper, lower) in [(4, 1, 1), (5, 4, 1), (6, 2, 1), (7, 1, 2), (8, 4, 4)] {
            let mut k = with(mode);
            let (high, low) = (k.on(60, 60), k.on(59, 60));
            assert_eq!([high.start.count_ones(), low.start.count_ones()], [upper, lower], "mode {mode}");
            for v in 0..8 {
                if high.start >> v & 1 == 1 { assert_eq!((k.group(v, 1), k.stack(v)), (0, upper as usize)) }
                if low.start >> v & 1 == 1 { assert_eq!((k.group(v, 0), k.stack(v)), (1, lower as usize)) }
            }
            // each group's voices together are all there are
            assert_eq!((0..8).map(|v| k.group(v, 0)).filter(|g| *g == 0).count(), [4, 4, 2, 6, 4][mode as usize - 4]);
        }
    }

    #[test]
    fn with_one_key_at_a_time_the_one_before_comes_back() {
        let mut k = with(3);
        k.on(60, 0);
        assert_eq!(k.on(64, 0), Change { start: 255, note: 64, ..Change::default() });
        assert_eq!(k.off(64)[0], Change { moved: 255, note: 60, ..Change::default() });
        k.pedal(true);
        assert_eq!(k.off(60)[0], Change::default());
        assert_eq!(k.pedal(false)[0].stop, 255);
    }

    #[test]
    fn mode_zero_plays_the_group_on_the_panel() {
        let k = with(0);
        assert!((0..8).all(|v| k.group(v, 1) == 1 && k.group(v, 0) == 0));
    }
}
