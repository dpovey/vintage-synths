//! The pins of both matrices as the engine has them. What they cost goes by how many are in, not by the holes: each column has a list of its
//! pins, and a module runs only if something heard or shown hangs on it.

use crate::places::{self, J, JACKS, PLACES};
use synth_plugin::Board;

pub const COUNT: usize = JACKS.len();
/// Holes in both, as the lists' size, so that the audio thread never asks for memory.
const HOLES: usize = 47 * 54 + 50 * 59;
/// What a column takes at most, whatever is pinned to it.
pub const MOST: f32 = 15.0;
pub const ENVELOPES: usize = 3;
/// What a pin lets through: a white one's resistor is the one the gains are counted for; a red one is the same, to mark a path.
pub const fn strength(pin: u8) -> f32 {
    match pin { 0 | 1 => 1.0, _ => 0.2 }
}

#[derive(Clone, Copy)]
struct Pin {
    row: u16,
    column: u16,
    now: f32,
    goal: f32,
}

pub struct Wires {
    /// In order of columns, and of rows within one.
    pins: Vec<Pin>,
    spare: Vec<Pin>,
    from: [u16; COUNT + 1],
    /// Samples until every pin has settled.
    moving: u32,
    k: f32,
    settle: u32,
    /// The modules that something heard or shown hangs on, as bits, when some of the envelopes let no sound through: those of the index's bits.
    heard: [u64; 1 << ENVELOPES],
    /// The rows that have a pin.
    used: [bool; COUNT],
}

impl Wires {
    pub fn new(sr: f32) -> Self {
        Self {
            pins: Vec::with_capacity(2 * HOLES),
            spare: Vec::with_capacity(2 * HOLES),
            from: [0; COUNT + 1],
            moving: 0,
            k: 1.0 - (-1.0 / (0.002 * sr)).exp(),
            settle: (0.03 * sr) as u32,
            heard: [0; 1 << ENVELOPES],
            used: [false; COUNT],
        }
    }
    pub fn set(&mut self, b: &Board) {
        std::mem::swap(&mut self.pins, &mut self.spare);
        self.pins.clear();
        // both lists are in the same order, so one walk joins them
        let mut old = self.spare.iter().peekable();
        for (column, j) in JACKS.iter().enumerate() {
            if j.out { continue }
            for row in b.side(j.board, true) {
                let was = old.next_if(|p| (p.column, p.row) == (column as u16, row as u16)).map_or(0.0, |p| p.now);
                let goal = b.pin(row, column).map_or(0.0, strength);
                if goal > 0.0 || was > 0.0 { self.pins.push(Pin { row: row as u16, column: column as u16, now: was, goal }) }
            }
        }
        self.moving = self.settle;
        self.index();
    }
    /// Where each column's list starts, which rows are used, and which modules have to run.
    fn index(&mut self) {
        (self.from, self.used) = ([0; COUNT + 1], [false; COUNT]);
        let mut feeds = [0u64; places::MODULES.len()];
        // what goes through an envelope, which only counts while it is open
        let mut through = [0u64; ENVELOPES];
        for p in &self.pins {
            self.from[p.column as usize + 1] += 1;
            self.used[p.row as usize] |= p.goal > 0.0;
            let from = 1 << PLACES[p.row as usize].module;
            match (p.column as usize).checked_sub(J::env1_in as usize) {
                Some(i) if i < ENVELOPES => through[i] |= from,
                _ => feeds[PLACES[p.column as usize].module as usize] |= from,
            }
        }
        for c in 0..COUNT { self.from[c + 1] += self.from[c] }
        // from what is heard or shown back to everything it hangs on
        let roots: u64 = [places::SEQUENCER, places::SCOPE].into_iter().chain(places::OUT..places::OUT + 8).filter(|m| feeds[*m] != 0).map(|m| 1 << m).sum();
        for (shut, run) in self.heard.iter_mut().enumerate() {
            let mut left = roots;
            *run = 0;
            while left != 0 {
                let m = left.trailing_zeros() as usize;
                *run |= 1 << m;
                let open = m.checked_sub(places::ENVELOPE).filter(|i| *i < ENVELOPES && shut >> i & 1 == 0);
                left = (left | feeds[m] | open.map_or(0, |i| through[i])) & !*run;
            }
        }
    }
    /// Once for each sample of the host: pins go in and out without a click. True when which modules run may have changed.
    #[inline]
    pub fn step(&mut self) -> bool {
        if self.moving == 0 { return false }
        self.moving -= 1;
        for p in &mut self.pins { p.now += (p.goal - p.now) * self.k }
        self.moving == 0 && self.finish()
    }
    fn finish(&mut self) -> bool {
        self.moving = 0;
        self.pins.retain_mut(|p| { p.now = p.goal; p.goal > 0.0 });
        self.index();
        true
    }
    pub fn snap(&mut self) {
        if self.moving > 0 { self.finish(); }
    }
    /// The volts of a column: all its pins', added up.
    #[inline]
    pub fn sum(&self, column: usize, volts: &[f32; COUNT]) -> f32 {
        let pins = &self.pins[self.from[column] as usize..self.from[column + 1] as usize];
        // in lanes, so that a long list doesn't wait for each addition
        let (fours, rest) = pins.as_chunks::<4>();
        let mut lanes = [0.0f32; 4];
        for four in fours {
            for (l, p) in lanes.iter_mut().zip(four) { *l += volts[p.row as usize] * p.now }
        }
        let sum = lanes.iter().sum::<f32>() + rest.iter().map(|p| volts[p.row as usize] * p.now).sum::<f32>();
        sum.clamp(-MOST, MOST)
    }
    pub fn fed(&self, column: usize) -> bool {
        self.from[column] < self.from[column + 1]
    }
    pub fn uses(&self, row: J) -> bool {
        self.used[row as usize]
    }
    /// The modules that run.
    pub fn run(&self) -> u64 {
        self.heard[0]
    }
    /// Those of them that something hangs on while these envelopes are shut.
    #[inline]
    pub fn heard(&self, shut: usize) -> u64 {
        self.heard[shut]
    }
}
