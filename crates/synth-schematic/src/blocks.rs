//! Where each kind of block puts what is in it.

pub mod listed;

use crate::{Anchor, Device, Drawn, EARTH, Knob, Net, Rect, Sheet, Symbol, Text, Wire};
use synth_dsp::schematic::{About, Block, Charge, Chopper, Kind, Level, Origin, Part, Pot, Source};

/// The grid, and how near two things may come.
const STEP: i32 = 10;
const ROOM: i32 = 5;
/// From a block's end to the wire that goes up or down there.
const MARGIN: i32 = 10;

pub fn ground((x, y): (i32, i32)) -> Rect {
    Rect { x0: x - 10, y0: y + 1, x1: x + 10, y1: y + 11 }
}

/// A block, drawn from where its left end is at 0, 0.
#[derive(Default)]
pub struct Picture {
    /// With the number each will have in `Sheet::parts`, which is what devices know it by.
    parts: Vec<(usize, Drawn)>,
    wires: Vec<Wire>,
    grounds: Vec<(i32, i32)>,
    titles: Vec<Text>,
    /// What others must stay clear of.
    taken: Vec<Rect>,
    /// Its level wires. What is on the same line, or hangs from it, starts on them; what is above or below must stay clear of them too.
    level: Vec<Rect>,
    /// Its right end.
    end: (i32, i32),
}

/// Draws blocks. A copy of it can be tried out and thrown away.
#[derive(Clone, Default)]
pub struct Draw {
    pub sheet: Sheet,
    made: usize,
    /// The one that what is drawn now belongs to.
    section: Option<usize>,
    /// In a listed drawing: the nets at which the line turned.
    turns: Vec<Net>,
}

impl Picture {
    fn wire(&mut self, net: Net, points: &[(i32, i32)]) {
        let mut points = points.to_vec();
        points.dedup();
        if points.len() < 2 { return }
        for p in points.windows(2) {
            if p[0].0 == p[1].0 { self.taken.push(Rect { x0: p[0].0 - 1, y0: p[0].1.min(p[1].1) + 6, x1: p[0].0 + 1, y1: p[0].1.max(p[1].1) - 6 }) }
            else { self.level.push(Rect { x0: p[0].0.min(p[1].0), y0: p[0].1 - 1, x1: p[0].0.max(p[1].0), y1: p[0].1 + 1 }) }
        }
        self.wires.push(Wire { net, points });
    }
    fn part(&mut self, (number, p): (usize, Drawn)) -> usize {
        self.taken.push(p.rect());
        self.taken.extend(p.words().map(Text::rect));
        for (x, y, n) in &p.pins {
            if *n == EARTH && p.upright { self.ground((*x, *y)) }
        }
        self.parts.push((number, p));
        number
    }
    fn ground(&mut self, at: (i32, i32)) {
        self.taken.push(ground(at));
        self.grounds.push(at);
    }
    fn fits(&self, other: &Self, by: (i32, i32)) -> bool {
        !other.taken.iter().any(|o| { let o = o.moved(by); self.taken.iter().any(|t| t.meets(&o, ROOM)) })
    }
    fn add(&mut self, other: Self, by: (i32, i32)) {
        let to = |p: (i32, i32)| (p.0 + by.0, p.1 + by.1);
        self.parts.extend(other.parts.into_iter().map(|(i, mut p)| {
            p.at = to(p.at);
            p.label.at = to(p.label.at);
            if let Some(a) = &mut p.amount { a.at = to(a.at) }
            for q in &mut p.pins { (q.0, q.1) = to((q.0, q.1)) }
            (i, p)
        }));
        self.wires.extend(other.wires.into_iter().map(|w| Wire { net: w.net, points: w.points.into_iter().map(to).collect() }));
        self.grounds.extend(other.grounds.into_iter().map(to));
        self.titles.extend(other.titles.into_iter().map(|t| Text { at: to(t.at), ..t }));
        self.taken.extend(other.taken.into_iter().map(|r| r.moved(by)));
        self.level.extend(other.level.into_iter().map(|r| r.moved(by)));
    }
    fn right(&self) -> i32 {
        self.taken.iter().map(|r| r.x1).max().unwrap_or(0).max(self.end.0)
    }
    /// Where a wire can go up or down after it: at its end, or further on if something in it hangs over by more than this.
    fn reach(&self, over: i32) -> i32 {
        // an upright wire at its end is no obstacle for another
        let right = self.taken.iter().filter(|r| r.x1 - r.x0 > 2 || r.x1 > self.end.0 + 1).map(|r| r.x1).max().unwrap_or(0);
        if right > self.end.0 + over { (right + ROOM + STEP - 1).div_euclid(STEP) * STEP } else { self.end.0 }
    }
    /// The first of these places where `other` is clear of what is here. `along`: on the line that both are on, whose own wires are no obstacle.
    fn place(&self, other: &Self, along: bool, places: impl Iterator<Item = (i32, i32)>) -> (i32, i32) {
        let meet = |a: &Rect, b: &Rect| a.meets(b, ROOM);
        places.take(1000).find(|by| {
            let off = |r: &Rect| !along || r.y0 != by.1 - 1;
            let level = || self.level.iter().filter(|r| off(r));
            let theirs: Vec<_> = other.level.iter().map(|r| r.moved(*by)).filter(off).collect();
            self.fits(other, *by) && !theirs.iter().any(|t| self.taken.iter().chain(level()).any(|r| meet(r, t)))
                && !other.taken.iter().any(|t| { let t = t.moved(*by); level().any(|r| meet(r, &t)) })
        }).expect("a block has no room anywhere")
    }
    fn first(&self, other: &Self, places: impl Iterator<Item = (i32, i32)>) -> (i32, i32) {
        self.place(other, false, places)
    }
    fn along(&self, other: &Self, places: impl Iterator<Item = (i32, i32)>) -> (i32, i32) {
        self.place(other, true, places)
    }
}

