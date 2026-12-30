//! What a sequencer of the early 1970s has in its memory: up to 256 events, each with the layer it belongs to, the clock counts at which it starts and
//! stops, and two voltages in 64 steps. Shared like [`crate::score`]: every event is one atomic number, so none is ever half there and the audio
//! thread, which records and plays it, never waits for the panel, which edits it.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

pub const EVENTS: usize = 256;
/// What the clock counts to.
pub const COUNTS: u16 = 8192;
/// Three with voltages and a key, and one more with a key alone.
pub const LAYERS: u8 = 4;
/// Steps of a voltage, and the one that is no volts.
pub const STEPS: u8 = 64;
pub const MIDDLE: u8 = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Event {
    /// From 0.
    pub layer: u8,
    pub start: u16,
    /// Not part of it any more; always after `start`.
    pub stop: u16,
    pub first: u8,
    pub second: u8,
}
impl Event {
    fn pack(self) -> u64 {
        let stop = self.stop.clamp(1, COUNTS);
        let start = self.start.min(stop - 1);
        // `stop` can be 8192, so it is kept one less
        1 << 63 | (self.layer.min(LAYERS - 1) as u64) << 40 | (start as u64) << 26 | ((stop - 1) as u64) << 12 | (self.first.min(STEPS - 1) as u64) << 6 | self.second.min(STEPS - 1) as u64
    }
    fn unpack(v: u64) -> Option<Self> {
        let bits = |shift: u32, n: u32| (v >> shift & ((1 << n) - 1)) as u16;
        (v >> 63 == 1).then(|| Self { layer: bits(40, 2) as u8, start: bits(26, 13), stop: bits(12, 13) + 1, first: bits(6, 6) as u8, second: bits(0, 6) as u8 })
    }
    pub fn holds(&self, count: u16) -> bool {
        (self.start..self.stop).contains(&count)
    }
}

pub struct Tape {
    cells: [AtomicU64; EVENTS],
    /// Goes up with every change.
    version: AtomicU32,
    loads: AtomicU32,
}
impl Default for Tape {
    fn default() -> Self {
        Self { cells: std::array::from_fn(|_| AtomicU64::new(0)), version: AtomicU32::new(0), loads: AtomicU32::new(0) }
    }
}

