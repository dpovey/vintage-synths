//! A circuit's list of parts, read from its file in `circuits`: the one place where its values and connections are written. The plug-in makes its sound from it, and
//! `learn/checks/parts.mjs` holds the article's drawing against it. `circuits/README.md` has the form.

use crate::{
    board::{Board, VT},
    circuit::Node,
    solver::Which,
};
use std::{cell::RefCell, collections::HashSet};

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
    let line = lines(include_str!("../../../circuits/types.txt")).find(|w| w[0] == kind && w[1] == name)?;
    line[2..].iter().find_map(|w| w.split_once('=').filter(|(k, _)| *k == what))?.1.parse().ok()
}

/// How many ends a part of this kind may have.
fn ends(kind: &str) -> std::ops::RangeInclusive<usize> {
    match kind {
        "resistor" | "capacitor" | "coil" | "diode" | "contact" | "buffer" | "inverter" => 2..=2,
        // wired as a resistor, or with its wiper
        "pot" => 2..=3,
        "npn" | "pnp" | "n-channel" | "p-channel" | "op-amp" | "comparator" | "nand" | "xor" | "switch" => 3..=3,
        "ota" | "delay-line" => 4..=4,
        _ => panic!("{kind} is no kind of part"),
    }
}

/// What the sound does without, and why. Several parts may share a reason: their names, with spaces between them.
pub type LeftOut = (&'static str, &'static str);

