//! Patch cables: for each input jack, which output is plugged into it, or none. One atomic byte each, so the audio thread
//! never waits and no cable is ever half there. notes/cables.md has the design.
//!
//! Or a pin matrix, where any number of outputs go to one input, each through a pin of its own.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::{Acquire, Relaxed, Release}};

/// A socket on a panel.
#[derive(Clone, Copy, Debug)]
pub struct Jack {
    /// Its name in saved projects, patches and scripts. Never changes.
    pub id: &'static str,
    /// For people: "MG triangle".
    pub name: &'static str,
    /// An output; otherwise an input.
    pub out: bool,
    /// Which matrix it belongs to, on a synth with two. A pin joins two jacks of the same one.
    pub board: u8,
}

impl Jack {
    pub const fn out(id: &'static str, name: &'static str) -> Self {
        Self { id, name, out: true, board: 0 }
    }
    pub const fn input(id: &'static str, name: &'static str) -> Self {
        Self { id, name, out: false, board: 0 }
    }
    pub const fn out2(id: &'static str, name: &'static str) -> Self {
        Self { id, name, out: true, board: 1 }
    }
    pub const fn input2(id: &'static str, name: &'static str) -> Self {
        Self { id, name, out: false, board: 1 }
    }
}

pub const MAX_JACKS: usize = 64;
const EMPTY: u8 = 0xff;

/// The cables as the engine reads them: for each jack that is an input, the number of the output in it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plugged([u8; MAX_JACKS]);

impl Default for Plugged {
    fn default() -> Self {
        Self([EMPTY; MAX_JACKS])
    }
}

impl Plugged {
    #[inline]
    pub fn source(&self, input: usize) -> Option<usize> {
        Some(self.0[input]).filter(|s| *s != EMPTY).map(|s| s as usize)
    }
    /// With this cable besides, for tests.
    pub fn with(mut self, output: usize, input: usize) -> Self {
        self.0[input] = output as u8;
        self
    }
}

/// What goes from an output to an input: the output, the input, and which of `PINS` it is; a cable is always the first.
pub type Cable = (usize, usize, u8);
/// The pins of a matrix, as saved. The first is the usual one, and isn't written out.
pub const PINS: [&str; 3] = ["white", "red", "green"];

/// A synth's jacks and the cables between them. Synths without jacks have an empty one.
pub struct Board {
    jacks: &'static [Jack],
    source: [AtomicU8; MAX_JACKS],
    /// For a matrix: which pin is in each hole, `EMPTY` if none, output by output.
    holes: Vec<AtomicU8>,
    /// The holes that a pin can go in, as (output, input), in the order of the inputs. Of two matrices of 60 by 60 that is 7,200 of the 57,600.
    open: Vec<(u16, u16)>,
    version: AtomicU32,
    loads: AtomicU32,
}

