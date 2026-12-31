//! From a list to a circuit that plays, tried out before anybody hears it. Takes memory and some milliseconds, so never on the audio thread.
use super::{
    Change, Kind, List,
    list::{GROUND as GROUND_NET, Place, Placed},
    types::{Chip, FARADS},
};
use crate::{
    Noise,
    circuit::{Circuit, GROUND, Node},
    solver::{Curve, In, Out, Which},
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
/// More volts than any junction here has with a current that it survives.
const BURNS: f64 = 2.5;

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
    /// A new part's name is taken, or no name.
    Name,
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
    /// It would take so many times what the stock circuit takes.
    TooDear(f64),
}
impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let part = &self.part;
        match &self.why {
            Why::NoPart => write!(f, "there is no {part} here"),
            Why::Name => write!(f, "a new part can't be called {part}"),
            Why::Ends => write!(f, "{part} isn't connected at each of its ends"),
            Why::Value => write!(f, "{part} can't have that value"),
            Why::Bridge => write!(f, "{part} has more than two ends: put a wire between two of them"),
            Why::Supply => write!(f, "{part} is a supply, and has to stay where it is"),
            Why::Shorts(a, b) => write!(f, "{part} joins {a} to {b}: a short circuit"),
            Why::Burns(volts) => write!(f, "{part} would burn: it lies straight across {volts:.0} V"),
            Why::NoSupply => write!(f, "{part} has lost its supply"),
            Why::NoAnswer => write!(f, "with {part} as it is now, the circuit can't be solved"),
            Why::Unsteady => write!(f, "with {part} as it is now, the circuit jumps about faster than it can be followed"),
            Why::TooDear(times) => write!(f, "with {part} as it is now, the circuit takes {times:.0} times the computer's time"),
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
    /// Volts at the output, as a root of the mean square, for a note at a guitar's level.
    pub loud: f64,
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
        // what a steady current can take, and what holds a net for the solver
        let mut steady: Vec<(usize, usize)> = (0..outside).map(|i| (0, i)).collect();
        let mut firm = steady.clone();
        for Placed { part, place } in &placed {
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
                for bend in &mut c.bends[bends..] { (bend.curve, bend.size) = (Curve::Pair(1e6), 0.0) }
            }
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

/// A circuit that was tried out, at rest.
pub(crate) struct Built<const N: usize> {
    pub steps: Steps<N>,
    /// What each capacitor is called, as a number that is quickly compared, and the volts that it rests at.
    pub capacitors: Vec<(u64, f64)>,
    /// Which part each knob turns, and all its ohms, if it is still there to be turned.
    pub pots: Vec<Option<(Which, f64)>>,
    /// What its output is multiplied by.
    pub level: f64,
    /// Which one it is, for the board.
    pub number: u32,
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
}

fn number(name: &str) -> u64 {
    name.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// The volts of each capacitor when nothing has come in for as long as it takes. The supplies come up slowly, as `Steps::at_rest` has it; then in steps so long that even a
/// capacitor with nothing but the board's leakage is where it ends.
fn rest(w: &Wired, turns: &[f64]) -> Option<Vec<f64>> {
    let mut slow = w.circuit.clone();
    slow.all_emptied();
    let mut volts: Option<Vec<f64>> = None;
    for (rate, ramp, rounds) in [(1.0, 40, 60), (1e-6, 1, 20)] {
        let mut s = Steps::<1>::new(&slow, &w.inputs, &w.outputs, rate)?;
        for ((_, which, ohms, turns_it), share) in w.pots.iter().zip(turns) { if *turns_it { s.size(*which, 0, 1.0 / (share * ohms).max(1.0)) } }
        for (i, v) in volts.iter().flatten().enumerate() { s.charge(i, 0, *v) }
        for i in 0..rounds {
            for (k, x) in w.given.iter().enumerate() { s.input(k, 0, x * ((i + 1) as f64 / ramp as f64).min(1.0)) }
            s.process();
        }
        volts = Some((0..w.capacitors.len()).map(|i| s.charged(i, 0)).map(|v| if v.is_finite() { v } else { 0.0 }).collect());
    }
    volts
}

/// Builds the circuit of a list and tries it. `turns`: how much of each pot is left. `dearest`: how much it may take, as `Report::sums` counts it for one that goes by lists.
pub(crate) fn build<const N: usize>(list: &List, changes: &[(String, Change)], turns: &[f64], rate: f64, written: Option<Written<N>>, dearest: f64) -> Result<Built<N>, Fault> {
    let tried = attempt(list, changes, turns, rate, written, dearest);
    let Err(Fault { part, why }) = &tried else { return tried };
    // which part is it? The last one without which it would play
    if part.is_empty() {
        let without = |i: usize| {
            let name = &changes[i].0;
            let rest: Vec<_> = changes.iter().filter(|c| c.0 != *name).cloned().collect();
            attempt::<N>(list, &rest, turns, rate, written, dearest).is_ok()
        };
        let guilty = if changes.len() < 2 { changes.len().checked_sub(1) } else { (0..changes.len()).rev().find(|i| without(*i)).or(Some(changes.len() - 1)) };
        return Err(Fault { part: guilty.map_or(String::new(), |i| changes[i].0.clone()), why: why.clone() });
    }
    tried
}
fn attempt<const N: usize>(list: &List, changes: &[(String, Change)], turns: &[f64], rate: f64, written: Option<Written<N>>, dearest: f64) -> Result<Built<N>, Fault> {
    let w = list.wired(changes)?;
    let fault = |why| Fault { part: String::new(), why };
    let resting = rest(&w, turns).ok_or(fault(Why::NoAnswer))?;
    let mut steps = match written { Some(written) => Steps::by(written, &w.circuit, &w.inputs, &w.outputs, rate), None => Steps::new(&w.circuit, &w.inputs, &w.outputs, rate) }.ok_or(fault(Why::NoAnswer))?;
    steps.opens_at(OPENS);
    for (k, x) in w.given.iter().enumerate() { for l in 0..N { steps.input(k, l, *x) } }
    for (i, volts) in resting.iter().enumerate() { for l in 0..N { steps.charge(i, l, *volts) } }
    let mut it = Built {
        capacitors: w.capacitors.iter().zip(&resting).map(|(name, volts)| (number(name), *volts)).collect(),
        pots: w.pots.iter().map(|(_, which, ohms, turns_it)| turns_it.then_some((*which, *ohms))).collect(),
        level: 1.0,
        number: 0,
        report: Report { written: steps.is_written(), sums: 0.0, rounds: 0.0, loud: 0.0, sings: None },
        steps,
    };
    for (i, share) in turns.iter().enumerate() { it.turn(i, *share) }
    // the parts find their volts, and that is where it begins
    for _ in 0..16 { it.process([0.0; N]); }
    for (i, volts) in resting.iter().enumerate() { for l in 0..N { it.steps.charge(i, l, *volts) } }
    it.steps.begins_here();
    it.report = trial(&mut it, rate).map_err(fault)?;
    if it.report.sums * if it.report.written { 0.5 } else { 1.0 } > dearest { return Err(fault(Why::TooDear(it.report.sums / dearest))) }
    it.steps.reset();
    Ok(it)
}

/// Seconds: a note, noise far too loud, and silence.
const NOTE: f64 = 0.02;
const NOISE: f64 = 0.004;
const SILENCE: f64 = 0.02;
/// The solver finds no answer in time for so many samples of the trial at most.
const MOST_MISSED: f64 = 1e-3;

fn trial<const N: usize>(it: &mut Built<N>, rate: f64) -> Result<Report, Why> {
    let [note, noise, silence] = [NOTE, NOISE, SILENCE].map(|s| (s * rate) as usize);
    let all = note + noise + silence;
    let mut hiss = Noise::new(11);
    let (mut rounds, mut y) = (0usize, Vec::with_capacity(all));
    let strayed = it.steps.strayed;
    let missed = it.steps.missed;
    for i in 0..all {
        let t = i as f64 / rate;
        let x = if i < note { [(110.0, 0.12), (220.0, 0.08), (331.0, 0.05), (664.0, 0.03)].iter().map(|(hz, volts)| volts * (TAU * hz * t).sin()).sum() } else if i < note + noise { 3.0 * hiss.next() as f64 } else { 0.0 };
        y.push(it.process([x; N])[0]);
        rounds += it.steps.rounds;
        if !y[i].is_finite() { return Err(Why::NoAnswer) }
    }
    if (it.steps.missed - missed) as f64 > MOST_MISSED * (all * N) as f64 { return Err(Why::Unsteady) }
    // a sample that goes the slow way takes about as long as 20 rounds
    let rounds = (rounds + 20 * (it.steps.strayed - strayed)) as f64 / all as f64;
    let [_, sample, round, end] = it.steps.count();
    let swing = |y: &[f64]| { let mean = y.iter().sum::<f64>() / y.len() as f64; (mean, (y.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt()) };
    let (before, after) = (&y[all - silence / 2 * 2..all - silence / 2], &y[all - silence / 2..]);
    let (mean, last) = swing(after);
    let turns = after.windows(2).filter(|w| (w[0] < mean) != (w[1] < mean)).count();
    let sings = (last > 1e-3 && last > 0.7 * swing(before).1 && turns >= 4).then(|| turns as f64 / SILENCE);
    Ok(Report { written: it.steps.is_written(), sums: sample as f64 + rounds * round as f64 + end as f64, rounds, loud: swing(&y[..note]).1, sings })
}
