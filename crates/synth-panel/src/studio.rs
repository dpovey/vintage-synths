//! The studio look: a console with a great many modules, and two pin matrices too large for it to show at a size to work at. So it has pages:
//! the console with both matrices small, and each matrix by itself with a panel beside it that finds, lists and follows its pins. What is
//! selected is a module; the same one stays selected from page to page.

use super::*;
use crate::clock::Instant;
use std::time::Duration;
use synth_surface::cables::{Cable, PINS};
pub(crate) use roll::*;

mod roll;

pub const CONSOLE: u8 = 0;
pub const SIGNALS: u8 = 1;
pub const VOLTAGES: u8 = 2;
pub const SEQUENCER: u8 = 3;
pub(crate) const PAGES: [&str; 4] = ["CONSOLE", "SIGNAL PINS", "VOLTAGE PINS", "SEQUENCER"];

// what the engine puts on the `Screen`: the channels' meters, the envelopes' lamps, the frequency meter, the sequencer's count, which way it goes and
// whether it records, how many traces the oscilloscope has (3: one against the other), and those
pub const METERS: usize = 0;
pub const LAMPS: usize = 8;
pub const HERTZ: usize = 11;
pub const COUNT: usize = 12;
pub const GOING: usize = 13;
pub const RECORDS: usize = 14;
pub const SCOPE: usize = 15;
/// The counts to a beat.
pub const BEAT: usize = 16;
pub const TRACES: usize = 17;
/// Points of a trace.
pub const TRACE: usize = 128;

/// What a synth tells the look about its jacks.
pub struct Studio {
    pub modules: &'static [Module],
    /// One for each jack, in their order.
    pub places: &'static [Place],
    /// The sequencer's module, whose settings its page has too.
    pub sequencer: u8,
    /// The switch that makes the meters show levels.
    pub levels: u16,
    /// The sequencer's choice of a layer, and the one that runs it, which the mouse wheel must not turn.
    pub layer: u16,
    pub run: u16,
}
impl PartialEq for Studio {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
pub struct Module {
    pub name: &'static str,
    /// Neighbours of one family stand without a gap.
    pub family: u8,
}
pub struct Place {
    /// Printed beside its row or column.
    pub number: u8,
    pub module: u8,
}

/// What the mouse can be on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Page(u8),
    /// A module's plate on the console, or its name somewhere else.
    Module(u8),
    /// A hole, by the numbers of its two jacks.
    Hole(u8, u8),
    /// A row's or a column's name.
    Line(u8),
    Pin(u8),
    Search,
    Lens,
    /// The small map beside an enlarged matrix.
    Map,
    /// Pins, or modules, in the list.
    Tab(u8),
    /// The pin of a line in the list, and the cross that takes it out.
    Pinned(u8, u8),
    Take(u8, u8),
    List,
    /// The sequencer's page: its events, the strip of second voltages under them, and its buttons.
    Roll,
    Second,
    Tool(u8),
}
impl Part {
    pub(crate) fn number(self) -> u32 {
        let (k, a, b) = match self {
            Part::Page(p) => (1, p, 0), Part::Module(m) => (2, m, 0), Part::Hole(o, i) => (3, o, i), Part::Line(j) => (4, j, 0), Part::Pin(k) => (5, k, 0),
            Part::Search => (6, 0, 0), Part::Lens => (7, 0, 0), Part::Map => (8, 0, 0), Part::Tab(t) => (9, t, 0), Part::Pinned(o, i) => (10, o, i),
            Part::Take(o, i) => (11, o, i), Part::List => (12, 0, 0), Part::Roll => (13, 0, 0),
            Part::Second => (14, 0, 0), Part::Tool(t) => (15, t, 0),
        };
        k << 16 | (a as u32) << 8 | b as u32
    }
}

