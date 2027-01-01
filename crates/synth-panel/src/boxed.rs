//! What the `boxed` look reaches that is not a parameter's own control: a voice's name plays it, and the drawer has the programs, of which CLEAR empties the one that is written.

use super::*;
use crate::draw::boxed::place;
use crate::grid::{Desk, Part};

/// Where the synth keeps its rhythms and programs: parameters by their numbers.
pub struct Boxed {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// Which of the seventeen buttons is in, and, one more than its number, which is in with it; and which of the two versions plays.
    pub rhythm: usize,
    pub and: usize,
    pub version: usize,
    /// Which program plays instead, from 1, or none; and which one the drawer has.
    pub program: usize,
    pub write: usize,
    /// The first parameter of each program: four times an instrument and its six rows of sixteen clocks.
    pub first: [usize; 4],
    /// The voices by name, and the key that plays each.
    pub pads: &'static [(&'static str, u8)],
}
impl PartialEq for Boxed {
    fn eq(&self, o: &Self) -> bool { std::ptr::eq(self, o) }
}
const TRACKS: usize = 4;
const ROWS: usize = 6;
impl Boxed {
    /// The drawer's first clock, and how wide one is.
    pub const CELLS: (f32, f32) = (196.0, 10.0);
    pub(crate) fn part(&self, ps: &[P1]) -> usize { (ps[self.write].plain() as usize).min(3) }
    /// For the display while CLEAR waits.
    pub(crate) fn status(&self, desk: &Desk, ps: &[P1]) -> Option<String> {
        desk.sure.then(|| format!("Press CLEAR again to empty program {}", ["I", "II", "III", "IV"][self.part(ps)]))
    }
}
pub fn at(p: Pos2, b: &Boxed, tall: bool) -> Option<Part> {
    let drawer = [Part::Clear].into_iter().filter(|_| tall);
    (0..b.pads.len() as u8).map(Part::Name).chain([Part::Drawer]).chain(drawer).find(|k| place(*k).contains(p))
}
pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, b: &Boxed, ps: &[P1], l: &Layout, desk: &mut Desk, part: Part) {
    let sure = std::mem::take(&mut desk.sure);
    match part {
        Part::Clear if sure => for track in 0..TRACKS {
            for row in 1..=ROWS {
                let p = &ps[b.first[b.part(ps)] + track * (1 + ROWS) + row];
                if p.value() != 0.0 { p.set_once(s, 0.0) }
            }
        },
        Part::Clear => desk.sure = true,
        Part::Drawer => ed.turn_drawer(l),
        Part::Name(n) => if let Some((_, key)) = b.pads.get(n as usize) { ed.surface.panel_note.store(*key, Relaxed) },
        _ => {}
    }
}
