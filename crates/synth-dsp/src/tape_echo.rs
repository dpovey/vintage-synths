//! Echo-R77: a tape echo with a chorus and a spring, after the Roland RE-301 as its service notes of 1977 draw it. `tape_echo/circuits.rs` has the amplifiers, `tape_loop` the
//! tape, and this file what moves them: the knobs, the motor, the chorus's clock and the noise gates. `notes/echo-r77.md` has the sources, and says what is assumed.
//!
//! It is one machine with one input, so a stereo sound goes in as the sum of its sides. In silence only the tape, its motor and the slow oscillators go on, once nothing has been
//! heard for longer than any head is away: a shorter gap may be one between two repeats.
use crate::{
    Noise,
    bucket::{Buckets, Chip},
    circuit::Filter,
    oversample::Doubled,
    springs::Springs,
    steps::Steps,
    tape_loop::{Head, Heads, KNOT, Motor, Path, Tape, magnetised},
    taper::audio_taper,
    value::Position,
};
use circuits::{POTS, Pots, RAIL};
use std::f64::consts::TAU;

// where nothing bends, two of a list's four steps have nothing to do
#[allow(unused_variables)]
mod board_written;
mod circuits;
#[allow(unused_variables)]
mod record_written;
#[allow(unused_variables)]
mod tone_written;

/// The machine's own rate is at least this, by doubling the host's as often as that takes: at a few kilohertz the nearest head would have to play what isn't recorded yet.
const LEAST_RATE: f64 = 80e3;
/// Volts after the mixer for a full-scale host sample. 0 VU, 1 V rms, is a sine with its peaks at -11 dBFS.
const VOLTS: f32 = 5.0;
/// What a play head loses, fitted to a measurement of an RE-201, which has the same heads: see the note.
pub const HEAD: Head = Head { spacing: 7.82e-6, gap: 9.03e-6, edges: 0.21, apart: 2.57e-3, edge_blur: 460e-6 };
/// The three echo heads' distances from the recording head, by the delays in the service notes: as 3 to 6 to 16. And the one before the erasing head, a whole loop later.
pub const FAR: f64 = 85.33e-3;
pub const HEADS: [f64; 3] = [FAR * 3.0 / 16.0, FAR * 3.0 / 8.0, FAR];
const AGAIN: f64 = 4.06;
/// Seconds to the third head, at the fastest and the slowest.
pub const TIMES: [f64; 2] = [0.210, 0.720];
const PATH: Path = Path { farthest: AGAIN, slowest: FAR / TIMES[1], fastest: FAR / TIMES[0] };
/// Fitted to how long an RE-201 takes from one end to the other. It has the same motor.
const MOTOR: Motor = Motor { lag_s: 0.15, up: 0.085, down: 0.070 };
/// The tape's volume for a volt at the recording head, and the trimmers of the three heads: see `the_levels_are_those_of_the_service_notes`.
const ONTO_TAPE: f32 = 0.64;
const PLAYED: f32 = 2.357;
/// How loud a head is when as many play together, as they share one resistor network: each gives through 84 k with its trimmer in the middle and has 330 k to ground before its
/// switch (R100, R106, R114), and behind the switches are 330 k and twice 220 k.
const SHARED: [f32; 4] = [1.0, 1.0, 0.644, 0.475];
/// What the spring and its two transducers leave of the sound.
const SPRING: f32 = 0.00195;

