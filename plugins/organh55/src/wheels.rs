//! The tone generator: 91 wheels on one shaft's gears, each with a magnet and a coil. They always turn, so every sine is always there, and none is ever in tune by itself.

/// Of 20 turns a second of the shaft, for the notes C to B: driving teeth over driven.
const GEARS: [(f64, f64); 12] = [
    (85.0, 104.0), (71.0, 82.0), (67.0, 73.0), (105.0, 108.0), (69.0, 67.0), (84.0, 77.0), (74.0, 64.0), (98.0, 80.0), (96.0, 74.0), (88.0, 64.0), (67.0, 46.0), (108.0, 70.0),
];
pub const WHEELS: usize = 91;
/// The twelve lowest have flat sides and so odd harmonics as well: the first five of those. Only the pedals play them.
pub const LOWEST: usize = 12;
pub const ODD: usize = 5;
/// Every sine there is: the wheels' own, then those harmonics, wheel by wheel.
pub const SINES: usize = WHEELS + LOWEST * ODD;

/// Peak to peak millivolts at the generator's terminals: the medians of ten B-3s with new capacitors, from Kon Zissis's measurements.
const MILLIVOLTS: [f64; WHEELS] = [
    59.2, 60.7, 60.0, 60.0, 61.6, 60.0, 61.6, 61.0, 58.0, 54.6, 51.7, 57.8, 15.0, 15.0, 13.8, 14.0, 13.5, 13.3, 12.7, 12.4, 12.6, 12.2, 12.0, 11.4, 11.3, 12.0, 11.5, 11.0, 11.3, 11.0,
    11.3, 10.7, 10.8, 11.3, 10.8, 11.0, 11.5, 12.2, 12.4, 12.2, 12.5, 12.4, 12.9, 12.9, 12.6, 12.9, 13.4, 13.4, 13.0, 12.1, 11.8, 12.8, 12.9, 13.5, 14.3, 14.4, 15.7, 15.3, 15.9, 15.9,
    16.7, 14.7, 15.2, 16.2, 16.9, 16.0, 16.4, 18.1, 16.5, 16.6, 18.2, 17.6, 16.8, 16.0, 17.0, 17.0, 16.3, 18.4, 16.6, 18.7, 17.3, 16.9, 17.2, 16.7, 18.3, 17.4, 17.2, 16.7, 17.4, 18.5,
    16.6,
];
/// Which of the twelve notes a wheel, counted from 0, belongs to. The last seven have 192 teeth, on the gears of F to B.
pub fn note(wheel: usize) -> usize {
    if wheel < 84 { wheel % 12 } else { wheel - 84 + 5 }
}
pub fn hertz(wheel: usize) -> f64 {
    let (driving, driven) = GEARS[note(wheel)];
    let teeth = if wheel < 84 { 2 << (wheel / 12) } else { 192 };
    20.0 * teeth as f64 * driving / driven
}
/// The hertz of each of the `SINES`.
pub fn all_hertz() -> [f64; SINES] {
    std::array::from_fn(|i| if i < WHEELS { hertz(i) } else { let i = i - WHEELS; hertz(i / ODD) * (2 * (i % ODD) + 3) as f64 })
}
/// The peak of a wheel's sine, in volts.
pub fn volts(wheel: usize) -> f64 { 0.5e-3 * MILLIVOLTS[wheel] }
/// Ohms behind it: fitted to what the service manual measures with one wheel at a time on a drawbar. The lowest have a resistor of 16 ohms across them.
pub fn ohms(wheel: usize) -> f64 {
    match wheel { 0..12 => 14.0, 12..43 => 4.0, 43..60 => 13.0, _ => 10.0 }
}

/// How much of every wheel gets into the wires of another one's contact, from what was measured of an M-100: most from those of the same note, which share its compartment,
/// and less the lower the tone.
pub fn leak(wheel: usize) -> f64 {
    const LEAK: f64 = 3.2e-3;
    LEAK * volts(wheel) * (hertz(wheel) / 800.0).powi(2).min(1.0)
}
/// Of that, what comes from a wheel of another note.
pub const OTHERS: f64 = 0.2;

