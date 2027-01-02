//! Chorus-Bo79's circuits from their lists in `circuits/chorusbo79`: four that the solver plays, the foot switch, the triangle and the clock.
//! `notes/chorus-bo79.md` has the sources, and `scripts/pedal_chorus_circuit.py` the same in ngspice, typed from another drawing.
use crate::{board::{Board, halves}, bucket::Chip, foot_switch::{self, Foot, SHUT}, made::Made, parts::{LeftOut, Parts}, solver::{In, Out, Which}, steps::{Steps, Written}};

#[path = "input_written.rs"]
mod input_written;
#[path = "before_written.rs"]
mod before_written;
#[path = "after_written.rs"]
mod after_written;
#[path = "output_written.rs"]
mod output_written;

/// The MN3007 on a battery. Its sheet is for 14 to 16 V only, so this is assumed: its window gets narrower by what is left of the supply after one volt, as the MN3205's does from 9 to 5 V.
pub const CHIP: Chip = Chip { window: 3.312 * (9.0 - 1.0) / (15.0 - 1.0), ..Chip::MN3007 };
/// Volts at which the delay chip's output is taken to rest. Nothing hangs on them: a capacitor comes next.
pub const LATE: f64 = 4.5;
/// A 4558 stops a volt from either end of its supply: an assumption, as no sheet gives it at 9 V.
const STOP: f64 = 1.0;
/// Amperes that such a stop can hold.
const HELD: f64 = 0.1;

