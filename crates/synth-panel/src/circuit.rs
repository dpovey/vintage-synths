//! A circuit that the player may change, in the panel's own window: the drawing of it, a side with what the chosen part may be, and the unit's own knobs below.
//! It stands where the panel was, and everything that it knows of a unit is in a `Wiring`. `notes/live-circuits.md` has the design.
//!
//! Everything is done with the left button: click a part or a wire, then a button at the side. Drag the slider or a knob, with Shift for fine; click a value to type it, then
//! Return takes it and Escape doesn't. Scroll over the drawing to come nearer, and drag its paper to move it.
//!
//! `picture` says what there is to see and, in the same breath, where the mouse finds it. So nothing can be drawn in one place and clicked in another.

pub(super) mod check;
mod picture;
#[cfg(test)]
mod tests;
mod values;

use super::{screen, *};
use picture::{Picture, paint};
use std::sync::{OnceLock, atomic::AtomicBool};
use synth_dsp::{
    breadboard::{Change, Changes, GROUND, Kind as Is, Left, List, Shown as Seen, Workbench, read_changes},
    fx::Effect,
};
use synth_schematic::{Item, Sheet};

/// What the editor has to know of a unit: its parts, how they are drawn, and what there is to say about them.
pub struct Wiring {
    pub parts: fn() -> List,
    pub drawing: &'static [Item],
    /// Each pot of the list, with the parameter that turns it.
    pub knobs: &'static [(&'static str, usize)],
    /// What each part is there for, in a sentence or two. A part without one fails the unit's test.
    pub about: &'static [(&'static str, &'static str)],
    pub ready: &'static [Ready],
    /// Where the panel has the button that opens the circuit, and the mark that it isn't the original: their middles.
    pub places: [(f32, f32); 2],
    /// The sound, with a circuit that the workbench changes: at a sample rate, with the knobs where they are.
    pub live: fn(&Arc<Workbench>, f32, &[f32]) -> Box<dyn Effect>,
    /// How much is left of each pot with the knobs there, in the list's order.
    pub turns: fn(&[f32]) -> Vec<f64>,
}
/// A change that is known by a name.
pub struct Ready {
    pub name: &'static str,
    /// What is heard, and then why.
    pub does: &'static str,
    pub why: &'static str,
    /// Who says so, for a person to look up.
    pub source: &'static str,
    /// As a project has it (`write_changes`), without its first line. It adds no parts.
    pub text: &'static str,
}
impl Ready {
    fn changes(&self, stock: &List) -> Changes {
        read_changes(self.text, stock).0
    }
    fn is_in(&self, stock: &List, now: &Changes) -> bool {
        self.changes(stock).iter().all(|o| now.contains(o)) && now.iter().filter(|c| self.is_about(stock, &c.0)).count() == self.changes(stock).len()
    }
    fn is_about(&self, stock: &List, part: &str) -> bool {
        self.changes(stock).iter().any(|o| o.0 == part)
    }
    /// These changes without what they say about its parts.
    fn take(&self, stock: &List, now: &Changes) -> Changes {
        now.iter().filter(|c| !self.is_about(stock, &c.0)).cloned().collect()
    }
}
impl Wiring {
    /// Whether this one of the ready-made changes is in, and isn't only a piece of another that is.
    fn has(&self, i: usize, stock: &List, now: &Changes) -> bool {
        let own = self.ready[i].changes(stock);
        let piece = |r: &Ready| { let all = r.changes(stock); all.len() > own.len() && own.iter().all(|o| all.contains(o)) && r.is_in(stock, now) };
        self.ready[i].is_in(stock, now) && !self.ready.iter().any(piece)
    }
    /// These changes with that one too. Another that is in and is about one of its parts goes as a whole.
    fn put(&self, i: usize, stock: &List, now: &Changes) -> Changes {
        let own = self.ready[i].changes(stock);
        let without = (0..self.ready.len()).filter(|j| self.has(*j, stock, now) && own.iter().any(|o| self.ready[*j].is_about(stock, &o.0))).fold(now.clone(), |now, j| self.ready[j].take(stock, &now));
        self.ready[i].take(stock, &without).into_iter().chain(own).collect()
    }
}

