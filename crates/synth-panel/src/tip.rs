//! When a control says its value: the small label beside the one the mouse is on, and the printed names of those that hardware moves.
//! Only the timing is here, on a clock that is passed in; `draw::tip` paints them.
use super::*;
use std::cell::Cell;

/// The mouse rests this long on something before its label comes.
const REST: f64 = 0.5;
/// A value stays this long after the last move.
const STAY: f64 = 0.8;
/// A hand that moves the mouse no further than this many design points rests.
const SLACK: f32 = 3.0;

/// The mouse, as far as the label cares.
#[derive(Clone, Copy, Default)]
pub(super) struct Mouse {
    /// Nowhere if it has left the window.
    pub at: Option<Pos2>,
    /// What it points at, if that has a label.
    pub on: Option<Hit>,
    /// What it turns, drags or scrolls.
    pub turns: Option<Hit>,
    /// The control it holds or scrolls, also one that is only clicked.
    pub edits: Option<usize>,
}

#[derive(Default)]
pub(super) struct Tip {
    /// Whose label is there, and where the mouse was when it came.
    shown: Option<(Hit, Pos2)>,
    /// What the mouse rests on, where and since when.
    rest: Option<(Hit, Pos2, f64)>,
    /// When and where the mouse let go of the one that is shown.
    let_go: Option<(f64, Pos2)>,
    /// Where it let go. Whatever is under it there isn't pointed at until it moves.
    asleep: Option<Pos2>,
    /// The control that was turned or clicked last, and when.
    turned: Option<(usize, f64)>,
    /// The room its control took on the panel while the label was there, so that a pointer that turns doesn't push the label about.
    pub room: Cell<Option<Rect>>,
}

impl Tip {
    pub fn shown(&self) -> Option<(Hit, Pos2)> { self.shown }
    /// The control that is being turned or clicked with the mouse, or was a moment ago.
    pub fn turned(&self) -> Option<usize> {
        self.turned.map(|t| t.0)
    }
    fn show(&mut self, what: Option<(Hit, Pos2)>) {
        if self.shown.map(|s| s.0) != what.map(|s| s.0) { (self.shown, self.room) = (what, Cell::default()) }
    }

    /// `now` is in seconds.
    pub fn step(&mut self, now: f64, m: Mouse) {
        self.turned = m.edits.map(|i| (i, now)).or(self.turned.filter(|t| now - t.1 < STAY));
        if let Some(h) = m.turns {
            let at = m.at.or(self.let_go.map(|l| l.1)).unwrap_or_default();
            self.show(Some((h, at)));
            (self.let_go, self.asleep, self.rest) = (Some((now, at)), Some(at), None);
            return;
        }
        let Some(at) = m.at else { return *self = Self::default() };
        let same = self.shown.is_some_and(|s| m.on == Some(s.0));
        if same { (self.let_go, self.asleep) = (None, None) }
        if self.let_go.is_none_or(|l| now - l.0 >= STAY) {
            self.let_go = None;
            if !same { self.show(None) }
        }
        if self.asleep.is_some_and(|p| p.distance(at) <= SLACK) { return }
        self.asleep = None;
        self.rest = match (m.on.filter(|_| !same), self.rest) {
            (Some(h), Some((r, p, since))) if r == h && p.distance(at) <= SLACK => {
                if now - since >= REST {
                    self.show(Some((h, at)));
                    self.let_go = None;
                }
                Some((r, p, since))
            }
            (on, _) => on.map(|h| (h, at, now)),
        };
    }

    /// How long until it changes while the mouse stays as it is.
    pub fn wait(&self, now: f64) -> Option<f64> {
        let rest = self.rest.filter(|r| self.shown.is_none_or(|s| s.0 != r.0)).map(|r| r.2 + REST);
        rest.into_iter().chain(self.let_go.map(|l| l.0 + STAY)).chain(self.turned.map(|t| t.1 + STAY)).min_by(f64::total_cmp).map(|t| (t - now).max(0.0))
    }
}

/// The parameters that hardware moves, each until a moment after its last move.
#[derive(Default)]
pub(super) struct Lit {
    since: Vec<(usize, f64)>,
    asked: Option<f64>,
}
impl Lit {
    /// `turned`: those that were moved since the last time.
    pub fn step(&mut self, now: f64, turned: impl Iterator<Item = usize>) {
        // what moved while nobody looked is old
        let old = self.asked.is_none_or(|t| now - t > STAY);
        self.asked = Some(now);
        for i in turned.filter(|_| !old) {
            self.since.retain(|x| x.0 != i);
            self.since.push((i, now));
        }
        self.since.retain(|x| now - x.1 < STAY);
    }
    pub fn has(&self, i: usize) -> bool { self.since.iter().any(|x| x.0 == i) }
    pub fn any(&self) -> bool { !self.since.is_empty() }
    pub fn wait(&self, now: f64) -> Option<f64> {
        self.since.iter().map(|x| (x.1 + STAY - now).max(0.0)).min_by(f64::total_cmp)
    }
    pub fn digest(&self, now: &mut Vec<u32>) {
        let mut lit: Vec<u32> = self.since.iter().map(|x| x.0 as u32).collect();
        lit.sort();
        now.push(lit.len() as u32);
        now.extend(lit);
    }
}

