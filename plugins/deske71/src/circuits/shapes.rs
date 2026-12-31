//! The oscillators' wave shapers from their parts (32/06): what makes a triangle of the ramp, and then a sine of the triangle in oscillators 1 to 6.
//!
//! Both fold with one transistor: it turns the ramp over until it has no volts left, and from there on its collector goes along with its base. The voltage from SHAPE
//! moves where that is. Nothing here remembers anything from one sample to the next but two
//! large capacitors, which hold a steady voltage from some 10 Hz on. So the circuits are solved once, by a test, for every place of the knob and height of the
//! ramp, and `shapes_table.rs` keeps the answer.

pub use super::shapes_table::{SINE, TRIANGLE};
use super::corner;
use std::f32::consts::PI;
use synth_dsp::folded::SineRamp;

/// Oscillators 1 to 6: the sine and the ramp.
#[derive(Clone)]
pub struct Sine {
    wave: SineRamp,
    top: f32,
}
impl Sine {
    /// C52 takes a little of the sine's top: 4.7 nF behind 2.7 k, with 18 k back to SHAPE and the next board's 7.9 k.
    const TOP_HZ: f32 = corner(1810.0, 4.7e-9);
    pub fn new(phase: f32) -> Self {
        Self { wave: SineRamp::new(&SINE, phase), top: 0.0 }
    }
    /// How far C52 comes in half a sample, by the trapezoidal rule, for `next`.
    pub fn top(sr: f32) -> f32 {
        let g = (PI * Self::TOP_HZ / sr).tan();
        g / (1.0 + g)
    }
    /// `top`: see there; the others as in `SineRamp`.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, pull: f32, top: f32) -> [f32; 2] {
        let [sine, ramp] = self.wave.next(dt, shape, pull);
        let half = (sine - self.top) * top;
        let y = self.top + half;
        self.top = y + half;
        [y, ramp]
    }
}

#[cfg(test)]
mod tests {
    use synth_dsp::{
        circuit::{Circuit, GROUND, Node},
        folded::{KNOBS, POINTS, REACH},
        solver::{In, Out},
        steps::Steps,
    };

    const SUPPLY: f64 = 12.0;
    /// Where the ramp turns round, from the hysteretic switch solved with its parts.
    const RAMP: (f64, f64) = (0.6, 6.62);
    const SATURATION: f64 = 1e-14;
    const VT: f64 = 0.02585;
    const GAIN: f64 = 200.0;
    const REVERSE: f64 = 2.0;
    /// The select-on-test resistors, from the sine's SHAPE pin to +12 V and from the triangle's to -12 V: the usual values that make the waves most even with
    /// the knob in the middle.
    const SINE_EVEN: f64 = 22e3;
    const TRIANGLE_EVEN: f64 = 18e3;

    /// What either output drives: a trimmer of 10 k on the log modulator (32/15), half way, and what hangs on its wiper.
    const LOAD: f64 = 7.9e3;
    /// The diodes that round the sine, and the one behind the ramp: usual small silicon ones.
    fn diode(c: &mut Circuit, a: Node, k: Node) { c.diode(a, k, 2e-9, 1.8 * VT); }
    /// A knob of 10 k between the supplies.
    fn knob(c: &mut Circuit, plus: Node, minus: Node, wiper: Node, shape: f64) {
        let share = 0.5 * (shape + 1.0);
        c.resistor(plus, wiper, 10e3 * (1.0 - share) + 1.0);
        c.resistor(minus, wiper, 10e3 * share + 1.0);
    }
    fn npn(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.npn(base, collector, emitter, SATURATION, GAIN, REVERSE); }
    fn pnp(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.pnp(base, collector, emitter, SATURATION, GAIN, REVERSE); }

