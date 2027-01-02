//! How the display and the buttons of the `sparse` look work. In play, a bank and a number choose a patch. The edit buttons put the settings on
//! the display, three to a page: the bank buttons then choose a group and the number buttons a page, a click on the display puts the
//! cursor there, and INCREMENT, DECREMENT, the ten keys or a drag set the value.

use super::*;
use crate::deck::{Dialog, put};
use crate::draw::sparse::place;
use crate::library::plain_name;

/// What a synth puts on the display and the buttons.
pub struct Menu {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// The parameter that says which tone the drawer and the stick are for: 0 the upper.
    pub edit: usize,
    /// The groups of a tone's settings, printed under the bank buttons.
    pub groups: [&'static str; BANKS],
    /// The parameters of a group, in the order of the display's pages. None: there is no such group.
    pub group: fn(Book, usize) -> Vec<usize>,
    /// The group's name, up to nine characters.
    pub heading: fn(Book, usize) -> String,
    /// What the four buttons left of the edit buttons open.
    pub quick: [usize; 4],
    /// A parameter's name on the display, of which nine characters show.
    pub label: fn(usize) -> &'static str,
    /// The plain value for a number typed on the ten keys: a list counts from 1.
    pub typed: fn(usize, i32) -> f32,
    /// The same setting in the other tone.
    pub twin: fn(usize) -> Option<usize>,
    /// The display's lower line while playing, from the parameters' texts.
    pub status: fn(&dyn Fn(usize) -> String) -> String,
    /// Printed at the right.
    pub chart: fn(&Sketch),
}
impl PartialEq for Menu {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
const BANKS: usize = 8;
const COLUMNS: usize = 40;
/// Fields on a page, and characters to each; the heading takes as many.
const FIELDS: usize = 3;
const WIDE: usize = COLUMNS / (FIELDS + 1);

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Book {
    #[default]
    Play,
    Patch,
    Upper,
    Lower,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// The tone that is edited: 0 upper, 1 lower.
    Tone(u8),
    Drawer,
    Init,
    /// Tone detune, key mode, split point, tone balance.
    Quick(u8),
    /// The edit buttons: 0 lower, 1 upper, 2 patch.
    Edit(u8),
    Tune,
    Internal,
    Card,
    Bank(u8),
    Number(u8),
    Compare,
    Copy,
    Undo,
    Exit,
    Transfer,
    Write,
    Up,
    Down,
    Digit(u8),
    Sign,
    Enter,
    /// One of the display's columns of characters, the heading being 0.
    Screen(u8),
}
impl Part {
    pub fn all() -> impl Iterator<Item = Part> {
        use Part::*;
        (0..2).map(Tone).chain([Drawer, Init, Tune, Internal, Card]).chain((0..4).map(Quick)).chain((0..3).map(Edit)).chain((0..8).map(Bank)).chain((0..8).map(Number))
            .chain([Compare, Copy, Undo, Exit, Transfer, Write, Up, Down, Sign, Enter]).chain((0..10).map(Digit)).chain((0..=FIELDS as u8).map(Screen))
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
    pub book: Book,
    pub group: usize,
    page: usize,
    field: usize,
    /// Digits typed so far, and whether below zero.
    typed: Option<(u32, bool)>,
    /// The bank that was pressed and waits for its number.
    pub bank: Option<usize>,
    /// DATA TRANSFER asks whether to load or to save.
    pub transfer: bool,
    /// A value on the display follows the mouse.
    dragging: bool,
    /// The name and the values before the last patch, copy or new sound.
    undo: Option<(String, Vec<f32>)>,
}
impl Desk {
    /// Before a patch, copy or new sound: what UNDO brings back.
    pub(super) fn keep<P: Params>(&mut self, ed: &Editor<P>, values: Vec<f32>) {
        self.undo = Some((ed.preset.read().map(|p| p.clone()).unwrap_or_default(), values));
    }
    pub(crate) fn digest(&self, now: &mut Vec<u32>) {
        now.extend([
            self.book as u32 + 4 * self.group as u32 + 64 * self.page as u32 + 1024 * self.field as u32 + 8192 * self.transfer as u32,
            self.typed.map_or(0, |(t, below)| 1 + 2 * t + below as u32), self.bank.map_or(9, |b| b as u32),
        ]);
    }
    fn go(&mut self, book: Book, group: usize, page: usize, field: usize) {
        (self.book, self.group, self.page, self.field, self.typed, self.bank, self.transfer) = (book, group, page, field, None, None, false);
    }
    fn page_of(&self, m: &Menu) -> Vec<usize> {
        if self.book == Book::Play { return Vec::new() }
        (m.group)(self.book, self.group).chunks(FIELDS).nth(self.page).map(<[usize]>::to_vec).unwrap_or_default()
    }
    fn param(&self, m: &Menu) -> Option<usize> {
        self.page_of(m).get(self.field).copied()
    }
    pub fn pages(&self, m: &Menu) -> (usize, usize) {
        (self.page, if self.book == Book::Play { 0 } else { (m.group)(self.book, self.group).len().div_ceil(FIELDS) })
    }
}
/// Goes to where a parameter is among the patch's groups.
fn open(m: &Menu, desk: &mut Desk, i: usize) {
    for g in 0..BANKS {
        if let Some(k) = (m.group)(Book::Patch, g).iter().position(|p| *p == i) { return desk.go(Book::Patch, g, k / FIELDS, k % FIELDS) }
    }
}

/// Which patch a preset is: whether the card's, and its place among those.
pub fn whose(library: &Library, name: &str) -> Option<(bool, usize)> {
    let own = library.own().len();
    let i = library.all().iter().position(|p| p.name == name)?;
    if i >= own { Some((true, i - own)) } else { Some((false, i.checked_sub(1)?)) }
}
fn slot(n: usize) -> String {
    format!("{}{}", n / 8 + 1, n % 8 + 1)
}

/// The display's two lines, and where the cursor is: its first character and how many.
pub(super) fn display(m: &Menu, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) -> ([String; 2], Option<(usize, usize)>) {
    let (desk, d) = (&v.menu, &v.deck);
    let text = |i: usize| ps[i].text(ps[i].value());
    let two = |a: String, b: String| ([a, b], None);
    if let Some(i) = sh.learning() { return two("Move a control for".into(), ps[i].name().into()) }
    if let Some(t) = &d.message { let (a, b) = t.split_once('\n').unwrap_or((t, "")); return two(a.into(), b.into()) }
    if desk.transfer { return two("DATA TRANSFER".into(), "Press number 1: load a file   2: save".into()) }
    if d.armed { return two("WRITE this patch to the card".into(), desk.bank.map_or("Press a bank, then a number".into(), |b| format!("Bank {}: press a number", b + 1))) }
    if let Some(i) = v.tip.turned() {
        // the stick has two parameters
        let y = if let Some((_, _, _, l)) = &v.layout { l.controls.iter().find_map(|c| if let Kind::Stick(y) = c.kind && c.index == i { Some(y) } else { None }) } else { None };
        return y.map_or_else(|| two(ps[i].name().into(), text(i)), |y| two(format!("{}  {}", ps[i].name(), text(i)), format!("{}  {}", ps[y].name(), text(y))));
    }
    if d.edited.is_some() { return two("COMPARE: as it was".into(), plain_name(preset).into()) }
    if desk.book == Book::Play {
        let name = if preset.is_empty() { "Init" } else { plain_name(preset) };
        let at = whose(library, preset).map_or("--".into(), |(card, n)| format!("{}-{}", if card { 'C' } else { 'I' }, slot(n)));
        let below = desk.bank.map_or_else(|| (m.status)(&text), |b| format!("Bank {}: press a number", b + 1));
        return two(format!("{at} {name}"), below);
    }
    let (page, pages) = desk.pages(m);
    let cell = |t: &str| format!("{:<WIDE$}", t.chars().take(WIDE - 1).collect::<String>());
    let mut lines = [cell(&(m.heading)(desk.book, desk.group)), cell(&format!("{}/{pages}", page + 1))];
    for (k, i) in desk.page_of(m).into_iter().enumerate() {
        lines[0] += &cell((m.label)(i));
        lines[1] += &cell(&match desk.typed.filter(|_| k == desk.field) { Some((n, below)) => format!("{}{n}_", if below { "-" } else { "" }), None => text(i) });
    }
    (lines, Some(((desk.field + 1) * WIDE, WIDE - 1)))
}

/// The mouse goes down on a part. Returns where the value it drags starts.
pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, m: &Menu, ps: &[P1], l: &Layout, v: &mut View, part: Part) -> f32 {
    let (desk, d) = (&mut v.menu, &mut v.deck);
    d.message = None;
    desk.dragging = false;
    let (own, all) = (ed.library.own().len(), ed.library.all());
    let now = || ps.iter().map(P1::value).collect::<Vec<f32>>();
    // anything but COMPARE ends a comparison. The host takes a change in its own time, so what is put back can't be read from `ps` yet
    if part != Part::Compare && let Some(w) = d.edited.take() {
        put(s, &ed.surface, ps, &w);
        return 0.0;
    }
    let set = |i: usize, plain: f32| {
        let to = ps[i].snap(unsafe { ps[i].ptr.preview_normalized(plain) });
        if to != ps[i].value() { ps[i].set_once(s, to) }
    };
    let turned = if desk.transfer { Some(part) } else { None };
    desk.transfer = false;
    if !matches!(part, Part::Bank(_) | Part::Number(_) | Part::Write | Part::Digit(_)) { d.armed = false }
    // in play the ten keys choose a patch: its bank, then its number
    let part = match part {
        Part::Digit(n @ 1..=8) if desk.book == Book::Play || d.armed => if desk.bank.is_none() { Part::Bank(n - 1) } else { Part::Number(n - 1) },
        p => p,
    };
    match part {
        Part::Bank(b) if desk.book == Book::Play || d.armed => if turned.is_none() { desk.bank = Some(b as usize) },
        Part::Number(n) if turned.is_some() => transfer(ed, d, n),
        Part::Digit(n @ 1..=2) if turned.is_some() => transfer(ed, d, n - 1),
        // a place on the card is written over for good, so it takes both
        Part::Number(_) if d.armed && desk.bank.is_none() => {}
        Part::Number(n) if desk.book == Book::Play || d.armed => {
            let here = ed.preset.read().ok().and_then(|p| whose(&ed.library, &p));
            let bank = desk.bank.take().or(here.map(|h| h.1 / 8)).unwrap_or(0);
            let at = bank * 8 + n as usize;
            if d.armed {
                let name = ed.preset.read().ok().filter(|p| !p.is_empty()).map_or("Init".into(), |p| plain_name(&p).to_string());
                ed.library.store(at, Sound { name, values: ps.iter().map(|p| (p.id.clone(), p.plain())).collect() });
                if let Some(p) = ed.library.all().get(own + at) { rename(ed, &p.name) }
                (d.armed, d.cartridge) = (false, true);
                desk.go(Book::Play, 0, 0, 0);
                d.message = Some(format!("WRITTEN to card {}", slot(at)));
                ps[0].set_once(s, ps[0].value()); // tells the host that the project has changed
            } else {
                let from = if d.cartridge { own } else { 1 };
                match all.get(from + at).filter(|_| d.cartridge || from + at < own) {
                    Some(p) => { desk.keep(ed, now()); choose(s, ed, ps, p, None) }
                    None => d.message = Some(if d.cartridge && all.len() == own { "No card yet\nDATA TRANSFER loads a file".into() } else { format!("Nothing at {}", slot(at)) }),
                }
            }
        }
        Part::Bank(b) => if !(m.group)(desk.book, b as usize).is_empty() { desk.go(desk.book, b as usize, 0, 0) },
        Part::Number(n) => if (n as usize) < desk.pages(m).1 { desk.go(desk.book, desk.group, n as usize, 0) },
        Part::Tone(n) => {
            set(m.edit, n as f32);
            if matches!(desk.book, Book::Upper | Book::Lower) { desk.go([Book::Upper, Book::Lower][n as usize], desk.group, desk.page, desk.field) }
        }
        Part::Edit(2) => desk.go(Book::Patch, 0, 0, 0),
        Part::Edit(n) => {
            set(m.edit, 1.0 - n as f32);
            desk.go([Book::Lower, Book::Upper][n as usize], desk.group.min(BANKS - 1), 0, 0);
        }
        Part::Quick(n) => open(m, desk, m.quick[n as usize]),
        Part::Tune => if let Some(last) = (0..BANKS).rev().find(|g| !(m.group)(Book::Patch, *g).is_empty()) { desk.go(Book::Patch, last, 0, 0) },
        Part::Internal | Part::Card => { d.cartridge = part == Part::Card; desk.go(Book::Play, 0, 0, 0) }
        Part::Exit => desk.go(Book::Play, 0, 0, 0),
        Part::Drawer => ed.turn_drawer(l),
        Part::Init => { desk.keep(ed, now()); choose(s, ed, ps, &all[0], None); desk.go(Book::Play, 0, 0, 0) }
        Part::Compare => match d.edited.take() {
            Some(e) => put(s, &ed.surface, ps, &e),
            None => {
                let name = ed.preset.read().map(|p| p.clone()).unwrap_or_default();
                match all.iter().find(|p| p.name == name) {
                    Some(p) => { d.edited = Some(now()); load_preset(s, &ed.surface, ps, p, None, None) }
                    None => d.message = Some("Nothing to compare with".into()),
                }
            }
        },
        Part::Copy => {
            // from the tone that is edited to the other
            let from = ps[m.edit].plain().round() as usize;
            desk.keep(ed, now());
            let book = [Book::Upper, Book::Lower][from.min(1)];
            for i in (0..BANKS).flat_map(|g| (m.group)(book, g)) { if let Some(to) = (m.twin)(i) { set(to, ps[i].plain()) } }
            d.message = Some(if from == 0 { "COPIED upper to lower\nUNDO takes it back" } else { "COPIED lower to upper\nUNDO takes it back" }.into());
        }
        Part::Undo => match desk.undo.take() {
            Some((name, was)) => { desk.keep(ed, now()); put(s, &ed.surface, ps, &was); rename(ed, &name); d.cartridge = whose(&ed.library, &name).is_some_and(|w| w.0); d.message = Some("UNDO\nOnce more brings it back".into()) }
            None => d.message = Some("Nothing to undo".into()),
        },
        Part::Transfer => { desk.go(Book::Play, 0, 0, 0); desk.transfer = turned.is_none() }
        Part::Write => { d.armed = !d.armed; desk.bank = None }
        Part::Up | Part::Down => {
            let by = if part == Part::Up { 1 } else { -1 };
            desk.typed = None;
            match desk.param(m) {
                Some(i) => ps[i].set_once(s, ps[i].value() + by as f32 / ps[i].steps().unwrap_or(100) as f32),
                None => {
                    desk.keep(ed, now());
                    step_preset(s, ed, ps, by, None);
                    let name = ed.preset.read().map(|p| p.clone()).unwrap_or_default();
                    d.cartridge = whose(&ed.library, &name).is_some_and(|w| w.0);
                }
            }
        }
        Part::Digit(n) => if desk.param(m).is_some() {
            let (was, below) = desk.typed.unwrap_or_default();
            desk.typed = Some(((was * 10 + n as u32) % 1000, below));
        },
        Part::Sign => if desk.param(m).is_some() {
            let (n, below) = desk.typed.unwrap_or_default();
            desk.typed = Some((n, !below));
        },
        Part::Enter => if let (Some((n, below)), Some(i)) = (desk.typed.take(), desk.param(m)) { set(i, (m.typed)(i, if below { -(n as i32) } else { n as i32 })) },
        Part::Screen(k) => match desk.book {
            Book::Play => (v.list, v.effects) = (true, false),
            _ => if k > 0 && (k as usize) <= desk.page_of(m).len() {
                (desk.field, desk.typed) = (k as usize - 1, None);
                if let Some(i) = desk.param(m) {
                    ps[i].begin(s);
                    desk.dragging = true;
                    return ps[i].value();
                }
            },
        },
    }
    0.0
}
fn transfer<P: Params>(ed: &Editor<P>, d: &mut deck::Deck, n: u8) {
    let Some(files) = ed.library.files.filter(|_| d.dialog.is_none() && n < 2) else { return };
    if n == 1 && ed.library.file().is_none() { d.message = Some("No card to save\nWRITE a patch first".into()); return }
    match Dialog::open(n == 1, files) { Ok(x) => d.dialog = Some(x), Err(_) => d.message = Some("No file dialog".into()) }
}

/// A drag on the display: `up` is how far the mouse has gone since it went down, when the value was `from`.
pub(super) fn drag(s: &ParamSetter, m: &Menu, ps: &[P1], desk: &Desk, part: Part, from: f32, up: f32) {
    if !desk.dragging || !matches!(part, Part::Screen(1..)) { return }
    if let Some(p) = desk.param(m).map(|i| &ps[i]) {
        let to = from + up / 180.0;
        if p.snap(to) != p.value() { p.set(s, to) }
    }
}
pub(super) fn held(m: &Menu, ps: &[P1], desk: &Desk) -> f32 {
    desk.param(m).map_or(0.0, |i| ps[i].value())
}
pub(super) fn release(s: &ParamSetter, m: &Menu, ps: &[P1], desk: &mut Desk, part: Part) {
    if std::mem::take(&mut desk.dragging) && matches!(part, Part::Screen(1..)) && let Some(i) = desk.param(m) { ps[i].end(s) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_do_not_overlap_and_are_found() {
        let all: Vec<Part> = Part::all().collect();
        for (i, a) in all.iter().enumerate() {
            assert_eq!((at(place(*a).center()), a.number()), (Some(*a), i as u32));
            for b in &all[..i] { assert!(!place(*a).shrink(0.1).intersects(place(*b).shrink(0.1)), "{a:?} {b:?}") }
        }
    }

    #[test]
    fn a_slot_is_a_bank_and_a_number() {
        assert_eq!([slot(0), slot(9), slot(63)], ["11", "22", "88"]);
    }
}
