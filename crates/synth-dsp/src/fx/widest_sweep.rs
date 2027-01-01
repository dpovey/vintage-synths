//! What moves the clock of `widest`: a slow triangle, a knob's steady volts, the pot between the two, and a transistor that stands in the way of the clock's own capacitor. By formulas: the two op-amps
//! of the triangle with their ends, and the clock by a table that `scripts/ada_circuit.py clock` makes in ngspice. The parts are in `circuits/flangean79/sweep.txt`.
use crate::parts::Parts;
use std::sync::LazyLock;

/// Kilohertz at the clock's test point, from `FROM` volts at the transistor's gate, `EVERY` volts apart.
const TURNS: [f32; 93] = [
    3258., 3215., 3171., 3125., 3079., 3031., 2981., 2930., 2878., 2823., 2766., 2707., 2646., 2582., 2515., 2444.,
    2370., 2291., 2207., 2117., 2020., 1916., 1801., 1676., 1538., 1385., 1214., 1024., 814.7, 595.3, 405.3, 294.1,
    231.6, 191.6, 163.7, 143.2, 127.4, 114.9, 104.9, 96.47, 89.32, 83.47, 78.15, 73.66, 69.63, 66.16, 63., 60.18,
    57.65, 55.31, 53.19, 51.26, 49.48, 47.82, 46.32, 44.92, 43.59, 42.35, 41.23, 40.14, 39.13, 38.18, 37.29, 36.45,
    35.64, 34.9, 34.18, 33.51, 32.84, 32.24, 31.64, 31.07, 30.53, 29.99, 29.49, 29.02, 28.55, 28.07, 27.63, 27.2,
    26.78, 26.36, 25.97, 25.59, 25.23, 24.84, 24.48, 24.08, 23.68, 23.31, 23.08, 22.36, 21.86,
];
const FROM: f64 = 1.0;
const EVERY: f64 = 0.125;
/// Turns a second of the clock. Between two of the table a curve through their neighbours too, in what a turn takes, by its logarithm.
pub(super) fn clock(volts: f64) -> f64 {
    static LOGS: LazyLock<[f64; 93]> = LazyLock::new(|| TURNS.map(|k| (k as f64 * 1e3).ln()));
    let at = ((volts - FROM) / EVERY).clamp(0.0, TURNS.len() as f64 - 1.0);
    let i = (at as usize).clamp(1, TURNS.len() - 3);
    let (t, [a, b, c, d]) = (at - i as f64, [0, 1, 2, 3].map(|k| LOGS[i + k - 1]));
    (b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))).exp()
}

/// The values, with what of the circuit never moves worked out.
#[derive(Clone, Copy)]
struct Values {
    /// The comparator's two ends, and half the supply, round which the triangle's own op-amp turns.
    ends: [f64; 2],
    half: f64,
    /// Ohms of its output, which SPEED loads.
    output: f64,
    /// At the comparator's input: volts of the divider with its trimmer, and hertz times tau of its ohms with the capacitor to the output.
    turns: f64,
    follows: f64,
    /// The share of the comparator's output in its other input, and the triangle's.
    share: [f64; 2],
    /// SPEED's pot, the resistor before it, and the two capacitors as one.
    speed: [f64; 2],
    farads: f64,
    /// Of MANUAL: its pot, volts across it, volts that it is held against, and the two resistors of its op-amp.
    manual: [f64; 5],
    /// RANGE's pot; then ohms in, ohms back and volts of the op-amp that drives the transistor, its ends, and how quickly it follows.
    range: f64,
    control: [f64; 3],
    stops: [f64; 2],
    eases: f64,
}
impl Values {
    fn read() -> Self {
        let list = Parts::read(include_str!("../../../../circuits/flangean79/sweep.txt"));
        let of = |name: &str| list.take(name).number();
        // a trimmer's ohms below its wiper and above it
        let trimmed = |name: &str| { let p = list.take(name); let at = p.at.unwrap(); [p.number() * at, p.number() * (1.0 - at)] };
        let supply = list.supplies()[0].1;
        assert!(list.supplies().iter().all(|s| s.1 == supply));
        // they hold the supplies still, and a pedal in place of MANUAL would go to R50
        for steady in ["R55", "C22", "R62", "C26", "C27", "R50"] { list.take(steady); }
        let stops = |name: &str| { let p = list.take(name); [p.of_type("bottom"), supply - p.of_type("top")] };
        let t3 = trimmed("T3");
        let (low, high) = (of("R57") + t3[0], of("R56") + t3[1]);
        let (r58, r59) = (of("R58"), of("R59"));
        let (c24, c25) = (of("C24"), of("C25"));
        let (r47, r61) = (of("R47"), of("R61"));
        let (r48, r49, r51, r52) = (of("R48"), of("R49"), of("R51"), of("R52"));
        let (r63, r64, t4) = (of("R63"), of("R64"), trimmed("T4"));
        let [p3, p4, p5] = [("P3", "B"), ("P4", "B"), ("P5", "C falls")].map(|(n, taper)| { let p = list.take(n); assert_eq!(p.taper(), taper); p.number() });
        let t5 = { let p = list.take("T5"); p.number() * p.at.unwrap() };
        let five = supply * r49 / (r48 + r49);
        let (back, farads) = (of("R66"), of("C28"));
        let (ends, output) = (stops("IC4A"), list.part("IC4A").of_type("output"));
        for near_half in ["IC4B", "IC2A", "IC3D"] { list.take(near_half); }
        // the clock itself is in the table, which has these parts' values: the test `the_table_is_of_these_parts` holds them to it. R67 only loads an op-amp
        for clock in ["IC5", "IC6", "R67", "R68", "R69", "C29"] { list.take(clock); }
        let it = Self {
            ends, half: supply * r47 / (r47 + r61), output,
            turns: supply * low / (low + high), follows: (low + high) / (low * high * of("C23")),
            share: [r59 / (r58 + r59), r58 / (r58 + r59)],
            speed: [p5, of("R60")], farads: c24 * c25 / (c24 + c25),
            manual: [p3, five, five * r52 / (r51 + r52), of("R53"), of("R54")],
            range: p4, control: [of("R65") + t5, back, supply * (r64 + t4[0]) / (r63 + r64 + t4[0] + t4[1])], stops: stops("IC3C"), eases: 1.0 / (back * farads),
        };
        list.spent();
        it
    }
    /// Volts that MANUAL gives: 0 slow, 1 fast.
    fn manual(&self, up: f64) -> f64 {
        let [pot, across, level, into, back] = self.manual;
        level + (level - across * (1.0 - up)) * back / (into + pot * up * (1.0 - up))
    }
}

