//! Two operators: one bends the phase of the other, and may bend its own. How much is the index, which has an envelope to itself.
//! The scales are those of the six-operator synths, computed without their rounding.
use super::*;

/// What the operators' envelopes and phases are counted by in the original, whatever rate this runs at.
const CLOCK: f32 = 49096.0;
/// A level of 0 to 99, as steps of loudness.
const LEVELS: f32 = 99.0 * 32.0;
/// How far below full scale the top level is.
const TOP: i32 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairSet {
    /// The modulator's frequency over the carrier's.
    pub ratio: f32,
    /// 0..1, evenly in decibels as the original's output level of 0 to 99; full is 21 radians.
    pub index: f32,
    /// 0..1, the original's 0 to 7.
    pub feedback: f32,
    pub env: IndexEnvelope,
}

/// Of the index. It ends at the pace of its decay when the key is let go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IndexEnvelope {
    pub attack_s: f32,
    /// To fall by 48 dB.
    pub decay_s: f32,
    /// 0..1, a level like the index.
    pub sustain: f32,
}

impl IndexEnvelope {
    fn shape(&self) -> Shape {
        // steps to go: from where a rise starts to near the top, as if it went as fast as a fall, and in a fall
        let [attack, decay] = [rate(540.0, self.attack_s), rate(8.0 * STEPS as f32, self.decay_s)];
        let top = Envelope::TOP + 1 - TOP;
        let held = if self.sustain < 0.005 { Envelope::FLOOR } else { top - (LEVELS * (1.0 - self.sustain.min(1.0))) as i32 };
        Shape { rates: [attack, decay, decay, decay], levels: [top, held, held, Envelope::FLOOR] }
    }
}

/// The rate that covers so many steps in about this time. Rates are a fifth or so apart.
fn rate(steps: f32, seconds: f32) -> u8 {
    // in 1/2048 step a tick, a rate of 4n + m makes (4 + m) / 8 of 2^n
    let wanted = 8.0 * 2048.0 * steps / (seconds.max(1e-4) * CLOCK);
    (0..64u8).min_by(|a, b| {
        let off = |r: &u8| ((4 + r % 4) as f32 * (1u32 << (r / 4)) as f32 / wanted).log2().abs();
        off(a).total_cmp(&off(b))
    }).unwrap()
}

pub struct Pair {
    pure: &'static Pure,
    /// Of the carrier and the modulator, in cycles.
    phase: [f32; 2],
    env: Envelope,
    /// What the envelope's shape was made from.
    made: Option<(IndexEnvelope, Shape)>,
    /// The share of a tick that has passed, and what a sample adds.
    part: f32,
    ticks: f32,
    fed: [f32; 2],
    /// A coupling capacitor: equal pitches and feedback make a steady offset.
    coupling: (f32, f32),
    leak: f32,
    starts: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PairOut {
    /// -1 to 1.
    pub wave: f32,
    /// When a cycle of the carrier started during the sample: how long before its end, 0..1.
    pub wrap: Option<f32>,
}

impl Pair {
    /// `phase`: where in its cycle the carrier starts, 0..1.
    pub fn new(phase: f32, sample_rate: f32) -> Self {
        static PURE: LazyLock<Pure> = LazyLock::new(Pure::default);
        Self {
            pure: &PURE, phase: [phase, 0.0], env: Envelope::new(), made: None, part: 0.0, ticks: CLOCK / sample_rate, fed: [0.0; 2],
            coupling: (0.0, 0.0), leak: 1.0 - std::f32::consts::TAU * 5.0 / sample_rate, starts: Some(phase),
        }
    }
    /// A key starts the envelope from the bottom, and both operators as if they had set out together: a tone then has the same colour each time.
    pub fn start(&mut self, phase: f32) {
        (self.env, self.fed, self.coupling, self.starts) = (Envelope::new(), [0.0; 2], (0.0, 0.0), Some(phase));
        self.env.key(true);
    }
    /// The key goes down again or comes up; the envelope goes on from where it is.
    pub fn key(&mut self, down: bool) {
        self.env.key(down);
    }
    /// `dt`: the carrier's frequency over the sample rate.
    #[inline]
    pub fn next(&mut self, dt: f32, set: &PairSet) -> PairOut {
        if self.made.is_none_or(|m| m.0 != set.env) { self.made = Some((set.env, set.env.shape())) }
        let shape = &self.made.as_ref().unwrap().1;
        self.part += self.ticks;
        while self.part >= 1.0 {
            self.part -= 1.0;
            self.env.tick(shape);
        }
        if let Some(p) = self.starts.take() { self.phase = [p, (p * set.ratio).fract()] }

        let [carrier, modulator] = self.phase;
        let index = (-LEVELS / STEPS as f32 * (1.0 - set.index)).exp2() * (10.0 * set.index).min(1.0);
        let back = if set.feedback > 0.0 { ((7.0 * set.feedback).exp2() - 1.0) / 127.0 * (self.fed[0] + self.fed[1]) } else { 0.0 };
        let y = index * self.pure.sine(modulator + back, (Envelope::TOP + 1 - self.env.level()) as f32);
        self.fed = [self.fed[1], y];
        // an operator's full scale is four cycles of the next one's phase
        let x = self.pure.sine(carrier + 4.0 * y, 0.0);
        self.coupling = (x, x - self.coupling.0 + self.leak * self.coupling.1);

        self.phase[1] = (modulator + dt * set.ratio).fract();
        let on = carrier + dt;
        self.phase[0] = on.fract();
        PairOut { wave: self.coupling.1, wrap: (on >= 1.0).then(|| self.phase[0] / dt) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;
    const SET: PairSet = PairSet { ratio: 1.0, index: 0.7, feedback: 0.0, env: IndexEnvelope { attack_s: 0.001, decay_s: 1.0, sustain: 1.0 } };

    fn play(set: &PairSet, hz: f32, samples: usize) -> Vec<f32> {
        let mut p = Pair::new(0.0, SR);
        p.start(0.0);
        (0..samples).map(|_| p.next(hz / SR, set).wave).collect()
    }
    /// The level of the nth multiple of 100 Hz.
    fn part(x: &[f32], n: usize) -> f64 {
        let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
            let a = TAU * 100.0 * n as f64 * i as f64 / SR as f64;
            (re + *v as f64 * a.cos(), im + *v as f64 * a.sin())
        });
        2.0 * (re * re + im * im).sqrt() / x.len() as f64
    }
    /// Bessel function of the first kind, by its integral.
    fn bessel(n: i32, x: f64) -> f64 {
        (0..2000).map(|i| { let t = std::f64::consts::PI * (i as f64 + 0.5) / 2000.0; (n as f64 * t - x * t.sin()).cos() }).sum::<f64>() / 2000.0
    }

