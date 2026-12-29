//! What the drums that aren't metal are made of: diodes, a filter that rings, and a transistor used as a resistor.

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
    /// The base of a transistor whose emitter and collector are at the same voltage, where the current gain is `back` backwards and 400 forwards.
    pub fn base(back: f32) -> Self {
        Self::new(VT, 1e-14 * (1.0 / back + 1.0 / 400.0))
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
const SPEED: f64 = 1e6;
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
    /// The parts with which steps of this length, and an op-amp without delay, give the same ringing.
    r: f64,
    leg: f64,
    /// What is between the inputs is the output through the gain; this is gain / (1 + gain).
    g: f64,
    h: f64,
    /// From the minus input to the middle, and from there to the output.
    v: [f64; 2],
    was: f64,
    up: f64,
    /// Of the middle, when the output is held.
    settles: f64,
}
impl Ring {
    pub fn new(tee: Tee, sr: f32) -> Self {
        let mut ring = Self { tee, r: 0.0, leg: 0.0, g: 0.0, h: 1.0 / sr as f64, v: [0.0; 2], was: 0.0, up: 0.0, settles: 0.0 };
        ring.tune(1.0, 1.0);
        ring
    }
    pub fn settle(&mut self) {
        (self.v, self.was, self.up) = ([0.0; 2], 0.0, 0.0);
    }
    /// Rings so many times as long and as high as drawn; the capacitors keep their charge.
    pub fn tune(&mut self, long: f64, high: f64) {
        let tee = self.tee;
        let (decay, turn) = tee.rings();
        let (decay, turn) = (decay / long, turn * high);
        // the drawn op-amp's gain allows little more ringing than there is, so for more of it a better one takes its place
        let gain = GAIN * (long * high).powi(2).max(1.0);
        self.g = gain / (1.0 + gain);
        // what the trapezoidal rule takes for exp(s·h) is at 2/h·tanh(s·h/2)
        let (a, b) = (-decay * self.h, turn * self.h);
        let d = a.cosh() + b.cos();
        let s = (2.0 / self.h * a.sinh() / d, 2.0 / self.h * b.sin() / d);
        // with q = r·C, l = leg·C and that gain: q·l = p and 2l + q/g = d
        let (p, g) = (1.0 / (s.0 * s.0 + s.1 * s.1), gain + 1.0);
        let d = -2.0 * s.0 * p;
        let root = (d * d - 8.0 * p / g).max(0.0).sqrt();
        let q = [(d - root) * g / 2.0, (d + root) * g / 2.0].into_iter().min_by(|x, y| (x / tee.c - tee.r * long).abs().total_cmp(&(y / tee.c - tee.r * long).abs())).unwrap();
        self.r = q / tee.c;
        self.leg = p / (q * tee.c);
        self.settles = (-self.h / (self.leg * tee.c)).exp();
    }
    /// Volts from the minus input to the output: what a part between the two sees.
    pub fn across(&self) -> f32 {
        (self.v[0] + self.v[1]) as f32
    }
    /// `plus`: the other input's voltage; `up`: a current from the minus input to the output through other parts than `r`.
    #[inline]
    pub fn next(&mut self, plus: f32, up: f32) -> f32 {
        let Tee { c, rest, .. } = self.tee;
        let plus = plus as f64;
        // from this moment to halfway through the step
        let up = 1.5 * up as f64 - 0.5 * std::mem::replace(&mut self.up, up as f64);
        let [lo, hi] = AMP.map(|x| x as f64 - rest);
        let [a, b] = self.v;
        let was = self.was;
        let g = self.g;
        let free = |a: f64, b: f64, p: f64| g * (p - a - b);
        let now = free(a, b, was);
        if (lo..=hi).contains(&now) {
            // d/dt a = i/C, d/dt b = (i - mid/leg)/C with i = -(a + b)/r - up and mid = out + b, by the trapezoidal rule
            let (k, l, m) = (self.h / (2.0 * c * self.r), self.h / (2.0 * c * self.leg), self.h / c * up);
            let (ra, rb) = (a - k * (a + b) - m, b - k * (a + b) - l * (now + b) - m - l * g * plus);
            // (1 + k)a + k b = ra, x a + y b = rb
            let (x, y) = (k - l * g, 1.0 + k + l * (1.0 - g));
            let det = (1.0 + k) * y - k * x;
            self.v = [(y * ra - k * rb) / det, ((1.0 + k) * rb - x * ra) / det];
        } else {
            // the output is held: the middle falls back to ground, and the minus input drifts
            let out = now.clamp(lo, hi);
            let i = -(a + b) / self.r - up;
            let mid = i * self.leg;
            self.v = [a + i * self.h / c, mid - out + (b + out - mid) * self.settles];
        }
        self.was = plus;
        free(self.v[0], self.v[1], plus).clamp(lo, hi) as f32
    }
}

/// A transistor between a sound and a capacitor that leads to an amplifier's input. Its base's current decides how much of the sound gets through,
/// and crookedly: with as much voltage on either side of it, it is a diode that lets at most that current times the
/// gain backwards pass one way.
#[derive(Clone)]
pub struct Valve {
    /// Ohms of what the sound comes from, and the capacitor.
    source: f32,
    farads: f32,
    /// Its current gain backwards.
    back: f32,
    v: f32,
}
impl Valve {
    pub fn new(source: f32, farads: f32, back: f32) -> Self {
        Self { source, farads, back, v: 0.0 }
    }
    pub fn settle(&mut self) {
        self.v = 0.0;
    }
    /// The current that reaches the amplifier.
    #[inline]
    pub fn next(&mut self, x: f32, base: f32, sr: f32) -> f32 {
        let c = self.farads * sr;
        let i = if base < 1e-12 { 0.0 } else { -Junction::new(VT, self.back * base).through(self.v - x, self.source + 1.0 / c) };
        // 100k holds the capacitor's side to ground
        let i = i - self.v / 100e3;
        self.v += i / c;
        i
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
