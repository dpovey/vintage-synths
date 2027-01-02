//! Grid-E71's sound: three oscillators, noise, a filter that oscillates, a ring modulator, a trapezoid envelope, two springs, two output
//! channels, a joystick and a sequencer, with nothing joined inside. A matrix of 16 rows and 16 columns takes a pin wherever a row is
//! to feed a column. Rows carry the volts of the original's handbook, or of its circuits. notes/findings.md says what is sourced and what is only
//! plausible; notes/matrix.md how the pins and the loops work.

use crate::{channel::{Channel, share}, filter::Filter, oscillators::{First, Other}, ring::Ring, shaper::{self, Shaper}};
use synth_dsp::{
    Noise, Smooth,
    around::Pace,
    arp::Transport,
    env::Ar,
    notes::NoteStack,
    overload,
    oversample::Decimate2,
    recorder::{Heard, Held, Mode, Recorder},
    springs::Springs,
    matrix_tone::{Tone, ToneParts},
    trapezoid::{Times, Trapezoid},
};
use synth_dsp::{matrix_filter, unit::Secs};
use synth_plugin::{Board, Engine, NOTES, Note, READINGS, Score};

// The rows, then the columns, numbered as in `JACKS`. A larger matrix adds to the end.
synth_plugin::jacks!(
    out out1 "Output channel 1", out out2 "Output channel 2", out osc1 "Oscillator 1", out osc2 "Oscillator 2", out osc3_sq "Oscillator 3 square",
    out osc3_ramp "Oscillator 3 ramp", out noise "Noise", out key_pitch "Keyboard pitch", out key_touch "Keyboard dynamics", out filter "Filter",
    out trapezoid "Trapezoid", out envelope "Envelope signal", out ring "Ring modulator", out reverb "Reverberation", out stick_x "Stick sideways",
    out stick_y "Stick up and sequencer",
    input ch1 "Channel 1", input meter "Meter", input ch2 "Channel 2", input env_in "Envelope shaper", input ring_a "Ring modulator A",
    input ring_b "Ring modulator B", input reverb_in "Reverberation in", input filter_in "Filter in", input osc1_freq "Oscillator 1 frequency",
    input osc2_freq "Oscillator 2 frequency", input osc3_freq "Oscillator 3 frequency", input decay_cv "Envelope decay",
    input mix_cv "Reverberation mix", input filter_freq "Filter frequency", input level1_cv "Channel 1 level", input level2_cv "Channel 2 level",
);
pub const ROWS: usize = 16;
pub const COLUMNS: usize = 16;

/// Everything the panel sets, in plain units. Unlabelled amounts are a knob's travel, 0..1; a frequency is a dial's, 0..10.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub freq: [f32; 3],
    pub shape: [f32; 3],
    /// Sine and ramp; square and ramp; square and ramp.
    pub levels: [[f32; 2]; 3],
    pub colour: f32,
    pub noise: f32,
    pub tone: [f32; 2],
    pub level: [f32; 2],
    pub pan: [f32; 2],
    pub filter_freq: f32,
    pub response: f32,
    pub filter: f32,
    pub ring: f32,
    pub attack: Secs,
    pub on: Secs,
    pub decay: Secs,
    /// The dial, 0..10.
    pub off: f32,
    pub trapezoid: f32,
    pub envelope: f32,
    pub mix: f32,
    pub reverb: f32,
    /// Of the keyboard and the sequencer, 1 for semitones.
    pub spread: [f32; 2],
    pub touch: f32,
    pub range: [f32; 2],
    /// -1..1
    pub stick: [f32; 2],
    pub attack_button: bool,
    /// The meter shows a signal's level instead of a voltage.
    pub signal: bool,
    pub sequencer: Mode,
    pub length: Secs,
    /// The sequencer starts the envelope, and not the keys.
    pub by_sequencer: bool,
    /// Semitones that the pads add to the sequencer's pitch.
    pub raise: f32,
    pub random: bool,
}