/// Whether dragging leaves this alone: it is clicked, or played.
pub(super) fn still(k: Kind, steps: Option<usize>) -> bool {
    match k {
        Kind::Button | Kind::Choice(_) | Kind::Wave(_) | Kind::Cap(_) | Kind::Pad(_) | Kind::Rocker(_) | Kind::Set(_) | Kind::Latch(_) | Kind::Part(_) | Kind::Pick(_) | Kind::Column(_) | Kind::Steps | Kind::Holes(_) => true,
        Kind::Value => steps.is_some_and(|n| n <= 3),
        _ => false,
    }
}

/// What the mouse does now. `scrolled` is what its wheel has just turned.
pub(super) fn watch(look: Look, l: &Layout, ps: &[P1], b: &Board, v: &View, at: Option<Pos2>, scrolled: Option<Hit>) -> Mouse {
    let turnable = |i: usize| l.controls.iter().chain(&l.pedals).any(|c| c.index == i && !still(c.kind, ps[i].steps()));
    let held = v.drag.as_ref().map(|d| d.hit);
    let turns = held.filter(|h| matches!(h, Hit::Control(i) if turnable(*i))).or(scrolled);
    let under = v.under.filter(|_| !v.list);
    let on = match held {
        None => under,
        // where a cable would go
        Some(Hit::Jack(_)) => at.and_then(|p| l.jack_at(p)).map(Hit::Jack),
        // an event is being put in its place there
        Some(Hit::Studio(studio::Part::Roll | studio::Part::Second)) => None,
        Some(_) => under.filter(|h| held == Some(*h)),
    };
    let edits = held.or(scrolled).and_then(|h| if let Hit::Control(i) = h { Some(i) } else { None });
    Mouse { at, on: on.filter(|h| words(*h, look, l, ps, b).is_some()), turns, edits }
}

