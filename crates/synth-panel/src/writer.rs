//! How the buttons of the `plated` look write a pattern, step by step. With PITCH MODE lit the thirteen note buttons write a note into the
//! step and go on to the next; with TIME MODE lit three buttons write a note, a tie or a rest and go on; with neither, the note
//! buttons play. DOWN, UP, ACCENT and SLIDE switch the step's marks at any time, and their lights show them.
//! The drawer has the whole pattern at once.

use super::*;
use crate::draw::plated::place;

/// Where the synth keeps its pattern: parameters by their numbers.
pub struct Writer {
    /// The panel's height with its drawer open.
    pub open: u32,
    /// The first of the steps' parameters. Each step has five in a row: note, octave (0 middle, 1 up, 2 down), accent, slide and time (0
    /// rest, 1 note, 2 tie).
    pub steps: usize,
    /// How many steps play, from 1.
    pub last: usize,
    /// The switch that runs the pattern, and the one whose step 0 says that keys play notes.
    pub run: usize,
    pub mode: usize,
    /// The notes' names, from the lowest button up.
    pub names: &'static [&'static str],
}
impl PartialEq for Writer {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
    }
}
pub const STEPS: usize = 16;
/// The lowest of the note buttons, as a key.
pub const FIRST_KEY: u8 = 36;
const NOTE: usize = 0;
const OCTAVE: usize = 1;
const ACCENT: usize = 2;
const SLIDE: usize = 3;
const TIME: usize = 4;
const EACH: usize = 5;
pub const REST: u8 = 0;
pub const SOUNDS: u8 = 1;
pub const TIE: u8 = 2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Clear,
    Normal,
    Pitch,
    Time,
    Down,
    Up,
    Accent,
    Slide,
    Back,
    Next,
    Drawer,
    /// A number under the keys, or at the head of a column in the drawer.
    Step(u8),
    Column(u8),
}
impl Part {
    pub const BUTTONS: [Part; 11] = [
        Part::Clear, Part::Normal, Part::Pitch, Part::Time, Part::Down, Part::Up, Part::Accent, Part::Slide, Part::Back, Part::Next, Part::Drawer,
    ];
    fn all() -> impl Iterator<Item = Part> {
        Self::BUTTONS.into_iter().chain((0..STEPS as u8).flat_map(|i| [Part::Step(i), Part::Column(i)]))
    }
    pub fn number(self) -> u32 {
        Self::all().position(|p| p == self).unwrap_or(0) as u32
    }
}
/// `tall`: with the drawer open.
pub fn at(p: Pos2, tall: bool) -> Option<Part> {
    Part::all().find(|k| (tall || !matches!(k, Part::Column(_))) && place(*k).contains(p))
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Mode {
    #[default]
    Normal,
    Pitch,
    Time,
}

/// What a window remembers of the writing.
#[derive(Default)]
pub struct Desk {
    pub mode: Mode,
    pub step: usize,
    /// PATTERN CLEAR was pressed; once more clears.
    pub sure: bool,
}

/// A step's marks, as the parameters are now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Marks {
    pub note: u8,
    pub octave: u8,
    pub accent: bool,
    pub slide: bool,
    pub time: u8,
}

impl Writer {
    fn param(&self, step: usize, what: usize) -> usize {
        self.steps + EACH * step + what
    }
    /// The step whose note this parameter is.
    fn note_of(&self, param: usize) -> Option<usize> {
        let i = param.checked_sub(self.steps)?;
        (i % EACH == NOTE && i / EACH < STEPS).then_some(i / EACH)
    }
    pub(crate) fn marks(&self, ps: &[P1], step: usize) -> Marks {
        let v = |what| ps[self.param(step, what)].plain() as u8;
        Marks { note: v(NOTE), octave: v(OCTAVE), accent: v(ACCENT) > 0, slide: v(SLIDE) > 0, time: v(TIME) }
    }
    pub(crate) fn len(&self, ps: &[P1]) -> usize {
        (ps[self.last].plain() as usize).clamp(1, STEPS)
    }
    /// The step the buttons show and change: the one that plays, unless one is being written.
    pub(crate) fn shown(&self, desk: &Desk, sh: &Shared, ps: &[P1]) -> usize {
        let plays = sh.step.load(Relaxed) as usize;
        if desk.mode == Mode::Normal && plays < STEPS { plays } else { desk.step.min(self.len(ps) - 1) }
    }
    /// For the display while a step is written.
    pub(crate) fn status(&self, desk: &Desk, ps: &[P1]) -> Option<String> {
        if desk.sure { return Some("Press PATTERN CLEAR again to clear".into()) }
        if desk.mode == Mode::Normal { return None }
        let step = desk.step.min(self.len(ps) - 1);
        let m = self.marks(ps, step);
        let mut t = format!("Step {}  ", step + 1);
        match m.time {
            REST => t += "rest",
            TIE => t += "tie",
            _ => t += self.names.get(m.note as usize).copied().unwrap_or(""),
        }
        for (on, name) in [(m.octave == 1, "  up"), (m.octave == 2, "  down"), (m.accent, "  accent"), (m.slide, "  slide")] {
            if on { t += name }
        }
        Some(t)
    }
}

