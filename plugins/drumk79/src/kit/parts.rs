//! What the drums that aren't metal are made of: diodes, and a filter that rings.

/// A junction's thermal voltage at room temperature.
pub const VT: f32 = 0.02585;

/// The solution of w + ln w = x.
#[inline]
fn omega(x: f32) -> f32 {
    if x < -9.0 { return (x - x.exp()).exp() }
    // near enough to begin with: an exponential that becomes a line
    let mut w = if x < 1.0 { let e = x.exp(); e / (1.0 + e) } else { x - x.ln() * (1.0 - 1.0 / (1.0 + x)) };
    for _ in 0..2 {
        // a step of the third order
        let r = x - w - w.ln();
        let a = 1.0 + w;
        w *= 1.0 + r / a * (1.0 + r / (2.0 * a * a));
    }
    w
}

/// A junction: its current is `amps` at rest times how often e goes into its voltage by `volts`.
#[derive(Clone, Copy)]
pub struct Junction {
    volts: f32,
    amps: f32,
    ln_amps: f32,
}
impl Junction {
    pub fn new(volts: f32, amps: f32) -> Self {
        Self { volts, amps, ln_amps: amps.ln() }
    }
    /// A small silicon diode.
    pub fn diode() -> Self {
        Self::new(1.75 * VT, 2.5e-9)
    }
    /// The current that `v` volts send through it and `ohms`.
    #[inline]
    pub fn through(&self, v: f32, ohms: f32) -> f32 {
        let k = ohms / self.volts;
        omega(self.ln_amps + k.ln() + v / self.volts + self.amps * k) / k - self.amps
    }
    /// The same through two of them, one for each direction.
    #[inline]
    pub fn either_way(&self, v: f32, ohms: f32) -> f32 {
        // the other one takes away what it lets through at the voltage that is left, which counts near zero only
        let a = v.abs();
        let i = self.through(a, ohms);
        let (left, rest) = (a - i * ohms, self.amps * ohms / self.volts);
        let e = (-left / self.volts).exp();
        let more = self.amps * (1.0 - e) / (1.0 + rest * (1.0 / e.max(1e-9) + e));
        (i + more).copysign(v)
    }
}

/// How far an op-amp's output goes, on a supply of 15 V.
pub const AMP: [f32; 2] = [1.3, 13.7];

