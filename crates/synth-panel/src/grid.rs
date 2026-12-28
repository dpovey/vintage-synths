//! How the buttons of the `gridded` look write a drum pattern: an instrument is chosen, with the knob, a label around it or the name under its
//! column, and the sixteen buttons then put its strokes in and take them out, in whichever of the three patterns the WRITE switch has.
//! The drawer has all twelve rows of that pattern at once.

use super::*;
use crate::draw::gridded::place;

/// Where the synth keeps its patterns: parameters by their numbers.
pub struct Grid {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// The first row of each of the three patterns. A row is a parameter whose bit 0 is step 1; the first is the accents'.
    pub parts: [usize; 3],
    pub part_names: [&'static str; 3],
    /// Which of them is written, how many steps play from 1, and how a step counts.
    pub write: usize,
    pub last: usize,
    pub scale: usize,
    /// Which of the first two plays: one, both in turn, or the other.
    pub vary: usize,
    /// The rows' names, short and in full. Capitals of the latter are printed larger.
    pub names: [(&'static str, &'static str); ROWS],
    /// The key that plays each row, but for the accents'. The second is for when this parameter is on.
    pub keys: [(u8, Option<(usize, u8)>); ROWS - 1],
}
impl PartialEq for Grid {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
pub const ROWS: usize = 12;
pub const STEPS: usize = 16;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Clear,
    Drawer,
    /// The knob that chooses an instrument: its left half goes back, its right half on.
    Back,
    On,
    Step(u8),
    /// An instrument by its label around that knob, by its name under its column, or by the one beside its row in the drawer.
    Label(u8),
    Name(u8),
    Row(u8),
}
impl Part {
    // the labels before the knob they stand around
    fn all() -> impl Iterator<Item = Part> {
        [Part::Clear, Part::Drawer].into_iter().chain((0..STEPS as u8).map(Part::Step))
            .chain((0..ROWS as u8).flat_map(|i| [Part::Label(i), Part::Name(i), Part::Row(i)])).chain([Part::Back, Part::On])
    }
    pub fn number(self) -> u32 {
        Self::all().position(|p| p == self).unwrap_or(0) as u32
    }
}
/// `tall`: with the drawer open.
pub fn at(p: Pos2, tall: bool) -> Option<Part> {
    Part::all().find(|k| (tall || !matches!(k, Part::Row(_))) && place(*k).contains(p))
}

/// What a window remembers of the writing.
pub struct Desk {
    /// The instrument that is chosen.
    pub row: usize,
    /// PATTERN CLEAR was pressed; once more clears.
    pub sure: bool,
}
impl Default for Desk {
    fn default() -> Self {
        Self { row: 1, sure: false }
    }
}

impl Grid {
    fn step_of(&self, ps: &[P1], i: usize) -> usize {
        ps[i].plain() as usize
    }
    pub(crate) fn part(&self, ps: &[P1]) -> usize {
        self.step_of(ps, self.write).min(2)
    }
    /// The parameter of this row of the pattern that is written.
    pub(crate) fn row<'a>(&self, ps: &'a [P1], row: usize) -> &'a P1 {
        &ps[self.parts[self.part(ps)] + row]
    }
    pub(crate) fn len(&self, ps: &[P1]) -> usize {
        self.step_of(ps, self.last).clamp(1, STEPS)
    }
    pub(crate) fn has(&self, ps: &[P1], row: usize, step: usize) -> bool {
        self.row(ps, row).plain() as u32 >> step & 1 == 1
    }
    fn key(&self, ps: &[P1], row: usize) -> Option<u8> {
        let (key, other) = self.keys[row.checked_sub(1)?];
        Some(other.filter(|(i, _)| ps[*i].value() > 0.5).map_or(key, |(_, k)| k))
    }
    /// For the display while PATTERN CLEAR waits.
    pub(crate) fn status(&self, desk: &Desk, ps: &[P1]) -> Option<String> {
        desk.sure.then(|| format!("Press CLEAR again to empty {}", self.part_names[self.part(ps)]))
    }
}

/// A row's value with one of its steps the other way.
pub(crate) fn flipped(value: f32, step: usize) -> f32 {
    const ALL: f32 = ((1u32 << STEPS) - 1) as f32;
    ((value * ALL).round() as u32 ^ 1 << step) as f32 / ALL
}

pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, g: &Grid, ps: &[P1], l: &Layout, desk: &mut Desk, part: Part) {
    let sure = std::mem::take(&mut desk.sure);
    match part {
        Part::Clear if sure => for row in 0..ROWS {
            let p = g.row(ps, row);
            if p.value() != 0.0 { p.set_once(s, 0.0) }
        },
        Part::Clear => desk.sure = true,
        Part::Drawer => ed.turn_drawer(l),
        Part::Back => desk.row = (desk.row + ROWS - 1) % ROWS,
        Part::On => desk.row = (desk.row + 1) % ROWS,
        Part::Step(n) => {
            let p = g.row(ps, desk.row);
            p.set_once(s, flipped(p.value(), n as usize));
        }
        Part::Label(n) => desk.row = n as usize,
        Part::Name(n) | Part::Row(n) => {
            desk.row = n as usize;
            if let Some(k) = g.key(ps, desk.row) { ed.surface.panel_note.store(k, Relaxed) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_do_not_overlap_and_are_found() {
        let all: Vec<Part> = Part::all().collect();
        for (i, a) in all.iter().enumerate() {
            assert_eq!((at(place(*a).center(), true), a.number()), (Some(*a), i as u32));
            for b in &all[..i] { assert!(!place(*a).shrink(0.1).intersects(place(*b).shrink(0.1)), "{a:?} {b:?}") }
        }
        assert_eq!(at(place(Part::Row(3)).center(), false), None);
    }

    #[test]
    fn a_step_goes_in_and_out_of_its_row_alone() {
        for row in [0u32, 1, 0x8000, 0xffff, 0x5a5a] {
            for step in 0..STEPS {
                let v = flipped(row as f32 / 65535.0, step);
                assert_eq!((v * 65535.0).round() as u32, row ^ 1 << step);
                assert_eq!((flipped(v, step) * 65535.0).round() as u32, row);
            }
        }
    }
}