/// Volts for an octave: oscillators 1 and 2, oscillator 3, the filter; and for twice the decay.
const OCTAVE: f32 = 0.32;
const PER_OCTAVE: [f32; 3] = [OCTAVE, OCTAVE, 0.26];
const FILTER_OCTAVE: f32 = 0.2;
/// C31, 10 µF behind some 900 ohms, slows the filter's control voltage.
const FILTER_SLEW_HZ: f32 = 17.7;
/// A pin's 2.7 k and R132 into R130 to R132 and R129, and then an octave of a transistor.
const DECAY_DOUBLES: f32 = 0.255;
const LONGEST_DECAY_S: f32 = 25.0;
/// Middle C: at 6 on the dials of oscillators 1 and 2, at 5 on the filter's.
pub const MIDDLE_C: f32 = 261.626;
const MIDDLE_KEY: f32 = 60.0;
/// The capacitors that keep steady voltages out of the envelope shaper and of the two output channels, 16 uF each, and of the
/// reverberation: C6, 2.5 uF before 17.7 k.
const STEADY_HZ: [f32; 4] = [5.0, 3.7, 3.7, 3.6];
/// An oscillator slower than this moves what those capacitors hold.
const SLOW_HZ: f32 = 4.0;
const NOISE: f32 = 1.055;
/// The filter's own hiss, in volts, which also starts its oscillation.
const HISS: f32 = 2e-5;
/// Peak volts from the reverberation, the dry sound's and the springs'; the joystick's; the most the keyboard's dynamics give.
const REVERB_OUT: f32 = 2.5;
const STICK: f32 = 1.5;
const TOUCH: f32 = 3.0;
/// What an amplifier can put on a row.
const RAIL: f32 = 5.0;
/// What a column takes at most, whatever is pinned to it.
const MOST: f32 = 15.0;
/// The springs: how long a note takes through each, and to die away.
const PASS_S: [f32; 2] = [0.025, 0.030];
const DIES_S: f32 = 2.0;
/// What the drive amplifier and the mixer after it make of the sound with the springs shut out: 2.80 in `scripts/vcs3_reverb_circuit.py`,
/// and a pin's 2.7 k before R16. By R18, R20 and R25 alone, with endless gain, it would be 3.03.
const DRY: f32 = 2.8 * 15.0 / 17.7;
/// The mixer's gain for the springs with its transistor shut against open, from the same script.
const LEFT: f32 = 1.55 / 31.1;
/// How far MIX and a volt in its column open that transistor, which takes 3.5 V: R28 over R27 for 21 V, and over R31 and a pin.
const OPENS: [f32; 2] = [27.0 / 68.0 * 21.0 / 3.5, 27.0 / 12.7 / 3.5];
/// Makes the springs as loud as what goes in, for a steady noise.
const WET: f32 = 2.0;
/// The OFF dial: from here on the envelope waits to be started.
pub const OFF_WAITS: f32 = 8.0;
/// Full scale of the host for a volt at a channel's output, after PAN.
const LOUDNESS: f32 = 0.173;
/// Semitones the pitch wheel bends while there is no pin in the joystick's sideways row.
const BEND: f32 = 2.0;
/// What a green pin lets through against a white one: 68 k against 2.7 k, into an oscillator's 13 k.
const GREEN: f32 = (2.7 + 13.0) / (68.0 + 13.0);
/// After a patch or a project has been loaded, a switch that moves within this time was moved by that, not by the player.
const LOADING_S: f32 = 0.5;

/// Hertz for a dial of 0..10 on oscillator 1 or 2, on oscillator 3, and on the filter.
pub fn oscillator_hz(i: usize, dial: f32) -> f32 {
    if i < 2 { MIDDLE_C * (1.5 * (dial - 6.0)).exp2() } else { 500.0 * (1.5 * (dial - 10.0)).exp2() }
}
pub fn filter_hz(dial: f32) -> f32 {
    MIDDLE_C * (1.1 * (dial - 5.0)).exp2()
}
/// Seconds of the OFF dial, `None` where it waits.
pub fn off_s(dial: f32) -> Option<f32> {
    (dial < OFF_WAITS).then(|| 0.01 * 500f32.powf(dial / OFF_WAITS))
}
/// What a pin lets through. White and green ones have ordinary resistors, so each hole is up to 5 % off; red ones are exact.
pub fn strength(row: usize, column: usize, pin: u8) -> f32 {
    let mut h = (row * 31 + column + 1) as u32;
    for _ in 0..3 { h = (h ^ h >> 7).wrapping_mul(0x9e37_79b1) }
    let off = 1.0 + 0.05 * (2.0 * (h >> 8) as f32 / 16_777_216.0 - 1.0);
    match pin { 0 => off, 1 => 1.0, _ => GREEN * off }
}
/// Volts of the dry sound behind the reverberation's drive amplifier and mixer.
fn driven(volts: f32) -> f32 {
    REVERB_OUT * overload(DRY / REVERB_OUT * volts)
}
/// A level knob is an audio-taper potentiometer.
fn taper(knob: f32) -> f32 {
    knob * knob
}
/// What PAN sends to the side it is turned to, 1 with the knob at that end: a 1 k potentiometer behind 1 k, each half of it with 2.33 k to 0 V.
fn side(knob: f32) -> f32 {
    let to_ground = knob * 2.33 / (knob + 2.33);
    let end = 2.33 / 3.33;
    to_ground / (1.0 + to_ground) * (1.0 + end) / end
}

