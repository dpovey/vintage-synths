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
                let y = w.powf(power);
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
            Self::Pair(_) | Self::Diode(_) | Self::Limit(_) | Self::Mean(..) | Self::Square(_) | Self::Valve(..) | Self::Swept => to,
        }
    }
    /// Of a diode, when `step` surely goes the whole way: if it is no further than the first, or not up to more than the second.
    pub(crate) fn plain(self) -> [f64; 2] {
        match self { Self::Diode(volts) => [2.0 * volts, 5.0 * volts], Self::Pair(_) | Self::Mean(..) | Self::Square(_) | Self::Limit(_) | Self::Valve(..) | Self::Swept => [f64::INFINITY; 2] }
    }
    /// As long as it stays below this, a straight line anywhere from there is off by no more than so many amperes, if it moves by less than 10 V, or 1 kV at a valve.
    pub(crate) fn still(self, size: f64, amperes: f64) -> f64 {
        match self {
            Self::Diode(volts) => volts * (amperes / (size.abs() * (1.0 + 10.0 / volts))).ln(),
            Self::Square(more) => -more,
            Self::Limit(volts) => volts * (1.0 - SOFT),
            // down there it is no more than (volts * e^u)^power, and its slope no more than that times power / volts
            Self::Valve(volts, early, power) => volts * ((amperes / (size.abs() * (1.0 + 1e3 * power / volts))).ln() / power - volts.ln()) - early,
            Self::Pair(_) | Self::Mean(..) | Self::Swept => f64::NEG_INFINITY,
        }
    }
    /// The same part taken out, for a size of 0: nothing flows, and nothing that it sees makes a round needed. It stays of its kind, because the parts lie sorted by that: as another
    /// kind it would get another place, and the circuit's written code wouldn't fit any more.
    pub fn gone(self) -> Self {
        const FAR: f64 = 1e6;
        match self {
            Self::Pair(_) => Self::Pair(FAR), Self::Diode(_) => Self::Diode(FAR), Self::Mean(_, ohms) => Self::Mean(FAR, ohms), Self::Square(_) => Self::Square(-FAR), Self::Limit(_) => Self::Limit(FAR),
            Self::Valve(volts, _, power) => Self::Valve(volts, -FAR, power),
            Self::Swept => Self::Swept,
        }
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
    /// What its kind's sum in `steps` wants of it. For an exponential: what its voltage is multiplied by, and kept between. For the others: what it is multiplied by, and
    /// what is added; and a valve's power.
    pub(crate) fn power(self) -> [f64; 3] {
        match self { Self::Pair(volts) => [2.0 / volts, -40.0, 40.0], Self::Diode(volts) => [1.0 / volts, -700.0, 80.0], Self::Square(more) => [1.0, more, 0.0], Self::Limit(volts) => [1.0 / (SOFT * volts), 1.0 - 1.0 / SOFT, 0.0], Self::Valve(volts, early, power) => [1.0 / volts, early, power], Self::Mean(..) | Self::Swept => [0.0; 3] }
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

/// The logarithm of 1 and each of these, from 0 to 1.
#[inline]
pub(crate) fn ln_1p<const N: usize>(x: [f64; N]) -> [f64; N] {
    std::array::from_fn(|l| {
        let s = x[l] / (2.0 + x[l]);
        let t = s * s;
        let mut y = 1.0 / 33.0;
        for d in [31.0, 29.0, 27.0, 25.0, 23.0, 21.0, 19.0, 17.0, 15.0, 13.0, 11.0, 9.0, 7.0, 5.0, 3.0, 1.0] { y = y * t + 1.0 / d }
        2.0 * s * y
    })
}
/// The logarithm of each of these, which are above 0. What is no number stays none.
#[inline]
pub(crate) fn ln<const N: usize>(x: [f64; N]) -> [f64; N] {
    std::array::from_fn(|l| {
        // so many times 2, and what is left between the root of a half and that of 2
        const HALF: i64 = 0x3fe6_a09e_667f_3bcd;
        let bits = x[l].to_bits() as i64;
        let twos = (bits - HALF) >> 52;
        let left = f64::from_bits((bits - (twos << 52)) as u64);
        let s = (left - 1.0) / (left + 1.0);
        let t = s * s;
        let mut y = 1.0 / 21.0;
        for d in [19.0, 17.0, 15.0, 13.0, 11.0, 9.0, 7.0, 5.0, 3.0, 1.0] { y = y * t + 1.0 / d }
        twos as f64 * std::f64::consts::LN_2 + 2.0 * s * y + (x[l] - x[l])
    })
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
}