/// "0.056 µF" as "56 nF", to two figures.
pub fn amount(kind: Kind, v: f64) -> String {
    let (scale, unit) = match kind {
        Kind::Capacitor if v >= 0.999e-7 => (1e6, "µF"),
        Kind::Capacitor if v >= 0.999e-9 => (1e9, "nF"),
        Kind::Capacitor => (1e12, "pF"),
        Kind::Resistor if v >= 1e6 => (1e-6, "MΩ"),
        Kind::Resistor if v >= 1e3 => (1e-3, "kΩ"),
        Kind::Resistor => (1.0, "Ω"),
    };
    let x = v * scale;
    let digits = (1 - x.log10().floor() as i32).max(0) as usize;
    let text = format!("{x:.digits$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    format!("{text} {unit}")
}
fn text(x: i32, y: i32, anchor: Anchor, text: impl Into<String>) -> Text {
    Text { at: (x, y), anchor, text: text.into() }
}
/// Its first block already goes down from where it starts.
fn starts_with_bus(b: &Block) -> bool {
    match b {
        Block::Row(blocks) => blocks.first().is_some_and(starts_with_bus),
        Block::Titled(_, b) => starts_with_bus(b),
        Block::Balance(..) | Block::Charge(_) => true,
        _ => false,
    }
}
/// The section that parts at its end belong to, if it is titled.
fn title(b: &Block) -> Option<&'static str> {
    match b {
        Block::Titled(t, b) => title(b).or(Some(t)),
        _ => None,
    }
}
/// Takes up to `most` parts off its end.
fn split(b: &Block, most: usize) -> (Block, Vec<Part>) {
    match b {
        Block::Titled(t, b) => { let (b, tail) = split(b, most); (Block::Titled(t, Box::new(b)), tail) }
        Block::Row(blocks) => {
            let n = blocks.iter().rev().take(most).take_while(|b| matches!(b, Block::Part(_))).count();
            let (rest, tail) = blocks.split_at(blocks.len() - n);
            (Block::Row(rest.to_vec()), tail.iter().map(|b| if let Block::Part(p) = b { *p } else { unreachable!() }).collect())
        }
        _ => (b.clone(), vec![]),
    }
}