/// What an open window remembers of it.
#[derive(Default)]
pub(crate) struct Desk {
    pub page: u8,
    pub module: Option<u8>,
    pub search: String,
    pub typing: bool,
    /// The first row and column that an enlarged matrix shows.
    pub lens: Option<[usize; 2]>,
    /// Lines of the list that are above its top.
    pub scroll: usize,
    pub modules: bool,
    /// The hole that was last found in the list.
    pub spot: Option<(u8, u8)>,
    pub roll: Roll,
    /// What moves by itself, as it is drawn, and when it was last looked at.
    moving: Option<(Instant, Vec<u32>)>,
}
/// Meters, traces and the clock are drawn no more often than this: each time costs a drawing of all controls.
const EVERY: Duration = Duration::from_millis(40);
impl Desk {
    /// Whether what moves by itself on the page that is open is no longer as it was drawn.
    pub fn moved(&mut self, sh: &Shared) -> bool {
        if self.moving.as_ref().is_some_and(|(at, _)| at.elapsed() < EVERY) { return false }
        let was = self.moving.take();
        self.look(sh);
        was.map(|w| w.1) != self.moving.as_ref().map(|m| m.1.clone())
    }
    /// It is drawn now, for whatever reason.
    pub fn look(&mut self, sh: &Shared) {
        let mut now = Vec::new();
        let s = &sh.screen;
        let mut see = |from: usize, to: usize| now.extend((from..to).map(|i| s.get(i).to_bits()));
        match self.page {
            CONSOLE => see(METERS, if s.get(SCOPE) > 0.0 { TRACES + 2 * TRACE } else { TRACES }),
            SEQUENCER => {
                self.roll.follow(s.get(COUNT) as u16, s.get(GOING) != 0.0);
                see(COUNT, TRACES);
            }
            _ => {}
        }
        self.moving = Some((Instant::now(), now));
    }
    pub fn digest(&self, now: &mut Vec<u32>) {
        let lens = self.lens.map_or(0, |l| 1 + l[0] as u32 + 256 * l[1] as u32);
        now.extend([self.page as u32 | self.typing as u32 * 256 | self.modules as u32 * 512, self.module.map_or(999, u32::from), lens, self.scroll as u32,
            self.spot.map_or(0, |(o, i)| 1 + o as u32 * 256 + i as u32)]);
        now.extend(self.search.bytes().map(u32::from));
        let r = &self.roll;
        now.extend([r.from as u32 | (r.zoom as u32) << 16 | (r.snap as u32) << 24, r.chosen.map_or(999, |c| c.0 as u32) | (r.sure as u32) << 16]);
    }
}

// the page of a matrix: its names, its holes, and the panel beside it
pub(crate) const TOP: f32 = 38.0;
pub(crate) const FOOT: f32 = 678.0;
const FIELD: Rect = Rect::from_min_max(pos2(156.0, 146.0), pos2(966.0, 672.0));
const GAP: f32 = 4.0;
const SIDE: Rect = Rect::from_min_max(pos2(982.0, 42.0), pos2(1348.0, 676.0));
pub(crate) const SEARCH: Rect = Rect::from_min_max(pos2(982.0, 42.0), pos2(1348.0, 64.0));
pub(crate) const STORE: Pos2 = pos2(994.0, 80.0);
pub(crate) const APART: f32 = 62.0;
pub(crate) const LENS: Rect = Rect::from_min_max(pos2(1248.0, 70.0), pos2(1348.0, 90.0));
pub(crate) const TABS: [Rect; 2] = [Rect::from_min_max(pos2(982.0, 98.0), pos2(1163.0, 116.0)), Rect::from_min_max(pos2(1167.0, 98.0), pos2(1348.0, 116.0))];
pub(crate) const LIST: Rect = Rect::from_min_max(pos2(982.0, 120.0), pos2(1348.0, 354.0));
pub(crate) const FOLLOW: Rect = Rect::from_min_max(pos2(982.0, 362.0), pos2(1348.0, 576.0));
pub(crate) const DOCK: Rect = Rect::from_min_max(pos2(982.0, 582.0), pos2(1348.0, 676.0));
/// Where the enlarged matrix's map goes: over the corner between the names.
pub(crate) const MAP: Rect = Rect::from_min_max(pos2(16.0, 44.0), pos2(142.0, 138.0));
/// The two on the console.
pub(crate) const SMALL: [Rect; 2] = [Rect::from_min_max(pos2(12.0, 428.0), pos2(282.0, 676.0)), Rect::from_min_max(pos2(288.0, 428.0), pos2(558.0, 676.0))];
const LINE: f32 = 13.0;
const TAB_W: f32 = 104.0;
pub(crate) fn tab(i: usize) -> Rect {
    Rect::from_min_size(pos2(170.0 + (TAB_W + 4.0) * i as f32, 7.0), vec2(TAB_W, 24.0))
}

