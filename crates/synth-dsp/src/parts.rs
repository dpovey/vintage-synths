//! A circuit's list of parts, read from its file in `circuits`: the one place where its values and connections are written. The plug-in makes its sound from it, and
//! `learn/checks/parts.mjs` holds the article's drawing against it. `circuits/README.md` has the form.

use crate::{
    board::{Board, END, VT},
    circuit::Node,
    solver::{Pentode, Triode, Which},
};
use std::{cell::RefCell, collections::HashSet, sync::LazyLock};

#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    pub name: &'static str,
    /// `resistor`, `capacitor`, `diode` and so on.
    pub kind: &'static str,
    /// Its value, or its type's name.
    pub value: &'static str,
    /// The nets that it lies between, in the order that `circuits/README.md` gives for its kind.
    pub ends: Vec<&'static str>,
    /// A pot as a resistor that gets less as its knob goes up.
    pub falls: bool,
    /// Where a trimmer stands, 0 to 1.
    pub at: Option<f64>,
}
impl Part {
    /// Ohms, farads, henries or hertz.
    pub fn number(&self) -> f64 {
        let text = if self.kind == "pot" { self.value.trim_end_matches(['A', 'B', 'C']) } else { self.value };
        number(text).unwrap_or_else(|| panic!("{} has the value {}", self.name, self.value))
    }
    /// A pot's track and which way it goes, as its schematic marks it: `A`, `B`, `C`, `C falls`. Without a mark it is linear, `B`.
    pub fn taper(&self) -> String {
        let letter = self.value.chars().last().filter(|c| "ABC".contains(*c)).unwrap_or('B');
        if self.falls { format!("{letter} falls") } else { letter.into() }
    }
    /// Of a part with two ends, the one that isn't at this net: its ends may stand either way round in the list.
    pub fn other(&self, net: &str) -> &'static str {
        match self.ends[..] {
            [x, y] if x == net && y != net => y,
            [x, y] if y == net && x != net => x,
            _ => panic!("{} isn't between {net} and one other net", self.name),
        }
    }
    /// A number that its type has in `circuits/types.txt`.
    pub fn of_type(&self, what: &str) -> f64 {
        of_type(self.kind, self.value, what).unwrap_or_else(|| panic!("{}: circuits/types.txt has no {what} for {} {}", self.name, self.kind, self.value))
    }
}

/// `4.7k`, `15n`, `220`
fn number(text: &str) -> Option<f64> {
    const UNITS: [(char, &str); 7] = [('G', "e9"), ('M', "e6"), ('k', "e3"), ('m', "e-3"), ('u', "e-6"), ('n', "e-9"), ('p', "e-12")];
    // as one text, so that it is the same number to the last bit as 4.7e3 in a program
    let (digits, e) = UNITS.iter().find_map(|(c, e)| Some((text.strip_suffix(*c)?, *e))).unwrap_or((text, ""));
    format!("{digits}{e}").parse().ok().filter(|x: &f64| *x > 0.0 && x.is_finite())
}

fn lines(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split_whitespace().collect())
}
/// From lines such as `npn small is=1e-14 gain=210 reverse=4`.
fn of_type(kind: &str, name: &str, what: &str) -> Option<f64> {
    static ALL: LazyLock<Vec<Vec<&str>>> = LazyLock::new(|| lines(include_str!("../../../circuits/types.txt")).collect());
    let line = ALL.iter().find(|w| w[0] == kind && w[1] == name)?;
    line[2..].iter().find_map(|w| w.split_once('=').filter(|(k, _)| *k == what))?.1.parse().ok()
}

/// How many ends a part of this kind may have.
fn ends(kind: &str) -> std::ops::RangeInclusive<usize> {
    match kind {
        "resistor" | "capacitor" | "coil" | "diode" | "contact" | "light-sensor" | "buffer" | "inverter" => 2..=2,
        // wired as a resistor, or with its wiper
        "pot" => 2..=3,
        // with a third coil, whose tap is used too: three ends more
        "transformer" => 5..=8,
        "npn" | "pnp" | "n-channel" | "p-channel" | "op-amp" | "comparator" | "nand" | "xor" | "switch" | "triode" => 3..=3,
        "ota" | "chip" | "pentode" => 4..=4,
        "delay-line" => 4..=5,
        "compander" => 7..=7,
        _ => panic!("{kind} is no kind of part"),
    }
}

/// What the sound does without, and why. Several parts may share a reason: their names, with spaces between them.
pub type LeftOut = (&'static str, &'static str);

/// What a version hasn't got.
const NONE: &str = "none";

/// Stops a node inside a chip's model `low` and `high` volts from ground, as sharply as a real chip does, where `amperes` is the most that anything drives it with. A `Curve::Limit` of
/// that size gives way over the last fiftieth of its volts, which lets an oscillator turn round early. With a hundred times the current it is a tenth of that, just above the fiftieth.
/// `supply`: a node, and how many volts it is held at.
pub(crate) fn sharp_stops(c: &mut crate::circuit::Circuit, node: Node, (low, high): (f64, f64), supply: (Node, f64), amperes: f64) {
    const SHARPER: f64 = 100.0;
    let ends = |volts: f64| volts / (1.0 - 0.95 / 50.0);
    c.limited_between(node, supply.1 - ends(supply.1 - low), ends(high), supply, SHARPER * amperes);
}

