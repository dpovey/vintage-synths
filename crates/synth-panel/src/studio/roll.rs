//! The sequencer's page: its events as bars, higher for a higher first voltage, over the clock's counts; under them the second voltages, and the
//! fourth layer, which has only keys. The mouse adds, moves, stretches and takes out events while they play.

use super::*;
use synth_surface::tape::{COUNTS, EVENTS, Event, LAYERS, MIDDLE, STEPS, Tape};

pub(crate) const ROLL: Rect = Rect::from_min_max(pos2(66.0, 172.0), pos2(1344.0, 594.0));
pub(crate) const SECOND: Rect = Rect::from_min_max(pos2(66.0, 600.0), pos2(1344.0, 656.0));
/// The fourth layer's lane, at the foot of the first.
const LANE: f32 = 14.0;
const STEP: f32 = (ROLL.max.y - ROLL.min.y - LANE) / STEPS as f32;
/// How many counts are shown.
const SPANS: [u16; 9] = [32, 64, 128, 256, 512, 1024, 2048, 4096, 8192];
const SNAPS: [u16; 9] = [1, 2, 3, 4, 6, 8, 12, 16, 24];
/// What is written on the buttons over it, and what the display says of them.
pub(crate) const TOOLS: [(&str, &str); 9] = [
    ("<", "Earlier"), (">", "Later"), ("closer", "Fewer counts, larger"), ("wider", "More counts, smaller"), ("snap -", "Events start and stop on finer steps"),
    ("snap +", "Events start and stop on coarser steps"), ("take out", "Take out the selected event"), ("empty layer", "Take out all of the chosen layer's events"),
    ("empty all", "Take out all events"),
];
pub(crate) fn tool(i: usize) -> Rect {
    const X: [f32; 10] = [66.0, 92.0, 118.0, 166.0, 214.0, 262.0, 310.0, 372.0, 446.0, 512.0];
    Rect::from_min_max(pos2(X[i], 148.0), pos2(X[i + 1] - 4.0, 166.0))
}

/// What the mouse does with the event it holds: how far into it, or its end.
#[derive(Clone, Copy, PartialEq)]
enum Grab {
    Move(i32),
    Stop,
    Second,
}

pub(crate) struct Roll {
    pub from: u16,
    pub zoom: usize,
    pub snap: usize,
    /// The selected event and its place in the memory.
    pub chosen: Option<(usize, Event)>,
    /// A button that empties waits for a second click.
    pub sure: u8,
    grab: Option<Grab>,
    /// Where the button went down, until the mouse has moved from there.
    still: Option<Pos2>,
    /// Of the last event that was made or stretched.
    long: u16,
}
impl Default for Roll {
    fn default() -> Self {
        Self { from: 0, zoom: 2, snap: 3, chosen: None, sure: 0, grab: None, still: None, long: 4 }
    }
}

impl Roll {
    pub fn span(&self) -> u16 {
        SPANS[self.zoom]
    }
    pub fn step(&self) -> u16 {
        SNAPS[self.snap]
    }
    pub fn x(&self, count: f32) -> f32 {
        ROLL.min.x + (count - self.from as f32) / self.span() as f32 * ROLL.width()
    }
    fn count(&self, x: f32) -> i32 {
        self.from as i32 + ((x - ROLL.min.x) / ROLL.width() * self.span() as f32).floor() as i32
    }
    pub fn y(first: u8) -> f32 {
        ROLL.max.y - LANE - STEP * (first as f32 + 1.0)
    }
    /// Where an event is drawn, as much of it as can be seen.
    pub fn bar(&self, e: &Event) -> Option<Rect> {
        let (a, b) = (self.x(e.start as f32), self.x(e.stop as f32).max(self.x(e.start as f32) + 2.0));
        let (y, h) = if e.layer == LAYERS - 1 { (ROLL.max.y - LANE + 2.0, LANE - 3.0) } else { (Self::y(e.first), STEP) };
        (b > ROLL.min.x && a < ROLL.max.x).then(|| Rect::from_min_max(pos2(a.max(ROLL.min.x), y), pos2(b.min(ROLL.max.x), y + h)))
    }
    fn first(y: f32) -> u8 {
        ((ROLL.max.y - LANE - y) / STEP).floor().clamp(0.0, (STEPS - 1) as f32) as u8
    }
    pub fn second(y: f32) -> u8 {
        ((SECOND.max.y - y) / SECOND.height() * STEPS as f32).floor().clamp(0.0, (STEPS - 1) as f32) as u8
    }
    fn move_to(&mut self, from: i32) {
        self.from = from.clamp(0, (COUNTS - self.span()) as i32) as u16;
    }
    /// Turns the page when the clock leaves it.
    pub fn follow(&mut self, count: u16, going: bool) {
        if going && self.grab.is_none() && !(self.from..self.from + self.span()).contains(&count) { self.move_to((count / self.span() * self.span()) as i32) }
    }
    /// The button came up.
    pub fn let_go(&mut self) {
        self.grab = None;
    }
    pub fn wheel(&mut self, back: bool, zoom: bool) {
        if zoom { self.closer(back) } else { self.move_to(self.from as i32 + if back { -1 } else { 1 } * (self.span() / 8) as i32) }
    }
    fn closer(&mut self, yes: bool) {
        self.zoom = if yes { self.zoom.saturating_sub(1) } else { (self.zoom + 1).min(SPANS.len() - 1) };
        self.move_to(self.from as i32);
    }