/// The matrix as the engine has it: for each column, what each row's pin lets through.
#[derive(Clone)]
struct Grid {
    now: [[f32; ROWS]; COLUMNS],
    goal: [[f32; ROWS]; COLUMNS],
    /// Samples until `now` has settled on `goal`.
    moving: u32,
    k: f32,
}
impl Grid {
    fn new(sr: f32) -> Self {
        Self { now: [[0.0; ROWS]; COLUMNS], goal: [[0.0; ROWS]; COLUMNS], moving: 0, k: 1.0 - (-1.0 / (0.002 * sr)).exp() }
    }
    fn set(&mut self, b: &Board, sr: f32) {
        for (c, column) in self.goal.iter_mut().enumerate() {
            for (r, g) in column.iter_mut().enumerate() { *g = b.pin(r, ROWS + c).map_or(0.0, |p| strength(r, c, p)) }
        }
        self.moving = (0.03 * sr) as u32;
    }
    /// Once for each sample of the host: pins go in and out without a click.
    #[inline]
    fn settle(&mut self) {
        if self.moving == 0 { return }
        self.moving -= 1;
        if self.moving == 0 { return self.now = self.goal }
        for (n, g) in self.now.iter_mut().flatten().zip(self.goal.iter().flatten()) { *n += (g - *n) * self.k }
    }
    fn snap(&mut self) {
        if std::mem::take(&mut self.moving) > 0 { self.now = self.goal }
    }
    #[inline]
    fn sum(&self, column: J, volts: &[f32; ROWS]) -> f32 {
        // in lanes, which the compiler turns into vectors
        let g = &self.now[column as usize - ROWS];
        let mut lanes = [0.0f32; 4];
        for i in 0..ROWS / 4 {
            for (l, lane) in lanes.iter_mut().enumerate() { *lane += g[4 * i + l] * volts[4 * i + l] }
        }
        (lanes[0] + lanes[1] + lanes[2] + lanes[3]).clamp(-MOST, MOST)
    }
    fn uses(&self, row: J) -> bool {
        self.goal.iter().any(|c| c[row as usize] != 0.0)
    }
}

/// Where the oscillators start, each at its own place, and the two rows of random numbers.
const ONE: f32 = 0.13;
const TWO: f32 = 0.57;
const THREE: f32 = 0.31;
const WHITE: u32 = 0x4b1d_7739;
const DICE: u32 = 0x7c15_9e37;

pub struct Voice {
    sr: f32,
    grid: Grid,
    version: Option<u32>,
    loads: u32,
    /// Samples since something was loaded.
    since_load: f32,
    /// What each row carries, in volts.
    volts: [f32; ROWS],
    one: First,
    two: Other,
    three: Other,
    /// What the capacitors before the envelope shaper and the channels hold.
    held: [f32; 4],
    white: Noise,
    colour: Tone,
    colour_parts: ToneParts,
    filter: Filter,
    /// The filter has yet to come to rest where its knobs are.
    fresh: bool,
    ring: Ring,
    /// There is a pin in the ring modulator's row.
    heard: bool,
    /// The filter's sound gets to the ring modulator.
    waits: bool,
    /// The volts of the filter and of the ring modulator a step before those in `volts`.
    before: [f32; 2],
    /// Its control voltage behind C31.
    slew: f32,
    trapezoid: Trapezoid,
    shaper: Shaper,
    springs: Springs,
    /// What went into the springs in the first half of a sample, and what came out for the last two.
    wet_in: f32,
    wet: [f32; 2],
    channels: [Channel; 2],
    dec: [Decimate2; 2],
    dc: [(f32, f32); 2],
    smooth: Smooth<33>,
    notes: NoteStack,
    key: f32,
    velocity: f32,
    gate: bool,
    touch: Ar,
    bend: f32,
    wheel: f32,
    random: Option<u8>,
    dice: Noise,
    /// The switches as they were last.
    was: Option<(Mode, bool, bool)>,
    recorder: Recorder<NOTES>,
    /// The recorder has something that the shared score hasn't.
    unsaved: bool,
    score: Option<u32>,
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    /// The sequencer's key, and whether it is down.
    played: (f32, bool),
    song: bool,
    /// A key, ATTACK or PLAY has been touched since the start, a load or the last "all off". Until then nothing sounds.
    awake: bool,
    /// It has faded out, as far as has been looked.
    faded: bool,
    pace: Pace,
    /// It has sounded since everything was last at rest.
    stirred: bool,
    open: f32,
    meter: f32,
}

