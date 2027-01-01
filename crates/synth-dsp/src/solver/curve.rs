//! What bending parts do.

use super::PATIENT;

/// What a part's current is of the voltage that controls it.
#[derive(Clone, Copy, Debug)]
pub enum Curve {
    /// Two transistors that share a current: tanh. In volts for each unit of it.
    Pair(f64),
    /// exp - 1, in volts for each factor e.
    Diode(f64),
    /// `Pair`, as twice its mean over the step that ends at this voltage, and the ohms its own current goes through on its way to it: see `Circuit::switched`.
    /// Only `Steps` has it.
    Mean(f64, f64),
    /// One end of a field-effect transistor's channel, for a voltage of this much more than what is there: nothing below 0, and from there its square.
    Square(f64),
    /// Nothing until 2 % before these volts, and there the whole: see `Circuit::limited`. No exponential, which an op-amp's gain makes hard to solve.
    Limit(f64),
    /// A valve: opens softly over so many volts, this many before 0, and from there grows by this power.
    Valve(f64, f64, f64),
    /// A straight line: a resistor whose siemens are the part's `size`.
    Swept,
}
/// How much of its volts a `Limit` takes to stop.
const SOFT: f64 = 0.02;

impl Curve {
    /// The current for a size of 1, and its slope.
    #[inline]
    pub(crate) fn at(self, v: f64) -> (f64, f64) {
        self.since(v, v, 1.0)
    }
    /// The same where the voltage was at `was` a step ago, for a part of this size.
    #[inline]
    pub(crate) fn since(self, was: f64, v: f64, size: f64) -> (f64, f64) {
        match self {
            Self::Mean(volts, ohms) => {
                // what drives it goes from one end to the other in a straight line, and is this much of the current ahead of what is there
                let (u, far, ahead) = (v / volts, (v - was) / volts, ohms * size / volts);
                if far.abs() < 0.02 {
                    let t = (u - 0.5 * far).tanh();
                    // the middle, and what the bends add to it
                    let s = 1.0 - t * t;
                    let bent = t * s * (1.0 + 2.0 * ahead * s / (1.0 + ahead * s));
                    return (2.0 * (t - bent * far * far / 12.0), (s - bent * far / 3.0) / volts);
                }
                let (t, before) = (u.tanh(), (was / volts).tanh());
                let far = far + ahead * (t - before);
                let mean = (ln_cosh(u) - ln_cosh(was / volts) + 0.5 * ahead * (t * t - before * before)) / far;
                (2.0 * mean, 2.0 * (t - mean) * (1.0 + ahead * (1.0 - t * t)) / (far * volts))
            }
            Self::Square(more) => { let w = (v + more).max(0.0); (w * w, 2.0 * w) }
            Self::Limit(volts) => { let w = (1.0 + (v / volts - 1.0) / SOFT).max(0.0); (w * w, 2.0 * w / (SOFT * volts)) }
            Self::Valve(volts, early, power) => {
                // ln(1 + e^u) and its slope; far below it is e^u, and nothing at all has no logarithm
                let u = ((v + early) / volts).clamp(-200.0, f64::INFINITY);
                let e = (-u.abs()).exp();
                let (ln, open) = (u.max(0.0) + e.ln_1p(), if u > 0.0 { 1.0 } else { e } / (1.0 + e));
                let w = volts * ln;
                let y = if power == 2.0 { w * w } else { w.powf(power) };
                (y, power * y / w * open)
            }
            Self::Pair(volts) => { let t = (v / volts).tanh(); (t, (1.0 - t * t) / volts) }
            Self::Diode(volts) => { let e = (v / volts).min(80.0).exp(); (e - 1.0, e / volts) }
            Self::Swept => (v, 1.0),
        }
    }
    /// Where to look next, if the straight line through `from` says `to`: not always so far.
    #[inline]
    pub(crate) fn step(self, from: f64, to: f64, round: usize) -> f64 {
        match self {
            // it is held by then, and knows the way, but not how far the line is good: further where the curve is flat
            Self::Pair(volts) if round > PATIENT => {
                // or it could go from one side to the other and back for ever
                let shorter = 1 + (round - PATIENT) / 16;
                let far = (2.0 * volts + from.abs()) / shorter as f64;
                from + (to - from).clamp(-far, far)
            }
            // from one flat end it can't tell how far the other is, so it stops at the steepest place
            Self::Pair(volts) if from * to < 0.0 && (to - from).abs() > volts => 0.0,
            // up a steep exponential by the logarithm of the step
            Self::Diode(volts) if to > from && to > 5.0 * volts && to - from > 2.0 * volts => {
                if from > 0.0 { from + volts * ((to - from) / volts).ln_1p() } else { volts * (to / volts).ln_1p() }
            }
            // shut, it can't tell how steep it gets, so it goes to where it opens first
            Self::Valve(volts, early, _) if from < -early - 2.0 * volts && to > -early => -early,
            // nothing drives it further, and coming back from afar is slow
            Self::Limit(volts) if from < volts && to > volts => volts,
            // it hardly bends, but from one side to the other says little
            Self::Mean(volts, _) if round > PATIENT => { let far = 4.0 * volts + from.abs(); from + (to - from).clamp(-far, far) }
            _ => to,
        }
    }
    /// When `step` surely goes the whole way: if it is no further than the first, or not up to more than the second.
    pub(crate) fn plain(self) -> [f64; 2] {
        match self { Self::Diode(volts) => [2.0 * volts, 5.0 * volts], Self::Square(_) | Self::Swept => [f64::INFINITY; 2], _ => [f64::NEG_INFINITY; 2] }
    }
    /// How far a part may go in a sample and be expected to go on.
    #[inline]
    pub(crate) fn reach(self) -> f64 {
        match self { Self::Pair(volts) | Self::Mean(volts, _) | Self::Diode(volts) => 0.5 * volts, Self::Square(_) => 0.1, Self::Limit(_) => 0.1, Self::Valve(volts, ..) => 0.5 * volts, Self::Swept => 0.0 }
    }
    /// How far two answers may differ and still be the same. What is left at the part is about the square of it, and more where a loop amplifies it.
    #[inline]
    pub(crate) fn near(self) -> f64 {
        match self { Self::Pair(volts) | Self::Mean(volts, _) | Self::Diode(volts) => 5e-4 * volts, Self::Square(_) | Self::Limit(_) => 2e-4, Self::Valve(volts, ..) => 5e-4 * volts, Self::Swept => f64::INFINITY }
    }
    /// What its voltages are measured in.
    pub(crate) fn volts(self) -> f64 {
        match self { Self::Pair(volts) | Self::Mean(volts, _) | Self::Diode(volts) => volts, Self::Square(_) | Self::Limit(_) => 1.0, Self::Valve(volts, ..) => volts, Self::Swept => 0.0 }
    }
    /// The steepest slope to expect, for its size: a pair's in the middle, a diode's with 10 mA.
    pub(crate) fn steep(self, size: f64) -> f64 {
        match self { Self::Pair(volts) | Self::Mean(volts, _) => size.abs().max(1e-6) / volts, Self::Square(more) => 2.0 * size * more.abs().max(1.0), Self::Diode(volts) => 0.01 / volts, Self::Limit(volts) => 2.0 * size / (SOFT * volts), Self::Valve(..) => 3.0 * size, Self::Swept => size }
    }
    /// What its voltage is multiplied by, and kept between, before `at_power` wants e to that; all 0 if it wants none.
    pub(crate) fn power(self) -> [f64; 3] {
        match self { Self::Pair(volts) => [2.0 / volts, -40.0, 40.0], Self::Diode(volts) => [1.0 / volts, -700.0, 80.0], _ => [0.0; 3] }
    }
    /// `at`, given e to its `power`: that takes most of the time, and `exp` does it for several parts at once.
    #[inline]
    pub(crate) fn at_power(self, v: f64, e: f64) -> (f64, f64) {
        match self {
            Self::Pair(volts) => { let t = (e - 1.0) / (e + 1.0); (t, (1.0 - t * t) * (1.0 / volts)) }
            Self::Diode(volts) => (e - 1.0, e * (1.0 / volts)),
            _ => self.at(v),
        }
    }
}

