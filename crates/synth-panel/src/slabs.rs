//! What the `slabs` look reaches that is not a parameter's own control: a voice's name plays it.

use super::*;
use crate::draw::slabs::place;
use crate::grid::Part;

/// Where the synth keeps its rhythms: parameters by their numbers.
pub struct Slabs {
    /// Which of the ten keys is down, and, one more than its number, which is down with it; and which of the two rows of names counts.
    pub key: usize,
    pub and: usize,
    pub lower: usize,
    /// The rhythms' names, the upper row first.
    pub names: [&'static str; 20],
    /// The voices by name, and the key that plays each.
    pub pads: &'static [(&'static str, u8)],
}
impl PartialEq for Slabs {
    fn eq(&self, o: &Self) -> bool { std::ptr::eq(self, o) }
}
pub fn at(p: Pos2, b: &Slabs) -> Option<Part> { (0..b.pads.len() as u8).map(Part::Name).find(|k| place(*k).contains(p)) }
pub(super) fn press<P: Params>(ed: &Editor<P>, b: &Slabs, part: Part) {
    if let Part::Name(n) = part && let Some((_, key)) = b.pads.get(n as usize) { ed.surface.panel_note.store(*key, Relaxed) }
}