/// The smoothed knobs of one sample.
struct Now {
    hz: [f32; 3],
    shape: [f32; 3],
    levels: [[f32; 2]; 3],
    colour: f32,
    noise: f32,
    filter: [f32; 3],
    ring: f32,
    trapezoid: f32,
    envelope: f32,
    mix: f32,
    reverb: f32,
    level: [f32; 2],
    tone: [f32; 2],
    pan: [f32; 2],
}

impl Voice {
    #[inline]
    fn put(&mut self, row: J, volts: f32, most: f32) {
        self.volts[row as usize] = if volts.is_finite() { volts.clamp(-most, most) } else { 0.0 };
    }
    #[inline]
    fn at(&self, column: J) -> f32 {
        self.grid.sum(column, &self.volts)
    }

    /// What the pins ask of the ring modulator. It costs too much to run unheard.
    fn listen(&mut self) {
        let grid = &self.grid;
        self.waits = [J::ring_a, J::ring_b].iter().any(|c| [&grid.goal, &grid.now].iter().any(|g| g[*c as usize - ROWS][J::filter as usize] != 0.0));
        if grid.uses(J::ring) {
            self.heard = true;
        } else if self.heard && grid.moving == 0 {
            self.heard = false;
            self.ring.settle();
        }
    }
    /// Once in each step, since it goes on from where it is.
    #[inline]
    fn ring(&mut self, k: &Now) {
        let y = if self.heard { self.ring.next([J::ring_a, J::ring_b].map(|c| Ring::PIN * self.at(c))) } else { 0.0 };
        self.put(J::ring, y * k.ring, MOST);
    }
    /// After a rest: the original is never off, so the capacitors at the envelope shaper and the channels hold the steady part of what comes in already.
    fn charge(&mut self, k: &Now, hz: [f32; 3]) {
        let [square, triangle] = k.levels[1];
        let third = self.three.middles(k.shape[2]);
        let middles = [
            (J::osc1, hz[0], self.one.middle(k.shape[0], k.levels[0])), (J::osc2, hz[1], self.two.middle(k.shape[1], [triangle, square])),
            (J::osc3_sq, hz[2], third[1] * k.levels[2][0]), (J::osc3_ramp, hz[2], third[0] * k.levels[2][1]),
        ];
        let mut volts = self.volts;
        for (row, hz, middle) in middles { if hz > SLOW_HZ { volts[row as usize] = middle } }
        volts[J::reverb as usize] = 0.0;
        self.held = [J::env_in, J::ch1, J::ch2, J::reverb_in].map(|c| self.grid.sum(c, &volts));
    }
    /// How far the reverberation's mixer has turned to the springs, 0..1.
    #[inline]
    fn opened(&self, k: &Now) -> f32 {
        (OPENS[0] * k.mix + OPENS[1] * self.at(J::mix_cv)).clamp(0.0, 1.0)
    }
    /// What goes into the envelope shaper, in volts.
    #[inline]
    fn unshaped(&self) -> f32 {
        Shaper::PIN * (self.at(J::env_in) - self.held[0])
    }

