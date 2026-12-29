//! An amplifier made of one transistor that has no steady supply (a "swing type VCA"). The envelope is the supply: it reaches the collector
//! through a resistor, and the transistor, which is biased to conduct, pulls the collector down to almost nothing whenever the sound at its
//! base allows. So what comes out swings between there and the envelope, and is bent much more than it is amplified.
//!
//! `next` gives the current it draws from its collector's node; the rest of that node is a `circuit::Circuit`.

/// Volts for each factor e of current through a junction.
const VT: f32 = 0.02585;
/// Collector current for base current, and the same with the transistor the wrong way round, which is how much of the base's current
/// goes out at the collector once that can fall no further.
const GAIN: f32 = 300.0;
const REVERSE: f32 = 4.0;
/// Between the emitter and ground, in ohms.
pub const EMITTER: f32 = 100.0;

#[derive(Clone)]
pub struct Swing {
    /// The current that flows into the base at rest.
    bias: f32,
    /// Volts across the capacitor for an ampere through it for a sample.
    step: f32,
    /// What the base sees within one sample, the capacitor's step and the resistance in series, in junction volts for an ampere at the
    /// emitter: while the collector is free, and while it is down. And their logarithms.
    free: (f32, f32),
    down: (f32, f32),
    charge: f32,
}

/// Solves w + ln w = x, which is what a resistor in series with a junction comes to.
#[inline]
fn omega(x: f32) -> f32 {
    let e = x.min(1.0).exp();
    let mut w = if x > 1.0 { x - x.ln() } else { e / (1.0 + e) };
    for _ in 0..2 { w -= (w - (x - w).exp()) / (1.0 + w) }
    w
}

impl Swing {
    /// The base hangs on 15 V through `bias` ohms, and the sound comes through `farads` and `source` ohms.
    pub fn new(bias: f32, farads: f32, source: f32, sample_rate: f32) -> Self {
        let step = 1.0 / (farads * sample_rate);
        let ohms = |share: f32| { let k = (step + source + EMITTER) / VT * share; (k, k.ln()) };
        let bias = 14.4 / bias;
        // charged as it is while the transistor rests with nothing at its collector
        Self { bias, step, free: ohms(1.0 / GAIN), down: ohms(1.0 / GAIN + 1.0 / (1.0 + REVERSE)), charge: -VT * (bias * (1.0 + REVERSE)).ln() }
    }

    /// `x`: the sound, in volts. `open`: the collector's voltage while no current flows, and `ohms` the resistance behind it.
    #[inline]
    pub fn next(&mut self, x: f32, open: f32, ohms: f32) -> f32 {
        // how far the collector can fall: the transistor and the diode before it keep about 0.57 V, less when there is less
        let open = open.max(0.0);
        self.within(x, (open - 0.57 * open / (open + 0.35)).max(0.0) / ohms)
    }
    /// The same with the diode's own curve, which matters once the envelope is under a volt: the current through it falls evenly in dB and never
    /// quite stops, so a capacitor that empties through it does so ever more slowly.
    #[inline]
    pub fn next_through_diode(&mut self, x: f32, open: f32, ohms: f32) -> f32 {
        // what flows through the diode with 0.5 V across it is 1 mA, and less by a factor e for each VT under that
        const LEAST: f32 = 4e-12;
        let k = ohms / VT;
        self.within(x, (omega(open.max(0.0) / VT + LEAST * k + (LEAST * k).ln()) / k - LEAST).max(1e-12))
    }
    /// `most`: the current that takes the collector as far down as it goes.
    #[inline]
    fn within(&mut self, x: f32, most: f32) -> f32 {
        let drive = (x - self.charge) / VT;
        // the current that the base's voltage asks for: with the collector down, part of the base's current leaves through that
        let spill = (self.down.0 - self.free.0) * most;
        let mut current = omega(drive + spill + self.down.1) / self.down.0;
        let mut base = current / GAIN + (current - most) / (1.0 + REVERSE);
        if current < most {
            current = omega(drive + self.free.1) / self.free.0;
            base = current / GAIN;
        }
        self.charge += (base - self.bias) * self.step;
        // the smaller of what it asks for and what there is, with a round corner
        if current >= 30.0 * most { return most }
        let r = current / most;
        let q = r * r * r * r;
        current / (1.0 + q * q).sqrt().sqrt().sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omega_solves_its_equation() {
        for i in -60..200 {
            let x = i as f32 * 0.25;
            let w = omega(x) as f64;
            // compared by the current, as the voltage follows from it
            let near = (x as f64 - w).exp();
            assert!((near / w - 1.0).abs() < 1e-2, "{x}: {w} {near}");
        }
    }

    /// The collector's lowest and highest voltage while a tone of this level plays, 20k behind it.
    fn swing(level: f32, envelope: f32) -> (f32, f32) {
        let (sr, r) = (96000.0, 20e3);
        let mut v = Swing::new(2e6, 0.022e-6, 0.0, sr);
        let y: Vec<f32> = (0..9600).map(|i| envelope - r * v.next(level * (std::f32::consts::TAU * 5000.0 * i as f32 / sr).sin(), envelope, r)).collect();
        y[4800..].iter().fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(*y), b.max(*y)))
    }

    #[test]
    fn it_swings_between_the_envelope_and_almost_nothing() {
        let (low, high) = swing(0.3, 10.0);
        assert!((0.4..0.9).contains(&low) && high > 9.9, "{low} {high}");
        // at rest it conducts, so there is a level below which nothing gets through
        let (low, high) = swing(0.0, 10.0);
        assert!(high - low < 1e-3 && low < 1.3, "{low} {high}");
        // the loudness is the envelope's, not the sound's
        let peak = |l, e| { let (a, b) = swing(l, e); b - a };
        assert!((peak(0.3, 10.0) / peak(0.6, 10.0) - 1.0).abs() < 0.05);
        assert!((1.8..2.6).contains(&(peak(0.3, 10.0) / peak(0.3, 5.0))));
        // and the envelope's end is silent
        assert!(peak(0.3, 0.2) < 0.02 && peak(0.3, 0.0) == 0.0);
    }

    #[test]
    fn through_a_diode_a_small_envelope_still_gets_out() {
        let peak = |envelope: f32, diode: bool| {
            let (sr, r) = (96000.0, 20e3);
            let mut v = Swing::new(2e6, 0.022e-6, 0.0, sr);
            let y: Vec<f32> = (0..9600).map(|i| {
                let x = 0.3 * (std::f32::consts::TAU * 5000.0 * i as f32 / sr).sin();
                r * if diode { v.next_through_diode(x, envelope, r) } else { v.next(x, envelope, r) }
            }).collect();
            y[4800..].iter().fold(0.0f32, |a, y| a.max(*y))
        };
        // loud, both are alike
        assert!((peak(8.0, true) / peak(8.0, false) - 1.0).abs() < 0.05, "{} {}", peak(8.0, true), peak(8.0, false));
        // under 0.2 V the first stops, and this falls evenly in dB
        let [a, b, c] = [0.2, 0.15, 0.1].map(|e| peak(e, true));
        assert_eq!(peak(0.2, false), 0.0);
        assert!(a > 0.0 && ((b / a) / (c / b) - 1.0).abs() < 0.1, "{a} {b} {c}");
    }
}