/// Which heads play. `One` is the nearest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { One, Two, Three, OneTwo, TwoThree, All }
impl Position for Mode {
    const ALL: &'static [Self] = &[Self::One, Self::Two, Self::Three, Self::OneTwo, Self::TwoThree, Self::All];
}
impl Mode {
    pub fn heads(self) -> [bool; 3] {
        match self {
            Self::One => [true, false, false],
            Self::Two => [false, true, false],
            Self::Three => [false, false, true],
            Self::OneTwo => [true, true, false],
            Self::TwoThree => [false, true, true],
            Self::All => [true; 3],
        }
    }
    /// Seconds to the farthest head that plays, for one to the third.
    pub fn longest(self, third: f64) -> f64 {
        third * match self { Self::One => 3.0 / 16.0, Self::Two | Self::OneTwo => 3.0 / 8.0, _ => 1.0 }
    }
}
/// The time to the third head with which the farthest one that plays repeats after so many `seconds`, or after half or double that and so on, until the motor can do it: it
/// reaches every length so, as its range is more than an octave.
pub fn in_time(seconds: f64, mode: Mode) -> f64 {
    let mut third = seconds.clamp(1e-3, 1e3) / mode.longest(1.0);
    while third > TIMES[1] { third /= 2.0 }
    while third < TIMES[0] { third *= 2.0 }
    third
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Times the sound that comes in.
    pub input: f32,
    pub direct: bool,
    pub chorus: bool,
    /// CHORUS INTENSITY, which is how fast it goes.
    pub chorus_rate: f32,
    pub echo: bool,
    pub mode: Mode,
    pub volume: f32,
    /// Seconds to the third head.
    pub time: f64,
    pub intensity: f32,
    /// Nothing goes back to the recording head.
    pub single: bool,
    pub sound_on_sound: bool,
    pub reverb: f32,
    /// 0.5 is flat.
    pub bass: f32,
    pub treble: f32,
    /// A plug in each output: the direct sound and the reverb left, the echo right.
    pub split: bool,
    /// An old tape: 0 is a new one without noise.
    pub wear: f32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            input: 1.0, direct: true, chorus: false, chorus_rate: 0.5, echo: true, mode: Mode::Three, volume: 0.5, time: 0.32, intensity: 0.35, single: false,
            sound_on_sound: false, reverb: 0.0, bass: 0.5, treble: 0.5, split: false, wear: 0.0,
        }
    }
}