    /// One step at twice the host's rate: the modules in a fixed order, each with the volts of those before it from this step and of those
    /// after it from the last. Returns the two channels, before their pan. `second`: of the two steps in a sample.
    #[inline]
    fn step(&mut self, p: &Patch, k: &Now, sr: f32, second: bool) -> [f32; 2] {
        // the envelope's voltage goes down as the sound comes up
        let decay_s = (p.decay.0 * (self.at(J::decay_cv) / DECAY_DOUBLES).exp2()).clamp(0.001, LONGEST_DECAY_S);
        let off_s = off_s(p.off);
        // while it repeats, a key only starts it
        let down = p.attack_button || if p.by_sequencer { self.played.1 } else { self.gate || self.random.is_some() };
        let times = Times { attack_s: p.attack.0, on_s: p.on.0, decay_s, off_s };
        let height = self.trapezoid.next(&times, down && off_s.is_none(), sr);
        self.put(J::trapezoid, k.trapezoid * shaper::row(height), RAIL);

        // the slowest oscillator first, since it is the one that moves the others
        let step = |v: &Self, i: usize, c: J| k.hz[i] * (v.at(c) / PER_OCTAVE[i]).clamp(-14.0, 14.0).exp2() / sr;
        let dt3 = step(self, 2, J::osc3_freq);
        // what they put out is a step old, and there was none before
        if self.fresh {
            self.three.waves(dt3, k.shape[2]);
            self.two.waves(0.0, k.shape[1]);
            self.one.waves(0.0, k.shape[0]);
        }
        let [triangle, square] = self.three.waves(dt3, k.shape[2]);
        self.put(J::osc3_sq, square * k.levels[2][0], MOST);
        self.put(J::osc3_ramp, triangle * k.levels[2][1], MOST);
        let dt1 = step(self, 0, J::osc1_freq);
        let y = self.one.next(dt1, k.shape[0], k.levels[0]);
        self.put(J::osc1, y, MOST);
        let dt2 = step(self, 1, J::osc2_freq);
        let [square, triangle] = k.levels[1];
        let y = self.two.next(dt2, k.shape[1], [triangle, square]);
        self.put(J::osc2, y, MOST);
        if self.fresh { self.charge(k, [dt1, dt2, dt3].map(|dt| dt * sr)) }

        let white = self.white.next();
        let coloured = self.colour.next(white, k.colour, &self.colour_parts);
        self.put(J::noise, NOISE * coloured * k.noise, RAIL);

        let volts = self.at(J::filter_freq);
        self.slew += (volts - self.slew) * if self.fresh { 1.0 } else { std::f32::consts::TAU * FILTER_SLEW_HZ / sr };
        let hz = k.filter[0] * (self.slew / FILTER_OCTAVE).clamp(-14.0, 14.0).exp2();
        let hz = hz.clamp(matrix_filter::HZ[0], matrix_filter::HZ[1]);
        // the original is never off
        if std::mem::take(&mut self.fresh) { self.filter.settle(hz, k.filter[1]) }
        // what comes back to it past the ring modulator or the envelope shaper is worked out from where the sounds of the filter and the ring modulator are about to be: with
        // those a whole step late, such a loop would play flat
        let was = self.volts;
        let ahead = |row: J, before: f32| 2.0 * was[row as usize] - before;
        let next = [ahead(J::filter, self.before[0]), ahead(J::ring, self.before[1])];
        self.before = [was[J::filter as usize], was[J::ring as usize]];
        // a ring modulator that doesn't hear the filter needn't wait for it
        if !self.waits { self.ring(k) }
        let ring = self.volts[J::ring as usize];
        self.put(J::filter, next[0], MOST);
        if self.waits { self.put(J::ring, next[1], MOST) }
        let y = self.shaper.look(self.unshaped(), height).0;
        self.put(J::envelope, k.envelope * y, MOST);
        let y = self.filter.next(Filter::PIN * self.at(J::filter_in) + HISS * self.white.next(), hz, k.filter[1]);
        // a loop of those two alone takes one step here, not two
        (self.volts[J::ring as usize], self.volts[J::envelope as usize]) = (ring, was[J::envelope as usize]);
        self.put(J::filter, y * k.filter[2], MOST);
        if self.waits { self.ring(k) }
        let y = self.shaper.next(self.unshaped(), height);
        self.put(J::envelope, k.envelope * y, MOST);

        // the springs pass nothing that needs the doubled rate
        let dry = driven(self.at(J::reverb_in) - self.held[3]);
        if second {
            self.wet = [self.wet[1], self.springs.next(0.5 * (self.wet_in + dry))];
        } else {
            self.wet_in = dry;
        }
        let wet = if second { self.wet[0] } else { 0.5 * (self.wet[0] + self.wet[1]) };
        // part of the dry sound goes the springs' way, turned over, so it goes as they come: R21 and R22
        let open = self.opened(k);
        let y = dry * (1.0 - open) + REVERB_OUT * overload(WET / REVERB_OUT * wet * (LEFT + (1.0 - LEFT) * open));
        self.put(J::reverb, y * k.reverb, RAIL);

        for (i, column) in [J::env_in, J::ch1, J::ch2, J::reverb_in].into_iter().enumerate() {
            self.held[i] += (self.at(column) - self.held[i]) * std::f32::consts::TAU * STEADY_HZ[i] / sr;
        }
        let mut heard = [0.0; 2];
        for (i, (sound, cv, row)) in [(J::ch1, J::level1_cv, J::out1), (J::ch2, J::level2_cv, J::out2)].into_iter().enumerate() {
            let (x, volts) = (Channel::PIN * (self.at(sound) - self.held[1 + i]), self.at(cv));
            let y = self.channels[i].next(x, k.tone[i], k.level[i], volts);
            self.put(row, y, MOST);
            heard[i] = self.volts[row as usize];
        }
        heard
    }