/// Every part of a list ends up in the sound in one of three ways: taken by its name (`knob`, `follower`, `take` and so on), left out for a reason, or put on the board as it is
/// drawn by `place`, which comes last. So none is forgotten, and no value is typed.
pub struct Parts {
    all: Vec<Part>,
    /// The nets where the sound or a signal comes in or goes out, with what the article calls them.
    edges: Vec<(&'static str, &'static str)>,
    supplies: Vec<(&'static str, f64)>,
    taken: RefCell<HashSet<&'static str>>,
}
impl Parts {
    /// A file with a mistake in it stops here: it is built in, so a test meets it before anybody else.
    pub fn read(text: &'static str) -> Self {
        Self::reads(text, None)
    }
    /// One of the circuit's versions, which its file names in a line `versions`.
    pub fn version(text: &'static str, version: &str) -> Self {
        Self::reads(text, Some(version))
    }
    fn reads(text: &'static str, version: Option<&str>) -> Self {
        let versions = lines(text).find(|w| w[0] == "versions").map_or(vec![], |w| w[1..].to_vec());
        let column = version.map(|v| versions.iter().position(|x| *x == v).unwrap_or_else(|| panic!("there is no version {v}")));
        assert!(version.is_some() || versions.is_empty(), "which of its versions: {versions:?}?");
        let mut l = Self { all: vec![], edges: vec![], supplies: vec![], taken: RefCell::default() };
        for words in lines(text) {
            match words[..] {
                ["versions", ..] => continue,
                ["article-only", ..] => panic!("this list says that no sound is made from it: {words:?}"),
                ["input" | "output", net, called] => { l.edges.push((called, earth(net))); continue }
                ["supply", net, volts] => { l.supplies.push((net, volts.parse().unwrap_or_else(|_| panic!("{net} has {volts} volts")))); continue }
                _ => {}
            }
            let drawn = words.iter().position(|w| *w == "printed").unwrap_or(words.len());
            assert!(words.len() == drawn || words.len() == drawn + 2, "{}: after `printed` comes one value", words[0]);
            let printed = words.get(drawn + 1).map_or(1, |p| p.split('/').count());
            assert!(printed == 1 || printed == versions.len(), "{} is printed with {printed} values for {} versions", words[0], versions.len());
            let set = words[..drawn].iter().skip(3).position(|w| *w == "at").map(|i| i + 3);
            let at = set.map(|i| {
                assert!(i + 2 == drawn, "{}: after `at` comes where its trimmer stands", words[0]);
                words[i + 1].parse().ok().filter(|x| (0.0..=1.0).contains(x)).unwrap_or_else(|| panic!("{} can't stand at {}", words[0], words[i + 1]))
            });
            let drawn = set.unwrap_or(drawn);
            let falls = words[drawn - 1] == "falls";
            let [name, kind, value, nets @ ..] = &words[..drawn - falls as usize] else { panic!("this says no part: {words:?}") };
            assert!(ends(kind).contains(&nets.len()), "{name} has {} ends", nets.len());
            assert!(!falls || *kind == "pot" && nets.len() == 2, "only a pot with two ends falls: {name}");
            assert!(at.is_none() || *kind == "pot", "{name} is no trimmer");
            assert!(!name.to_lowercase().starts_with('x'), "{name}: names with X are for the parts that a player adds");
            assert!(l.all.iter().all(|p| p.name != *name), "{name} is there twice");
            let each: Vec<&'static str> = value.split('/').collect();
            assert!(each.len() == 1 || each.len() == versions.len(), "{name} has {} values for {} versions", each.len(), versions.len());
            let value = each[if each.len() == 1 { 0 } else { column.unwrap_or(0) }];
            l.all.push(Part { name, kind, value, ends: nets.iter().map(|n| earth(n)).collect(), falls, at });
        }
        // a net such as +15 is a supply of so many volts, if no line says otherwise
        for n in l.all.iter().flat_map(|p| &p.ends) {
            if let (true, Ok(volts)) = (n.starts_with(['+', '-']), n.parse()) { if l.supplies.iter().all(|s| s.0 != *n) { l.supplies.push((n, volts)) } }
        }
        l.supplies.sort_by(|a, b| b.1.total_cmp(&a.1));
        l
    }
    /// Two lists as one circuit. They meet at ground, at their supplies, and where both have an input or output on a net of one name; any other net that both have would be a short by
    /// chance, so it stops here.
    pub fn with(mut self, other: Self) -> Self {
        for n in other.all.iter().flat_map(|p| &p.ends).filter(|n| **n != "gnd" && self.all.iter().any(|p| p.ends.contains(n))) {
            let meets = |l: &Self| l.edges.iter().any(|e| e.1 == *n) || l.supplies.iter().any(|s| s.0 == *n);
            assert!(meets(&self) && meets(&other), "both lists have a net {n}, which isn't an input or output in both");
        }
        for (called, net) in &other.edges {
            assert!(self.edges.iter().all(|e| e.0 != *called || e.1 == *net), "{called} is another net in each list");
        }
        for (net, volts) in &other.supplies {
            assert!(self.supplies.iter().all(|s| s.0 != *net || s.1 == *volts), "{net} has other volts in each list");
        }
        for p in other.all {
            assert!(self.all.iter().all(|q| q.name != p.name), "both lists have a part {}", p.name);
            self.all.push(p);
        }
        for e in other.edges { if !self.edges.contains(&e) { self.edges.push(e) } }
        for s in other.supplies { if !self.supplies.contains(&s) { self.supplies.push(s) } }
        self.supplies.sort_by(|a, b| b.1.total_cmp(&a.1));
        self
    }
    /// The circuit in pieces that are solved by themselves, each given by the names of its parts with spaces between them. Every part is in one of them, or left out for a reason.
    pub fn cut<const N: usize>(self, pieces: [&'static str; N], left_out: &[LeftOut]) -> [Self; N] {
        let (edges, supplies, mut left) = (self.edges, self.supplies, self.all);
        let mut take = |names: &'static str| -> Vec<Part> {
            names.split_whitespace().map(|n| left.remove(left.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("{n} isn't in the list, or is taken already")))).collect()
        };
        for (names, why) in left_out {
            assert!(!why.is_empty(), "why is {names} left out?");
            take(names);
        }
        let pieces = pieces.map(|names| {
            let all = take(names);
            let here: Vec<_> = supplies.iter().copied().filter(|s| all.iter().any(|p| p.ends.contains(&s.0))).collect();
            Self { all, edges: edges.clone(), supplies: here, taken: RefCell::default() }
        });
        assert!(left.is_empty(), "in no piece: {}", left.iter().map(|p| p.name).collect::<Vec<_>>().join(" "));
        pieces
    }

