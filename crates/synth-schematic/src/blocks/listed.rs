//! Draws a circuit that is a list (`synth_dsp::breadboard`), with everything that a list can hold: transistors, chips, supplies, and ways back around a chip.
//!
//! An `Item` says which part comes next and which way it goes; its values, its ends and what it is joined to come from the list. So a drawing can't show another circuit than the one
//! that sounds: a part that isn't where an item says is an error, and `missing` tells of what no item names.
use super::*;
use synth_dsp::breadboard::{GROUND, Kind as Is, List, Part as Listed};

/// What comes next on the line, which goes from left to right and holds one net at a time.
#[derive(Clone, Copy, Debug)]
pub enum Item {
    /// A part with two ends, on the line: after it comes the net at its other end.
    On(&'static str),
    /// Hang from the line one under the other, and end at ground.
    Down(&'static [&'static str]),
    /// Stand on the line. The last is a supply.
    Up(&'static [&'static str]),
    /// A chip with its + input on the line, which goes on from its output. `across` lie from its output back to its − input, and each of `feet` goes from there to ground.
    Chip { chip: &'static str, across: &'static [&'static str], feet: &'static [&'static [&'static str]] },
    /// A transistor with its first end on the line, which goes on from its last, and the supply that its middle one is at.
    Follower(&'static str, &'static str),
    /// These have a name together.
    Titled(&'static str, &'static [Item]),
    /// The line goes on below, from the left again.
    Turn,
}

/// The longest that a value or a type may be written, so that there is room for every one that a part can get.
const WIDEST: &str = "4.75 MΩ";
/// From the lowest of one line to the highest of the next, with the wire between them.
const BETWEEN: i32 = 30;

type Got<T> = Result<T, String>;
struct Listing<'a> {
    draw: Draw,
    list: &'a List,
}

/// The nets of the list by number, as a listed drawing has them.
fn number(list: &List, net: &str) -> Net {
    if net == GROUND { EARTH } else { list.nets().iter().position(|n| *n == net).unwrap() }
}

pub fn listed(list: &List, items: &[Item]) -> Got<Sheet> {
    let mut it = Listing { draw: Draw::default(), list };
    it.draw.sheet.nets = list.nets().iter().map(|n| n.to_string()).collect();
    let mut lines = vec![Picture::default()];
    let mut at = number(list, &list.input);
    it.jack(&mut lines[0], Symbol::Input, at, "IN");
    it.items(items, &mut at, &mut lines)?;
    if at != number(list, &list.output) { return Err(format!("the line ends at {}, and not at the output", it.name(at))) }
    let last = lines.last_mut().unwrap();
    it.jack(last, Symbol::Output, at, "OUT");
    // one line under the other; from the end of each a wire goes round to the start of the next
    let wide = lines.iter().map(Picture::right).max().unwrap() + 2 * MARGIN;
    let mut lines = lines.into_iter();
    let mut all = lines.next().unwrap();
    for (line, net) in lines.zip(it.turns()) {
        let low = |p: &Picture| p.taken.iter().chain(&p.level).map(|r| r.y1).max().unwrap_or(0);
        let high = line.taken.iter().chain(&line.level).map(|r| r.y0).min().unwrap_or(0);
        let way = (low(&all) + BETWEEN / 2).div_euclid(STEP) * STEP + STEP;
        let y = (way + BETWEEN - high).div_euclid(STEP) * STEP + STEP;
        let from = all.end;
        all.wire(net, &[from, (wide, from.1), (wide, way), (0, way), (0, y)]);
        let end = line.end;
        all.add(line, (0, y));
        all.end = (end.0, end.1 + y);
    }
    let mut s = it.draw.finish(all);
    s.parts.iter_mut().for_each(|p| p.linear = false);
    Ok(s)
}

