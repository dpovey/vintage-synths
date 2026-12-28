//! The two envelopes of a bass voice and what an accent does to them, worked out from a circuit's voltages.
//!
//! A decay-only envelope opens the filter; the amplifier has a long fixed decay of its own, cut off by the gate. An accented note
//! does three things: the filter's envelope gets its shortest decay whatever the knob says; the same envelope is added to the
//! amplifier; and it charges a capacitor that also opens the filter. That capacitor takes longer to empty than a fast note lasts, so
//! accents in a row climb. The resonance control turns a second resistor in its path, which rounds that push and makes it
//! later. The gate cuts off the amplifier's own envelope, not what an accent adds, which ends with the filter's.

/// The knobs, 0..1 each as they turn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Knobs {
    pub env_mod: f32,
    pub decay: f32,
    pub accent: f32,
    pub resonance: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Contour {
    /// By how many times the cutoff is up from where its knob puts it, as a natural logarithm.
    pub cutoff: f32,
    /// 1 at the start of a plain note.
    pub level: f32,
}

#[derive(Clone)]
pub struct Accent {
    /// Seconds per sample.
    t: f32,
    gate: bool,
    accented: bool,
    /// The filter's envelope in volts, and as it arrives at the filter.
    env: f32,
    risen: f32,
    /// The capacitor accents charge, in volts from where it rests.
    held: f32,
    /// The accent on its way to the amplifier, in volts.
    push: f32,
    /// The amplifier's envelope: the voltage behind it, 12 at the start of a note, and how far the gate lets it through.
    body: f32,
    open: f32,
    /// Seconds since the gate closed.
    closed: f32,
    level: f32,
}

/// The envelope starts at 10 V and ends just above ground; the filter's rest is where it passes `BIAS`.
const PEAK: f32 = 10.0;
const FLOOR: f32 = 0.2;
const BIAS: f32 = 3.27;
/// A diode's drop.
const DROP: f32 = 0.6;
/// What the filter's base sees of a volt at each of its two inputs, over the thermal voltage: 4.545 k and 10 k against 469.1 k.
const PER_ENV: f32 = 4.545 / 469.1 / 0.02585;
const PER_SWEEP: f32 = 10.0 / 469.1 / 0.02585;
/// kilohm and microfarad, so their product is in milliseconds.
const POT: f32 = 50.0;
const LOAD: f32 = 100.0;
const SERIES: f32 = 47.0;
const CAPACITOR: f32 = 1.0;

/// A potentiometer that is at 15 % when it stands in the middle, as the ones marked A are.
#[inline]
pub fn audio_taper(x: f32) -> f32 {
    const TOP: f32 = 32.1;
    (TOP.powf(x.clamp(0.0, 1.0)) - 1.0) / (TOP - 1.0)
}
/// Seconds the filter's envelope takes to fall to 1/e. The shortest is between the 80 ms that the service notes' 200 ms
/// to a tenth come to and a recording's 100 to 120; the schematic's parts alone make it 68.
pub fn decay_s(knob: f32) -> f32 {
    0.09 + audio_taper(knob)
}

impl Accent {
    pub fn new(sample_rate: f32) -> Self {
        Self { t: 1.0 / sample_rate, gate: false, accented: false, env: FLOOR, risen: FLOOR, held: 0.0, push: 0.0, body: 0.0, open: 0.0, closed: 0.0, level: 0.0 }
    }
    /// A note starts; one that is slid to goes on instead, and none of this is called for it.
    pub fn trigger(&mut self, accented: bool) {
        (self.gate, self.accented) = (true, accented);
        (self.env, self.body) = (PEAK, 12.0);
    }
    pub fn release(&mut self) {
        if std::mem::take(&mut self.gate) { self.closed = 0.0 }
    }
    pub fn gate(&self) -> bool {
        self.gate
    }
    /// Nothing is left to hear.
    pub fn silent(&self) -> bool {
        !self.gate && self.level < 1e-5
    }