/// A row or a column where it is drawn.
#[derive(Clone, Copy)]
pub(crate) struct Line {
    pub jack: u8,
    pub mid: f32,
}
/// A matrix as it lies on the page.
pub(crate) struct Sheet {
    pub rows: Vec<Line>,
    pub columns: Vec<Line>,
    /// From one row to the next, and from one column to the next.
    pub pitch: Vec2,
    pub field: Rect,
}
impl Studio {
    /// `lens`: twice as large, from this row and column on.
    pub(crate) fn sheet(&self, b: &Board, which: u8, field: Rect, gap: f32, lens: Option<[usize; 2]>) -> Sheet {
        let line = |out: bool, from: f32, long: f32, first: Option<usize>| {
            let jacks: Vec<u8> = b.side(which, out).map(|j| j as u8).collect();
            if jacks.is_empty() { return (Vec::new(), 1.0) }
            let family = |j: u8| self.modules[self.places[j as usize].module as usize].family;
            let gaps = |upto: usize| jacks[..=upto].windows(2).filter(|w| family(w[0]) != family(w[1])).count() as f32;
            let n = jacks.len();
            let pitch = (long - gap * gaps(n - 1)) / n as f32 * if first.is_some() { 2.0 } else { 1.0 };
            let place = |k: usize| from + (k as f32 + 0.5) * pitch + gap * gaps(k);
            let off = first.map_or(0.0, |f| place(f.min(n - 1)) - pitch / 2.0 - from);
            let lines: Vec<Line> = jacks.iter().enumerate().map(|(k, j)| Line { jack: *j, mid: place(k) - off }).filter(|l| l.mid - pitch / 2.0 > from - 0.1 && l.mid + pitch / 2.0 < from + long + 0.1).collect();
            (lines, pitch)
        };
        let (rows, y) = line(true, field.min.y, field.height(), lens.map(|l| l[0]));
        let (columns, x) = line(false, field.min.x, field.width(), lens.map(|l| l[1]));
        Sheet { rows, columns, pitch: vec2(x, y), field }
    }
    /// The layer that is worked on, from 0.
    pub(crate) fn layer(&self, ps: &[P1]) -> u8 {
        (ps[self.layer as usize].value() * (synth_surface::tape::LAYERS - 1) as f32).round() as u8
    }
    pub(crate) fn page(&self, b: &Board, d: &Desk) -> Sheet {
        self.sheet(b, d.page - SIGNALS, FIELD, GAP, d.lens)
    }
    pub(crate) fn module(&self, jack: usize) -> u8 {
        self.places[jack].module
    }
    /// The modules a module's sound and voltages come from, over any number of others, or go to: a bit for each.
    pub(crate) fn reach(&self, cables: &[Cable], from: u8, forward: bool) -> u64 {
        let mut found = 0u64;
        let mut todo = vec![from];
        while let Some(m) = todo.pop() {
            for (o, i, _) in cables {
                let (a, b) = (self.module(*o), self.module(*i));
                let (here, there) = if forward { (a, b) } else { (b, a) };
                if here == m && found >> there & 1 == 0 {
                    found |= 1 << there;
                    todo.push(there);
                }
            }
        }
        found
    }
    /// The lines of the list, as many as there are: what each says and what a click on it does.
    pub(crate) fn lines(&self, b: &Board, cables: &[Cable], d: &Desk) -> Vec<(String, Part)> {
        let jacks = b.jacks();
        if !d.search.is_empty() {
            let hits = |name: &str| {
                let name = name.to_lowercase();
                d.search.to_lowercase().split_whitespace().all(|w| name.contains(w))
            };
            let modules = self.modules.iter().enumerate().filter(|m| hits(m.1.name)).map(|(i, m)| (m.name.to_string(), Part::Module(i as u8)));
            let lines = jacks.iter().enumerate().filter(|j| hits(j.1.name)).map(|(i, j)| {
                let what = match (j.board, j.out) { (0, true) => "signal row", (0, false) => "signal column", (_, true) => "voltage row", (_, false) => "voltage column" };
                (format!("{}   {what} {}", j.name, self.places[i].number), Part::Line(i as u8))
            });
            return modules.chain(lines).collect();
        }
        if d.modules { return self.modules.iter().enumerate().map(|(i, m)| (m.name.to_string(), Part::Module(i as u8))).collect() }
        cables.iter().copied().filter(|c| jacks[c.0].board == d.page - SIGNALS)
            .map(|(o, i, k)| (format!("{}  >  {}{}", jacks[o].name, jacks[i].name, if k == 0 { String::new() } else { format!("  ({})", PINS[k as usize]) }), Part::Pinned(o as u8, i as u8))).collect()
    }
    /// How many columns the list has now, and where a line of it goes.
    pub(crate) fn slot(d: &Desk, k: usize) -> Option<Rect> {
        let columns = if d.modules && d.search.is_empty() { 3 } else { 1 };
        let rows = (LIST.height() / LINE) as usize;
        let k = k.checked_sub(d.scroll * columns)?;
        // modules are read down their columns
        let (r, c) = if columns > 1 { (k % rows, k / rows) } else { (k, 0) };
        let w = LIST.width() / columns as f32;
        (r < rows && c < columns).then(|| Rect::from_min_size(LIST.min + vec2(c as f32 * w, r as f32 * LINE), vec2(w, LINE)))
    }
    /// What goes into the selected module, and what comes out of it, with the module at the other end.
    pub(crate) fn ends(&self, all: &[Cable], m: u8) -> [Vec<Cable>; 2] {
        [all.iter().copied().filter(|c| self.module(c.1) == m).collect(), all.iter().copied().filter(|c| self.module(c.0) == m).collect()]
    }
}
/// The follower's lines: `side` 0 for what comes in, 1 for what goes out.
pub(crate) fn end(side: usize, k: usize) -> Rect {
    let w = FOLLOW.width() / 2.0;
    Rect::from_min_size(FOLLOW.min + vec2(side as f32 * w, 44.0 + 21.0 * k as f32), vec2(w, 20.0))
}
pub(crate) const ENDS: usize = 8;

