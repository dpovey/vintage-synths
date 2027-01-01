//! Draws a circuit from its blocks (`synth_dsp::schematic`).
//!
//! `Sheet::new` lays them out. Every kind of block knows its own shape, and only needs to be told where the shapes inside it go: a row packs them to the
//! right, blocks beside each other are lifted until they are clear, and of ways that meet again the lower ones come back along a line of their own.
//! Wires therefore need no search for a way. `Sheet::faults` checks the result, and `page` makes a page of it that calculates the circuit too.
//!
//! Lengths are in the units of the page's `viewBox`; text is 15 high. y goes down.

mod blocks;
mod page;
mod symbols;
#[cfg(test)]
mod tests;

pub use blocks::listed::Item;
pub use page::{model, page};
pub use symbols::{Added, Lead, Stroke, ground};
use synth_dsp::{
    breadboard::List,
    circuit::{Circuit, GROUND, Node},
    schematic::{About, Block},
};

/// A node of the drawing; `EARTH` is ground.
pub type Net = usize;
pub const EARTH: Net = usize::MAX;

/// What a symbol looks like, and what it stands for. With its pins: their nets are in this order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Symbol {
    /// Left or top, right or bottom.
    Resistor, Capacitor, Diode,
    /// Top, bottom, wiper.
    Pot,
    /// A knob as a resistor.
    Rheostat,
    /// −, +, output.
    Amplifier,
    Follower,
    /// Collector, emitter, base.
    Transistor,
    Pulse, Noise, Output,
    /// Only in a drawing of a list, whose pins are in the order of the part's ends, whatever is said above.
    Input,
    Wire, Coil,
    /// A field-effect transistor: gate, drain, source.
    Channel,
    /// A supply, wherever something hangs on it.
    Rail,
}

#[derive(Clone, Debug)]
pub struct Drawn {
    pub symbol: Symbol,
    pub at: (i32, i32),
    pub upright: bool,
    pub pins: Vec<(i32, i32, Net)>,
    /// Ohms or farads.
    pub value: Option<f64>,
    pub label: Text,
    /// In a drawing of a list: where its value or type goes, with room for the longest. Whoever draws it writes it.
    pub amount: Option<Text>,
    pub about: About,
    /// `Circuit` has it too. The others are calculated as part of a `Device`.
    pub linear: bool,
    /// The net that shows what it does: its output, where the signal leaves it.
    pub gives: Net,
    /// The titled block it is in, by its place in `Sheet::sections`.
    pub section: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub at: (i32, i32),
    pub anchor: Anchor,
    pub text: String,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Anchor { Start, Middle, End }

#[derive(Clone, Debug)]
pub struct Wire {
    pub net: Net,
    pub points: Vec<(i32, i32)>,
}

/// A knob of the page.
#[derive(Clone, Debug)]
pub struct Knob {
    pub label: &'static str,
    pub at: f64,
}

/// What the page calculates beside the linear circuit. Numbers are places in `Sheet::parts`.
#[derive(Clone, Debug)]
pub enum Device {
    /// Volts.
    Source { net: Net, plain: f64, most: f64 },
    Balance { knob: usize, ohms: f64, ends: [Net; 2], wiper: Net },
    Charge { knob: usize, from: Net, wiper: Net, foot_net: Net, foot: f64, drop: f64, behind: Net, to: Net, through: usize },
    Chopper { at: Net, noise: Net, base: Net, emitter_net: Net, collector: Net, supply: Net, bias: usize, couple: usize, emitter: usize },
    Level { knob: usize, ohms: f64, sum: Net, out: Net, beside: usize, treble: usize },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect { pub x0: i32, pub y0: i32, pub x1: i32, pub y1: i32 }
impl Rect {
    fn moved(self, (x, y): (i32, i32)) -> Self {
        Self { x0: self.x0 + x, y0: self.y0 + y, x1: self.x1 + x, y1: self.y1 + y }
    }
    /// Overlaps, or is nearer than `room`.
    fn meets(&self, o: &Self, room: i32) -> bool {
        self.x0 < o.x1 + room && o.x0 < self.x1 + room && self.y0 < o.y1 + room && o.y0 < self.y1 + room
    }
}
impl Text {
    /// The space it takes. Wide enough for the usual fonts at their boldest.
    pub fn rect(&self) -> Rect {
        let w = self.text.chars().map(|c| match c { 'i' | 'l' | '.' | ' ' | ',' | ':' => 5.0, 'M' | 'W' | 'm' | 'Ω' | 'µ' => 12.0, 'A'..='Z' => 10.7, _ => 8.8 }).sum::<f32>().ceil() as i32;
        let x = match self.anchor { Anchor::Start => self.at.0, Anchor::Middle => self.at.0 - w / 2, Anchor::End => self.at.0 - w };
        Rect { x0: x, y0: self.at.1 - 11, x1: x + w, y1: self.at.1 + 3 }
    }
}
impl Drawn {
    /// What is written at it.
    fn words(&self) -> impl Iterator<Item = &Text> {
        std::iter::once(&self.label).chain(&self.amount).filter(|t| !t.text.is_empty())
    }
    /// The space its symbol takes, without the leads.
    pub fn rect(&self) -> Rect {
        let (x, y) = self.at;
        let r = |a, b, c, d| Rect { x0: x + a, y0: y + b, x1: x + c, y1: y + d };
        match self.symbol {
            Symbol::Amplifier => r(0, -36, 70, 36),
            Symbol::Follower => r(0, -24, 50, 24),
            Symbol::Transistor => r(-10, -20, 8, 20),
            Symbol::Pulse | Symbol::Noise => r(-20, -20, 20, 20),
            Symbol::Output | Symbol::Input => r(-12, -12, 12, 12),
            Symbol::Rail => r(-10, -4, 10, 2),
            Symbol::Channel => r(-12, -20, 8, 20),
            Symbol::Pot => r(-9, -20, 20, 20),
            _ if self.upright => r(-12, -20, 12, 20),
            Symbol::Rheostat => r(-20, -15, 20, 15),
            _ => r(-20, -12, 20, 12),
        }
    }
}

/// A drawing.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub parts: Vec<Drawn>,
    pub wires: Vec<Wire>,
    /// Where a wire or a pin ends at ground.
    pub grounds: Vec<(i32, i32)>,
    pub dots: Vec<(i32, i32, Net)>,
    pub titles: Vec<Text>,
    /// The titled blocks, each with a colour of its own on the page.
    pub sections: Vec<&'static str>,
    /// The nets' names, by number.
    pub nets: Vec<String>,
    pub knobs: Vec<Knob>,
    pub devices: Vec<Device>,
    pub frame: Option<Rect>,
}

impl Sheet {
    pub fn new(block: &Block) -> Self {
        blocks::Draw::default().whole(block)
    }

