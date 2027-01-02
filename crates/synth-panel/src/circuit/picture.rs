//! What the editor shows, as marks to paint and places to click.
use super::*;
use egui::{Align2, FontId, LayerId, Shape, Stroke, StrokeKind};
use synth_dsp::breadboard::{Part as Listed, Said};
use synth_schematic::{Anchor, Drawn, EARTH, Symbol, ground};

const PAGE: Color32 = Color32::from_rgb(0x13, 0x14, 0x17);
const BAR: Color32 = Color32::from_rgb(0x18, 0x19, 0x1d);
const PAPER: Color32 = Color32::from_rgb(0x0e, 0x0f, 0x12);
const RULE: Color32 = Color32::from_rgb(0x2c, 0x2f, 0x35);
const LABEL: Color32 = Color32::from_rgb(0x8a, 0x8d, 0x94);
const INK: Color32 = Color32::from_rgb(0xe8, 0xe4, 0xdc);
const DIM: Color32 = Color32::from_rgb(0xa3, 0xa0, 0x99);
/// A wire, and what is gone.
const WIRE: Color32 = Color32::from_rgb(0x7d, 0x7c, 0x78);
const GHOST: Color32 = Color32::from_rgb(0x45, 0x47, 0x4d);
const TILE: Color32 = Color32::from_rgb(0x22, 0x24, 0x29);
const TILE_ON: Color32 = Color32::from_rgb(0x3a, 0x3c, 0x43);
/// What the player changed; what is chosen; what is wrong.
const SET: Color32 = Color32::from_rgb(0xe3, 0xb1, 0x4c);
const CHOSEN: Color32 = Color32::from_rgb(0x5a, 0xb9, 0xa6);
const WRONG: Color32 = Color32::from_rgb(0xe0, 0x6a, 0x62);
const TRACK: Color32 = Color32::from_rgb(0x2a, 0x2c, 0x32);

const HEAD: f32 = 40.0;
const FOOT: f32 = 92.0;
/// The line under the drawing that says what came of the last change. It is higher if that takes more lines, in a narrow window.
const SAYS: f32 = 46.0;
/// A wire's place to click is no smaller, however small the drawing is, but where a part is.
const LEAST: Vec2 = vec2(20.0, 14.0);

#[derive(Clone, PartialEq, Debug)]
pub enum Mark {
    Fill(Rect, f32, Color32),
    Edge(Rect, f32, f32, Color32),
    Line(Vec<Pos2>, f32, Color32),
    /// Its inside is full.
    Full(Vec<Pos2>, Color32),
    /// Its place is the corner or side that the alignment says. Wrapped at a width, if it has one.
    Words { at: Pos2, align: Align2, text: String, size: f32, bold: bool, colour: Color32, wide: Option<f32> },
}

#[derive(Clone, Default, Debug)]
pub struct Picture {
    /// Each with the room that it must not leave.
    pub marks: Vec<(Mark, Rect)>,
    /// The last that holds a place is the one on top.
    spots: Vec<(Rect, Spot)>,
    /// Wires, which are found from a little beside them too.
    wires: Vec<([Pos2; 2], String)>,
    pub paper: Rect0,
    pub side: Rect0,
    /// The chosen part's slider.
    pub slide: Rect0,
    /// How far the side can be scrolled.
    pub beyond: f32,
}
/// A rectangle that is nowhere unless it is said where.
#[derive(Clone, Copy, Debug)]
pub struct Rect0(Rect);
impl Default for Rect0 { fn default() -> Self { Self(Rect::NOTHING) } }
impl std::ops::Deref for Rect0 { type Target = Rect; fn deref(&self) -> &Rect { &self.0 } }

impl Picture {
    pub fn at(&self, p: Pos2) -> Option<Spot> {
        let spot = self.spots.iter().rev().find(|s| s.0.contains(p)).map(|s| s.1.clone())?;
        if spot != Spot::Paper { return Some(spot) }
        let off = |w: &[Pos2; 2]| (p - p.clamp(w[0].min(w[1]), w[0].max(w[1]))).length();
        let near = self.wires.iter().min_by(|a, b| off(&a.0).total_cmp(&off(&b.0))).filter(|w| off(&w.0) < 7.0);
        Some(near.map_or(spot, |w| Spot::Net(w.1.clone())))
    }
    pub fn along(&self, at: Pos2) -> f32 {
        ((at.x - self.slide.min.x) / self.slide.width().max(1.0)).clamp(0.0, 1.0)
    }
    pub fn spots(&self) -> impl Iterator<Item = &(Rect, Spot)> { self.spots.iter() }
    pub fn place(&self, spot: &Spot) -> Option<Pos2> {
        self.spots.iter().find(|s| s.1 == *spot).map(|s| s.0.center())
            .or_else(|| self.wires.iter().filter(|w| *spot == Spot::Net(w.1.clone())).map(|w| w.0[0] + 0.5 * (w.0[1] - w.0[0])).find(|p| self.at(*p).as_ref() == Some(spot)))
    }
}

pub(super) fn font(size: f32, bold: bool) -> FontId {
    FontId::new(size, if bold { draw::moulded::lettering() } else { draw::diagram::lettering() })
}

