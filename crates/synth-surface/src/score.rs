//! What a synth's own sequencer has recorded, shared between the audio thread, which records and plays it, and the project, a patch
//! and scripts, which save and load it. Every note is one atomic number, so none is ever half there and the audio thread never waits.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

/// A key, and when it goes down and comes up, in thousandths of the longest sequence there can be.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Note {
    pub key: u8,
    pub start: f32,
    pub stop: f32,
}

/// Most that one can hold.
pub const NOTES: usize = 256;
const FULL: f32 = 1000.0;
/// Steps of time in a thousandth.
const FINE: f32 = 1000.0;

pub struct Score {
    notes: [AtomicU64; NOTES],
    len: AtomicU32,
    /// Where it starts again, in steps.
    end: AtomicU32,
    version: AtomicU32,
}

impl Default for Score {
    fn default() -> Self {
        Self { notes: std::array::from_fn(|_| AtomicU64::new(0)), len: AtomicU32::new(0), end: AtomicU32::new((FULL * FINE) as u32), version: AtomicU32::new(0) }
    }
}

fn steps(at: f32) -> u64 {
    (at.clamp(0.0, FULL) * FINE).round() as u64
}

impl Score {
    /// Goes up whenever another one is loaded, but not while one is recorded.
    pub fn version(&self) -> u32 {
        self.version.load(Acquire)
    }
    /// Whoever plays it is to take it up again, as if it had just been loaded.
    pub fn again(&self) {
        self.version.fetch_add(1, Release);
    }
    pub fn len(&self) -> usize {
        (self.len.load(Acquire) as usize).min(NOTES)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn note(&self, i: usize) -> Note {
        let v = self.notes[i].load(Relaxed);
        let at = |shift: u32| (v >> shift & 0xf_ffff) as f32 / FINE;
        Note { key: (v >> 40) as u8 & 127, start: at(20), stop: at(0) }
    }
    pub fn end(&self) -> f32 {
        self.end.load(Relaxed) as f32 / FINE
    }
    /// The audio thread, recording: one more note, or a change to one. `i` is at most `len`.
    pub fn put(&self, i: usize, n: Note) {
        let Some(to) = self.notes.get(i) else { return };
        // further on means that another one was loaded meanwhile
        if i as u32 > self.len.load(Relaxed) { return }
        to.store((n.key as u64 & 127) << 40 | steps(n.start) << 20 | steps(n.stop.max(n.start)), Relaxed);
        if i as u32 >= self.len.load(Relaxed) { self.len.store(i as u32 + 1, Release) }
    }
    pub fn finish(&self, end: f32) {
        self.end.store(steps(end).max(1) as u32, Relaxed);
    }
    pub fn clear(&self) {
        self.len.store(0, Release);
        self.finish(FULL);
    }

    /// "END: KEY START STOP, KEY START STOP, ...", or nothing if it is empty.
    pub fn text(&self) -> String {
        if self.is_empty() { return String::new() }
        let notes: Vec<_> = (0..self.len()).map(|i| self.note(i)).map(|n| format!("{} {} {}", n.key, n.start, n.stop)).collect();
        format!("{}: {}", self.end(), notes.join(", "))
    }
    /// Reads what `text` writes, or says what is wrong with it.
    pub fn parse(text: &str) -> Result<(f32, Vec<Note>), String> {
        if text.trim().is_empty() { return Ok((FULL, Vec::new())) }
        let bad = |t: &str| format!("\"{}\" must be \"END: KEY START STOP, ...\", in thousandths of the longest sequence", t.chars().take(40).collect::<String>());
        let time = |t: &str| t.trim().parse::<f32>().ok().filter(|v| (0.0..=FULL).contains(v)).ok_or_else(|| bad(t));
        let (end, notes) = text.split_once(':').ok_or_else(|| bad(text))?;
        let mut all = notes.split(',').map(|n| {
            let mut w = n.split_whitespace();
            let (Some(key), Some(a), Some(b), None) = (w.next(), w.next(), w.next(), w.next()) else { return Err(bad(n)) };
            let key = key.parse::<u8>().ok().filter(|k| *k < 128).ok_or_else(|| bad(n))?;
            let (start, stop) = (time(a)?, time(b)?);
            if stop < start { return Err(bad(n)) }
            Ok(Note { key, start, stop })
        }).collect::<Result<Vec<_>, _>>()?;
        if all.len() > NOTES { return Err(format!("a sequence has at most {NOTES} notes")) }
        all.sort_by(|a, b| a.start.total_cmp(&b.start));
        Ok((time(end)?.max(1.0 / FINE), all))
    }
    /// Puts these in place of what there is.
    pub fn load(&self, (end, notes): &(f32, Vec<Note>)) {
        self.clear();
        for (i, n) in notes.iter().enumerate() { self.put(i, *n) }
        self.len.store(notes.len().min(NOTES) as u32, Release);
        self.finish(*end);
        self.version.fetch_add(1, Release);
    }
}

impl crate::mirror::Mirrored for Score {
    fn numbers(&self) -> usize { 3 + NOTES }
    fn number(&self, i: usize) -> u64 {
        match i { 0 => self.version() as u64, 1 => self.len.load(Acquire) as u64, 2 => self.end.load(Relaxed) as u64, _ => self.notes[i - 3].load(Relaxed) }
    }
    fn set_number(&self, i: usize, v: u64) {
        match i { 0 => self.version.store(v as u32, Release), 1 => self.len.store(v as u32, Release), 2 => self.end.store(v as u32, Relaxed), _ => self.notes[i - 3].store(v, Relaxed) }
    }
    /// Recording doesn't raise its version.
    fn mark(&self) -> Option<u64> { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_comes_back() {
        let s = Score::default();
        assert_eq!(s.text(), "");
        s.put(0, Note { key: 60, start: 0.0, stop: 10.25 });
        s.put(1, Note { key: 67, start: 12.5, stop: 999.999 });
        s.finish(1000.0);
        assert_eq!(s.text(), "1000: 60 0 10.25, 67 12.5 999.999");
        let t = Score::default();
        t.load(&Score::parse(&s.text()).unwrap());
        assert_eq!((t.text(), t.version(), s.version()), (s.text(), 1, 0));
        t.load(&Score::parse("").unwrap());
        assert!(t.is_empty() && t.end() == 1000.0 && t.version() == 2);
    }

    #[test]
    fn damage_is_refused() {
        for text in ["x", "10", "10:", "10: 60", "10: 60 1", "10: 60 2 1", "10: 128 1 2", "10: 60 1 2 3", "10: 60 -1 2", "1001: 60 1 2", "NaN: 60 1 2", "10: 60 NaN 2", "10: 60 1 2,"] {
            assert!(Score::parse(text).is_err_and(|e| e.len() < 200), "{text}");
        }
        let many = |n: usize| format!("1000: {}", vec!["60 1 2"; n].join(", "));
        assert!(Score::parse(&many(256)).is_ok() && Score::parse(&many(257)).is_err());
        assert_eq!(Score::parse("9: 62 5 6, 60 1 2").unwrap().1[0].key, 60, "in the order they play");
        let s = Score::default();
        s.put(NOTES, Note::default());
        s.put(1, Note::default());
        assert!(s.is_empty(), "no gaps");
        s.put(0, Note { key: 60, start: 5.0, stop: 1.0 });
        assert_eq!(s.text(), "1000: 60 5 5", "what is saved can be read again");
    }
}