impl Draw {
    pub fn whole(mut self, block: &Block) -> Sheet {
        let (from, to) = (self.net("Input"), if block.stays() { 0 } else { self.net("Output") });
        let picture = self.block(block, from, to);
        self.finish(picture)
    }
    fn finish(self, picture: Picture) -> Sheet {
        let mut s = self.sheet;
        let mut parts = picture.parts;
        parts.sort_by_key(|p| p.0);
        s.parts = parts.into_iter().map(|p| p.1).collect();
        (s.wires, s.grounds, s.titles) = (picture.wires, picture.grounds, picture.titles);
        let all = picture.taken.iter().copied().chain(s.wires.iter().flat_map(|w| w.points.iter().map(|p| Rect { x0: p.0, y0: p.1, x1: p.0, y1: p.1 })));
        s.frame = all.reduce(|a, b| Rect { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) });
        s.dots = dots(&s);
        s
    }

    fn net(&mut self, name: impl Into<String>) -> Net {
        self.sheet.nets.push(name.into());
        self.sheet.nets.len() - 1
    }
    fn knob(&mut self, p: &Pot) -> usize {
        self.sheet.knobs.push(Knob { label: p.label, at: p.at });
        self.sheet.knobs.len() - 1
    }
    /// A symbol and what it stands for; it gets the next number.
    fn make(&mut self, symbol: Symbol, at: (i32, i32), upright: bool, pins: &[(i32, i32, Net)], label: Text, about: About) -> (usize, Drawn) {
        self.made += 1;
        let linear = matches!(symbol, Symbol::Amplifier | Symbol::Follower);
        // its tip or wiper, else its right or lower end, unless that is ground
        let gives = pins.get(2).filter(|_| symbol != Symbol::Transistor).or(pins.get(1)).map(|p| p.2).filter(|n| *n != EARTH).unwrap_or(pins[0].2);
        (self.made - 1, Drawn { symbol, at, upright, pins: pins.to_vec(), value: None, label, amount: None, about, linear, gives, section: self.section })
    }
    /// A resistor or capacitor around `at`, 60 long.
    fn piece(&mut self, p: &Part, (x, y): (i32, i32), upright: bool, nets: [Net; 2], label: Text, linear: bool) -> (usize, Drawn) {
        let symbol = match p.kind { Kind::Resistor => Symbol::Resistor, Kind::Capacitor => Symbol::Capacitor };
        let pins = if upright { [(x, y - 30, nets[0]), (x, y + 30, nets[1])] } else { [(x - 30, y, nets[0]), (x + 30, y, nets[1])] };
        let (n, drawn) = self.make(symbol, (x, y), upright, &pins, label, p.about);
        (n, Drawn { value: Some(p.value), linear, ..drawn })
    }
    fn label(p: &Part) -> String {
        format!("{} {}{}", p.about.number, amount(p.kind, p.value), Self::star(&p.about)).trim_start().into()
    }
    /// Marks a value that is ours.
    fn star(about: &About) -> &'static str { if about.origin == Origin::Ours { " *" } else { "" } }
    /// What follows is in this section, until the one it returns is put back.
    fn enter(&mut self, title: &'static str) -> Option<usize> {
        let all = &mut self.sheet.sections;
        let n = all.iter().position(|t| *t == title).unwrap_or_else(|| { all.push(title); all.len() - 1 });
        self.section.replace(n)
    }
    /// One on the line, its value above it; with leads, if the value is so long that a wire beside it would touch it.
    fn lying(&mut self, p: &Part, nets: [Net; 2], linear: bool) -> Picture {
        let value = text(0, -18, Anchor::Middle, Self::label(p));
        let space = value.rect();
        let lead = ((space.x1 - space.x0 - 14 - 60).max(0) + 2 * STEP - 1) / (2 * STEP) * STEP;
        let (x, end) = (lead + 30, 2 * lead + 60);
        let mut out = Picture { end: (end, 0), ..Default::default() };
        out.wire(nets[0], &[(0, 0), (lead, 0)]);
        out.part(self.piece(p, (x, 0), false, nets, Text { at: (x, -18), ..value }, linear));
        out.wire(nets[1], &[(lead + 60, 0), (end, 0)]);
        out
    }

    fn block(&mut self, b: &Block, from: Net, to: Net) -> Picture {
        match b {
            Block::Part(p) => self.lying(p, [from, to], true),
            Block::Shunt(p) => {
                let mut out = Picture::default();
                out.part(self.piece(p, (0, 30), true, [from, EARTH], text(16, 36, Anchor::Start, Self::label(p)), true));
                out
            }
            Block::Row(blocks) => self.row(blocks, from, to),
            Block::Beside(blocks) => {
                let rows = blocks.iter().map(|b| self.block(b, from, to)).collect();
                beside(rows, from, to)
            }
            Block::Amplifier(across, about) => self.amplifier(across, about, from, to),
            Block::Follower(about) => {
                let mut out = Picture { end: (50, 0), ..Default::default() };
                out.part(self.make(Symbol::Follower, (0, 0), false, &[(0, 0, from), (50, 0, to)], text(0, 0, Anchor::Start, ""), *about));
                out
            }
            Block::Balance(ways, pot) => self.balance(ways, pot, from, to),
            Block::Sum(ways, then) => self.sum(ways, then, from, to),
            Block::Titled(title, b) => {
                let before = self.enter(title);
                let mut out = self.block(b, from, to);
                self.section = before;
                let top = out.taken.iter().map(|r| r.y0).min().unwrap_or(0) + 11;
                let title = Picture { titles: vec![text(0, 0, Anchor::Start, title.to_uppercase())], taken: vec![text(0, 0, Anchor::Start, title.to_uppercase()).rect()], ..Default::default() };
                let by = out.first(&title, (0..).map(|i| (14, top - i * STEP)));
                out.add(title, by);
                out
            }
            Block::Tap(_, name) => {
                self.sheet.nets[from] = (*name).into();
                Picture::default()
            }
            Block::Source(s) => self.source(s, from),
            Block::Charge(c) => self.charge(c, from, to),
            Block::Chopper(c) => self.chopper(c, from, 0),
            Block::Level(l) => self.level(l, from, to),
            Block::Output(about) => {
                let mut out = Picture { end: (44, 0), ..Default::default() };
                out.wire(from, &[(0, 0), (12, 0)]);
                out.part(self.make(Symbol::Output, (32, 0), false, &[(12, 0, from)], text(32, -20, Anchor::Middle, "OUT"), *about));
                out
            }
        }
    }

    /// Each as near to the one before as it fits, so what hangs from the line may lie under what is on it.
    fn row(&mut self, blocks: &[Block], from: Net, to: Net) -> Picture {
        let last = blocks.iter().rposition(|b| !b.stays());
        let mut out = Picture::default();
        let mut at = from;
        for (i, b) in blocks.iter().enumerate() {
            let next = if b.stays() { at } else if Some(i) == last { to } else { self.net("") };
            let (x, y) = out.end;
            let (picture, by) = if let Block::Chopper(c) = b {
                // it may hang lower instead, clear of what hangs from the line to the left of it
                let before = self.clone();
                let mut tries = (0..100).flat_map(|i| (0..=10).map(move |stem| (x + i * STEP, stem * STEP)));
                loop {
                    let (x, stem) = tries.next().expect("a chopper has no room anywhere");
                    *self = before.clone();
                    let picture = self.chopper(c, at, stem);
                    if out.fits(&picture, (x, y)) { break (picture, (x, y)) }
                }
            } else {
                let picture = self.block(b, at, next);
                let by = out.along(&picture, (0..).map(|i| (x + i * STEP, y)));
                (picture, by)
            };
            out.wire(at, &[(x, y), by]);
            let end = (by.0 + picture.end.0, by.1 + picture.end.1);
            out.add(picture, by);
            out.end = end;
            if self.sheet.nets[next].is_empty() && let Some(p) = out.parts.last() { self.sheet.nets[next] = format!("After: {}", p.1.about.name) }
            at = next;
        }
        out
    }

    fn amplifier(&mut self, across: &Block, about: &About, from: Net, to: Net) -> Picture {
        let minus = self.net(format!("{}, − input", about.name));
        let across = self.block(across, minus, to);
        let (left, right) = (MARGIN, MARGIN + across.reach(-3).max(110));
        let x = left + ((right - left - 70) / 2).max(20) / STEP * STEP;
        let mut out = Picture { end: (right, -20), ..Default::default() };
        out.part(self.make(Symbol::Amplifier, (x, -20), false, &[(x, -40, minus), (x, 0, from), (x + 70, -20, to)], text(0, 0, Anchor::Start, ""), *about));
        out.wire(from, &[(0, 0), (x, 0)]);
        out.wire(minus, &[(left, -40), (x, -40)]);
        out.wire(to, &[(x + 70, -20), (right, -20)]);
        let by = out.first(&across, (0..).map(|i| (left, -80 - i * STEP)));
        let end = (across.end.0 + by.0, across.end.1 + by.1);
        out.add(across, by);
        out.wire(minus, &[by, (left, -40)]);
        out.wire(to, &[end, (right, end.1), (right, -20)]);
        out
    }

    fn balance(&mut self, ways: &[Block; 2], pot: &Pot, from: Net, to: Net) -> Picture {
        let ends = [self.net(format!("{}, one end", pot.label)), self.net(format!("{}, other end", pot.label))];
        let knob = self.knob(pot);
        let lead = 2 * MARGIN;
        let mut out = Picture::default();
        let a = self.block(&ways[0], from, ends[0]);
        let ea = (a.end.0 + lead, a.end.1);
        let far = a.reach(-3) + lead;
        out.add(a, (lead, 0));
        let mut b = self.block(&ways[1], from, ends[1]);
        let far = far.max(b.reach(-3) + lead) + 2 * MARGIN;
        // the wires from both ends to the knob
        out.level.push(Rect { x0: ea.0, y0: ea.1 - 1, x1: far, y1: ea.1 + 1 });
        b.level.push(Rect { x0: b.end.0, y0: b.end.1 - 1, x1: far - lead, y1: b.end.1 + 1 });
        // room for the knob between the two ends
        let least = (ea.1 - b.end.1 + 60).max(60);
        let by = out.first(&b, (0..).map(|i| (lead, least + i * STEP)));
        let eb = (b.end.0 + by.0, b.end.1 + by.1);
        out.add(b, by);
        out.wire(from, &[(0, 0), (lead, 0)]);
        out.wire(from, &[(0, 0), (0, by.1), by]);
        let y = (ea.1 + eb.1) / 2 / STEP * STEP;
        let mut symbol = Picture::default();
        symbol.part(self.make(Symbol::Pot, (0, 0), true, &[(0, -30, ends[0]), (0, 30, ends[1]), (30, 0, to)], text(-18, 5, Anchor::End, pot.label), pot.about));
        let x = out.first(&symbol, (0..).map(|i| (far + i * STEP, y))).0;
        out.add(symbol, (x, y));
        out.wire(ends[0], &[ea, (x, ea.1), (x, y - 30)]);
        out.wire(ends[1], &[eb, (x, eb.1), (x, y + 30)]);
        out.end = (x + 30, y);
        self.sheet.devices.push(Device::Balance { knob, ohms: pot.ohms, ends, wiper: to });
        out
    }

    /// The first way is on the line, and what follows the sum too. The other is below, and ends in a line of its own that comes back to the sum: with as
    /// many of its last parts on it as make the drawing narrowest.
    fn sum(&mut self, [first, way]: &[Block; 2], then: &Block, from: Net, to: Net) -> Picture {
        let sum = self.net("Sum");
        let lead = |b: &Block| if starts_with_bus(b) { 0 } else { 2 * MARGIN };
        let mut out = Picture::default();
        let x = lead(first);
        let first = self.block(first, from, sum);
        let end = (first.end.0 + x, first.end.1);
        let meet = (first.reach(-3) + x, end.1);
        out.wire(from, &[(0, 0), (x, 0)]);
        out.add(first, (x, 0));
        out.wire(sum, &[end, meet]);
        let then = self.block(then, sum, to);
        let by = out.along(&then, (2..).map(|i| (meet.0 + i * STEP, meet.1)));
        out.wire(sum, &[meet, by]);
        out.end = (by.0 + then.end.0, by.1 + then.end.1);
        out.add(then, by);

        let x = lead(way);
        let before = self.clone();
        let most = split(way, usize::MAX).1.len();
        let (_, best) = (0..=most).map(|n| { *self = before.clone(); (self.returning(way, n, from, sum, meet.0 - x).0.right(), n) }).min().unwrap();
        *self = before;
        let (picture, back) = self.returning(way, best, from, sum, meet.0 - x);
        // nothing of it may be in the way of what comes after
        out.level.push(Rect { x0: out.end.0, y0: out.end.1 - 1, x1: 10_000, y1: out.end.1 + 1 });
        let by = out.first(&picture, (0..).map(|i| (x, meet.1 + i * STEP)));
        out.level.pop();
        out.add(picture, by);
        out.wire(from, &[(0, 0), (0, by.1), by]);
        out.wire(sum, &[(meet.0, back + by.1), meet]);
        out
    }
    /// A way that comes back at `x` with its last `n` parts, and the height it does so at.
    fn returning(&mut self, way: &Block, n: usize, from: Net, sum: Net, x: i32) -> (Picture, i32) {
        let (rest, tail) = split(way, n);
        let mut turn = if tail.is_empty() { sum } else { self.net("") };
        let mut out = self.block(&rest, from, turn);
        let last = turn;
        let before = self.section;
        if let Some(t) = title(way) { self.enter(t); }
        // from the right to the left, in the order the signal takes them
        let mut width = 0;
        let mut back = Picture::default();
        for (i, p) in tail.iter().enumerate() {
            let next = if i + 1 == tail.len() { sum } else { self.net(format!("After: {}", p.about.name)) };
            let mut part = self.lying(p, [next, turn], true);
            part.parts[0].1.gives = next;
            width += part.end.0;
            back.add(part, (-width, 0));
            turn = next;
        }
        self.section = before;
        if width > 0 {
            // the last one's value may be a little wider than the part
            back.wire(sum, &[(-width - MARGIN, 0), (-width, 0)]);
            width += MARGIN;
        }
        let far = ((out.right() + ROOM).max(out.end.0) + STEP - 1).div_euclid(STEP) * STEP;
        let far = far.max(x + width + MARGIN);
        back.level.push(Rect { x0: 0, y0: -1, x1: far - x - width, y1: 1 });
        // from its left end it goes up to the sum, past all of this way
        back.taken.push(Rect { x0: -width - 1, y0: -10_000, x1: 1 - width, y1: -6 });
        let y = out.first(&back, (0..).map(|i| (x + width, out.end.1 - 40 - i * STEP))).1;
        back.taken.pop();
        out.add(back, (x + width, y));
        let end = out.end;
        out.wire(last, &[end, (far, end.1), (far, y), (x + width, y)]);
        // wider than a wire, so that `reach` takes it for an obstacle even if the whole sum ends right above it
        out.taken.push(Rect { x0: far - 2, y0: y, x1: far + 2, y1: end.1 });
        (out, y)
    }

    fn source(&mut self, s: &Source, net: Net) -> Picture {
        let mut out = Picture { end: (40, 0), ..Default::default() };
        out.part(self.make(Symbol::Pulse, (20, 0), false, &[(40, 0, net)], text(20, -28, Anchor::Middle, s.label), s.about));
        self.sheet.devices.push(Device::Source { net, plain: s.plain, most: s.most });
        out
    }

    fn charge(&mut self, c: &Charge, from: Net, to: Net) -> Picture {
        let label = c.pot.label;
        let [wiper, foot_net, behind] = [format!("{label}’s wiper"), format!("Under {label}"), "Behind the diode".into()].map(|n: String| self.net(n));
        let knob = self.knob(&c.pot);
        let mut out = Picture { end: (160, 30), ..Default::default() };
        out.part(self.make(Symbol::Pot, (0, 30), true, &[(0, 0, from), (0, 60, foot_net), (30, 30, wiper)], text(18, 62, Anchor::Start, label), c.pot.about));
        let share = text(16, 96, Anchor::Start, format!("1/{:.0}", 1.0 / c.foot));
        out.part(self.make(Symbol::Resistor, (0, 90), true, &[(0, 60, foot_net), (0, 120, EARTH)], share, c.foot_about));
        out.wire(wiper, &[(30, 30), (40, 30)]);
        out.part(self.make(Symbol::Diode, (70, 30), false, &[(40, 30, wiper), (100, 30, behind)], text(70, 12, Anchor::Middle, format!("{:.1} V{}", c.drop, Self::star(&c.diode))), c.diode));
        let through = out.part(self.piece(&c.through, (130, 30), false, [behind, to], text(130, 12, Anchor::Middle, Self::label(&c.through)), false));
        self.sheet.devices.push(Device::Charge { knob, from, wiper, foot_net, foot: c.foot, drop: c.drop, behind, to, through });
        out
    }

    /// Hangs from the line, `stem` lower than it has to.
    fn chopper(&mut self, c: &Chopper, at: Net, stem: i32) -> Picture {
        let name = c.transistor.number;
        let [collector, emitter_net, base, noise, supply] =
            [format!("{name}’s collector"), format!("{name}’s emitter"), format!("{name}’s base"), "Noise".into(), "+15 V supply".into()].map(|n: String| self.net(n));
        let mut out = Picture::default();
        let y = stem + 10;
        out.wire(at, &[(0, 0), (0, y)]);
        let (n, diode) = self.make(Symbol::Diode, (0, y + 30), true, &[(0, y, at), (0, y + 60, collector)], text(16, y + 36, Anchor::Start, c.diode.number), c.diode);
        out.part((n, Drawn { gives: collector, ..diode }));
        out.wire(collector, &[(0, y + 60), (0, y + 80)]);
        let q = y + 110;
        let (n, transistor) = self.make(Symbol::Transistor, (0, q), true, &[(0, q - 30, collector), (0, q + 30, emitter_net), (-20, q, base)], text(16, q + 5, Anchor::Start, name), c.transistor);
        out.part((n, Drawn { gives: collector, ..transistor }));
        let emitter = out.part(self.piece(&c.emitter, (0, q + 60), true, [emitter_net, EARTH], text(16, q + 66, Anchor::Start, Self::label(&c.emitter)), false));
        out.wire(base, &[(-60, q), (-20, q)]);
        out.wire(base, &[(-30, q - 10), (-30, q)]);
        let bias = out.part(self.piece(&c.bias, (-30, q - 40), true, [supply, base], text(-46, q - 34, Anchor::End, Self::label(&c.bias)), false));
        out.wire(supply, &[(-30, q - 78), (-30, q - 70)]);
        let volts = text(-46, q - 62, Anchor::End, "+15 V");
        out.taken.push(volts.rect());
        out.titles.push(volts);
        let couple = out.part(self.piece(&c.couple, (-90, q), false, [noise, base], text(-90, q + 28, Anchor::Middle, Self::label(&c.couple)), false));
        out.wire(noise, &[(-130, q), (-120, q)]);
        out.part(self.make(Symbol::Noise, (-150, q), false, &[(-130, q, noise)], text(-150, q + 38, Anchor::Middle, "NOISE"), c.noise));
        self.sheet.devices.push(Device::Chopper { at, noise, base, emitter_net, collector, supply, bias, couple, emitter });
        out
    }

    fn level(&mut self, l: &Level, sum: Net, to: Net) -> Picture {
        let knob = self.knob(&l.pot);
        let mut pot = Picture { end: (60, 0), ..Default::default() };
        let label = format!("{} {}", l.pot.label, amount(Kind::Resistor, l.pot.ohms));
        pot.part(self.make(Symbol::Rheostat, (30, 0), false, &[(0, 0, sum), (60, 0, to)], text(30, -20, Anchor::Middle, label), l.pot.about));
        let (r, c) = (self.lying(&l.beside, [sum, to], false), self.lying(&l.treble, [sum, to], false));
        let (beside_, treble) = (r.parts[0].0, c.parts[0].0);
        let mut amplifier = Picture { end: (100, 20), ..Default::default() };
        let (n, drawn) = self.make(Symbol::Amplifier, (30, 20), false, &[(30, 0, sum), (30, 40, EARTH), (100, 20, to)], text(0, 0, Anchor::Start, ""), l.amplifier);
        amplifier.part((n, Drawn { linear: false, ..drawn }));
        amplifier.wire(sum, &[(0, 0), (30, 0)]);
        amplifier.wire(EARTH, &[(30, 40), (14, 40), (14, 52)]);
        amplifier.ground((14, 52));
        self.sheet.devices.push(Device::Level { knob, ohms: l.pot.ohms, sum, out: to, beside: beside_, treble });
        beside(vec![pot, r, c, amplifier], sum, to)
    }
}