/// The pedal's only supply. The last piece has nothing on it but an amplifier, whose supply no list shows.
fn supply() -> (&'static str, f64) { list().supplies()[0] }
fn list() -> Parts { Parts::read(include_str!("../../../../circuits/chorusbo79/sound.txt")) }
const LEFT_OUT: [LeftOut; 5] = [
    ("R27 VR3 R28 C18", "half the supply is held too firmly for a sound to move it: 0.9 Hz. VR3 puts the chip's input where it bends least, and there ours is"),
    ("IC3", "it is `bucket`'s"),
    ("R14", "the chip's output is as firm as a supply here"),
    ("D4 C28 R49 R44 R46 D3", "they are the foot switch: `foot`"),
    ("Q9", "a resistance that the foot switch sets"),
];
fn pieces() -> [Parts; 4] {
    list().cut([
        "C1 R1 R2 Q1 R3 C2 R4 C3 R5 R7 IC1a R6 C4",
        "C5 R8 R9 C6 R10 C7 R11 C8 Q2 R12 R13",
        "C10 R15 R16 C11 R17 C12 R18 C13 Q3 R19",
        "C14 R20 R22 R21 IC1b R24 C16 C15 R23 R25 C17 R26",
    ], &LEFT_OUT)
}
/// Half a 4558.
fn amplifier(p: &Parts, b: &mut Board, name: &str) {
    let (net, volts) = supply();
    let (inside, supply) = (p.slow(b, name), b.at(net));
    b.c.limited_between(inside, STOP, volts - STOP, (supply, volts), HELD);
}
/// What goes into a circuit, with its volts at rest, and what comes out.
pub type Drawn = (Board, Vec<(In, f64)>, Vec<Out>);
fn fed(b: &mut Board, nets: &[(&'static str, f64)]) -> Vec<(In, f64)> {
    let (net, volts) = supply();
    let mut given: Vec<_> = nets.iter().map(|(n, v)| (In::Volts(b.source(n)), *v)).collect();
    given.push((In::Volts(b.at(net)), volts));
    given
}
fn half() -> f64 { 0.5 * supply().1 }
/// From the jack through the amplifier that lifts the treble.
fn input() -> Drawn {
    let [p, ..] = pieces();
    let mut b = Board::new(&[supply()]);
    let given = fed(&mut b, &[("jack", 0.0), ("middle", half())]);
    p.real_follower(&mut b, "Q1");
    amplifier(&p, &mut b, "IC1a");
    let out = vec![b.volts("lifted")];
    p.place(&mut b, &[]);
    (b, given, out)
}
/// From there to the chip.
fn before() -> Drawn {
    let [_, p, ..] = pieces();
    let mut b = p.board();
    let given = fed(&mut b, &[("lifted", half()), ("middle", half())]);
    p.real_follower(&mut b, "Q2");
    // the chip's input takes nothing worth counting
    let out = vec![b.volts("chip-in")];
    p.place(&mut b, &[]);
    (b, given, out)
}
/// From the chip, whose two outputs are one wire, through the low-pass.
fn after() -> Drawn {
    let [_, _, p, _] = pieces();
    let mut b = p.board();
    let given = fed(&mut b, &[("chip-out", LATE), ("middle", half())]);
    p.real_follower(&mut b, "Q3");
    let out = vec![b.volts("emitter3")];
    p.place(&mut b, &[]);
    (b, given, out)
}
/// Volts at the last low-pass's transistor, about: where the capacitor after it rests moves no sound.
const FOLLOWED: f64 = 3.8;
/// From both to the jack.
fn output() -> (Drawn, Which) {
    let [.., p] = pieces();
    let mut b = Board::new(&[supply()]);
    let given = fed(&mut b, &[("emitter3", FOLLOWED), ("lifted", half()), ("middle", half())]);
    let foot = b.moving("switch-in", "mix-minus");
    b.stands(foot, open());
    b.c.goes(foot, [SHUT, open()]);
    amplifier(&p, &mut b, "IC1b");
    let out = vec![b.volts("socket")];
    p.place(&mut b, &[]);
    ((b, given, out), foot)
}
fn rested((b, given, out): Drawn, written: Written<1>, rate: f64) -> Steps<1> {
    let (inputs, volts): (Vec<In>, Vec<f64>) = given.into_iter().unzip();
    let mut s = Steps::at_rest(Some(written), &b.c, &inputs, &out, rate, &volts).expect("every node has a way through fixed parts");
    s.opens_at(1e-6);
    s
}
/// The four circuits at rest. The first two run at `fine` times the rate of the others.
#[derive(Clone)]
pub struct Circuits {
    pub input: Steps<1>,
    pub before: Steps<1>,
    pub after: Steps<1>,
    pub output: Steps<1>,
    foot: Which,
    half: f64,
}
impl Circuits {
    pub fn new(rate: f64, fine: usize) -> Self {
        let (last, foot) = output();
        let quick = rate * fine as f64;
        Self {
            input: rested(input(), input_written::WRITTEN, quick), before: rested(before(), before_written::WRITTEN, quick),
            after: rested(after(), after_written::WRITTEN, rate), output: rested(last, output_written::WRITTEN, rate), foot, half: half(),
        }
    }
    /// They need some time to come to rest, so they are made once for a rate and copied.
    pub fn at(rate: f64, fine: usize) -> Self {
        static MADE: [Made<Circuits>; 2] = [const { Made::new() }; 2];
        if fine == 1 { MADE[0].at(rate as f32, |r| Self::new(r as f64, 1)) } else { MADE[1].at(rate as f32, |r| Self::new(r as f64, 2)) }
    }
    pub fn all(&mut self) -> [&mut Steps<1>; 4] { [&mut self.input, &mut self.before, &mut self.after, &mut self.output] }
    /// Volts at rest: those after the first amplifier, at the chip's input, after the second low-pass, and at the jack.
    pub fn rests(&self) -> [f64; 4] { [&self.input, &self.before, &self.after, &self.output].map(|s| { let mut s = s.clone(); s.process(); s.output(0)[0] }) }
    /// What the foot switch's transistor conducts.
    pub fn open(&mut self, siemens: f64) { self.output.size(self.foot, 0, siemens) }
    /// What goes into the last circuit: volts of the chorus and of the dry sound, off their rest.
    pub fn mix(&mut self, wet: f64, dry: f64) {
        self.output.input(0, 0, FOLLOWED + wet);
        self.output.input(1, 0, self.half + dry);
    }
}
fn open() -> f64 { foot_switch::open(&list(), "Q9") }
/// Volts over D3 with the flip-flop's tenth of a milliampere.
const STAND: f64 = 0.5;
pub fn foot() -> Foot { Foot::of(&list(), ["R44", "R46", "R49", "C28", "Q9"], STAND) }

/// Microseconds of the chip's clock by the volts at DEPTH's wiper, as `clock` in the script has them. The oscillator runs far too fast to be solved here.
const PERIODS: [(f64, f64); 11] = [(2.0, 10.973), (2.5, 10.629), (3.0, 10.262), (3.5, 9.871), (4.0, 9.480), (4.5, 9.108), (5.0, 8.713), (5.5, 8.303), (6.0, 7.860), (6.5, 7.402), (7.0, 6.912)];
/// Seconds of the chip's clock with so many volts at DEPTH's wiper.
pub fn period(volts: f64) -> f64 {
    let i = PERIODS.iter().rposition(|p| p.0 <= volts).unwrap_or(0).min(PERIODS.len() - 2);
    let ((a, from), (b, to)) = (PERIODS[i], PERIODS[i + 1]);
    1e-6 * (from + (to - from) * (volts.clamp(1.0, 8.0) - a) / (b - a))
}

/// The triangle, solved for the two capacitors that decide it: C19 in its integrator, and C20, which holds the middle that it swings about. The pots' currents move that, more so the slower the
/// triangle is, and so the clock moves a little even with DEPTH down. What the op-amps' 0.5 MHz take from it is left out.
#[derive(Clone, Copy)]
pub struct Triangle {
    /// Volts of the middle, of the triangle above that, and behind R35.
    middle: f64,
    over: f64,
    pub volts: f64,
    high: bool,
    rest: f64,
    siemens: f64,
    held: f64,
    /// The square's ends, and how far of them the triangle goes.
    ends: [f64; 2],
    share: f64,
    rate: f64,
    below: f64,
    slope: f64,
    farads: f64,
    depth: f64,
    /// R35 and C21.
    smooth: [f64; 2],
    /// What Q4 makes of the two resistors at its emitter.
    base: f64,
}
impl Triangle {
    pub fn new() -> Self {
        let p = Parts::read(include_str!("../../../../circuits/chorusbo79/sweep.txt"));
        let of = |name: &str| p.part(name).number();
        let supply = p.supplies()[0].1;
        assert!(of("C22") == 47e-12 && of("R38") == 150e3 && [of("R36"), of("R37")] == [4.7e3; 2] && of("R39") == 33e3 && of("R40") == 2.7e3, "PERIODS are those of another clock");
        let (chip, rest) = (p.part("IC2a"), supply * of("R34") / (of("R33") + of("R34")));
        Self {
            middle: rest, over: 0.0, volts: rest, high: true, rest, siemens: 1.0 / of("R33") + 1.0 / of("R34"), held: of("C20"),
            ends: [chip.of_type("bottom"), supply - chip.of_type("top")], share: of("R29") / of("R30"),
            rate: of("RATE"), below: of("R31"), slope: of("R32"), farads: of("C19"), depth: of("DEPTH"), smooth: [of("R35"), of("C21")], base: p.part("Q4").of_type("gain") * (of("R36") + of("R37")),
        }
    }
    /// Volts per volt of the square that come to the integrator's resistor, and amperes that go on into the middle.
    fn fed(&self, turn: f64) -> [f64; 2] {
        let (low, high) = (self.below + self.rate * turn, self.rate * (1.0 - turn));
        let both = 1.0 / (1.0 / low + 1.0 / self.slope);
        let volts = both / (both + high);
        [volts, volts / low]
    }
    /// Hertz with RATE turned so far, 0 to 1, as if the middle stood still: within 2 % of what it does.
    pub fn hertz(&self, turn: f64) -> f64 { self.fed(turn)[0] / (4.0 * self.slope * self.farads * self.share) }
    /// `seconds` later, with both knobs turned so far.
    pub fn step(&mut self, rate: f64, depth: f64, seconds: f64) {
        let square = self.ends[self.high as usize] - self.middle;
        let [volts, amperes] = self.fed(rate);
        let flows = square * amperes + self.over / self.depth;
        let eased = |siemens: f64, farads: f64| 1.0 - (-seconds * siemens / farads).exp();
        self.middle += (self.rest + flows / self.siemens - self.middle) * eased(self.siemens, self.held);
        self.over -= square * volts / (self.slope * self.farads) * seconds;
        // the first op-amp flips where the two resistors' middle crosses the pedal's, and what went too far goes back
        let end = -square * self.share;
        let past = if self.high { end - self.over } else { self.over - end };
        if past > 0.0 {
            self.over = if self.high { end + past } else { end - past };
            self.high = !self.high;
        }
        // Q4's base takes a little through the pot; what it takes through R35 is in PERIODS
        let pot = self.depth * depth * (1.0 - depth);
        let (ohms, taken) = (self.smooth[0] + pot, pot * (self.volts - 0.65) / self.base);
        self.volts += (self.middle + depth * self.over - taken - self.volts) * eased(1.0 / ohms, self.smooth[1]);
    }
}
impl Default for Triangle { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench;

    fn current(name: &str, make: fn() -> Drawn, written: Written<1>) {
        bench::code_is_current(&format!("{}/src/pedal_chorus/{name}_written.rs", env!("CARGO_MANIFEST_DIR")), "circuits.rs", |rate| {
            let (b, given, out) = make();
            Steps::by(written, &b.c, &given.iter().map(|g| g.0).collect::<Vec<_>>(), &out, rate).unwrap()
        });
    }
    /// The circuits' lists of sums as code. After a change to one of them or to `steps`: `scripts/written.py synth-dsp`.
    #[test]
    fn the_code_is_that_of_the_chorus_input() { current("input", input, input_written::WRITTEN) }
    #[test]
    fn the_code_is_that_before_the_chorus_chip() { current("before", before, before_written::WRITTEN) }
    #[test]
    fn the_code_is_that_after_the_chorus_chip() { current("after", after, after_written::WRITTEN) }
    #[test]
    fn the_code_is_that_of_the_chorus_output() { current("output", || output().0, output_written::WRITTEN) }

    /// What the list says of the chip is what plays.
    #[test]
    fn it_is_the_lists_chip() {
        assert_eq!(list().part("IC3").of_type("stages"), CHIP.stages as f64);
    }
}
