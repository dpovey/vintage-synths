//! From a list to a circuit that plays, tried out before anybody hears it. Takes memory and some milliseconds, so never on the audio thread.
use super::{
    Change, Kind, List, write_changes,
    list::{GROUND as GROUND_NET, Place, Placed},
    types::{Chip, FARADS},
};
use crate::{
    Noise,
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out, Which},
    steps::{Steps, Written},
};
use std::f64::consts::TAU;

/// A part that is taken out keeps its place in the sums with next to nothing in it, and so does the wire across one: then the code that was written for the stock circuit still fits.
const NEXT_TO_NOTHING: f64 = 1e12;
const NO_FARADS: f64 = 1e-18;
/// A piece of wire with its two clips.
const WIRE: f64 = 0.1;
/// What a net has to ground that nothing else holds: the board's own leakage. Without it the solver has no answer there.
const LEAK: f64 = 1e9;
/// Where a junction that opens goes at once (`Steps::opens_at`), in amperes.
const OPENS: f64 = 1e-7;
/// Nothing louder leaves, in volts.
pub const CEILING: f64 = 20.0;
/// What a changed circuit gives goes through a capacitor first, as into whatever a pedal is plugged into, with this corner in hertz: a part that is bridged may let steady volts out.
const HOLDS: f64 = 2.0;
/// More volts than any junction here has with a current that it survives.
const BURNS: f64 = 2.5;
/// Added parts may have so many bends together, where a diode has one, a transistor two and a chip six: building takes a minute with 360 of them, and a step with more than about 48 takes
/// longer than it may anyway.
const BENDS: usize = 48;
/// A circuit may take so many times as long as the trial allows on average while loud and bright sound goes through it, in the trial's noise and when it plays.
pub(super) const LATER: f64 = 2.0;
/// What a sum takes of the time of a list's, by code that was written for the circuit: `examples/breadboard.rs` measures it, and what the slow way takes (`Steps::slow_sums`).
const BY_CODE: f64 = 0.31;
/// So often a project's circuit is tried while what can't be played of it is looked for. Then the rest is left out.
const TRIES: usize = 10;
/// So many of the changes are looked at, the latest first, when a circuit that has played fails.
const SUSPECTS: usize = 6;

/// What is wrong, and with which part.
#[derive(Clone, PartialEq, Debug)]
pub struct Fault {
    pub part: String,
    pub why: Why,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Why {
    /// No part is called that.
    NoPart,
    /// A new part's name is taken, or doesn't begin with X.
    Name,
    /// It would be another kind of part. For that it goes, and a new one comes.
    Kind,
    /// More parts are added than a circuit can be worked out with in time.
    TooMany,
    /// It has another number of ends, or one of them is no net.
    Ends,
    Value,
    /// Only what has two ends can be bridged.
    Bridge,
    /// A supply has to stay, between its net and ground.
    Supply,
    /// It joins two nets that something outside holds at volts of their own, as a supply to ground.
    Shorts(String, String),
    /// It lies straight across so many volts the way it conducts, with nothing to limit the current.
    Burns(f64),
    /// A chip whose supply comes from no supply.
    NoSupply,
    NoAnswer,
    /// Too often no answer is found in time.
    Unsteady,
    /// It takes so many times the sums that a step may take.
    TooDear(f64),
    /// What is wrong is with another part, and it is this one's doing.
    Harms(Box<Fault>),
    /// Nobody knows whether it is wrong: too much beside it is.
    LeftOut,
}
impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let part = &self.part;
        match &self.why {
            Why::NoPart => write!(f, "there is no {part} here"),
            Why::Name => write!(f, "a new part can't be called {part}"),
            Why::Kind => write!(f, "{part} can't become another kind of part: take it out, and add one"),
            Why::TooMany => write!(f, "{part} is one part too many"),
            Why::Ends => write!(f, "{part} isn't connected at each of its ends"),
            Why::Value => write!(f, "{part} can't have that value"),
            Why::Bridge => write!(f, "{part} has more than two ends: put a wire between two of them"),
            Why::Supply => write!(f, "{part} is a supply, and has to stay where it is"),
            Why::Shorts(a, b) => write!(f, "{part} joins {a} to {b}: a short circuit"),
            Why::Burns(volts) => write!(f, "{part} would burn: it lies straight across {volts:.0} V"),
            Why::NoSupply => write!(f, "{part} has lost its supply"),
            Why::NoAnswer => write!(f, "with {part} as it is now, the circuit can't be solved"),
            Why::Unsteady => write!(f, "with {part} as it is now, the circuit jumps about faster than it can be followed"),
            Why::TooDear(times) => write!(f, "with {part} as it is now, the circuit takes {times:.1} times as long to work out as it may"),
            Why::Harms(other) => write!(f, "with {part} as it is now, {other}"),
            Why::LeftOut => write!(f, "{part} is left out with others: too much here can't be played"),
        }
    }
}

