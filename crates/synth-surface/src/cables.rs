//! Patch cables: for each input jack, which output is plugged into it, or none. One atomic byte each, so the audio thread
//! never waits and no cable is ever half there. notes/cables.md has the design.

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// A socket on a panel.
#[derive(Clone, Copy, Debug)]
pub struct Jack {
    /// Its name in saved projects, patches and scripts. Never changes.
    pub id: &'static str,
    /// For people: "MG triangle".
    pub name: &'static str,
    /// An output; otherwise an input.
    pub out: bool,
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

/// A synth's jacks and the cables between them. Synths without jacks have an empty one.
pub struct Board {
    jacks: &'static [Jack],
    source: [AtomicU8; MAX_JACKS],
}

impl Board {
    pub fn new(jacks: &'static [Jack]) -> Self {
        assert!(jacks.len() <= MAX_JACKS);
        Self { jacks, source: std::array::from_fn(|_| AtomicU8::new(EMPTY)) }
    }
    pub fn jacks(&self) -> &'static [Jack] {
        self.jacks
    }
    pub fn find(&self, id: &str) -> Option<usize> {
        self.jacks.iter().position(|j| j.id == id)
    }
    /// The cable between two jacks, in whichever order they are given: (output, input). None if both go the same way.
    pub fn pair(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        match (self.jacks.get(a)?.out, self.jacks.get(b)?.out) {
            (true, false) => Some((a, b)),
            (false, true) => Some((b, a)),
            _ => None,
        }
    }
    /// Plugs an output into an input, in place of what was there.
    pub fn plug(&self, (output, input): (usize, usize)) {
        if self.pair(output, input) == Some((output, input)) { self.source[input].store(output as u8, Relaxed) }
    }
    pub fn unplug(&self, input: usize) {
        if let Some(s) = self.source.get(input) { s.store(EMPTY, Relaxed) }
    }
    pub fn now(&self) -> Plugged {
        Plugged(std::array::from_fn(|i| self.source[i].load(Relaxed)))
    }
    /// Every cable, as (output, input), in the order of the inputs.
    pub fn cables(&self) -> Vec<(usize, usize)> {
        let now = self.now();
        (0..self.jacks.len()).filter_map(|i| Some((now.source(i)?, i))).collect()
    }
    /// These cables and no others.
    pub fn set(&self, cables: &[(usize, usize)]) {
        for i in 0..self.jacks.len() {
            match cables.iter().rev().find(|c| c.1 == i) {
                Some(c) => self.plug(*c),
                None => self.unplug(i),
            }
        }
    }

    /// Reads "output > input", or says what is wrong with it.
    pub fn parse(&self, cable: &str) -> Result<(usize, usize), String> {
        let (a, b) = cable.split_once('>').ok_or_else(|| format!("\"{}\" must be \"output > input\"", short(cable)))?;
        let jack = |id: &str| self.find(id.trim()).ok_or_else(|| format!("no jack \"{}\"", short(id.trim())));
        let (a, b) = (jack(a)?, jack(b)?);
        self.pair(a, b).filter(|p| *p == (a, b)).ok_or_else(|| format!("a cable goes from an output to an input, not from {} to {}", self.jacks[a].id, self.jacks[b].id))
    }
    /// Reads a list as `text` writes it. What is damaged is left out.
    pub fn read(&self, text: &str) -> Vec<(usize, usize)> {
        text.split(',').filter_map(|c| self.parse(c).ok()).collect()
    }
    pub fn write(&self, (output, input): (usize, usize)) -> String {
        format!("{} > {}", self.jacks[output].id, self.jacks[input].id)
    }
    pub fn text(&self) -> String {
        self.cables().into_iter().map(|c| self.write(c)).collect::<Vec<_>>().join(", ")
    }
}

/// So that a message can't be as long as what it is about.
fn short(s: &str) -> String {
    s.chars().take(40).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn jack(id: &'static str, out: bool) -> Jack {
        Jack { id, name: id, out }
    }
    const JACKS: &[Jack] = &[jack("a", true), jack("x", false), jack("b", true), jack("y", false)];

    #[test]
    fn an_input_takes_one_plug_and_an_output_feeds_many() {
        let b = Board::new(JACKS);
        for (from, to) in [(0, 1), (2, 1), (2, 3)] { b.plug(b.pair(to, from).unwrap()) }
        assert_eq!(b.cables(), [(2, 1), (2, 3)]);
        assert_eq!((b.now().source(1), b.now().source(3)), (Some(2), Some(2)));
        b.unplug(1);
        assert_eq!(b.text(), "b > y");
        assert_eq!((b.pair(0, 2), b.pair(1, 3), b.pair(0, 9)), (None, None, None));
        b.plug((1, 3));
        b.plug((0, 2));
        b.plug((99, 1));
        b.unplug(99);
        assert_eq!(b.text(), "b > y", "impossible cables change nothing");
    }

    #[test]
    fn text_comes_back_and_damage_is_dropped() {
        let b = Board::new(JACKS);
        b.set(&[(0, 1), (2, 3)]);
        assert_eq!(b.read(&b.text()), [(0, 1), (2, 3)]);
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
}