impl Tape {
    pub fn version(&self) -> u32 {
        self.version.load(Acquire)
    }
    /// Goes up when all of it is replaced.
    pub fn loads(&self) -> u32 {
        self.loads.load(Acquire)
    }
    pub fn event(&self, i: usize) -> Option<Event> {
        Event::unpack(self.cells.get(i)?.load(Relaxed))
    }
    pub fn len(&self) -> usize {
        (0..EVENTS).filter(|i| self.event(*i).is_some()).count()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Its place, or none if the memory is full.
    pub fn add(&self, e: Event) -> Option<usize> {
        let at = self.cells.iter().position(|c| c.compare_exchange(0, e.pack(), Relaxed, Relaxed).is_ok())?;
        self.version.fetch_add(1, Release);
        Some(at)
    }
    /// Puts another in place of this one, or takes it out. False if somebody else has changed it meanwhile.
    pub fn change(&self, i: usize, was: Event, to: Option<Event>) -> bool {
        let done = self.cells[i].compare_exchange(was.pack(), to.map_or(0, Event::pack), Relaxed, Relaxed).is_ok();
        if done { self.version.fetch_add(1, Release); }
        done
    }
    /// All in the order they start, a layer after the other.
    pub fn events(&self) -> Vec<Event> {
        let mut all: Vec<Event> = (0..EVENTS).filter_map(|i| self.event(i)).collect();
        all.sort_by_key(|e| (e.start, e.layer, e.stop));
        all
    }
    /// Empties a layer, or all of it.
    pub fn clear(&self, layer: Option<u8>) {
        for c in &self.cells {
            // not one that has just taken the place of the one it looked at
            let mut was = c.load(Relaxed);
            while Event::unpack(was).is_some_and(|e| layer.is_none_or(|l| e.layer == l)) {
                match c.compare_exchange(was, 0, Relaxed, Relaxed) { Ok(_) => break, Err(now) => was = now }
            }
        }
        self.version.fetch_add(1, Release);
    }
    pub fn load(&self, events: &[Event]) {
        // each cell once, so that nothing the engine records meanwhile fits in between
        for (i, c) in self.cells.iter().enumerate() { c.store(events.get(i).map_or(0, |e| e.pack()), Relaxed) }
        self.loads.fetch_add(1, Release);
        self.version.fetch_add(1, Release);
    }

    /// "LAYER START STOP FIRST SECOND, ...", with layers from 1, and without the voltages for the fourth.
    pub fn text(&self) -> String {
        let one = |e: Event| if e.layer == LAYERS - 1 { format!("{} {} {}", e.layer + 1, e.start, e.stop) } else { format!("{} {} {} {} {}", e.layer + 1, e.start, e.stop, e.first, e.second) };
        self.events().into_iter().map(one).collect::<Vec<_>>().join(", ")
    }
    /// Reads what `text` writes, or says what is wrong with it.
    pub fn parse(text: &str) -> Result<Vec<Event>, String> {
        if text.trim().is_empty() { return Ok(Vec::new()) }
        let bad = |t: &str| format!("\"{}\" must be \"LAYER START STOP FIRST SECOND\", or \"4 START STOP\"", t.trim().chars().take(40).collect::<String>());
        let all = text.split(',').map(|t| {
            let n: Vec<u16> = t.split_whitespace().map(|w| w.parse().map_err(|_| bad(t))).collect::<Result<_, _>>()?;
            let (layer, start, stop, first, second) = match n[..] {
                [l @ 1..=3, start, stop, a, b] => (l, start, stop, a, b),
                [4, start, stop] => (4, start, stop, MIDDLE as u16, MIDDLE as u16),
                _ => return Err(bad(t)),
            };
            if start >= stop || stop > COUNTS || first >= STEPS as u16 || second >= STEPS as u16 { return Err(bad(t)) }
            Ok(Event { layer: layer as u8 - 1, start, stop, first: first as u8, second: second as u8 })
        }).collect::<Result<Vec<_>, _>>()?;
        if all.len() > EVENTS { return Err(format!("the sequencer holds {EVENTS} events")) }
        Ok(all)
    }
}

impl crate::mirror::Mirrored for Tape {
    fn numbers(&self) -> usize { 1 + EVENTS }
    fn number(&self, i: usize) -> u64 {
        match i { 0 => self.loads() as u64, _ => self.cells[i - 1].load(Relaxed) }
    }
    fn set_number(&self, i: usize, v: u64) {
        match i { 0 => self.loads.store(v as u32, Release), _ => self.cells[i - 1].store(v, Relaxed) }
        self.version.fetch_add(1, Release);
    }
    fn mark(&self) -> Option<u64> { Some(self.version() as u64) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_comes_back() {
        let t = Tape::default();
        assert_eq!(t.text(), "");
        let text = "1 0 24 36 40, 4 0 1, 3 8191 8192 63 0";
        t.load(&Tape::parse("3 8191 8192 63 0, 1 0 24 36 40, 4 0 1").unwrap());
        assert_eq!((t.text().as_str(), t.len(), t.loads()), (text, 3, 1));
        t.load(&Tape::parse("").unwrap());
        assert!(t.is_empty());
    }

    #[test]
    fn damage_is_refused() {
        for text in ["x", "1", "1 0 24", "1 0 24 36", "0 0 24 36 40", "5 0 24", "4 0 24 1 1", "1 5 5 0 0", "1 6 5 0 0", "1 0 8193 0 0", "1 0 1 64 0", "1 0 1 0 64", "1 -1 1 0 0", "1 0 1 0 0,", "1 0 99999 0 0"] {
            assert!(Tape::parse(text).is_err_and(|e| e.len() < 120), "{text}");
        }
        let many = |n: usize| vec!["4 1 2"; n].join(",");
        assert!(Tape::parse(&many(256)).is_ok() && Tape::parse(&many(257)).is_err());
    }

    #[test]
    fn it_can_be_edited_while_it_plays() {
        let t = Tape::default();
        let e = Event { layer: 1, start: 10, stop: 20, first: 24, second: 30 };
        let i = t.add(e).unwrap();
        let moved = Event { start: 12, ..e };
        let version = t.version();
        assert!(t.change(i, e, Some(moved)) && t.version() != version);
        assert!(!t.change(i, e, None), "it is another one now");
        assert_eq!(t.event(i), Some(moved));
        t.add(Event { layer: 3, start: 0, stop: 1, ..e });
        t.clear(Some(1));
        assert_eq!(t.events().len(), 1);
        while t.add(e).is_some() {}
        assert_eq!(t.len(), EVENTS);
    }
}