pub fn paint(ctx: &egui::Context, k: f32, picture: &Picture) {
    let p = ctx.layer_painter(LayerId::background());
    let at = |q: Pos2| (q.to_vec2() * k).to_pos2();
    let rect = |r: Rect| Rect::from_min_max(at(r.min), at(r.max));
    for (mark, room) in &picture.marks {
        let p = p.with_clip_rect(rect(*room));
        match mark {
            Mark::Fill(r, round, c) => { p.rect_filled(rect(*r), round * k, *c); }
            Mark::Edge(r, round, w, c) => { p.rect_stroke(rect(*r), round * k, Stroke::new(w * k, *c), StrokeKind::Inside); }
            Mark::Line(points, w, c) => { p.add(Shape::line(points.iter().map(|q| at(*q)).collect(), Stroke::new(w * k, *c))); }
            Mark::Full(points, c) => { p.add(Shape::convex_polygon(points.iter().map(|q| at(*q)).collect(), *c, Stroke::NONE)); }
            Mark::Words { at: q, align, text, size, bold, colour, wide } => {
                let g = p.layout(text.clone(), font(size * k, *bold), *colour, wide.map_or(f32::INFINITY, |w| w * k));
                let r = align.anchor_size(at(*q), g.size());
                p.galley(r.min, g, *colour);
            }
        }
    }
}

/// How a button looks.
#[derive(Clone, Copy, PartialEq)]
enum Look { Plain, Lit(Color32), Off }

struct Maker<'a> {
    ctx: &'a egui::Context,
    k: f32,
    room: Rect,
    hover: Option<&'a Spot>,
    out: Picture,
}
impl Maker<'_> {
    fn add(&mut self, m: Mark) { self.out.marks.push((m, self.room)) }
    fn fill(&mut self, r: Rect, round: f32, c: Color32) { self.add(Mark::Fill(r, round, c)) }
    fn edge(&mut self, r: Rect, round: f32, w: f32, c: Color32) { self.add(Mark::Edge(r, round, w, c)) }
    fn line(&mut self, points: &[Pos2], w: f32, c: Color32) { self.add(Mark::Line(points.to_vec(), w, c)) }
    fn say(&mut self, at: Pos2, align: Align2, text: impl Into<String>, size: f32, bold: bool, colour: Color32) { self.add(Mark::Words { at, align, text: text.into(), size, bold, colour, wide: None }) }
    /// Only what lies in the room can be clicked.
    fn spot(&mut self, r: Rect, s: Spot) {
        let r = r.intersect(self.room);
        if r.is_positive() { self.out.spots.push((r, s)) }
    }
    fn hot(&self, s: &Spot) -> bool { self.hover == Some(s) }
    fn size(&self, text: &str, size: f32, bold: bool, wide: Option<f32>) -> Vec2 {
        self.ctx.fonts(|f| f.layout(text.into(), font(size * self.k, bold), INK, wide.map_or(f32::INFINITY, |w| w * self.k))).size() / self.k
    }
    /// Some lines of text from this corner. Gives the height below it.
    fn para(&mut self, at: Pos2, wide: f32, text: &str, size: f32, bold: bool, colour: Color32) -> f32 {
        self.add(Mark::Words { at, align: Align2::LEFT_TOP, text: text.into(), size, bold, colour, wide: Some(wide) });
        at.y + self.size(text, size, bold, Some(wide)).y
    }
    fn button(&mut self, r: Rect, text: &str, spot: Spot, look: Look) {
        let hot = look != Look::Off && self.hot(&spot);
        self.fill(r, 3.0, match look { Look::Off => BAR, _ if hot => TILE_ON, _ => TILE });
        if let Look::Lit(c) = look { self.edge(r, 3.0, 1.2, c) }
        self.say(r.center(), Align2::CENTER_CENTER, text, 11.0, true, match look { Look::Off => GHOST, Look::Lit(c) => c, Look::Plain => INK });
        if look != Look::Off { self.spot(r, spot) }
    }
    /// Buttons beside each other, in as many lines as they need. Gives the height below them.
    fn buttons(&mut self, (x, y): (f32, f32), wide: f32, all: Vec<(String, Spot, Look)>) -> f32 {
        let (mut at, high) = (pos2(x, y), 24.0);
        for (text, spot, look) in all {
            let w = self.size(&text, 11.0, true, None).x + 18.0;
            if at.x + w > x + wide && at.x > x { at = pos2(x, at.y + high + 6.0) }
            self.button(Rect::from_min_size(at, vec2(w.min(wide), high)), &text, spot, look);
            at.x += w + 6.0;
        }
        at.y + high
    }
}

pub fn make<P: Params>(ctx: &egui::Context, k: f32, size: Vec2, ed: &Editor<P>, ps: &[P1], c: &Circuit, d: &Desk) -> Picture {
    let all = Rect::from_min_size(Pos2::ZERO, size);
    let mut m = Maker { ctx, k, room: all, hover: d.hover.as_ref(), out: Picture::default() };
    m.fill(all, 0.0, PAGE);
    let wide = if size.x < 860.0 { 252.0 } else { 300.0 };
    let side = Rect::from_min_max(pos2(size.x - wide, HEAD), pos2(size.x, size.y - FOOT));
    let news = saying(d);
    let high = m.size(&news.0, 12.5, false, Some(side.min.x - 24.0)).y + 12.0;
    let paper = Rect::from_min_max(pos2(0.0, HEAD), pos2(side.min.x, side.max.y - high.max(SAYS)));
    (m.out.paper, m.out.side) = (Rect0(paper), Rect0(side));
    drawing(&mut m, paper, c, d);
    m.room = all;
    says(&mut m, Rect::from_min_max(pos2(0.0, paper.max.y), pos2(side.min.x, side.max.y)), news);
    self::side(&mut m, side, c, d);
    m.room = all;
    head(&mut m, size.x, ed.panel.name, d);
    foot(&mut m, Rect::from_min_max(pos2(0.0, size.y - FOOT), size.to_pos2()), ed, ps, c, d);
    // the corner that makes the window larger or smaller
    for i in 1..=3 { let j = 4.0 * i as f32; m.line(&[pos2(size.x - j - 2.0, size.y - 2.0), pos2(size.x - 2.0, size.y - j - 2.0)], 1.0, LABEL) }
    m.spot(Rect::from_min_max(size.to_pos2() - vec2(18.0, 18.0), size.to_pos2()), Spot::Corner);
    if let Some(to) = d.grab.as_ref().and_then(|g| g.resize) { m.say(size.to_pos2() - vec2(24.0, 20.0), Align2::RIGHT_BOTTOM, format!("{:.0} × {:.0}", to.x, to.y), 15.0, true, SET) }
    m.out
}