/// What a version hasn't got.
const NONE: &str = "none";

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
            let falls = words[drawn - 1] == "falls";
            let [name, kind, value, nets @ ..] = &words[..drawn - falls as usize] else { panic!("this says no part: {words:?}") };
            assert!(ends(kind).contains(&nets.len()), "{name} has {} ends", nets.len());
            assert!(!falls || *kind == "pot" && nets.len() == 2, "only a pot with two ends falls: {name}");
            assert!(l.all.iter().all(|p| p.name != *name), "{name} is there twice");
            let each: Vec<&'static str> = value.split('/').collect();
            assert!(each.len() == 1 || each.len() == versions.len(), "{name} has {} values for {} versions", each.len(), versions.len());
            let value = each[if each.len() == 1 { 0 } else { column.unwrap_or(0) }];
            l.all.push(Part { name, kind, value, ends: nets.iter().map(|n| earth(n)).collect(), falls });
        }
        // a net such as +15 is a supply of so many volts, if no line says otherwise
        for n in l.all.iter().flat_map(|p| &p.ends) {
            if let (true, Ok(volts)) = (n.starts_with(['+', '-']), n.parse()) { if l.supplies.iter().all(|s| s.0 != *n) { l.supplies.push((n, volts)) } }
        }
        l.supplies.sort_by(|a, b| b.1.total_cmp(&a.1));
        l
    }
    /// Two lists as one circuit: nets with one name are one net.
    pub fn with(mut self, other: Self) -> Self {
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
        assert!(self.taken.borrow_mut().insert(p.name), "{name} is taken twice");
        p
    }
    fn taken<const N: usize>(&self, b: &mut Board, name: &str, kinds: &[&str]) -> (&Part, [Node; N]) {
        let p = self.take(name);
        assert!(kinds.contains(&p.kind), "{name} is no {}, but a {}", kinds[0], p.kind);
        let ends: [&'static str; N] = p.ends.clone().try_into().unwrap_or_else(|e: Vec<_>| panic!("{name} has {} ends", e.len()));
        (p, ends.map(|n| b.at(n)))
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
    /// An op-amp without limits.
    pub fn ideal(&self, b: &mut Board, name: &str) {
        let (_, [plus, minus, out]) = self.taken(b, name, &["op-amp"]);
        b.c.amplifier(plus, minus, out);
    }
    /// An op-amp that is as fast as the list says. Gives the node inside, which `Circuit::limited` can stop where its supply ends.
    pub fn slow(&self, b: &mut Board, name: &str) -> Node {
        let (p, [plus, minus, out]) = self.taken(b, name, &["op-amp"]);
        b.c.slow_amplifier(plus, minus, out, p.number())
    }
    /// A transistor whose emitter is where its base is, and which takes no current.
    pub fn ideal_follower(&self, b: &mut Board, name: &str) {
        let (_, [base, _, emitter]) = self.taken(b, name, &["npn", "pnp"]);
        b.c.amplifier(base, emitter, emitter);
    }
    /// A transistor that never saturates.
    pub fn follower(&self, b: &mut Board, name: &str) -> Which {
        let (p, [base, collector, emitter]) = self.taken(b, name, &["npn"]);
        b.c.npn_follower(base, collector, emitter, p.of_type("is"), p.of_type("gain"))
    }
    /// A part with two ends that is taken as a wire: its second end goes where its first is, or both to ground or a supply if one of them is there.
    pub fn as_wire(&mut self, name: &str, why: &str) {
        assert!(!why.is_empty(), "why is {name} a wire?");
        let &[x, y] = &self.take(name).ends[..] else { panic!("{name} hasn't two ends") };
        let fixed = |n: &str| n == "gnd" || self.supplies.iter().any(|s| s.0 == n);
        let (stays, goes) = if fixed(y) { (y, x) } else { (x, y) };
        assert!(!fixed(goes), "{name} would join {stays} and {goes}");
        for e in self.all.iter_mut().flat_map(|p| &mut p.ends).chain(self.edges.iter_mut().map(|e| &mut e.1)) { if *e == goes { *e = stays } }
    }
    /// Puts every part on the board as it is drawn that wasn't taken before and isn't left out.
    pub fn place(self, b: &mut Board, left_out: &[LeftOut]) {
        let mut done = self.taken.into_inner();
        for (names, why) in left_out {
            assert!(!why.is_empty(), "why is {names} left out?");
            for name in names.split_whitespace() {
                assert!(self.all.iter().any(|p| p.name == name), "there is no {name} in the list");
                assert!(done.insert(name), "{name} is left out, and taken too");
            }
        }
        for p in self.all.iter().filter(|p| !done.contains(p.name) && p.value != NONE) {
            match (p.kind, &p.ends[..]) {
                ("resistor", &[x, y]) => b.r(x, y, p.number()),
                ("capacitor", &[x, y]) => { b.c(x, y, p.number()); }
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
                _ => panic!("{}, {} {}, can't be placed as it is drawn: say how it is taken", p.name, p.kind, p.value),
            }
        }
    }
}
fn earth(net: &'static str) -> &'static str {
    if net == "ground" { "gnd" } else { net }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn mistakes_stop_it() {
        for text in ["R1 resistor 1k a", "R1 resister 1k a b", "R1 resistor 1k a b\nR1 resistor 1k a b", "R1 resistor 1k a b printed", "R1 resistor 1k a b falls", "article-only the plug-in has formulas"] {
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
    #[test]
    fn a_wire_joins_its_nets() {
        let mut l = Parts::read("output a OUT\nR1 resistor 1k a ground\nR2 resistor 1k a b\nR3 resistor 1k c b");
        l.as_wire("R1", "nothing flows there");
        l.as_wire("R3", "the same");
        assert_eq!((l.edge("OUT"), &l.part("R2").ends[..]), ("gnd", &["gnd", "c"][..]));
        assert!(fails(|| Parts::read("R1 resistor 1k +15 ground").as_wire("R1", "a short")));
    }
    #[test]
    fn every_type_has_the_numbers_of_its_kind() {
        for w in lines(include_str!("../../../circuits/types.txt")) {
            let needs: &[&str] = match w[0] { "diode" => &["is", "slope"], "npn" | "pnp" => &["is", "gain", "reverse"], "n-channel" | "p-channel" => &["amperes", "shut"], _ => &[] };
            for what in needs { assert!(of_type(w[0], w[1], what).is_some_and(|x| x > 0.0), "{} {} has no {what}", w[0], w[1]) }
        }
        // the one that `board` has too
        let (npn, d) = (crate::board::TRANSISTOR, crate::board::DIODE);
        for kind in ["npn", "pnp"] { assert_eq!(["is", "gain", "reverse"].map(|w| of_type(kind, "small", w)), [npn.0, npn.1, npn.2].map(Some)) }
        assert_eq!((of_type("diode", "small", "is").unwrap(), of_type("diode", "small", "slope").unwrap() * VT), d);
    }
    #[test]
    fn a_version_has_its_own_values() {
        let text = "versions old new\nR1 resistor 22k/24k a b\nR2 resistor none/24k a b\nR3 resistor 1k a b";
        let value = |v, name| Parts::version(text, v).part(name).value;
        assert_eq!([value("old", "R1"), value("new", "R1"), value("old", "R2"), value("new", "R3")], ["22k", "24k", "none", "1k"]);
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
