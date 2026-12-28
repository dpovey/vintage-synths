//! Numbers that a panel draws from while the engine runs: meters, lamps, a trace. What each means is between the engine and its look. More of them than
//! `readings`, and for the looks that have such displays only.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub const CELLS: usize = 288;

pub struct Screen([AtomicU32; CELLS]);
impl Default for Screen {
    fn default() -> Self {
        Self(std::array::from_fn(|_| AtomicU32::new(0)))
    }
}
impl Screen {
    pub fn put(&self, i: usize, v: f32) {
        self.0[i].store(v.to_bits(), Relaxed);
    }
    pub fn get(&self, i: usize) -> f32 {
        f32::from_bits(self.0[i].load(Relaxed))
    }
}