    /// Sheet 2. Inputs: ramp, supplies, and the volts of the two capacitors of 50 uF. Outputs: the sine, and what flows into either capacitor.
    fn sine(shape: f64) -> Steps<1> {
        let mut c = Circuit::default();
        let (ramp, plus, minus, c54, c53) = (c.source(), c.source(), c.source(), c.source(), c.source());
        let mut n = || c.node();
        let [w, b69, e69, c69, s, e70, b71, b72, o, x1, x2, x3, out] = [(); 13].map(|_| n());
        knob(&mut c, plus, minus, w, shape);
        c.resistor(plus, w, SINE_EVEN);
        diode(&mut c, ramp, b69);
        c.resistor(b69, minus, 4.7e3);
        c.resistor(plus, c54, 3.3e3);
        c.resistor(c54, e69, 9.1e3);
        pnp(&mut c, b69, c69, e69);
        c.resistor(c69, c53, 22e3);
        c.resistor(c53, minus, 15e3);
        // the amplifier with the diodes across it
        c.resistor(c69, s, 15e3);
        c.resistor(s, minus, 82e3);
        c.resistor(w, s, 68e3);
        npn(&mut c, s, plus, e70);
        npn(&mut c, b71, b72, e70);
        c.resistor(b71, GROUND, 10e3);
        c.resistor(e70, minus, 5.6e3);
        c.resistor(plus, b72, 1e3);
        pnp(&mut c, b72, o, plus);
        c.resistor(o, minus, 2.7e3);
        c.resistor(o, s, 33e3);
        for (a, k) in [(o, x1), (x1, x2), (x2, x3), (x3, s)] { for (a, k) in [(a, k), (k, a)] { diode(&mut c, a, k) } }
        c.resistor(o, x2, 68e3);
        // C62: too fast to be heard, but it steadies the amplifier's loop, here as there
        c.capacitor(o, s, 100e-12);
        // the diodes alone don't hold these
        for x in [x1, x3] { c.resistor(x, GROUND, 1e9) }
        c.resistor(o, out, 2.7e3);
        c.resistor(out, w, 18e3);
        c.resistor(out, GROUND, LOAD);
        Steps::new(&c, &[ramp, plus, minus, c54, c53].map(In::Volts), &[Out::Volts(out, GROUND), Out::Amps(c54), Out::Amps(c53)], 300e3).expect("every node is held")
    }
    /// Sheet 1.
    fn triangle(shape: f64) -> Steps<1> {
        let mut c = Circuit::default();
        let (ramp, plus, minus) = (c.source(), c.source(), c.source());
        let mut n = || c.node();
        let [w, sh, e86, c86, c87, e87, b85, e85, y, out] = [(); 10].map(|_| n());
        knob(&mut c, plus, minus, w, shape);
        c.resistor(minus, w, TRIANGLE_EVEN);
        c.resistor(w, sh, 1e3);
        c.resistor(sh, GROUND, 2.7e3);
        c.resistor(plus, e86, 18e3);
        pnp(&mut c, ramp, c86, e86);
        c.resistor(c86, sh, 22e3);
        c.resistor(c86, minus, 82e3);
        c.resistor(plus, c87, 470.0);
        npn(&mut c, c86, c87, e87);
        c.resistor(e87, minus, 2.7e3);
        // what holds its middle where it was
        c.resistor(e87, out, 2.2e3);
        c.resistor(plus, b85, 10e3);
        c.resistor(b85, sh, 100e3);
        pnp(&mut c, b85, out, e85);
        c.resistor(plus, e85, 680.0);
        c.diode(plus, y, 1e-6, VT);
        c.resistor(y, e85, 470.0);
        c.resistor(out, minus, 6.8e3);
        c.resistor(out, GROUND, LOAD);
        Steps::new(&c, &[ramp, plus, minus].map(In::Volts), &[Out::Volts(out, GROUND)], 1e3).expect("every node is held")
    }

