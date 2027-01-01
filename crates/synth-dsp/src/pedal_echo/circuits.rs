//! Echo-Bo81's circuits from their lists in `circuits/echobo81`: four that the solver plays, the compander's parts, the foot switch and the clock.
//! `notes/echo-bo81.md` has the sources, and `scripts/pedal_echo_circuit.py` the same in ngspice, typed from another edition of the drawing.
use crate::{board::{Board, END, halves}, bucket::Chip, compander::{self, FEEDBACK, TO_CELL, TO_RECTIFIER}, made::Made, parts::{LeftOut, Parts}, solver::{In, Out, Which}, steps::{Steps, Written}};

#[path = "input_written.rs"]
mod input_written;
#[path = "before_written.rs"]
mod before_written;
#[path = "after_written.rs"]
mod after_written;
#[path = "output_written.rs"]
mod output_written;

/// The MN3205 on a battery. By its sheet's curves over the supply it takes twice the level at 9 V that it does at 5 (1.0 against 0.5 V at 2.5 % of distortion), and is 3 dB down at 11.2 kHz instead
/// of 8.3 with a clock of 40.
pub const CHIP: Chip = Chip { window: 2.0 * 0.923, lag: [0.28, 0.571], ..Chip::MN3205 };
/// Volts at which the NE570's amplifiers rest, by its sheet's 1.8 V with 30 k to ground and 20 k back; and at which the delay chip's output rests: with its input where it bends least it is at half the
/// supply in the MN3205's curves for 5 V.
pub const AMPLIFIER: f64 = 3.0;
pub const LATE: f64 = 4.5;
/// A 4558 stops a volt from either end of its supply: an assumption, as no sheet gives it at 9 V.
const STOP: f64 = 1.0;
/// Amperes that such a stop can hold.
const HELD: f64 = 0.1;
/// What the foot switch's transistor conducts when it is shut. Only its gate's leak goes through the diode before it, which takes no volts worth counting.
const SHUT: f64 = 1e-10;

