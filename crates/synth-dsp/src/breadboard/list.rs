//! The circuit as data, and what may be changed in it, both also as text.
use super::{Channel, Chip, Diode, Fault, Transistor, Why};
use crate::parts::Parts;
use std::fmt::{self, Write};

/// The net that everything is measured against.
pub const GROUND: &str = "ground";
/// So many parts can be added at most. Working out a circuit takes longer than in proportion to them: a project that is full of them has to open within a second.
pub const MOST: usize = 40;
/// So many lines can change a circuit at most: enough for each of its parts, and each that is added, to be changed in every way.
pub(super) const LINES: usize = 300;
/// What a text begins with, and the version of its form that is written here.
pub(super) const FORM: &str = "breadboard";
pub(super) const VERSION: u32 = 1;
/// The word in the first line for a circuit that is brought to the stock circuit's loudness.
const EVEN: &str = "even";
/// So much of a text is read, in bytes. A circuit in which everything is changed needs a third of it.
const TEXT: usize = 1 << 16;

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
/// Also as it stands on parts and in drawings: `4k7`, `4R7`, `100K`, `4.7µF`, with either of the two characters that look like that.
fn read_number(text: &str) -> Option<f64> {
    let text: String = text.trim().trim_end_matches(['F', 'H', 'V', 'Ω', '\u{2126}']).chars().map(|c| match c { 'K' => 'k', '\u{b5}' | '\u{3bc}' => 'u', c => c }).collect();
    let unit = text.char_indices().find_map(|(i, c)| UNITS.iter().chain([&('R', "e0")]).find(|u| u.0 == c).map(|u| (&text[..i], &text[i + 1..], u.1)));
    let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
    match unit {
        None => text.parse().ok(),
        Some((whole, "", e)) => format!("{whole}{e}").parse().ok(),
        Some((whole, rest, e)) if digits(whole) && digits(rest) => format!("{whole}.{rest}{e}").parse().ok(),
        _ => None,
    }.filter(|x: &f64| x.is_finite())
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
///
/// The names of a stock circuit's parts and nets are in saved projects, so they stay. One that has to go gets its place in `old`. No part of it begins with X, which is for those
/// that are added.
#[derive(Clone, PartialEq, Debug)]
pub struct List {
    pub parts: Vec<Part>,
    pub input: String,
    pub output: String,
    /// What a part or a net was once called, and its name now.
    pub old: &'static [(&'static str, &'static str)],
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
    /// A new part, whose name begins with X, between these nets.
    Add(Kind, Vec<String>),
}

/// By the names of the parts, in the order they were made.
pub type Changes = Vec<(String, Change)>;

/// One for each line: `D1 = 1N34A`, `C3 out`, `C4 bridged`, `R3.2 > ground`, `X1 + capacitor 47n clipped ground`. The first line has the version; without changes there is nothing.
pub fn write_changes(changes: &[(String, Change)]) -> String {
    write(changes, false, &Left::default())
}
fn write_lines(changes: &[(String, Change)]) -> String {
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
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !is_first(l))
}
fn is_first(line: &str) -> bool {
    line.split_whitespace().next() == Some(FORM)
}
/// `X1 + capacitor 47n clipped ground`
fn read_part(words: &[&str]) -> Option<Part> {
    let [name, "+", word, value, ends @ ..] = words else { return None };
    Kind::read(word, value).map(|kind| Part { name: name.to_string(), kind, ends: ends.iter().map(|e| e.to_string()).collect() })
}

