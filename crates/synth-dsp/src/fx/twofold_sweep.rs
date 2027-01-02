//! What moves `twofold`: two sweep generators, a pedal, a DEPTH pot for each phasor and the sync switch, and what each phasor's voltage makes of the LED round which its six light sensors sit.
//! Its parts are in `circuits/phasemu75/sweep.txt` and `light.txt`. Nothing here is heard by itself, so it is worked out some thousand times a second.
use super::circuit::RAIL;
use crate::{board::{Board, END, VT}, lamp::Coupled, parts::Parts, solver::{In, Out}, steps::Steps};
use std::sync::OnceLock;

pub(super) const SWEEP: &str = include_str!("../../../../circuits/phasemu75/sweep.txt");
pub(super) const LIGHT: &str = include_str!("../../../../circuits/phasemu75/light.txt");
/// The pedal's volts with the toe down, by its maker.
pub(super) const PEDAL_V: f64 = 10.0;

/// A current through a diode: the volts across it, and how many of them go with a factor e.
fn across(list: &Parts, name: &str) -> impl Fn(f64) -> f64 {
    let d = list.part(name);
    let (volts, is) = (d.of_type("slope") * VT, d.of_type("is"));
    move |amperes| volts * (amperes / is + 1.0).ln()
}
/// Where `f`, which falls, is 0.
fn zero(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..60 { let mid = 0.5 * (low + high); if f(mid) > 0.0 { low = mid } else { high = mid } }
    0.5 * (low + high)
}

/// What the lists come to. Made once: nothing in it depends on the sample rate.
pub(super) struct Drawn {
    /// How far both triangles swing at their integrators.
    triangle: f64,
    /// What is left of generator 1's after its level, and of its square; and the seconds in which the square's capacitor fills: joined to what follows, and not.
    gen1: ([f64; 2], [f64; 2]),
    /// Generator 2 has no chip after its level, so DEPTH hangs on it: ohms of the level, and before the square's capacitor, and that.
    gen2: (f64, f64, f64),
    /// Turns a second by the pedal, from heel to toe.
    by_foot: [f64; PLACES],
    /// The pedal's volts to the sweep, for each of its own.
    foot: f64,
    /// The DEPTH pots and what is under them, and the siemens that hang on the wiper: of the first phasor, and of the second.
    pot: f64,
    under: f64,
    hangs: [f64; 2],
    /// Amperes that the lamp's driver puts into the wiper when that is a source of no volts.
    gives: f64,
    /// Amperes of the LED by the volts at its driver, from `-REACH` to `REACH`.
    lamp: [f32; PLACES],
}
const PLACES: usize = 257;
const REACH: f64 = 14.0;