/// The pedal's only supply. The last piece has nothing on it but an amplifier, whose supply no list shows.
fn supply() -> (&'static str, f64) { list().supplies()[0] }
fn list() -> Parts { Parts::read(include_str!("../../../../circuits/echobo81/sound.txt")) }
const LEFT_OUT: [LeftOut; 5] = [
    ("R10 R33 C26", "half the supply is held too firmly for a sound to move it: 0.7 Hz"),
    ("IC2a C10 C9 C5 R11 R12 C7 IC2b C12 C25", "they are `compander`'s, by `squeeze` and `spread`"),
    ("IC3", "it is `bucket`'s"),
    ("D2 C24 R29 R42 R45", "they are the foot switch: `Foot`"),
    ("Q5", "a resistance that `Foot` sets"),
];
fn pieces() -> [Parts; 4] {
    list().cut([
        "R1 C1 R4 Q1 R5 C2 R7 C3 R6 R9 IC1a R8 C4 C6",
        "R14 C11 R15 C13 R16 C14 Q2 R17 C15 R18 C16 VR1",
        "VR2 R19 R20 R21 C17 R22 C19 R23 C18 Q3 R25 R24 C20 R26 C21 Q4 R28 C22",
        "C23 R31 R30 C27 INTENSITY C8 R13 ECHO C31 R37 R32 IC1b R35 C28 R36 C29 R34 C30 R3",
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
/// From the jack through the amplifier that lifts the treble: what it gives, and what comes to the compressor's 20 k.
fn input() -> Drawn {
    let [p, ..] = pieces();
    let (mut b, half) = (Board::new(&[supply()]), 0.5 * supply().1);
    let given = fed(&mut b, &[("jack", 0.0), ("middle", half)]);
    p.real_follower(&mut b, "Q1");
    amplifier(&p, &mut b, "IC1a");
    b.r("press-in", "gnd", FEEDBACK as f64);
    let out = vec![b.volts("lifted"), b.volts("press-in")];
    p.place(&mut b, &[]);
    (b, given, out)
}
/// From the compressor to the chip.
fn before() -> Drawn {
    let [_, p, ..] = pieces();
    let mut b = p.board();
    let given = fed(&mut b, &[("pressed", AMPLIFIER)]);
    p.real_follower(&mut b, "Q2");
    let out = vec![b.volts("chip-in")];
    p.place(&mut b, &[]);
    (b, given, out)
}
/// From the chip, whose two outputs give the same, to the expander, whose two inputs load it.
fn after() -> Drawn {
    let [_, _, p, _] = pieces();
    let mut b = p.board();
    let given = fed(&mut b, &[("chip-out1", LATE), ("chip-out2", LATE)]);
    for q in ["Q3", "Q4"] { p.real_follower(&mut b, q); }
    b.r("spread-in", "gnd", (TO_RECTIFIER * TO_CELL / (TO_RECTIFIER + TO_CELL)) as f64);
    let out = vec![b.volts("emitter4")];
    p.place(&mut b, &[]);
    (b, given, out)
}
/// What moves in the last circuit: the foot switch's transistor, and INTENSITY and ECHO, above and below the wiper, with their ohms.
#[derive(Clone, Copy)]
pub struct Moves { foot: Which, pots: [([Which; 2], f64); 2] }
/// From the expander and the first amplifier to the jack: volts over the 22 k that bring the echo back to the compressor, and the jack's.
fn output() -> (Drawn, Moves) {
    let [.., p] = pieces();
    let (mut b, half) = (Board::new(&[supply()]), 0.5 * supply().1);
    let given = fed(&mut b, &[("spread", AMPLIFIER), ("lifted", half), ("middle", half), ("press-minus", 0.0)]);
    let foot = b.moving("switch-in", "switch-out");
    b.stands(foot, open());
    b.c.goes(foot, [SHUT, open()]);
    let pots = ["INTENSITY", "ECHO"].map(|name| {
        let (which, ohms) = p.divider(&mut b, name, "B");
        for w in which { b.c.goes(w, [1.0 / (ohms + END), 1.0 / END]) }
        (which, ohms)
    });
    amplifier(&p, &mut b, "IC1b");
    let back = Out::Volts(b.at("back-in"), b.at("press-minus"));
    let out = vec![back, b.volts("socket")];
    p.place(&mut b, &[]);
    ((b, given, out), Moves { foot, pots })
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
    pub moves: Moves,
}
impl Circuits {
    pub fn new(rate: f64, fine: usize) -> Self {
        let (last, moves) = output();
        let quick = rate * fine as f64;
        Self {
            input: rested(input(), input_written::WRITTEN, quick), before: rested(before(), before_written::WRITTEN, quick),
            after: rested(after(), after_written::WRITTEN, rate), output: rested(last, output_written::WRITTEN, rate), moves,
        }
    }
    /// They need some time to come to rest, so they are made once for a rate and copied.
    pub fn at(rate: f64, fine: usize) -> Self {
        static MADE: [Made<Circuits>; 2] = [const { Made::new() }; 2];
        if fine == 1 { MADE[0].at(rate as f32, |r| Self::new(r as f64, 1)) } else { MADE[1].at(rate as f32, |r| Self::new(r as f64, 2)) }
    }
    pub fn reset(&mut self) { for s in [&mut self.input, &mut self.before, &mut self.after, &mut self.output] { s.reset() } }
    /// Where both pots stand, and what the foot switch's transistor conducts.
    pub fn turn(&mut self, shares: [f64; 2], foot: f64) {
        self.output.size(self.moves.foot, 0, foot);
        for ((which, ohms), share) in self.moves.pots.into_iter().zip(shares) { for (w, size) in which.into_iter().zip(halves(ohms, share)) { self.output.size(w, 0, size) } }
    }
}
/// How much of the volts over the 22 k the compressor's amplifier sees as if they came through its own 20 k.
pub fn back() -> f32 { (FEEDBACK as f64 / list().part("R13").number()) as f32 }

fn half(list: &Parts, [average, sense, above, below, held]: [&str; 5]) -> compander::Parts {
    let of = |name: &str| list.part(name).number();
    let rest = if held.is_empty() { compander::Parts::default().rest } else {
        assert_eq!(of(above), of(below), "the two resistors that hold the compressor at rest");
        [of(above) as f32, of(held) as f32]
    };
    let (stop, top) = (STOP as f32, list.supplies()[0].1 as f32);
    compander::Parts { rectifier: of(average) as f32, input: of(sense) as f32, rest, rails: [stop - AMPLIFIER as f32, top - stop - AMPLIFIER as f32], ..Default::default() }
}
/// The NE570's two halves.
pub fn squeeze() -> compander::Parts { half(&list(), ["C10", "C9", "R11", "R12", "C7"]) }
pub fn spread() -> compander::Parts { half(&list(), ["C12", "C22", "", "", ""]) }

/// What the foot switch's transistor conducts with its gate at its source.
fn open() -> f64 {
    let list = list();
    let q = list.part("Q5");
    2.0 * q.of_type("amperes") / q.of_type("shut")
}
/// The foot switch: its flip-flop charges a capacitor slowly, and that opens or shuts the transistor in the echo's way.
#[derive(Clone, Copy)]
pub struct Foot {
    /// Volts of the capacitor; those that it goes to, off and on, and how many seconds that takes.
    volts: f64,
    ends: [f64; 2],
    seconds: [f64; 2],
    half: f64,
    shut: f64,
    open: f64,
}
impl Foot {
    pub fn new() -> Self {
        let list = list();
        let [up, across, slow, farads] = ["R42", "R45", "R29", "C24"].map(|n| list.part(n).number());
        let supply = list.supplies()[0].1;
        // on, its side of the flip-flop is up behind 56 k, and 100 k go from there to the other side's base
        let beside = 1.0 / (1.0 / up + 1.0 / across);
        let volts = (supply / up + 0.65 / across) * beside;
        Self { volts, ends: [0.05, volts], seconds: [slow * farads, (slow + beside) * farads], half: 0.5 * supply, shut: list.part("Q5").of_type("shut"), open: open() }
    }
    pub fn set(&mut self, on: bool) { self.volts = self.ends[on as usize] }
    /// Siemens so many seconds later.
    pub fn next(&mut self, on: bool, seconds: f64) -> f64 {
        let i = on as usize;
        self.volts += (self.ends[i] - self.volts) * (1.0 - (-seconds / self.seconds[i]).exp());
        self.siemens()
    }
    pub fn siemens(&self) -> f64 {
        let below = (self.half - self.volts).max(0.0);
        self.open * (1.0 - below / self.shut).max(0.0) + SHUT
    }
    /// Whether nothing moves any more.
    pub fn stands(&self, on: bool) -> bool { (self.volts - self.ends[on as usize]).abs() < 1e-3 }
}
impl Default for Foot { fn default() -> Self { Self::new() } }

/// Microseconds of the chip's clock by the kilohms between the MN3102's pin 6 and its capacitor, as `clock` in the script has them with its 100 pF and 22 k. The oscillator runs far too
/// fast to be solved here.
const PERIODS: [(f64, f64); 8] = [(17.521, 8.754), (35.921, 16.412), (61.618, 26.645), (100.022, 41.332), (190.309, 74.102), (289.540, 108.626), (353.940, 130.585), (399.110, 145.974)];
/// REPEAT RATE's clock.
#[derive(Clone, Copy)]
pub struct Clock { beside: f64, before: f64, pub pot: f64 }
impl Clock {
    pub fn new() -> Self {
        let p = Parts::read(include_str!("../../../../circuits/echobo81/clock.txt"));
        let of = |name: &str| p.part(name).number();
        assert!(of("C39") == 100e-12 && of("R49") == 22e3, "PERIODS are those of another clock");
        Self { beside: of("R47") + of("VR3") * p.part("VR3").at.unwrap(), before: of("R48"), pot: of("RATE") }
    }
    /// Seconds of a period with so many ohms of the pot.
    pub fn period(&self, pot: f64) -> f64 {
        let k = 1e-3 / (1.0 / self.beside + 1.0 / (self.before + pot));
        let i = PERIODS.iter().rposition(|p| p.0 <= k).unwrap_or(0).min(PERIODS.len() - 2);
        let ((a, from), (b, to)) = (PERIODS[i], PERIODS[i + 1]);
        1e-6 * (from + (to - from) * (k - a) / (b - a))
    }
    /// The ohms of the pot for a period in seconds, as far as it goes.
    pub fn ohms(&self, period: f64) -> f64 {
        let t = 1e6 * period.clamp(self.period(0.0), self.period(self.pot));
        let i = PERIODS.iter().rposition(|p| p.1 <= t).unwrap_or(0).min(PERIODS.len() - 2);
        let ((a, from), (b, to)) = (PERIODS[i], PERIODS[i + 1]);
        let k = 1e3 * (a + (b - a) * (t - from) / (to - from));
        (1.0 / (1.0 / k - 1.0 / self.beside) - self.before).clamp(0.0, self.pot)
    }
}
impl Default for Clock { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench;

    fn current(name: &str, make: fn() -> Drawn, written: Written<1>) {
        bench::code_is_current(&format!("{}/src/pedal_echo/{name}_written.rs", env!("CARGO_MANIFEST_DIR")), "circuits.rs", |rate| {
            let (b, given, out) = make();
            Steps::by(written, &b.c, &given.iter().map(|g| g.0).collect::<Vec<_>>(), &out, rate).unwrap()
        });
    }
    /// The circuits' lists of sums as code. After a change to one of them or to `steps`: `scripts/written.py synth-dsp`.
    #[test]
    fn the_code_is_that_of_the_input() { current("input", input, input_written::WRITTEN) }
    #[test]
    fn the_code_is_that_before_the_chip() { current("before", before, before_written::WRITTEN) }
    #[test]
    fn the_code_is_that_after_the_chip() { current("after", after, after_written::WRITTEN) }
    #[test]
    fn the_code_is_that_of_the_output() { current("output", || output().0, output_written::WRITTEN) }

    /// What the list says of the chip is what plays.
    #[test]
    fn it_is_the_lists_chip() {
        assert_eq!(list().part("IC3").of_type("stages"), CHIP.stages as f64);
    }
    /// The table ends where the knob does, and `ohms` is the way back.
    #[test]
    fn the_clock_goes_as_far_as_its_table() {
        let c = Clock::new();
        for (pot, micros) in [(0.0, 8.754), (20e3, 16.412), (50e3, 26.645), (100e3, 41.332), (250e3, 74.102), (500e3, 108.626), (750e3, 130.585), (1e6, 145.974)] {
            let t = c.period(pot);
            println!("{pot} ohms: {:.3} us, ngspice {micros}; back to {:.0}", 1e6 * t, c.ohms(t));
            assert!((1e6 * t / micros - 1.0).abs() < 1e-3 && (c.ohms(t) - pot).abs() < 1e-3 * (pot + 1e4));
        }
    }
}