/// What the trial found.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Report {
    /// Whether it goes by the code written for the stock circuit, or by lists, which take about twice as long.
    pub written: bool,
    /// Sums in a step of the solver, as it played the trial, and rounds.
    pub sums: f64,
    pub rounds: f64,
    /// The same sums for noise of half a volt, which takes more than any note as loud as that.
    pub loudest: f64,
    /// Volts at the output, as a root of the mean square, for a note at a guitar's level.
    pub loud: f64,
    /// Steady volts at the output when nothing comes in. `Player` holds them back.
    pub rests: f64,
    /// It goes on by itself when nothing comes in, at about so many hertz.
    pub sings: Option<f64>,
}

/// The circuit and all that the solver has to be told with it.
pub(crate) struct Wired {
    pub circuit: Circuit,
    pub inputs: Vec<In>,
    pub given: Vec<f64>,
    pub outputs: [Out; 1],
    /// What each capacitor is called, in their order.
    pub capacitors: Vec<String>,
    /// Each pot of the list in its order: its part, all its ohms, and whether the knob still turns it.
    pub pots: Vec<(String, Which, f64, bool)>,
}

/// Which nets hang together.
struct Together(Vec<usize>);
impl Together {
    fn root(&self, mut i: usize) -> usize {
        while self.0[i] != i { i = self.0[i] }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        // the smaller number stays, and ground is 0
        self.0[a.max(b)] = a.min(b);
    }
}