impl Drawn {
    pub(super) fn get() -> &'static Self {
        static DRAWN: OnceLock<Drawn> = OnceLock::new();
        DRAWN.get_or_init(Self::new)
    }
    fn new() -> Self {
        let list = Parts::read(SWEEP);
        let n = |name: &str| list.part(name).number();
        let at = |name: &str| list.part(name).at.unwrap();
        // the comparator turns over where the triangle takes as much from its input as the square gives
        let triangle = RAIL * n("R74") / n("R73");
        assert!(triangle == RAIL * n("R90") / n("R91"), "both generators swing equally far");

        let after = n("R77") + n("R128") * at("R128");
        let over = |x: f64| after / (after + x);
        let beside = |x: f64, y: f64| x * y / (x + y);
        let gen1 = ([over(n("R75")), over(n("R76"))], [beside(n("R76"), after) * n("C36"), n("R76") * n("C36")]);
        let gen2 = (n("R127") * at("R127") + END, n("R92"), n("C35"));

        // generator 1's current: the slowest's and the pedal's. The chip makes of it a voltage that has a diode's in it, which a diode of the bridge then takes away again
        let (top, rest) = (n("R126") * (1.0 - at("R126")) + n("R68"), n("R126") * at("R126"));
        let least = 15.0 * rest / (top + rest) / (n("R67") + beside(top, rest));
        let [r69, r82, r87, r88, r89] = ["R69", "R82", "R87", "R88", "R89"].map(n);
        let [cr1, cr2, cr8] = ["CR1", "CR2", "CR8"].map(|name| across(&list, name));
        let hertz = |amperes: f64| {
            let volts = (amperes * n("R66") + cr1(amperes)).min(RAIL);
            let through = zero(0.0, 1e-3, |i| volts - i * r69 - cr2(i));
            through / (4.0 * n("C33") * triangle)
        };
        let by_foot = std::array::from_fn(|i| {
            let volts = PEDAL_V * i as f64 / (PLACES - 1) as f64;
            // what comes through at so many volts after the divider: the resistor, and beside it a diode
            let takes = |v: f64| v / r89 + zero(0.0, 2e-3, |i| v - i * r88 - cr8(i));
            let v = zero(0.0, PEDAL_V, |v| (volts - v) / r82 - v / r87 - takes(v));
            hertz(least + takes(v))
        });
        // at the end of R125 where it stands nothing is added
        assert!(at("R125") == 1.0 && n("R81") == n("R83"));
        let foot = 0.5 * (1.0 + n("R84") / n("R85"));

        let (lamp, [takes, gives]) = Self::lamp();
        assert!(n("R137") == n("R138") && n("R96") == n("R105"));
        // as much hangs on the second's wiper whichever way the sync switch is: R104 stands in for the driver
        Self { triangle, gen1, gen2, by_foot, foot, pot: n("R138"), under: n("R105"), hangs: [takes, 1.0 / n("R106")], gives, lamp }
    }
    /// The LED's amperes by the volts at the driver, by the solver; and what the driver takes from there: so many siemens, and so many amperes that it gives at 0 V.
    fn lamp() -> ([f32; PLACES], [f64; 2]) {
        let (mut b, [inputs, outputs]) = Self::driver();
        b.c.all_emptied();
        let outs: Vec<Out> = outputs.iter().map(|n| b.volts(n)).collect();
        let ways: Vec<In> = inputs.iter().map(|n| In::Volts(b.at(n))).collect();
        let list = Parts::read(LIGHT);
        let n = |name: &str| list.part(name).number();
        let under = n("R101") + n("R129") * list.part("R129").at.unwrap() + END;
        let mut s = Steps::<1>::new(&b.c, &ways, &outs, 1e3).expect("every node has a way through fixed parts");
        s.opens_at(1e-9);
        s.input(0, 0, 15.0);
        let mut solve = |volts: f64| {
            s.input(1, 0, volts);
            for _ in 0..40 { s.process() }
            [0, 1, 2].map(|k| s.output(k)[0])
        };
        let taken = [0.0, 1.0].map(|v| (v - solve(v)[2]) / n("R97"));
        let table = std::array::from_fn(|i| {
            let [cathode, minus, _] = solve(REACH * (2.0 * i as f64 / (PLACES - 1) as f64 - 1.0));
            (cathode / under + (cathode - minus) / n("R98")).max(0.0) as f32
        });
        (table, [taken[1] - taken[0], -taken[0]])
    }
    /// The driver as it is drawn, for the solver; its inputs, and what `lamp` reads.
    pub(super) fn driver() -> (Board, [Vec<&'static str>; 2]) {
        let list = Parts::read(LIGHT);
        let mut b = list.board();
        b.source("sweep");
        let chip = list.take("Z7A");
        let [plus, minus, out] = [0, 1, 2].map(|i| b.at(chip.ends[i]));
        b.c.op_amp(plus, minus, out, chip.number(), 1e6, RAIL);
        // what holds the transistor's end while both of its ways are shut
        b.leak("anode", "gnd", 1e9);
        list.place(&mut b, &[]);
        (b, [vec!["+15", "sweep"], vec!["cathode", "minus", "wants"]])
    }
    /// Amperes of the LED at so many volts at its driver.
    pub(super) fn amperes(&self, volts: f64) -> f32 {
        let x = ((volts / REACH).clamp(-1.0, 1.0) + 1.0) * 0.5 * (PLACES - 1) as f64;
        let i = (x as usize).min(PLACES - 2);
        self.lamp[i] + (self.lamp[i + 1] - self.lamp[i]) * (x - i as f64) as f32
    }
    /// How fast generator 1 goes with the pedal at this share of its way, when that sets it.
    pub(super) fn hertz_by_foot(&self, share: f64) -> f64 {
        let x = share.clamp(0.0, 1.0) * (PLACES - 1) as f64;
        let i = (x as usize).min(PLACES - 2);
        self.by_foot[i] + (self.by_foot[i + 1] - self.by_foot[i]) * (x - i as f64)
    }
    /// Ohms of a DEPTH pot above its wiper, and below it with all that hangs there.
    fn halves(&self, depth: f64, second: bool) -> [f64; 2] {
        let loads = self.hangs[0] + if second { self.hangs[1] } else { 0.0 };
        [self.pot * (1.0 - depth) + END, 1.0 / (1.0 / (self.pot * depth + END + self.under) + loads)]
    }
    /// Volts at the driver of a phasor for so many before its DEPTH pot and so many ohms, the second's with the sync switch at REV or not.
    fn after_depth(&self, volts: f64, ohms: f64, depth: f64, second: bool, reversed: bool) -> f64 {
        let [top, rest] = self.halves(depth, second);
        // turned round, it is a chip that drives the lamp's driver, and R104 takes the same from the wiper but gives nothing
        let gives = if reversed { 0.0 } else { self.gives };
        let wiper = (volts / (ohms + top) + gives) / (1.0 / (ohms + top) + 1.0 / rest);
        if reversed { -wiper } else { wiper }
    }
}