/// What glides when a switch is thrown, in a few milliseconds.
#[derive(Clone, Copy, PartialEq, Default)]
#[repr(usize)]
enum Glide { #[default] Input, Direct, Chorus, Head1, Head2, Head3, Back, Again, Split }
const GLIDES: usize = Glide::Split as usize + 1;

/// The limiter before the delay chip, IC5a with a lamp and a resistor that sees it.
#[derive(Clone, Copy, Default)]
struct Limiter {
    /// Volts at C8, and siemens of the resistor.
    held: f32,
    seen: f32,
}
impl Limiter {
    #[inline]
    fn next(&mut self, volts: f32, seconds: f32) -> f32 {
        let y = (volts / (1.0 + 100e3 * self.seen) * (1.0 + 56.0 / 33.0)).clamp(-RAIL, RAIL);
        // D2 through R29 into 1 uF, which R35 and R36 empty
        let into = (y - 0.6 - self.held).max(0.0) / 10e3 - self.held / 430e3;
        self.held += into * seconds / 1e-6;
        // Q4 opens at 0.6 V on its base and lights the lamp with up to 1.25 mA
        let lamp = (200.0 * ((self.held - 0.6) / 330e3 - 0.6 / 100e3)).clamp(0.0, 1.25e-3);
        // the cell's own law and its two speeds aren't in the notes: a common one's
        let goal = 1e-3 * (lamp / 5e-3).powf(0.9);
        self.seen += (goal - self.seen) * seconds / if goal > self.seen { 0.015 } else { 0.08 };
        y
    }
}

/// What shuts the noise gates, IC13b to C61: all that is going on, loud and rectified.
#[derive(Clone, Copy, Default)]
struct Watch {
    low: [f32; 2],
    /// Volts across C59 and C60, and what the gates get.
    coupled: f32,
    held: f32,
    shut: f32,
}
impl Watch {
    #[inline]
    fn next(&mut self, all: f32, seconds: f32) {
        self.low[0] += (all - self.low[0]) * (seconds * 21_277.0).min(1.0);
        // R133 and R132, then IC14
        self.low[1] += (self.low[0] * 0.319 * 331.0 - self.low[1]) * (seconds * 30_303.0).min(1.0);
        let y = self.low[1].clamp(-RAIL, RAIL);
        // D17 and D18 double the voltage, from 0.47 uF into 1 uF
        if y - self.coupled > 0.6 { self.coupled = y - 0.6 }
        let down = -(y - self.coupled) - 0.6;
        if down > self.held {
            let by = (down - self.held) * 0.32;
            self.held += by;
            self.coupled -= by / 0.47;
        }
        self.held -= self.held / 430e3 * seconds / 1e-6;
        self.shut += (self.held * 0.767 - self.shut) * (seconds / 1.69e-3).min(1.0);
    }
    /// How much the gates conduct, 0 to 1: what volts shut a 2SK68A is assumed.
    fn open(&self) -> f64 {
        (1.0 - self.shut as f64 / 0.8).clamp(0.0, 1.0)
    }
}

/// What sways the motor and the chorus's clock: three slow oscillators' volts.
#[derive(Clone, Copy, Default)]
struct Slow {
    /// IC11c's triangle and its way, and what D26 sees behind C24.
    triangle: f64,
    down: bool,
    clock: f64,
    /// IC11b's capacitor.
    sway: f64,
    falling: bool,
    /// C304, in the recording amplifier's control.
    equal: f64,
}
/// Where the triangle turns, and the chip's slowest and fastest steps, in seconds.
const TURNS: f64 = 9.47;
const LEAST: f64 = 3.9e-6;
impl Slow {
    /// A knot later. Gives how long one period of the chip's clock is.
    fn clock(&mut self, s: &Settings, seconds: f64) -> f64 {
        // 13.6 V through R70 and R71, and VR4, a pot with a reversed logarithmic taper
        let slope = 1.236 / ((42.1e3 + 1e6 * audio_taper(1.0 - s.chorus_rate) as f64) * 1e-6);
        if !s.chorus { self.down = true }
        self.triangle += if self.down { -slope } else { slope } * seconds;
        if s.chorus {
            // from the end where it waits it turns as soon as it may
            if self.triangle < -TURNS { self.down = false } else if self.triangle > TURNS { self.down = true }
        } else { self.triangle = self.triangle.max(-RAIL as f64) }
        // R66 and R67, and C24
        self.clock += ((self.triangle - 14.5) / 2.0 - self.clock) * (1.0 - (-seconds / 1.1e-3).exp());
        // IC9a runs up and down by 0.604 V in a microsecond, between where R63 meets R64 and R65; D26 moves one of the two. IC10 halves it. The gates' own delay is assumed
        let swing = 2.861 + 56.0 / 120.0 * ((self.clock + 0.6).min(-1.12) + 7.25);
        (4e-6 * swing / 0.604 + 1.2e-6).max(LEAST)
    }
    /// How much faster the motor is asked to go, as a share.
    fn sways(&mut self, s: &Settings, seconds: f64) -> f64 {
        // a capacitor of 10 uF behind 100 k, between 22/122 of the supply either way
        let (rail, turn) = (RAIL as f64, RAIL as f64 * 22.0 / 122.0);
        self.sway += (if self.falling { -rail } else { rail } - self.sway) * (1.0 - (-seconds / 1.0).exp());
        if self.sway.abs() > turn { self.falling = self.sway > 0.0 }
        let always = 0.0023 * self.sway / turn;
        // Q14 takes the chorus's triangle away with repeats or sound on sound, and Q15 and Q16 most of it with the far heads
        if !s.chorus || !s.single || s.sound_on_sound { return always }
        let [_, second, third] = s.mode.heads();
        let ohms = 1.0 / (1.0 / 15e3 + if second { 1.0 / 15e3 } else { 0.0 } + if third { 1.0 / 3.3e3 } else { 0.0 });
        always + 0.024 * self.triangle / TURNS * ohms / 15e3
    }
    /// Amperes that control IC7: less as the motor's generator gives more.
    fn treble(&mut self, speed: f64, seconds: f64) -> f64 {
        let generator = 2.0 + 5.5 * (speed - PATH.slowest) / (PATH.fastest - PATH.slowest);
        let goal = (-150.0 / 56.0 * generator).max(-RAIL as f64);
        self.equal += (goal - self.equal) * (1.0 - (-seconds / 0.15).exp());
        circuits::treble_amperes(self.equal)
    }
}
/// How unevenly the tape runs past the heads, as a share of its speed, whatever the motor is asked: a shaft and a roller that aren't quite round, and the tape's own drag.
/// The notes give no number, so these are assumed for a machine in good order.
fn flutter(gone: f64, seconds: f64, wear: f64) -> f64 {
    let parts = [(0.0003, gone / 0.0126), (0.0003, gone / 0.063), (0.0004, 0.31 * seconds), (0.0003, 0.83 * seconds + 0.3)];
    parts.iter().map(|(size, turns)| size * (TAU * turns).sin()).sum::<f64>() * (1.0 + 7.0 * wear)
}

pub struct TapeEcho {
    rate: f64,
    /// For a host below `LEAST_RATE`, from its rate up: each time the way up, and two ways down.
    doubled: Vec<[Doubled; 3]>,
    settings: Settings,
    fresh: bool,
    tape: Tape,
    heads: Heads<3>,
    again: Heads<1>,
    again_on: bool,
    record: Steps<1>,
    play: [Filter<1, 1>; 2],
    board: Steps<1>,
    tone: Steps<2>,
    jacks: [Filter<3, 2>; 2],
    limiter: Limiter,
    filters: [Filter<1, 1>; 2],
    chip: Buckets<1>,
    /// Seconds of the chip's clock, and how it goes on.
    period: [f64; 2],
    springs: Springs,
    spring_out: Filter<1, 1>,
    /// Below 34 Hz, the sample that waits for its second, and the last two sums.
    spring: [f32; 4],
    watch: Watch,
    slow: Slow,
    glide: [f32; GLIDES],
    glide_k: f32,
    pots: Pots,
    tones: [f64; 2],
    pot_k: f64,
    /// ECHO VOLUME's wiper, for the spring.
    wiper: f32,
    hiss: Noise,
    splice: f32,
    steps: usize,
    vu: f32,
    peak: f32,
    /// Samples of the machine's rate since it last made a sound, and after how many it rests.
    quiet: usize,
    enough: usize,
    asleep: bool,
}
/// INTENSITY from which the echo of one head may go on by itself at the motor's worst speed, which is near 500 ms.
const ONSET: f32 = 0.435;
/// What is softer than this everywhere is silence: 140 dB below full scale, and 137 below 0 VU on the tape.
const QUIET: f32 = 1e-7;

impl TapeEcho {
    pub fn new(sample_rate: f32) -> Self {
        // a host's rate may be anything, and one of none is no rate
        let (mut rate, mut doubled) = (sample_rate.max(1.0) as f64, vec![]);
        while rate < LEAST_RATE { rate *= 2.0; doubled.push(Default::default()) }
        let seconds = |s: f64| 1.0 - (-1.0 / (s * rate)).exp();
        Self {
            rate,
            doubled,
            settings: Settings::default(),
            fresh: true,
            tape: Tape::new(&PATH, MOTOR, &[&HEAD], rate),
            heads: Heads::new(&HEAD, &PATH, HEADS, rate),
            again: Heads::new(&HEAD, &PATH, [AGAIN], rate),
            again_on: false,
            record: circuits::record(rate),
            play: [circuits::play(rate), circuits::play(rate)],
            board: circuits::board(rate),
            tone: circuits::tone(rate),
            jacks: [circuits::jacks(true, rate), circuits::jacks(false, rate)],
            limiter: Limiter::default(),
            filters: [circuits::before_chip(rate), circuits::after_chip(rate)],
            // its data sheet's family is that of the MN3007, with half the stages
            chip: Buckets::new(&Chip { stages: 512, spill: [0.05, 0.0], ..Chip::MN3007 }, rate),
            period: [LEAST, 0.0],
            springs: Springs::new(rate as f32 / 2.0, [0.033, 0.041], 2.0),
            spring_out: circuits::after_spring(rate),
            spring: [0.0; 4],
            watch: Watch::default(),
            slow: Slow::default(),
            glide: [0.0; GLIDES],
            glide_k: seconds(3e-3) as f32,
            pots: Pots { intensity: 0.0, echo: 0.0, reverb: 0.0, gate: 1.0 },
            tones: [0.5; 2],
            pot_k: 1.0 - (-(KNOT as f64) / (8e-3 * rate)).exp(),
            wiper: 0.0,
            hiss: Noise::new(0x5eed_0301),
            splice: 1.0,
            steps: 0,
            vu: 0.0,
            peak: 0.0,
            quiet: 0,
            enough: usize::MAX,
            asleep: false,
        }
    }
    /// An empty tape, and every oscillator where it starts. The motor and the knobs are at once where the next settings want them.
    pub fn clear(&mut self) {
        (self.fresh, self.quiet, self.asleep) = (true, 0, false);
        self.doubled.iter_mut().flatten().for_each(Doubled::clear);
        self.heads.clear();
        self.again.clear();
        self.record.reset();
        self.board.reset();
        self.tone.reset();
        self.play.iter_mut().chain(&mut self.filters).for_each(Filter::reset);
        self.jacks.iter_mut().for_each(Filter::reset);
        self.spring_out.reset();
        // not `clear`, as its clock would go on
        self.chip.renew();
        self.springs.clear();
        (self.limiter, self.watch, self.slow, self.spring) = (Limiter::default(), Watch::default(), Slow::default(), [0.0; 4]);
        (self.wiper, self.hiss, self.splice, self.steps, self.vu, self.peak, self.again_on) = (0.0, Noise::new(0x5eed_0301), 1.0, 0, 0.0, 0.0, false);
    }
    fn goals(&self) -> [f32; GLIDES] {
        let s = &self.settings;
        let on = |x: bool| x as u8 as f32;
        let heads = s.mode.heads();
        let loud = if s.echo { SHARED[heads.iter().filter(|h| **h).count()] } else { 0.0 };
        let [first, second, third] = heads.map(|h| on(h) * loud);
        // IC6a's gain: the chorus makes the direct sound softer, as Q11 puts R8 beside R7
        let direct = on(s.direct) * if s.chorus { 0.23 } else { 0.39 };
        [s.input, direct, on(s.chorus), first, second, third, on(!s.single), on(s.sound_on_sound), on(s.split)]
    }
    fn speed(&self) -> f64 {
        FAR / self.settings.time.clamp(TIMES[0], TIMES[1])
    }
    fn begin(&mut self) {
        let s = self.settings;
        self.tape.start(self.speed());
        self.glide = self.goals();
        (self.pots, self.tones) = (Pots { intensity: s.intensity as f64, echo: s.volume as f64, reverb: s.reverb as f64, gate: 1.0 }, [s.bass as f64, s.treble as f64]);
        self.turn_board();
        self.turn_tone();
        // the chorus's clock has long come to where it waits
        (self.slow.triangle, self.slow.clock, self.slow.equal) = (0.0, -7.25, 0.0);
        if !s.chorus { (self.slow.triangle, self.slow.clock) = (-RAIL as f64, (-RAIL as f64 - 14.5) / 2.0) }
        for _ in 0..3 { self.slow.treble(self.speed(), 10.0); }
        self.period = [self.slow.clock(&s, 0.0), 0.0];
        self.fresh = false;
    }
    fn turn_board(&mut self) {
        let sizes: [f64; POTS] = self.pots.sizes();
        for (i, x) in sizes.into_iter().enumerate() { self.board.size(i, 0, x) }
    }
    fn turn_tone(&mut self) {
        for (i, x) in circuits::tone_sizes(self.tones[0], self.tones[1]).into_iter().enumerate() { for side in 0..2 { self.tone.size(i, side, x) } }
    }

