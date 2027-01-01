//! The symbols as lines, for whoever draws a listed sheet with something else than a page; and the parts that a player adds to one.
use crate::{Anchor, Drawn, EARTH, Net, Rect, Sheet, Symbol, Text, blocks};
use synth_dsp::{breadboard::{Kind, List, Part}, schematic::About};

type At = (i32, i32);
/// A net that the sheet doesn't have.
const NOWHERE: Net = usize::MAX - 1;

/// Some points with a line through them, in the drawing's units.
#[derive(Clone, PartialEq, Debug)]
pub struct Stroke {
    pub points: Vec<(f32, f32)>,
    /// Its inside is full, and it goes back to its first point.
    pub full: bool,
    /// As a capacitor's plates and a transistor's bar.
    pub thick: bool,
}
fn stroke(points: &[(f32, f32)]) -> Stroke { Stroke { points: points.to_vec(), full: false, thick: false } }
fn thick(points: &[(f32, f32)]) -> Stroke { Stroke { thick: true, ..stroke(points) } }
fn full(points: &[(f32, f32)]) -> Stroke { Stroke { full: true, ..stroke(points) } }
fn ring(x: f32, y: f32, r: f32) -> Vec<(f32, f32)> {
    (0..=24).map(|i| { let a = i as f32 * std::f32::consts::TAU / 24.0; (x + r * a.cos(), y + r * a.sin()) }).collect()
}

impl Drawn {
    /// Its symbol, with the leads up to its pins. For a listed sheet.
    pub fn strokes(&self) -> Vec<Stroke> {
        let (x, y) = (self.at.0 as f32, self.at.1 as f32);
        let there = |all: Vec<Stroke>| all.into_iter().map(|mut s| { for p in &mut s.points { *p = (x + p.0, y + p.1) } s }).collect();
        let zigzag = || stroke(&[(-30.0, 0.0), (-20.0, 0.0), (-17.0, -7.0), (-10.0, 7.0), (-3.0, -7.0), (4.0, 7.0), (11.0, -7.0), (17.0, 7.0), (20.0, 0.0), (30.0, 0.0)]);
        let level = |a: f32, b: f32| stroke(&[(a, 0.0), (b, 0.0)]);
        // from its first end at −30 to its second at 30
        let along = match self.symbol {
            Symbol::Resistor => vec![zigzag()],
            Symbol::Rheostat | Symbol::Pot => vec![zigzag(), stroke(&[(-14.0, 14.0), (14.0, -14.0)]), full(&[(17.0, -17.0), (8.0, -14.0), (14.0, -8.0)])],
            Symbol::Capacitor => vec![level(-30.0, -5.0), level(5.0, 30.0), thick(&[(-5.0, -12.0), (-5.0, 12.0)]), thick(&[(5.0, -12.0), (5.0, 12.0)])],
            Symbol::Diode => vec![level(-30.0, -8.0), level(8.0, 30.0), full(&[(-8.0, -9.0), (-8.0, 9.0), (8.0, 0.0)]), thick(&[(8.0, -10.0), (8.0, 10.0)])],
            Symbol::Wire => vec![level(-30.0, 30.0)],
            Symbol::Coil => {
                let humps = (0..=48).map(|i| { let t = i as f32 / 12.0; (-20.0 + 10.0 * t, -9.0 * (std::f32::consts::PI * t).sin().abs()) });
                vec![Stroke { points: [(-30.0, 0.0)].into_iter().chain(humps).chain([(30.0, 0.0)]).collect(), full: false, thick: false }]
            }
            _ => vec![],
        };
        if !along.is_empty() {
            let (a, b) = (self.pins[0], self.pins[1]);
            let (dx, dy) = (((b.0 - a.0) as f32).signum() * (a.0 != b.0) as i32 as f32, ((b.1 - a.1) as f32).signum() * (a.1 != b.1) as i32 as f32);
            return there(along.into_iter().map(|mut s| { for p in &mut s.points { *p = (p.0 * dx - p.1 * dy, p.0 * dy + p.1 * dx) } s }).collect());
        }
        there(match self.symbol {
            Symbol::Amplifier => {
                let mut all = vec![stroke(&[(0.0, -36.0), (70.0, 0.0), (0.0, 36.0), (0.0, -36.0)])];
                for (i, pin) in self.pins[..2].iter().enumerate() {
                    let h = pin.1 as f32 - y;
                    all.push(stroke(&[(5.0, h), (13.0, h)]));
                    if i == 0 { all.push(stroke(&[(9.0, h - 4.0), (9.0, h + 4.0)])) }
                }
                all
            }
            Symbol::Channel => vec![
                stroke(&[(-20.0, 0.0), (-8.0, 0.0)]), thick(&[(-8.0, -14.0), (-8.0, 14.0)]), full(&[(-9.0, 0.0), (-16.0, -4.0), (-16.0, 4.0)]),
                stroke(&[(-8.0, -8.0), (0.0, -8.0), (0.0, -30.0)]), stroke(&[(-8.0, 8.0), (0.0, 8.0), (0.0, 30.0)]),
            ],
            Symbol::Transistor => vec![
                stroke(&[(-20.0, 0.0), (-8.0, 0.0)]), thick(&[(-8.0, -14.0), (-8.0, 14.0)]), stroke(&[(-8.0, -6.0), (0.0, -14.0), (0.0, -30.0)]),
                stroke(&[(-8.0, 6.0), (0.0, 14.0), (0.0, 30.0)]), full(&[(0.0, 14.0), (-6.5, 11.5), (-2.5, 7.5)]),
            ],
            Symbol::Rail => vec![thick(&[(-10.0, 0.0), (10.0, 0.0)]), stroke(&[(0.0, 0.0), (0.0, 10.0)])],
            Symbol::Input | Symbol::Output => {
                let side = if self.symbol == Symbol::Input { 1.0 } else { -1.0 };
                vec![stroke(&ring(0.0, 0.0, 12.0)), full(&ring(0.0, 0.0, 4.0)), stroke(&[(12.0 * side, 0.0), (20.0 * side, 0.0)])]
            }
            _ => vec![],
        })
    }
}
/// The sign for ground, under a wire that ends here.
pub fn ground((x, y): At) -> [Stroke; 3] {
    let (x, y) = (x as f32, y as f32);
    [(10.0, 1.0), (6.0, 5.0), (2.0, 9.0)].map(|(w, d)| stroke(&[(x - w, y + d), (x + w, y + d)]))
}