fn head(m: &mut Maker, wide: f32, name: &str, d: &Desk) {
    let seen = &d.seen.as_ref().unwrap().1;
    m.fill(Rect::from_min_size(Pos2::ZERO, vec2(wide, HEAD)), 0.0, BAR);
    m.line(&[pos2(0.0, HEAD), pos2(wide, HEAD)], 1.0, RULE);
    m.button(Rect::from_min_size(pos2(10.0, 8.0), vec2(82.0, 24.0)), "‹ PEDAL", Spot::Close, Look::Plain);
    let changed = !seen.changes.is_empty() || !seen.left.is_empty();
    let mut x = wide - 10.0;
    let when = |on: bool| if on { Look::Plain } else { Look::Off };
    for (text, spot, look) in [
        ("STOCK CIRCUIT", Spot::Stock, if changed { Look::Lit(SET) } else { Look::Off }), ("EQUAL LOUDNESS", Spot::Even, if seen.even { Look::Lit(CHOSEN) } else { Look::Plain }),
        ("REDO", Spot::Redo, when(seen.redo)), ("UNDO", Spot::Undo, when(seen.undo)),
    ] {
        let w = m.size(text, 11.0, true, None).x + 20.0;
        m.button(Rect::from_min_size(pos2(x - w, 8.0), vec2(w, 24.0)), text, spot, look);
        x -= w + 8.0;
    }
    let title = format!("{name}: its circuit");
    if 106.0 + m.size(&title, 15.0, true, None).x < x { m.say(pos2(104.0, 20.0), Align2::LEFT_CENTER, title, 15.0, true, INK) }
}

/// What came of the last change, or what is asked for.
fn saying(d: &Desk) -> (String, Color32) {
    let seen = &d.seen.as_ref().unwrap().1;
    let busy = seen.busy && matches!(seen.said, Said::Plays(_) | Said::Nothing);
    match (&d.ask, &d.misread, &seen.said) {
        (Some(Ask::Add(kind, ends)), ..) => {
            let end = values::ends(kind)[ends.len()];
            (format!("Click the wire for the {} of the new {}. The signs for ground and the supplies count as wires.", if kind.ends() == 2 && !matches!(kind, Is::Diode(_)) { "other end" } else { end }, values::called(kind)), CHOSEN)
        }
        (Some(Ask::Move(p, _)), ..) => (format!("Click the wire that this end of {p} is to go to."), CHOSEN),
        (_, Some((text, example)), _) => (format!("“{text}” isn't a value. Type one {example}."), WRONG),
        (.., Said::Refused(f)) => (format!("Not possible: {f}. You hear the latest circuit before it that can be played."), WRONG),
        (.., Said::FellBack(f)) => (format!("It can't go on: {f}. You hear the circuit from before. The project keeps your changes, and the next change or a new start tries them again."), WRONG),
        (.., Said::LeftOut(what)) => {
            let some = what.iter().take(3).map(|w| if w.chars().count() > 90 { w.chars().take(89).chain(['…']).collect() } else { w.clone() }).collect::<Vec<_>>().join("; ");
            let more = if what.len() > 3 { format!("; and {} more", what.len() - 3) } else { String::new() };
            (format!("You don't hear all that the project has. Left out: {some}{more}. The project keeps it."), WRONG)
        }
        _ if busy => ("Working it out.".into(), DIM),
        (.., Said::Plays(r)) => {
            let mut all: Vec<String> = vec![];
            if let Some(hz) = r.sings { all.push(format!("It goes on by itself, at about {hz:.0} Hz.")) }
            if r.rests.abs() > 0.02 { all.push(format!("{:.2} V of steady voltage would leave it. It is held back.", r.rests)) }
            if seen.changes.is_empty() { all.push("This is the original circuit.".into()) } else if all.is_empty() { all.push("This is what you hear.".into()) }
            (all.join(" "), if r.sings.is_some() && !seen.changes.is_empty() { SET } else { DIM })
        }
        (.., Said::Nothing) if seen.changes.is_empty() => ("This is the original circuit. Click a part to change it, or a wire to add one. You hear it at once.".into(), DIM),
        (.., Said::Nothing) => ("This is what you hear, as the project has it.".into(), DIM),
    }
}
fn says(m: &mut Maker, r: Rect, (text, colour): (String, Color32)) {
    m.room = r;
    m.fill(r, 0.0, BAR);
    m.line(&[r.left_top(), r.right_top()], 1.0, RULE);
    let high = m.size(&text, 12.5, false, Some(r.width() - 24.0)).y;
    m.para(pos2(r.min.x + 12.0, r.center().y - 0.5 * high), r.width() - 24.0, &text, 12.5, false, colour);
}

