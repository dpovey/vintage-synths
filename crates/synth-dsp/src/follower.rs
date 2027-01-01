//! An envelope follower as pedals have it: an op-amp with two diodes that lets one half of each wave through, amplified, into a capacitor by one resistor, out
//! of which it leaks by others. The op-amp makes up for its diodes, so what counts of them is only how much sooner it runs out of supply.
//!
//! It has one capacitor, so it is worked out directly: a step of the host's rate is far shorter than any of its times.

/// A diode: amperes that it leaks, and volts for each factor e.
#[derive(Clone, Copy, Debug)]
pub struct Diode(pub f32, pub f32);
impl Diode {
    pub fn volts(self, amperes: f32) -> f32 {
        self.1 * (amperes.max(0.0) / self.0).ln_1p()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Parts {
    /// From behind the diode back to the op-amp's input.
    pub back: f32,
    /// Into the capacitor.
    pub into: f32,
    pub farads: f32,
    /// From the capacitor to ground.
    pub leak: f32,
    /// How far the op-amp's output goes, and the resistance that it has.
    pub rail: f32,
    pub output: f32,
    pub diode: Diode,
    /// How often a second the op-amp's output could go round at a gain of one, and how many volts a second it moves.
    pub hertz: f32,
    pub slew: f32,
}

#[derive(Clone)]
pub struct Follower {
    parts: Parts,
    volts: f32,
    /// What the op-amp's side of the resistor has got to, and what flowed through the diode.
    behind: f32,
    through: f32,
    /// How far that could get.
    most: f32,
}
impl Follower {
    pub fn new(parts: Parts) -> Self {
        Self { parts, volts: 0.0, behind: 0.0, through: 0.0, most: parts.rail }
    }
    /// One step of `seconds`. `volts` come in by `ohms`, and the capacitor also gives `load` amperes to what follows. Gives the capacitor's volts: a wave's lower half raises them.
    #[inline]
    pub fn next(&mut self, volts: f32, ohms: f32, load: f32, seconds: f32) -> f32 {
        let p = &self.parts;
        // where the diode is shut, the capacitor alone holds what is behind it
        let idle = self.volts * p.back / (p.back + p.into);
        let gain = p.back / ohms;
        let most = p.rail - p.diode.volts(self.through) - p.output * self.through;
        self.most = most;
        let to = (-volts * gain).min(most);
        if to > idle {
            // the more it amplifies, the slower it is; and it first has to get over both diodes
            let lag = (1.0 + gain) / (std::f32::consts::TAU * p.hertz);
            let from = self.behind.max(idle);
            self.behind = (from + (to - from) * (seconds / (seconds + lag))).min(from + p.slew * seconds);
        } else {
            self.behind = idle;
        }
        let into = (self.behind - self.volts) / p.into;
        self.through = (into + self.behind / p.back).max(0.0);
        self.volts += seconds / p.farads * (into - self.volts / p.leak - load);
        self.volts
    }
    pub fn volts(&self) -> f32 {
        self.volts
    }
    /// Amperes that it takes from `volts` by `ohms`, for a capacitor before it. The op-amp holds its input at ground, but not once it is out of supply: then only what
    /// `back` lets through flows. So a loud wave charges such a capacitor by its upper half and doesn't empty it by its lower, and the envelope stays up.
    #[inline]
    pub fn takes(&self, volts: f32, ohms: f32) -> f32 {
        (volts / ohms).max(((volts - self.most) / (ohms + self.parts.back)).min(0.0))
    }
    /// With so many volts on its capacitor, as what follows may leave there.
    pub fn clear(&mut self, volts: f32) {
        (self.volts, self.behind, self.through) = (volts, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTS: Parts = Parts { back: 1e6, into: 3.3e3, farads: 4.7e-6, leak: 100e3, rail: 8.0, output: 75.0, diode: Diode(2.52e-9, 0.0453), hertz: 1e6, slew: 0.5e6 };

    #[test]
    fn it_rises_by_one_resistor_and_falls_by_the_others() {
        let mut f = Follower::new(PARTS);
        let dt = 1.0 / 48_000.0;
        // a steady voltage: 0.1 V by 50 k, twenty times over, less what leaks out through the resistor between
        let rising: Vec<f32> = (0..48_000).map(|_| f.next(-0.1, 50e3, 0.0, dt)).collect();
        assert!((rising[47_999] - 2.0 * 100.0 / 103.3).abs() < 0.002, "{}", rising[47_999]);
        let half = rising.iter().position(|v| *v > 1.0).unwrap() as f32 * dt;
        assert!((half - 0.0111).abs() < 0.0005, "half way after {half} s");
        // the upper half of a wave does nothing: it falls through 100 k beside 1 M and 3.3 k
        let start = f.volts();
        let tau = PARTS.farads * (1.0 / (1.0 / 100e3 + 1.0 / 1003.3e3));
        for _ in 0..24_000 { f.next(0.5, 50e3, 0.0, dt); }
        assert!((f.volts() / start - (-0.5f32 / tau).exp()).abs() < 0.002);
    }
    #[test]
    fn it_stops_where_the_op_amp_does() {
        let mut f = Follower::new(PARTS);
        for _ in 0..96_000 { f.next(-10.0, 22e3, 0.0, 1.0 / 48_000.0); }
        assert!((7.0..7.6).contains(&f.volts()), "{} V", f.volts());
        // 10 V would drive 0.45 mA through 22 k; all that it gets is what 1 M takes
        assert!((f.takes(-10.0, 22e3) / (-17.4 / 1022e3) - 1.0).abs() < 0.03 && f.takes(1.0, 22e3) == 1.0 / 22e3);
    }
}
