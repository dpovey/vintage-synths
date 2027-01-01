//! A tape that runs past several heads, for echo machines: a motor, the tape, and the heads that play it. The machine's own amplifiers are the caller's, as are its
//! head distances, so the same block serves a loop with fixed heads, a drum, or a head on a slide.
//!
//! The tape is kept by time, one value for each sample that was recorded, and beside it how far the tape had gone by then. A head plays what was recorded when the
//! tape stood its distance back. So the pitch bends by itself as the speed moves, and what was recorded at one speed plays wrongly at another, as on the machine.
//!
//! What a head loses depends on the wavelength on the tape and so on its speed: the gap's width, its distance from the magnetic layer, and the bumps in the bass where the
//! head's two edges pick up a little too.
//!
//! In each sample: `drive` the motor if the tape says it is `due`, ask each `Heads` for what comes `next`, then `record`.
//!
//! ```
//! use synth_dsp::tape_loop::{Head, Heads, Motor, Tape, Path};
//! const PATH: Path = Path { farthest: 0.1, slowest: 0.1, fastest: 0.4 };
//! let head = Head { spacing: 8e-6, gap: 9e-6, edges: 0.0, apart: 0.0, edge_blur: 0.0 };
//! let (mut tape, mut heads) = (Tape::new(&PATH, Motor { lag_s: 0.1, up: 0.1, down: 0.1 }, &[&head], 96_000.0), Heads::new(&head, &PATH, [0.02, 0.05], 96_000.0));
//! tape.start(0.2);
//! for i in 0..1000 {
//!     if tape.due() { tape.drive(0.2, 0.0) }
//!     let echo = heads.next(&tape, [1.0, 1.0]);
//!     tape.record((i as f32 * 0.01).sin() + 0.3 * echo);
//! }
//! ```
//!
//! Lengths are in metres and speeds in metres a second.
use crate::sinc::Sinc;
use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;

/// Samples between the moments at which the motor moves and the heads' places are worked out. In between all of it goes straight.
pub const KNOT: usize = 16;

/// What a play head loses of a wave, by its length on the tape.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// From the head to the magnetic layer, with all else that loses treble in the same way: the layer's thickness and what the bias erases.
    pub spacing: f64,
    pub gap: f64,
    /// The head's two edges, each half this share of the gap's sound turned over, and this far before and behind it. They lie further from the tape and so hear only its
    /// longest waves: as through Bessel's filter of the third order that comes late by this length of it.
    pub edges: f64,
    pub apart: f64,
    pub edge_blur: f64,
}
impl Head {
    /// What is left of a wave of `hz` at this speed, by the laws themselves.
    pub fn left(&self, hz: f64, speed: f64) -> f64 {
        let k = TAU * hz / speed;
        self.gap_and_spacing(k) * (1.0 - self.edges * (k * self.apart).cos() * bessel(k * self.edge_blur))
    }
    fn gap_and_spacing(&self, k: f64) -> f64 {
        let x = 0.5 * k * self.gap;
        (-k * self.spacing).exp() * if x < 1e-9 { 1.0 } else { x.sin() / x }
    }
    /// How far beyond its gap it has to read: to the edge, and as much further as the filter comes late.
    fn reach(&self) -> f64 {
        if self.edges == 0.0 { 0.0 } else { self.apart + self.edge_blur }
    }
    /// How many samples ahead of its gap it has to read: whole knots.
    fn ahead(&self, path: &Path, rate: f64) -> usize {
        // what moves the motor a little slower than its slowest
        let edges = self.reach() / (0.96 * path.slowest) * rate;
        (edges.ceil() as usize + half_taps(rate) + 2).next_multiple_of(KNOT)
    }
}