fn ln_cosh(u: f64) -> f64 {
    let far = u.abs();
    far + (-2.0 * far).exp().ln_1p() - std::f64::consts::LN_2
}

/// a + b * c, rounded once where the processor does that at once: always on ARM, and elsewhere only some can.
#[inline(always)]
pub(crate) fn plus(a: f64, b: f64, c: f64) -> f64 {
    if cfg!(target_arch = "aarch64") { b.mul_add(c, a) } else { a + b * c }
}

/// e to each of these, within -700 to 700, to about 1 in 10^15. Plain sums, so that the compiler can do several at once.
#[inline]
pub(crate) fn exp<const N: usize>(x: [f64; N]) -> [f64; N] {
    // so large that what is left of a sum with it is a whole number, in its lowest bits
    const WHOLE: f64 = 6755399441055744.0;
    // each sum for all of them before the next, or the compiler does them one by one
    let n: [f64; N] = std::array::from_fn(|l| x[l] * std::f64::consts::LOG2_E + WHOLE);
    let two: [f64; N] = std::array::from_fn(|l| f64::from_bits((n[l].to_bits() << 52).wrapping_add(1.0f64.to_bits())));
    // ln 2 in two pieces, of which the first times n is exact
    let r: [f64; N] = std::array::from_fn(|l| { let n = n[l] - WHOLE; x[l] - n * 0.693147180369123816490 - n * 1.90821492927058770002e-10 });
    // 1 + r + r^2 / 2 + ... + r^13 / 13!, in pairs, then pairs of those and so on: a chain of 13 sums would each wait for the one before
    let of = |a: [f64; N], b: [f64; N], by: [f64; N]| -> [f64; N] { std::array::from_fn(|l| plus(a[l], b[l], by[l])) };
    let pair = |a: f64, b: f64| -> [f64; N] { std::array::from_fn(|l| plus(1.0 / a, 1.0 / b, r[l])) };
    let r2: [f64; N] = std::array::from_fn(|l| r[l] * r[l]);
    let r4: [f64; N] = std::array::from_fn(|l| r2[l] * r2[l]);
    let r8: [f64; N] = std::array::from_fn(|l| r4[l] * r4[l]);
    let low = of(of(pair(1.0, 1.0), pair(2.0, 6.0), r2), of(pair(24.0, 120.0), pair(720.0, 5040.0), r2), r4);
    let high = of(of(pair(40320.0, 362880.0), pair(3628800.0, 39916800.0), r2), pair(479001600.0, 6227020800.0), r4);
    let y = of(low, high, r8);
    std::array::from_fn(|l| y[l] * two[l])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against its sum in small pieces, near and far, and its slope against a small step.
    #[test]
    fn the_mean_is_a_mean() {
        let (volts, size) = (0.05, 1e-3);
        for ohms in [0.0, 100.0] {
            let of = |v: f64| (v / volts).tanh();
            let ahead = |v: f64| v + ohms * size * of(v);
            let curve = Curve::Mean(volts, ohms);
            for was in [-0.3, -0.04, 0.0, 0.02] {
                for v in [-0.2, -0.0395, 0.0005, 0.03, 0.4] {
                    let n = 20_000;
                    let at = |i: usize| was + (v - was) * i as f64 / n as f64;
                    let sum: f64 = (0..n).map(|i| of(0.5 * (at(i) + at(i + 1))) * (ahead(at(i + 1)) - ahead(at(i)))).sum();
                    let (amps, slope) = curve.since(was, v, size);
                    assert!((amps - 2.0 * sum / (ahead(v) - ahead(was))).abs() < 1e-6, "{was} to {v}");
                    let by = (curve.since(was, v + 1e-6, size).0 - curve.since(was, v - 1e-6, size).0) / 2e-6;
                    assert!((slope - by).abs() < 1e-3 / volts, "{was} to {v}: {slope} for {by}");
                }
            }
        }
    }

    /// Its slope against a small step, and both ends: nothing far below, and the power itself far above.
    #[test]
    fn a_valve_opens_softly() {
        let curve = Curve::Valve(0.3, 0.5, 1.45);
        for v in [-3.0, -0.8, -0.5, 0.0, 0.7, 5.0, 60.0] {
            let by = (curve.at(v + 1e-6).0 - curve.at(v - 1e-6).0) / 2e-6;
            let slope = curve.at(v).1;
            assert!((slope - by).abs() < 1e-6 * by.max(1e-3), "at {v}: {slope} for {by}");
        }
        assert!((curve.at(80.0).0 / 80.5f64.powf(1.45) - 1.0).abs() < 1e-12);
        for v in [-1e3, -1e9] { let (amps, slope) = curve.at(v); assert!((0.0..1e-30).contains(&amps) && (0.0..1e-30).contains(&slope), "{amps} {slope}") }
        assert!(curve.at(f64::NAN).0.is_nan());
    }

    #[test]
    fn several_at_once_are_the_same() {
        let at = |curve: Curve, v: f64| { let [per, lo, hi] = curve.power(); curve.at_power(v, exp([(v * per).clamp(lo, hi), 0.0])[0]) };
        for curve in [Curve::Pair(0.0517), Curve::Diode(0.045), Curve::Diode(0.02585), Curve::Valve(0.3037, 0.4648, 1.4534), Curve::Valve(1.47, 0.0, 1.4707)] {
            
            for i in -4000..4000 {
                let v = i as f64 * 1e-3;
                let ((a, b), (c, d)) = (curve.at(v), at(curve, v));
                assert!((a - c).abs() <= 1e-13 * (1.0 + a.abs()) && (b - d).abs() <= 1e-13 * (1.0 / curve.volts() + b.abs()), "{curve:?} at {v}: {a} {b}, {c:?} {d:?}");
            }
        }
        let (amps, slope) = at(Curve::Diode(0.045), f64::NAN);
        assert!(amps.is_nan() && slope.is_nan());
    }
}