    pub fn next(&mut self, k: &Knobs) -> Contour {
        let t = self.t;
        let towards = |tau: f32| 1.0 - (-t / tau).exp();
        let decay = if self.accented { decay_s(0.0) } else { decay_s(k.decay) };
        self.env += (FLOOR - self.env) * towards(decay);
        // half a millisecond up, so that the start is no click
        self.risen = if self.env > self.risen { self.risen + (self.env - self.risen) * towards(0.0005) } else { self.env };
        let env = self.risen;
        let depth = (10.0 + POT * audio_taper(k.env_mod)) / (10.0 + POT);

        // the sweep: from the accent knob through a diode and a resistor to a node that the resonance knob puts nearer the capacitor
        // or nearer the source, and that the filter's input loads
        let from = if self.accented { k.accent * env - DROP - BIAS } else { -BIAS };
        let near = SERIES + POT * k.resonance + POT * k.accent * (1.0 - k.accent);
        let far = (POT * (1.0 - k.resonance)).max(0.1);
        let conducts = from > self.held * LOAD / (LOAD + far);
        let (g, drive) = if conducts { (1.0 / near + 1.0 / LOAD, from / near) } else { (1.0 / LOAD, 0.0) };
        let (aim, through) = (drive / g, 1.0 / g + far);
        let node = self.held + (aim - self.held) * far / through;
        self.held += (aim - self.held) * towards(1e-3 * through * CAPACITOR);
        let cutoff = depth * (env - BIAS) * PER_ENV + node * PER_SWEEP;

        // the amplifier: 48 microamps at the start of a plain note, and up to 126 more from the accent
        self.body += (0.0 - self.body) * towards(1.5);
        if self.gate {
            self.open = (self.open + t / 0.003).min(1.0);
        } else {
            self.closed += t;
            if self.closed > 0.004 { self.open = (self.open - t / 0.008).max(0.0) }
        }
        let aim = if self.accented { k.accent * env } else { 0.0 };
        self.push += (aim - self.push) * towards(0.00155);
        let accent = ((self.push - DROP - 0.7) / 69.0 / 0.048).max(0.0);
        let goal = (self.body - 1.3).max(0.0) / 10.7 * self.open + accent;
        self.level += (goal - self.level) * towards(0.0005);
        Contour { cutoff, level: self.level }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    const KNOBS: Knobs = Knobs { env_mod: 0.6, decay: 0.5, accent: 1.0, resonance: 0.7 };
    /// Notes of `step` seconds with the gate up for 7/12 of it; the highest cutoff and level in each.
    fn peaks(k: &Knobs, accents: &[bool], step: f32) -> Vec<Contour> {
        let mut a = Accent::new(SR);
        let n = (step * SR) as usize;
        accents.iter().map(|on| {
            a.trigger(*on);
            (0..n).fold(Contour { cutoff: f32::MIN, level: 0.0 }, |m, i| {
                if i == n * 7 / 12 { a.release() }
                let c = a.next(k);
                Contour { cutoff: m.cutoff.max(c.cutoff), level: m.level.max(c.level) }
            })
        }).collect()
    }

    #[test]
    fn quick_accents_climb_and_slow_ones_do_not() {
        let quick = peaks(&KNOBS, &[true; 6], 0.11);
        assert!(quick[1].cutoff > quick[0].cutoff + 0.08 && quick[2].cutoff > quick[1].cutoff + 0.02, "{quick:?}");
        assert!((quick[5].cutoff - quick[4].cutoff).abs() < 0.02, "it settles");
        let slow = peaks(&KNOBS, &[true; 3], 1.5);
        assert!((slow[2].cutoff - slow[0].cutoff).abs() < 0.01, "{slow:?}");
    }

    #[test]
    fn an_accent_is_louder_and_brighter_by_its_knob() {
        let plain = peaks(&KNOBS, &[false], 0.12)[0];
        assert!((0.9..=1.01).contains(&plain.level), "{plain:?}");
        let mut last = plain;
        for accent in [0.4, 0.7, 1.0] {
            let c = peaks(&Knobs { accent, ..KNOBS }, &[true], 0.12)[0];
            assert!(c.level > last.level && c.cutoff > last.cutoff - 0.05, "{accent}: {c:?} after {last:?}");
            last = c;
        }
        let db = 20.0 * (last.level / plain.level).log10();
        assert!((8.5..11.5).contains(&db), "{db} dB");
        // turned down, only the shorter decay is left
        let off = peaks(&Knobs { accent: 0.0, ..KNOBS }, &[true], 0.12)[0];
        assert!((off.level - plain.level).abs() < 0.01 && (off.cutoff - plain.cutoff).abs() < 0.05);
    }

    #[test]
    fn resonance_makes_the_push_later() {
        let peak_at = |resonance| {
            let mut a = Accent::new(SR);
            let k = Knobs { env_mod: 0.0, resonance, ..KNOBS };
            a.trigger(true);
            let y: Vec<f32> = (0..9600).map(|_| a.next(&k).cutoff).collect();
            (0..y.len()).max_by(|i, j| y[*i].total_cmp(&y[*j])).unwrap() as f32 / SR
        };
        assert!(peak_at(0.0) < 0.012 && peak_at(1.0) > 0.02, "{} {}", peak_at(0.0), peak_at(1.0));
    }

    #[test]
    fn decays_take_their_times() {
        // to 10 %, in the filter's envelope: the service notes give 200 ms to 2 s and more
        let fall = |decay, accented| {
            let mut a = Accent::new(SR);
            a.trigger(accented);
            (0..400_000).find(|_| { a.next(&Knobs { decay, ..KNOBS }); a.env < 0.1 * PEAK }).unwrap() as f32 / SR
        };
        assert!((0.19..0.23).contains(&fall(0.0, false)) && (2.2..2.8).contains(&fall(1.0, false)), "{} {}", fall(0.0, false), fall(1.0, false));
        assert_eq!(fall(1.0, true), fall(0.0, false));
        // a held note ends by itself
        let mut a = Accent::new(SR);
        a.trigger(false);
        let end = (0..400_000).find(|i| a.next(&KNOBS).level < 1e-3 && *i > 1000).unwrap() as f32 / SR;
        assert!((3.0..4.0).contains(&end), "{end}");
    }

    #[test]
    fn an_accent_ends_soon_after_its_gate() {
        let mut a = Accent::new(SR);
        a.trigger(true);
        let y: Vec<f32> = (0..12000).map(|i| { if i == 960 { a.release() } a.next(&KNOBS).level }).collect();
        assert!(y[2400] > 0.1 && y[11000..].iter().all(|l| *l < 1e-3), "{} {}", y[2400], y[11000]);
    }

    #[test]
    fn the_gate_closes_softly_and_in_time() {
        let mut a = Accent::new(SR);
        a.trigger(false);
        let mut last = 0.0;
        for i in 0..9600 {
            if i == 4800 { a.release() }
            let l = a.next(&KNOBS).level;
            assert!((l - last).abs() < 0.02, "a step at {i}");
            if i == 4800 + 150 { assert!(l > 0.8) }
            if i == 4800 + 800 { assert!(l < 1e-2, "{l}") }
            last = l;
        }
        assert!(a.silent());
    }

    #[test]
    fn more_envelope_lowers_the_rest_and_raises_the_peak() {
        let ends = |env_mod| {
            let mut a = Accent::new(SR);
            a.trigger(false);
            let y: Vec<f32> = (0..96000).map(|_| a.next(&Knobs { env_mod, decay: 0.0, ..KNOBS }).cutoff).collect();
            (y.iter().fold(f32::MIN, |m, x| m.max(*x)), y[95999])
        };
        let (little, much) = (ends(0.0), ends(1.0));
        assert!(much.0 > little.0 + 1.5 && much.1 < little.1 - 0.8, "{little:?} {much:?}");
    }
}