/// Where a control is now: what this place on its panel means, which may not be what the parameter's step is called.
pub(super) fn value(c: &Placed, i: usize, ps: &[P1]) -> String {
    let q = &ps[i];
    match c.kind {
        Kind::Pick(list) if i == c.index => list[picked(list, q.value(), q.steps().unwrap_or(1))].label.into(),
        _ => q.text(q.value()),
    }
}
/// What the label says.
pub(super) fn words(h: Hit, look: Look, l: &Layout, ps: &[P1], b: &Board) -> Option<String> {
    match h {
        Hit::Control(i) => {
            let c = l.pedals.iter().chain(&l.controls).find(|c| c.index == i)?;
            let one = |i: usize| format!("{}  {}", ps[i].name(), value(c, i, ps));
            Some(if let Kind::Stick(y) = c.kind { format!("{}   {}", one(i), one(y)) } else { one(i) })
        }
        Hit::Jack(_) | Hit::Hole(..) | Hit::Store(_) => cables::says(b, h),
        Hit::Studio(part) => if let Look::Studio(s) = look { studio::says(s, b, part) } else { None },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Hit = Hit::Control(1);
    const B: Hit = Hit::Control(2);
    fn mouse(x: f32, on: Option<Hit>) -> Mouse { Mouse { at: Some(pos2(x, 0.0)), on, ..Default::default() } }
    fn turns(x: f32, h: Hit) -> Mouse { Mouse { at: Some(pos2(x, 0.0)), on: Some(h), turns: Some(h), edits: Some(1) } }
    fn shown(t: &mut Tip, now: f64, m: Mouse) -> Option<Hit> { t.step(now, m); t.shown().map(|s| s.0) }

    #[test]
    fn a_label_comes_after_half_a_second_of_rest() {
        let t = &mut Tip::default();
        assert_eq!(shown(t, 0.0, mouse(0.0, Some(A))), None);
        assert_eq!(t.wait(0.1), Some(0.4));
        assert_eq!(shown(t, 0.49, mouse(1.0, Some(A))), None, "a hand shakes a little");
        assert_eq!(shown(t, 0.5, mouse(1.0, Some(A))), Some(A));
        assert_eq!(t.wait(0.6), None, "nothing more to wait for");
        assert_eq!(shown(t, 9.0, mouse(30.0, Some(A))), Some(A), "it stays while the mouse is on it");
        assert_eq!(shown(t, 9.1, mouse(40.0, None)), None);
    }

    #[test]
    fn a_click_is_an_edit_and_brings_no_label() {
        let t = &mut Tip::default();
        assert_eq!(shown(t, 0.0, Mouse { edits: Some(1), ..mouse(0.0, Some(A)) }), None);
        assert_eq!(shown(t, 0.1, mouse(0.0, Some(A))), None);
        assert_eq!(t.turned(), Some(1));
        assert_eq!((shown(t, 0.9, mouse(0.0, Some(A))), t.turned()), (Some(A), None));
        assert_eq!(shown(t, 1.0, Mouse { edits: Some(1), ..mouse(0.0, Some(A)) }), Some(A), "a label that is there stays");
    }

    #[test]
    fn moving_starts_the_wait_again() {
        let t = &mut Tip::default();
        shown(t, 0.0, mouse(0.0, Some(A)));
        assert_eq!(shown(t, 0.4, mouse(10.0, Some(A))), None);
        assert_eq!(shown(t, 0.8, mouse(10.0, Some(A))), None);
        assert_eq!(shown(t, 0.9, mouse(10.0, Some(A))), Some(A));
        assert_eq!(shown(t, 1.0, mouse(20.0, Some(B))), None, "the next one waits too");
        assert_eq!(shown(t, 1.49, mouse(20.0, Some(B))), None);
        assert_eq!(shown(t, 1.5, mouse(20.0, Some(B))), Some(B));
    }

    #[test]
    fn turning_shows_it_at_once_and_a_moment_longer() {
        let t = &mut Tip::default();
        assert_eq!(shown(t, 0.0, turns(0.0, A)), Some(A));
        assert_eq!(shown(t, 5.0, turns(90.0, A)), Some(A));
        assert_eq!(t.turned(), Some(1));
        // let go over another control: that one isn't pointed at yet
        assert_eq!(shown(t, 5.1, mouse(90.0, Some(B))), Some(A));
        assert!((t.wait(5.1).unwrap() - 0.7).abs() < 1e-6);
        assert_eq!(shown(t, 5.79, mouse(90.0, Some(B))), Some(A));
        assert_eq!(shown(t, 5.81, mouse(90.0, Some(B))), None);
        assert_eq!((t.turned(), t.wait(5.81)), (None, None));
        assert_eq!(shown(t, 9.0, mouse(90.0, Some(B))), None);
        shown(t, 9.1, mouse(95.0, Some(B)));
        assert_eq!(shown(t, 9.6, mouse(95.0, Some(B))), Some(B));
    }

    #[test]
    fn a_control_the_mouse_still_rests_on_keeps_its_label() {
        let t = &mut Tip::default();
        shown(t, 0.0, turns(0.0, A));
        assert_eq!(shown(t, 0.1, mouse(0.0, Some(A))), Some(A));
        assert_eq!((shown(t, 9.0, mouse(0.0, Some(A))), t.turned()), (Some(A), None));
        assert_eq!(shown(t, 9.1, mouse(0.0, None)), None, "and loses it as soon as the mouse is off");
    }

    #[test]
    fn it_goes_when_the_mouse_leaves_the_window_but_not_in_the_middle_of_a_turn() {
        let t = &mut Tip::default();
        shown(t, 0.0, mouse(0.0, Some(A)));
        assert_eq!(shown(t, 1.0, mouse(0.0, Some(A))), Some(A));
        assert_eq!(shown(t, 1.1, Mouse::default()), None);
        assert_eq!(shown(t, 1.2, mouse(0.0, Some(A))), None, "back again, it waits");
        shown(t, 2.0, turns(0.0, A));
        assert_eq!(shown(t, 2.1, Mouse { at: None, on: None, turns: Some(A), edits: Some(1) }), Some(A));
        assert_eq!(shown(t, 2.2, Mouse::default()), None);
    }

    #[test]
    fn a_new_label_takes_the_old_ones_place() {
        let t = &mut Tip::default();
        shown(t, 0.0, turns(0.0, A));
        assert_eq!(shown(t, 0.1, mouse(50.0, Some(B))), Some(A));
        assert_eq!(shown(t, 0.6, mouse(50.0, Some(B))), Some(B));
        assert_eq!(shown(t, 0.9, mouse(50.0, Some(B))), Some(B));
    }

    #[test]
    fn what_hardware_moves_is_lit_until_a_moment_after_its_last_move() {
        let l = &mut Lit::default();
        l.step(0.0, [7].into_iter());
        assert!(!l.any(), "moved before the window opened");
        l.step(0.1, [3].into_iter());
        l.step(0.5, [4].into_iter());
        assert!(l.has(3) && l.has(4) && !l.has(5), "two at once");
        l.step(0.7, [3].into_iter());
        l.step(1.29, std::iter::empty());
        assert!(l.has(3) && l.has(4));
        assert!((l.wait(1.29).unwrap() - 0.01).abs() < 1e-6);
        l.step(1.31, std::iter::empty());
        assert!(l.has(3) && !l.has(4));
        l.step(1.51, std::iter::empty());
        assert_eq!((l.any(), l.wait(1.51)), (false, None));
    }
}