/// What of a project's text isn't played: lines that say nothing to this version or to this circuit, and what was found not to play. The project keeps them for a later version, for other
/// places of the knobs or for a faster computer, until the player changes those parts or wants the stock circuit.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Left {
    /// The text's first line, if it isn't the one that this version writes.
    first: Option<String>,
    /// Each with the part that it is about.
    lines: Vec<(String, String)>,
    /// There was more than anybody reads, and that is gone.
    more: bool,
}
impl Left {
    /// Whether there is any change among it.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
    /// For a person to read.
    pub(super) fn told(&self) -> Vec<String> {
        let all = self.first.iter().chain(self.lines.iter().map(|l| &l.1)).map(|l| l.chars().take(100).collect());
        all.take(LINES).chain(self.more.then(|| "…".into())).collect()
    }
    fn add(&mut self, part: String, line: &str) {
        if self.lines.len() < LINES { self.lines.push((part, line.into())) } else { self.more = true }
    }
    /// What of `all` isn't in `played`, which has the rest of it in the same order.
    pub(super) fn add_all(&mut self, all: &[(String, Change)], played: &[(String, Change)]) {
        let mut played = played.iter().peekable();
        for c in all { if played.next_if(|p| *p == c).is_none() { self.add(c.0.clone(), write_lines(std::slice::from_ref(c)).trim_end()) } }
    }
    /// The player has changed these parts.
    pub(super) fn forget(&mut self, parts: impl Fn(&str) -> bool) {
        self.lines.retain(|l| !parts(&l.0));
        if self.lines.is_empty() { *self = Self::default() }
    }
}
/// What a project keeps of a circuit. Nothing for the stock circuit.
pub(super) fn write(changes: &[(String, Change)], even: bool, left: &Left) -> String {
    if changes.is_empty() && !even && left.lines.is_empty() && left.first.is_none() { return String::new() }
    let first = left.first.clone().unwrap_or(format!("{FORM} {VERSION}"));
    let first = first.split_whitespace().filter(|w| *w != EVEN).chain(even.then_some(EVEN)).collect::<Vec<_>>().join(" ");
    left.lines.iter().fold(format!("{first}\n{}", write_lines(changes)), |t, l| t + &l.1 + "\n")
}
/// The changes, and the lines that say nothing to this version, or that this circuit can't have after those before them: one of them doesn't take the others with it. The first line is among
/// the lost if a later version wrote it: what can be read of such a text is read.
pub fn read_changes(text: &str, stock: &List) -> (Vec<(String, Change)>, Vec<String>) {
    let (changes, _, left) = read(text, stock);
    (changes, left.told())
}
/// The same, with whether it is brought to the stock circuit's loudness.
pub(super) fn read(text: &str, stock: &List) -> (Vec<(String, Change)>, bool, Left) {
    let (mut changes, mut left): (Vec<(String, Change)>, Left) = Default::default();
    let mut text = text.trim_start_matches('\u{feff}');
    if text.len() > TEXT {
        // a text may be anything. The line that is cut off there goes too
        text = &text[..text.floor_char_boundary(TEXT)];
        text = &text[..text.rfind('\n').unwrap_or(0)];
        left.more = true;
    }
    let first = text.lines().map(str::trim).find(|l| is_first(l));
    let even = first.is_some_and(|l| l.split_whitespace().any(|w| w == EVEN));
    left.first = first.filter(|l| l.split_whitespace().nth(1) != Some(&VERSION.to_string())).map(Into::into);
    let now = |name: &str| stock.old.iter().find(|o| o.0 == name).map_or(name, |o| o.1).to_string();
    let mut all = stock.placed();
    for line in lines(text) {
        let words: Vec<&str> = line.split_whitespace().take(10).collect();
        let kind_of = |name: &str| all.iter().find(|p| p.part.name == name).map(|p| p.part.kind);
        let read = match words[..] {
            [name, "=", value] => kind_of(&now(name)).and_then(|k| k.with(value)).map(|k| (now(name), Change::Be(k))),
            [name, "out"] => Some((now(name), Change::Out)),
            [name, "bridged"] => Some((now(name), Change::Bridged)),
            [end, ">", net] => end.rsplit_once('.').and_then(|(name, n)| Some((now(name), Change::Move(n.parse::<usize>().ok()?.checked_sub(1)?, now(net))))),
            _ => read_part(&words).map(|p| (p.name, Change::Add(p.kind, p.ends.iter().map(|e| now(e)).collect()))),
        };
        match read {
            Some((name, change)) if changes.len() < LINES && stock.change(&mut all, &name, &change).is_ok() => changes.push((name, change)),
            // no part has a dot in its name
            _ => left.add(now(words[0].split('.').next().unwrap_or_default()), line),
        }
    }
    (changes, even, left)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Place { In, Out, Bridged }
/// A part as it is after the changes.
#[derive(Clone, Debug)]
pub(super) struct Placed {
    pub part: Part,
    pub place: Place,
}

pub(super) fn is_name(x: &str) -> bool {
    !x.is_empty() && x.len() <= 32 && !x.contains(|c: char| c.is_whitespace() || c == '.' || c.is_control())
}

impl List {
    /// A circuit's list as `circuits` has it. Each of its supplies is a part too, with its net's name. `input` and `output` are what its drawing calls them. A part that the
    /// breadboard hasn't got stops here, by its name: a kind or type that it lacks, a pot with its wiper, a trimmer.
    pub fn of(parts: &Parts, input: &str, output: &str) -> Self {
        let net = |n: &str| if n == "gnd" { GROUND.to_string() } else { n.to_string() };
        let supplies = parts.supplies().iter().map(|(n, volts)| Part { name: n.to_string(), kind: Kind::Supply(*volts), ends: vec![n.to_string(), GROUND.into()] });
        let others = parts.all().iter().map(|p| {
            // what a pot's track is like, its knob knows
            let kind = Kind::read(p.kind, if p.kind == "pot" { p.value.trim_end_matches(['A', 'B', 'C']) } else { p.value }).unwrap_or_else(|| panic!("{}: there is no {} {} to play", p.name, p.kind, p.value));
            // a pot with its wiper, for one, would be another circuit without it
            assert!(p.ends.len() == kind.ends(), "{}: a {} with {} ends can't be played, only one with {}", p.name, p.kind, p.ends.len(), kind.ends());
            assert!(p.at.is_none(), "{}: a trimmer can't be played", p.name);
            Part { name: p.name.into(), kind, ends: p.ends.iter().map(|n| net(n)).collect() }
        });
        Self { parts: supplies.chain(others).collect(), input: net(parts.edge(input)), output: net(parts.edge(output)), old: &[] }
    }
    /// A whole circuit as text: a line for each part, as one is added. None if there is a line that can't be read.
    pub fn read(text: &str, input: &str, output: &str) -> Option<Self> {
        let parts = lines(text).map(|l| read_part(&l.split_whitespace().collect::<Vec<_>>())).collect::<Option<_>>()?;
        Some(Self { parts, input: input.into(), output: output.into(), old: &[] })
    }
    /// These changes with one more: what it takes the place of goes, and so does what leaves a part as it was.
    pub fn with(&self, changes: &[(String, Change)], part: &str, change: Change) -> Changes {
        let mut all = changes.to_vec();
        let stock = self.parts.iter().find(|p| p.name == part);
        if let Some((_, Change::Add(kind, ends))) = all.iter_mut().find(|c| c.0 == part && matches!(c.1, Change::Add(..))) {
            // a part that was added has no way that it was before
            match &change {
                Change::Be(other) => { *kind = *other; return all }
                Change::Move(end, net) => { if let Some(e) = ends.get_mut(*end) { *e = net.clone() } return all }
                Change::Out => { all.retain(|c| c.0 != part); return all }
                _ => {}
            }
        }
        all.retain(|(name, old)| name != part || match (&change, old) {
            (Change::Be(_), Change::Be(_)) | (Change::Out | Change::Bridged, Change::Out | Change::Bridged) => false,
            (Change::Move(a, _), Change::Move(b, _)) => a != b,
            _ => true,
        });
        let same = stock.is_some_and(|p| match &change { Change::Be(kind) => *kind == p.kind, Change::Move(end, net) => p.ends.get(*end) == Some(net), _ => false });
        if !same { all.push((part.into(), change)) }
        all
    }
    /// The first name that a new part can have: none that is taken, also by one that can't be played here.
    pub fn free_name(changes: &[(String, Change)], left: &Left) -> String {
        (1..).map(|i| format!("X{i}")).find(|n| changes.iter().all(|c| c.0 != *n) && left.lines.iter().all(|l| l.0 != *n)).unwrap()
    }
    /// The part as these changes leave it: its kind, its ends, and `Out` or `Bridged` if it is that.
    pub fn after(&self, changes: &[(String, Change)], part: &str) -> Option<(Part, Option<Change>)> {
        let mut it = self.parts.iter().find(|p| p.name == part).cloned().map(|p| (p, None));
        for (_, change) in changes.iter().filter(|c| c.0 == part) {
            match (change, &mut it) {
                (Change::Add(kind, ends), None) => it = Some((Part { name: part.into(), kind: *kind, ends: ends.clone() }, None)),
                (Change::Be(kind), Some((p, _))) => p.kind = *kind,
                (Change::Move(end, net), Some((p, _))) => if let Some(e) = p.ends.get_mut(*end) { *e = net.clone() },
                (Change::Out | Change::Bridged, Some((_, place))) => *place = Some(change.clone()),
                _ => {}
            }
        }
        it
    }
    /// Every net's name, once.
    pub fn nets(&self) -> Vec<&str> {
        self.parts.iter().flat_map(|p| &p.ends).fold(vec![], |mut nets, n| { if !nets.contains(&n.as_str()) { nets.push(n) } nets })
    }
    fn placed(&self) -> Vec<Placed> {
        self.parts.iter().map(|p| Placed { part: p.clone(), place: Place::In }).collect()
    }
    /// One change in what earlier ones have left. What can't be leaves everything as it is.
    fn change(&self, all: &mut Vec<Placed>, name: &str, change: &Change) -> Result<(), Fault> {
        let fault = |why| Fault { part: name.into(), why };
        let found = all.iter().position(|p| p.part.name == name);
        if let Change::Add(kind, ends) = change {
            if found.is_some() || !is_name(name) || !name.starts_with('X') { return Err(fault(Why::Name)) }
            if all.len() - self.parts.len() == MOST { return Err(fault(Why::TooMany)) }
            let new = Placed { part: Part { name: name.into(), kind: *kind, ends: ends.clone() }, place: Place::In };
            new.is_sound().map_err(fault)?;
            all.push(new);
            return Ok(());
        }
        let p = &mut all[found.ok_or(fault(Why::NoPart))?];
        let mut new = p.clone();
        match change {
            // a pot belongs to a knob, and a saved text has only the value
            Change::Be(kind) if kind.word() != p.part.kind.word() => return Err(fault(Why::Kind)),
            Change::Be(kind) => new.part.kind = *kind,
            Change::Out => new.place = Place::Out,
            Change::Bridged => new.place = Place::Bridged,
            Change::Move(end, net) => *new.part.ends.get_mut(*end).ok_or(fault(Why::Ends))? = net.clone(),
            Change::Add(..) => unreachable!(),
        }
        new.is_sound().map_err(fault)?;
        *p = new;
        Ok(())
    }
    pub(super) fn changed(&self, changes: &[(String, Change)]) -> Result<Vec<Placed>, Fault> {
        let mut all = self.placed();
        if let Some((name, _)) = changes.get(LINES) { return Err(Fault { part: name.clone(), why: Why::TooMany }) }
        for (name, change) in changes { self.change(&mut all, name, change)? }
        for p in &all { p.is_sound().map_err(|why| Fault { part: p.part.name.clone(), why })? }
        Ok(all)
    }
}
impl Placed {
    fn is_sound(&self) -> Result<(), Why> {
        let ends = &self.part.ends;
        if ends.len() != self.part.kind.ends() || !ends.iter().all(|e| is_name(e)) { return Err(Why::Ends) }
        if !self.part.kind.is_sound() { return Err(Why::Value) }
        if self.place == Place::Bridged && ends.len() != 2 { return Err(Why::Bridge) }
        if matches!(self.part.kind, Kind::Supply(_)) && (ends[1] != GROUND || self.place != Place::In) { return Err(Why::Supply) }
        Ok(())
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.word(), self.value())
    }
}