impl Board {
    pub fn new(jacks: &'static [Jack]) -> Self {
        assert!(jacks.len() <= MAX_JACKS);
        Self { jacks, source: std::array::from_fn(|_| AtomicU8::new(EMPTY)), holes: Vec::new(), open: Vec::new(), version: AtomicU32::new(0), loads: AtomicU32::new(0) }
    }
    /// A pin matrix with as many rows and columns as there are outputs and inputs.
    pub fn matrix(jacks: &'static [Jack]) -> Self {
        let into = |i: usize| jacks.iter().enumerate().filter(move |o| o.1.out && o.1.board == jacks[i].board).map(move |o| (o.0 as u16, i as u16));
        let open = (0..jacks.len()).filter(|i| !jacks[*i].out).flat_map(into).collect();
        Self { jacks, holes: (0..jacks.len() * jacks.len()).map(|_| AtomicU8::new(EMPTY)).collect(), open, ..Self::new(&[]) }
    }
    /// The output and the input of a hole of the first matrix, by its row and column.
    pub fn hole(&self, row: usize, column: usize) -> Option<(usize, usize)> {
        Some((self.side(0, true).nth(row)?, self.side(0, false).nth(column)?))
    }
    /// The outputs of a matrix, or its inputs: its rows or columns, in order.
    pub fn side(&self, board: u8, out: bool) -> impl Iterator<Item = usize> {
        self.jacks.iter().enumerate().filter(move |j| (j.1.board, j.1.out) == (board, out)).map(|j| j.0)
    }
    pub fn is_matrix(&self) -> bool {
        !self.holes.is_empty()
    }
    /// The pin in this hole of a matrix.
    pub fn pin(&self, output: usize, input: usize) -> Option<u8> {
        self.holes.get(output * self.jacks.len() + input).map(|h| h.load(Relaxed)).filter(|p| *p != EMPTY)
    }
    /// Takes the pin out of this hole.
    pub fn pull(&self, output: usize, input: usize) {
        if let Some(h) = self.holes.get(output * self.jacks.len() + input) { h.store(EMPTY, Relaxed) }
        self.version.fetch_add(1, Release);
    }
    /// Goes up with every change.
    pub fn version(&self) -> u32 {
        self.version.load(Acquire)
    }
    /// Goes up when a patch or a project puts everything in at once: before it does, and again after.
    pub fn loads(&self) -> u32 {
        self.loads.load(Acquire)
    }
    pub fn jacks(&self) -> &'static [Jack] {
        self.jacks
    }
    pub fn find(&self, id: &str) -> Option<usize> {
        self.jacks.iter().position(|j| j.id == id)
    }
    /// The cable between two jacks, in whichever order they are given: (output, input). None if both go the same way, or
    /// belong to different matrices.
    pub fn pair(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        if self.jacks.get(a)?.board != self.jacks.get(b)?.board { return None }
        match (self.jacks[a].out, self.jacks[b].out) {
            (true, false) => Some((a, b)),
            (false, true) => Some((b, a)),
            _ => None,
        }
    }
    /// Plugs an output into an input, in place of the cable that was there or of the pin in that hole.
    pub fn plug(&self, (output, input, pin): Cable) {
        if self.pair(output, input) != Some((output, input)) { return }
        match self.holes.get(output * self.jacks.len() + input) {
            Some(h) => h.store(pin.min(PINS.len() as u8 - 1), Relaxed),
            None => self.source[input].store(output as u8, Relaxed),
        }
        self.version.fetch_add(1, Release);
    }
    /// Takes out what goes to an input: its cable, or every pin.
    pub fn unplug(&self, input: usize) {
        if self.is_matrix() && input < self.jacks.len() {
            for o in 0..self.jacks.len() { self.pull(o, input) }
        } else if let Some(s) = self.source.get(input) {
            s.store(EMPTY, Relaxed);
        }
        self.version.fetch_add(1, Release);
    }
    pub fn now(&self) -> Plugged {
        Plugged(std::array::from_fn(|i| self.source[i].load(Relaxed)))
    }
    /// Every cable, as (output, input), in the order of the inputs.
    pub fn cables(&self) -> Vec<Cable> {
        let n = self.jacks.len();
        if self.is_matrix() { return self.open.iter().filter_map(|(o, i)| Some((*o as usize, *i as usize, self.pin(*o as usize, *i as usize)?))).collect() }
        let now = self.now();
        (0..n).filter_map(|i| Some((now.source(i)?, i, 0))).collect()
    }
    /// These cables and no others.
    pub fn set(&self, cables: &[Cable]) {
        // so whoever sees a new cable knows that it was loaded, even from half way through
        self.loads.fetch_add(1, Release);
        if self.is_matrix() {
            // once through the holes and once through the pins: two matrices of 60 by 60 have thousands of the one and hundreds of the other
            let n = self.jacks.len();
            let mut wanted = vec![false; self.holes.len()];
            for c in cables { if c.0 < n && c.1 < n { wanted[c.0 * n + c.1] = true } }
            for (h, _) in self.holes.iter().zip(wanted).filter(|h| !h.1) { h.store(EMPTY, Relaxed) }
            cables.iter().for_each(|c| self.plug(*c));
            self.version.fetch_add(1, Release);
            self.loads.fetch_add(1, Release);
            return;
        }
        for i in 0..self.jacks.len() {
            match cables.iter().rev().find(|c| c.1 == i) {
                Some(c) => self.plug(*c),
                None => self.unplug(i),
            }
        }
        self.loads.fetch_add(1, Release);
    }

    /// Reads "output > input", or "output > input red" for a pin, or says what is wrong with it.
    pub fn parse(&self, cable: &str) -> Result<Cable, String> {
        let (whole, mut pin) = (cable, 0);
        let mut cable = cable;
        if self.is_matrix() && let Some((rest, word)) = whole.trim().rsplit_once(' ') && rest.trim_end().rsplit(['>', ' ']).next().is_some_and(|w| !w.is_empty()) {
            pin = PINS.iter().position(|p| *p == word).ok_or_else(|| format!("no pin \"{}\"; there are {}", short(word), PINS.join(", ")))? as u8;
            cable = rest;
        }
        let (a, b) = cable.split_once('>').ok_or_else(|| format!("\"{}\" must be \"output > input\"", short(cable)))?;
        let jack = |id: &str| self.find(id.trim()).ok_or_else(|| format!("no jack \"{}\"", short(id.trim())));
        let (a, b) = (jack(a)?, jack(b)?);
        self.pair(a, b).filter(|p| *p == (a, b)).map(|_| (a, b, pin)).ok_or_else(|| {
            let (a, b) = (self.jacks[a], self.jacks[b]);
            if a.out && !b.out { return format!("{} and {} are on different matrices", a.id, b.id) }
            format!("a cable goes from an output to an input, not from {} to {}", a.id, b.id)
        })
    }
    /// Reads a list as `text` writes it. What is damaged is left out.
    pub fn read(&self, text: &str) -> Vec<Cable> {
        text.split(',').filter_map(|c| self.parse(c).ok()).collect()
    }
    pub fn write(&self, (output, input, pin): Cable) -> String {
        let colour = if pin == 0 { String::new() } else { format!(" {}", PINS[pin as usize]) };
        format!("{} > {}{colour}", self.jacks[output].id, self.jacks[input].id)
    }
    pub fn text(&self) -> String {
        self.cables().into_iter().map(|c| self.write(c)).collect::<Vec<_>>().join(", ")
    }
}