/// A wire that a player put in, from a pin to somewhere on a net.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lead {
    pub from: At,
    pub to: At,
    pub net: Net,
}
/// The parts that were added to a sheet, and their wires to it. A pin at ground or at a supply has the sign for it instead.
#[derive(Clone, Default, Debug)]
pub struct Added {
    pub parts: Vec<(String, Drawn)>,
    pub leads: Vec<Lead>,
    pub grounds: Vec<At>,
    /// A supply's wire ends here, and its name is that of the net.
    pub rails: Vec<(i32, i32, Net)>,
}

fn way((x, y): At, to: At) -> i32 { (x - to.0).abs() + (y - to.1).abs() }

impl Sheet {
    /// The number of one of the list's nets in this drawing. What a player calls a net of their own has none.
    pub fn net(&self, name: &str) -> Option<Net> {
        if name == synth_dsp::breadboard::GROUND { Some(EARTH) } else { self.nets.iter().position(|n| n == name) }
    }
    /// The place on a net that is nearest.
    pub fn near(&self, net: Net, to: At) -> Option<At> {
        let wires = self.wires.iter().filter(|w| w.net == net).flat_map(|w| w.points.windows(2)).map(|p| {
            let c = |a: i32, b: i32, to: i32| to.clamp(a.min(b), a.max(b));
            (c(p[0].0, p[1].0, to.0), c(p[0].1, p[1].1, to.1))
        });
        let pins = self.parts.iter().flat_map(|p| &p.pins).filter(|p| p.2 == net).map(|p| (p.0, p.1));
        wires.chain(pins).min_by_key(|p| way(*p, to))
    }
    /// Finds a place for each part that isn't on the sheet, near to what it is joined to and clear of everything. It is the same place each time.
    /// `loose`: where the nets are that the sheet doesn't have, as the end of a part that was taken off its wire.
    pub fn added(&self, list: &List, parts: &[Part], loose: &[(String, At)]) -> Added {
        let mut out = Added::default();
        let Some(frame) = self.frame else { return out };
        let mut taken: Vec<Rect> = self.parts.iter().flat_map(|p| std::iter::once(p.rect()).chain(p.words().map(Text::rect))).collect();
        taken.extend(self.titles.iter().map(Text::rect));
        taken.extend(self.grounds.iter().map(|g| blocks::ground(*g)));
        for w in &self.wires {
            for p in w.points.windows(2) { taken.push(Rect { x0: p[0].0.min(p[1].0), y0: p[0].1.min(p[1].1), x1: p[0].0.max(p[1].0), y1: p[0].1.max(p[1].1) }) }
        }
        let held = |net: &str| list.parts.iter().any(|p| matches!(p.kind, Kind::Supply(_)) && p.ends[0] == net);
        // nets that only added parts are at have no place yet but theirs
        let mut own: Vec<(String, At)> = loose.to_vec();
        for part in parts {
            let wires: Vec<Option<(Net, At)>> = part.ends.iter().map(|e| {
                if held(e) { return None }
                if let Some(o) = own.iter().find(|o| o.0 == *e) { return Some((NOWHERE, o.1)) }
                let net = self.net(e).filter(|n| *n != EARTH)?;
                Some((net, self.near(net, ((frame.x0 + frame.x1) / 2, (frame.y0 + frame.y1) / 2))?))
            }).collect();
            let wanted = {
                let first = wires.iter().flatten().next().map(|w| w.1);
                // as near to the second net as the first one has a place
                let second = wires.iter().flatten().nth(1).map(|w| w.1);
                match (first, second) {
                    (Some(a), Some(b)) => { let net = wires.iter().flatten().next().unwrap().0; let a = self.near(net, b).unwrap_or(a); ((a.0 + b.0) / 2, (a.1 + b.1) / 2) }
                    (Some(a), None) => a,
                    _ => part.ends.iter().find_map(|e| own.iter().find(|o| o.0 == *e)).map_or(((frame.x0 + frame.x1) / 2, (frame.y0 + frame.y1) / 2), |o| o.1),
                }
            };
            // one whose ends go to nearly the same place lies flat above it, or one of its wires would run over it
            let flat = part.ends.len() == 2 && { let w: Vec<_> = wires.iter().flatten().collect(); w.len() == 2 && { let b = w[1].1; self.near(w[0].0, b).unwrap_or(w[0].1).1.abs_diff(b.1) < 40 } };
            // with its leads, its words, and a sign at either end
            let space = |(x, y): At| if flat { Rect { x0: x - 36, y0: y - 46, x1: x + 36, y1: y + 14 } } else { Rect { x0: x - 24, y0: y - 56, x1: x + 84, y1: y + 46 } };
            let place = (0..60).flat_map(|r| {
                let round = (-r..=r).flat_map(move |i| [(i, -r), (i, r), (-r, i), (r, i)]);
                let mut round: Vec<At> = round.map(|(i, k)| ((wanted.0 / 10 + i) * 10, (wanted.1 / 10 + k) * 10)).collect();
                round.sort_by_key(|p| (way(*p, wanted), p.1, p.0));
                round
            }).find(|p| { let s = space(*p); s.x0 >= frame.x0 && s.x1 <= frame.x1 && !taken.iter().any(|t| t.meets(&s, 3)) });
            // under the drawing there is always room
            let low = taken.iter().map(|t| t.y1).max().unwrap_or(0);
            let (x, y) = place.unwrap_or((frame.x0 + 40, low + 70));
            taken.push(space((x, y)));
            let drawn = Drawn::loose(part, (x, y), flat, |e| self.net(e).unwrap_or(NOWHERE));
            for (pin, end) in drawn.pins.iter().zip(&part.ends) {
                let at = (pin.0, pin.1);
                if end == synth_dsp::breadboard::GROUND { out.grounds.push(at) }
                else if held(end) { out.rails.push(*pin) }
                else if let Some(net) = self.net(end) { if let Some(to) = self.near(net, at) { out.leads.push(Lead { from: at, to, net }) } }
                else if let Some(o) = own.iter().find(|o| o.0 == *end) { out.leads.push(Lead { from: at, to: o.1, net: pin.2 }) }
                else { own.push((end.clone(), at)) }
            }
            out.parts.push((part.name.clone(), drawn));
        }
        out
    }
}
impl Symbol {
    pub fn of(kind: &Kind) -> Self {
        match kind {
            Kind::Resistor(_) => Self::Resistor, Kind::Capacitor(_) => Self::Capacitor, Kind::Coil(_) => Self::Coil, Kind::Wire => Self::Wire, Kind::Pot(_) => Self::Rheostat, Kind::Supply(_) => Self::Rail,
            Kind::Diode(_) => Self::Diode, Kind::Npn(_) | Kind::Pnp(_) => Self::Transistor, Kind::NChannel(_) => Self::Channel, Kind::Chip(_) => Self::Amplifier,
        }
    }
}
impl Drawn {
    /// One that stands by itself around `at`, with its words to the right of it; or that lies `flat`, if it has two ends, with its words above it, out of the way of its leads.
    fn loose(part: &Part, (x, y): At, flat: bool, net: impl Fn(&str) -> Net) -> Self {
        let symbol = Symbol::of(&part.kind);
        let places: &[At] = match part.kind.ends() { 3 => &[(-20, 0), (0, -30), (0, 30)], 4 => &[(0, -20), (0, 20), (70, 0), (30, -30)], _ if flat => &[(-30, 0), (30, 0)], _ => &[(0, -30), (0, 30)] };
        let pins = part.ends.iter().zip(places).map(|(e, p)| (x + p.0, y + p.1, net(e))).collect();
        let word = |at: [At; 2], t: &str| { let at = at[flat as usize]; Text { at: (x + at.0, y + at.1), anchor: if flat { Anchor::Middle } else { Anchor::Start }, text: t.into() } };
        let (label, amount) = (word([(16, -2), (0, -32)], &part.name), word([(16, 15), (0, -15)], "4.75 MΩ"));
        Self { symbol, at: (x, y), upright: !flat, pins, value: None, label, amount: Some(amount), about: About::default(), linear: false, gives: EARTH, section: None }
    }
}