fn drawing(m: &mut Maker, r: Rect, c: &Circuit, d: &Desk) {
    m.room = r;
    m.fill(r, 0.0, PAPER);
    m.spot(r, Spot::Paper);
    let (sheet, stock, seen) = (c.sheet(), c.bench.stock(), &d.seen.as_ref().unwrap().1);
    let after = |p: &str| stock.after(&seen.changes, p);
    // the ends that were taken off their wires, and where
    let pin = |p: &Drawn, end: usize| p.pins.get(end).map(|q| (q.0, q.1));
    // a little into the part, so that its wire goes on past it. A chip has no leads to cut
    let off = |p: &Drawn, end: usize| {
        let (x, y) = pin(p, end)?;
        Some(if p.symbol == Symbol::Amplifier { (x, y) } else { (x + 9 * (p.at.0 - x).signum(), y + 9 * (p.at.1 - y).signum()) })
    };
    let moved: Vec<(String, usize, String)> = seen.changes.iter().filter_map(|(p, c)| if let Change::Move(end, net) = c { Some((p.clone(), *end, net.clone())) } else { None }).collect();
    let loose: Vec<(String, (i32, i32))> = moved.iter().filter(|x| sheet.net(&x.2).is_none()).filter_map(|(p, end, net)| Some((net.clone(), off(sheet.parts.iter().find(|q| q.about.name == p)?, *end)?))).collect();
    let parts: Vec<Listed> = seen.changes.iter().filter(|c| matches!(c.1, Change::Add(..))).filter_map(|c| Some(after(&c.0)?.0)).collect();
    let added = sheet.added(stock, &parts, &loose);

    let f = sheet.frame.unwrap();
    let mut f = Rect::from_min_max(pos2(f.x0 as f32, f.y0 as f32), pos2(f.x1 as f32, f.y1 as f32));
    for (_, p) in &added.parts { f = f.union(Rect::from_center_size(pos2(p.at.0 as f32 + 20.0, p.at.1 as f32), vec2(120.0, 100.0))) }
    let z = ((r.width() - 30.0) / f.width()).min((r.height() - 30.0) / f.height()) * d.near.exp2();
    let to = |x: f32, y: f32| r.center() + d.pan + (pos2(x, y) - f.center()) * z;
    let at = |p: (i32, i32)| to(p.0 as f32, p.1 as f32);
    let pen = (1.5 * z).clamp(1.0, 2.4);

    let picked_net = if let Some(Pick::Net(n)) = &d.pick { Some(n.as_str()) } else { None };
    let hover_net = if let Some(Spot::Net(n)) = m.hover { Some(n.clone()) } else { None };
    let asked: Vec<String> = match &d.ask { Some(Ask::Add(_, ends)) => ends.clone(), _ => vec![] };
    let colour = |net: &str| -> (Color32, f32) {
        if picked_net == Some(net) || asked.iter().any(|a| a == net) { (CHOSEN, 1.9) } else if hover_net.as_deref() == Some(net) { (if d.ask.is_some() { CHOSEN } else { INK }, 1.5) } else { (WIRE, 1.0) }
    };
    let name = |n: usize| if n == EARTH { GROUND.to_string() } else { sheet.nets.get(n).cloned().unwrap_or_default() };
    for w in &sheet.wires {
        let net = name(w.net);
        let (c, thick) = colour(&net);
        let points: Vec<Pos2> = w.points.iter().map(|p| at(*p)).collect();
        m.line(&points, pen * thick, c);
        for q in points.windows(2) { m.out.wires.push(([q[0], q[1]], net.clone())) }
    }
    let dot = |m: &mut Maker, p: Pos2, r: f32, c: Color32| m.add(Mark::Full((0..14).map(|i| { let a = i as f32 * std::f32::consts::TAU / 14.0; p + r * vec2(a.cos(), a.sin()) }).collect(), c));
    for (x, y, n) in &sheet.dots { dot(m, at((*x, *y)), 2.6 * z.max(0.7), colour(&name(*n)).0) }
    let sign = |m: &mut Maker, g: (i32, i32)| {
        let (c, thick) = colour(GROUND);
        for s in ground(g) { m.line(&s.points.iter().map(|p| to(p.0, p.1)).collect::<Vec<_>>(), pen * thick, c) }
        m.spot(Rect::from_center_size(to(g.0 as f32, g.1 as f32 + 6.0), (vec2(26.0, 16.0) * z).max(LEAST)), Spot::Net(GROUND.into()));
    };
    for g in sheet.grounds.iter().chain(&added.grounds) { sign(m, *g) }
    for t in &sheet.titles { m.say(at(t.at), Align2::LEFT_BOTTOM, t.text.as_str(), 12.0 * z, true, LABEL) }

    // leads that the player put in: from a part's end to its new place, in a bow so that they aren't taken for the drawing's own wires. The parts and their names lie over them
    let bow = |m: &mut Maker, a: Pos2, b: Pos2, net: &str| {
        let over = (b - a).rot90() * 0.12;
        let points: Vec<Pos2> = (0..=16).map(|i| { let t = i as f32 / 16.0; a + (b - a) * t + over * (4.0 * t * (1.0 - t)) }).collect();
        let c = if colour(net).0 == WIRE { SET } else { colour(net).0 };
        m.line(&points, pen, c);
        for p in [a, b] { dot(m, p, 2.6 * z.max(0.7), c) }
        for q in points.windows(2) { m.out.wires.push(([q[0], q[1]], net.into())) }
    };
    for l in &added.leads {
        // a net of the player's own has no number here
        let net = added.parts.iter().zip(&parts).find_map(|(d, p)| Some(p.ends[d.1.pins.iter().position(|q| (q.0, q.1) == l.from)?].as_str())).unwrap_or_default();
        bow(m, at(l.from), at(l.to), net);
    }
    for (x, y, n) in &added.rails { m.say(at((*x, *y)) - vec2(0.0, 4.0), Align2::CENTER_BOTTOM, name(*n), 11.0 * z, false, SET) }
    let ends: Vec<_> = moved.iter().filter_map(|(part, end, net)| sheet.parts.iter().find(|q| q.about.name == part).and_then(|p| Some((pin(p, *end)?, off(p, *end)?, net)))).collect();
    for (_, from, net) in &ends { if let Some(to) = sheet.net(net).and_then(|n| sheet.near(n, *from)) { bow(m, at(*from), at(to), net) } }
    let crossed = !added.leads.is_empty() || !ends.is_empty();

    let wrong = seen.said.part().map(str::to_string);
    let strokes = |m: &mut Maker, p: &Drawn, c: Color32| for s in p.strokes() {
        let points = s.points.iter().map(|q| to(q.0, q.1)).collect::<Vec<_>>();
        if s.full { m.add(Mark::Full(points, c)) } else { m.line(&points, if s.thick { 2.0 * pen } else { pen }, c) }
    };
    let words = |m: &mut Maker, t: &synth_schematic::Text, text: &str, size: f32, c: Color32| {
        let align = match t.anchor { Anchor::Start => Align2::LEFT_BOTTOM, Anchor::Middle => Align2::CENTER_BOTTOM, Anchor::End => Align2::RIGHT_BOTTOM };
        // a text's place is the foot of its letters, and the line of a font goes a little lower
        let place = at((t.at.0, t.at.1 + 4));
        // a lead that runs below it stops there
        if crossed && !text.is_empty() { m.fill(align.anchor_size(place, m.size(text, size * z, false, None)).shrink2(vec2(-2.0, 2.0) * z), 2.0, PAPER) }
        m.say(place, align, text, size * z, false, c);
    };
    // where two parts meet without a wire between them, the place where they touch stands for it: around it below the parts, and its middle above them
    let joints: Vec<_> = sheet.parts.iter().flat_map(|p| &p.pins).filter(|q| q.2 != EARTH && !sheet.wires.iter().any(|w| w.net == q.2)).collect();
    for (x, y, n) in &joints { m.spot(Rect::from_center_size(at((*x, *y)), LEAST), Spot::Net(name(*n))) }
    for (new, name, p) in sheet.parts.iter().map(|p| (false, p.about.name, p)).chain(added.parts.iter().map(|(n, p)| (true, n.as_str(), p))) {
        // the jacks are no parts
        let Some((now, place)) = after(name) else {
            strokes(m, p, WIRE);
            words(m, &p.label, &p.label.text, 13.0, LABEL);
            continue;
        };
        let changed = new || seen.changes.iter().any(|c| c.0 == name);
        let rail = p.symbol == Symbol::Rail;
        let spot = if rail && d.ask.is_some() { Spot::Net(now.ends[0].clone()) } else { Spot::Part(name.into()) };
        let (hot, picked) = (m.hot(&spot), d.pick == Some(Pick::Part(name.into())));
        let out = place == Some(Change::Out);
        let ink = if out { GHOST } else if changed { SET } else { INK };
        let c = p.rect();
        let mut body = Rect::from_min_max(to(c.x0 as f32, c.y0 as f32), to(c.x1 as f32, c.y1 as f32));
        // what is written at it is a place to click too
        for t in [Some(&p.label), p.amount.as_ref()].into_iter().flatten().filter(|t| !t.text.is_empty()) {
            let t = t.rect();
            body = body.union(Rect::from_min_max(to(t.x0 as f32, t.y0 as f32), to(t.x1 as f32, t.y1 as f32)));
        }
        if wrong.as_deref() == Some(name) { m.edge(body.expand(3.0), 4.0, 1.6, WRONG) } else if picked { m.edge(body.expand(3.0), 4.0, 1.6, CHOSEN) } else if hot { m.edge(body.expand(3.0), 4.0, 1.0, LABEL) }
        strokes(m, p, ink);
        if place == Some(Change::Bridged) { bridge(m, at((p.pins[0].0, p.pins[0].1)), at((p.pins[1].0, p.pins[1].1)), pen, z) }
        if !rail { words(m, &p.label, name, 13.0, if changed { SET } else { DIM }) }
        if let Some(t) = &p.amount {
            let text = match place { Some(Change::Out) => "out".into(), Some(Change::Bridged) => "bridged".into(), _ if rail => format!("+{}", values::amount(&now.kind)), _ => values::amount(&now.kind) };
            words(m, t, &text, 13.0, if changed { SET } else { INK });
        }
        // while a wire is asked for, the ends of a part stand for the wires that they are at
        if d.ask.is_some() && !rail {
            for (q, net) in p.pins.iter().zip(&now.ends) { m.spot(Rect::from_center_size(at((q.0, q.1)), Vec2::splat(18.0 * z)), Spot::Net(net.clone())) }
        } else { m.spot(body, spot) }
    }
    for (x, y, n) in &joints {
        let net = name(*n);
        let (c, thick) = colour(&net);
        dot(m, at((*x, *y)), 2.0 * thick * z.max(0.7), c);
        m.spot(Rect::from_center_size(at((*x, *y)), vec2(18.0, 10.0) * z.max(0.7)), Spot::Net(net));
    }
    for (was, from, net) in ends {
        // it is off its own wire: a gap there
        let (p, edge) = (at(from), at(was));
        if was == from { m.add(Mark::Full((0..14).map(|i| { let a = i as f32 * std::f32::consts::TAU / 14.0; p + 5.0 * z * vec2(a.cos(), a.sin()) }).collect(), PAPER)) }
        else { m.line(&[edge + (p - edge).normalized() * 0.5 * pen, p], 3.0 * pen, PAPER) }
        dot(m, p, 2.6 * z.max(0.7), if colour(net).0 == WIRE { SET } else { colour(net).0 });
    }

    let mut x = r.max.x - 10.0;
    for (text, spot, w) in [("FIT", Spot::Fit, 36.0), ("+", Spot::Nearer, 26.0), ("−", Spot::Further, 26.0)] {
        let look = if d.near > 0.0 || spot == Spot::Nearer { Look::Plain } else { Look::Off };
        m.button(Rect::from_min_size(pos2(x - w, r.min.y + 10.0), vec2(w, 22.0)), text, spot, look);
        x -= w + 5.0;
    }
}
/// A wire beside a part, from end to end.
fn bridge(m: &mut Maker, a: Pos2, b: Pos2, pen: f32, z: f32) {
    let along = (b - a).normalized();
    let over = along.rot90() * 15.0 * z;
    m.line(&[a, a + over + along * 4.0 * z, b + over - along * 4.0 * z, b], 1.6 * pen, SET);
}