impl List {
    pub(crate) fn wired(&self, changes: &[(String, Change)]) -> Result<Wired, Fault> {
        let placed = self.changed(changes)?;
        let mut c = Circuit::default();
        let (mut names, mut nodes): (Vec<&str>, Vec<Node>) = (vec![GROUND_NET], vec![GROUND]);
        let (mut inputs, mut given) = (vec![], vec![]);
        // what is held from outside comes first
        let mut held = vec![(self.input.as_str(), 0.0)];
        for p in &placed {
            let Kind::Supply(volts) = p.part.kind else { continue };
            let net = p.part.ends[0].as_str();
            if net == GROUND_NET || held.iter().any(|h| h.0 == net) { return Err(Fault { part: p.part.name.clone(), why: Why::Shorts(net.into(), p.part.name.clone()) }) }
            held.push((net, volts));
        }
        for &(net, volts) in &held {
            let n = c.source();
            names.push(net);
            nodes.push(n);
            inputs.push(In::Volts(n));
            given.push(volts);
        }
        let outside = names.len();
        let volts: Vec<f64> = [0.0].into_iter().chain(held.iter().map(|h| h.1)).collect();
        self.no_shorts(&placed, &names, &volts)?;

        let (mut capacitors, mut pots): (Vec<String>, Vec<_>) = (vec![], vec![]);
        let mut added = 0;
        // what a steady current can take, and what holds a net for the solver
        let mut steady: Vec<(usize, usize)> = (0..outside).map(|i| (0, i)).collect();
        let mut firm = steady.clone();
        for (i, Placed { part, place }) in placed.iter().enumerate() {
            let at: Vec<usize> = part.ends.iter().map(|net| names.iter().position(|n| n == net).unwrap_or_else(|| {
                names.push(net);
                nodes.push(c.node());
                names.len() - 1
            })).collect();
            let n: Vec<Node> = at.iter().map(|i| nodes[*i]).collect();
            let two = (at[0], at[1]);
            let (here, bridged) = (*place == Place::In, *place == Place::Bridged);
            if bridged { steady.push(two); firm.push(two) }
            let bends = c.bends.len();
            let first = c.capacitors();
            match part.kind {
                Kind::Supply(_) => {}
                Kind::Resistor(ohms) => {
                    c.resistor(n[0], n[1], if here { ohms } else if bridged { WIRE } else { NEXT_TO_NOTHING });
                    if here { steady.push(two); firm.push(two) }
                }
                Kind::Wire => if here || bridged { c.resistor(n[0], n[1], WIRE); steady.push(two); firm.push(two) },
                Kind::Capacitor(farads) => {
                    c.capacitor(n[0], n[1], if *place == Place::Out { NO_FARADS } else { farads });
                    if here { firm.push(two) } else { c.resistor(n[0], n[1], if bridged { WIRE } else { NEXT_TO_NOTHING }) }
                }
                Kind::Coil(henries) => {
                    // one that has both ends at one place does nothing
                    if here && at[0] != at[1] { c.inductor(n[0], n[1], henries); steady.push(two); firm.push(two) }
                    if bridged { c.resistor(n[0], n[1], WIRE) }
                }
                Kind::Pot(ohms) => {
                    let which = c.swept(n[0], n[1], if here { ohms } else if bridged { WIRE } else { NEXT_TO_NOTHING });
                    pots.push((part.name.clone(), which, ohms, here));
                    if here { steady.push(two) }
                }
                Kind::Diode(t) => { c.diode(n[0], n[1], t.amperes, t.volts); }
                Kind::Npn(t) => { c.npn(n[0], n[1], n[2], t.amperes, t.gain, t.reverse); }
                Kind::Pnp(t) => { c.pnp(n[0], n[1], n[2], t.amperes, t.gain, t.reverse); }
                Kind::NChannel(t) => { c.n_channel(n[0], n[1], n[2], t.amperes, t.shut); }
                Kind::Chip(t) => if here {
                    let volts = held[1..].iter().find(|h| h.0 == part.ends[3]).ok_or(Fault { part: part.name.clone(), why: Why::NoSupply })?.1;
                    let lean = chip(&mut c, t, [n[0], n[1], n[2], n[3]], volts);
                    inputs.push(In::Amps(lean.0));
                    given.push(lean.1);
                    for two in [(at[0], at[1]), (0, at[2])] { steady.push(two); firm.push(two) }
                },
            }
            if !here && !matches!(part.kind, Kind::Pot(_)) {
                if bridged && matches!(part.kind, Kind::Diode(_)) { c.resistor(n[0], n[1], WIRE) }
                // nothing flows there, and what it sees never keeps the solver waiting
                for bend in &mut c.bends[bends..] { (bend.curve, bend.size) = (bend.curve.gone(), 0.0) }
            }
            if i >= self.parts.len() { added += c.bends.len() - bends }
            if added > BENDS { return Err(Fault { part: part.name.clone(), why: Why::TooMany }) }
            capacitors.resize(c.capacitors(), part.name.clone());
            debug_assert!(c.capacitors() - first <= 1);
        }
        // the board's leakage, where nothing else holds a net. Junctions don't count for either, and pots only for a steady current
        for by_pots in [true, false] {
            let mut groups = Together((0..names.len()).collect());
            for (a, b) in if by_pots { &steady } else { &firm } { groups.join(*a, *b) }
            let loose: Vec<usize> = (0..names.len()).filter(|i| groups.root(*i) == *i && *i != 0).collect();
            for i in &loose { c.resistor(nodes[*i], GROUND, LEAK) }
            firm.extend(loose.iter().map(|i| (0, *i)));
        }
        let output = names.iter().position(|n| *n == self.output).ok_or(Fault { part: self.output.clone(), why: Why::NoPart })?;
        Ok(Wired { circuit: c, inputs, given, outputs: [Out::Volts(nodes[output], GROUND)], capacitors, pots })
    }
    /// No wire may join two nets that are held from outside, and no coil, which is one to a steady current. And no junction may lie across two of them the way it conducts.
    fn no_shorts(&self, placed: &[Placed], held: &[&str], volts: &[f64]) -> Result<(), Fault> {
        let mut nets: Vec<&str> = held.to_vec();
        let mut groups = Together((0..nets.len()).collect());
        for Placed { part, place } in placed {
            let joins = *place == Place::Bridged || *place == Place::In && match part.kind { Kind::Wire | Kind::Coil(_) => true, Kind::Resistor(x) => x < 1.0, _ => false };
            if !joins { continue }
            let [a, b] = [0, 1].map(|i| nets.iter().position(|n| *n == part.ends[i]).unwrap_or_else(|| {
                nets.push(&part.ends[i]);
                groups.0.push(nets.len() - 1);
                nets.len() - 1
            }));
            groups.join(a, b);
            let roots: Vec<usize> = (0..held.len()).map(|i| groups.root(i)).collect();
            if let Some((i, r)) = roots.iter().enumerate().find(|(i, r)| i != *r) { return Err(Fault { part: part.name.clone(), why: Why::Shorts(held[i].into(), held[*r].into()) }) }
        }
        // the smallest number of a group is its root, so what hangs on a held net is found by it
        let held_at = |net: &str| nets.iter().position(|n| *n == net).map(|i| groups.root(i)).filter(|i| *i < held.len()).map(|i| volts[i]);
        for Placed { part, place } in placed {
            if *place != Place::In { continue }
            let junctions: &[(usize, usize)] = match part.kind { Kind::Diode(_) => &[(0, 1)], Kind::Npn(_) | Kind::NChannel(_) => &[(0, 1), (0, 2)], Kind::Pnp(_) => &[(1, 0), (2, 0)], _ => &[] };
            for (from, to) in junctions {
                let (Some(a), Some(b)) = (held_at(&part.ends[*from]), held_at(&part.ends[*to])) else { continue };
                if a - b > BURNS { return Err(Fault { part: part.name.clone(), why: Why::Burns(a - b) }) }
            }
        }
        Ok(())
    }
}

