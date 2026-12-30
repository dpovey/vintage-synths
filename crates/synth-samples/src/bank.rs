//! Eight sounds that a panel changes while an engine plays them. Every cell is atomic, so neither ever waits. A sound that is read while it changes can
//! be half new; its version then goes up once more and it is read again.

use super::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::{Acquire, Relaxed, Release}};

/// Of a sound's cells, where the wave starts, and how many there are.
const WAVE: usize = 2 + TIMES;
const CELLS: usize = WAVE + LENGTH / 4;

struct Slot {
    wave: Box<[AtomicU32]>,
    energy: [AtomicU8; TIMES],
    cycles: AtomicU8,
    /// Goes up with every change, and `loads` when it became another sound.
    version: AtomicU32,
    loads: AtomicU32,
}

/// What the engine needs of a sound.
#[derive(Clone)]
pub struct Heard {
    pub wave: Box<[u8; LENGTH]>,
    pub energy: [u8; TIMES],
    pub cycles: u8,
}
impl Default for Heard {
    fn default() -> Self {
        Self { wave: Box::new([ZERO; LENGTH]), energy: [255; TIMES], cycles: 1 }
    }
}

pub struct Bank {
    slots: [Slot; SLOTS],
    /// The whole sounds, for everybody but the audio thread.
    sounds: Mutex<[Sound; SLOTS]>,
    /// The sounds as text, and the version it is of.
    text: Mutex<(u32, String)>,
    version: AtomicU32,
}

impl Default for Bank {
    fn default() -> Self {
        let slot = |_| Slot {
            wave: (0..LENGTH / 4).map(|_| AtomicU32::new(u32::from_ne_bytes([ZERO; 4]))).collect(),
            energy: std::array::from_fn(|_| AtomicU8::new(255)),
            cycles: AtomicU8::new(1),
            version: AtomicU32::new(0),
            loads: AtomicU32::new(0),
        };
        Self { slots: std::array::from_fn(slot), sounds: Mutex::new(std::array::from_fn(|_| Sound::default())), text: Mutex::default(), version: AtomicU32::new(0) }
    }
}

impl Bank {
    pub fn version(&self) -> u32 {
        self.version.load(Acquire)
    }
    /// The audio thread, like the next two.
    pub fn version_of(&self, i: usize) -> u32 {
        self.slots[i].version.load(Acquire)
    }
    pub fn loads_of(&self, i: usize) -> u32 {
        self.slots[i].loads.load(Acquire)
    }
    pub fn read(&self, i: usize, to: &mut Heard) {
        let s = &self.slots[i];
        for (c, to) in s.wave.iter().zip(to.wave.as_chunks_mut::<4>().0) { *to = c.load(Relaxed).to_ne_bytes() }
        for (c, to) in s.energy.iter().zip(&mut to.energy) { *to = c.load(Relaxed) }
        to.cycles = s.cycles.load(Relaxed).clamp(1, CYCLES);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, [Sound; SLOTS]> {
        self.sounds.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn publish(&self, i: usize, s: &Sound, new: bool) {
        let slot = &self.slots[i];
        // the engine lets notes of the old sound go before it reads the new one, so it must know first
        if new { slot.loads.fetch_add(1, Release); }
        for (c, b) in slot.wave.iter().zip(s.wave.as_chunks::<4>().0) { c.store(u32::from_ne_bytes(*b), Relaxed) }
        for (c, e) in slot.energy.iter().zip(s.energy) { c.store(e, Relaxed) }
        slot.cycles.store(s.cycles, Relaxed);
        slot.version.fetch_add(1, Release);
        self.version.fetch_add(1, Release);
    }
    pub fn sound(&self, i: usize) -> Sound {
        self.lock()[i].clone()
    }
    pub fn names(&self) -> [(String, u8); SLOTS] {
        let all = self.lock();
        std::array::from_fn(|i| (all[i].name.clone(), all[i].cycles))
    }
    /// Another sound takes the place of this one.
    pub fn put(&self, i: usize, s: Sound) {
        let mut all = self.lock();
        self.publish(i, &s, true);
        all[i] = s;
    }
    pub fn put_all(&self, sounds: [Sound; SLOTS]) {
        let mut all = self.lock();
        for (i, s) in sounds.into_iter().enumerate() {
            if all[i] == s { continue }
            self.publish(i, &s, true);
            all[i] = s;
        }
    }
    /// Changes a sound while it plays.
    pub fn edit(&self, i: usize, change: impl FnOnce(&mut Sound)) {
        let mut all = self.lock();
        change(&mut all[i]);
        self.publish(i, &all[i], false);
    }
    /// All that the engine reads, as cells, to have the same in a bank elsewhere: for each sound how often it became another one, its cycles, its energy
    /// and its wave.
    pub const NUMBERS: usize = SLOTS * CELLS;
    pub fn number(&self, i: usize) -> u32 {
        let s = &self.slots[i / CELLS];
        match i % CELLS {
            0 => s.loads.load(Acquire),
            1 => s.cycles.load(Relaxed) as u32,
            c @ 2..WAVE => s.energy[c - 2].load(Relaxed) as u32,
            c => s.wave[c - WAVE].load(Relaxed),
        }
    }
    /// Only the engine hears of it: `sound`, `names` and `text` know nothing of this.
    pub fn set_number(&self, i: usize, v: u32) {
        let s = &self.slots[i / CELLS];
        match i % CELLS {
            0 => s.loads.store(v, Release),
            1 => s.cycles.store(v as u8, Relaxed),
            c @ 2..WAVE => s.energy[c - 2].store(v as u8, Relaxed),
            c => s.wave[c - WAVE].store(v, Relaxed),
        }
        s.version.fetch_add(1, Release);
    }
    pub fn text(&self) -> String {
        let all = self.lock();
        let mut text = self.text.lock().unwrap_or_else(|e| e.into_inner());
        let version = self.version();
        if text.0 != version || text.1.is_empty() { *text = (version, text::write(&all)) }
        text.1.clone()
    }
    /// Reads what `text` writes.
    pub fn parse(text: &str) -> Result<[Sound; SLOTS], String> {
        text::read(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_put_in_is_read_out() {
        let b = Bank::default();
        let s = factory::make("VOICE AH").unwrap();
        b.put(3, s.clone());
        let mut h = Heard::default();
        b.read(3, &mut h);
        assert!(h.wave == s.wave && h.energy == s.energy && h.cycles == s.cycles);
        assert_eq!((b.version_of(3), b.loads_of(3), b.version_of(0)), (1, 1, 0));
        b.edit(3, |s| s.wave[5] = 200);
        b.read(3, &mut h);
        assert_eq!((h.wave[5], b.version_of(3), b.loads_of(3)), (200, 2, 1));
        let text = b.text();
        assert_eq!(text, b.text());
        b.edit(3, |s| s.wave[5] = 100);
        assert_ne!(text, b.text());
        b.put_all(Bank::parse(&text).unwrap());
        assert_eq!(b.sound(3).wave[5], 200);
        // the others were the same and go on playing
        assert_eq!((b.version_of(0), b.loads_of(3)), (0, 2));
    }

    #[test]
    fn it_can_be_read_while_it_changes() {
        let b = Bank::default();
        std::thread::scope(|t| {
            t.spawn(|| for n in 0..300u32 { b.edit(0, |s| s.wave.fill(n as u8)) });
            let mut h = Heard::default();
            for _ in 0..300 { b.read(0, &mut h) }
        });
        let mut h = Heard::default();
        b.read(0, &mut h);
        assert!(h.wave.iter().all(|x| *x == 299u32 as u8));
    }
}
