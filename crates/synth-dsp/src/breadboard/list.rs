//! The circuit as data, and what may be changed in it, both also as text.
use super::{Channel, Chip, Diode, Fault, Transistor, Why};
use std::fmt::{self, Write};

/// The net that everything is measured against.
pub const GROUND: &str = "ground";

/// What a part is, with its value or type.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Resistor(f64),
    Capacitor(f64),
    /// Without its wire's ohms.
    Coil(f64),
    Wire,
    /// A pot that is wired as a resistor: all its ohms. How much of it is left, a knob says (`Player::turn`).
    Pot(f64),
    /// Holds its first end at so many volts above its second, which must be ground.
    Supply(f64),
    /// Anode, cathode.
    Diode(&'static Diode),
    /// Base, collector, emitter.
    Npn(&'static Transistor),
    Pnp(&'static Transistor),
    /// Gate, drain, source.
    NChannel(&'static Channel),
    /// + input, − input, output, supply; the other supply is ground.
    Chip(&'static Chip),
}
impl Kind {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Resistor(_) => "resistor", Self::Capacitor(_) => "capacitor", Self::Coil(_) => "coil", Self::Wire => "wire", Self::Pot(_) => "pot", Self::Supply(_) => "supply",
            Self::Diode(_) => "diode", Self::Npn(_) => "npn", Self::Pnp(_) => "pnp", Self::NChannel(_) => "n-channel", Self::Chip(_) => "chip",
        }
    }
    /// How many ends it has.
    pub fn ends(&self) -> usize {
        match self { Self::Npn(_) | Self::Pnp(_) | Self::NChannel(_) => 3, Self::Chip(_) => 4, _ => 2 }
    }
    /// Its value or type as text: `47n`, `1N914`. Nothing for a wire.
    pub fn value(&self) -> String {
        match self {
            Self::Resistor(x) | Self::Capacitor(x) | Self::Coil(x) | Self::Pot(x) | Self::Supply(x) => number(*x),
            Self::Wire => String::new(),
            Self::Diode(t) => t.name.into(), Self::Npn(t) | Self::Pnp(t) => t.name.into(), Self::NChannel(t) => t.name.into(), Self::Chip(t) => t.name.into(),
        }
    }
    /// The same kind of part with another value or type.
    pub fn with(&self, value: &str) -> Option<Self> {
        Self::read(self.word(), value)
    }
    pub fn read(word: &str, value: &str) -> Option<Self> {
        Some(match word {
            "resistor" => Self::Resistor(read_number(value)?), "capacitor" => Self::Capacitor(read_number(value)?), "coil" => Self::Coil(read_number(value)?),
            "pot" => Self::Pot(read_number(value)?), "supply" => Self::Supply(read_number(value)?), "wire" => Self::Wire,
            "diode" => Self::Diode(Diode::called(value)?), "npn" => Self::Npn(Transistor::called(value)?), "pnp" => Self::Pnp(Transistor::called(value)?),
            "n-channel" => Self::NChannel(Channel::called(value)?), "chip" => Self::Chip(Chip::called(value)?),
            _ => return None,
        })
    }
    /// Values that a part can have. What is no number isn't one.
    pub(super) fn is_sound(&self) -> bool {
        let within = |x: f64, low: f64, high: f64| x >= low && x <= high;
        match *self {
            Self::Resistor(x) | Self::Pot(x) => within(x, 0.1, 1e10), Self::Capacitor(x) => within(x, 1e-13, 1.0), Self::Coil(x) => within(x, 1e-6, 1e3), Self::Supply(x) => within(x, 0.0, 50.0),
            _ => true,
        }
    }
}

const UNITS: [(char, &str); 7] = [('G', "e9"), ('M', "e6"), ('k', "e3"), ('m', "e-3"), ('u', "e-6"), ('n', "e-9"), ('p', "e-12")];
/// As people write it, with as many digits as it takes to read the same number again.
fn number(x: f64) -> String {
    let unit = UNITS.iter().chain([&(' ', "e0")]).map(|(c, e)| (c, format!("1{e}").parse::<f64>().unwrap())).filter(|(_, u)| x.abs() >= 0.9999999 * u).max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((c, u)) = unit {
        for digits in 0..10 {
            let y = format!("{:.digits$}{c}", x / u);
            if read_number(&y) == Some(x) { return y.trim().into() }
        }
    }
    format!("{x:e}")
}
fn read_number(text: &str) -> Option<f64> {
    let text = text.trim();
    let unit = UNITS.iter().find(|(c, _)| text.ends_with(*c));
    match unit { Some((c, e)) => format!("{}{e}", text.trim_end_matches(*c)).parse().ok(), None => text.parse().ok() }.filter(|x: &f64| x.is_finite())
}

/// `ends`: the nets that it lies between, in the order that its `Kind` says.
#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    pub name: String,
    pub kind: Kind,
    pub ends: Vec<String>,
}
pub fn part(name: &str, kind: Kind, ends: &str) -> Part {
    Part { name: name.into(), kind, ends: ends.split_whitespace().map(Into::into).collect() }
}

/// A circuit. The sound comes in at the net `input`, which is held at so many volts, and `output` is listened to.
#[derive(Clone, PartialEq, Debug)]
pub struct List {
    pub parts: Vec<Part>,
    pub input: String,
    pub output: String,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Change {
    /// Another value or type.
    Be(Kind),
    /// Its place is empty.
    Out,
    /// A wire across it. For parts with two ends.
    Bridged,
    /// One of its ends, counted from 0, goes to another net, or to a new one that nothing else is at.
    Move(usize, String),
    /// A new part, between these nets.
    Add(Kind, Vec<String>),
}

/// One for each line: `D1 = 1N34A`, `C3 out`, `C4 bridged`, `R3.2 > ground`, `X1 + capacitor 47n clipped ground`.
pub fn write_changes(changes: &[(String, Change)]) -> String {
    changes.iter().fold(String::new(), |mut t, (name, change)| {
        match change {
            Change::Be(kind) => writeln!(t, "{name} = {}", kind.value()),
            Change::Out => writeln!(t, "{name} out"),
            Change::Bridged => writeln!(t, "{name} bridged"),
            Change::Move(end, net) => writeln!(t, "{name}.{} > {net}", end + 1),
            Change::Add(kind, ends) => writeln!(t, "{name} + {} {} {}", kind.word(), if *kind == Kind::Wire { "-".into() } else { kind.value() }, ends.join(" ")),
        }.unwrap();
        t
    })
}
/// The changes, and the lines that say nothing to this version, or to this circuit: one that can't be read doesn't take the others with it.
pub fn read_changes(text: &str, stock: &List) -> (Vec<(String, Change)>, Vec<String>) {
    let (mut changes, mut lost): (Vec<(String, Change)>, Vec<String>) = (vec![], vec![]);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let kind_of = |name: &str| stock.parts.iter().find(|p| p.name == name).map(|p| p.kind)
            .or_else(|| changes.iter().find_map(|(n, c)| match c { Change::Add(kind, _) if n == name => Some(*kind), _ => None }));
        let read = match words[..] {
            [name, "=", value] => kind_of(name).and_then(|k| k.with(value)).map(|k| (name, Change::Be(k))),
            [name, "out"] => Some((name, Change::Out)),
            [name, "bridged"] => Some((name, Change::Bridged)),
            [end, ">", net] => end.rsplit_once('.').and_then(|(name, n)| Some((name, Change::Move(n.parse::<usize>().ok()?.checked_sub(1)?, net.into())))),
            [name, "+", word, value, ref ends @ ..] => Kind::read(word, value).map(|k| (name, Change::Add(k, ends.iter().map(|e| e.to_string()).collect()))),
            _ => None,
        };
        match read { Some((name, change)) => changes.push((name.into(), change)), None => lost.push(line.into()) }
    }
    (changes, lost)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Place { In, Out, Bridged }
/// A part as it is after the changes.
#[derive(Clone, Debug)]
pub(super) struct Placed {
    pub part: Part,
    pub place: Place,
}

fn is_name(x: &str) -> bool {
    !x.is_empty() && x.len() <= 32 && !x.contains(|c: char| c.is_whitespace() || c == '.' || c.is_control())
}

impl List {
    /// The parts that some changes add, which is how a whole circuit is written as text.
    pub fn of(changes: Vec<(String, Change)>) -> Vec<Part> {
        changes.into_iter().filter_map(|(name, c)| match c { Change::Add(kind, ends) => Some(Part { name, kind, ends }), _ => None }).collect()
    }
    /// Every net's name, once.
    pub fn nets(&self) -> Vec<&str> {
        self.parts.iter().flat_map(|p| &p.ends).fold(vec![], |mut nets, n| { if !nets.contains(&n.as_str()) { nets.push(n) } nets })
    }
    pub(super) fn changed(&self, changes: &[(String, Change)]) -> Result<Vec<Placed>, Fault> {
        let mut all: Vec<Placed> = self.parts.iter().map(|p| Placed { part: p.clone(), place: Place::In }).collect();
        for (name, change) in changes {
            let fault = |why| Fault { part: name.clone(), why };
            let found = all.iter().position(|p| p.part.name == *name);
            if let Change::Add(kind, ends) = change {
                if found.is_some() || !is_name(name) { return Err(fault(Why::Name)) }
                all.push(Placed { part: Part { name: name.clone(), kind: *kind, ends: ends.clone() }, place: Place::In });
                continue;
            }
            let p = &mut all[found.ok_or(fault(Why::NoPart))?];
            match change {
                Change::Be(kind) => p.part.kind = *kind,
                Change::Out => p.place = Place::Out,
                Change::Bridged => p.place = Place::Bridged,
                Change::Move(end, net) => *p.part.ends.get_mut(*end).ok_or(fault(Why::Ends))? = net.clone(),
                Change::Add(..) => unreachable!(),
            }
        }
        for p in &all {
            let fault = |why| Err(Fault { part: p.part.name.clone(), why });
            let ends = &p.part.ends;
            if ends.len() != p.part.kind.ends() || !ends.iter().all(|e| is_name(e)) { return fault(Why::Ends) }
            if !p.part.kind.is_sound() { return fault(Why::Value) }
            if p.place == Place::Bridged && ends.len() != 2 { return fault(Why::Bridge) }
            if matches!(p.part.kind, Kind::Supply(_)) && (ends[1] != GROUND || p.place != Place::In) { return fault(Why::Supply) }
        }
        Ok(all)
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.word(), self.value())
    }
}