/// Gives the node inside, and the amperes that lean on it: they make it slower up than down.
fn chip(c: &mut Circuit, t: &Chip, [plus, minus, out, supply]: [Node; 4], volts: f64) -> (Node, f64) {
    let (inside, stage) = (c.node(), c.node());
    let (amperes, lean) = (FARADS * (t.slew[0] + t.slew[1]) / 2.0, FARADS * (t.slew[1] - t.slew[0]) / 2.0);
    let share = lean / amperes;
    let siemens = TAU * t.hertz * FARADS;
    c.capacitor(inside, GROUND, FARADS);
    c.resistor(inside, GROUND, t.gain / siemens);
    c.pair(plus, minus, &[(GROUND, inside, 1.0)], amperes, amperes * (1.0 - share * share) / siemens);
    c.limited_between(inside, t.stops[0], volts - t.stops[1], (supply, volts), amperes);
    c.amplifier(inside, stage, stage);
    // a resistor that lets only so much through
    c.pair(stage, out, &[(stage, out, 1.0)], t.most, t.most * t.output);
    c.resistor(stage, out, 1e6);
    c.resistor(plus, minus, t.input);
    // two transistors as diodes, against more than half a volt between its inputs. A chip without them keeps their places, so that one can take another's
    for (a, b) in [(plus, minus), (minus, plus)] { c.diode(a, b, t.guard.unwrap_or(1e-30), 0.02585); }
    (inside, -lean)
}