/// Sets a parameter to one of its steps.
fn put(s: &ParamSetter, p: &P1, step: u8) {
    let v = step as f32 / p.steps().unwrap_or(1).max(1) as f32;
    if p.snap(v) != p.value() { p.set_once(s, v) }
}

pub(super) fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, w: &Writer, ps: &[P1], l: &Layout, desk: &mut Desk, part: Part) {
    let sure = std::mem::take(&mut desk.sure);
    let step = w.shown(desk, &ed.surface, ps);
    let len = w.len(ps);
    let m = w.marks(ps, step);
    let set = |what, to| put(s, &ps[w.param(step, what)], to);
    let toggle = |now: Mode, to: Mode| if now == to { Mode::Normal } else { to };
    match part {
        Part::Clear if sure => {
            for p in &ps[w.steps..w.steps + EACH * STEPS] { if p.value() != p.default() { p.set_once(s, p.default()) } }
            desk.step = 0;
        }
        Part::Clear => desk.sure = true,
        Part::Normal => desk.mode = Mode::Normal,
        Part::Pitch => (desk.mode, desk.step) = (toggle(desk.mode, Mode::Pitch), 0),
        Part::Time => (desk.mode, desk.step) = (toggle(desk.mode, Mode::Time), 0),
        Part::Down | Part::Up | Part::Accent if desk.mode == Mode::Time => {
            set(TIME, match part { Part::Down => SOUNDS, Part::Up => TIE, _ => REST });
            desk.step = (step + 1) % len;
        }
        Part::Down => set(OCTAVE, if m.octave == 2 { 0 } else { 2 }),
        Part::Up => set(OCTAVE, if m.octave == 1 { 0 } else { 1 }),
        Part::Accent => set(ACCENT, !m.accent as u8),
        Part::Slide => set(SLIDE, !m.slide as u8),
        Part::Back => desk.step = (step + len - 1) % len,
        Part::Next => desk.step = (step + 1) % len,
        Part::Step(n) | Part::Column(n) => {
            desk.step = (n as usize).min(len - 1);
            if desk.mode == Mode::Normal { desk.mode = Mode::Pitch }
        }
        Part::Drawer => ed.turn_drawer(l),
    }
}

/// A note button while pitches are written. Returns the key to sound with it, if keys play notes now.
pub(super) fn key(s: &ParamSetter, w: &Writer, ps: &[P1], sh: &Shared, desk: &mut Desk, key: u8) -> Option<u8> {
    let step = w.shown(desk, sh, ps);
    let note = key.saturating_sub(FIRST_KEY).min(w.names.len() as u8 - 1);
    put(s, &ps[w.param(step, NOTE)], note);
    put(s, &ps[w.param(step, TIME)], SOUNDS);
    desk.step = (step + 1) % w.len(ps);
    let plays = ps[w.mode].plain() < 0.5 && ps[w.run].plain() < 0.5;
    plays.then_some(FIRST_KEY + note + 12 * [0, 1, 0][w.marks(ps, step).octave.min(2) as usize] - 12 * (w.marks(ps, step).octave == 2) as u8)
}

/// A cell of the drawer's grid was clicked, with this value of its parameter: the step then sounds. Clicked where its note is already,
/// it is a rest.
pub(super) fn cell(s: &ParamSetter, w: &Writer, ps: &[P1], param: usize, was: f32, now: f32) {
    if let Some(step) = w.note_of(param) {
        let sounded = w.marks(ps, step).time == SOUNDS;
        put(s, &ps[w.param(step, TIME)], if sounded && was == now { REST } else { SOUNDS });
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
        assert_eq!(at(place(Part::Column(3)).center(), false), None);
    }
}