    /// Starts the envelope, if these are what it follows.
    fn fire(&mut self, sequencer: bool, p: &Patch) {
        if p.by_sequencer == sequencer { self.trapezoid.trigger() }
    }
    fn wake(&mut self) {
        if !self.awake { self.recorder.rewind() }
        self.awake = true;
    }
    fn sleep(&mut self) {
        self.awake = false;
        self.trapezoid.rest();
        // a recording waits for the next key
        self.record(None);
        self.recorder.rewind();
        self.played.1 = false;
    }
    /// Nothing goes on inside, and knobs that move until it sounds again don't glide.
    fn still(&mut self) {
        self.smooth = Smooth::new(self.sr);
        self.springs.clear();
        (self.fresh, self.before) = (true, [0.0; 2]);
        self.ring.settle();
        self.shaper.settle();
        (self.volts, self.wet, self.wet_in, self.dc, self.stirred) = ([0.0; ROWS], [0.0; 2], 0.0, [(0.0, 0.0); 2], false);
        self.dec.iter_mut().for_each(Decimate2::reset);
        self.channels.iter_mut().for_each(Channel::settle);
    }
    /// The keyboard's note is now this, or none.
    fn follow(&mut self, started: bool, p: &Patch) {
        let now = self.notes.current();
        self.gate = now.is_some();
        let Some(h) = now else {
            self.record(None);
            return;
        };
        let changed = self.key != h.note as f32;
        (self.key, self.velocity) = (h.note as f32, h.velocity);
        if started || changed {
            self.record(Some(h.note));
            self.fire(false, p);
        }
    }
    /// What the keys do, while the sequencer records.
    fn record(&mut self, key: Option<u8>) {
        if self.recorder.mode() != Mode::Record { return }
        match key { Some(k) => self.recorder.down(k), None => self.recorder.up() }
        self.unsaved = true;
    }
    /// The switches and pads that do something when they move.
    fn switches(&mut self, p: &Patch) {
        let now = (p.sequencer, p.attack_button, p.random);
        let loading = self.since_load < LOADING_S * self.sr;
        let was = self.was.replace(now);
        // where a patch or a project puts them is where they are, not a touch; RECORD would empty what was loaded with it
        if loading || was.is_none() {
            self.unsaved |= self.recorder.mode() == Mode::Record;
            self.recorder.set(if p.sequencer == Mode::Play { Mode::Play } else { Mode::Still });
            if !p.random { self.random = None }
            return;
        }
        let was = was.unwrap_or(now);
        if now.0 != was.0 {
            let recorded = self.recorder.mode() == Mode::Record;
            self.recorder.set(now.0);
            self.unsaved |= recorded || now.0 == Mode::Record;
            self.played.1 = false;
            if now.0 == Mode::Play { self.awake = true }
        }
        if now.1 && !was.1 {
            self.wake();
            self.trapezoid.trigger();
        }
        if now.2 != was.2 {
            self.random = now.2.then(|| 48 + ((0.5 + 0.5 * self.dice.next()) * 29.99) as u8);
            if let Some(n) = self.random {
                self.wake();
                (self.key, self.velocity) = (n as f32, 0.8);
                self.record(Some(n));
                self.fire(false, p);
            } else if !self.gate {
                self.record(None);
            }
        }
    }
    /// The sequencer's clock, once for each sample of the host.
    #[inline]
    fn clock(&mut self, p: &Patch) {
        let recording = self.recorder.mode() == Mode::Record;
        for heard in self.recorder.next(1.0 / (p.length.0 as f64 * self.sr as f64)).into_iter().flatten() {
            match heard {
                Heard::Down(k) => {
                    self.played = (k as f32, true);
                    self.fresh_keys |= 1 << (k & 127);
                    self.fire(true, p);
                }
                Heard::Up => self.played.1 = false,
            }
        }
        // it ran out of time
        self.unsaved |= recording && self.recorder.mode() != Mode::Record;
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            sr,
            grid: Grid::new(sr),
            version: None,
            loads: 0,
            since_load: 0.0,
            volts: [0.0; ROWS],
            one: First::new(2.0 * sr, ONE),
            two: Other::second(TWO),
            three: Other::third(THREE),
            held: [0.0; 4],
            white: Noise::new(WHITE),
            colour: Tone::default(),
            // at its middle it takes 7 dB off; the level knob is taken for 10 k, as the Synthi 100's
            colour_parts: ToneParts::new(2.0 * sr, 10e3, 2.24),
            filter: Filter::new(2.0 * sr),
            fresh: true,
            ring: Ring::new(2.0 * sr),
            heard: false,
            waits: false,
            before: [0.0; 2],
            slew: 0.0,
            trapezoid: Trapezoid::default(),
            shaper: Shaper::new(2.0 * sr),
            springs: Springs::new(sr, PASS_S, DIES_S),
            wet_in: 0.0,
            wet: [0.0; 2],
            channels: std::array::from_fn(|_| Channel::new(2.0 * sr)),
            dec: Default::default(),
            dc: [(0.0, 0.0); 2],
            smooth: Smooth::new(sr),
            notes: NoteStack::default(),
            key: MIDDLE_KEY,
            velocity: 0.0,
            gate: false,
            touch: Ar::default(),
            bend: 0.0,
            wheel: 0.0,
            random: None,
            dice: Noise::new(DICE),
            was: None,
            recorder: Recorder::default(),
            unsaved: false,
            score: None,
            played: (MIDDLE_KEY, false),
            fresh_keys: 0,
            song: false,
            awake: false,
            faded: false,
            pace: Pace::default(),
            stirred: false,
            open: 0.0,
            meter: 0.0,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.notes.on(note, velocity);
        self.wake();
        self.follow(true, p);
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.notes.off(note);
        self.follow(false, p);
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.notes.pedal(on);
        self.follow(false, p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.notes.clear();
        self.gate = false;
        self.random = None;
        self.sleep();
    }
    fn reset(&mut self) {
        self.all_off();
        self.still();
        let sr = self.sr;
        // the pins are read again. The switches stay as they are, and so does a recorder that is told to record
        (self.grid, self.version) = (Grid::new(sr), None);
        self.filter.renew();
        self.ring.renew();
        self.one.renew(ONE);
        (self.two, self.three, self.held) = (Other::second(TWO), Other::third(THREE), [0.0; 4]);
        (self.white, self.dice) = (Noise::new(WHITE), Noise::new(DICE));
        (self.colour, self.slew, self.trapezoid, self.touch) = Default::default();
        (self.heard, self.waits, self.song, self.open, self.meter) = (false, false, false, 0.0, 0.0);
        (self.faded, self.pace) = (false, Pace::default());
        (self.key, self.velocity, self.played, self.fresh_keys) = (MIDDLE_KEY, 0.0, (MIDDLE_KEY, false), 0);
    }
    fn transport(&mut self, t: &Transport) {
        // a sequence starts with the song
        let plays = t.beat.is_some();
        if plays && !self.song { self.recorder.rewind() }
        self.song = plays;
    }
    fn pins(&mut self, b: &Board) {
        let (version, loads) = (b.version(), b.loads());
        if self.version != Some(version) {
            self.version = Some(version);
            self.grid.set(b, self.sr);
        }
        if self.loads != loads {
            (self.loads, self.since_load) = (loads, 0.0);
            // a patch must not start a drone by itself, nor may the last one's go on
            if !self.gate { self.sleep() }
        }
    }
    fn score(&mut self, s: &Score) {
        const FULL: f32 = 1000.0;
        if self.score != Some(s.version()) {
            self.score = Some(s.version());
            let notes = (0..s.len()).map(|i| s.note(i)).map(|n| Held { key: n.key, start: n.start / FULL, stop: n.stop / FULL });
            self.recorder.load(notes, s.end() / FULL);
            self.unsaved = false;
        } else if std::mem::take(&mut self.unsaved) {
            if self.recorder.notes().len() < s.len() { s.clear() }
            for (i, n) in self.recorder.notes().iter().enumerate() { s.put(i, Note { key: n.key, start: FULL * n.start, stop: FULL * n.stop }) }
            s.finish(FULL * self.recorder.end());
        }
    }
    fn readings(&self) -> [f32; READINGS] {
        // the lamp, the meter's needle, and what the sequencer does: 1 waits to record, 2 records, 3 plays
        let sequencer = match self.recorder.mode() {
            Mode::Still => 0.0,
            Mode::Record => if self.recorder.at() > 0.0 { 2.0 } else { 1.0 },
            Mode::Play => 3.0,
        };
        [(self.awake && self.trapezoid.lit()) as u8 as f32, (self.meter * 100.0).round() / 100.0, sequencer, 0.0]
    }
    fn sounding(&self) -> u128 {
        let key = if self.gate || self.random.is_some() { 1u128 << (self.key as u32 & 127) } else { 0 };
        key | if self.played.1 { 1 << (self.played.0 as u32 & 127) } else { 0 }
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn silent(&self) -> bool {
        !self.awake && self.open == 0.0
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.switches(p);
        self.since_load += left.len() as f32;
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Voice {
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        // that it has faded out is found out when it is time
        self.faded = self.silent() && (due || self.faded);
        if self.faded {
            // or the last patch's reverberation would come back with the next key
            if self.stirred { self.still() }
            self.grid.snap();
            left.fill(0.0);
            right.fill(0.0);
            self.meter = if p.signal { 0.0 } else { 0.5 };
            return;
        }
        self.stirred = true;
        // nothing sounds yet, so pins needn't fade in
        if self.fresh { self.grid.snap() }
        self.listen();
        let sr = self.sr;
        let level = p.levels.map(|l| l.map(taper));
        let goal = [
            oscillator_hz(0, p.freq[0]).log2(), oscillator_hz(1, p.freq[1]).log2(), oscillator_hz(2, p.freq[2]).log2(),
            p.shape[0], p.shape[1], p.shape[2], level[0][0], level[0][1], level[1][0], level[1][1], level[2][0], level[2][1],
            p.colour, taper(p.noise), filter_hz(p.filter_freq).log2(), p.response, taper(p.filter), taper(p.ring), p.trapezoid,
            taper(p.envelope), p.mix - 0.2, taper(p.reverb), share(p.level[0]), share(p.level[1]), p.tone[0], p.tone[1],
            p.pan[0], p.pan[1], p.touch,
            // with a pin in its row the pitch wheel moves the stick, and otherwise the keyboard's pitch
            STICK * p.range[0] * (p.stick[0] + if self.grid.uses(J::stick_x) { self.bend } else { 0.0 }).clamp(-1.0, 1.0),
            STICK * p.range[1] * (p.stick[1] + self.wheel).clamp(-1.0, 1.0),
            if self.grid.uses(J::stick_x) { 0.0 } else { self.bend * BEND },
            0.0,
        ];
        let fade = 1.0 / (0.004 * sr);
        for (l, r) in left.iter_mut().zip(right) {
            self.open = if self.awake { (self.open + fade).min(1.0) } else { (self.open - fade).max(0.0) };
            let g = self.smooth.next(&goal);
            let k = Now {
                hz: [g[0].exp2(), g[1].exp2(), g[2].exp2()], shape: [g[3], g[4], g[5]], levels: [[g[6], g[7]], [g[8], g[9]], [g[10], g[11]]],
                colour: g[12], noise: g[13], filter: [g[14].exp2(), g[15], g[16]], ring: g[17], trapezoid: g[18], envelope: g[19],
                mix: g[20], reverb: g[21], level: [g[22], g[23]], tone: [g[24], g[25]], pan: [g[26], g[27]],
            };
            self.grid.settle();
            if self.awake { self.clock(p) }

            let volts = |key: f32, spread: f32| (key - MIDDLE_KEY) / 12.0 * OCTAVE * spread;
            self.put(J::key_pitch, volts(self.key + g[31], p.spread[0]), MOST);
            let touch = self.touch.next(self.gate || self.random.is_some(), 0.002, 0.012, sr);
            self.put(J::key_touch, TOUCH * g[28] * self.velocity * touch, RAIL);
            self.put(J::stick_x, g[29], RAIL);
            // a sequencer that records passes the keys on
            let played = match self.recorder.mode() {
                Mode::Still => 0.0,
                Mode::Record => volts(self.key, p.spread[1]),
                Mode::Play => if self.recorder.notes().is_empty() { 0.0 } else { volts(self.played.0 + p.raise, p.spread[1]) },
            };
            self.put(J::stick_y, g[30] + played, MOST);

            let steps = [self.step(p, &k, 2.0 * sr, false), self.step(p, &k, 2.0 * sr, true)];
            let pans = k.pan.map(|pan| [side(1.0 - pan), side(pan)]);
            let mut heard = [[0.0f32; 2]; 2];
            for (to, from) in heard.iter_mut().zip(steps) {
                for i in 0..2 {
                    to[0] += from[i] * pans[i][0];
                    to[1] += from[i] * pans[i][1];
                }
            }
            for (side, o) in [l, r].into_iter().enumerate() {
                let x = self.dec[side].process(heard[0][side], heard[1][side]);
                // output coupling capacitor: 5 Hz high-pass
                let (was, y) = self.dc[side];
                let y = x - was + (1.0 - std::f32::consts::TAU * 5.0 / sr) * y;
                self.dc[side] = (x, y);
                *o = overload(LOUDNESS * y) * self.open;
            }

            let there = self.grid.goal[J::meter as usize - ROWS].iter().any(|g| *g != 0.0);
            let shown = self.at(J::meter);
            let to = match (p.signal, there) {
                (true, _) => shown.abs() / 2.0 * 1.57,
                (false, true) => 0.5 + 0.5 * shown,
                // the sequencer's clock
                (false, false) => if self.recorder.mode() == Mode::Still { 0.5 } else { self.recorder.at() },
            };
            self.meter += (to.clamp(0.0, 1.0) - self.meter) / (0.06 * sr);
        }
    }
}

#[cfg(test)]
mod tests;
