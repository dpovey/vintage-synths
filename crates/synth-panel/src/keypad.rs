//! How the display and the keys of the `keyed` look work. Five pages of numbers share a display of two lines; the arrows move a cursor over
//! the numbers of a page, and the digits set the one it is on. The knobs show one of two groups of settings at a time.

use super::*;
use crate::draw::keyed::place;

/// What a synth puts on the display and the keys.
pub struct Keypad {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// The switch that says which group the panel shows, and the one that runs the arpeggiator.
    pub group: usize,
    pub run: usize,
    /// How many parameters a group has. The first group's come first of all, then the second's.
    pub each: usize,
    /// In the order of the keys that open them.
    pub pages: [Page; 5],
    /// The field of the first page to which KEYB. goes, and the one for DATAT.
    pub keyboard: usize,
    pub transfer: usize,
    /// Printed on the panel, a line at a time.
    pub legends: &'static [Legend],
}
/// Its left edge, the middle of its title, the title and the lines.
pub struct Legend(pub f32, pub f32, pub &'static str, pub &'static [&'static str]);

impl PartialEq for Keypad {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
pub struct Page {
    /// 40 characters each, with room for the fields.
    pub lines: [&'static str; 2],
    pub fields: &'static [Field],
}
/// Its line, its first character, how many it has, and what is in it.
pub struct Field(pub usize, pub usize, pub usize, pub Shows);
#[derive(Clone, Copy)]
pub enum Shows {
    /// The preset's place in the list.
    Program,
    Param(usize),
    /// A parameter of the group on the panel, counted from the group's first.
    Grouped(usize),
    /// A choice, with the number that stands for each step.
    Code(usize, &'static [u8]),
    /// 4 copies group A's settings to B, and 5 B's to A.
    Transfer,
}
const COLUMNS: usize = 40;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Digit(u8),
    Left,
    Right,
    Page(u8),
    Group,
    Transfer,
    Keyboard,
    Drawer,
    Run,
}
impl Part {
    pub fn all() -> impl Iterator<Item = Part> {
        (0..10).map(Part::Digit).chain([Part::Left, Part::Right]).chain((0..5).map(Part::Page))
            .chain([Part::Group, Part::Transfer, Part::Keyboard, Part::Drawer, Part::Run])
    }
    pub fn number(self) -> u32 {
        Self::all().position(|p| p == self).unwrap_or(0) as u32
    }
}
pub fn at(p: Pos2) -> Option<Part> {
    Part::all().find(|k| place(*k).contains(p))
}

/// What a window remembers of the display.
#[derive(Default)]
pub struct Desk {
    pub page: usize,
    field: usize,
    /// Digits that have been typed into the field, until the cursor moves on or its number changes some other way.
    typed: Option<u32>,
    /// Once they have set the field: the number it had before, which it may show a little longer, and then the new one.
    set_from: Option<u32>,
}

/// What typed digits lead to: what stays typed, and the value to set, if it is one that `fits`, which also hears whether it has more than one
/// digit. Of too many digits the last count.
fn typing(typed: Option<u32>, digit: u8, width: usize, fits: impl Fn(u32, bool) -> bool) -> (u32, Option<u32>) {
    let all = (typed.unwrap_or(0) * 10 + digit as u32) % 10u32.pow(width as u32);
    if fits(all, typed.is_some()) { return (all, Some(all)) }
    // the start of a longer number, or a fresh one
    if (all as usize) < 10usize.pow(width as u32 - 1) { return (all, None) }
    (digit as u32, fits(digit as u32, false).then_some(digit as u32))
}

impl Keypad {
    fn index(&self, group: usize, shows: Shows) -> Option<usize> {
        match shows {
            Shows::Param(i) | Shows::Code(i, _) => Some(i),
            Shows::Grouped(i) => Some(group * self.each + i),
            _ => None,
        }
    }
    pub(crate) fn shown_group(&self, ps: &[P1]) -> usize {
        ps[self.group].plain() as usize
    }
    fn number(&self, shows: Shows, ps: &[P1], program: usize) -> u32 {
        let value = self.index(self.shown_group(ps), shows).map_or(0, |i| ps[i].plain().round() as u32);
        match shows {
            Shows::Program => program as u32,
            Shows::Transfer => 0,
            Shows::Code(_, codes) => codes.get(value as usize).copied().unwrap_or(0) as u32,
            _ => value,
        }
    }
    /// Call it before the display is drawn: a number that has changed since it was typed is not what was typed any more.
    pub(crate) fn refresh(&self, desk: &mut Desk, ps: &[P1]) {
        let fields = self.pages[desk.page].fields;
        desk.follow(self.number(fields[desk.field.min(fields.len() - 1)].3, ps, 0));
    }
    /// The display's two lines, and where the cursor is: line, first character, characters.
    pub(crate) fn display(&self, desk: &Desk, ps: &[P1], library: &Library, preset: &str) -> ([String; 2], (usize, usize, usize)) {
        let program = library.all().iter().position(|p| p.name == preset).unwrap_or(0);
        let page = &self.pages[desk.page];
        let mut lines = page.lines.map(|l| format!("{l:<COLUMNS$}").replace('@', ["A", "B"][self.shown_group(ps).min(1)]).chars().collect::<Vec<_>>());
        for (n, Field(row, column, width, shows)) in page.fields.iter().enumerate() {
            let value = desk.typed.filter(|_| n == desk.field).unwrap_or_else(|| self.number(*shows, ps, program));
            for (k, c) in format!("{value:>width$}").chars().take(*width).enumerate() { lines[*row][column + k] = c }
        }
        let f = &page.fields[desk.field.min(page.fields.len() - 1)];
        (lines.map(|l| l.into_iter().collect()), (f.0, f.1, f.2))
    }
}
impl Desk {
    pub(crate) fn digest(&self) -> u32 {
        self.page as u32 + 8 * self.field as u32 + 512 * self.typed.map_or(0, |t| t + 1)
    }
    fn go(&mut self, page: usize, field: usize) {
        (self.page, self.field, self.typed, self.set_from) = (page, field, None, None);
    }
    /// `number`: what the field has now. The host passes a change on with a delay.
    fn follow(&mut self, number: u32) {
        let (Some(typed), Some(was)) = (self.typed, self.set_from) else { return };
        if number == typed { self.set_from = Some(typed) } else if number != was { (self.typed, self.set_from) = (None, None) }
    }
}

fn put(s: &ParamSetter, p: &P1, to: f32) {
    let v = unsafe { p.ptr.preview_normalized(to) };
    if p.snap(v) != p.value() { p.set_once(s, v) }
}

pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, k: &Keypad, ps: &[P1], l: &Layout, desk: &mut Desk, part: Part) {
    let flip = |i: usize| put(s, &ps[i], 1.0 - ps[i].plain().round());
    let fields = k.pages[desk.page].fields;
    match part {
        Part::Left => desk.go(desk.page, (desk.field + fields.len() - 1) % fields.len()),
        Part::Right => desk.go(desk.page, (desk.field + 1) % fields.len()),
        Part::Page(n) => desk.go(n as usize, 0),
        Part::Keyboard => desk.go(0, k.keyboard),
        Part::Transfer => desk.go(0, k.transfer),
        Part::Group => {
            desk.go(desk.page, desk.field);
            flip(k.group);
        }
        Part::Run => flip(k.run),
        Part::Drawer => ed.turn_drawer(l),
        Part::Digit(d) => {
            let Field(_, _, width, shows) = fields[desk.field.min(fields.len() - 1)];
            let presets = ed.library.all();
            let param = k.index(k.shown_group(ps), shows);
            let range = param.map(|i| (ps[i].plain_of(0.0).round() as u32, ps[i].plain_of(1.0).round() as u32));
            let (typed, set) = typing(desk.typed, d, width, |n, more| match shows {
                // a program has two digits, and its first is not one yet
                Shows::Program => more && (n as usize) < presets.len(),
                Shows::Transfer => matches!(n, 4 | 5),
                Shows::Code(_, codes) => codes.iter().any(|c| *c as u32 == n),
                _ => range.is_some_and(|r| (r.0..=r.1).contains(&n)),
            });
            desk.typed = Some(typed);
            desk.set_from = set.map(|_| k.number(shows, ps, 0));
            let Some(n) = set else { return };
            match shows {
                Shows::Program => {
                    (desk.typed, desk.set_from) = (None, None);
                    choose(s, ed, ps, &presets[n as usize], None);
                }
                Shows::Transfer => {
                    (desk.typed, desk.set_from) = (None, None);
                    let (from, to) = if n == 4 { (0, k.each) } else { (k.each, 0) };
                    for i in 0..k.each { put(s, &ps[to + i], ps[from + i].plain()) }
                }
                Shows::Code(i, codes) => put(s, &ps[i], codes.iter().position(|c| *c as u32 == n).unwrap_or(0) as f32),
                _ => if let Some(i) = param { put(s, &ps[i], n as f32) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_do_not_overlap_and_are_found() {
        let all: Vec<Part> = Part::all().collect();
        for (i, a) in all.iter().enumerate() {
            assert_eq!((at(place(*a).center()), a.number()), (Some(*a), i as u32));
            for b in &all[..i] { assert!(!place(*a).shrink(0.1).intersects(place(*b).shrink(0.1)), "{a:?} {b:?}") }
        }
    }

    #[test]
    fn digits_make_numbers_that_fit() {
        let type_all = |digits: &[u8], width: usize, fits: &dyn Fn(u32) -> bool| {
            let (mut typed, mut value) = (None, None);
            for d in digits {
                let (t, v) = typing(typed, *d, width, |n, _| fits(n));
                typed = Some(t);
                value = v.or(value);
            }
            value
        };
        let wave = |n: u32| n <= 63;
        assert_eq!(type_all(&[4, 5], 2, &wave), Some(45));
        assert_eq!(type_all(&[7, 2], 2, &wave), Some(2), "72 is too much, so it starts afresh");
        assert_eq!(type_all(&[1, 2, 3], 2, &wave), Some(23));
        let tune = |n: u32| (400..500).contains(&n);
        assert_eq!((type_all(&[4, 4], 3, &tune), type_all(&[4, 4, 2], 3, &tune)), (None, Some(442)));
        let code = |n: u32| [99, 11, 12].contains(&n);
        assert_eq!((type_all(&[1], 2, &code), type_all(&[1, 2], 2, &code), type_all(&[9, 9], 2, &code)), (None, Some(12), Some(99)));
        assert_eq!(type_all(&[3], 1, &|n| n < 4), Some(3));
        assert_eq!(type_all(&[2, 9], 1, &|n| n < 4), Some(2), "9 changes nothing");
    }

    #[test]
    fn a_program_always_takes_two_digits() {
        let type_in = |digits: &[u8]| {
            let mut typed = None;
            digits.iter().filter_map(|d| {
                let (t, v) = typing(typed, *d, 2, |n, more| more && n < 24);
                typed = v.is_none().then_some(t);
                v
            }).collect::<Vec<_>>()
        };
        assert_eq!((type_in(&[0, 7]), type_in(&[1, 2, 0, 3])), (vec![7], vec![12, 3]));
        assert_eq!((type_in(&[4, 5]), type_in(&[3, 0]), type_in(&[4, 5, 0, 7])), (vec![], vec![], vec![7]), "there is no 45: the 5 or the 0 starts a new number");
    }

    #[test]
    fn typed_digits_give_way_when_the_number_changes_elsewhere() {
        let mut d = Desk { typed: Some(12), set_from: Some(3), ..Desk::default() };
        for number in [3, 12, 12] {
            d.follow(number);
            assert_eq!(d.typed, Some(12), "it may take a while to arrive");
        }
        d.follow(3);
        assert_eq!(d.typed, None);
        // half a number has set nothing yet
        let mut d = Desk { typed: Some(4), ..Desk::default() };
        d.follow(440);
        assert_eq!(d.typed, Some(4));
    }
}