impl crate::mirror::Mirrored for Board {
    fn numbers(&self) -> usize { 1 + if self.is_matrix() { self.holes.len() } else { MAX_JACKS } }
    fn number(&self, i: usize) -> u64 {
        match i { 0 => self.loads() as u64, _ => self.holes.get(i - 1).unwrap_or_else(|| &self.source[i - 1]).load(Relaxed) as u64 }
    }
    fn set_number(&self, i: usize, v: u64) {
        match i {
            0 => self.loads.store(v as u32, Release),
            _ => self.holes.get(i - 1).unwrap_or_else(|| &self.source[i - 1]).store(v as u8, Relaxed),
        }
        self.version.fetch_add(1, Release);
    }
    fn mark(&self) -> Option<u64> { Some(self.version() as u64) }
}

/// So that a message can't be as long as what it is about.
fn short(s: &str) -> String {
    s.chars().take(40).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn jack(id: &'static str, out: bool) -> Jack {
        Jack { id, name: id, out, board: 0 }
    }
    const JACKS: &[Jack] = &[jack("a", true), jack("x", false), jack("b", true), jack("y", false)];

    #[test]
    fn an_input_takes_one_plug_and_an_output_feeds_many() {
        let b = Board::new(JACKS);
        for (from, to) in [(0, 1), (2, 1), (2, 3)] { b.plug((from, to, 0)) }
        assert_eq!(b.cables(), [(2, 1, 0), (2, 3, 0)]);
        assert_eq!((b.now().source(1), b.now().source(3)), (Some(2), Some(2)));
        b.unplug(1);
        assert_eq!(b.text(), "b > y");
        assert_eq!((b.pair(0, 2), b.pair(1, 3), b.pair(0, 9)), (None, None, None));
        b.plug((1, 3, 0));
        b.plug((0, 2, 0));
        b.plug((99, 1, 0));
        b.unplug(99);
        assert_eq!(b.text(), "b > y", "impossible cables change nothing");
    }

    #[test]
    fn text_comes_back_and_damage_is_dropped() {
        let b = Board::new(JACKS);
        b.set(&[(0, 1, 0), (2, 3, 0)]);
        assert_eq!(b.read(&b.text()), [(0, 1, 0), (2, 3, 0)]);
        for (text, left) in [
            ("a>x,b>y", "a > x, b > y"), ("a > nowhere, b>y", "b > y"), ("x > a", ""), ("a > b", ""), ("a >", ""), ("", ""),
            (">,>>>,,a>x>y", ""), ("a>x, b>x", "b > x"), ("\u{0}\u{1F39B}>x, a>x", "a > x"),
        ] {
            b.set(&b.read(text));
            assert_eq!(b.text(), left, "from {text:?}");
        }
        assert!(b.parse(&"z".repeat(9999)).unwrap_err().len() < 100);
        assert!(Board::new(&[]).read("a>x").is_empty());
    }

    #[test]
    fn a_matrix_takes_a_pin_in_every_hole() {
        let b = Board::matrix(JACKS);
        b.plug((0, 1, 0));
        b.plug((2, 1, 1));
        b.plug((2, 3, 2));
        assert_eq!(b.text(), "a > x, b > x red, b > y green");
        assert_eq!(b.read(&b.text()), b.cables());
        b.plug((2, 1, 2));
        assert_eq!((b.pin(2, 1), b.pin(0, 3)), (Some(2), None), "another pin takes its place");
        b.pull(2, 1);
        assert_eq!(b.text(), "a > x, b > y green");
        b.plug((2, 1, 1));
        b.unplug(1);
        assert_eq!(b.text(), "b > y green", "an input lets all its pins go");
        let was = (b.version(), b.loads());
        b.set(&[(0, 1, 1), (0, 3, 0)]);
        assert_eq!(b.text(), "a > x red, a > y");
        assert!(b.version() != was.0 && b.loads() == was.1 + 2);
        b.plug((1, 3, 0));
        b.plug((0, 2, 0));
        b.plug((99, 1, 0));
        b.pull(99, 1);
        assert_eq!(b.text(), "a > x red, a > y", "impossible pins change nothing");
        for (text, left) in [("a>x red,b>y", "a > x red, b > y"), ("a > x blue, b>y", "b > y"), ("a > red", ""), ("a >", ""), ("a>x a>x", ""), ("a > x  red", "a > x red")] {
            b.set(&b.read(text));
            assert_eq!(b.text(), left, "from {text:?}");
        }
    }

    #[test]
    fn a_pin_stays_within_its_matrix() {
        static TWO: [Jack; 6] = [Jack::out("a", "A"), Jack::input("x", "X"), Jack::out2("b", "B"), Jack::input2("y", "Y"), Jack::out("c", "C"), Jack::input2("z", "Z")];
        let b = Board::matrix(&TWO);
        assert_eq!((b.hole(1, 0), b.hole(2, 0), b.hole(0, 1)), (Some((4, 1)), None, None), "the first is what `hole` means");
        assert_eq!((b.side(1, true).collect::<Vec<_>>(), b.side(1, false).collect::<Vec<_>>()), (vec![2], vec![3, 5]));
        b.set(&b.read("a > x, a > y, b > z red, b > x"));
        assert_eq!(b.text(), "a > x, b > z red");
        b.plug((0, 3, 0));
        assert_eq!(b.text(), "a > x, b > z red");
        assert_eq!(b.parse("a > y").unwrap_err(), "a and y are on different matrices");
        assert_eq!(b.parse("x > a").unwrap_err(), "a cable goes from an output to an input, not from x to a");
    }

    #[test]
    fn a_matrix_can_have_far_more_holes_than_a_panel_has_jacks() {
        // two of 60 by 60, as on the largest synths of the kind
        const MANY: [Jack; 240] = {
            let mut all = [jack("", false); 240];
            let mut i = 0;
            while i < 240 {
                all[i].out = i % 2 == 0;
                i += 1;
            }
            all
        };
        static ALL: [Jack; 240] = MANY;
        let b = Board::matrix(&ALL);
        b.plug((238, 239, 1));
        assert_eq!(b.cables(), [(238, 239, 1)]);
    }
}
