//! What the buttons of the `machines` look do: play a drum and choose its row, write that
//! row's steps with the sixteen lamps along the front, and find a patch by its number. The drawer has every row of the pattern at once.

use super::*;
use crate::draw::machines::place;
use crate::grid::{STEPS, flipped};

/// The rows of a pattern at most: the accents, and eighteen drums.
pub const ROWS: usize = 19;

/// Which of the two cases, and with it where the buttons are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Case {
    /// A black one, with a fader and two trimmers for each voice card over columns of three buttons, and a keypad.
    Cards,
    /// A brown one, with a mixer at the right. Its buttons are eight in a row and seven below them, and then the eight that take the upper row's place
    /// while PERC is on.
    Mixer,
}
/// Where the synth keeps its pattern: parameters by their numbers.
pub struct Machine {
    pub case: Case,
    /// The panel's height with its drawer open.
    pub open: u32,
    /// The first row of each of the three patterns. A row is a parameter whose bit 0 is step 1; the first is the accents'.
    pub parts: [usize; 3],
    pub part_names: [&'static str; 3],
    /// Which of them is written, and how many steps play from 1.
    pub write: usize,
    pub last: usize,
    /// The rows' names.
    pub rows: &'static [&'static str],
    /// The key that plays each row, but for the accents'.
    pub keys: &'static [u8],
    /// In the case's order.
    pub drums: &'static [Drum],
}
impl PartialEq for Machine {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
/// A button that plays a drum.
pub struct Drum {
    pub name: &'static str,
    pub key: u8,
    /// How hard, of 127.
    pub hard: u8,
    /// Its row in the pattern.
    pub row: u8,
}
/// The buttons in the brown case's upper row, and in both its rows without PERC.
pub(crate) const UPPER: usize = 8;
pub(crate) const PADS: usize = 15;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Clear,
    Drawer,
    Back,
    On,
    Perc,
    Digit(u8),
    Step(u8),
    /// A place for a button; which drum it plays can depend on PERC.
    Drum(u8),
    Row(u8),
}
impl Part {
    fn all() -> impl Iterator<Item = Part> {
        [Part::Clear, Part::Drawer, Part::Back, Part::On, Part::Perc].into_iter().chain((0..10).map(Part::Digit)).chain((0..STEPS as u8).map(Part::Step))
            .chain((0..30).map(Part::Drum)).chain((0..ROWS as u8).map(Part::Row))
    }
    pub fn number(self) -> u32 {
        Self::all().position(|p| p == self).unwrap_or(0) as u32
    }
    fn drawn(self) -> bool {
        matches!(self, Part::Clear | Part::Row(_))
    }
}
/// `tall`: with the drawer open.
pub fn at(p: Pos2, m: &Machine, tall: bool) -> Option<Part> {
    Part::all().find(|k| (tall || !k.drawn()) && place(*k, m).is_some_and(|r| r.contains(p)))
}

/// What a window remembers of the buttons.
pub struct Desk {
    /// The row that is chosen.
    pub row: usize,
    /// CLEAR was pressed; once more clears.
    pub sure: bool,
    /// The first digit of a patch's number.
    pub typed: Option<u8>,
    pub perc: bool,
}
impl Default for Desk {
    fn default() -> Self {
        Self { row: 1, sure: false, typed: None, perc: false }
    }
}
impl Desk {
    pub(crate) fn digest(&self) -> u32 {
        self.row as u32 | (self.sure as u32) << 8 | (self.perc as u32) << 9 | self.typed.map_or(0xff, u32::from) << 16
    }
    /// Another button ends what was begun.
    pub(crate) fn pressed(&mut self, part: Option<Part>) {
        if part != Some(Part::Clear) { self.sure = false }
        if !matches!(part, Some(Part::Digit(_))) { self.typed = None }
    }
}