    /// All of them, in the list's order.
    pub fn all(&self) -> &[Part] {
        &self.all
    }
    /// The nets that are held at so many volts, the highest first.
    pub fn supplies(&self) -> &[(&'static str, f64)] {
        &self.supplies
    }
    /// A board with the circuit's supplies, the highest first.
    pub fn board(&self) -> Board {
        Board::new(&self.supplies)
    }
    /// The net that the article gives this name, where something comes in or goes out.
    pub fn edge(&self, called: &str) -> &'static str {
        self.edges.iter().find(|e| e.0 == called).unwrap_or_else(|| panic!("nothing comes in or goes out at {called}")).1
    }
    /// A part to look at. It is placed as it is drawn all the same.
    pub fn part(&self, name: &str) -> &Part {
        self.all.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("there is no {name} in the list"))
    }
    /// A part that the caller puts on the board in its own way.
    pub fn take(&self, name: &str) -> &Part {
        let p = self.part(name);
        assert!(p.value != NONE, "this version has no {name}");
        assert!(self.taken.borrow_mut().insert(p.name), "{name} is taken twice");
        p
    }
    /// The net's node. One of the list's supplies has to be on the board as such: else it would be a net like any other, at any voltage.
    fn at(&self, b: &mut Board, net: &'static str) -> Node {
        assert!(self.supplies.iter().all(|s| s.0 != net) || b.drives(net), "the board has no supply {net}");
        b.at(net)
    }
    fn taken<const N: usize>(&self, b: &mut Board, name: &str, kinds: &[&str]) -> (&Part, [Node; N]) {
        let p = self.take(name);
        assert!(kinds.contains(&p.kind), "{name} is no {}, but a {}", kinds[0], p.kind);
        let ends: [&'static str; N] = p.ends.clone().try_into().unwrap_or_else(|e: Vec<_>| panic!("{name} has {} ends", e.len()));
        (p, ends.map(|n| self.at(b, n)))
    }
    /// A pot that is wired as a resistor, for a knob to move; and all its ohms. `taper`, as in `Part::taper`, is what the caller turns it by: it has to be the list's.
    pub fn track(&self, b: &mut Board, name: &str, taper: &str) -> (Which, f64) {
        let (p, [x, y]) = self.taken(b, name, &["pot"]);
        assert_eq!(p.taper(), taper, "the taper of {name}");
        (b.c.swept(x, y, 1e4), p.number())
    }
    /// A pot with its wiper: what moves above and below it, as `board::halves` has them, and all its ohms.
    pub fn divider(&self, b: &mut Board, name: &str, taper: &str) -> ([Which; 2], f64) {
        let (p, [top, wiper, bottom]) = self.taken(b, name, &["pot"]);
        assert_eq!(p.taper(), taper, "the taper of {name}");
        ([b.c.swept(top, wiper, 1e4), b.c.swept(wiper, bottom, 1e4)], p.number())
    }
    /// An op-amp or a buffer without limits.
    pub fn ideal(&self, b: &mut Board, name: &str) {
        if self.part(name).kind == "buffer" {
            let (_, [input, out]) = self.taken(b, name, &["buffer"]);
            return b.c.amplifier(input, out, out);
        }
        let (_, [plus, minus, out]) = self.taken(b, name, &["op-amp"]);
        b.c.amplifier(plus, minus, out);
    }
    /// An analogue switch, for the caller to open and close; and its ohms when it is on. Its control gets no node: one that nothing hangs on would stop the solver.
    pub fn switch(&self, b: &mut Board, name: &str) -> (Which, f64) {
        let p = self.take(name);
        let ("switch", &[x, y, _]) = (p.kind, &p.ends[..]) else { panic!("{name} is no switch, but a {}", p.kind) };
        let (x, y) = (self.at(b, x), self.at(b, y));
        (b.c.swept(x, y, 1e4), p.number())
    }
    /// A contact of a switch that is thrown by hand, for the caller to open and close.
    pub fn contact(&self, b: &mut Board, name: &str) -> Which {
        let (_, [x, y]) = self.taken(b, name, &["contact"]);
        b.c.swept(x, y, 1e4)
    }
    /// The same, held in for as long as the board lasts.
    pub fn closed(&self, b: &mut Board, name: &str) {
        let (_, [x, y]) = self.taken(b, name, &["contact"]);
        b.c.resistor(x, y, 0.01);
    }
    /// A capacitor placed as it is drawn, and its number, for `Steps::charge`, whose volts are those of the net `plus` over its other end.
    pub fn numbered(&self, b: &mut Board, name: &str, plus: &str) -> usize {
        let (p, ends) = self.taken::<2>(b, name, &["capacitor"]);
        let [x, y] = if p.other(plus) == p.ends[1] { ends } else { [ends[1], ends[0]] };
        b.c.capacitor(x, y, p.number());
        b.c.capacitors() - 1
    }
    /// A resistor from a supply, in a calculation of only what moves: a supply doesn't, so that end is at ground. Such a board has no supply.
    pub fn from_supply(&self, b: &mut Board, name: &str) {
        let p = self.take(name);
        assert!(p.kind == "resistor", "{name} is no resistor, but a {}", p.kind);
        let supply = |n: &str| self.supplies.iter().any(|s| s.0 == n);
        let net = match p.ends[..] {
            [x, y] if supply(x) && !supply(y) => y,
            [x, y] if supply(y) && !supply(x) => x,
            _ => panic!("{name} doesn't go from a supply to a net"),
        };
        assert!(!b.drives(p.other(net)), "{name}: the board has its supply");
        b.r(net, "gnd", p.number());
    }
    /// A part whose like is on the other side of a circuit that is calculated as the difference of its two sides. Takes both, which have to have one value. What they are joined to is the caller's to know.
    pub fn both(&self, name: &str, other: &str) -> &Part {
        let (p, q) = (self.take(name), self.take(other));
        assert!((p.kind, p.value) == (q.kind, q.value), "{name} and {other} differ, and the two sides are to be the same");
        p
    }
    /// An op-amp that is as fast as the list says. Gives the node inside, which `Circuit::limited` can stop where its supply ends.
    pub fn slow(&self, b: &mut Board, name: &str) -> Node {
        let (p, [plus, minus, out]) = self.taken(b, name, &["op-amp"]);
        b.c.slow_amplifier(plus, minus, out, p.number())
    }
    /// An op-amp by its data sheet: its speed, how quickly its output goes at most, the same up as down, how near its supply's ends it stops, and the ohms of its output. Its supply is one of the list's.
    pub fn chip(&self, b: &mut Board, name: &str) {
        const INSIDE: f64 = 30e-12;
        let (p, [plus, minus, out, supply]) = self.taken(b, name, &["chip"]);
        let volts = self.supplies.iter().find(|s| s.0 == p.ends[3]).unwrap_or_else(|| panic!("{name} has no supply")).1;
        let (inside, driven, slew) = (b.c.node(), b.c.node(), p.of_type("rising"));
        assert_eq!(slew, p.of_type("falling"), "{name} goes up as quickly as down");
        b.c.capacitor(inside, crate::circuit::GROUND, INSIDE);
        b.c.pair(plus, minus, &[(crate::circuit::GROUND, inside, 1.0)], slew * INSIDE, slew / (std::f64::consts::TAU * p.of_type("hertz")));
        sharp_stops(&mut b.c, inside, (p.of_type("bottom"), volts - p.of_type("top")), (supply, volts), slew * INSIDE);
        b.c.amplifier(inside, driven, driven);
        b.c.resistor(driven, out, p.of_type("output"));
    }
    /// A transistor whose emitter is where its base is, and which takes no current.
    pub fn ideal_follower(&self, b: &mut Board, name: &str) {
        let p = self.take(name);
        // no node for the collector, which may be at a net of its own
        let ("npn" | "pnp", &[base, _, emitter]) = (p.kind, &p.ends[..]) else { panic!("{name} is no transistor, but a {}", p.kind) };
        let (base, emitter) = (self.at(b, base), self.at(b, emitter));
        b.c.amplifier(base, emitter, emitter);
    }
    /// Several resistors, or several capacitors, as the one that they come to between two of their nets: `of` gets their values in the order of their names.
    pub fn as_one(&self, b: &mut Board, names: &str, [x, y]: [&'static str; 2], of: impl Fn(&[f64]) -> f64) {
        let some: Vec<&Part> = names.split_whitespace().map(|n| self.take(n)).collect();
        let kind = some[0].kind;
        assert!(["resistor", "capacitor"].contains(&kind) && some.iter().all(|p| p.kind == kind), "{names} aren't all resistors, or all capacitors");
        for n in [x, y] { assert!(some.iter().any(|p| p.ends.contains(&n)), "{names}: none of them is at {n}") }
        for n in [x, y] { self.at(b, n); }
        let value = of(&some.iter().map(|p| p.number()).collect::<Vec<_>>());
        if kind == "resistor" { b.r(x, y, value) } else { b.c(x, y, value); }
    }
    /// A transistor that never saturates.
    pub fn real_follower(&self, b: &mut Board, name: &str) -> Which {
        let (p, [base, collector, emitter]) = self.taken(b, name, &["npn"]);
        b.c.npn_follower(base, collector, emitter, p.of_type("is"), p.of_type("gain"))
    }
    /// A part with two ends that is taken as a wire: its second end goes where its first is, or both to ground or a supply if one of them is there. This comes before other parts are taken.
    pub fn as_wire(&mut self, name: &str, why: &str) {
        assert!(!why.is_empty(), "why is {name} a wire?");
        let &[x, y] = &self.take(name).ends[..] else { panic!("{name} hasn't two ends") };
        let fixed = |n: &str| n == "gnd" || self.supplies.iter().any(|s| s.0 == n);
        let (stays, goes) = if fixed(y) { (y, x) } else { (x, y) };
        assert!(!fixed(goes), "{name} would join {stays} and {goes}");
        let taken = self.taken.borrow();
        let late = self.all.iter().find(|p| p.name != name && p.ends.contains(&goes) && taken.contains(p.name));
        assert!(late.is_none(), "{} is taken already, at a net that {name} joins to another: as_wire comes first", late.unwrap().name);
        drop(taken);
        for e in self.all.iter_mut().flat_map(|p| &mut p.ends).chain(self.edges.iter_mut().map(|e| &mut e.1)) { if *e == goes { *e = stays } }
    }
    /// Puts these on the board as they are drawn, in this order, for a circuit that is to be the same to the last bit as it was before it had a list. `place` puts the others.
    pub fn first(&self, b: &mut Board, names: &str) {
        for name in names.split_whitespace() { self.put(b, self.take(name)) }
    }
    /// Every part is taken: for a sound that has formulas for all of its circuit, and no board.
    pub fn spent(self) {
        let left: Vec<_> = { let taken = self.taken.borrow(); self.all.iter().filter(|p| p.value != NONE && !taken.contains(p.name)).map(|p| p.name).collect() };
        assert!(left.is_empty(), "not in the sound: {}", left.join(" "));
    }
    /// Puts every part on the board as it is drawn that wasn't taken before and isn't left out.
    pub fn place(self, b: &mut Board, left_out: &[LeftOut]) {
        let mut done = self.taken.borrow().clone();
        for (names, why) in left_out {
            assert!(!why.is_empty(), "why is {names} left out?");
            for name in names.split_whitespace() {
                assert!(self.all.iter().any(|p| p.name == name), "there is no {name} in the list");
                assert!(done.insert(name), "{name} is left out, and taken too");
            }
        }
        for p in self.all.iter().filter(|p| !done.contains(p.name) && p.value != NONE) { self.put(b, p) }
    }
    fn put(&self, b: &mut Board, p: &Part) {
        for n in &p.ends { assert!(self.supplies.iter().all(|s| s.0 != *n) || b.drives(n), "{}: the board has no supply {n}", p.name) }
        match (p.kind, &p.ends[..]) {
            ("resistor", &[x, y]) => b.r(x, y, p.number()),
            ("capacitor", &[x, y]) => { b.c(x, y, p.number()); }
            // a trimmer stays where it stands
            ("pot", ends) if p.at.is_some() && p.taper().starts_with('B') => {
                let (ohms, at) = (p.number(), p.at.unwrap());
                match *ends {
                    [x, y] => b.r(x, y, ohms * if p.falls { 1.0 - at } else { at } + END),
                    [top, wiper, bottom] => { b.r(top, wiper, ohms * (1.0 - at) + END); b.r(wiper, bottom, ohms * at + END) }
                    _ => unreachable!(),
                }
            }
            ("coil", &[x, y]) => { let (x, y) = (b.at(x), b.at(y)); b.c.inductor(x, y, p.number()) }
            ("diode", &[anode, cathode]) => { let (a, k) = (b.at(anode), b.at(cathode)); b.c.diode(a, k, p.of_type("is"), p.of_type("slope") * VT); }
            ("npn" | "pnp", &[base, collector, emitter]) => {
                let [n, k, e] = [base, collector, emitter].map(|n| b.at(n));
                let (amperes, gain, reverse) = (p.of_type("is"), p.of_type("gain"), p.of_type("reverse"));
                if p.kind == "npn" { b.c.npn(n, k, e, amperes, gain, reverse) } else { b.c.pnp(n, k, e, amperes, gain, reverse) };
            }
            ("n-channel" | "p-channel", &[gate, drain, source]) => {
                let [g, d, s] = [gate, drain, source].map(|n| b.at(n));
                let (amperes, shut) = (p.of_type("amperes"), p.of_type("shut"));
                if p.kind == "n-channel" { b.c.n_channel(g, d, s, amperes, shut) } else { b.c.p_channel(g, d, s, amperes, shut) };
            }
            ("triode", &[grid, plate, cathode]) => { let [g, a, k] = [grid, plate, cathode].map(|n| b.at(n)); b.c.triode(g, a, k, valve(p), 1.0); }
            ("pentode", &[grid, screen, plate, cathode]) => {
                let [g, s, a, k] = [grid, screen, plate, cathode].map(|n| b.at(n));
                b.c.pentode(g, s, a, k, Pentode { cathode: valve(p), share: p.of_type("share"), slope: p.of_type("slope"), knee: p.of_type("knee") });
            }
            _ => panic!("{}, {} {}, can't be placed as it is drawn: say how it is taken", p.name, p.kind, p.value),
        }
    }
}
/// What a triode is, or a pentode without its plate.
fn valve(p: &Part) -> Triode {
    let [amperes, gain, soft, early, power, grid] = ["amperes", "gain", "soft", "early", "power", "grid"].map(|what| p.of_type(what));
    Triode { amperes, gain, soft, early, power, grid }
}
fn earth(net: &'static str) -> &'static str {
    if net == "ground" { "gnd" } else { net }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::In;
    fn fails(f: impl FnOnce() + std::panic::UnwindSafe) -> bool {
        std::panic::catch_unwind(f).is_err()
    }
    #[test]
    fn numbers_are_read_to_the_last_bit() {
        for (text, is) in [("4.7k", 4.7e3), ("15n", 15e-9), ("0.47u", 0.47e-6), ("220p", 220e-12), ("220", 220.0), ("3M", 3e6)] { assert_eq!(number(text), Some(is)) }
        for text in ["", "k", "small", "-1k", "0", "inf", "NaN"] { assert_eq!(number(text), None, "{text}") }
    }
    #[test]
    fn a_line_says_a_part() {
        let p = Parts::read("# a note\n\ninput back T\nR170 resistor 465k back ground printed 470k\nQ1 npn small b -15 +5.3\nsupply +5.3 5.333\nVR1 pot 10kC a b falls\nVR2 pot 1M a b c");
        assert_eq!((p.part("R170").number(), &p.part("R170").ends[..]), (465e3, &["back", "gnd"][..]));
        assert_eq!(p.part("Q1").ends, ["b", "-15", "+5.3"]);
        assert_eq!((p.edge("T"), &p.supplies[..]), ("back", &[("+5.3", 5.333), ("-15", -15.0)][..]));
        assert_eq!((p.part("VR1").number(), p.part("VR1").taper(), p.part("VR2").taper()), (10e3, "C falls".into(), "B".into()));
    }
    #[test]
    fn a_closed_contact_is_as_good_as_a_wire() {
        let list = Parts::read("input top T\noutput foot F\nR1 resistor 1k top foot\nR2 resistor 3k low ground\nS1 contact ON foot low");
        let mut b = list.board();
        b.source("top");
        b.straight("foot");
        list.closed(&mut b, "S1");
        let (inputs, outputs) = ([In::Volts(b.at("top"))], [b.volts("foot")]);
        list.place(&mut b, &[]);
        let mut s = crate::steps::Steps::<1>::at_rest(None, &b.c, &inputs, &outputs, 48e3, &[0.8]).unwrap();
        s.process();
        assert!((s.output(0)[0] - 0.6).abs() < 1e-5, "{:?}", s.output(0));
    }
    #[test]
    fn mistakes_stop_it() {
        for text in ["R1 resistor 1k a", "R1 resister 1k a b", "R1 resistor 1k a b\nR1 resistor 1k a b", "R1 resistor 1k a b printed", "R1 resistor 1k a b printed 1k/2k", "versions p q\nR1 resistor 1k a b printed 1k/2k/3k", "R1 resistor 1k a b falls", "article-only the plug-in has formulas", "X1 resistor 1k a b", "VR1 pot 1k a b at 2", "VR1 pot 1k a b at", "R1 resistor 1k a b at 0.5"] {
            assert!(fails(|| { Parts::read(text); }), "{text}");
        }
    }
    #[test]
    fn every_part_is_taken_placed_or_left_out() {
        let text = "U1 op-amp 3M a b c\nR1 resistor 1k a b\nVR1 pot 10kA a b";
        // whether that is all there is to do
        let all = |f: fn(&Parts, &mut Board), left_out: &[LeftOut]| { let l = Parts::read(text); let mut b = l.board(); f(&l, &mut b); l.place(&mut b, left_out) };
        all(|l, b| { l.ideal(b, "U1"); l.track(b, "VR1", "A"); }, &[]);
        all(|l, b| l.ideal(b, "U1"), &[("R1 VR1", "nothing flows there")]);
        assert!(fails(|| all(|l, b| { l.track(b, "VR1", "A"); }, &[])), "the op-amp");
        assert!(fails(|| all(|l, b| l.ideal(b, "U1"), &[])), "the pot");
        assert!(fails(|| all(|l, b| { l.ideal(b, "U1"); l.track(b, "VR1", "B"); }, &[])), "the taper");
        assert!(fails(|| all(|l, b| { l.ideal(b, "U1"); l.track(b, "VR1", "A"); }, &[("VR1", "why not")])), "twice");
        assert!(fails(|| all(|l, b| { l.ideal(b, "U1"); l.track(b, "VR1", "A"); }, &[("R1", "")])), "the reason");
        assert!(fails(|| all(|l, b| { l.ideal(b, "U1"); l.track(b, "VR1", "A"); }, &[("R2", "gone")])), "the name");
    }
    /// As a follower it stops short of its supply's ends, and its output gives way by its ohms.
    #[test]
    fn a_chip_stops_where_its_data_sheet_says() {
        for (given, comes) in [(4.0, 4.0), (8.5, 7.0 * 1e3 / 1.1e3), (0.5, 2.0 * 1e3 / 1.1e3)] {
            let l = Parts::read("supply +9 9\ninput in IN\nU1 chip TL022 in out out +9\nR1 resistor 1k out ground");
            let mut b = l.board();
            b.source("in");
            l.chip(&mut b, "U1");
            let (supply, input, out) = (crate::solver::In::Volts(b.at("+9")), crate::solver::In::Volts(b.at("in")), b.volts("out"));
            l.place(&mut b, &[]);
            let mut s = crate::steps::Steps::<1>::new(&b.c, &[supply, input], &[out], 48e3).unwrap();
            s.input(0, 0, 9.0);
            s.input(1, 0, given);
            for _ in 0..4800 { s.process() }
            assert!((s.output(0)[0] - comes).abs() < 0.01, "{given} V: {}", s.output(0)[0]);
        }
    }
    #[test]
    fn a_contact_is_the_callers_to_move() {
        let l = Parts::read("supply +9 9\nR1 resistor 1k +9 a\nR2 resistor 1k a ground\nSW1 contact S=2 a b\nR3 resistor 500 b ground");
        let mut b = l.board();
        let which = l.contact(&mut b, "SW1");
        l.place(&mut b, &[]);
        b.stands(which, 1e3);
        assert!(fails(|| { let l = Parts::read("R1 resistor 1k a ground"); l.contact(&mut l.board(), "R1"); }), "a resistor is no contact");
    }
    #[test]
    fn a_sound_by_formulas_has_every_part() {
        let text = "R1 resistor 1k a b\nC1 capacitor 1n b ground";
        let l = Parts::read(text);
        for name in ["R1", "C1"] { l.take(name); }
        l.spent();
        assert!(fails(|| { let l = Parts::read(text); l.take("R1"); l.spent() }));
    }
    #[test]
    fn a_wire_joins_its_nets() {
        let mut l = Parts::read("output a OUT\nR1 resistor 1k a ground\nR2 resistor 1k a b\nR3 resistor 1k c b");
        l.as_wire("R1", "nothing flows there");
        l.as_wire("R3", "the same");
        assert_eq!((l.edge("OUT"), &l.part("R2").ends[..]), ("gnd", &["gnd", "c"][..]));
        assert!(fails(|| Parts::read("R1 resistor 1k +15 ground").as_wire("R1", "a short")));
        assert!(fails(|| { let mut l = Parts::read("R1 resistor 1k a b\nVR1 pot 1k b c"); let mut b = l.board(); l.track(&mut b, "VR1", "B"); l.as_wire("R1", "too late"); }));
    }
    #[test]
    fn every_type_has_the_numbers_of_its_kind() {
        for w in lines(include_str!("../../../circuits/types.txt")) {
            let needs: &[&str] = match w[0] { "diode" => &["is", "slope"], "npn" | "pnp" => &["is", "gain", "reverse"], "n-channel" | "p-channel" if of_type(w[0], w[1], "opens").is_some() => &["amperes", "opens"], "n-channel" | "p-channel" => &["amperes", "shut"], "chip" => &["hertz", "rising", "falling", "bottom", "top", "output", "most", "input", "gain"], _ => &[] };
            let needs: &[&str] = match w[0] {
                "transformer" if of_type(w[0], w[1], "half").is_some() => &["turns", "half", "shared", "wire", "load"],
                "transformer" => &["turns", "henries", "first", "second"],
                "triode" => &["amperes", "gain", "soft", "power", "grid"],
                "pentode" => &["amperes", "gain", "soft", "power", "grid", "share", "slope", "knee"],
                _ => needs,
            };
            for what in needs { assert!(of_type(w[0], w[1], what).is_some_and(|x| x > 0.0), "{} {} has no {what}", w[0], w[1]) }
        }
        // the valves that `valves` holds against their sheets
        for (kind, name, t) in [("triode", "12AU7", Triode::AU7), ("triode", "12AX7", Triode::AX7), ("pentode", "6550", Pentode::K6550.cathode)] {
            assert_eq!(["amperes", "gain", "soft", "early", "power", "grid"].map(|w| of_type(kind, name, w)), [t.amperes, t.gain, t.soft, t.early, t.power, t.grid].map(Some));
        }
        let p = Pentode::K6550;
        assert_eq!(["share", "slope", "knee"].map(|w| of_type("pentode", "6550", w)), [p.share, p.slope, p.knee].map(Some));
        // the one that `board` has too
        let (npn, d) = (crate::board::TRANSISTOR, crate::board::DIODE);
        for kind in ["npn", "pnp"] { assert_eq!(["is", "gain", "reverse"].map(|w| of_type(kind, "small", w)), [npn.0, npn.1, npn.2].map(Some)) }
        assert_eq!((of_type("diode", "small", "is").unwrap(), of_type("diode", "small", "slope").unwrap() * VT), d);
    }
    #[test]
    fn a_trimmer_is_placed_where_it_stands() {
        // as dividers of 10 V: what each has at its wiper or its end
        let text = "TM1 pot 10k +10 a ground at 0.25 printed 10k\nTM2 pot 1kB +10 b at 0.25\nR2 resistor 1k b ground\nTM3 pot 1k +10 c falls at 0.25\nR3 resistor 1k c ground";
        let l = Parts::read(text);
        assert_eq!((l.part("TM1").at, l.part("TM3").at, l.part("R2").at), (Some(0.25), Some(0.25), None));
        let mut b = l.board();
        l.place(&mut b, &[]);
        let out = ["a", "b", "c"].map(|n| b.volts(n));
        let supply = In::Volts(b.at("+10"));
        let mut s = crate::steps::Steps::<1>::new(&b.c, &[supply], &out, 48e3).unwrap();
        s.input(0, 0, 10.0);
        for _ in 0..50 { s.process() }
        let volts = [0, 1, 2].map(|i| s.output(i)[0]);
        for (is, to) in volts.iter().zip([2510.0 / 10020.0, 1000.0 / 1260.0, 1000.0 / 1760.0]) { assert!((is - 10.0 * to).abs() < 1e-6, "{volts:?}") }
    }
    #[test]
    fn what_a_caller_takes_is_checked() {
        let text = "supply half 4.5\nU1 buffer BA662 a b\nS1 switch 100 a b gate\nC1 capacitor 1n a b\nR1 resistor 1k half a\nR2 resistor 1k b half\nR3 resistor 1k a b\nR4 resistor 2k a b\nR5 resistor 1k a ground";
        let with = |f: fn(&Parts, &mut Board)| { let l = Parts::read(text); let mut b = Board::new(&[]); f(&l, &mut b); (b, l) };
        let (b, l) = with(|l, b| {
            l.ideal(b, "U1");
            assert_eq!((l.switch(b, "S1").1, l.numbered(b, "C1", "b")), (100.0, 0));
            for r in ["R1", "R2"] { l.from_supply(b, r) }
            assert_eq!(l.both("R3", "R5").number(), 1e3);
        });
        assert_eq!((b.c.capacitors(), l.taken.borrow().len()), (1, 7));
        for (f, what) in [
            ((|l, b| l.from_supply(b, "R3")) as fn(&Parts, &mut Board), "no supply"), (|l, b| l.from_supply(b, "C1"), "no resistor"), (|l, _| { l.both("R3", "R4"); }, "two values"),
            (|l, _| { l.both("R3", "R3"); }, "one part as two"), (|l, b| { l.switch(b, "U1"); }, "no switch"), (|l, b| { l.numbered(b, "R1", "a"); }, "no capacitor"), (|l, b| { l.numbered(b, "C1", "half"); }, "not at that net"), (|l, b| l.ideal(b, "S1"), "no amplifier"),
        ] { assert!(fails(|| { with(f); }), "{what}") }
    }
    /// A buffer and resistors from a supply in volts, as an amplifier and ground would give.
    #[test]
    fn a_buffer_follows_and_a_supply_stands_still() {
        let l = Parts::read("supply half 4.5\ninput in IN\nR1 resistor 1k in a\nR2 resistor 3k half a\nU1 buffer BA662 a b\nR3 resistor 1k b ground");
        let mut b = Board::new(&[]);
        let input = b.source(l.edge("IN"));
        l.ideal(&mut b, "U1");
        l.from_supply(&mut b, "R2");
        l.place(&mut b, &[]);
        let out = [b.volts("a"), b.volts("b")];
        let mut s = crate::steps::Steps::<1>::new(&b.c, &[In::Volts(input)], &out, 48e3).unwrap();
        s.input(0, 0, 1.0);
        for _ in 0..50 { s.process() }
        for i in [0, 1] { assert!((s.output(i)[0] - 0.75).abs() < 1e-6, "{}", s.output(i)[0]) }
    }
    #[test]
    fn a_supply_is_on_the_board_or_taken_as_ground_but_not_both() {
        let list = || Parts::read("R1 resistor 1k +5 a\nR2 resistor 1k a ground\nR3 resistor 1k +5 a");
        let bare = || Board::new(&[]);
        assert!(!fails(|| { let l = list(); let mut b = l.board(); l.place(&mut b, &[]) }));
        assert!(!fails(|| { let (l, mut b) = (list(), bare()); for r in ["R1", "R3"] { l.from_supply(&mut b, r) } l.place(&mut b, &[]) }));
        assert!(fails(|| list().place(&mut bare(), &[])), "a supply that is a net like any other");
        assert!(fails(|| { let (l, mut b) = (list(), bare()); l.from_supply(&mut b, "R1"); l.place(&mut b, &[]) }), "one forgotten");
        assert!(fails(|| list().as_one(&mut bare(), "R1 R3", ["+5", "a"], |r| r[0] / 2.0)), "the same of several");
        assert!(fails(|| { let l = list(); let mut b = l.board(); l.from_supply(&mut b, "R1") }), "ground beside a live supply");
    }
    /// So the order of a part's ends in its list changes nothing.
    #[test]
    fn a_capacitor_s_charge_has_the_sign_that_its_caller_names() {
        for ends in ["a ground", "ground a"] {
            let l = Parts::read(format!("input in IN\nR1 resistor 1M in a\nC1 capacitor 1u {ends}").leak());
            let mut b = l.board();
            let input = b.source(l.edge("IN"));
            assert_eq!(l.part("C1").other("gnd"), "a");
            let c = l.numbered(&mut b, "C1", "a");
            l.place(&mut b, &[]);
            let out = b.volts("a");
            let mut s = crate::steps::Steps::<1>::new(&b.c, &[In::Volts(input)], &[out], 48e3).unwrap();
            s.charge(c, 0, 3.0);
            s.process();
            assert!((s.output(0)[0] - 3.0).abs() < 1e-3, "{ends}: {}", s.output(0)[0]);
        }
    }
    #[test]
    fn a_follower_s_collector_may_be_anywhere() {
        let l = Parts::read("input in IN\nR1 resistor 1k in a\nR2 resistor 1k b ground\nQ1 npn small a collector b");
        let mut b = l.board();
        let input = b.source(l.edge("IN"));
        l.ideal_follower(&mut b, "Q1");
        l.place(&mut b, &[]);
        let out = b.volts("b");
        let mut s = crate::steps::Steps::<1>::new(&b.c, &[In::Volts(input)], &[out], 48e3).expect("no node for its collector");
        s.input(0, 0, 1.0);
        for _ in 0..50 { s.process() }
        assert!((s.output(0)[0] - 1.0).abs() < 1e-6);
    }
    /// Nothing else hangs on its control here.
    #[test]
    fn a_switch_opens_and_shuts() {
        let l = Parts::read("input in IN\nR1 resistor 1k in a\nR2 resistor 1k a ground\nS1 switch 1k a b gate\nR3 resistor 1M b ground");
        let mut b = l.board();
        let input = b.source(l.edge("IN"));
        let (which, on) = l.switch(&mut b, "S1");
        l.place(&mut b, &[]);
        let out = b.volts("b");
        let mut s = crate::steps::Steps::<1>::new(&b.c, &[In::Volts(input)], &[out], 48e3).expect("its control needs no node");
        s.input(0, 0, 1.0);
        let mut volts = |g: f64| { s.size(which, 0, g); for _ in 0..50 { s.process() } s.output(0)[0] };
        let (shut, open) = (volts(1.0 / on), volts(1e-10));
        assert!((shut - 0.5).abs() < 2e-3 && open.abs() < 1e-3, "{shut} {open}");
    }
    #[test]
    fn two_lists_meet_only_where_they_say_so() {
        let list = |text| Parts::read(text);
        let l = list("output sum S\nR1 resistor 1k +15 sum").with(list("input sum S\nR2 resistor 1k sum ground\nR3 resistor 1k +15 a"));
        assert_eq!((l.all.len(), l.edges.len(), l.supplies.len()), (3, 1, 1));
        assert!(fails(|| { Parts::read("R1 resistor 1k a mid").with(Parts::read("R2 resistor 1k b mid")); }), "a net by chance");
        assert!(fails(|| { Parts::read("output sum S\nR1 resistor 1k a sum").with(Parts::read("input in S\nR2 resistor 1k b in")); }), "one name, two nets");
        assert!(fails(|| { Parts::read("R1 resistor 1k a ground").with(Parts::read("R1 resistor 1k b ground")); }), "one part twice");
    }
    #[test]
    fn several_parts_are_taken_as_one() {
        let l = Parts::read("R1 resistor 1k a b\nR2 resistor 2k b ground\nC1 capacitor 1n a ground");
        let mut b = l.board();
        l.as_one(&mut b, "R1 R2", ["a", "gnd"], |r| { assert_eq!(r, [1e3, 2e3]); r[0] + r[1] });
        l.place(&mut b, &[]);
        assert!(fails(|| { let l = Parts::read("R1 resistor 1k a b\nC1 capacitor 1n a ground"); l.as_one(&mut l.board(), "R1 C1", ["a", "b"], |r| r[0]); }));
        assert!(fails(|| { let l = Parts::read("R1 resistor 1k a b"); l.as_one(&mut l.board(), "R1", ["a", "c"], |r| r[0]); }));
    }
    #[test]
    fn a_version_has_its_own_values() {
        let text = "versions old new\nR1 resistor 22k/24k a b\nR2 resistor none/24k a b\nR3 resistor 1k a b";
        let value = |v, name| Parts::version(text, v).part(name).value;
        assert_eq!([value("old", "R1"), value("new", "R1"), value("old", "R2"), value("new", "R3")], ["22k", "24k", "none", "1k"]);
        assert!(fails(|| { Parts::version(text, "old").take("R2"); }), "a part that this version hasn't got");
        assert!(fails(|| { Parts::read("versions old new\nR1 resistor 1k a b"); }));
        assert!(fails(|| { Parts::read("R1 resistor 1k/2k a b"); }));
    }
    #[test]
    fn no_piece_forgets_a_part() {
        let list = || Parts::read("R1 resistor 1k a +15\nR2 resistor 2k b c\nR3 resistor 3k c d");
        let [x, y] = list().cut(["R1", "R3"], &[("R2", "nothing flows there")]);
        assert_eq!((x.part("R1").number(), y.part("R3").number(), x.supplies.len(), y.supplies.len()), (1e3, 3e3, 1, 0));
        assert!(fails(|| { list().cut(["R1", "R3"], &[]); }));
        assert!(fails(|| { list().cut(["R1 R2", "R2 R3"], &[]); }));
    }
}