    /// Once in sixteen samples: all that moves slowly.
    fn knot(&mut self) {
        let s = self.settings;
        let seconds = KNOT as f64 / self.rate;
        let ease = |x: &mut f64, goal: f32| {
            let by = goal as f64 - *x;
            *x = if by.abs() < 1e-4 { goal as f64 } else { *x + by * self.pot_k };
        };
        let (pots, tones) = (self.pots, self.tones);
        ease(&mut self.pots.intensity, s.intensity);
        ease(&mut self.pots.echo, s.volume);
        ease(&mut self.pots.reverb, s.reverb);
        ease(&mut self.tones[0], s.bass);
        ease(&mut self.tones[1], s.treble);
        self.pots.gate = self.watch.open();
        if self.pots != pots { self.turn_board() }
        if self.tones != tones { self.turn_tone() }

        let period = self.slow.clock(&s, seconds);
        self.period[1] = (period - self.period[0]) / KNOT as f64;
        let goal = self.speed() * (1.0 + self.slow.sways(&s, seconds));
        let time = (self.steps / KNOT) as f64 * seconds;
        self.tape.drive(goal, flutter(self.tape.gone_ahead(), time, s.wear as f64));
        let amperes = self.slow.treble(self.tape.speed(), seconds);
        self.record.size(0, 0, amperes);
        // the splice goes past the recording head once in a round, and lifts the tape off it for 8 mm
        let past = (self.tape.gone() / (AGAIN + 0.05)).fract() * (AGAIN + 0.05) - 0.5;
        self.splice = if past.abs() < 4e-3 { 1.0 - 0.8 * s.wear * (past / 4e-3 * std::f64::consts::FRAC_PI_2).cos() as f32 } else { 1.0 };
        let (goals, glide) = (self.goals(), &mut self.glide);
        for (x, goal) in glide.iter_mut().zip(goals) { if (*x - goal).abs() < 1e-5 { *x = goal } }
        let again = s.sound_on_sound || glide[Glide::Again as usize] != 0.0;
        if again != self.again_on {
            self.again_on = again;
            if again { self.again.clear(); self.play[1].reset() }
        }
        self.vu *= 1.0 - (seconds / 0.065) as f32;
        self.peak *= 1.0 - (seconds / 0.15) as f32;
    }

