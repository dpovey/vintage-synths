//! The sound path of `hundred`, by formulas: every stage is one capacitor and one op-amp whose output follows its inputs, so nothing but the feedback joins them, and no matrix is needed. The parts
//! are those of `circuits/phasemx76/sound.txt`; the tests hold the formulas against the circuit solver with the same list, and that against ngspice. Volts here are from half the supply, where all
//! of it rests.
use crate::parts::Parts;
use std::f64::consts::PI;

const STAGES: usize = 10;
/// The stages with a light sensor, and those that the feedback goes round: into the third, out of the ninth.
const LIT: std::ops::Range<usize> = 2..8;
const INTO: usize = 2;
const FROM: usize = 8;
/// So often at most is the feedback tried. Once does while no op-amp comes to its end or leaves it.
const ROUNDS: usize = 40;
/// What follows the pedal, in ohms, as for the other pedals here.
const LOAD: f64 = 1e6;

/// An op-amp: how far it goes in a step for each volt between its inputs, and where its output stops.
#[derive(Clone, Copy)]
struct Chip { goes: f64, most: f64 }
/// Its output's volts, and half a step's way at the speed that it has.
#[derive(Clone, Copy, Default)]
struct Output { volts: f64, half: f64 }
impl Chip {
    /// One step on, with its inputs `gain * output - given` apart the wrong way round. Gives the output, and at which end it is: 0 for neither.
    #[inline(always)]
    fn goes(&self, o: &Output, given: f64, gain: f64) -> (f64, u32) {
        let free = (o.volts + o.half + self.goes * given) / (1.0 + self.goes * gain);
        (free.clamp(-self.most, self.most), (free > self.most) as u32 + 2 * (free < -self.most) as u32)
    }
    #[inline(always)]
    fn went(&self, o: &mut Output, to: f64, given: f64, gain: f64, end: u32) {
        *o = Output { volts: to, half: if end != 0 { 0.0 } else { self.goes * (given - gain * to) } };
    }
}

/// What a stage has: its capacitor as siemens over a step, and its resistors' siemens: to half the supply, and the two at the op-amp, which are alike.
#[derive(Clone, Copy)]
struct Stage { farads: f64, to_half: f64, beside: f64 }

/// A capacitor in series with resistors: the share of what is across them that comes out, and how far it charges in a step.
#[derive(Clone, Copy)]
struct Coupled { share: f64, charges: f64 }
impl Coupled {
    /// `series`: all the resistors, of which the sound comes out at `out`. `siemens`: the capacitor's over a step.
    fn new(series: f64, out: f64, siemens: f64) -> Self {
        let through = 1.0 / (series + 1.0 / siemens);
        Self { share: through * out, charges: 2.0 * through / siemens }
    }
    #[inline(always)]
    fn step(&self, held: &mut f64, volts: f64) -> f64 {
        let across = volts - *held;
        *held += self.charges * across;
        self.share * across
    }
}

/// One side's volts.
#[derive(Clone, Copy, Default)]
struct Side {
    /// At the capacitors of the input and of the output.
    input: f64,
    last: f64,
    /// Amperes that the capacitor beside the first op-amp still gives, and those of the stages.
    treble: f64,
    first: Output,
    held: [f64; STAGES],
    out: [Output; STAGES],
}