fn side(m: &mut Maker, r: Rect, c: &Circuit, d: &Desk) {
    m.room = r;
    m.fill(r, 0.0, PAGE);
    m.line(&[r.left_top(), r.left_bottom()], 1.0, RULE);
    m.spot(r, Spot::Side);
    let (x, wide) = (r.min.x + 14.0, r.width() - 28.0);
    let top = r.min.y + 14.0 - d.scroll;
    let low = match &d.pick {
        None => ready(m, (x, top), wide, c, d),
        Some(Pick::Part(p)) => part(m, (x, top), wide, p, c, d),
        Some(Pick::Net(n)) => wire(m, (x, top), wide, n, c, d),
    };
    let high = low + d.scroll - r.min.y + 14.0;
    m.out.beyond = (high - r.height()).max(0.0);
    if m.out.beyond > 0.0 {
        // how much there is, and where this is in it
        let long = r.height() * r.height() / high;
        let y = r.min.y + (r.height() - long) * (d.scroll / m.out.beyond).min(1.0);
        m.fill(Rect::from_min_size(pos2(r.max.x - 5.0, y), vec2(3.0, long)), 1.5, TILE_ON);
    }
}
fn heading(m: &mut Maker, (x, y): (f32, f32), text: &str) -> f32 {
    m.say(pos2(x, y), Align2::LEFT_TOP, text, 10.5, true, LABEL);
    y + 18.0
}