/// What is left behind Bessel's filter of the third order, 15 / (s^3 + 6 s^2 + 15 s + 15), which delays all that it passes alike: by 1.
fn bessel(x: f64) -> f64 {
    let x = x * x;
    (225.0 / (((x + 6.0) * x + 45.0) * x + 225.0)).sqrt()
}
/// The same as it runs: a one-pole filter and one of two.
#[derive(Clone, Copy, Default)]
struct Far {
    one: f32,
    two: [f32; 2],
    /// What goes on in a sample, for each of them.
    g: [f32; 2],
    share: f32,
}
impl Far {
    /// `late`: in samples.
    fn set(&mut self, late: f64) {
        self.g = [2.3222, 2.5415].map(|w| (0.5 * w / late).tan() as f32);
        self.g[0] /= 1.0 + self.g[0];
        self.share = 1.0 / (1.0 + self.g[1] * (self.g[1] + 1.4471));
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let by = (x - self.one) * self.g[0];
        let x = self.one + by;
        self.one = x + by;
        let (g, [a, b]) = (self.g[1], self.two);
        let first = self.share * (a + g * (x - b));
        let second = b + g * first;
        self.two = [2.0 * first - a, 2.0 * second - b];
        second
    }
}

/// How far the tape goes and how fast, so that there is room for it.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    /// From the recording head to the last one that plays.
    pub farthest: f64,
    pub slowest: f64,
    pub fastest: f64,
}

/// A motor that follows its control with a lag, and no faster than it can.
#[derive(Clone, Copy, Debug)]
pub struct Motor {
    pub lag_s: f64,
    /// Metres a second, each second.
    pub up: f64,
    pub down: f64,
}

/// What stays on the tape of what the recording head gives it, with a bias: straight for soft sounds, and never more than 2.74. A sine as high as 0.775 gets a third harmonic
/// of 1 %. It follows Langevin's curve, `3 / tanh(x) - 3 / x`, whose first two terms it has.
#[inline]
pub fn magnetised(x: f32) -> f32 {
    x / (1.0 + x * x * (2.0 / 15.0)).sqrt()
}