/// Between the same two nets: the last on the line, the others above it.
fn beside(mut rows: Vec<Picture>, from: Net, to: Net) -> Picture {
    let main = rows.pop().expect("nothing is beside nothing");
    let width = rows.iter().map(|r| r.reach(MARGIN - 3)).max().unwrap_or(0).max(main.reach(MARGIN - 3)) + 2 * MARGIN;
    let x = |r: &Picture| (width - r.reach(MARGIN - 3)) / 2 / STEP * STEP;
    let mut out = Picture { end: (width, main.end.1), ..Default::default() };
    let mut top = [(0, 0), out.end];
    let place = |out: &mut Picture, row: Picture, by: (i32, i32)| {
        let end = (by.0 + row.end.0, by.1 + row.end.1);
        out.wire(from, &[(0, by.1), by]);
        out.wire(to, &[end, (width, end.1)]);
        out.add(row, by);
        end.1
    };
    let at = (x(&main), 0);
    place(&mut out, main, at);
    let mut y = -30;
    for mut row in rows.into_iter().rev() {
        let x = x(&row);
        // the wires it will have at its ends
        row.level.extend([Rect { x0: -x, y0: -1, x1: 0, y1: 1 }, Rect { x0: row.end.0, y0: row.end.1 - 1, x1: width - x, y1: row.end.1 + 1 }]);
        let by = out.first(&row, (0..).map(|i| (x, y - i * STEP)));
        top[0].1 = top[0].1.min(by.1);
        let right = place(&mut out, row, by);
        top[1].1 = top[1].1.min(right);
        y = by.1 - 30;
    }
    out.wire(from, &[top[0], (0, 0)]);
    out.wire(to, &[top[1], out.end]);
    out
}