    /// True if an event has changed. `layer`: the one that new events go to.
    pub fn press(&mut self, t: &Tape, part: Part, at: Pos2, layer: u8) -> bool {
        (self.grab, self.still) = (None, Some(at));
        let sure = std::mem::take(&mut self.sure);
        match part {
            Part::Tool(i) => match i {
                0 => self.move_to(self.from as i32 - (self.span() / 2) as i32),
                1 => self.move_to(self.from as i32 + (self.span() / 2) as i32),
                2 => self.closer(true),
                3 => self.closer(false),
                4 => self.snap = self.snap.saturating_sub(1),
                5 => self.snap = (self.snap + 1).min(SNAPS.len() - 1),
                6 => return self.chosen.take().is_some_and(|(i, e)| t.change(i, e, None)),
                _ if sure == i => {
                    t.clear((i == 7).then_some(layer));
                    self.chosen = None;
                    return true;
                }
                _ => self.sure = i,
            },
            Part::Roll => {
                // the layer that is worked on is on top
                let hit = |all: bool| (0..EVENTS).filter_map(|i| Some((i, t.event(i)?))).filter(|(_, e)| all || e.layer == layer)
                    .find(|(_, e)| self.bar(e).is_some_and(|r| r.expand(1.0).contains(at)));
                if let Some((i, e)) = hit(false).or_else(|| hit(true)) {
                    let end = self.x(e.stop as f32);
                    self.grab = Some(if end - at.x < 5.0 && at.x - self.x(e.start as f32) > 4.0 { Grab::Stop } else { Grab::Move(self.count(at.x) - e.start as i32) });
                    self.chosen = Some((i, e));
                    return false;
                }
                let step = self.step() as i32;
                let start = (self.count(at.x).max(0) / step * step).min(COUNTS as i32 - 1) as u16;
                let lane = at.y > ROLL.max.y - LANE;
                let layer = if lane { LAYERS - 1 } else if layer == LAYERS - 1 { 0 } else { layer };
                let stop = (start + if lane { 1 } else { self.long }).min(COUNTS);
                // what the ones before it have, as a rule
                let second = t.events().iter().rfind(|e| e.layer == layer && e.start <= start).map_or(MIDDLE, |e| e.second);
                let e = Event { layer, start, stop, first: if lane { MIDDLE } else { Self::first(at.y) }, second };
                self.chosen = t.add(e).map(|i| (i, e));
                self.grab = self.chosen.map(|_| Grab::Stop).filter(|_| !lane);
                return self.chosen.is_some();
            }
            Part::Second => {
                let near = |e: &Event| (self.x(e.start as f32) - at.x).abs();
                let all = (0..EVENTS).filter_map(|i| Some((i, t.event(i)?))).filter(|(_, e)| e.layer == layer && layer < LAYERS - 1);
                self.chosen = all.min_by(|a, b| near(&a.1).total_cmp(&near(&b.1))).filter(|(_, e)| near(e) < 12.0 || e.holds(self.count(at.x).max(0) as u16));
                (self.grab, self.still) = (self.chosen.map(|_| Grab::Second), None);
                return self.drag(t, part, at);
            }
            _ => {}
        }
        false
    }
    pub fn drag(&mut self, t: &Tape, part: Part, at: Pos2) -> bool {
        let (Some(grab), Some((i, was)), Part::Roll | Part::Second) = (self.grab, self.chosen, part) else { return false };
        // a click is not a drag
        if self.still.is_some_and(|p| (at - p).length() < 3.0) { return false }
        self.still = None;
        let (step, count) = (self.step() as i32, self.count(at.x));
        let on = |c: i32| (c as f32 / step as f32).round() as i32 * step;
        let to = match grab {
            Grab::Move(into) => {
                let long = was.stop - was.start;
                // it keeps its place between the steps until it moves by one
                let start = (was.start as i32 + on(count - into - was.start as i32)).clamp(0, (COUNTS - long) as i32) as u16;
                Event { start, stop: start + long, first: if was.layer == LAYERS - 1 { was.first } else { Self::first(at.y) }, ..was }
            }
            Grab::Stop => {
                let stop = on(count + 1).clamp(was.start as i32 + 1, COUNTS as i32) as u16;
                self.long = stop - was.start;
                Event { stop, ..was }
            }
            Grab::Second => Event { second: Self::second(at.y), ..was },
        };
        if to == was { return false }
        let done = t.change(i, was, Some(to));
        // recorded over or taken out meanwhile
        self.chosen = done.then_some((i, to));
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(r: &Roll, count: f32, first: u8) -> Pos2 {
        pos2(r.x(count), Roll::y(first) + STEP / 2.0)
    }

    #[test]
    fn the_mouse_makes_moves_stretches_and_takes_out_events() {
        let (t, mut r) = (Tape::default(), Roll::default());
        // a click makes one on the step before it, as long as the last
        assert!(r.press(&t, Part::Roll, at(&r, 9.5, 36), 1));
        assert!(!r.drag(&t, Part::Roll, at(&r, 9.6, 36)), "the button is down, and the mouse still");
        assert_eq!(t.text(), "2 8 12 36 24");
        // drawn out in the same move
        assert!(r.drag(&t, Part::Roll, at(&r, 15.5, 50)));
        assert_eq!(t.text(), "2 8 16 36 24");
        // taken in its middle it moves, both ways
        assert!(!r.press(&t, Part::Roll, at(&r, 10.5, 36), 0), "a press alone changes nothing");
        assert!(r.drag(&t, Part::Roll, at(&r, 19.0, 40)));
        assert_eq!(t.text(), "2 16 24 40 24");
        // the strip has its second voltage
        assert!(r.press(&t, Part::Second, pos2(r.x(16.0), SECOND.min.y + 1.0), 1));
        assert_eq!(t.text(), "2 16 24 40 62");
        // the next one takes that over, and its length; the foot is the fourth layer's
        r.press(&t, Part::Roll, at(&r, 32.0, 24), 1);
        r.press(&t, Part::Roll, pos2(r.x(64.5), ROLL.max.y - 4.0), 1);
        assert_eq!(t.text(), "2 16 24 40 62, 2 32 40 24 62, 4 64 65");
        assert!(r.press(&t, Part::Tool(6), Pos2::ZERO, 1));
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn emptying_asks_first_and_one_changed_elsewhere_is_left_alone() {
        let (t, mut r) = (Tape::default(), Roll::default());
        t.load(&Tape::parse("1 0 4 24 24, 2 0 4 24 24").unwrap());
        assert!(!r.press(&t, Part::Tool(7), Pos2::ZERO, 0));
        assert!(!r.press(&t, Part::Tool(2), Pos2::ZERO, 0), "another click between");
        assert!(!r.press(&t, Part::Tool(7), Pos2::ZERO, 0));
        assert!(r.press(&t, Part::Tool(7), Pos2::ZERO, 0));
        assert_eq!(t.text(), "2 0 4 24 24");
        r.press(&t, Part::Roll, at(&r, 1.0, 24), 1);
        t.load(&Tape::parse("3 0 4 24 24").unwrap());
        assert!(!r.drag(&t, Part::Roll, at(&r, 9.0, 30)) && r.chosen.is_none());
        assert_eq!(t.text(), "3 0 4 24 24");
    }

    #[test]
    fn it_turns_the_page_and_stays_in_the_memory() {
        let mut r = Roll::default();
        r.follow(300, true);
        assert_eq!(r.from, 256);
        r.wheel(false, false);
        assert_eq!(r.from, 272);
        for _ in 0..20 { r.wheel(false, true) }
        assert_eq!((r.from, r.span()), (0, 8192));
        for _ in 0..20 { r.wheel(true, true) }
        r.follow(8191, true);
        assert_eq!((r.from, r.span()), (8160, 32));
        r.wheel(false, false);
        assert_eq!(r.from, 8160);
    }

    #[test]
    fn the_page_follows_the_clock_again_after_a_click() {
        let (t, mut r) = (Tape::default(), Roll::default());
        r.press(&t, Part::Roll, at(&r, 9.5, 36), 1);
        r.follow(1000, true);
        assert_eq!(r.from, 0, "not under the mouse");
        r.let_go();
        r.follow(1000, true);
        assert_eq!(r.from, 896);
    }
}
