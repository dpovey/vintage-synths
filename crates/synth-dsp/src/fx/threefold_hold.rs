//! What ATTACK and RELEASE make of a rectified sound: a diode, a resistor and a capacitor for the compressor, and the same with what stands round it for the
//! expander. Solved by hand, for both sides at once, because the stereo coupling joins them behind the diodes. `notes/comp-ad72.md` has the drawing's names.
use super::circuit::{DIODE, EXPANDER_V, SUPPLY_V, trim};
use super::curves::{Table, zero};

const VT: f64 = DIODE.1;
/// Diodes that lead to one node, each from volts of its own, where that node's own current is `siemens` times its volts less `rest`. Diodes to one node are as one
/// from the logarithm of their sum, and what goes through that one, y siemens VT, is where y + ln y = z.
struct Meet { y: Table, siemens: f64, offset: f64 }
impl Meet {
    fn new() -> Self {
        // from where next to nothing flows to more volts than there are
        const TO: f64 = 600.0;
        Self { y: Table::of([-16.0, 0.0, TO], 6160, |z| zero(-20.0, 7.0, |w| w + w.exp() - z).exp()), siemens: 0.0, offset: 0.0 }
    }
    /// The current through all of them together, the node's volts, and each one's share.
    #[inline]
    fn at<const N: usize>(&mut self, from: [f64; N], siemens: f64, rest: f64) -> (f64, f64, [f64; N]) {
        if siemens != self.siemens { (self.siemens, self.offset) = (siemens, VT * (DIODE.0 / (siemens * VT)).ln()) }
        let most = from.iter().fold(f64::MIN, |m, x| m.max(*x));
        let shares = from.map(|x| if x == most { 1.0 } else if most - x < 20.0 * VT { ((x - most) / VT).exp() } else { 0.0 });
        let sum: f64 = shares.iter().sum();
        let more = if sum > 1.0 { VT * sum.ln() } else { 0.0 };
        let back = N as f64 * DIODE.0;
        let amps = siemens * VT * self.y.at((most + more + self.offset - (rest - back) / siemens) / VT) - back;
        (amps, (amps + rest) / siemens, shares.map(|s| s / sum))
    }
}

/// The compressor's: what its second transistor follower sees, and on Auto what the slow part behind it holds.
pub(super) struct Hold {
    per: f64,
    meet: Meet,
    pub(super) volts: [f64; 2],
    slow: [f64; 2],
}
/// Siemens of ATTACK, RELEASE and what Auto adds.
#[derive(Clone, Copy)]
pub(super) struct Times { pub(super) attack: f64, pub(super) release: f64, pub(super) auto: f64 }
impl Hold {
    const FARADS: f64 = 2.2e-6;
    const SLOW_FARADS: f64 = 10e-6;
    pub(super) fn new(sample_rate: f64) -> Self {
        Self { per: sample_rate, meet: Meet::new(), volts: [0.0; 2], slow: [0.0; 2] }
    }
    /// From the rectifiers' followers.
    #[inline]
    pub(super) fn step(&mut self, from: [f64; 2], t: Times, linked: bool) {
        let (own, slow) = (Self::FARADS * self.per, Self::SLOW_FARADS * self.per);
        let auto = t.auto * slow / (t.auto + slow);
        let all = t.attack + own + t.release + auto;
        // what each side holds without the diode, and what that leaves for the node before ATTACK
        let bare = [0, 1].map(|l| (own * self.volts[l] + auto * self.slow[l]) / all);
        let siemens = t.attack * (1.0 - t.attack / all);
        let node = if linked {
            [self.meet.at(from, 2.0 * siemens, t.attack * (bare[0] + bare[1])).1; 2]
        } else {
            [0, 1].map(|l| self.meet.at([from[l]], siemens, t.attack * bare[l]).1)
        };
        for l in 0..2 {
            self.volts[l] = bare[l] + node[l] * t.attack / all;
            self.slow[l] += auto / slow * (self.volts[l] - self.slow[l]);
        }
    }
    pub(super) fn clear(&mut self) {
        (self.volts, self.slow) = ([0.0; 2], [0.0; 2]);
    }
}