pub(crate) fn at(s: &Studio, b: &Board, l: &Layout, d: &Desk, p: Pos2) -> Option<Part> {
    if let Some(i) = (0..PAGES.len()).find(|i| tab(*i).contains(p)) { return Some(Part::Page(i as u8)) }
    if d.page == CONSOLE {
        if let Some(i) = SMALL.iter().position(|r| r.contains(p)) { return Some(Part::Page(SIGNALS + i as u8)) }
        return l.modules.iter().find(|m| m.1.contains(p)).map(|m| Part::Module(m.0));
    }
    if d.page == SEQUENCER {
        if let Some(i) = (0..TOOLS.len()).find(|i| tool(*i).contains(p)) { return Some(Part::Tool(i as u8)) }
        return if ROLL.contains(p) { Some(Part::Roll) } else if SECOND.contains(p) { Some(Part::Second) } else { None };
    }
    if SIDE.contains(p) {
        if SEARCH.contains(p) { return Some(Part::Search) }
        if LENS.contains(p) { return Some(Part::Lens) }
        let k = (p.x - STORE.x) / APART + 0.15;
        if (p.y - STORE.y).abs() < 10.0 && (0.0..PINS.len() as f32).contains(&k) { return Some(Part::Pin(k as u8)) }
        if let Some(i) = TABS.iter().position(|r| r.contains(p)) { return Some(Part::Tab(i as u8)) }
        if LIST.contains(p) {
            for (k, (_, part)) in s.lines(b, &b.cables(), d).into_iter().enumerate() {
                if let Some(r) = Studio::slot(d, k).filter(|r| r.contains(p)) {
                    return Some(match part { Part::Pinned(o, i) if p.x > r.max.x - 16.0 => Part::Take(o, i), part => part });
                }
            }
            return Some(Part::List);
        }
        if let Some(m) = d.module && FOLLOW.contains(p) {
            for (side, ends) in s.ends(&b.cables(), m).iter().enumerate() {
                for (k, c) in ends.iter().take(ENDS).enumerate() { if end(side, k).contains(p) { return Some(Part::Module(s.module(if side == 0 { c.0 } else { c.1 }))) } }
            }
        }
        return None;
    }
    if d.lens.is_some() && MAP.contains(p) { return Some(Part::Map) }
    let sheet = s.page(b, d);
    let row = sheet.rows.iter().find(|r| (r.mid - p.y).abs() <= sheet.pitch.y / 2.0);
    let column = sheet.columns.iter().find(|c| (c.mid - p.x).abs() <= sheet.pitch.x / 2.0);
    match (row, column) {
        (Some(r), Some(c)) => Some(Part::Hole(r.jack, c.jack)),
        (Some(r), None) if p.x < sheet.field.min.x => Some(Part::Line(r.jack)),
        (None, Some(c)) if p.y < sheet.field.min.y && p.y > TOP => Some(Part::Line(c.jack)),
        _ => None,
    }
}