/// A unit's circuit, for its sound, its project and its window. One for each plug-in that is loaded.
pub struct Circuit {
    pub wiring: &'static Wiring,
    pub bench: Arc<Workbench>,
    sheet: OnceLock<Sheet>,
    /// The window shows it, and not the panel. Here and not in the window, which may be closed and opened meanwhile.
    open: AtomicBool,
    /// How large the window was before, and what was asked for.
    before: Mutex<Option<(u32, u32)>>,
}
impl Circuit {
    pub fn new(wiring: &'static Wiring) -> Arc<Self> {
        Arc::new(Self { wiring, bench: Workbench::new((wiring.parts)()), sheet: OnceLock::new(), open: AtomicBool::new(false), before: Mutex::default() })
    }
    pub fn is_open(&self) -> bool {
        self.open.load(Relaxed)
    }
    /// What the project keeps as its window's size: the panel's, also while the circuit is shown.
    pub fn panel_size(&self, window: &EguiState) -> (u32, u32) {
        self.before.lock().unwrap().unwrap_or(window.size())
    }
    /// A project has come with its panel's size, which has to wait while the circuit is shown. Otherwise false, and the window is to have it.
    pub fn waits(&self, size: (u32, u32)) -> bool {
        self.before.lock().unwrap().as_mut().map(|b| *b = size).is_some()
    }
    fn sheet(&self) -> &Sheet {
        self.sheet.get_or_init(|| Sheet::listed(self.bench.stock(), self.wiring.drawing).expect("the unit's test draws it"))
    }
    /// Shows it, in a window with room for it if the host allows one.
    pub fn show(&self, window: &EguiState, panel: (u32, u32)) {
        self.open.store(true, Relaxed);
        let now = window.size();
        *self.before.lock().unwrap() = Some(now);
        let k = screen::fit((now.0 as f32 / panel.0 as f32).clamp(0.85, 1.25), SIZE.1 as f32, screen::height());
        window.set_requested_size(((SIZE.0 as f32 * k) as u32, (SIZE.1 as f32 * k) as u32));
    }
    fn close(&self, window: &EguiState, panel: (u32, u32)) {
        self.open.store(false, Relaxed);
        window.set_requested_size(self.before.lock().unwrap().take().unwrap_or(panel));
    }
}
/// The thread of the workbench runs code that goes with the plug-in.
impl Drop for Circuit {
    fn drop(&mut self) {
        self.bench.stop();
    }
}

/// The window that it asks for.
pub const SIZE: (u32, u32) = (1120, 740);
/// It gets no smaller than this, however small the window is: it has less room instead.
const SMALLEST: f32 = 0.75;

#[derive(Clone, PartialEq, Debug)]
enum Pick {
    Part(String),
    Net(String),
}
/// What the next clicks on wires are for.
#[derive(Clone, PartialEq, Debug)]
enum Ask {
    /// A new part with these ends so far.
    Add(Is, Vec<String>),
    /// This end of a part goes elsewhere.
    Move(String, usize),
}

/// What the mouse can be on.
#[derive(Clone, PartialEq, Debug)]
enum Spot {
    Close, Undo, Redo, Even, Stock,
    /// Nearer, further, all of it.
    Nearer, Further, Fit,
    /// The drawing where nothing is, and the side.
    Paper, Side,
    Part(String), Net(String),
    /// Back to nothing chosen; out of a question.
    Leave, Cancel,
    Slide, Value,
    Type(Is),
    Out, Bridge, Back,
    Move(usize),
    /// A new part of this kind: one end at the chosen wire, beside the chosen part, or in line with it.
    Add(Is), Beside(Is), Series(Is),
    /// More about a ready-made change; that change in or out.
    Ready(usize), Try(usize),
    Knob(usize), Press(usize),
    Corner,
}