    /// One sample of the machine's own rate.
    #[inline]
    fn step(&mut self, x: f32, goals: &[f32; GLIDES]) -> [f32; 2] {
        if self.tape.due() { self.knot() }
        self.steps += 1;
        for (x, goal) in self.glide.iter_mut().zip(goals) { *x += (goal - *x) * self.glide_k }
        let g = self.glide;
        let is = |i: Glide| g[i as usize];
        let seconds = (1.0 / self.rate) as f32;

        let mix = (x * is(Glide::Input) * VOLTS).clamp(-RAIL, RAIL);
        self.vu += mix.abs() * seconds / 0.065 * 1.1107;
        self.peak = self.peak.max(mix.abs());

        let flux = self.heads.next(&self.tape, [is(Glide::Head1), is(Glide::Head2), is(Glide::Head3)]);
        let [echo] = self.play[0].process([flux * PLAYED]);
        let again = if self.again_on {
            let flux = self.again.next(&self.tape, [1.0]);
            self.play[1].process([flux * PLAYED])[0].clamp(-RAIL, RAIL) * is(Glide::Again)
        } else { 0.0 };

        // the chorus always runs, as the spring hears it before its switch
        let [into] = self.filters[0].process([self.limiter.next(mix, seconds)]);
        self.period[0] += self.period[1];
        let [wet] = self.chip.out(1.0 / self.period[0]);
        self.chip.put([into]);
        // VR13 stands between the chip's two outputs, with R50 behind it
        let [chorus] = self.filters[1].process([wet * 0.89]);

        let reverb = self.reverb(chorus);
        let board = &mut self.board;
        for (i, x) in [echo.clamp(-RAIL, RAIL), again, chorus * is(Glide::Chorus), reverb].into_iter().enumerate() { board.input(i, 0, x as f64) }
        board.process();
        let [a, b, back, wiper] = std::array::from_fn(|i| board.output(i)[0]);
        self.wiper = wiper as f32;

        self.record.input(0, 0, mix as f64);
        self.record.input(1, 0, back * is(Glide::Back) as f64);
        self.record.process();
        let head = (self.record.output(0)[0] as f32).clamp(-RAIL, RAIL);
        let mut onto = magnetised(head * ONTO_TAPE);
        if self.settings.wear > 0.0 { onto = onto * self.splice + self.hiss.next() * 0.004 * self.settings.wear }
        self.tape.record(onto);
        let wet = reverb.abs().max(chorus.abs());
        self.quiet = if onto.abs().max(wet).max(again.abs()).max(echo.abs()) < QUIET { self.quiet + 1 } else { 0 };
        self.watch.next(head + again + reverb * self.pots.reverb as f32, seconds);

        self.tone.input(0, 0, a);
        self.tone.input(0, 1, b);
        self.tone.process();
        let [a, b] = self.tone.output(0).map(|x| (x as f32).clamp(-RAIL, RAIL));
        let direct = -mix * is(Glide::Direct);
        let ([one, _], [left, right]) = (self.jacks[0].process([a, b, direct]), self.jacks[1].process([a, b, direct]));
        // the direct sound comes out as loud as it went in; the mixer turned the sound over
        let (joined, split) = ((1.0 - is(Glide::Split)) * -4.0 / (0.39 * VOLTS), is(Glide::Split) * -2.0 / (0.39 * VOLTS));
        [one * joined + left * split, one * joined + right * split]
    }
    /// A sample of silence: the tape runs on with nothing on it, and all that moves slowly goes on.
    #[inline]
    fn idle(&mut self) {
        if self.tape.due() { self.knot() }
        self.steps += 1;
        self.period[0] += self.period[1];
        self.tape.record(0.0);
    }
    /// How long it has to be quiet before it rests: longer than the farthest head is away at the slowest, and with sound on sound a whole round. Never while an echo may grow
    /// out of next to nothing.
    fn patience(&self) -> f64 {
        let s = &self.settings;
        if s.echo && !s.single && self.share() > 0.97 { return f64::INFINITY }
        if s.sound_on_sound { 1.1 * AGAIN / PATH.slowest } else { 3.0 }
    }
    /// INTENSITY as a share of where the echo may go on by itself. Several heads give at most what they do for a tone that all of them play in step.
    fn share(&self) -> f32 {
        let heads = self.settings.mode.heads().iter().filter(|h| **h).count();
        self.settings.intensity / ONSET * heads as f32 * SHARED[heads]
    }
    /// The spring and its two amplifiers, at half the rate: nothing above 5 kHz gets through it.
    #[inline]
    fn reverb(&mut self, chorus: f32) -> f32 {
        // R124 and R125 into the input of IC12, whose 10 k are assumed, and 213 times as much out of it
        let x = (chorus + self.wiper) / 470e3 * 9.6e3 * 213.8;
        let [low, first, was, now] = &mut self.spring;
        *low += (x - *low) * (213.0 / self.rate) as f32;
        let x = (x - *low).clamp(-6.0, 6.0);
        let y = if self.steps % 2 == 1 {
            *first = x;
            0.5 * (*was + *now)
        } else {
            *was = *now;
            *now = self.springs.next(0.5 * (*first + x)) * SPRING;
            *was
        };
        self.spring_out.process([y])[0].clamp(-RAIL, RAIL)
    }