/// An op-amp with a bridged T in its feedback, which rings when its other input is moved: `r` from the output to the minus input, a capacitor
/// from each of those to the middle, and `leg` from there to ground. Volts are from where the output rests.
#[derive(Clone, Copy)]
pub struct Tee {
    pub r: f64,
    pub c: f64,
    pub leg: f64,
    /// Where it rests, of the 15 V.
    pub rest: f64,
}
/// The op-amp's gain times its bandwidth, in Hz, and its gain for what does not move.
pub const SPEED: f64 = 1e6;
const GAIN: f64 = 1e4;
impl Tee {
    /// How it rings: s = -decay ± i·turn, in 1/s, with the op-amp's own slowness in it.
    pub fn rings(&self) -> (f64, f64) {
        let (q, l) = (self.c * self.r, self.c * self.leg);
        let speed = std::f64::consts::TAU * SPEED;
        // (1/gain + s/speed)(1 + (q + 2l)s + ql s²) + 1 + 2l s + ql s² = 0, for the root near that of the last three terms
        let k = [1.0 / GAIN + 1.0, (q + 2.0 * l) / GAIN + 1.0 / speed + 2.0 * l, q * l / GAIN + (q + 2.0 * l) / speed + q * l, q * l / speed];
        let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        let mut s = (-1.0 / q, (1.0 / (q * l) - 1.0 / (q * q)).max(1.0).sqrt());
        for _ in 0..8 {
            let (mut f, mut d) = ((k[3], 0.0), (0.0, 0.0));
            for x in [k[2], k[1], k[0]] {
                d = mul(d, s);
                d = (d.0 + f.0, d.1 + f.1);
                f = mul(f, s);
                f.0 += x;
            }
            let m = d.0 * d.0 + d.1 * d.1;
            let step = mul(f, (d.0 / m, -d.1 / m));
            s = (s.0 - step.0, s.1 - step.1);
        }
        (-s.0, s.1)
    }
}
#[derive(Clone)]
pub struct Ring {
    tee: Tee,
    /// The parts with which steps of this length give the ringing that is asked for.
    r: f64,
    leg: f64,
    /// The op-amp's output is `gain` times what is between its inputs and `slow` times what it was one and two steps ago.
    gain: f64,
    slow: [f64; 2],
    h: f64,
    /// From the minus input to the middle, and from there to the output.
    v: [f64; 2],
    /// The output, if its supply let it, and what it was a step before.
    out: f64,
    was: f64,
    up: f64,
    /// Of the middle, when the output is held.
    settles: f64,
}
impl Ring {
    pub fn new(tee: Tee, sr: f32) -> Self {
        let mut ring = Self { tee, r: 0.0, leg: 0.0, gain: 0.0, slow: [0.0; 2], h: 1.0 / sr as f64, v: [0.0; 2], out: 0.0, was: 0.0, up: 0.0, settles: 0.0 };
        ring.tune(1.0, 1.0);
        ring
    }
    pub fn settle(&mut self) {
        (self.v, self.out, self.was, self.up) = ([0.0; 2], 0.0, 0.0, 0.0);
    }
    /// Rings so many times as long and as high as drawn; the capacitors keep their charge.
    pub fn tune(&mut self, long: f64, high: f64) {
        let tee = self.tee;
        let (decay, turn) = tee.rings();
        let (decay, turn) = (decay / long, turn * high);
        // the drawn op-amp's gain allows little more ringing than there is, so for more of it a better one takes its place
        let mut better = (long * high).powi(2).max(1.0);
        // in long steps it may still be too slow for so high and long a ringing, and no T would do: then it gets better until one does. From 64 kHz on that
        // doesn't happen to any of these drums
        let (q, l) = loop {
            if let Some(t) = self.fitted(decay, turn, tee.r * tee.c * long, better) { break t }
            better *= 2.0;
            if better > 1e9 { return }
        };
        (self.r, self.leg) = (q / tee.c, l / tee.c);
        self.settles = (-self.h / l).exp();
    }
    /// Sets the op-amp, so many times as good as drawn, and finds the seconds of the T, r·C and leg·C, that ring so with it in steps of this length, if any do.
    fn fitted(&mut self, decay: f64, turn: f64, drawn: f64, better: f64) -> Option<(f64, f64)> {
        let (gain, speed) = (GAIN * better, std::f64::consts::TAU * SPEED * better * self.h);
        // (1.5 out - 2 was + 0.5 before) / speed + out / gain = plus - minus, where minus is the output and what is across the two capacitors. It is
        // far faster than a step, so the trapezoidal rule would have it ring.
        let whole = 1.5 + speed * (1.0 + 1.0 / gain);
        self.slow = [2.0 / whole, -0.5 / whole];
        self.gain = speed / whole;
        // Of one step, exp(-decay·h ± i·turn·h) is to be the root z. The trapezoidal rule takes s = 2/h (z - 1)/(z + 1) from it, and the op-amp
        // e = (1.5 - 2/z + 0.5/z²) / speed + 1/gain, so that with q = r·C and l = leg·C: (1 + e)(1 + 2l·s + q·l·s²) + e·q·s = 0
        let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        let over = |a: (f64, f64), b: (f64, f64)| { let m = b.0 * b.0 + b.1 * b.1; let (x, y) = mul(a, (b.0, -b.1)); (x / m, y / m) };
        let (size, angle) = ((-decay * self.h).exp(), turn * self.h);
        let z = (size * angle.cos(), size * angle.sin());
        let s = over((2.0 / self.h * (z.0 - 1.0), 2.0 / self.h * z.1), (z.0 + 1.0, z.1));
        let last = over((1.0, 0.0), z);
        let before = mul(last, last);
        let e = ((1.5 - 2.0 * last.0 + 0.5 * before.0) / speed + 1.0 / gain, (0.5 * before.1 - 2.0 * last.1) / speed);
        // over (1 + e): 1 + 2l·s + q·l·s² + q·w = 0
        let (s2, w) = (mul(s, s), over(mul(e, s), (1.0 + e.0, e.1)));
        // Its two parts are linear in l, which leaves a square in q. Of the two answers the nearer to the drawn parts is ours.
        let (a, b) = (2.0 * s.1 * (s.0 * s.0 + s.1 * s.1), w.0 * s2.1 - w.1 * s2.0);
        let square = [b * s2.1, s2.1 * s2.1 + 2.0 * s.1 * b - a * w.1, 2.0 * s.1 * s2.1];
        let under = square[1] * square[1] - 4.0 * square[0] * square[2];
        if under < 0.0 { return None }
        let root = under.sqrt();
        let q = [2.0 * square[2] / (-square[1] - root), 2.0 * square[2] / (-square[1] + root)].into_iter().min_by(|x, y| (x - drawn).abs().total_cmp(&(y - drawn).abs())).unwrap();
        let l = -(s2.1 + q * b) / a;
        (q > 0.0 && l > 0.0).then_some((q, l))
    }
    /// Volts from the minus input to the output: what a part between the two sees.
    pub fn across(&self) -> f32 {
        (self.v[0] + self.v[1]) as f32
    }
    /// `plus`: the other input's voltage; `up`: a current from the minus input to the output through other parts than `r`.
    #[inline]
    pub fn next(&mut self, plus: f32, up: f32) -> f32 {
        let Tee { c, rest, .. } = self.tee;
        // from this moment to halfway through the step
        let up = 1.5 * up as f64 - 0.5 * std::mem::replace(&mut self.up, up as f64);
        let [lo, hi] = AMP.map(|x| x as f64 - rest);
        let [a, b] = self.v;
        let g = self.gain;
        let out = self.out.clamp(lo, hi);
        // but for what is across the capacitors
        let given = g * plus as f64 + self.slow[0] * out + self.slow[1] * self.was;
        self.was = out;
        if out == self.out {
            // d/dt a = i/C, d/dt b = (i - mid/leg)/C with i = -(a + b)/r - up and mid = out + b, by the trapezoidal rule
            let (k, l, m) = (self.h / (2.0 * c * self.r), self.h / (2.0 * c * self.leg), self.h / c * up);
            let (ra, rb) = (a - k * (a + b) - m, b - k * (a + b) - l * (out + b) - m - l * given);
            // (1 + k)a + k b = ra, x a + y b = rb
            let (x, y) = (k - l * g, 1.0 + k + l * (1.0 - g));
            let det = (1.0 + k) * y - k * x;
            self.v = [(y * ra - k * rb) / det, ((1.0 + k) * rb - x * ra) / det];
        } else {
            // the output is held: the middle falls back to ground, and the minus input drifts
            let i = -(a + b) / self.r - up;
            let mid = i * self.leg;
            self.v = [a + i * self.h / c, mid - out + (b + out - mid) * self.settles];
        }
        self.out = given - g * (self.v[0] + self.v[1]);
        self.out.clamp(lo, hi) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omega_solves_its_equation() {
        for i in -400..4000 {
            let x = i as f32 * 0.05;
            let w = omega(x) as f64;
            assert!((w + w.ln() - x as f64).abs() < 3e-3 + 3e-7 * w, "{x}: {w}");
        }
    }
    #[test]
    fn a_ring_has_the_pitch_and_decay_that_its_parts_and_the_op_amp_give_at_any_rate() {
        for tee in [Tee { r: 470e3, c: 0.1e-6, leg: 1.6e3, rest: 7.9 }, Tee { r: 1e6, c: 0.0033e-6, leg: 390.0, rest: 7.85 }] {
            let (decay, turn) = tee.rings();
            for sr in [88200.0, 96000.0, 192000.0] {
                let mut ring = Ring::new(tee, sr);
                let x: Vec<f32> = (0..sr as usize / 5).map(|i| ring.next(if i == 0 { -0.001 } else { 0.0 }, 0.0)).collect();
                let zeros: Vec<f64> = (1..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f64 - x[i] as f64 / (x[i] - x[i - 1]) as f64).collect();
                let hz = (zeros.len() - 1) as f64 / (zeros[zeros.len() - 1] - zeros[0]) * sr as f64;
                assert!((hz * std::f64::consts::TAU / turn - 1.0).abs() < 1e-3, "{hz}");
                let top = |a: f64, b: f64| x[(a * sr as f64) as usize..(b * sr as f64) as usize].iter().fold(0.0f32, |m, x| m.max(x.abs())) as f64;
                let per = std::f64::consts::TAU / turn;
                let got = (top(per, 2.0 * per) / top(5.0 * per, 6.0 * per)).ln() / (4.0 * per);
                assert!((got / decay - 1.0).abs() < 0.03, "{got} {decay}");
            }
        }
    }
    /// Calculated apart from this: the high tom's filter by itself, and with 1.7M beside, which is where the op-amp's slowness counts for less.
    #[test]
    fn the_op_amp_is_as_slow_whatever_is_beside_the_ring() {
        for sr in [88200.0f32, 192000.0] {
            for (beside, hz) in [(1e15f32, 164.54), (1.7e6, 225.74)] {
                let mut ring = Ring::new(Tee { r: 1.5e6, c: 0.056e-6, leg: 196.0, rest: 7.85 }, sr);
                let x: Vec<f32> = (0..(0.12 * sr) as usize).map(|i| { let up = ring.across() / beside; ring.next(if i < 100 { 0.02 } else { 0.0 }, up) }).collect();
                let zeros: Vec<f64> = (300..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f64 - x[i] as f64 / (x[i] - x[i - 1]) as f64).collect();
                let got = (zeros.len() - 1) as f64 / (zeros[zeros.len() - 1] - zeros[0]) * sr as f64;
                assert!((got / hz - 1.0).abs() < 2e-3, "{sr} {beside}: {got} for {hz}");
            }
        }
    }
    /// At every place of both knobs, for the slowest and the fastest filter: the parts are found, and it dies away.
    #[test]
    fn a_ring_dies_away_wherever_its_knobs_are() {
        // also at the rates of a host at 8, 11 and 16 kHz, where no T fits the drawn op-amp with the claves' knobs up
        for sr in [16000.0f32, 22050.0, 32000.0, 88200.0, 96000.0, 192000.0] {
            for tee in [Tee { r: 470e3, c: 0.1e-6, leg: 1.6e3, rest: 7.92 }, Tee { r: 1e6, c: 0.0033e-6, leg: 390.0, rest: 7.85 }] {
                for i in 0..121 {
                    let (long, high) = ((i % 11) as f64 / 2.5 - 2.0, (i / 11) as f64 / 5.0 - 1.0);
                    let mut ring = Ring::new(tee, sr);
                    ring.tune(long.exp2(), high.exp2());
                    let x: Vec<f32> = (0..(0.1 * sr) as usize).map(|i| ring.next(if i < 20 { -1e-4 } else { 0.0 }, 0.0)).collect();
                    let top = |x: &[f32]| x.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                    let (all, end) = (top(&x), top(&x[9 * x.len() / 10..]));
                    // max leaves out what is no number
                    assert!(x.iter().all(|x| x.is_finite()) && end < all, "{sr} {long} {high}: {end} of {all}");
                }
            }
        }
    }
    #[test]
    fn a_resistor_beside_it_counts_as_one_across_it() {
        let tee = Tee { r: 1.5e6, c: 0.068e-6, leg: 240.0, rest: 7.85 };
        let run = |tee: Tee, beside: f32| {
            let mut ring = Ring::new(tee, 96000.0);
            let x: Vec<f32> = (0..19200).map(|i| { let up = ring.across() / beside; ring.next(if i < 5 { -0.01 } else { 0.0 }, up) }).collect();
            let zeros: Vec<usize> = (1..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).collect();
            (96000.0 * (zeros.len() - 1) as f32 / (zeros[zeros.len() - 1] - zeros[0]) as f32, x[14400..].iter().fold(0.0f32, |m, x| m.max(x.abs())))
        };
        let (a, b) = (run(tee, 3.2e6), run(Tee { r: 1.0 / (1.0 / 1.5e6 + 1.0 / 3.2e6), ..tee }, f32::INFINITY));
        assert!((a.0 / b.0 - 1.0).abs() < 3e-3 && (a.1 / b.1 - 1.0).abs() < 0.05, "{a:?} {b:?}");
    }
    #[test]
    fn two_junctions_share_a_voltage_as_newton_has_it() {
        let d = Junction::diode();
        for i in -60..60 {
            let v = 0.05 * i as f32;
            let i = d.either_way(v, 3.2e6);
            let left = v - i * 3.2e6;
            let want = 2.0 * 2.5e-9 * (left / 0.0452375).sinh();
            assert!((i - want).abs() < 0.03 * want.abs() + 1e-10, "{v}: {i:e} {want:e}");
        }
    }
}