impl Listing<'_> {
    fn name(&self, net: Net) -> &str {
        if net == EARTH { GROUND } else { &self.draw.sheet.nets[net] }
    }
    fn part(&self, name: &str) -> Got<Listed> {
        self.list.parts.iter().find(|p| p.name == name).cloned().ok_or(format!("the list has no {name}"))
    }
    fn number(&self, net: &str) -> Net {
        number(self.list, net)
    }
    fn turns(&self) -> Vec<Net> {
        self.draw.turns.clone()
    }

    /// `pins` in the order of the part's ends. Its name goes over or beside it, and its value or type under that.
    fn symbol(&mut self, name: &'static str, symbol: Symbol, at: (i32, i32), upright: bool, pins: &[(i32, i32, Net)], label: Text, amount: Text) -> (usize, Drawn) {
        let (n, drawn) = self.draw.make(symbol, at, upright, pins, label, About { name, ..About::default() });
        (n, Drawn { amount: Some(amount), ..drawn })
    }
    fn kind(kind: Is) -> Got<Symbol> {
        Ok(match kind {
            Is::Resistor(_) => Symbol::Resistor, Is::Capacitor(_) => Symbol::Capacitor, Is::Coil(_) => Symbol::Coil, Is::Pot(_) => Symbol::Rheostat, Is::Diode(_) => Symbol::Diode, Is::Wire => Symbol::Wire,
            _ => return Err(format!("a {} has more than two ends", kind.word())),
        })
    }
    /// The nets at both ends of a part: this one and the other, and whether this is its first.
    fn from(&self, p: &Listed, net: Net) -> Got<(Net, bool)> {
        let ends = [&p.ends[0], &p.ends[1]].map(|e| self.number(e));
        if ends[0] == net { Ok((ends[1], true)) } else if ends[1] == net { Ok((ends[0], false)) } else { Err(format!("{} isn't at {}", p.name, self.name(net))) }
    }
    /// One that lies on a line, from left to right, 80 long.
    fn lying(&mut self, name: &'static str, from: Net) -> Got<(Picture, Net)> {
        let p = self.part(name)?;
        let symbol = Self::kind(p.kind)?;
        let (to, first) = self.from(&p, from)?;
        let mut pins = [(10, 0, from), (70, 0, to)];
        if !first { pins.reverse() }
        let mut out = Picture { end: (80, 0), ..Default::default() };
        out.wire(from, &[(0, 0), (10, 0)]);
        let drawn = self.symbol(name, symbol, (40, 0), false, &pins, text(40, -18, Anchor::Middle, name), text(40, 28, Anchor::Middle, WIDEST));
        out.part(drawn);
        out.wire(to, &[(70, 0), (80, 0)]);
        Ok((out, to))
    }
    /// Some one after the other, from the line down or up to what they end at: ground, or a supply.
    fn leg(&mut self, names: &[&'static str], from: Net, up: bool) -> Got<Picture> {
        let mut out = Picture::default();
        let (mut at, way) = (from, if up { -1 } else { 1 });
        let (parts, supply) = if up { names.split_at(names.len() - 1) } else { (names, &names[..0]) };
        for (i, name) in parts.iter().enumerate() {
            let p = self.part(name)?;
            let symbol = Self::kind(p.kind)?;
            let (to, first) = self.from(&p, at)?;
            let y = |k: i32| way * (60 * i as i32 + k);
            let mut pins = [(0, y(0), at), (0, y(60), to)];
            if !first { pins.reverse() }
            let m = y(30);
            let drawn = self.symbol(name, symbol, (0, m), true, &pins, text(16, m - 2, Anchor::Start, *name), text(16, m + 15, Anchor::Start, WIDEST));
            out.part(drawn);
            at = to;
        }
        if let [name] = supply { out.add(self.rail(name, at)?, (0, -60 * parts.len() as i32)) } else if at != EARTH { return Err(format!("{} doesn't end at ground", names.join(", "))) }
        Ok(out)
    }
    /// A supply, over a wire that ends here.
    fn rail(&mut self, name: &'static str, net: Net) -> Got<Picture> {
        let p = self.part(name)?;
        if !matches!(p.kind, Is::Supply(_)) || self.number(&p.ends[0]) != net { return Err(format!("{name} doesn't supply {}", self.name(net))) }
        let mut out = Picture::default();
        let drawn = self.symbol(name, Symbol::Rail, (0, -10), true, &[(0, 0, net)], text(0, 0, Anchor::Start, ""), text(0, -20, Anchor::Middle, "+4.5 V"));
        out.part(drawn);
        Ok(out)
    }
    fn jack(&mut self, line: &mut Picture, symbol: Symbol, net: Net, name: &'static str) {
        let input = symbol == Symbol::Input;
        let x = line.end.0 + if input { 12 } else { 32 };
        let y = line.end.1;
        let pin = if input { x + 20 } else { x - 20 };
        line.wire(net, &[line.end, if input { line.end } else { (pin, y) }]);
        line.part(self.draw.make(symbol, (x, y), false, &[(pin, y, net)], text(x, y - 20, Anchor::Middle, name), About { name, ..About::default() }));
        if input { line.end = (pin, y) }
    }

    fn items(&mut self, items: &[Item], at: &mut Net, lines: &mut Vec<Picture>) -> Got<()> {
        for item in items {
            let before = *at;
            let (picture, next) = match *item {
                Item::Turn => {
                    self.draw.turns.push(*at);
                    lines.push(Picture::default());
                    continue;
                }
                Item::Titled(title, items) => {
                    let section = self.draw.enter(title);
                    let mut own = vec![Picture::default()];
                    self.items(items, at, &mut own)?;
                    self.draw.section = section;
                    let [mut own] = <[Picture; 1]>::try_from(own).map_err(|_| format!("{title} turns"))?;
                    let word = Picture { titles: vec![text(0, 0, Anchor::Start, title.to_uppercase())], taken: vec![text(0, 0, Anchor::Start, title.to_uppercase()).rect()], ..Default::default() };
                    let top = own.taken.iter().map(|r| r.y0).min().unwrap_or(0);
                    own.add(word, (10, top - 12));
                    (own, *at)
                }
                Item::On(name) => self.lying(name, *at)?,
                Item::Down(names) => (self.leg(names, *at, false)?, *at),
                Item::Up(names) => (self.leg(names, *at, true)?, *at),
                Item::Follower(name, supply) => self.follower(name, supply, *at)?,
                Item::Chip { chip, across, feet } => self.chip(chip, across, feet, *at)?,
            };
            let line = lines.last_mut().unwrap();
            let (x, y) = line.end;
            // what hangs from a line needs a little of it on either side
            let x = if matches!(item, Item::Down(_) | Item::Up(_)) { x + STEP } else { x };
            let by = line.along(&picture, (0..).map(|i| (x + i * STEP, y)));
            line.wire(before, &[(line.end.0, y), by]);
            line.end = (by.0 + picture.end.0, by.1 + picture.end.1);
            line.add(picture, by);
            *at = next;
        }
        Ok(())
    }

    fn follower(&mut self, name: &'static str, supply: &'static str, from: Net) -> Got<(Picture, Net)> {
        let p = self.part(name)?;
        let symbol = match p.kind { Is::NChannel(_) => Symbol::Channel, Is::Npn(_) => Symbol::Transistor, _ => return Err(format!("{name} doesn't follow")) };
        let nets = [0, 1, 2].map(|i| self.number(&p.ends[i]));
        if nets[0] != from { return Err(format!("{name} isn't at {}", self.name(from))) }
        let mut out = Picture { end: (50, 40), ..Default::default() };
        out.wire(from, &[(0, 0), (10, 0)]);
        // its ends in the list's order, which is another one than `Symbol::Transistor` has on a page
        let drawn = self.symbol(name, symbol, (30, 0), true, &[(10, 0, nets[0]), (30, -30, nets[1]), (30, 30, nets[2])], text(46, -2, Anchor::Start, name), text(46, 15, Anchor::Start, WIDEST));
        out.part(drawn);
        out.add(self.rail(supply, nets[1])?, (30, -30));
        out.wire(nets[2], &[(30, 30), (30, 40), (50, 40)]);
        Ok((out, nets[2]))
    }

    fn chip(&mut self, name: &'static str, across: &[&'static str], feet: &[&[&'static str]], from: Net) -> Got<(Picture, Net)> {
        let p = self.part(name)?;
        if !matches!(p.kind, Is::Chip(_)) { return Err(format!("{name} is no chip")) }
        let nets: Vec<Net> = p.ends.iter().map(|e| self.number(e)).collect();
        let (minus, to) = (nets[1], nets[2]);
        if nets[0] != from { return Err(format!("{name} isn't at {}", self.name(from))) }
        const LEFT: i32 = 20;
        const RIGHT: i32 = LEFT + 120;
        let mut out = Picture { end: (RIGHT, 20), ..Default::default() };
        // the − input is below, where its feet are; the supply isn't drawn, as in most schematics
        let x = LEFT + 20;
        let drawn = self.symbol(name, Symbol::Amplifier, (x, 20), true, &[(x, 0, from), (x, 40, minus), (x + 70, 20, to)], text(x + 6, -22, Anchor::Start, name), text(x + 36, -22, Anchor::Start, WIDEST));
        out.part(drawn);
        out.wire(from, &[(0, 0), (x, 0)]);
        out.wire(minus, &[(LEFT, 40), (x, 40)]);
        out.wire(to, &[(x + 70, 20), (RIGHT, 20)]);
        let mut y = 40;
        for name in across {
            let below = y + 60;
            let (way, end) = self.lying(name, minus)?;
            if end != to { return Err(format!("{name} isn't across {}", p.name)) }
            out.add(way, (LEFT + 20, below));
            out.wire(minus, &[(LEFT, y), (LEFT, below), (LEFT + 20, below)]);
            out.wire(to, &[(LEFT + 100, below), (RIGHT, below), (RIGHT, if y == 40 { 20 } else { y })]);
            y = below;
        }
        // under all that, side by side
        let under = y + 40;
        out.wire(minus, &[(LEFT, y), (LEFT, under)]);
        let mut end = LEFT;
        for (i, foot) in feet.iter().enumerate() {
            let leg = self.leg(foot, minus, false)?;
            let by = out.first(&leg, (0..).map(|k| (LEFT + 80 * i as i32 + k * STEP, under)));
            out.add(leg, by);
            out.wire(minus, &[(end, under), by]);
            end = by.0;
        }
        Ok((out, to))
    }
}

impl Sheet {
    /// The parts of the list that aren't in this drawing of it, or have an end there that isn't drawn at the net that the list gives it.
    pub fn missing(&self, list: &List) -> Vec<String> {
        list.parts.iter().filter(|p| {
            // a chip's supply isn't drawn, and a supply's other end is ground
            let ends = match p.kind { Is::Chip(_) => 3, Is::Supply(_) => 1, _ => p.ends.len() };
            let drawn: Vec<&Drawn> = self.parts.iter().filter(|d| d.about.name == p.name).collect();
            drawn.is_empty() || drawn.iter().any(|d| d.pins.len() != ends || d.pins.iter().zip(&p.ends).any(|(pin, net)| pin.2 != number(list, net)))
        }).map(|p| p.name.clone()).collect()
    }
}