/// The tape and its motor.
pub struct Tape {
    rate: f64,
    motor: Motor,
    lag: f64,
    slowest: f64,
    speed: f64,
    /// What was recorded in each of the last samples, and how many there have been since the start.
    held: Box<[f32]>,
    now: usize,
    /// How far the tape has gone at each knot, up to the `newest`, which lies ahead of now as far as the heads read ahead.
    places: Box<[f64]>,
    newest: usize,
    ahead: usize,
}
impl Tape {
    /// `heads`: every kind of head that will play it.
    pub fn new(path: &Path, motor: Motor, heads: &[&Head], rate: f64) -> Self {
        let samples = path.farthest / (0.9 * path.slowest) * rate;
        let held = (samples as usize + 8 * KNOT).next_power_of_two();
        let ahead = heads.iter().map(|h| h.ahead(path, rate)).max().unwrap_or(0) / KNOT + 1;
        let mut tape = Self {
            rate, motor,
            lag: 1.0 - (-(KNOT as f64) / (motor.lag_s * rate)).exp(),
            slowest: 0.5 * path.slowest,
            speed: path.slowest,
            held: vec![0.0; held].into(),
            now: 0,
            places: vec![0.0; (held / KNOT).max(4 * ahead).next_power_of_two()].into(),
            newest: 0,
            ahead,
        };
        tape.start(path.slowest);
        tape
    }
    /// An empty tape that already runs at this speed.
    pub fn start(&mut self, speed: f64) {
        (self.speed, self.now, self.newest) = (speed.max(self.slowest), 0, 0);
        self.places[0] = 0.0;
        for _ in 0..self.ahead { self.roll(0.0) }
    }
    /// Whether it is time to `drive` the motor again: in every sixteenth sample, from the first on.
    #[inline]
    pub fn due(&self) -> bool {
        self.now % KNOT == 0
    }
    /// Moves the motor towards a speed. `sway`: how much faster the tape runs than the motor just now, as a share, for what the machine's parts add to it.
    pub fn drive(&mut self, goal: f64, sway: f64) {
        let most = KNOT as f64 / self.rate;
        let by = (goal - self.speed) * self.lag;
        self.speed = (self.speed + by.clamp(-self.motor.down * most, self.motor.up * most)).max(self.slowest);
        self.roll(sway);
    }
    fn roll(&mut self, sway: f64) {
        let place = self.place(self.newest) + self.speed * (1.0 + sway) * KNOT as f64 / self.rate;
        self.newest += 1;
        let mask = self.places.len() - 1;
        self.places[self.newest & mask] = place;
    }
    #[inline]
    fn place(&self, knot: usize) -> f64 {
        self.places[knot & (self.places.len() - 1)]
    }
    /// How fast the motor runs, as it will be when the heads get there: a moment ahead.
    pub fn speed(&self) -> f64 {
        self.speed
    }
    /// How far the tape has gone at the recording head, as of the last knot.
    pub fn gone(&self) -> f64 {
        self.place(self.now / KNOT)
    }
    /// The same for the newest knot, which is the one that `drive` moves.
    pub fn gone_ahead(&self) -> f64 {
        self.place(self.newest)
    }
    /// The speed of the tape at a knot.
    #[inline]
    fn speed_at(&self, knot: usize) -> f64 {
        (self.place(knot + 1) - self.place(knot)) * self.rate / KNOT as f64
    }
    /// The sample at which the tape was at `place`, which has to be before the newest knot, and the knot before it. `near`: a knot not far from there.
    fn when(&self, place: f64, near: usize) -> (f64, usize) {
        let oldest = (self.newest + 2).saturating_sub(self.places.len());
        let mut knot = near.clamp(oldest, self.newest - 1);
        if (place - self.place(knot)).abs() > 64.0 * (self.place(self.newest) - self.place(self.newest - 1)) {
            let (mut a, mut b) = (oldest, self.newest);
            while b - a > 1 {
                let middle = a + (b - a) / 2;
                if self.place(middle) <= place { a = middle } else { b = middle }
            }
            knot = a;
        }
        while knot > oldest && self.place(knot) > place { knot -= 1 }
        while knot + 2 <= self.newest && self.place(knot + 1) <= place { knot += 1 }
        let (a, b) = (self.place(knot), self.place(knot + 1));
        ((knot as f64 + (place - a) / (b - a)) * KNOT as f64, knot)
    }
    /// The last thing in a sample.
    #[inline]
    pub fn record(&mut self, x: f32) {
        let mask = self.held.len() - 1;
        self.held[self.now & mask] = x;
        self.now += 1;
    }
    /// What was recorded at a moment between two samples. Nothing was before the start.
    #[inline]
    fn read(&self, sample: f64) -> f32 {
        if sample < -(HALF as f64) { return 0.0 }
        let whole = sample.floor();
        let (mask, now, first) = (self.held.len() - 1, self.now as isize, whole as isize);
        READ.read((sample - whole) as f32, 1.0, |i| {
            let at = first + i;
            [if at >= 0 && at < now { self.held[at as usize & mask] } else { 0.0 }]
        })[0]
    }
}
/// Passes what lies below a third of the sample rate to within a tenth of a decibel.
const HALF: usize = 6;
static READ: LazyLock<Sinc> = LazyLock::new(|| Sinc::new(HALF, 6.0));

/// A millisecond and a half either way: what lies further from a head still adds 0.24 dB to the lowest notes at 12 cm/s, and 0.1 at 25.
fn half_taps(rate: f64) -> usize {
    ((1.5e-3 * rate) as usize).next_multiple_of(KNOT)
}
/// Speeds for which the filter is worked out beforehand.
const SPEEDS: usize = 24;
const LANES: usize = 8;