/// Changes that are known by a name.
fn ready(m: &mut Maker, (x, y): (f32, f32), wide: f32, c: &Circuit, d: &Desk) -> f32 {
    let seen = &d.seen.as_ref().unwrap().1;
    let mut y = heading(m, (x, y), "KNOWN CHANGES TO TRY");
    for (i, one) in c.wiring.ready.iter().enumerate() {
        let on = c.wiring.has(i, c.bench.stock(), &seen.changes);
        let more = d.ready == Some(i);
        let from = y;
        let back = m.out.marks.len();
        let w = wide - 94.0;
        let mut low = m.para(pos2(x + 10.0, y + 9.0), w, one.name, 13.0, true, if on { SET } else { INK }) + 3.0;
        low = m.para(pos2(x + 10.0, low), w, one.does, 12.0, false, DIM);
        if more {
            low = m.para(pos2(x + 10.0, low + 8.0), wide - 20.0, one.why, 12.0, false, INK);
            low = m.para(pos2(x + 10.0, low + 8.0), wide - 20.0, &format!("Source: {}", one.source), 11.0, false, LABEL);
        }
        let card = Rect::from_min_max(pos2(x, from), pos2(x + wide, low + 10.0));
        let spot = Spot::Ready(i);
        let paint = Mark::Fill(card, 4.0, if m.hot(&spot) { TILE } else { BAR });
        m.out.marks.insert(back, (paint, m.room));
        if on { m.edge(card, 4.0, 1.0, SET) }
        m.spot(card, spot);
        m.button(Rect::from_min_size(pos2(x + wide - 80.0, from + 8.0), vec2(72.0, 22.0)), if on { "TAKE OUT" } else { "TRY" }, Spot::Try(i), if on { Look::Lit(SET) } else { Look::Plain });
        y = card.max.y + 7.0;
    }
    y
}