pub(super) struct Path {
    chip: Chip,
    input: Coupled,
    /// Of the first op-amp: siemens of the capacitor, of the resistor beside it, and of the one to half the supply.
    first: [f64; 3],
    stages: [Stage; STAGES],
    /// Siemens of a stage's way to half the supply now, as what of the sound gets to its op-amp: for those with a fixed resistor, and for those with a sensor.
    passes: [f64; STAGES],
    /// The same for each ampere that the capacitor holds.
    ohms: [f64; STAGES],
    /// What goes round, in siemens, now and with the contact closed.
    back: f64,
    closed: f64,
    mixer: Coupled,
    sides: [Side; 2],
    pub(super) missed: usize,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let list = Parts::read(include_str!("../../../../circuits/phasemx76/sound.txt"));
        let of = |name: &str| list.take(name).number();
        // a capacitor by the trapezoidal rule
        let held = |name: &str| 2.0 * of(name) * sample_rate;
        let names = [
            ("C3", "R14", "R4", "R5", ""), ("C4", "R15", "R6", "R7", ""), ("C5", "R16", "R8", "R9", "VR3a"), ("C6", "R17", "R10", "R11", "VR3b"), ("C13", "R38", "R31", "R30", "VR2a"),
            ("C12", "R37", "R29", "R28", "VR2b"), ("C11", "R36", "R27", "R26", "VR1a"), ("C10", "R35", "R25", "R24", "VR1b"), ("C9", "R34", "R23", "R22", ""), ("C8", "R33", "R21", "R20", ""),
        ];
        let stages = names.map(|(c, r, a, b, sensor)| {
            assert!(list.part(a).number() == list.part(b).number(), "{a} and {b} are alike");
            if !sensor.is_empty() { assert_eq!(list.take(sensor).value, "VTL5C3-2") }
            let beside = 1.0 / of(a);
            list.take(b);
            Stage { farads: held(c), to_half: 1.0 / of(r), beside }
        });
        let chips = ["IC4a", "IC5b", "IC6a", "IC6b", "IC5a", "IC4b", "IC3a", "IC2b", "IC1a", "IC2a", "IC3b"].map(|n| list.take(n));
        assert!(chips.iter().all(|c| c.value == chips[0].value));
        let [supply, half] = ["supply", "half-supply"].map(|n| list.supplies().iter().find(|s| s.0 == n).unwrap().1);
        let most = (half - chips[0].of_type("bottom")).min(supply - half - chips[0].of_type("top"));
        let (r2, r12, c1) = (of("R2"), of("R12"), held("C1"));
        list.take("SW2b");
        // the two to the mixer are alike, so it takes the mean of both volts
        let (a, b) = (of("R18"), of("R19"));
        assert!(a == b);
        // and what hangs on the output, which the drawing hasn't got
        let (c7, load) = (held("C7"), 1.0 / (1.0 / of("R32") + 1.0 / LOAD));
        let mut it = Self {
            chip: Chip { goes: PI * chips[0].of_type("hertz") / sample_rate, most },
            input: Coupled::new(r2 + r12, r12, c1),
            first: [held("C2"), 1.0 / of("R3"), 1.0 / of("R13")],
            stages, passes: [0.0; STAGES], ohms: [0.0; STAGES], back: 0.0, closed: 1.0 / of("R1"),
            mixer: Coupled::new(0.5 * a + load, load, c7), sides: Default::default(), missed: 0,
        };
        list.spent();
        it.stands(0..STAGES, 0.0);
        it
    }
    #[inline(always)]
    fn stands(&mut self, which: std::ops::Range<usize>, light: f64) {
        for i in which {
            let s = &self.stages[i];
            let ohms = 1.0 / (s.farads + s.to_half + light);
            (self.ohms[i], self.passes[i]) = (ohms, ohms * s.farads);
        }
    }
    /// Siemens of every sensor.
    #[inline]
    pub(super) fn light(&mut self, siemens: f64) {
        self.stands(LIT, siemens);
    }
    /// How far the contact for the feedback is closed, 0 to 1.
    pub(super) fn back(&mut self, share: f64) {
        self.back = share * self.closed;
    }
    /// The stages from `INTO` to `FROM` with so many volts coming round: what the last of them then gives, how much more it would for each volt more, and at which ends their op-amps are.
    #[inline(always)]
    fn round(&self, s: &Side, mut x: f64, back: f64) -> (f64, f64, u32) {
        let (mut slope, mut ends) = (0.0, 0);
        for i in INTO..=FROM {
            let r = self.chip.goes;
            let (given, gain, into) = self.at(i, s, x, back);
            let (y, end) = self.chip.goes(&s.out[i], given, gain);
            let own = 1.0 / (1.0 + r * gain);
            slope = if end != 0 { 0.0 } else if i == INTO { -r * into * own } else { slope * r * (self.passes[i] - 0.5) * own };
            (x, ends) = (y, ends << 2 | end);
        }
        (x, slope, ends)
    }
    /// What a stage's op-amp gets, how much its own output takes of that, and how much each volt that comes round does.
    #[inline(always)]
    fn at(&self, i: usize, s: &Side, x: f64, back: f64) -> (f64, f64, f64) {
        let plus = self.passes[i] * x - self.ohms[i] * s.held[i];
        if i != INTO { return (plus - 0.5 * x, 0.5, 0.0) }
        let (own, all) = (self.stages[i].beside, 2.0 * self.stages[i].beside + self.back);
        (plus - (own * x + self.back * back) / all, own / all, self.back / all)
    }
    /// Volts at the jack, left and right; and what comes out.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        let mut out = [0.0; 2];
        for (l, x) in volts.into_iter().enumerate() {
            let mut s = self.sides[l];
            let plus = self.input.step(&mut s.input, x);
            // the first op-amp: what its resistor and capacitor hold between its output and its input
            let [c, beside, below] = self.first;
            let sum = c + beside + below;
            let (share, held) = (below / sum, s.treble / sum);
            let (given, gain) = (plus + held, 1.0 - share);
            let (y, end) = self.chip.goes(&s.first, given, gain);
            self.chip.went(&mut s.first, y, given, gain, end);
            s.treble = 2.0 * c * (share * y + held) - s.treble;
            let first = y;

            let mut x = first;
            (x, _) = self.passed(0..INTO, &mut s, x, 0.0);
            let mut next = INTO;
            if self.back > 0.0 {
                let mut back = s.out[FROM].volts;
                for left in (0..ROUNDS).rev() {
                    let (got, slope, ends) = self.round(&s, x, back);
                    back += (got - back) / (1.0 - slope);
                    // between two ends all is straight lines: so this is the answer, if it has the op-amps where the lines were drawn
                    let mut then = s;
                    let (y, now) = self.passed(INTO..FROM + 1, &mut then, x, back);
                    if now == ends || left == 0 {
                        self.missed += (now != ends) as usize;
                        (s, x, next) = (then, y, FROM + 1);
                        break;
                    }
                }
            }
            (x, _) = self.passed(next..STAGES, &mut s, x, 0.0);

            out[l] = self.mixer.step(&mut s.last, 0.5 * (first + x));
            self.sides[l] = s;
        }
        out
    }
    /// Some stages a step on: what the last of them gives, and at which ends their op-amps are, as `round` has it.
    #[inline(always)]
    fn passed(&self, which: std::ops::Range<usize>, s: &mut Side, mut x: f64, back: f64) -> (f64, u32) {
        let mut ends = 0;
        for i in which {
            let (given, gain, _) = self.at(i, s, x, back);
            let (y, end) = self.chip.goes(&s.out[i], given, gain);
            self.chip.went(&mut s.out[i], y, given, gain, end);
            let across = (1.0 - self.passes[i]) * x + self.ohms[i] * s.held[i];
            s.held[i] = 2.0 * self.stages[i].farads * across - s.held[i];
            (x, ends) = (y, ends << 2 | end);
        }
        (x, ends)
    }
    /// How far the op-amp that is furthest out is on its way to its end, which is at 1.
    #[cfg(test)]
    pub(super) fn furthest(&self) -> f64 {
        let s = &self.sides[0];
        s.out.iter().chain([&s.first]).fold(0.0f64, |m, o| m.max(o.volts.abs())) / self.chip.most
    }
    /// All capacitors empty, as it rests.
    pub(super) fn clear(&mut self) {
        self.sides = Default::default();
    }
}