/// Equal play heads at several distances whose sounds go into one amplifier. Together they are filtered once.
pub struct Heads<const H: usize> {
    head: Head,
    rate: f64,
    distances: [f64; H],
    /// Near which knot each head last played, the sample it plays now, and how much further it goes in a sample.
    near: [usize; H],
    at: [f64; H],
    step: [f64; H],
    /// Samples by which it reads ahead: at all, and for the filter alone.
    ahead: usize,
    half: usize,
    /// What the gaps would hear without a loss, up to `ahead` from now and about as far back.
    plain: Box<[f32]>,
    /// The two edges' places against the gap, in samples, and their steps; then the filter that stands for their distance.
    edges: [f64; 2],
    edge_step: [f64; 2],
    far: Far,
    /// With the edges, twice over so that the filter finds its samples in a row.
    came: Box<[f32]>,
    place: usize,
    tables: Box<[f32]>,
    taps: Box<[f32]>,
    span: [f64; 2],
    started: bool,
}
impl<const H: usize> Heads<H> {
    /// Needs a rate at which the nearest head lies further off than it reads ahead: for the one in the example above from some 4 kHz on. A host's own rate may be lower.
    pub fn new(head: &Head, path: &Path, distances: [f64; H], rate: f64) -> Self {
        let (half, ahead) = (half_taps(rate), head.ahead(path, rate));
        let nearest = distances.iter().fold(f64::MAX, |a, b| a.min(*b));
        assert!(nearest / (1.04 * path.fastest) * rate > (ahead + HALF + 2) as f64, "a head this near would have to hear what isn't recorded yet");
        // two full turns of the filter's length, filled up to whole lanes
        let length = 2 * half + 1;
        let row = length.next_multiple_of(LANES);
        let span = [path.slowest.ln(), (path.fastest / path.slowest).ln()];
        // made here, and not when the sound first asks for it
        LazyLock::force(&READ);
        let mut tables = vec![0.0f32; row * SPEEDS];
        for (i, row) in tables.chunks_exact_mut(row).enumerate() {
            filter(head, (span[0] + span[1] * i as f64 / (SPEEDS - 1) as f64).exp(), rate, &mut row[..length]);
        }
        Self {
            head: *head, rate, distances, near: [0; H], at: [0.0; H], step: [0.0; H], ahead, half,
            plain: vec![0.0; (2 * ahead + 4).next_power_of_two()].into(),
            edges: [0.0; 2], edge_step: [0.0; 2], far: Far::default(),
            came: vec![0.0; 2 * row].into(), place: 0,
            tables: tables.into(), taps: vec![0.0; row].into(), span, started: false,
        }
    }
    /// Forgets what it has read. Call it when the tape starts again.
    pub fn clear(&mut self) {
        self.plain.fill(0.0);
        self.came.fill(0.0);
        (self.near, self.far, self.place, self.started) = ([0; H], Far::default(), 0, false);
    }
    /// For a head that is moved by hand.
    pub fn place_at(&mut self, distances: [f64; H]) {
        self.distances = distances;
    }
    /// Once in `KNOT` samples: how fast each head runs through what was recorded until the next time, and what it loses at this speed.
    fn knot(&mut self, tape: &Tape) {
        let first = (tape.now + self.ahead) / KNOT;
        debug_assert!(first < tape.newest, "the tape has to know of these heads, and to be driven");
        for h in 0..H {
            let (from, near) = tape.when(tape.place(first) - self.distances[h], self.near[h]);
            let (to, near) = tape.when(tape.place(first + 1) - self.distances[h], near);
            (self.at[h], self.step[h], self.near[h]) = (from, (to - from) / KNOT as f64, near);
        }
        let knot = (tape.now + self.half) / KNOT;
        let speeds = [tape.speed_at(knot), tape.speed_at(knot + 1)];
        if self.head.edges != 0.0 {
            let late = self.head.edge_blur;
            let places = speeds.map(|v| [late - self.head.apart, late + self.head.apart].map(|x| (x / v * self.rate).min((self.ahead - self.half - 2) as f64)));
            self.edges = places[0];
            self.edge_step = std::array::from_fn(|i| (places[1][i] - places[0][i]) / KNOT as f64);
            self.far.set(late / speeds[0] * self.rate);
        }
        let x = ((tape.speed_at(tape.now / KNOT).ln() - self.span[0]) / self.span[1]).clamp(0.0, 1.0) * (SPEEDS - 1) as f64;
        let i = (x as usize).min(SPEEDS - 2);
        let (t, row) = ((x - i as f64) as f32, self.taps.len());
        let (a, b) = self.tables[i * row..(i + 2) * row].split_at(row);
        for ((c, a), b) in self.taps.iter_mut().zip(a).zip(b) { *c = a + (b - a) * t }
    }
    /// What they give, each times its gain: how much of the tape's magnetism they see, not yet how fast that changes.
    #[inline]
    pub fn next(&mut self, tape: &Tape, gains: [f32; H]) -> f32 {
        if tape.now % KNOT == 0 || !self.started {
            self.knot(tape);
            // one that was left alone for a while may come in between
            let over = (tape.now % KNOT) as f64;
            for h in 0..H { self.at[h] += over * self.step[h] }
            self.started = true;
        }
        let mut sum = 0.0;
        for h in 0..H {
            if gains[h] != 0.0 { sum += gains[h] * tape.read(self.at[h]) }
            self.at[h] += self.step[h];
        }
        let mask = self.plain.len() - 1;
        self.plain[(tape.now + self.ahead) & mask] = sum;
        // what lies as far ahead as the filter reaches
        let mut x = self.plain[(tape.now + self.half) & mask];
        if self.head.edges != 0.0 {
            let mut both = 0.0;
            for (place, step) in self.edges.iter_mut().zip(self.edge_step) {
                // one of them lies behind, so not below zero
                let from = *place + (tape.now + self.half + self.plain.len()) as f64;
                let (whole, t) = (from as usize, from.fract() as f32);
                let (a, b) = (self.plain[whole & mask], self.plain[(whole + 1) & mask]);
                both += a + (b - a) * t;
                *place += step;
            }
            x -= 0.5 * self.head.edges as f32 * self.far.next(both);
        }
        let row = self.taps.len();
        // the newest is the last of the filter's, and what fills up the lanes lies behind it
        let length = 2 * self.half + 1;
        self.came[self.place] = x;
        self.came[self.place + row] = x;
        self.place = (self.place + 1) % row;
        let oldest = (self.place + row - length) % row;
        let mut lanes = [0.0f32; LANES];
        for (c, x) in self.taps.chunks_exact(LANES).zip(self.came[oldest..oldest + row].chunks_exact(LANES)) {
            for l in 0..LANES { lanes[l] += c[l] * x[l] }
        }
        lanes.iter().sum()
    }
}

/// A filter of this length, the same both ways in time, that loses what the head's gap and spacing lose at a speed.
fn filter(head: &Head, speed: f64, rate: f64, taps: &mut [f32]) {
    let half = taps.len() / 2;
    // from 341 kHz on it takes more, or its far ends would come round again
    let parts = (2 * half).max(1024);
    let left: Vec<f64> = (0..parts).map(|i| head.gap_and_spacing(PI * rate * (i as f64 + 0.5) / parts as f64 / speed)).collect();
    let one: Vec<f64> = (0..=half).map(|n| {
        let sum: f64 = left.iter().enumerate().map(|(i, h)| h * (PI * (i as f64 + 0.5) / parts as f64 * n as f64).cos()).sum();
        // its far ends fade out
        let end = ((2.0 * n as f64 / half as f64 - 1.0).max(0.0) * PI / 2.0).cos();
        sum * end * end
    }).collect();
    // as loud as the laws say above the lowest notes, not at 0 Hz: there the filter is too short
    for (i, t) in taps.iter_mut().enumerate() { *t = (one[i.abs_diff(half)] / parts as f64) as f32 }
}

#[cfg(test)]
#[path = "tape_loop_tests.rs"]
mod tests;