/// Where three or more ways of a net meet.
fn dots(s: &Sheet) -> Vec<(i32, i32, Net)> {
    let mut at: Vec<(i32, i32, Net)> = s.wires.iter().flat_map(|w| w.points.iter().map(|p| (p.0, p.1, w.net))).chain(s.parts.iter().flat_map(|p| p.pins.clone())).filter(|p| p.2 != EARTH).collect();
    at.sort();
    at.dedup();
    at.retain(|(x, y, n)| {
        let mut ways = [false; 4];
        for w in s.wires.iter().filter(|w| w.net == *n) {
            for p in w.points.windows(2) {
                let ((x0, x1), (y0, y1)) = ((p[0].0.min(p[1].0), p[0].0.max(p[1].0)), (p[0].1.min(p[1].1), p[0].1.max(p[1].1)));
                if y0 == y1 && y0 == *y && (x0..=x1).contains(x) { ways[0] |= x0 < *x; ways[1] |= x1 > *x }
                if x0 == x1 && x0 == *x && (y0..=y1).contains(y) { ways[2] |= y0 < *y; ways[3] |= y1 > *y }
            }
        }
        for p in s.parts.iter().filter(|p| p.pins.contains(&(*x, *y, *n))) {
            let (dx, dy) = (p.at.0 - x, p.at.1 - y);
            // an amplifier's pins are on its left side and at its tip
            let across = matches!(p.symbol, Symbol::Amplifier | Symbol::Follower);
            if across { ways[(dx == 0) as usize] = true } else if dx.abs() > dy.abs() { ways[(dx > 0) as usize] = true } else { ways[2 + (dy > 0) as usize] = true }
        }
        ways.iter().filter(|w| **w).count() > 2
    });
    at
}