/// Moves the enlarged part so that this jack is in it, near the middle.
fn show(s: &Studio, b: &Board, d: &mut Desk, jack: u8) {
    let j = b.jacks()[jack as usize];
    d.page = SIGNALS + j.board;
    let Some(mut lens) = d.lens else { return };
    let here = s.page(b, d);
    let (lines, k) = if j.out { (&here.rows, 0) } else { (&here.columns, 1) };
    if !lines.iter().any(|l| l.jack == jack) {
        let nth = b.side(j.board, j.out).position(|x| x == jack as usize).unwrap_or(0);
        lens[k] = nth.saturating_sub(lines.len() / 2);
        d.lens = Some(lens);
        hold(b, d);
    }
}
/// Keeps the enlarged part within the matrix.
fn hold(b: &Board, d: &mut Desk) {
    let which = d.page - SIGNALS;
    if let Some(l) = &mut d.lens {
        for (k, out) in [(0, true), (1, false)] { l[k] = l[k].min(b.side(which, out).count().div_ceil(2)) }
    }
}
fn to_map(b: &Board, d: &mut Desk, p: Pos2) {
    let which = d.page - SIGNALS;
    let n = [b.side(which, true).count() as f32, b.side(which, false).count() as f32];
    let t = (p - MAP.min) / MAP.size();
    d.lens = Some([(t.y * n[0] - n[0] / 4.0).max(0.0) as usize, (t.x * n[1] - n[1] / 4.0).max(0.0) as usize]);
    hold(b, d);
}