struct Grab {
    spot: Spot,
    from: Pos2,
    /// The value, the place on a slider or where the paper was.
    value: f32,
    pan: Vec2,
    fine: bool,
    /// Where the mouse was last. Outside the window nobody knows, and a drag goes on all the same.
    last: Pos2,
    /// A change was taken, and the next one belongs to it: they can be undone together.
    begun: bool,
    resize: Option<Vec2>,
}

/// What one window knows of it.
#[derive(Default)]
pub(super) struct Desk {
    pick: Option<Pick>,
    ask: Option<Ask>,
    /// What is being typed for the chosen part's value.
    typing: Option<String>,
    /// What was typed last and is no value, with what one looks like.
    misread: Option<(String, &'static str)>,
    ready: Option<usize>,
    /// How much nearer than the whole drawing, as a power of 2, and by how much it is moved.
    near: f32,
    pan: Vec2,
    scroll: f32,
    hover: Option<Spot>,
    grab: Option<Grab>,
    last_click: Option<(Spot, Instant)>,
    seen: Option<(u32, Seen)>,
    /// The changes that the host has heard of.
    told: Option<(Changes, bool, Left)>,
    picture: Picture,
    drawn: Option<Key>,
}
/// All that a picture depends on.
#[derive(Clone, PartialEq)]
struct Key {
    version: u32,
    values: Vec<u32>,
    /// The window's, and how many pixels make a point.
    size: (Vec2, f32),
    at: (f32, Vec2, f32),
    pick: Option<Pick>,
    ask: Option<Ask>,
    typing: Option<String>,
    misread: Option<(String, &'static str)>,
    ready: Option<usize>,
    hover: Option<Spot>,
    resize: Option<Vec2>,
}

/// Mouse, keys and picture, in place of the panel's own.
pub(super) fn frame<P: Params>(ctx: &egui::Context, s: &ParamSetter, ed: &Editor<P>, ps: &[P1], c: &Circuit, d: &mut Desk) {
    let full = ctx.screen_rect().size();
    let k = (full.x / SIZE.0 as f32).min(full.y / SIZE.1 as f32).max(SMALLEST);
    let size = full / k;
    c.bench.open();
    look(c, d);
    input(ctx, s, ed, ps, c, d, k);
    let busy = look(c, d);
    if !c.is_open() {
        *d = Desk { near: d.near, pan: d.pan, ready: d.ready, told: d.told.take(), ..Desk::default() };
        return;
    }
    // what the thread does is seen only by looking: soon while it is at it, now and then while it may have to take something back
    if busy { ctx.request_repaint_after(std::time::Duration::from_millis(30)) } else if c.bench.is_changed() { ctx.request_repaint_after(std::time::Duration::from_millis(250)) }
    let key = Key {
        version: c.bench.version(), values: ps.iter().map(|p| p.value().to_bits()).collect(), size: (full, ctx.pixels_per_point()), at: (d.near, d.pan, d.scroll), pick: d.pick.clone(), ask: d.ask.clone(),
        typing: d.typing.clone(), misread: d.misread.clone(), ready: d.ready, hover: d.hover.clone(), resize: d.grab.as_ref().and_then(|g| g.resize),
    };
    if d.drawn.as_ref() == Some(&key) { return }
    d.drawn = Some(key);
    d.picture = picture::make(ctx, k, size, ed, ps, c, d);
    ctx.request_repaint();
    paint(ctx, k, &d.picture);
}

/// Fetches what the workbench has, and what it says is gone from what is chosen. True while the latest change isn't heard yet.
fn look(c: &Circuit, d: &mut Desk) -> bool {
    let version = c.bench.version();
    if d.seen.as_ref().is_none_or(|s| s.0 != version) { d.seen = Some((version, c.bench.look())) }
    let seen = &d.seen.as_ref().unwrap().1;
    let stock = c.bench.stock();
    let there = match &d.pick {
        Some(Pick::Part(p)) => stock.after(&seen.changes, p).is_some(),
        Some(Pick::Net(n)) => nets(stock, &seen.changes).contains(n),
        None => true,
    };
    if !there { (d.pick, d.ask, d.typing) = (None, None, None) }
    if let Some(Ask::Move(p, _)) = &d.ask && stock.after(&seen.changes, p).is_none() { d.ask = None }
    seen.busy
}

/// Every net there is after these changes.
fn nets(stock: &List, changes: &Changes) -> Vec<String> {
    let own = changes.iter().flat_map(|(_, c)| match c { Change::Move(_, n) => vec![n.clone()], Change::Add(_, ends) => ends.clone(), _ => vec![] });
    let mut all: Vec<String> = stock.nets().into_iter().map(Into::into).collect();
    for n in own { if !all.contains(&n) { all.push(n) } }
    all
}
/// The parts with an end at this net, after these changes.
fn on(stock: &List, changes: &Changes, net: &str) -> Vec<String> {
    let added = changes.iter().filter(|c| matches!(c.1, Change::Add(..))).map(|c| c.0.as_str());
    stock.parts.iter().map(|p| p.name.as_str()).chain(added).filter(|p| stock.after(changes, p).is_some_and(|(p, _)| p.ends.iter().any(|e| e == net))).map(Into::into).collect()
}
/// A net that the player made between two parts in line goes when one of them does: the end that is left there goes back to its own wire, and an added part that is left goes too.
fn tidy(stock: &List, mut changes: Changes) -> Changes {
    loop {
        let alone = |n: &str| !stock.nets().contains(&n) && on(stock, &changes, n).len() < 2;
        let Some(i) = changes.iter().position(|(_, c)| match c { Change::Move(_, n) => alone(n), Change::Add(_, ends) => ends.iter().any(|n| alone(n)), _ => false }) else { return changes };
        changes.remove(i);
    }
}
/// A new part in line with this one: its first end comes off its wire, and the new one goes between the two.
fn in_line(stock: &List, changes: &Changes, left: &Left, part: &str, kind: Is) -> Option<(String, Changes)> {
    let (p, _) = stock.after(changes, part)?;
    let all = nets(stock, changes);
    let between = ('a'..='z').map(|c| format!("{part}-{c}")).find(|n| !all.contains(n))?;
    let name = List::free_name(changes, left);
    let moved = stock.with(changes, part, Change::Move(0, between.clone()));
    Some((name.clone(), stock.with(&moved, &name, Change::Add(kind, vec![p.ends[0].clone(), between]))))
}

/// The chosen part after all changes.
fn chosen(c: &Circuit, d: &Desk) -> Option<(synth_dsp::breadboard::Part, Option<Change>)> {
    let Some(Pick::Part(p)) = &d.pick else { return None };
    c.bench.stock().after(&d.seen.as_ref()?.1.changes, p)
}
/// Gives the chosen part another value or type.
fn be(c: &Circuit, d: &mut Desk, kind: Is, step: bool) {
    let Some((p, _)) = chosen(c, d) else { return };
    if p.kind != kind { c.bench.change(&p.name, Change::Be(kind), step); }
}
/// Takes what was typed, if it is a value.
fn take_typed(c: &Circuit, d: &mut Desk) {
    let Some(text) = d.typing.take().filter(|t| !t.is_empty()) else { return };
    let Some((p, _)) = chosen(c, d) else { return };
    match values::typed(&p.kind, &text) { Some(kind) => be(c, d, kind, true), None => d.misread = Some((text, values::example(&p.kind))) }
}

fn typed(ctx: &egui::Context, c: &Circuit, d: &mut Desk) {
    let id = egui::Id::new("a part's value");
    let Some(text) = &mut d.typing else {
        ctx.memory_mut(|m| m.surrender_focus(id));
        return;
    };
    ctx.check_for_id_clash(id, Rect::NOTHING, "");
    ctx.memory_mut(|m| m.request_focus(id));
    let mut take = false;
    ctx.input(|i| for e in &i.events {
        match e {
            egui::Event::Text(t) => text.extend(t.chars().filter(|c| !c.is_control() && !c.is_whitespace()).take(9usize.saturating_sub(text.chars().count()))),
            egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => { text.pop(); }
            egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => take = true,
            _ => {}
        }
    });
    if take { take_typed(c, d) }
}

fn input<P: Params>(ctx: &egui::Context, s: &ParamSetter, ed: &Editor<P>, ps: &[P1], c: &Circuit, d: &mut Desk, k: f32) {
    let (pos, pressed, down, fine, wheel, escape) = ctx.input(|i| {
        let wheel: f32 = i.events.iter().map(|e| match e {
            egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta, .. } => delta.y,
            egui::Event::MouseWheel { delta, .. } => delta.y / 20.0,
            _ => 0.0,
        }).sum();
        (i.pointer.latest_pos(), i.pointer.primary_pressed(), i.pointer.primary_down(), i.modifiers.shift || i.modifiers.command, wheel, i.key_pressed(egui::Key::Escape))
    });
    if escape {
        d.misread = None;
        // one step back each time, and never out of the editor
        if d.typing.take().is_none() && d.ask.take().is_none() { d.pick = None }
    }
    typed(ctx, c, d);
    let at = pos.map(|p| (p.to_vec2() / k).to_pos2());
    let under = at.and_then(|p| d.picture.at(p));
    d.hover = d.grab.as_ref().map(|g| g.spot.clone()).or(under.clone());
    if let (Some(at), Some(spot)) = (at, &under) && wheel != 0.0 && d.grab.is_none() { scrolled(s, ps, c, d, spot, at, wheel, fine) }
    if pressed && let (Some(at), Some(spot)) = (at, under) {
        d.misread = None;
        if spot != Spot::Value { take_typed(c, d) }
        let twice = d.last_click.take().is_some_and(|(x, t)| x == spot && t.elapsed().as_millis() < 350);
        d.last_click = Some((spot.clone(), Instant::now()));
        press(s, ed, ps, c, d, &spot, twice);
        let value = match &spot { Spot::Slide => d.picture.along(at), Spot::Knob(i) => ps[*i].value(), _ => 0.0 };
        d.grab = Some(Grab { spot, from: at, value, pan: d.pan, fine, last: at, begun: false, resize: None });
        if let Some(Spot::Slide) = d.grab.as_ref().map(|g| g.spot.clone()) && !twice { slide(c, d, value, fine) }
    } else if let Some(mut g) = d.grab.take() {
        let at = at.unwrap_or(g.last);
        g.last = at;
        if fine != g.fine {
            g.value = match &g.spot { Spot::Knob(i) => ps[*i].value(), Spot::Slide => chosen(c, d).map_or(0.0, |p| values::place(&p.0.kind)), _ => g.value };
            (g.from, g.fine) = (at, fine);
        }
        let by = at - g.from;
        if down {
            let moved = by.length() > 0.0;
            match g.spot {
                Spot::Knob(i) if moved => { let to = g.value - by.y / 180.0 * if fine { 0.1 } else { 1.0 }; if ps[i].snap(to) != ps[i].value() { ps[i].set(s, to) } }
                Spot::Slide if moved => {
                    let to = g.value + by.x / d.picture.slide.width().max(1.0) * if fine { 0.1 } else { 1.0 };
                    d.grab = Some(g);
                    slide(c, d, to, fine);
                    return;
                }
                Spot::Paper => d.pan = g.pan + by,
                Spot::Corner => g.resize = Some(vec2(at.x.max(560.0), at.y.max(440.0)) * k),
                _ => {}
            }
            d.grab = Some(g);
        } else {
            match g.spot {
                Spot::Knob(i) | Spot::Press(i) => ps[i].end(s),
                Spot::Corner => if let Some(to) = g.resize { ed.size.set_requested_size((to.x as u32, to.y as u32)) },
                _ => {}
            }
        }
    }
    tell(s, ps, c, d);
}
/// The host hears that the project has changed, once a drag is over.
fn tell(s: &ParamSetter, ps: &[P1], c: &Circuit, d: &mut Desk) {
    if d.grab.as_ref().is_some_and(|g| g.spot == Spot::Slide) { return }
    look(c, d);
    let seen = &d.seen.as_ref().unwrap().1;
    if d.told.as_ref().is_some_and(|t| t.0 == seen.changes && t.1 == seen.even && t.2 == seen.left) { return }
    if d.told.replace((seen.changes.clone(), seen.even, seen.left.clone())).is_some() { cables::changed(s, ps) }
}

/// The slider is at this place. A drag is one step to undo.
fn slide(c: &Circuit, d: &mut Desk, to: f32, fine: bool) {
    look(c, d);
    let Some((p, _)) = chosen(c, d) else { return };
    let kind = values::at(&p.kind, to, fine);
    if kind == p.kind { return }
    let begun = d.grab.as_ref().is_some_and(|g| g.begun);
    if c.bench.change(&p.name, Change::Be(kind), !begun) && let Some(g) = &mut d.grab { g.begun = true }
}

fn scrolled(s: &ParamSetter, ps: &[P1], c: &Circuit, d: &mut Desk, spot: &Spot, at: Pos2, wheel: f32, fine: bool) {
    match spot {
        Spot::Knob(i) => ps[*i].set_once(s, ps[*i].value() + match ps[*i].steps() { Some(n) => wheel.signum() / n.max(1) as f32, None => wheel * if fine { 0.002 } else { 0.02 } }),
        Spot::Slide | Spot::Value => if let Some((p, _)) = chosen(c, d) && d.typing.is_none() { be(c, d, values::next(&p.kind, wheel > 0.0, fine), true) },
        _ if d.picture.paper.contains(at) => nearer(d, at, wheel * 0.15),
        _ if d.picture.side.contains(at) => d.scroll = (d.scroll - 24.0 * wheel).clamp(0.0, d.picture.beyond),
        _ => {}
    }
}
/// What is under this place stays there.
fn nearer(d: &mut Desk, at: Pos2, by: f32) {
    let to = (d.near + by).clamp(0.0, 2.5);
    let times = (to - d.near).exp2();
    let off = at - d.picture.paper.center();
    (d.pan, d.near) = (if to == 0.0 { Vec2::ZERO } else { off - (off - d.pan) * times }, to);
}

#[allow(clippy::too_many_arguments)]
fn press<P: Params>(s: &ParamSetter, ed: &Editor<P>, ps: &[P1], c: &Circuit, d: &mut Desk, spot: &Spot, twice: bool) {
    look(c, d);
    let (bench, stock) = (&c.bench, c.bench.stock());
    let now = d.seen.as_ref().unwrap().1.clone();
    let middle = d.picture.paper.center();
    let pick = |d: &mut Desk, to: Option<Pick>| (d.pick, d.ask, d.scroll) = (to, None, 0.0);
    let part = chosen(c, d).map(|p| p.0);
    match spot {
        Spot::Close => c.close(&ed.size, ed.panel.size),
        Spot::Undo => bench.undo(),
        Spot::Redo => bench.redo(),
        Spot::Even => bench.even(!now.even),
        Spot::Stock => bench.original(),
        Spot::Nearer => nearer(d, middle, 0.5),
        Spot::Further => nearer(d, middle, -0.5),
        Spot::Fit => (d.near, d.pan) = (0.0, Vec2::ZERO),
        Spot::Part(p) => pick(d, Some(Pick::Part(p.clone()))),
        Spot::Net(n) => match d.ask.take() {
            None => pick(d, Some(Pick::Net(n.clone()))),
            Some(Ask::Move(p, end)) => { bench.set(tidy(stock, stock.with(&now.changes, &p, Change::Move(end, n.clone()))), true); }
            Some(Ask::Add(kind, mut ends)) => {
                ends.push(n.clone());
                if ends.len() < kind.ends() { d.ask = Some(Ask::Add(kind, ends)) } else { add(bench, d, &now, kind, ends) }
            }
        },
        Spot::Leave => pick(d, None),
        Spot::Cancel => d.ask = None,
        Spot::Slide if twice => if let Some(p) = part && let Some(was) = stock.parts.iter().find(|x| x.name == p.name) { be(c, d, was.kind, true) },
        Spot::Value => if d.typing.is_none() { d.typing = Some(String::new()) },
        Spot::Type(kind) => be(c, d, *kind, true),
        Spot::Out => if let Some(p) = part {
            let to = stock.with(&now.changes, &p.name, Change::Out);
            // one that was added is gone, and with it what hung only on it
            if !stock.parts.iter().any(|x| x.name == p.name) { bench.set(tidy(stock, to), true); } else { bench.set(to, true); }
        },
        Spot::Bridge => if let Some(p) = part { bench.change(&p.name, Change::Bridged, true); },
        Spot::Back => if let Some(p) = part { bench.set(tidy(stock, now.changes.iter().filter(|c| c.0 != p.name).cloned().collect()), true); },
        Spot::Move(end) => if let Some(p) = part { d.ask = Some(Ask::Move(p.name, *end)) },
        Spot::Add(kind) => if let Some(Pick::Net(n)) = &d.pick { d.ask = Some(Ask::Add(*kind, vec![n.clone()])) },
        Spot::Beside(kind) => if let Some(p) = part { add(bench, d, &now, *kind, p.ends.clone()) },
        Spot::Series(kind) => if let Some(p) = part && let Some((name, to)) = in_line(stock, &now.changes, &now.left, &p.name, *kind) && bench.set(to, true) { pick(d, Some(Pick::Part(name))) },
        Spot::Ready(i) => d.ready = if d.ready == Some(*i) { None } else { Some(*i) },
        Spot::Try(i) => {
            let (w, now) = (c.wiring, &now.changes);
            let to = if w.has(*i, stock, now) { w.ready[*i].take(stock, now) } else { w.put(*i, stock, now) };
            bench.set(tidy(stock, to), true);
        }
        Spot::Knob(i) => {
            ps[*i].begin(s);
            if twice { ps[*i].set(s, ps[*i].default()) }
        }
        Spot::Press(i) => {
            ps[*i].begin(s);
            ps[*i].set(s, 1.0 - ps[*i].value().round());
        }
        Spot::Slide | Spot::Paper | Spot::Side | Spot::Corner => {}
    }
}
fn add(bench: &Arc<Workbench>, d: &mut Desk, now: &Seen, kind: Is, ends: Vec<String>) {
    let name = List::free_name(&now.changes, &now.left);
    if bench.change(&name, Change::Add(kind, ends), true) { (d.pick, d.ask, d.scroll) = (Some(Pick::Part(name)), None, 0.0) }
}

/// What the panel shows of it: the button that opens it, and the mark that the circuit isn't the original.
pub(super) fn places(c: &Circuit) -> [Rect; 2] {
    c.wiring.places.map(|(x, y)| Rect::from_center_size(pos2(x, y), vec2(92.0, 40.0)))
}
pub(super) fn hit(c: &Circuit, at: Pos2) -> Option<Hit> {
    let [open, mark] = places(c);
    if open.contains(at) { Some(Hit::Circuit) } else if mark.contains(at) && c.bench.is_changed() { Some(Hit::Stock) } else { None }
}
/// One click, and the circuit is the original again.
pub(super) fn stock(s: &ParamSetter, ps: &[P1], c: &Circuit) {
    c.bench.original();
    cables::changed(s, ps);
}