fn part(m: &mut Maker, (x, y): (f32, f32), wide: f32, name: &str, c: &Circuit, d: &Desk) -> f32 {
    let seen = &d.seen.as_ref().unwrap().1;
    let stock = c.bench.stock();
    let Some((now, place)) = stock.after(&seen.changes, name) else { return y };
    let was = stock.parts.iter().find(|p| p.name == name);
    let changed = was.is_none() || seen.changes.iter().any(|c| c.0 == name);
    m.say(pos2(x, y), Align2::LEFT_TOP, name, 19.0, true, if changed { SET } else { INK });
    m.button(Rect::from_min_size(pos2(x + wide - 54.0, y), vec2(54.0, 22.0)), "CLOSE", Spot::Leave, Look::Plain);
    let mut y = y + 24.0;
    let kind = match &was { Some(p) if p.kind != now.kind => format!("{}, {} in the original", values::called(&now.kind), values::amount(&p.kind)), None => format!("{}, added by you", values::called(&now.kind)), _ => values::called(&now.kind).into() };
    y = m.para(pos2(x, y), wide, &kind, 12.0, false, LABEL) + 8.0;
    if let Some(about) = c.wiring.about.iter().find(|a| a.0 == name) { y = m.para(pos2(x, y), wide, about.1, 12.5, false, INK) + 12.0 }

    let there = place.is_none();
    if there && let Some(_) = values::range(&now.kind) {
        // the value, which can be typed, and its slider
        let r = Rect::from_min_size(pos2(x, y), vec2(wide, 30.0));
        let typing = d.typing.as_ref();
        m.fill(r, 3.0, if m.hot(&Spot::Value) { TILE } else { PAPER });
        m.edge(r, 3.0, if typing.is_some() { 1.5 } else { 1.0 }, if typing.is_some() { SET } else { RULE });
        let text = typing.map_or(values::amount(&now.kind), |t| format!("{t}|"));
        m.say(pos2(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, text, 17.0, true, if was.is_none_or(|p| p.kind != now.kind) { SET } else { INK });
        m.say(pos2(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, if typing.is_some() { values::example(&now.kind) } else { "click to type" }, 11.0, false, LABEL);
        m.spot(r, Spot::Value);
        y += 42.0;
        let track = Rect::from_min_size(pos2(x + 8.0, y), vec2(wide - 16.0, 8.0));
        m.out.slide = Rect0(track);
        m.fill(track.shrink2(vec2(0.0, 2.0)), 2.0, TRACK);
        let along = |kind: &Is| track.min.x + track.width() * values::place(kind);
        if let Some(p) = was {
            let (a, b) = (along(&p.kind), along(&now.kind));
            m.fill(Rect::from_min_max(pos2(a.min(b), track.min.y + 2.0), pos2(a.max(b), track.max.y - 2.0)), 0.0, SET);
            // where the original is
            m.line(&[pos2(a, track.min.y - 5.0), pos2(a, track.max.y + 5.0)], 1.5, DIM);
        }
        let handle = pos2(along(&now.kind), track.center().y);
        m.fill(Rect::from_center_size(handle, vec2(11.0, 20.0)), 3.0, if m.hot(&Spot::Slide) { INK } else { DIM });
        m.spot(track.expand2(vec2(8.0, 9.0)), Spot::Slide);
        y += 24.0;
        if was.is_some() { y = m.para(pos2(x, y), wide, "The line marks the original. Double-click goes back to it.", 11.0, false, LABEL) + 10.0 } else { y += 2.0 }
    }
    let types = values::types(&now.kind);
    if there && !types.is_empty() {
        for t in types {
            let is = t == now.kind;
            let r = Rect::from_min_size(pos2(x, y), vec2(wide, 38.0));
            let spot = Spot::Type(t);
            let original = was.is_some_and(|p| p.kind == t);
            m.fill(r, 3.0, if is { TILE_ON } else if m.hot(&spot) { TILE } else { BAR });
            if is { m.edge(r, 3.0, 1.2, if original { DIM } else { SET }) }
            m.say(pos2(r.min.x + 9.0, r.min.y + 5.0), Align2::LEFT_TOP, values::amount(&t), 12.5, true, if is && !original { SET } else { INK });
            if original { m.say(pos2(r.max.x - 9.0, r.min.y + 6.0), Align2::RIGHT_TOP, "the original", 11.0, false, LABEL) }
            m.say(pos2(r.min.x + 9.0, r.max.y - 5.0), Align2::LEFT_BOTTOM, values::says(&t), 11.0, false, DIM);
            m.spot(r, spot);
            y += 42.0;
        }
        y += 6.0;
    }

    let (two, supply) = (now.kind.ends() == 2, matches!(now.kind, Is::Supply(_)));
    if !supply {
        let lit = |on: bool| if on { Look::Lit(SET) } else { Look::Plain };
        let mut all = vec![("TAKE OUT".to_string(), Spot::Out, lit(place == Some(Change::Out)))];
        if two && was.is_some() { all.push(("BRIDGE".into(), Spot::Bridge, lit(place == Some(Change::Bridged)))) }
        if was.is_some() { all.push(("PUT BACK".into(), Spot::Back, if changed { Look::Plain } else { Look::Off })) }
        y = m.buttons((x, y), wide, all) + 16.0;
    } else if changed {
        y = m.buttons((x, y), wide, vec![("PUT BACK".into(), Spot::Back, Look::Plain)]) + 16.0;
    }
    if supply {
        let net = now.ends[0].clone();
        return m.buttons((x, y), wide, vec![("ITS WIRE, TO ADD A PART".into(), Spot::Net(net), Look::Plain)]) + 4.0;
    }
    if two && there {
        let kinds = || values::new().into_iter().take(3);
        y = heading(m, (x, y), "ADD IN LINE WITH IT");
        y = m.buttons((x, y), wide, kinds().map(|(t, k)| (t.into(), Spot::Series(k), Look::Plain)).collect()) + 12.0;
        y = heading(m, (x, y), "ADD BESIDE IT");
        y = m.buttons((x, y), wide, kinds().map(|(t, k)| (t.into(), Spot::Beside(k), Look::Plain)).collect()) + 16.0;
    }
    y = heading(m, (x, y), "ITS ENDS");
    for (i, (what, net)) in values::ends(&now.kind).iter().zip(&now.ends).enumerate() {
        let r = Rect::from_min_size(pos2(x, y), vec2(wide, 26.0));
        m.say(pos2(x, r.center().y), Align2::LEFT_CENTER, *what, 12.0, false, LABEL);
        let moved = was.is_some_and(|p| p.ends[i] != *net);
        let link = Spot::Net(net.clone());
        let hot = m.hot(&link);
        m.say(pos2(x + 74.0, r.center().y), Align2::LEFT_CENTER, net.as_str(), 12.0, false, if moved { SET } else if hot { INK } else { DIM });
        m.spot(Rect::from_min_max(pos2(x + 70.0, r.min.y), pos2(r.max.x - 60.0, r.max.y)), link);
        let asked = d.ask == Some(Ask::Move(name.into(), i));
        m.button(Rect::from_min_size(pos2(r.max.x - 56.0, r.min.y + 2.0), vec2(56.0, 22.0)), if asked { "CANCEL" } else { "MOVE" }, if asked { Spot::Cancel } else { Spot::Move(i) }, if asked { Look::Lit(CHOSEN) } else { Look::Plain });
        y += 28.0;
    }
    y
}

fn wire(m: &mut Maker, (x, y): (f32, f32), wide: f32, net: &str, c: &Circuit, d: &Desk) -> f32 {
    let seen = &d.seen.as_ref().unwrap().1;
    let stock = c.bench.stock();
    m.say(pos2(x, y), Align2::LEFT_TOP, net, 19.0, true, INK);
    m.button(Rect::from_min_size(pos2(x + wide - 54.0, y), vec2(54.0, 22.0)), "CLOSE", Spot::Leave, Look::Plain);
    let mut y = m.para(pos2(x, y + 24.0), wide, if net == GROUND { "what everything is measured against" } else { "a wire" }, 12.0, false, LABEL) + 14.0;
    y = heading(m, (x, y), "ADD A PART FROM HERE");
    let asked = if let Some(Ask::Add(k, _)) = &d.ask { Some(*k) } else { None };
    y = m.buttons((x, y), wide, values::new().into_iter().map(|(t, k)| (t.into(), Spot::Add(k), if asked == Some(k) { Look::Lit(CHOSEN) } else { Look::Plain })).collect()) + 8.0;
    if asked.is_some() { y = m.buttons((x, y), wide, vec![("CANCEL".into(), Spot::Cancel, Look::Plain)]) + 8.0 }
    y = m.para(pos2(x, y), wide, if asked.is_some() { "Now click the wire that it goes to." } else { "Then click the wire that it goes to. Its value comes after that." }, 12.0, false, if asked.is_some() { CHOSEN } else { DIM }) + 16.0;
    y = heading(m, (x, y), "WHAT IS ON IT");
    let all = on(stock, &seen.changes, net);
    m.buttons((x, y), wide, all.into_iter().map(|p| { let changed = seen.changes.iter().any(|c| c.0 == p); (p.clone(), Spot::Part(p), if changed { Look::Lit(SET) } else { Look::Plain }) }).collect())
}

/// The unit's own knobs and switches.
fn foot<P: Params>(m: &mut Maker, r: Rect, ed: &Editor<P>, ps: &[P1], c: &Circuit, d: &Desk) {
    m.fill(r, 0.0, BAR);
    m.line(&[r.left_top(), r.right_top()], 1.0, RULE);
    let all: Vec<&Control> = ed.panel.rows.iter().flatten().flat_map(|s| &s.controls).collect();
    let each = ((r.width() - 40.0) / all.len().max(1) as f32).min(120.0);
    // the knob that turns the chosen pot
    let mine = if let Some(Pick::Part(p)) = &d.pick { c.wiring.knobs.iter().find(|k| k.0 == p).map(|k| k.1) } else { None };
    for (n, control) in all.iter().enumerate() {
        let (i, x) = (control.index, r.min.x + 20.0 + each * (n as f32 + 0.5));
        let p = &ps[i];
        let label = if mine == Some(i) { CHOSEN } else { LABEL };
        if control.kind.is_button() {
            let on = p.value() > 0.5;
            m.button(Rect::from_center_size(pos2(x, r.min.y + 32.0), vec2(56.0, 26.0)), if on { "ON" } else { "OFF" }, Spot::Press(i), if on { Look::Lit(CHOSEN) } else { Look::Plain });
            if control.label != "ON" { m.say(pos2(x, r.min.y + 62.0), Align2::CENTER_CENTER, control.label, 10.5, true, label) }
            continue;
        }
        let (at, far) = (pos2(x, r.min.y + 30.0), 20.0);
        let arc = |from: f32, to: f32| -> Vec<Pos2> { let n = 2 + (30.0 * (to - from)) as usize; (0..=n).map(|i| { let a = (135.0 + 270.0 * (from + (to - from) * i as f32 / n as f32)).to_radians(); at + far * vec2(a.cos(), a.sin()) }).collect() };
        m.line(&arc(0.0, 1.0), 3.0, TRACK);
        if p.value() > 0.0 { m.line(&arc(0.0, p.value()), 3.0, SET) }
        m.fill(Rect::from_center_size(at, Vec2::splat(28.0)), 14.0, if m.hot(&Spot::Knob(i)) { TILE_ON } else { TILE });
        let a = (135.0 + 270.0 * p.value()).to_radians();
        m.line(&[at + 5.0 * vec2(a.cos(), a.sin()), at + 13.0 * vec2(a.cos(), a.sin())], 2.0, INK);
        m.say(pos2(x, r.min.y + 62.0), Align2::CENTER_CENTER, control.label, 10.5, true, label);
        m.say(pos2(x, r.min.y + 77.0), Align2::CENTER_CENTER, p.text(p.value()), 11.5, false, DIM);
        m.spot(Rect::from_center_size(pos2(x, r.min.y + 44.0), vec2((each - 4.0).min(76.0), 80.0)), Spot::Knob(i));
    }
}