pub(crate) fn press<P: Params>(set: &ParamSetter, ed: &Editor<P>, s: &Studio, ps: &[P1], v: &mut View, part: Part, at: Pos2) {
    let (b, colour) = (&*ed.cables, v.pin);
    let d = &mut v.studio;
    d.typing = part == Part::Search;
    match part {
        Part::Page(p) => {
            (d.page, d.scroll, d.spot) = (p, 0, None);
            if (SIGNALS..=VOLTAGES).contains(&p) { hold(b, d) }
        }
        // on the console a second click lets it go
        Part::Module(m) => d.module = if d.page == CONSOLE && d.module == Some(m) { None } else { Some(m) },
        Part::Line(j) => {
            d.module = Some(s.module(j as usize));
            show(s, b, d, j);
        }
        Part::Hole(o, i) => {
            cables::turn(b, o as usize, i as usize, colour);
            (d.spot, d.module) = (None, Some(s.module(o as usize)));
            cables::changed(set, ps);
        }
        Part::Take(o, i) => {
            b.pull(o as usize, i as usize);
            d.spot = None;
            cables::changed(set, ps);
        }
        Part::Pinned(o, i) => {
            (d.spot, d.module) = (Some((o, i)), Some(s.module(o as usize)));
            show(s, b, d, o);
            show(s, b, d, i);
        }
        Part::Pin(k) => v.pin = k,
        Part::Search => {}
        Part::Lens => d.lens = if d.lens.is_some() { None } else { Some([0, 0]) },
        Part::Map => to_map(b, d, at),
        Part::Tab(t) => (d.modules, d.scroll, d.search) = (t == 1, 0, String::new()),
        Part::List => {}
        Part::Roll | Part::Second | Part::Tool(_) => {
            let layer = s.layer(ps);
            if let Some(t) = &ed.surface.tape && d.roll.press(t, part, at, layer) { cables::changed(set, ps) }
        }
    }
}
/// True if it changed something that a project saves.
pub(crate) fn drag(b: &Board, sh: &Shared, d: &mut Desk, part: Part, at: Pos2) -> bool {
    if part == Part::Map { to_map(b, d, at) }
    sh.tape.as_ref().is_some_and(|t| d.roll.drag(t, part, at))
}
/// Over the list it scrolls, and over an enlarged matrix it moves it: up and down, or sideways with Shift.
pub(crate) fn wheel(s: &Studio, b: &Board, d: &mut Desk, over: Option<Part>, by: f32, sideways: bool) {
    let back = by > 0.0;
    let step = |x: usize| if back { x.saturating_sub(1) } else { x + 1 };
    match over {
        Some(Part::List | Part::Pinned(..) | Part::Take(..)) => scroll(s, b, d, back),
        Some(Part::Roll | Part::Second) => d.roll.wheel(back, sideways),
        Some(Part::Module(_) | Part::Line(_)) if !d.search.is_empty() => scroll(s, b, d, back),
        Some(Part::Hole(..) | Part::Line(_)) => if let Some(l) = &mut d.lens {
            let k = sideways as usize;
            l[k] = step(l[k]);
            hold(b, d);
        }
        _ => {}
    }
}
fn scroll(s: &Studio, b: &Board, d: &mut Desk, back: bool) {
    if d.modules && d.search.is_empty() { return }
    d.scroll = if back { d.scroll.saturating_sub(1) } else { d.scroll + 1 };
    within(s, b, d);
}
/// The list may have become shorter than where it was scrolled to.
pub(crate) fn within(s: &Studio, b: &Board, d: &mut Desk) {
    if d.scroll > 0 { d.scroll = d.scroll.min(s.lines(b, &b.cables(), d).len().saturating_sub((LIST.height() / LINE) as usize)) }
}
/// Keys typed while the search has the keyboard. The window passes them on only while something of egui's has the focus.
pub(crate) fn typed(ctx: &egui::Context, d: &mut Desk) {
    let id = egui::Id::new("studio search");
    if !d.typing {
        ctx.memory_mut(|m| m.surrender_focus(id));
        return;
    }
    // egui takes the focus from an item that a pass doesn't use, and the keys typed until it was back would go to the host
    ctx.check_for_id_clash(id, SEARCH, "");
    ctx.memory_mut(|m| m.request_focus(id));
    let was = d.search.len();
    ctx.input(|i| for e in &i.events {
        match e {
            egui::Event::Text(t) => d.search.extend(t.chars().filter(|c| !c.is_control()).take(40usize.saturating_sub(d.search.len()))),
            egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => { d.search.pop(); }
            egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => d.typing = false,
            egui::Event::Key { key: egui::Key::Escape, pressed: true, .. } => (d.typing, d.search) = (false, String::new()),
            _ => {}
        }
    });
    if d.search.len() != was { d.scroll = 0 }
}