/// The expander's: what it holds stands on RANGE's volts, and so do the two capacitors that lead the sound to each side's diodes.
pub(super) struct Lift {
    per: f64,
    meet: Meet,
    pub(super) volts: [f64; 2],
    range: [f64; 2],
    coupled: [[f64; 2]; 2],
}
/// Siemens of ATTACK and RELEASE, and those that hold RANGE's volts, with the volts that they alone would make.
#[derive(Clone, Copy)]
pub(super) struct Span { pub(super) attack: f64, pub(super) release: f64, pub(super) siemens: f64, pub(super) volts: f64 }
impl Span {
    /// RANGE's wiper this share of the way from its end at 0 V, between the board's own resistors.
    pub(super) fn range(at: f64) -> (f64, f64) {
        let (up, own) = (1.0 / 8.2e3 + 1.0 / (10e3 * (1.0 - at) + 1.0), 1.0 / (10e3 * (1.0 - trim::SPAN) + 1.0));
        let down = 1.0 / (10e3 * at + 4.7e3 + 1.0) + 1.0 / (10e3 * trim::SPAN + 15e3);
        (up + own + down, (SUPPLY_V * up + EXPANDER_V * own) / (up + own + down))
    }
}
impl Lift {
    const FARADS: f64 = 0.47e-6;
    const RANGE_FARADS: f64 = 22e-6;
    const COUPLING_FARADS: f64 = 15e-6;
    const BESIDE: f64 = 1.0 / 33e3;
    /// The follower's gate conducts to the supply from here, and holds the capacitor there however loud the sound is.
    const TOP_V: f64 = EXPANDER_V + 0.65;
    pub(super) fn new(sample_rate: f64) -> Self {
        Self { per: sample_rate, meet: Meet::new(), volts: [0.0; 2], range: [0.0; 2], coupled: [[0.0; 2]; 2] }
    }
    /// At rest with RANGE's volts here, and its two amplifiers' there.
    pub(super) fn rest(&mut self, range: f64, amplifiers: [[f64; 2]; 2]) {
        (self.volts, self.range) = ([range; 2], [range; 2]);
        self.coupled = amplifiers.map(|a| a.map(|a| a - range));
    }
    /// From each side's two amplifiers.
    #[inline]
    pub(super) fn step(&mut self, from: [[f64; 2]; 2], t: Span, linked: bool) {
        let own = Self::FARADS * self.per;
        let all = t.attack + own + t.release;
        let bare = [0, 1].map(|l| (own * self.volts[l] + t.release * self.range[l]) / all);
        let siemens = t.attack * (1.0 - t.attack / all);
        let behind: [[f64; 2]; 2] = [0, 1].map(|l| [0, 1].map(|k| from[l][k] - self.coupled[l][k]));
        let through: [[f64; 2]; 2] = if linked {
            let (amps, node, s) = self.meet.at([behind[0][0], behind[0][1], behind[1][0], behind[1][1]], 2.0 * siemens, t.attack * (bare[0] + bare[1]));
            for l in 0..2 { self.volts[l] = bare[l] + node * t.attack / all }
            [[s[0] * amps, s[1] * amps], [s[2] * amps, s[3] * amps]]
        } else {
            [0, 1].map(|l| {
                let (amps, node, s) = self.meet.at(behind[l], siemens, t.attack * bare[l]);
                self.volts[l] = bare[l] + node * t.attack / all;
                s.map(|s| s * amps)
            })
        };
        for l in 0..2 {
            let mut into = t.siemens * (t.volts - self.range[l]);
            // what the gate takes goes to the supply, not to RANGE
            let over = self.volts[l] - Self::TOP_V;
            if over > 0.0 {
                self.volts[l] = Self::TOP_V;
                into -= over * (own + t.release);
            }
            for k in 0..2 {
                let beside = Self::BESIDE * (behind[l][k] - self.range[l]);
                self.coupled[l][k] += (through[l][k] + beside) / (Self::COUPLING_FARADS * self.per);
                into += through[l][k] + beside;
            }
            // the small capacitor stands on the large one
            let far = into / (Self::RANGE_FARADS * self.per);
            self.range[l] += far;
            self.volts[l] += far;
        }
    }
}