/// Where the switches stand that say what sweeps what.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Switches {
    pub(super) rate_by_foot: bool,
    /// Of each generator.
    pub(super) square: [bool; 2],
    pub(super) a_by_foot: bool,
    /// 0: generator 1. 1: generator 2. 2: the pedal.
    pub(super) b_by: usize,
    pub(super) reversed: bool,
}
/// What the knobs say, 0 to 1 but for the turns a second.
#[derive(Clone, Copy)]
pub(super) struct Hands {
    pub(super) hertz: [f64; 2],
    pub(super) depth: [f64; 2],
    pub(super) foot: f64,
}

#[derive(Clone, Copy)]
struct Generator {
    /// Where it is in its turn: it rises to the half, and falls.
    turn: f64,
    /// The square's volts after its capacitor.
    smooth: f64,
}
/// As switched on: in the middle, on its way up.
const STARTS: Generator = Generator { turn: 0.25, smooth: 0.0 };
impl Generator {
    /// Volts of the triangle, for each at its ends, and of the smoothed square.
    fn next(&mut self, hertz: f64, seconds: f64, goes: f64, fills: f64) -> [f64; 2] {
        // the capacitor fills towards one stop before the triangle's end, and the other after it
        let (was, by) = (self.turn, hertz * seconds);
        self.turn += by;
        let side = |turn: f64| if turn.rem_euclid(1.0) < 0.5 { -goes } else { goes };
        let end = if was < 0.5 { 0.5 } else { 1.0 };
        let share = if self.turn > end && by > 0.0 { (end - was) / by } else { 1.0 };
        for (to, t) in [(side(was), share), (side(end), 1.0 - share)] { self.smooth = to + (self.smooth - to) * (-t * seconds / fills).exp() }
        self.turn = self.turn.rem_euclid(1.0);
        [1.0 - (4.0 * self.turn - 2.0).abs(), self.smooth]
    }
}

/// The generators as they go round, and the light on the sensors of each phasor.
#[derive(Clone)]
pub(super) struct Sweep {
    drawn: &'static Drawn,
    both: [Generator; 2],
    cells: [Coupled; 2],
    seconds: f64,
}
impl Sweep {
    pub(super) fn new(steps_a_second: f64) -> Self {
        Self { drawn: Drawn::get(), both: [STARTS; 2], cells: [Coupled::dark(); 2], seconds: 1.0 / steps_a_second }
    }
    /// Volts at the two drivers, one step on.
    fn volts(&mut self, s: &Switches, h: &Hands) -> [f64; 2] {
        let d = self.drawn;
        let hertz = [if s.rate_by_foot { d.hertz_by_foot(h.foot) } else { h.hertz[0] }, h.hertz[1]];
        // one whose square isn't joined holds more in its capacitor than what it gives when it is, for a moment
        let (level, fills) = if s.square[0] { (d.gen1.0[1], d.gen1.1[0]) } else { (1.0, d.gen1.1[1]) };
        let [triangle, smooth] = self.both[0].next(hertz[0], self.seconds, RAIL * level, fills);
        let one = if s.square[0] { smooth } else { d.triangle * triangle * d.gen1.0[0] };
        let (ohms, before, farads) = d.gen2;
        let takes = if s.square[1] && s.b_by == 1 { 1.0 / (ohms + d.halves(h.depth[1], true).iter().sum::<f64>()) } else { 0.0 };
        let [triangle, smooth] = self.both[1].next(hertz[1], self.seconds, RAIL / (1.0 + before * takes), farads / (1.0 / before + takes));
        let two = if s.square[1] { smooth } else { d.triangle * triangle };
        let foot = (PEDAL_V * h.foot * d.foot).min(RAIL);
        let (b, before) = [(one, 0.0), (two, ohms), (foot, 0.0)][s.b_by.min(2)];
        [d.after_depth(if s.a_by_foot { foot } else { one }, 0.0, h.depth[0], false, false), d.after_depth(b, before, h.depth[1], true, s.reversed)]
    }
    /// One step: siemens of the sensors in each phasor.
    pub(super) fn step(&mut self, s: &Switches, h: &Hands) -> [f64; 2] {
        let volts = self.volts(s, h);
        std::array::from_fn(|i| {
            self.cells[i].step(self.drawn.amperes(volts[i]), self.seconds as f32);
            1.0 / self.cells[i].ohms() as f64
        })
    }
    /// As just switched on, with the sensors as they are after long in the light of that moment.
    pub(super) fn clear(&mut self, s: &Switches, h: &Hands) -> [f64; 2] {
        self.both = [STARTS; 2];
        let volts = self.volts(s, h);
        self.both = [STARTS; 2];
        self.cells = volts.map(|v| Coupled::steady(self.drawn.amperes(v)));
        self.cells.map(|c| 1.0 / c.ohms() as f64)
    }
    #[cfg(test)]
    pub(super) fn driven(&mut self, s: &Switches, h: &Hands) -> [f64; 2] { self.volts(s, h) }
}