    /// One sample of a rate that is so often doubled.
    fn through(&mut self, doubled: &mut [[Doubled; 3]], x: f32, goals: &[f32; GLIDES]) -> [f32; 2] {
        let [[up, left, right], rest @ ..] = doubled else { return self.step(x, goals) };
        let [a, b] = up.up(x).map(|x| self.through(rest, x, goals));
        [left.down([a[0], b[0]]), right.down([a[1], b[1]])]
    }
    pub fn process(&mut self, settings: &Settings, left: &mut [f32], right: &mut [f32]) {
        if self.settings != *settings { self.quiet = 0 }
        self.settings = *settings;
        // infinity becomes the most there is
        self.enough = (self.patience() * self.rate) as usize;
        if self.fresh { self.begin() }
        let goals = self.goals();
        for (l, r) in left.iter_mut().zip(right) {
            let x = 0.5 * (*l + *r);
            if x == 0.0 && self.quiet >= self.enough {
                for _ in 0..1usize << self.doubled.len() { self.idle() }
                // the heads read on from where the tape is by then
                self.asleep = true;
                [*l, *r] = [0.0; 2];
                continue;
            }
            if x != 0.0 { self.quiet = 0 }
            if std::mem::take(&mut self.asleep) { self.heads.clear(); self.again.clear() }
            let mut doubled = std::mem::take(&mut self.doubled);
            [*l, *r] = self.through(&mut doubled, x, &goals);
            self.doubled = doubled;
        }
    }

    /// How many seconds the sound goes on after the input ends; none if it doesn't end by itself.
    pub fn tail_s(&self) -> Option<f32> {
        let s = &self.settings;
        if s.sound_on_sound { return None }
        let spring = if s.reverb > 0.0 { 2.5 } else { 0.1 };
        if !s.echo { return Some(spring) }
        let time = s.mode.longest(s.time.clamp(TIMES[0], TIMES[1])) as f32;
        let again = if s.single { 0.0 } else { self.share() };
        if again > 0.97 { return None }
        // until it is 72 dB softer
        Some(spring + time * (1.2 + if again > 0.01 { -8.3 / again.ln() } else { 0.0 }))
    }
    /// The meter: volts after the mixer as a share of 0 VU, slowly, and whether its lamp is lit; then the seconds to the third head as the motor runs now.
    pub fn reading(&self) -> [f32; 3] {
        let time = FAR / self.tape.speed();
        [self.vu, (self.peak > 1.6) as u8 as f32, if self.fresh { self.settings.time as f32 } else { time as f32 }]
    }
}

#[cfg(test)]
#[path = "tape_echo/tests.rs"]
mod tests;