impl Machine {
    pub(crate) fn part(&self, ps: &[P1]) -> usize {
        (ps[self.write].plain() as usize).min(2)
    }
    /// The parameter of this row of the pattern that is written.
    fn row<'a>(&self, ps: &'a [P1], row: usize) -> &'a P1 {
        &ps[self.parts[self.part(ps)] + row]
    }
    pub(crate) fn len(&self, ps: &[P1]) -> usize {
        (ps[self.last].plain() as usize).clamp(1, STEPS)
    }
    pub(crate) fn has(&self, ps: &[P1], row: usize, step: usize) -> bool {
        self.row(ps, row).plain() as u32 >> step & 1 == 1
    }
    /// The drum under a button.
    pub(crate) fn drum(&self, n: usize, desk: &Desk) -> Option<&Drum> {
        self.under(n, desk.perc)
    }
    pub(crate) fn under(&self, n: usize, perc: bool) -> Option<&Drum> {
        self.drums.get(if self.case == Case::Mixer && perc && n < UPPER { PADS + n } else { n })
    }
    /// For the display while a button waits for the next.
    pub(crate) fn status(&self, desk: &Desk, ps: &[P1]) -> Option<String> {
        match desk.typed {
            Some(d) => Some(format!("PATCH {d}_")),
            None => desk.sure.then(|| format!("CLEAR {}? PRESS AGAIN", self.part_names[self.part(ps)].to_uppercase())),
        }
    }
}

pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, m: &Machine, ps: &[P1], l: &Layout, desk: &mut Desk, part: Part) {
    let play = |key: u8, hard: u8| {
        ed.surface.panel_hard.store((hard as f32 / 127.0).to_bits(), Relaxed);
        ed.surface.panel_note.store(key, Relaxed);
    };
    match part {
        Part::Clear if desk.sure => {
            desk.sure = false;
            for row in 0..m.rows.len() {
                let p = m.row(ps, row);
                if p.value() != 0.0 { p.set_once(s, 0.0) }
            }
        }
        Part::Clear => desk.sure = true,
        Part::Drawer => ed.turn_drawer(l),
        Part::Back => step_preset(s, ed, ps, -1, None),
        Part::On => step_preset(s, ed, ps, 1, None),
        Part::Perc => desk.perc = !desk.perc,
        Part::Digit(d) => match desk.typed.take() {
            Some(tens) => if let Some(p) = ed.library.all().get(10 * tens as usize + d as usize) { choose(s, ed, ps, p, None) },
            None => desk.typed = Some(d),
        },
        Part::Step(n) => {
            let p = m.row(ps, desk.row);
            p.set_once(s, flipped(p.value(), n as usize));
        }
        Part::Drum(n) => if let Some(d) = m.drum(n as usize, desk) {
            play(d.key, d.hard);
            desk.row = d.row as usize;
        },
        Part::Row(n) => {
            desk.row = n as usize;
            if let Some(k) = desk.row.checked_sub(1) { play(m.keys[k], 100) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_do_not_overlap_and_are_found() {
        for (case, rows) in [(Case::Cards, 19), (Case::Mixer, 17)] {
            let m = Machine { case, open: 1072, parts: [0; 3], part_names: [""; 3], write: 0, last: 0, rows: &[""; 19][..rows], keys: &[], drums: &[] };
            let all: Vec<(Part, Rect)> = Part::all().filter_map(|p| Some((p, place(p, &m)?))).collect();
            assert_eq!(all.iter().filter(|(p, _)| matches!(p, Part::Row(_))).count(), rows);
            assert!(all.len() > 50);
            for (i, (a, r)) in all.iter().enumerate() {
                assert_eq!(at(r.center(), &m, true), Some(*a));
                assert_eq!(at(r.center(), &m, false), (!a.drawn()).then_some(*a));
                for (b, o) in &all[..i] { assert!(!r.shrink(0.1).intersects(o.shrink(0.1)), "{a:?} {b:?}") }
            }
        }
        let numbers: Vec<u32> = Part::all().map(Part::number).collect();
        assert!(numbers.iter().enumerate().all(|(i, n)| i as u32 == *n));
    }

    #[test]
    fn a_number_and_a_question_end_with_the_next_other_button() {
        let mut d = Desk { sure: true, typed: Some(1), ..Desk::default() };
        d.pressed(Some(Part::Digit(3)));
        assert_eq!((d.sure, d.typed), (false, Some(1)));
        d.sure = true;
        d.pressed(Some(Part::Clear));
        assert_eq!((d.sure, d.typed), (true, None));
        d.pressed(None);
        assert!(!d.sure);
    }
}