#[derive(Clone)]
pub(super) struct Sweep {
    values: Values,
    /// Of a host's sample, and into how many parts it is cut for the comparator, which takes a third of a millisecond to turn over.
    seconds: f64,
    parts: usize,
    /// The triangle, and what the comparator's capacitor holds: its output over its input.
    triangle: f64,
    held: f64,
    /// Volts at the transistor's gate, once they are known.
    control: Option<f64>,
}
impl Sweep {
    pub(super) fn new(sample_rate: f64) -> Self {
        let values = Values::read();
        // so that the table is made here, and not while it plays
        clock(FROM);
        Self { values, seconds: 1.0 / sample_rate, parts: (40e3 / sample_rate).ceil() as usize, triangle: values.half, held: values.ends[1] - values.turns, control: None }
    }
    /// SPEED's ohms for so many turns a second. Twice a turn the comparator takes some milliseconds to go over, as its capacitor holds it back.
    fn ohms(&self, hertz: f64) -> f64 {
        let v = &self.values;
        let over = 0.0099 * (1.0 / hertz).powf(0.13);
        // the triangle's height, and how fast it goes for each siemens
        let height = (v.ends[1] - v.ends[0]) * v.share[0] / v.share[1];
        let slow = height * v.farads * (1.0 / (v.ends[1] - v.half) + 1.0 / (v.half - v.ends[0]));
        ((1.0 / hertz - over) / slow - v.speed[1]).clamp(0.0, v.speed[0])
    }
    /// One sample on, in turns a second of the clock. `range`: 0 for MANUAL alone, 1 for the triangle alone.
    #[inline]
    pub(super) fn step(&mut self, hertz: f64, manual: f64, range: f64) -> f64 {
        let ohms = self.ohms(hertz);
        self.step_at(ohms, manual, range)
    }
    #[inline]
    pub(super) fn step_at(&mut self, ohms: f64, manual: f64, range: f64) -> f64 {
        let v = self.values;
        // between its ends the comparator holds its two inputs together
        let [own, other] = v.share;
        let seconds = self.seconds / self.parts as f64;
        let (follows, rises) = (1.0 - (-v.follows * seconds).exp(), seconds / (v.speed[1] + ohms) / v.farads);
        let loaded = v.output / (v.speed[1] + ohms);
        let [bottom, top] = v.ends.map(|e| (e + loaded * v.half) / (1.0 + loaded));
        for _ in 0..self.parts {
            let output = (self.triangle + (1.0 + own / other) * self.held).clamp(bottom, top);
            self.held += follows * (output - self.held - v.turns);
            self.triangle -= (output - v.half) * rises;
        }
        clock(self.volts(self.triangle, manual, range))
    }
    /// One sample on at the transistor that the clock charges through: volts at its gate.
    #[inline]
    pub(super) fn volts(&mut self, triangle: f64, manual: f64, range: f64) -> f64 {
        let v = self.values;
        let [into, back, level] = v.control;
        let open = range * triangle + (1.0 - range) * v.manual(manual);
        let to = level - (open - level) * back / (into + v.range * range * (1.0 - range));
        let control = self.control.get_or_insert(to);
        *control += (to - *control) * (1.0 - (-v.eases * self.seconds).exp());
        control.clamp(v.stops[0], v.stops[1])
    }
    /// As a new one.
    pub(super) fn clear(&mut self) {
        (self.triangle, self.held, self.control) = (self.values.half, self.values.ends[1] - self.values.turns, None);
    }
    #[cfg(test)]
    pub(super) fn triangle(&self) -> f64 { self.triangle }
}