    /// A circuit that is a list, as `items` say. An item that the list has otherwise is an error.
    pub fn listed(list: &List, items: &[Item]) -> Result<Self, String> {
        blocks::listed::listed(list, items)
    }

    /// The section whose parts alone drive this net; if none do, whose parts alone are on it.
    pub fn section(&self, net: Net) -> Option<usize> {
        let only = |on: &dyn Fn(&Drawn) -> bool| {
            let mut all = self.parts.iter().filter(|p| on(p)).map(|p| p.section);
            all.next().map(|first| first.filter(|_| all.all(|s| s == first)))
        };
        only(&|p| p.gives == net).or_else(|| only(&|p| p.pins.iter().any(|q| q.2 == net))).flatten()
    }

    /// The linear parts that were drawn, as a circuit whose nodes are the nets in order. The drawing is right if it does what the blocks' own does.
    pub fn circuit(&self) -> (Circuit, Vec<Node>) {
        let mut c = Circuit::default();
        let source = |n| self.devices.iter().any(|d| matches!(d, Device::Source { net, .. } if *net == n));
        let nodes: Vec<_> = (0..self.nets.len()).map(|n| if source(n) { c.source() } else { c.node() }).collect();
        let at = |n: Net| if n == EARTH { GROUND } else { nodes[n] };
        for p in self.parts.iter().filter(|p| p.linear) {
            let n: Vec<_> = p.pins.iter().map(|p| at(p.2)).collect();
            match p.symbol {
                Symbol::Resistor => c.resistor(n[0], n[1], p.value.unwrap()),
                Symbol::Capacitor => c.capacitor(n[0], n[1], p.value.unwrap()),
                Symbol::Amplifier => c.amplifier(n[1], n[0], n[2]),
                Symbol::Follower => c.amplifier(n[0], n[1], n[1]),
                other => panic!("{other:?} is not linear"),
            }
        }
        for d in &self.devices {
            if let Device::Balance { knob, ohms, ends, wiper } = d {
                c.resistor(at(ends[0]), at(*wiper), ohms * self.knobs[*knob].at + 1.0);
                c.resistor(at(*wiper), at(ends[1]), ohms * (1.0 - self.knobs[*knob].at) + 1.0);
            }
        }
        // what only devices have a use for goes nowhere in a linear circuit
        for n in &nodes { c.resistor(*n, GROUND, 1e12) }
        (c, nodes)
    }

