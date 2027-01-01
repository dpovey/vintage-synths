//! What moves the two chips' clock: the DELAY knob, and a slow triangle that a diode turns into a few picofarads. The oscillator itself runs far too fast to be solved here, so this
//! goes through what `scripts/chip_echo_circuit.py clock` makes of it in ngspice. `notes/echo-eh78.md` has the sources.

/// Microseconds of the chips' clock, by the ohms of DELAY and the 5.6 k before it, which end at 105.6 k. The last row lies past that: DEPTH shortens the delay, and only a slower clock
/// than the original's keeps the longest ones in the middle of the swing. With no volts at the diode's capacitor, more for each volt, and for each volt squared. They go
/// within 0.4 % through ngspice's. Its timing capacitor is the one fitted value of this echo: 280 pF, where the drawing has 240.
const PERIODS: [(f64, [f64; 3]); 7] = [
    (5.6e3, [9.912, -0.2853, -0.0120]), (10e3, [16.350, -0.5462, -0.0039]), (20e3, [29.288, -1.0337, -0.0062]),
    (40e3, [52.460, -2.3146, -0.0055]), (70e3, [87.452, -6.0046, 0.1911]), (105.6e3, [131.842, -11.0105, 0.3281]),
    (130e3, [161.969, -14.1186, 0.3703]),
];
const LEAST: f64 = PERIODS[0].0;
const MOST: f64 = PERIODS[6].0;
/// Seconds of one period.
pub fn period(ohms: f64, volts: f64) -> f64 {
    let i = PERIODS.iter().rposition(|(o, _)| *o <= ohms).unwrap_or(0).min(PERIODS.len() - 2);
    let ((from, a), (to, b)) = (PERIODS[i], PERIODS[i + 1]);
    let t = (ohms - from) / (to - from);
    let at = |c: &[f64; 3]| c[0] + volts * (c[1] + volts * c[2]);
    1e-6 * (at(&a) * (1.0 - t) + at(&b) * t)
}
/// The ohms with which one period takes so many `seconds`, as far as the rows go.
pub fn ohms(seconds: f64, volts: f64) -> f64 {
    // in each part it is a straight line
    let i = PERIODS[1..6].iter().take_while(|(o, _)| period(*o, volts) < seconds).count();
    let (from, to) = (PERIODS[i].0, PERIODS[i + 1].0);
    let (a, b) = (period(from, volts), period(to, volts));
    (from + (to - from) * (seconds - a) / (b - a)).clamp(LEAST, MOST)
}

/// The triangle's volts over its rail, and by how much it turns in a second, with the switch at chorus and at vibrato; `slow` in the script. It rises a little faster than it falls,
/// as its square stops a volt from either end of the supply and the reference isn't in their middle.
const LOW: f64 = 0.82;
const HIGH: f64 = 2.59;
const HERTZ: [f64; 2] = [0.7256, 4.3064];
const RISING: f64 = 0.469;
/// Amperes that the diode sends into the 2.2 uF, and by how much less for each volt there.
const SENT: f64 = 60.2e-6;
const LESS: f64 = 11.7e-6;
const FARADS: f64 = 2.2e-6;

/// Siemens from CHORUS/VIBRATO's wiper to the 2.2 uF.
fn from_wiper(depth: f64) -> f64 {
    1.0 / (7.5e3 + 100e3 * depth * (1.0 - depth))
}
/// Where the 2.2 uF would come to rest with the triangle at `volts`.
fn rest(depth: f64, volts: f64) -> f64 {
    let g = from_wiper(depth);
    (depth * volts * g + SENT) / (g + LESS)
}
/// And in the middle of its swing.
pub fn middle(depth: f64) -> f64 {
    rest(depth, 0.5 * (LOW + HIGH))
}

#[derive(Clone, Copy)]
pub struct Slow {
    /// Where the triangle is in its round, and volts at the 2.2 uF.
    phase: f64,
    volts: f64,
}
impl Slow {
    /// Long after power on, with the triangle at its lowest.
    pub fn new(depth: f64) -> Self {
        Self { phase: 0.0, volts: middle(depth) }
    }
    fn triangle(&self) -> f64 {
        LOW + (HIGH - LOW) * if self.phase < RISING { self.phase / RISING } else { (1.0 - self.phase) / (1.0 - RISING) }
    }
    /// The volts so many seconds later.
    pub fn next(&mut self, depth: f64, vibrato: bool, seconds: f64) -> f64 {
        self.phase = (self.phase + HERTZ[vibrato as usize] * seconds).fract();
        let speed = (from_wiper(depth) + LESS) / FARADS;
        self.volts += (rest(depth, self.triangle()) - self.volts) * (1.0 - (-speed * seconds).exp());
        self.volts
    }
    /// Only the triangle goes on, while nothing plays.
    pub fn skip(&mut self, depth: f64, vibrato: bool, seconds: f64) {
        self.phase = (self.phase + HERTZ[vibrato as usize] * seconds).fract();
        self.volts = middle(depth);
    }
}
