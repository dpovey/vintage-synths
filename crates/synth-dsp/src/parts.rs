//! A circuit's list of parts, read from its file in `circuits`: the one place where its values and connections are written. The plug-in makes its sound from it, and
//! `learn/checks/parts.mjs` holds the article's drawing against it. `circuits/README.md` has the form.

use crate::board::Board;

#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    pub name: &'static str,
    /// `resistor`, `capacitor`, `diode` and so on.
    pub kind: &'static str,
    /// Its value, or its type's name.
    pub value: &'static str,
    /// The nets that it lies between, in the order that `circuits/README.md` gives for its kind.
    pub ends: Vec<&'static str>,
}
impl Part {
    /// Ohms, farads or hertz.
    pub fn number(&self) -> f64 {
        number(self.value).unwrap_or_else(|| panic!("{} has the value {}", self.name, self.value))
    }
}

/// `4.7k`, `15n`, `220`
fn number(text: &str) -> Option<f64> {
    const UNITS: [(char, &str); 6] = [('M', "e6"), ('k', "e3"), ('m', "e-3"), ('u', "e-6"), ('n', "e-9"), ('p', "e-12")];
    // as one text, so that it is the same number to the last bit as 4.7e3 in a program
    let (digits, e) = UNITS.iter().find_map(|(c, e)| Some((text.strip_suffix(*c)?, *e))).unwrap_or((text, ""));
    format!("{digits}{e}").parse().ok().filter(|x: &f64| *x > 0.0 && x.is_finite())
}

/// How many ends a part of this kind may have.
fn ends(kind: &str) -> std::ops::RangeInclusive<usize> {
    match kind {
        "resistor" | "capacitor" | "diode" => 2..=2,
        // wired as a resistor, or with its wiper
        "pot" => 2..=3,
        "npn" | "pnp" | "op-amp" => 3..=3,
        _ => panic!("{kind} is no kind of part"),
    }
}

/// A part that the sound doesn't take as it is drawn, and why.
pub type Otherwise = (&'static str, &'static str);

pub struct Parts(Vec<Part>);
impl Parts {
    /// A file with a mistake in it stops here: it is built in, so a test meets it before anybody else.
    pub fn read(text: &'static str) -> Self {
        let mut all: Vec<Part> = vec![];
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let words: Vec<&'static str> = line.split_whitespace().collect();
            let drawn = words.iter().position(|w| *w == "printed").unwrap_or(words.len());
            let [name, kind, value, nets @ ..] = &words[..drawn] else { panic!("this says no part: {line}") };
            assert!(ends(kind).contains(&nets.len()), "{name} has {} ends", nets.len());
            assert!(words.len() == drawn || words.len() == drawn + 2, "{name}: after `printed` comes one value");
            assert!(all.iter().all(|p| p.name != *name), "{name} is there twice");
            all.push(Part { name, kind, value, ends: nets.iter().map(|n| if *n == "ground" { "gnd" } else { *n }).collect() });
        }
        Self(all)
    }
    pub fn part(&self, name: &str) -> &Part {
        self.0.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("there is no {name} in the list"))
    }
    pub fn number(&self, name: &str) -> f64 {
        self.part(name).number()
    }
    /// The nets of a part with `N` ends.
    pub fn ends<const N: usize>(&self, name: &str) -> [&'static str; N] {
        self.part(name).ends.clone().try_into().unwrap_or_else(|e: Vec<_>| panic!("{name} has {} ends", e.len()))
    }
    /// Puts every part on the board as it is drawn, but for those that are taken otherwise: the caller does these, or leaves them out.
    pub fn place(&self, b: &mut Board, otherwise: &[Otherwise]) {
        for (name, why) in otherwise {
            self.part(name);
            assert!(!why.is_empty(), "why isn't {name} taken as it is drawn?");
        }
        for p in self.0.iter().filter(|p| otherwise.iter().all(|o| o.0 != p.name)) {
            match (p.kind, p.value, &p.ends[..]) {
                ("resistor", _, &[x, y]) => b.r(x, y, p.number()),
                ("capacitor", _, &[x, y]) => { b.c(x, y, p.number()); }
                ("diode", "small", &[anode, cathode]) => b.d(anode, cathode),
                ("npn", "small", &[base, collector, emitter]) => b.npn(collector, base, emitter),
                ("pnp", "small", &[base, collector, emitter]) => b.pnp(collector, base, emitter),
                _ => panic!("{}, {} {}, can't be placed as it is drawn: say how it is taken", p.name, p.kind, p.value),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_read_to_the_last_bit() {
        for (text, is) in [("4.7k", 4.7e3), ("15n", 15e-9), ("0.47u", 0.47e-6), ("220p", 220e-12), ("220", 220.0), ("3M", 3e6)] { assert_eq!(number(text), Some(is)) }
        for text in ["", "k", "small", "-1k", "0", "inf", "NaN"] { assert_eq!(number(text), None, "{text}") }
    }
    #[test]
    fn a_line_says_a_part() {
        let p = Parts::read("# a note\n\nR170 resistor 465k back ground printed 470k\nQ1 npn small b c e\n");
        assert_eq!(p.number("R170"), 465e3);
        assert_eq!(p.ends("R170"), ["back", "gnd"]);
        assert_eq!(p.ends("Q1"), ["b", "c", "e"]);
    }
    #[test]
    fn mistakes_stop_it() {
        let fails = |f: fn()| std::panic::catch_unwind(f).is_err();
        assert!(fails(|| { Parts::read("R1 resistor 1k a"); }));
        assert!(fails(|| { Parts::read("R1 resister 1k a b"); }));
        assert!(fails(|| { Parts::read("R1 resistor 1k a b\nR1 resistor 1k a b"); }));
        assert!(fails(|| { Parts::read("R1 resistor 1k a b printed"); }));
        // an op-amp has to be taken in some way by the caller, and a name that isn't in the list is a slip
        let place = |text, otherwise: &[Otherwise]| Parts::read(text).place(&mut Board::new(&[("+15", 15.0)]), otherwise);
        assert!(std::panic::catch_unwind(|| place("U1 op-amp 3M a b c", &[])).is_err());
        assert!(std::panic::catch_unwind(|| place("R1 resistor 1k a b", &[("R2", "gone")])).is_err());
        assert!(std::panic::catch_unwind(|| place("R1 resistor 1k a b", &[("R1", "")])).is_err());
        place("U1 op-amp 3M a b c\nR1 resistor 1k a b", &[("U1", "ideal")]);
    }
}