/// Where a circuit is when nothing has come in for as long as it takes: the volts of each capacitor, and at the output.
pub(crate) struct Rest {
    volts: Vec<f64>,
    out: f64,
    /// How much was left of each pot.
    pub turns: Vec<f64>,
}
impl Rest {
    /// To a tenth of a millivolt.
    pub fn is_like(&self, other: &Self) -> bool {
        self.volts.iter().zip(&other.volts).all(|(a, b)| (a - b).abs() < 1e-4)
    }
}
/// A circuit that was tried out, at rest.
pub(crate) struct Built<const N: usize> {
    pub steps: Steps<N>,
    /// What each capacitor is called, as a number that is quickly compared, and its farads.
    capacitors: Vec<(u64, f64)>,
    rest: Rest,
    /// The numbers of the circuits that it may follow or give way to, and where these rest with the knobs as they were for this one.
    pub others: Vec<(u32, Rest)>,
    /// Where it rests with the knobs as the board saw them later, and when that was: `Board::look`.
    pub here: Option<(u32, Rest)>,
    /// Whether it rests elsewhere when the knobs are.
    pub sways: bool,
    /// Which part each knob turns, and all its ohms, if it is still there to be turned.
    pots: Vec<Option<(Which, f64)>>,
    /// What its output is multiplied by.
    pub level: f64,
    /// The steady part of its output, which isn't heard, and how much of the way there it goes in a step. Nothing is held back from the stock circuit.
    steady: [f64; N],
    follows: f64,
    /// Which one it is, for the board, and what tells circuits with other changes from it: 0 is the stock circuit. And the sums that a step of it may take while it plays.
    pub number: u32,
    pub kin: u64,
    pub most: f64,
    /// For how long it has stood up to loud sound, in the player's watches.
    pub stood: usize,
    pub report: Report,
}
impl<const N: usize> Built<N> {
    #[inline]
    pub fn turn(&mut self, pot: usize, share: f64) {
        let Some((which, ohms)) = self.pots[pot] else { return };
        for l in 0..N { self.steps.size(which, l, 1.0 / (share * ohms).max(1.0)) }
    }
    #[inline]
    pub fn process(&mut self, x: [f64; N]) -> [f64; N] {
        for (l, x) in x.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    /// The same as it is heard. What is no number goes out as it is, so that whoever listens (`door`) can have it cleared.
    #[inline]
    pub fn sound(&mut self, x: [f64; N]) -> [f64; N] {
        let y = self.process(x);
        std::array::from_fn(|l| {
            let moves = y[l] - self.steady[l];
            self.steady[l] += self.follows * moves;
            (moves * self.level).clamp(-CEILING, CEILING)
        })
    }
    /// Sums in a step of the solver, over so many steps with so many rounds: those that written code takes less time for, and those of the slow way.
    pub fn sums(&self, steps: usize, rounds: usize, slow_rounds: usize) -> [f64; 2] {
        let [_, sample, round, end] = self.steps.count();
        let each = |rounds: usize| rounds as f64 / steps as f64;
        [(sample + end) as f64 + each(rounds) * round as f64, each(slow_rounds) * self.steps.slow_sums() as f64]
    }
    /// How many times as long as it may that takes, if it is too long.
    pub fn too_dear(&self, [quick, slow]: [f64; 2], dearest: f64) -> Option<f64> {
        let times = (quick * if self.steps.is_written() { BY_CODE } else { 1.0 } + slow) / dearest;
        (times > 1.0).then_some(times)
    }
    /// Goes on from where `old` is: each capacitor is as far from its rest here as it was from the one there, so nothing has to find a new balance before it sounds.
    ///
    /// What `Steps` keeps of a capacitor is its charge and half a step's current. One that is more than ten times as large gets no more than ten times the charge and current that the one before
    /// had, which makes fewer volts: next to none if that one was out, though a current through next to no farads looks like many volts.
    pub fn carry(&mut self, old: &Self, turns: &[f64]) {
        // both with the same knobs, as far as anybody has told: as `Board::look` last worked them out together, or else as the board did for the later one of the two
        let of = |others: &'_ [(u32, Rest)], number: u32| others.iter().position(|o| o.0 == number);
        let (rest, was) = match (&self.here, &old.here) {
            (Some((when, rest)), Some((then, was))) if when == then => (rest, was),
            _ => if let Some(i) = of(&self.others, old.number) { (&self.rest, &self.others[i].1) } else if let Some(i) = of(&old.others, self.number) { (&old.others[i].1, &old.rest) } else { (&self.rest, &old.rest) }
        };
        // the board may have heard of a turn before the player did. One that rests in the same place at any turn needs only what the old one has beside its own rest
        let was = if !self.sways && old.rests().turns == turns { old.rests() } else { was };
        // what is held back goes on from where it was too
        let steady = std::array::from_fn(|l| if self.follows == 0.0 { 0.0 } else if old.follows > 0.0 { rest.out + old.steady[l] - was.out } else { rest.out });
        for (i, (name, farads)) in self.capacitors.iter().enumerate() {
            let from = old.capacitors.iter().position(|c| c.0 == *name);
            for l in 0..N {
                let far = from.map_or(0.0, |k| (old.steps.charged(k, l) - was.volts[k]) * (10.0 * old.capacitors[k].1 / farads).min(1.0));
                self.steps.charge(i, l, rest.volts[i] + if far.is_finite() { far } else { 0.0 });
            }
        }
        self.steady = steady;
    }
    #[cfg(test)]
    pub fn broken(&mut self) {
        self.steady = [f64::NAN; N]
    }
    #[cfg(test)]
    pub fn names(&self) -> Vec<u64> {
        self.capacitors.iter().map(|c| c.0).collect()
    }
    /// Where it begins after a `clear`, as far as it was told.
    pub fn rests(&self) -> &Rest {
        self.here.as_ref().map_or(&self.rest, |h| &h.1)
    }
    /// As if nothing had ever come in.
    pub fn clear(&mut self) {
        self.steps.reset();
        let rest = self.here.as_ref().map_or(&self.rest, |h| &h.1);
        if self.here.is_some() { for (i, volts) in rest.volts.iter().enumerate() { for l in 0..N { self.steps.charge(i, l, *volts) } } }
        self.steady = [if self.follows > 0.0 { rest.out } else { 0.0 }; N];
    }
}

fn number(name: &str) -> u64 {
    name.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// One voice of a circuit in steps so long that the usual rule would swing, with its supplies off, its capacitors at these volts and its knobs where they are.
fn crawl(w: &Wired, turns: &[f64], rate: f64, volts: &[f64]) -> Option<Steps<1>> {
    let mut slow = w.circuit.clone();
    slow.all_emptied();
    let mut s = Steps::new(&slow, &w.inputs, &w.outputs, rate)?;
    for ((_, which, ohms, turns_it), share) in w.pots.iter().zip(turns) { if *turns_it { s.size(*which, 0, 1.0 / (share * ohms).max(1.0)) } }
    for (i, v) in volts.iter().enumerate() { s.charge(i, 0, *v) }
    Some(s)
}
/// Where it rests. The supplies come up slowly, as `Steps::at_rest` has it; then in steps so long that even a capacitor with nothing but the board's leakage is where it ends.
pub(crate) fn rest(w: &Wired, turns: &[f64]) -> Option<Rest> {
    let sound = |v: f64| if v.is_finite() { v } else { 0.0 };
    let mut at = Rest { volts: vec![], out: 0.0, turns: turns.into() };
    for (rate, ramp, rounds) in [(1.0, 40, 60), (1e-6, 1, 20)] {
        let mut s = crawl(w, turns, rate, &at.volts)?;
        for i in 0..rounds {
            for (k, x) in w.given.iter().enumerate() { s.input(k, 0, x * ((i + 1) as f64 / ramp as f64).min(1.0)) }
            s.process();
        }
        at = Rest { volts: (0..w.capacitors.len()).map(|i| sound(s.charged(i, 0))).collect(), out: sound(s.output(0)[0]), turns: at.turns };
    }
    Some(at)
}

/// Whether it rests elsewhere when its knobs are. Takes some milliseconds.
pub(crate) fn sways(w: &Wired) -> bool {
    let [low, high] = [0.05, 1.0].map(|share| rest(w, &vec![share; w.pots.len()]));
    !low.zip(high).is_some_and(|(low, high)| low.is_like(&high))
}

/// Builds the circuit of a list and tries it. `turns`: how much of each pot is left. `dearest`: how much it may take, as `Report::sums` counts it for one that goes by lists.
pub(crate) fn build<const N: usize>(list: &List, changes: &[(String, Change)], turns: &[f64], rate: f64, written: Option<Written<N>>, dearest: f64) -> Result<Built<N>, Fault> {
    let mut fault = match attempt(list, changes, turns, rate, written, dearest) { Err(fault) => fault, good => return good };
    if !fault.part.is_empty() { return Err(blamed(list, changes, fault).1) }
    // which part is it? The first one with which it no longer plays, and there are only as many tries as halves
    let (mut good, mut bad) = (0, changes.len());
    while bad > good + 1 {
        let half = (good + bad) / 2;
        match attempt::<N>(list, &changes[..half], turns, rate, written, dearest) { Ok(_) => good = half, Err(f) => (bad, fault) = (half, f) }
    }
    if fault.part.is_empty() && let Some(c) = changes.get(good) { fault.part = c.0.clone() }
    Err(fault)
}
/// The changes without one line, or without all that is about a part if it is the line that adds it.
fn without(changes: &[(String, Change)], i: usize) -> Vec<(String, Change)> {
    let adds = matches!(changes[i].1, Change::Add(..));
    changes.iter().enumerate().filter(|(k, c)| *k != i && !(adds && c.0 == changes[i].0)).map(|(_, c)| c.clone()).collect()
}
fn doing(part: &str, fault: Fault) -> Fault {
    if fault.part == part { fault } else { Fault { part: part.into(), why: Why::Harms(Box::new(fault)) } }
}
/// Of changes that can't be connected so: the last line without which they can, if there is one, and whose doing the fault is.
fn blamed(list: &List, changes: &[(String, Change)], fault: Fault) -> (Option<usize>, Fault) {
    match (0..changes.len()).rev().find(|i| list.wired(&without(changes, *i)).is_ok()) {
        Some(i) => (Some(i), doing(&changes[i].0, fault)),
        None => (None, fault),
    }
}
/// Whether the changes can be connected so, without trying how they play.
pub(crate) fn looks(list: &List, changes: &[(String, Change)]) -> Result<(), Fault> {
    list.wired(changes).map(|_| ()).map_err(|fault| blamed(list, changes, fault).1)
}
/// As much of a project's changes as can be played, and what is wrong with each of the others. It tries a limited number of times, whatever the changes are.
pub(crate) fn as_many_as_play<const N: usize>(list: &List, mut changes: Vec<(String, Change)>, turns: &[f64], rate: f64, written: Option<Written<N>>, dearest: f64) -> Result<(Built<N>, Vec<(String, Change)>, Vec<Fault>), Fault> {
    let mut faults = vec![];
    // looking takes little
    if let Err(fault) = list.wired(&changes) {
        let (guilty, fault) = blamed(list, &changes, fault);
        if let Some(i) = guilty {
            changes = without(&changes, i);
            faults.push(fault);
        } else {
            let mut all: Vec<(String, Change)> = vec![];
            for c in changes {
                let part = c.0.clone();
                all.push(c);
                if let Err(fault) = list.wired(&all) { all.pop(); faults.push(doing(&part, fault)) }
            }
            changes = all;
        }
    }
    // the first so many of them play, and this is the circuit
    let (mut good, mut best) = (0, None);
    let mut tries = TRIES;
    'all: while good < changes.len() {
        let mut bad = changes.len();
        let mut why = Why::LeftOut;
        let mut up_to = bad;
        loop {
            if tries == 0 { break 'all }
            tries -= 1;
            match attempt::<N>(list, &changes[..up_to], turns, rate, written, dearest) {
                Ok(it) => (good, best) = (up_to, Some(it)),
                Err(fault) => (bad, why) = (up_to, if fault.part.is_empty() { fault.why } else { Why::Harms(Box::new(fault)) }),
            }
            if good == changes.len() { break 'all }
            if bad == good + 1 { break }
            up_to = (good + bad) / 2;
        }
        faults.push(Fault { part: changes[good].0.clone(), why });
        changes = without(&changes, good);
    }
    for c in changes.drain(good..) { if !faults.iter().any(|f| f.part == c.0) { faults.push(Fault { part: c.0, why: Why::LeftOut }) } }
    let it = match best { Some(it) => it, None => attempt(list, &[], turns, rate, written, dearest)? };
    Ok((it, changes, faults))
}
/// Which change made a circuit fail that the trial let through, when `left` is what plays now: the one without which loud noise takes the fewest sums. If `left` takes nearly as many, what it
/// has changed may be at fault too.
pub(crate) fn suspect<const N: usize>(list: &List, changes: &[(String, Change)], left: &[(String, Change)], dear: bool, turns: &[f64], rate: f64, written: Option<Written<N>>) -> Option<String> {
    let sums = |changes: &[(String, Change)]| attempt::<N>(list, changes, turns, rate, written, f64::INFINITY).map_or(f64::INFINITY, |it| it.report.loudest);
    let any = dear && !left.is_empty() && sums(left) > 0.9 * sums(changes);
    let new: Vec<usize> = (0..changes.len()).rev().filter(|i| any || !left.contains(&changes[*i])).take(SUSPECTS).collect();
    if new.len() < 2 { return new.first().map(|i| changes[*i].0.clone()) }
    new.iter().map(|i| (sums(&without(changes, *i)), *i)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i)| changes[i].0.clone())
}
/// How loud a list without changes plays the trial.
pub(crate) fn loudness<const N: usize>(list: &List, turns: &[f64], rate: f64, written: Option<Written<N>>) -> Option<f64> {
    attempt::<N>(list, &[], turns, rate, written, f64::INFINITY).ok().map(|it| it.report.loud)
}
/// The stock circuit at rest, without a trial: a way back there always is.
pub(crate) fn stock<const N: usize>(list: &List, turns: &[f64], rate: f64, written: Option<Written<N>>) -> Result<Built<N>, Fault> {
    assembled(list, &[], turns, rate, written, f64::INFINITY).map(|(it, _)| it)
}
pub(super) fn attempt<const N: usize>(list: &List, changes: &[(String, Change)], turns: &[f64], rate: f64, written: Option<Written<N>>, dearest: f64) -> Result<Built<N>, Fault> {
    let dearest = if changes.is_empty() { f64::INFINITY } else { dearest };
    let (mut it, w) = assembled(list, changes, turns, rate, written, dearest)?;
    it.report = trial(&mut it, rate, dearest).map_err(|why| Fault { part: String::new(), why })?;
    if it.report.sings.is_none() { it.report.sings = slow_song(&w, turns, &it.rest) }
    it.clear();
    Ok(it)
}
/// Before the trial.
fn assembled<const N: usize>(list: &List, changes: &[(String, Change)], turns: &[f64], rate: f64, written: Option<Written<N>>, dearest: f64) -> Result<(Built<N>, Wired), Fault> {
    let w = list.wired(changes)?;
    let fault = |why| Fault { part: String::new(), why };
    let rest = rest(&w, turns).ok_or(fault(Why::NoAnswer))?;
    let mut steps = match written { Some(written) => Steps::by(written, &w.circuit, &w.inputs, &w.outputs, rate), None => Steps::new(&w.circuit, &w.inputs, &w.outputs, rate) }.ok_or(fault(Why::NoAnswer))?;
    steps.opens_at(OPENS);
    for (k, x) in w.given.iter().enumerate() { for l in 0..N { steps.input(k, l, *x) } }
    for (i, volts) in rest.volts.iter().enumerate() { for l in 0..N { steps.charge(i, l, *volts) } }
    let mut it = Built {
        capacitors: w.capacitors.iter().zip(&w.circuit.capacitors).map(|(name, c)| (number(name), c.2)).collect(),
        others: vec![],
        here: None,
        sways: false,
        pots: w.pots.iter().map(|(_, which, ohms, turns_it)| turns_it.then_some((*which, *ohms))).collect(),
        level: 1.0,
        steady: [0.0; N],
        follows: if changes.is_empty() { 0.0 } else { TAU * HOLDS / rate },
        number: 0,
        kin: if changes.is_empty() { 0 } else { number(&write_changes(changes)).max(1) },
        most: LATER * dearest,
        stood: 0,
        report: Report { written: steps.is_written(), sums: 0.0, rounds: 0.0, loudest: 0.0, loud: 0.0, rests: rest.out, sings: None },
        steps,
        rest,
    };
    // every sample needs a round at least, so some are too dear before they are tried
    let least = it.sums(1, 1, 0);
    if let Some(times) = it.too_dear(least, dearest) { return Err(fault(Why::TooDear(times))) }
    for (i, share) in turns.iter().enumerate() { it.turn(i, *share) }
    // the parts find their volts, and that is where it begins
    for _ in 0..16 { it.process([0.0; N]); }
    for (i, volts) in it.rest.volts.iter().enumerate() { for l in 0..N { it.steps.charge(i, l, *volts) } }
    it.steps.begins_here();
    Ok((it, w))
}

/// Seconds: noise of half a volt, which takes more than any note as loud as that and so finds out most of what is too dear; a note, noise far too loud, and silence.
const LOUD_NOISE: f64 = 0.004;
const NOTE: f64 = 0.02;
const NOISE: f64 = 0.004;
const SILENCE: f64 = 0.02;
/// The solver finds no answer in time for so many samples of the trial at most.
const MOST_MISSED: f64 = 1e-3;

fn trial<const N: usize>(it: &mut Built<N>, rate: f64, dearest: f64) -> Result<Report, Why> {
    let long = [LOUD_NOISE, NOTE, NOISE, SILENCE].map(|s| (s * rate) as usize);
    let most_missed = MOST_MISSED * (long.iter().sum::<usize>() * N) as f64;
    let mut hiss = Noise::new(11);
    let missed = it.steps.missed;
    // the volts at the output in each part, its steps, rounds and rounds of the slow way
    let mut parts = [const { (vec![], [0usize; 3]) }; 4];
    let sums = |it: &Built<N>, parts: &[(Vec<f64>, [usize; 3])]| { let [steps, rounds, slow] = [0, 1, 2].map(|k| parts.iter().map(|p| p.1[k]).sum()); (it.sums(steps, rounds, slow), rounds as f64 / steps as f64) };
    let least = it.too_dear(it.sums(1, 1, 0), 1.0).unwrap_or(0.0);
    for part in 0..4 {
        let slow = it.steps.slow_rounds;
        for i in 0..long[part] {
            let t = i as f64 / rate;
            let x = match part {
                0 => 0.5 * hiss.next() as f64,
                1 => [(110.0, 0.12), (220.0, 0.08), (331.0, 0.05), (664.0, 0.03)].iter().map(|(hz, volts)| volts * (TAU * hz * t).sin()).sum(),
                2 => 3.0 * hiss.next() as f64,
                _ => 0.0,
            };
            let y = it.process([x; N])[0];
            parts[part].0.push(y);
            parts[part].1[1] += it.steps.rounds;
            if !y.is_finite() { return Err(Why::NoAnswer) }
            if (it.steps.missed - missed) as f64 > most_missed { return Err(Why::Unsteady) }
            // no need to hear the rest of one that would be too dear even if all of it took a single round
            if part == 0 || i % 512 > 0 { continue }
            (parts[part].1[0], parts[part].1[2]) = (i + 1, it.steps.slow_rounds - slow);
            let (gone, all) = (parts[1..].iter().map(|p| p.1[0]).sum::<usize>() as f64, long[1..].iter().sum::<usize>() as f64);
            let each = it.too_dear(sums(it, &parts[1..]).0, 1.0).unwrap_or(0.0);
            if each * gone + least * (all - gone) > dearest * all { return Err(Why::TooDear(each / dearest)) }
        }
        (parts[part].1[0], parts[part].1[2]) = (long[part], it.steps.slow_rounds - slow);
        if part > 0 { continue }
        if let Some(times) = it.too_dear(sums(it, &parts[..1]).0, LATER * dearest) { return Err(Why::TooDear(times)) }
        it.clear();
    }
    let ((loud, _), (all, rounds)) = (sums(it, &parts[..1]), sums(it, &parts[1..]));
    if let Some(times) = it.too_dear(all, dearest) { return Err(Why::TooDear(times)) }
    Ok(Report { sums: all[0] + all[1], loudest: loud[0] + loud[1], rounds, loud: swing(&parts[1].0).1, sings: song(&parts[3].0, rate), ..it.report })
}
/// The mean, and how far it goes from there.
fn swing(y: &[f64]) -> (f64, f64) {
    let mean = y.iter().sum::<f64>() / y.len() as f64;
    (mean, (y.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt())
}
/// The pitch of what goes up and down at least twice in the second half, and dies away no faster than by a third from one half to the next.
fn song(y: &[f64], rate: f64) -> Option<f64> {
    let (before, after) = y.split_at(y.len() / 2);
    let (mean, last) = swing(after);
    let turns: Vec<usize> = (1..after.len()).filter(|i| (after[i - 1] < mean) != (after[*i] < mean)).collect();
    let [first, .., end] = turns[..] else { return None };
    (last > 1e-3 && last > 0.7 * swing(before).1 && turns.len() >= 4).then(|| (turns.len() - 1) as f64 / 2.0 * rate / (end - first) as f64)
}
/// What goes up and down too slowly for the trial, down to 2 Hz: heard for two seconds after a push, in steps too long for anything but this.
fn slow_song(w: &Wired, turns: &[f64], rest: &Rest) -> Option<f64> {
    const RATE: usize = 3000;
    let mut s = crawl(w, turns, RATE as f64, &rest.volts)?;
    for (k, x) in w.given.iter().enumerate() { s.input(k, 0, *x) }
    let y: Vec<f64> = (0..2 * RATE).map(|i| { s.input(0, 0, if i < RATE / 100 { 0.1 } else { 0.0 }); s.process(); s.output(0)[0] }).collect();
    y.iter().all(|y| y.is_finite()).then(|| song(&y, RATE as f64))?
}