    /// Heights are solved this finely, and from this far below the ramp's start.
    const FINE: usize = 512;
    const BELOW: usize = 154;
    const ABOVE: usize = (FINE as f32 * REACH) as usize;
    /// Switches on, a little at a time: from nothing at once it doesn't always find the first answer.
    fn start(steps: &mut Steps<1>, volts: &[f64]) {
        for k in 1..=200 {
            for (i, x) in volts.iter().enumerate() { steps.input(i, 0, x * k as f64 / 200.0) }
            steps.process();
        }
    }
    /// Volts at each height from `-BELOW` to `ABOVE`.
    fn swept(steps: &mut Steps<1>, outs: usize) -> Vec<[f64; 3]> {
        let mut at = |h: i64| {
            steps.input(0, 0, RAMP.0 + (RAMP.1 - RAMP.0) * h as f64 / FINE as f64);
            let missed = steps.missed;
            for _ in 0..8 { steps.process() }
            assert!(steps.missed == missed, "height {h}");
            std::array::from_fn(|i| if i < outs { steps.output(i)[0] } else { 0.0 })
        };
        for h in (-(BELOW as i64)..0).rev() { at(h); }
        (-(BELOW as i64)..=ABOVE as i64).map(at).collect()
    }
    fn sine_volts(shape: f64) -> Vec<f64> {
        let mut steps = sine(shape);
        start(&mut steps, &[RAMP.0, SUPPLY, -SUPPLY, 10.5, -3.0]);
        // the capacitors rest where as much flows in as out, over a cycle
        let mut rest = [10.5, -3.0];
        loop {
            for i in 0..2 { steps.input(3 + i, 0, rest[i]) }
            let y = swept(&mut steps, 3);
            // a source delivers what the capacitor would have to
            let mean: [f64; 2] = std::array::from_fn(|i| y[BELOW..BELOW + FINE].iter().map(|y| y[1 + i]).sum::<f64>() / FINE as f64);
            let ohms = [1.0 / (1.0 / 9.1e3 + 1.0 / 3.3e3), 1.0 / (1.0 / 22e3 + 1.0 / 15e3)];
            for i in 0..2 { rest[i] -= 0.8 * mean[i] * ohms[i] }
            if mean.iter().zip(ohms).all(|(a, r)| (a * r).abs() < 1e-4) { return y.into_iter().map(|y| y[0]).collect() }
        }
    }
    fn triangle_volts(shape: f64) -> Vec<f64> {
        let mut steps = triangle(shape);
        start(&mut steps, &[RAMP.0, SUPPLY, -SUPPLY]);
        swept(&mut steps, 1).into_iter().map(|y| y[0]).collect()
    }
    /// Heights next to the fold that are left out, where the transistor runs out of volts little by little: a hundredth of the ramp. The table folds at once.
    const SOFT: usize = 6;
    /// A line through what is solved on one side of the fold, bent as that is, on past the fold.
    fn beyond(y: &[f64], from: usize, back: i64, at: f64) -> f64 {
        const APART: i64 = 10;
        let p: [f64; 4] = std::array::from_fn(|i| y[(from as i64 + back * APART * i as i64) as usize]);
        // Newton's cubic, and no further by it than as far again; then straight on
        let cubic = |x: f64| p[0] + x * (p[0] - p[1]) + x * (x + 1.0) / 2.0 * (p[0] - 2.0 * p[1] + p[2]) + x * (x + 1.0) * (x + 2.0) / 6.0 * (p[0] - 3.0 * p[1] + 3.0 * p[2] - p[3]);
        let (x, far) = ((at - from as f64) / (-back * APART) as f64, 3.0);
        if x <= far { cubic(x) } else { cubic(far) + (x - far) * (cubic(far) - cubic(far - 0.1)) / 0.1 }
    }
    /// Where it folds, as a place in `y`, and both sides over the table's heights.
    fn folded(name: &str, y: &[f64]) -> (f64, [[f64; POINTS]; 2]) {
        // SHAPE doesn't move the sine's fold, but its diodes can bend it more sharply elsewhere
        let near = if name == "SINE" { BELOW + FINE * 2 / 5..BELOW + FINE * 3 / 5 } else { BELOW - 20..BELOW + FINE + 20 };
        let bend = |i: usize| (y[i + 1] - 2.0 * y[i] + y[i - 1]).abs();
        let sharp = near.max_by(|a, b| bend(*a).total_cmp(&bend(*b))).unwrap();
        let (low, high) = (sharp - SOFT, sharp + SOFT);
        let gap = |x: f64| beyond(y, low, -1, x) - beyond(y, high, 1, x);
        // both lines cross close by
        let (mut a, mut b) = (sharp as f64 - 30.0, sharp as f64 + 30.0);
        assert!(gap(a) * gap(b) < 0.0, "{name}: they don't cross round {sharp}");
        for _ in 0..50 { let m = 0.5 * (a + b); if gap(a) * gap(m) <= 0.0 { b = m } else { a = m } }
        let side = |right: bool| std::array::from_fn(|i| {
            let x = BELOW as f64 + REACH as f64 * i as f64 / (POINTS - 1) as f64 * FINE as f64;
            let whole = (x as usize).min(y.len() - 2);
            let there = y[whole] + (y[whole + 1] - y[whole]) * (x - whole as f64);
            match right {
                false => if x <= low as f64 { there } else { beyond(y, low, -1, x) },
                true => if x >= high as f64 { there } else { beyond(y, high, 1, x) },
            }
        });
        (0.5 * (a + b), [side(false), side(true)])
    }
    fn place(i: usize) -> f64 { 2.0 * i as f64 / (KNOBS - 1) as f64 - 1.0 }
    fn cycle(y: &[f64]) -> &[f64] { &y[BELOW..BELOW + FINE] }
    fn ends(y: &[f64]) -> (f64, f64) { cycle(y).iter().fold((9.0, -9.0), |(a, b), y| (y.min(a), y.max(b))) }
    /// Each wave in volts, less this, over that: with the knob in the middle, the sine's first harmonic and half the triangle's height are 1 and neither has
    /// a steady voltage, as if a trimmer took it away. Elsewhere on the knob one comes back.
    fn scaled() -> [(&'static str, Vec<(Vec<f64>, f64, f64)>); 2] {
        let sines: Vec<Vec<f64>> = (0..KNOBS).map(|i| sine_volts(place(i))).collect();
        let y = cycle(&sines[KNOBS / 2]);
        let (mean, first) = (y.iter().sum::<f64>() / FINE as f64, 2.0 / FINE as f64 * y.iter().enumerate().map(|(i, y)| y * (std::f64::consts::TAU * i as f64 / FINE as f64).cos()).sum::<f64>());
        let triangles: Vec<Vec<f64>> = (0..KNOBS).map(|i| triangle_volts(place(i))).collect();
        let (low, high) = ends(&triangles[KNOBS / 2]);
        [("SINE", sines.into_iter().map(|y| (y, mean, first.abs())).collect()), ("TRIANGLE", triangles.into_iter().map(|y| (y, 0.5 * (low + high), 0.5 * (high - low))).collect())]
    }
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_table_is_the_circuit() {
        let mut text = String::from("//! Made by `the_table_is_the_circuit` in `shapes.rs`: change that instead.\nuse synth_dsp::folded::Table;\n");
        for (name, waves) in scaled() {
            text += &format!("\n#[rustfmt::skip]\npub static {name}: Table = [\n");
            for (y, less, over) in waves {
                let (fold, sides) = folded(name, &y);
                let list = |y: &[f64; POINTS]| y.iter().map(|y| format!("{:.5}", (y - less) / over)).collect::<Vec<_>>().join(", ");
                text += &format!("    ({:.5}, [{}],\n        [{}]),\n", (fold - BELOW as f64) / FINE as f64, list(&sides[0]), list(&sides[1]));
            }
            text += "];\n";
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/shapes_table.rs");
        if std::env::var_os("WRITE").is_some() { return std::fs::write(path, text).unwrap() }
        // another computer's last digit may differ
        let numbers = |s: &str| s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|s| s.parse::<f64>().ok()).collect::<Vec<_>>();
        let (new, old) = (numbers(&text), numbers(&std::fs::read_to_string(path).unwrap()));
        assert!(new.len() == old.len() && new.iter().zip(&old).all(|(a, b)| (a - b).abs() < 5e-5), "run this test with WRITE=1");
    }
}