/// Cosine and sine of every wheel, turned on step by step. They start each block at a phase that is counted in whole numbers, so they never drift.
pub struct Wheels {
    phase: [u64; SINES],
    step: [u64; SINES],
    turn: [[f32; SINES]; 2],
    now: [[f32; SINES]; 2],
}
impl Wheels {
    pub fn new(rate: f64) -> Self {
        let hz = all_hertz();
        let mut it = Self { phase: [0; SINES], step: [0; SINES], turn: [[0.0; SINES]; 2], now: [[0.0; SINES]; 2] };
        // where the wheels stand when the organ is switched on is chance
        let mut chance = synth_dsp::Noise::new(0x55);
        for i in 0..WHEELS { it.phase[i] = ((0.5 + 0.5 * chance.next() as f64) * 1.8e19) as u64 }
        for i in WHEELS..SINES { it.phase[i] = it.phase[(i - WHEELS) / ODD].wrapping_mul((2 * ((i - WHEELS) % ODD) + 3) as u64) }
        it.tune(&hz, rate, 1.0);
        it
    }
    /// The shaft's speed, as a share of what it should be.
    pub fn tune(&mut self, hz: &[f64; SINES], rate: f64, speed: f64) {
        for i in 0..SINES {
            let turns = (hz[i] * speed / rate).min(0.499);
            self.step[i] = (turns * 2f64.powi(64)) as u64;
            let (s, c) = (std::f64::consts::TAU * turns).sin_cos();
            (self.turn[0][i], self.turn[1][i]) = (c as f32, s as f32);
        }
        // the harmonics stay where they belong on their wheel
        for i in WHEELS..SINES { self.step[i] = self.step[(i - WHEELS) / ODD].wrapping_mul((2 * ((i - WHEELS) % ODD) + 3) as u64) }
    }
    /// Rounded afresh, before what `next` makes.
    pub fn begin(&mut self) {
        for i in 0..SINES {
            let (s, c) = (std::f64::consts::TAU * self.phase[i] as f64 / 2f64.powi(64)).sin_cos();
            (self.now[0][i], self.now[1][i]) = (c as f32, s as f32);
        }
    }
    /// So many steps go by.
    pub fn pass(&mut self, steps: usize) {
        for (p, s) in self.phase.iter_mut().zip(&self.step) { *p = p.wrapping_add(s.wrapping_mul(steps as u64)) }
    }
    /// The next step: what each of `K` rows of loudnesses makes of all sines together. `many`: how many of the sines are heard at all.
    #[inline]
    pub fn next<const K: usize>(&mut self, loud: &mut [Loud; K], many: usize) -> [f32; K] {
        const SIDE: usize = 8;
        let [cos, sin] = &mut self.now;
        let mut sums = [[0.0f32; SIDE]; K];
        let many = many.next_multiple_of(SIDE).min(SINES);
        let ends = many - many % SIDE;
        for at in (0..ends).step_by(SIDE) {
            let (c, s): (&mut [f32; SIDE], &mut [f32; SIDE]) = (cos[at..].first_chunk_mut().unwrap(), sin[at..].first_chunk_mut().unwrap());
            let (tc, ts): (&[f32; SIDE], &[f32; SIDE]) = (self.turn[0][at..].first_chunk().unwrap(), self.turn[1][at..].first_chunk().unwrap());
            for (loud, sum) in loud.iter_mut().zip(&mut sums) {
                let (now, by): (&mut [f32; SIDE], &[f32; SIDE]) = (loud.now[at..].first_chunk_mut().unwrap(), loud.by[at..].first_chunk().unwrap());
                for i in 0..SIDE { sum[i] += s[i] * now[i]; now[i] += by[i] }
            }
            for i in 0..SIDE { (c[i], s[i]) = (c[i] * tc[i] - s[i] * ts[i], c[i] * ts[i] + s[i] * tc[i]) }
        }
        for at in ends..many {
            for (loud, sum) in loud.iter_mut().zip(&mut sums) { sum[0] += sin[at] * loud.now[at]; loud.now[at] += loud.by[at] }
            (cos[at], sin[at]) = (cos[at] * self.turn[0][at] - sin[at] * self.turn[1][at], cos[at] * self.turn[1][at] + sin[at] * self.turn[0][at]);
        }
        sums.map(|s| s.iter().sum())
    }
}

/// How loud every sine is on one way, and on its way to where it will be.
pub struct Loud {
    now: [f32; SINES],
    by: [f32; SINES],
    to: [f32; SINES],
    left: usize,
}
impl Default for Loud {
    fn default() -> Self { Self { now: [0.0; SINES], by: [0.0; SINES], to: [0.0; SINES], left: 0 } }
}
impl Loud {
    /// To `to` in so many steps.
    pub fn go(&mut self, to: &[f32; SINES], steps: usize) {
        // there already
        if self.left == 0 && self.to == *to { return }
        self.to = *to;
        self.left = steps;
        for i in 0..SINES { self.by[i] = (to[i] - self.now[i]) / steps as f32 }
    }
    /// Steps until it is there, if it isn't.
    pub fn left(&self) -> Option<usize> { (self.left > 0).then_some(self.left) }
    /// After so many steps.
    pub fn pass(&mut self, steps: usize) {
        if self.left == 0 { return }
        self.left -= steps;
        if self.left == 0 { (self.now, self.by) = (self.to, [0.0; SINES]) }
    }
    pub fn silent(&self) -> bool { self.left == 0 && self.to.iter().all(|x| *x == 0.0) }
}
