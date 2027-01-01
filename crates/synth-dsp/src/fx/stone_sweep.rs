//! What sweeps `stone`: a chip fills 33 uF with a steady current and empties it with the same, and its follower, which sees the capacitor, drives the four chips' bias pins through
//! 100 ohms. Two transistors see that current in the follower's collector, and turn the chip round when it reaches a least or a most. So the capacitor's volts are a triangle, and the
//! current bends: by a factor e for each 50 mV where it is small, in a straight line where it is large. `notes/phase-eh74.md` says where each value is from.

const VT: f64 = 0.02585;
const FARADS: f64 = 33e-6;
/// Amperes at which it turns round, with COLOR off and on, each at the slowest and the fastest RATE: by the circuit in ngspice, `scripts/stone_circuit.py turns`.
const ENDS: [[[f64; 2]; 2]; 2] = [[[65.6e-6, 574.5e-6], [57.4e-6, 590.9e-6]], [[42.3e-6, 858.5e-6], [36.0e-6, 858.6e-6]]];
/// The follower's two transistors: saturation current and gain, and the 47 k from the second one's base to its emitter. Then a bias pin's.
const FIRST: (f64, f64) = (2e-16, 140.0);
const SECOND: (f64, f64) = (4e-15, 200.0);
const INSIDE: f64 = 47e3;
const BIAS: f64 = 2e-16;
const SERIES: f64 = 100.0;

/// For a natural logarithm of the second transistor's amperes: the amperes that get to the bias pins, the capacitor's volts, what the first one's base takes from it, and how many volts
/// more it takes for each unit more of the logarithm.
#[inline]
fn at(x: f64) -> (f64, f64, f64, f64) {
    let second = x.exp();
    let over = VT * (x - SECOND.0.ln());
    let inside = over / INSIDE;
    let first = second / (SECOND.1 + 1.0) + inside;
    let all = second + inside;
    let volts = VT * (first / FIRST.0).ln() + over + SERIES * all + VT * (0.25 * all / BIAS).ln();
    (all, volts, first / (FIRST.1 + 1.0), VT * (1.0 + second / ((SECOND.1 + 1.0) * first) + second / all) + SERIES * second)
}
/// The logarithm at which so many amperes get to the bias pins.
fn logarithm(amperes: f64) -> f64 {
    let (mut low, mut high) = (1e-9f64.ln(), 1e-1f64.ln());
    for _ in 0..60 { let m = 0.5 * (low + high); if at(m).0 < amperes { low = m } else { high = m } }
    0.5 * (low + high)
}

#[derive(Clone)]
pub(super) struct Sweep {
    /// The capacitor's volts at either end, by COLOR and by the slowest and the fastest RATE.
    ends: [[[f64; 2]; 2]; 2],
    /// What the follower takes, by its mean.
    taken: f64,
    volts: f64,
    /// Where the curve was last.
    x: f64,
    up: bool,
}
impl Sweep {
    pub(super) fn new() -> Self {
        let ends = ENDS.map(|color| color.map(|e| e.map(|amperes| at(logarithm(amperes)).1)));
        let taken = 0.5 * ENDS[0][0].iter().map(|amperes| at(logarithm(*amperes)).2).sum::<f64>();
        // a pedal that is switched on fills its capacitor from nothing
        Self { ends, taken, volts: ends[0][0][0], x: logarithm(ENDS[0][0][0]), up: true }
    }
    /// Amperes for the bias pins as it is now.
    pub(super) fn now(&self) -> f64 { at(self.x).0 }
    /// The capacitor's volts at either end at this speed: they part as the square root of it grows, within 1 % of the circuit's amperes in the middle of RATE too.
    fn ends(&self, hz: f64, color: bool) -> [f64; 2] {
        let [slow, fast] = super::RATE.map(|hz| (hz as f64).sqrt());
        let t = ((hz.sqrt() - slow) / (fast - slow)).clamp(0.0, 1.0);
        let [a, b] = self.ends[color as usize];
        std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
    }
    /// What the chip fills and empties the capacitor with, in amperes, where COLOR off gives `hz` turns a second. The follower takes some of it, so it rises a little slower than it falls.
    fn amperes(&self, hz: f64) -> f64 {
        let [low, high] = self.ends(hz, false);
        let q = FARADS * (high - low) * hz;
        q + (q * q + self.taken * self.taken).sqrt()
    }
    /// Amperes for the four bias pins together, after so many seconds more.
    pub(super) fn step(&mut self, hz: f64, color: bool, mut seconds: f64) -> f64 {
        let (amperes, [low, high]) = (self.amperes(hz), self.ends(hz, color));
        let taken = at(self.x).2;
        // it turns round within the step too; after COLOR went off or RATE down, from outside both ends
        for _ in 0..4 {
            let slope = if self.up { amperes - taken } else { -amperes - taken } / FARADS;
            let to = self.volts + slope * seconds;
            let end = if self.up { high } else { low };
            if (to < end) == self.up { self.volts = to; break }
            let needs = ((end - self.volts) / slope).max(0.0);
            if needs > 0.0 { self.volts = end }
            seconds -= needs;
            self.up = !self.up;
        }
        for _ in 0..3 { let (_, volts, _, slope) = at(self.x); self.x += ((self.volts - volts) / slope).clamp(-1.0, 1.0) }
        at(self.x).0
    }
}