    #[test]
    fn the_side_bands_are_where_and_as_strong_as_the_index_says() {
        // a modulator three times the carrier's pitch leaves every side band apart
        let set = PairSet { ratio: 3.0, index: 0.75, ..SET };
        let x = play(&set, 100.0, 96000);
        let radians = TAU * 4.0 * (-(TOP as f64) / 256.0 - 99.0 / 8.0 * 0.25).exp2();
        assert!((2.0..3.0).contains(&radians), "{radians}");
        for (n, order) in [(1, 0), (4, 1), (2, -1), (7, 2), (5, -2)] {
            let (got, want) = (part(&x[48000..], n), bessel(order, radians).abs());
            assert!((got - want).abs() < 0.02, "{n}00 Hz: {got} {want}");
        }
        assert!(part(&x[48000..], 3) < 0.005);
    }

    #[test]
    fn no_index_is_a_sine_and_feedback_alone_changes_nothing_then() {
        for feedback in [0.0, 1.0] {
            let x = play(&PairSet { index: 0.0, feedback, ..SET }, 100.0, 48000);
            assert!((part(&x[24000..], 1) - 1.0).abs() < 0.01 && part(&x[24000..], 2) < 1e-3);
        }
        let loud = |feedback| (4..20).map(|n| part(&play(&PairSet { feedback, index: 0.65, ..SET }, 100.0, 48000)[24000..], n)).sum::<f64>();
        assert!(loud(1.0) > 2.0 * loud(0.0), "{} {}", loud(1.0), loud(0.0));
    }

    #[test]
    fn the_index_falls_in_its_time_and_ends_when_let_go() {
        for (decay_s, sr) in [(0.1, SR), (1.0, SR), (1.0, 44100.0)] {
            let set = PairSet { env: IndexEnvelope { decay_s, sustain: 0.0, ..SET.env }, ..SET };
            let mut p = Pair::new(0.0, sr);
            p.start(0.0);
            let top = (0..sr as usize / 50).map(|_| { p.next(0.001, &set); p.env.level() }).max().unwrap();
            assert_eq!(top, 4032);
            let falls = (0..).find(|_| { p.next(0.001, &set); p.env.level() <= top - 2048 }).unwrap() as f32 / sr;
            assert!((0.8 * decay_s..1.2 * decay_s).contains(&(falls + 0.01)), "{decay_s}: {falls}");
        }
        let mut p = Pair::new(0.0, SR);
        p.start(0.0);
        let set = PairSet { env: IndexEnvelope { decay_s: 0.1, ..SET.env }, ..SET };
        (0..96000).for_each(|_| { p.next(0.001, &set); });
        assert_eq!(p.env.level(), 4032);
        p.key(false);
        (0..48000).for_each(|_| { p.next(0.001, &set); });
        assert_eq!(p.env.level(), Envelope::FLOOR);
    }

    #[test]
    fn stays_within_bounds_whatever_it_is_set_to() {
        for ratio in [0.5, 1.99, 31.0, 61.69] {
            for (index, feedback) in [(1.0, 1.0), (1.0, 0.0), (0.3, 1.0)] {
                for dt in [1e-4, 0.01, 0.45] {
                    let mut p = Pair::new(0.3, SR);
                    p.start(0.3);
                    let set = PairSet { ratio, index, feedback, env: IndexEnvelope { attack_s: 0.0, decay_s: 0.0, sustain: 1.0 } };
                    assert!((0..20000).all(|_| p.next(dt, &set).wave.abs() < 2.1), "{set:?} {dt}");
                }
            }
        }
    }
}