/// What the display says about the part the mouse is on.
pub(crate) fn says(s: &Studio, b: &Board, part: Part) -> Option<String> {
    let name = |j: u8| b.jacks()[j as usize].name;
    match part {
        Part::Hole(o, i) | Part::Pinned(o, i) => {
            let pin = b.pin(o as usize, i as usize).map_or(String::new(), |k| format!("   {} pin", PINS[k as usize]));
            Some(format!("{} > {}{pin}", name(o), name(i)))
        }
        Part::Take(o, i) => Some(format!("Take out {} > {}", name(o), name(i))),
        Part::Line(j) => Some(name(j).into()),
        Part::Module(m) => Some(s.modules[m as usize].name.into()),
        Part::Pin(k) => Some(["White pins: as strong as the original's", "Red pins: the same, to mark some", "Green pins: a fifth as strong"][k as usize].into()),
        Part::Search => Some("Find a module, a row or a column by name".into()),
        Part::Roll => Some("Click to add an event, or drag one or its end".into()),
        Part::Second => Some("Second voltages: drag one up or down".into()),
        Part::Tool(t) => Some(TOOLS[t as usize].1.into()),
        Part::Lens => Some("Twice as large, a part at a time".into()),
        _ => None,
    }
}

/// The selected module's controls again, beside its pins.
pub(super) fn dock(controls: &[(u8, Placed)], module: u8) -> Vec<Placed> {
    let mine: Vec<&Placed> = controls.iter().filter(|c| c.0 == module).map(|c| &c.1).collect();
    let across = if mine.len() > 10 { 10 } else { mine.len().max(5) };
    let mut all = Vec::new();
    let mut put = |index: usize, label: &'static str, kind: Kind, accent: Color32| {
        let k = all.len();
        let cell = vec2(DOCK.width() / across as f32, 44.0);
        let mid = DOCK.min + vec2((k % across) as f32 * cell.x + cell.x / 2.0, if mine.len() > 10 { 20.0 } else { 46.0 } + (k / across) as f32 * cell.y);
        all.push(Placed { index, kind, label, rect: Rect::from_center_size(mid, vec2(cell.x.min(40.0), 38.0)), x: mid.x, accent, grouped: false, skin: Skin::Plain });
    };
    for c in &mine {
        match c.kind {
            Kind::Stick(y) => {
                put(c.index, "stick x", Kind::Knob, c.accent);
                put(y, "stick y", Kind::Knob, c.accent);
            }
            Kind::Fader | Kind::Choice(_) => put(c.index, c.label, Kind::Knob, c.accent),
            k => put(c.index, c.label, k, c.accent),
        }
    }
    all
}

/// The sequencer's controls again, on its page: what it does in one row, and its ranges in another.
pub(super) fn strip(controls: Vec<(u8, Placed)>, module: u8) -> Vec<Placed> {
    // the ranges come first on the console too: ten of them
    let mut others = 0.0;
    controls.into_iter().filter(|c| c.0 == module).enumerate().map(|(i, (_, mut c))| {
        const W: f32 = 92.0;
        let range = i < 10;
        let x = 330.0 + W * if range { i as f32 + 0.5 } else {
            let wide = if matches!(c.kind, Kind::Choice(_)) { 2.0 } else { 1.0 };
            others += wide;
            others - wide / 2.0
        };
        let y = if range { 112.0 } else { 62.0 };
        (c.rect, c.x) = (Rect::from_center_size(pos2(x, y), draw::studio::reach(c.kind)), x);
        c
    }).collect()
}
