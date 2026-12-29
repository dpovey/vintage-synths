//! What the buttons of the `buttoned` look reach that is not a parameter's own control: a drum's name plays it, and the drawer has the steps of
//! three patterns of one's own, which CLEAR empties one at a time.

use super::*;
use crate::draw::buttoned::place;
use crate::grid::{Desk, Part};

/// Where the synth keeps its rhythms and patterns: parameters by their numbers.
pub struct Buttons {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// Which of the sixteen buttons is in, and which of the three coloured ones; what is printed for both; and whether that button has congas.
    pub rhythm: usize,
    pub variation: usize,
    pub names: fn(usize, usize) -> &'static str,
    pub congas: fn(usize) -> bool,
    /// On while the steps play instead of a rhythm; and 0 if the button decides about toms and congas, 1 for toms and 2 for congas.
    pub plays: usize,
    pub skins: usize,
    /// The first row of each of the three patterns. A row is a parameter whose bit 0 is step 1; the first is the accents'.
    pub parts: [usize; 3],
    pub part_names: [&'static str; 3],
    /// Which of them is written, and how many steps play from 1.
    pub write: usize,
    pub last: usize,
    pub rows: [&'static str; ROWS],
    /// The keys that play each row, but for the accents'. The second is the tom circuits' as congas.
    pub keys: [(u8, u8); ROWS - 1],
}
impl PartialEq for Buttons {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
pub const ROWS: usize = 11;

/// They are `Part`s of the `gridded` look: the drum's name on the lid is a `Name`, and the one beside its steps a `Row`.
fn all() -> impl Iterator<Item = Part> {
    [Part::Clear, Part::Drawer].into_iter().chain((0..ROWS as u8).flat_map(|i| [Part::Name(i), Part::Row(i)])).filter(|p| *p != Part::Name(0))
}
/// `tall`: with the drawer open.
pub fn at(p: Pos2, tall: bool) -> Option<Part> {
    all().find(|k| (tall || matches!(k, Part::Name(_) | Part::Drawer)) && place(*k).contains(p))
}

impl Buttons {
    pub(crate) fn part(&self, ps: &[P1]) -> usize {
        (ps[self.write].plain() as usize).min(2)
    }
    /// The parameter of this row of the pattern that is written.
    pub(crate) fn row<'a>(&self, ps: &'a [P1], row: usize) -> &'a P1 {
        &ps[self.parts[self.part(ps)] + row]
    }
    pub(crate) fn len(&self, ps: &[P1]) -> usize {
        (ps[self.last].plain() as usize).clamp(1, crate::grid::STEPS)
    }
    pub(crate) fn congas(&self, ps: &[P1]) -> bool {
        match ps[self.skins].plain() as u8 {
            0 => ps[self.plays].value() < 0.5 && (self.congas)((ps[self.rhythm].plain() as usize).min(15)),
            n => n == 2,
        }
    }
    fn key(&self, ps: &[P1], row: usize) -> Option<u8> {
        let (tom, conga) = self.keys[row.checked_sub(1)?];
        Some(if self.congas(ps) { conga } else { tom })
    }
    /// For the display while CLEAR waits.
    pub(crate) fn status(&self, desk: &Desk, ps: &[P1]) -> Option<String> {
        desk.sure.then(|| format!("Press CLEAR again to empty {}", self.part_names[self.part(ps)]))
    }
}

pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, b: &Buttons, ps: &[P1], l: &Layout, desk: &mut Desk, part: Part) {
    let sure = std::mem::take(&mut desk.sure);
    match part {
        Part::Clear if sure => for row in 0..ROWS {
            let p = b.row(ps, row);
            if p.value() != 0.0 { p.set_once(s, 0.0) }
        },
        Part::Clear => desk.sure = true,
        Part::Drawer => ed.turn_drawer(l),
        Part::Name(n) | Part::Row(n) => if let Some(k) = b.key(ps, n as usize) { ed.surface.panel_note.store(k, Relaxed) },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_do_not_overlap_and_are_found() {
        let all: Vec<Part> = all().collect();
        for (i, a) in all.iter().enumerate() {
            assert_eq!(at(place(*a).center(), true), Some(*a));
            for b in &all[..i] { assert!(!place(*a).shrink(0.1).intersects(place(*b).shrink(0.1)), "{a:?} {b:?}") }
        }
        assert_eq!(at(place(Part::Row(3)).center(), false), None);
    }
}