    /// What is wrong with the drawing: a pin that its net's wires don't reach, a net in two pieces, nets that touch, and text or symbols on top of
    /// each other.
    pub fn faults(&self) -> Vec<String> {
        let mut out = vec![];
        let name = |n: Net| if n == EARTH { "ground" } else { &self.nets[n] };
        let mut segments: Vec<(Net, (i32, i32), (i32, i32))> = vec![];
        for w in &self.wires {
            for p in w.points.windows(2) {
                if p[0].0 != p[1].0 && p[0].1 != p[1].1 { out.push(format!("a wire of {} slants", name(w.net))) }
                segments.push((w.net, p[0], p[1]));
            }
        }
        // a symbol's leads are in the way as wires are, but don't make up for a wire that is missing
        let wires = segments.clone();
        for p in &self.parts {
            let r = p.rect();
            for (x, y, n) in &p.pins { segments.push((*n, (*x, *y), ((*x).clamp(r.x0, r.x1), (*y).clamp(r.y0, r.y1)))) }
        }
        let on = |p: (i32, i32), a: (i32, i32), b: (i32, i32)| (a.0.min(b.0)..=a.0.max(b.0)).contains(&p.0) && (a.1.min(b.1)..=a.1.max(b.1)).contains(&p.1);
        let touch = |a: &(Net, (i32, i32), (i32, i32)), b: &(Net, (i32, i32), (i32, i32))| {
            let r = |s: &(Net, (i32, i32), (i32, i32))| Rect { x0: s.1.0.min(s.2.0), y0: s.1.1.min(s.2.1), x1: s.1.0.max(s.2.0) + 1, y1: s.1.1.max(s.2.1) + 1 };
            r(a).meets(&r(b), 0)
        };
        for (i, a) in segments.iter().enumerate() {
            for b in &segments[i + 1..] {
                if a.0 != b.0 && touch(a, b) { out.push(format!("{} touches {} at {:?}", name(a.0), name(b.0), b.1)) }
            }
        }
        let pins: Vec<_> = self.parts.iter().flat_map(|p| p.pins.iter().map(|q| (p.about.name, *q))).collect();
        // the first two are the ends of the whole, which may be open
        for n in 2..self.nets.len() {
            if pins.iter().filter(|p| p.1.2 == n).count() == 1 && !self.wires.iter().any(|w| w.net == n) { out.push(format!("a pin of {} goes nowhere", name(n))) }
        }
        // each net in one piece: wires and pins that touch belong together
        for n in 0..self.nets.len() {
            let mut left: Vec<_> = wires.iter().filter(|s| s.0 == n).copied().collect();
            left.extend(pins.iter().filter(|p| p.1.2 == n).map(|(_, (x, y, _))| (n, (*x, *y), (*x, *y))));
            let Some(first) = left.pop() else { continue };
            let mut reached = vec![first];
            while let Some(i) = left.iter().position(|s| reached.iter().any(|r| touch(s, r))) { reached.push(left.swap_remove(i)) }
            if !left.is_empty() { out.push(format!("{} is in pieces: {:?} is on its own", name(n), left[0].1)) }
        }
        for (part, (x, y, n)) in &pins {
            if let Some(s) = segments.iter().find(|s| s.0 != *n && on((*x, *y), s.1, s.2)) { out.push(format!("{part}: a pin of {} is on {}", name(*n), name(s.0))) }
            if *n == EARTH && !self.grounds.contains(&(*x, *y)) && !wires.iter().any(|s| s.0 == EARTH && on((*x, *y), s.1, s.2)) { out.push(format!("{part}: no ground")) }
        }
        // what it is, where, and how near a wire may come: text needs some air, a symbol has wires of its own
        let mut things: Vec<(String, Rect, i32)> = vec![];
        for p in &self.parts {
            things.push((format!("symbol of {}", p.about.name), p.rect(), 0));
            things.extend(p.words().map(|t| (format!("\"{}\" of {}", t.text, p.about.name), t.rect(), 3)));
        }
        things.extend(self.titles.iter().map(|t| (format!("\"{}\"", t.text), t.rect(), 3)));
        things.extend(self.grounds.iter().map(|g| (format!("ground at {g:?}"), blocks::ground(*g), 0)));
        for (i, a) in things.iter().enumerate() {
            for b in &things[i + 1..] {
                if a.1.meets(&b.1, 0) { out.push(format!("{} and {} overlap", a.0, b.0)) }
            }
            for s in &segments {
                let line = Rect { x0: s.1.0.min(s.2.0), y0: s.1.1.min(s.2.1), x1: s.1.0.max(s.2.0), y1: s.1.1.max(s.2.1) };
                if a.1.meets(&line, a.2) { out.push(format!("a wire of {} runs through {}", name(s.0), a.0)) }
            }
        }
        out
    }
}
