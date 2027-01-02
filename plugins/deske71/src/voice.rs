//! Desk-E71's sound: every module of the studio, joined only by the pins of two matrices. The rows carry the volts of the original's specification.
//! notes/findings.md says what is sourced and what is only plausible; notes/deske71.md how it all fits together.

use crate::circuits::{Bank, Follower, HIGH_SUM_HZ, HighPass, Lift, LowPass, Ring, SUM_HZ, Tone, ToneParts, pan, pole, shapes::{Sine, TRIANGLE}};
use crate::keys::{Manuals, Share};
use crate::places::{self, J, MODULES, PLACES};
use crate::sequencer::{Halt, Input, Sequencer};
use crate::settings::{self as set, COUNT, SETS, Scale, at};
use crate::wires::{self, MOST, Wires};
use synth_dsp::{
    Noise,
    around::Pace,
    arp::Transport,
    folded::{PULL, Pair, SINE_PULL},
    measure::{Jumps, Slew, WaveTimer},
    overload,
    oversample::Decimate2,
    springs::Springs,
    stages::{Mode, Stages},
    trapezoid::loudness,
};
use std::sync::Arc;
use synth_panel::studio as show;
use synth_plugin::{Board, Engine, Screen, Tape};

/// The pins before anything is changed: two waves through a filter and an envelope, with some reverberation.
pub const PLUGGED: &str = "osc1_ramp > filter1_in, osc7_square > filter1_in green, filter1 > env1_in, env1 > ch1, env1 > reverb1_in, reverb1 > ch2, \
    upper_pitch > osc1_freq, upper_pitch > osc7_freq, upper_gate > env1_key, env1_t1 > filter1_freq green";

/// Everything the panel sets, as its parameters have it.
#[derive(Clone, Copy, PartialEq)]
pub struct Patch(pub [f32; COUNT]);
impl Patch {
    pub fn from(read: &mut dyn FnMut(usize) -> f32) -> Self {
        Self(std::array::from_fn(read))
    }
    fn on(&self, i: usize) -> bool {
        self.0[i] > 0.5
    }
    fn share(&self) -> Share {
        match self.0[at(set::KEYS, 0, 0)] as i32 {
            0 => Share::Both,
            1 => Share::Split(self.0[at(set::KEYS, 0, 1)] as u8),
            _ => Share::Ends,
        }
    }
    fn again(&self) -> [bool; 2] {
        [set::UPPER, set::LOWER].map(|s| self.on(at(s, 0, 3)))
    }
}

/// Volts for an octave of any oscillator or filter, for twice an envelope's or a slew limiter's time, and for 6 dB of a channel.
pub const OCTAVE: f32 = 0.5;
/// Middle C gives no volts.
const MIDDLE_KEY: f32 = 60.0;
const MIDDLE_C: f32 = 261.626;
/// Peak volts of an output whose level is at 8.
const NOISE: f32 = 0.87;
/// What an amplifier can put on a row.
const RAIL: f32 = 5.0;
/// The filters' own hiss in volts, which also starts their oscillation.
const HISS: f32 = 2e-5;
/// A low-pass filter's frequency moves an octave in no less than this.
const FILTER_SLEW_S: f32 = 0.002;
/// Most volts from a random voltage, a trapezoid, a key; from a joystick; from how fast a key was struck.
const SLOW: f32 = 2.5;
const STICK: f32 = 2.0;
const TOUCH: f32 = 1.5;
/// A key's voltage counts as pressed from here.
const PRESSED: f32 = 0.1;
/// The springs: how long a note takes through each, and to die away. The second pair is a little longer, so that two can fill a stereo picture.
const PASS_S: [[f32; 2]; 2] = [[0.035, 0.040], [0.0362, 0.0413]];
const DIES_S: f32 = 2.4;
/// The specification's "useful frequency range".
const REACH_HZ: [f32; 2] = [30.0, 12e3];
/// Makes the springs as loud as what goes in, for a steady noise; and the share of them that is left with the mix all the way down.
const WET: f32 = 2.0;
const LEAST_WET: f32 = 0.024;
/// A random voltage moves a volt in no less than this: 5 uF through 4.7 k and 1.5 k.
const JUMP_S: f32 = 0.0023;
/// The two poles that smooth the pitch converter's voltage: 18 k and 0.22 uF each.
const PITCH_HZ: f32 = 40.2;
/// Full scale of the host for a volt at an output.
const LOUDNESS: f32 = 0.25;
/// Semitones the pitch wheel bends while there is no pin in the left joystick's sideways row.
const BEND: f32 = 2.0;
const LONGEST_S: f32 = 20.0;
/// After a patch or a project has been loaded, a switch that moves within this time was moved by that, not by the player.
const LOADING_S: f32 = 0.5;

/// A level's knob is an audio-taper potentiometer; at 8 it passes what comes in.
#[inline]
fn taper(knob: f32) -> f32 {
    knob * knob.abs() * 1.5625
}
/// The same, up to 1 at the end.
#[inline]
fn square(knob: f32) -> f32 {
    knob * knob.abs()
}
/// Decibels of a channel's fader: nothing at 8.
fn channel_db(knob: f32) -> f32 {
    80.0 * (knob - 0.8)
}
/// Volts for an octave of keys, from 38 keys to 4.
fn per_octave(knob: f32) -> f32 {
    OCTAVE * 10f32.powf(knob - 0.5)
}

/// Finds when a switch or a key's voltage comes on.
#[derive(Clone, Copy, Default)]
struct Press(bool);
impl Press {
    #[inline]
    fn next(&mut self, x: f32) -> bool {
        !std::mem::replace(&mut self.0, x > PRESSED) && x > PRESSED
    }
}
/// Finds when a column goes up through nothing, as the samples since.
#[derive(Clone, Copy, Default)]
struct Rise(f32);
impl Rise {
    #[inline]
    fn next(&mut self, x: f32) -> Option<f32> {
        let was = std::mem::replace(&mut self.0, x);
        (was <= 0.0 && x > 0.0).then(|| x / (x - was))
    }
}

pub struct Desk {
    sr: f32,
    wires: Wires,
    version: Option<u32>,
    loads: u32,
    /// Samples since something was loaded.
    since_load: f32,
    /// What each row carries, in volts.
    pub volts: [f32; wires::COUNT],
    run: u64,
    sines: [Sine; 6],
    pairs: [Pair; 6],
    /// What reaches the oscillators' and the filters' frequencies from their columns.
    bent: [f32; 20],
    white: [Noise; 2],
    /// The noise amplifiers' lower and upper ends.
    amps: [[f32; 2]; 2],
    colour: [Tone; 2],
    hiss: Noise,
    low: [LowPass; 4],
    high: [HighPass; 4],
    /// Where the low-pass filters' frequencies are, in octaves above 1 Hz.
    pitch: [f32; 4],
    /// Which of them come in now, and rest where their columns put them.
    fresh: [bool; 4],
    bank: Bank,
    rings: [Ring; 3],
    stages: [Stages; 3],
    heights: [f32; 3],
    trigger: [Rise; 3],
    springs: [Springs; 2],
    /// What went into the springs in the first half of a sample, and what came out for the last two.
    wet_in: [f32; 2],
    wet: [[f32; 2]; 2],
    jumps: Jumps,
    /// The random voltages, which don't jump quite at once.
    moves: [Slew; 2],
    followers: [Follower; 2],
    timer: WaveTimer,
    timed: [f32; 2],
    slews: [Slew; 3],
    seq: Sequencer,
    /// Its clock, reset, start and stop columns.
    ways: [Press; 4],
    /// RECORD has been pressed, and not only loaded.
    armed: bool,
    /// The fourth layer's key is pinned to the reset.
    looped: bool,
    /// The song plays, and has started since the last block.
    song: bool,
    due: bool,
    tones: [Tone; 8],
    lifts: [Lift; 8],
    parts: Parts,
    dec: [Decimate2; 2],
    dc: [(f32, f32); 2],
    /// The settings as they were last read, what they come to, and that smoothed.
    patch: Option<Patch>,
    goal: [f32; COUNT],
    now: Knobs,
    /// Samples until `now` has settled on `goal`.
    gliding: u32,
    glide: f32,
    keys: Manuals,
    bend: f32,
    wheel: f32,
    /// The switches as they were last: the envelopes' buttons, RECORD, and which way the sequencer runs.
    was: Option<([bool; 4], i32)>,
    /// A key, an envelope's button or RUN has been touched since the start, a load or the last "all off". Until then nothing sounds.
    awake: bool,
    /// It has faded out, as far as has been looked.
    faded: bool,
    pace: Pace,
    /// It has sounded since everything was last at rest.
    stirred: bool,
    open: f32,
    meters: [f32; 8],
    /// How far each channel's switch has let it through.
    gates: [f32; 8],
    counter: WaveTimer,
    hertz: Option<f32>,
    scope: Scope,
}

/// What the circuits' parts come to at this sample rate: twice the host's, but for the last two.
struct Parts {
    sum: f32,
    high_sum: f32,
    sine: f32,
    noise: [f32; 2],
    noise_tone: ToneParts,
    tone: ToneParts,
    lift: f32,
    slow_sum: f32,
    pitch: f32,
}
impl Parts {
    fn new(sr: f32) -> Self {
        let two = 2.0 * sr;
        Self {
            sum: pole(SUM_HZ, two),
            high_sum: pole(HIGH_SUM_HZ, two),
            sine: Sine::top(two),
            // 22 nF and 100 k ahead of an amplifier that makes 46 times as much of what is below 21 kHz
            noise: [pole(72.0, two), pole(21e3, two)],
            noise_tone: ToneParts::new(two, 10e3, 2.24),
            tone: ToneParts::new(two, 1e9, 1.70),
            lift: Lift::pole(two),
            slow_sum: pole(SUM_HZ, sr),
            pitch: pole(PITCH_HZ, sr),
        }
    }
}

/// The oscilloscope's traces: a sweep starts when the first goes up through nothing, or after a while without that.
struct Scope {
    /// Being drawn, and drawn.
    next: [[f32; show::TRACE]; 2],
    done: [[f32; show::TRACE]; 2],
    at: usize,
    /// Samples into this point, and since the last sweep.
    part: u32,
    waited: u32,
    rise: Rise,
}
impl Default for Scope {
    fn default() -> Self {
        Self { next: [[0.0; show::TRACE]; 2], done: [[0.0; show::TRACE]; 2], at: 0, part: 0, waited: 0, rise: Rise::default() }
    }
}
impl Scope {
    /// `point`: samples to a point. With `round` the second is drawn against the first, and nothing starts a sweep.
    #[inline]
    fn next(&mut self, x: [f32; 2], point: u32, round: bool) {
        let rises = self.rise.next(x[0]).is_some();
        if self.at == 0 && self.part == 0 && !rises && !round {
            self.waited += 1;
            if self.waited < 4800 { return }
        }
        self.waited = 0;
        if self.part == 0 { (self.next[0][self.at], self.next[1][self.at]) = (x[0], x[1]) }
        self.part += 1;
        if self.part < point { return }
        (self.part, self.at) = (0, self.at + 1);
        if self.at == show::TRACE { (self.done, self.at) = (self.next, 0) }
    }
}

type Knobs = [f32; COUNT];

impl Desk {
    #[inline]
    fn put(&mut self, row: usize, volts: f32, most: f32) {
        self.volts[row] = if volts.is_finite() { volts.clamp(-most, most) } else { 0.0 };
    }
    /// The column's sum, `n` columns after this one.
    #[inline]
    fn col(&self, column: J, n: usize) -> f32 {
        self.wires.sum(column as usize + n, &self.volts)
    }
    #[inline]
    fn runs(&self, module: usize) -> bool {
        self.run >> module & 1 != 0
    }
    /// How far oscillator `i`'s ramp turns sooner for what is at its sync input.
    #[inline]
    fn pulled(&self, i: usize) -> f32 {
        if !self.wires.fed(J::osc1_sync as usize + i) { return 0.0 }
        self.col(J::osc1_sync, i) * if i < 6 { SINE_PULL } else { PULL }
    }
    /// The volts at a frequency's column, `n` after the first oscillator's, as its amplifier passes them.
    #[inline]
    fn summed(&mut self, n: usize, x: f32, k: f32) -> f32 {
        self.bent[n] += (x - self.bent[n]) * k;
        self.bent[n]
    }

    /// Oscillators 7 to 12.
    #[inline]
    fn pair(&mut self, i: usize, k: &Knobs, sr: f32) {
        let slow = i >= 3;
        let s = if slow { at(set::OSC10, i - 3, 0) } else { at(set::OSC7, i, 0) };
        let row = if slow { J::osc10_square as usize + 2 * (i - 3) } else { J::osc7_square as usize + 2 * i };
        let (lo, hi) = if slow { (0.025, 500.0) } else { (0.25, 20_000.0) };
        let volts = self.col(J::osc7_freq, i);
        let volts = self.summed(6 + i, volts, if slow { self.parts.slow_sum } else { self.parts.sum });
        let hz = (k[s] + volts / OCTAVE).exp2().clamp(lo, hi);
        let pull = self.pulled(6 + i);
        let [tri, square] = self.pairs[i].next(hz / sr, 2.0 * k[s + 2] - 1.0, 0.02 + 0.96 * k[s + 1], pull);
        self.put(row, square * taper(k[s + 3]), RAIL);
        self.put(row + 1, tri * taper(k[s + 4]), RAIL);
    }

    /// Once for each sample of the host, before the two steps: everything that moves slowly.
    #[inline]
    fn slow(&mut self, p: &Patch, k: &Knobs) {
        let sr = self.sr;
        let held = self.wires.uses(J::left_x);
        for (i, s) in [set::UPPER, set::LOWER].into_iter().enumerate() {
            let row = J::upper_pitch as usize + 3 * i;
            let m = &mut self.keys.each[i];
            let gate = m.gate();
            let key = m.key - MIDDLE_KEY + if held { 0.0 } else { self.bend * BEND };
            let touch = TOUCH * m.velocity * k[at(s, 0, 1)];
            self.put(row, key / 12.0 * k[at(s, 0, 0)], MOST);
            self.put(row + 1, touch, RAIL);
            self.put(row + 2, if gate { SLOW * k[at(s, 0, 2)] } else { 0.0 }, RAIL);
        }
        for (i, s) in [set::LEFT, set::RIGHT].into_iter().enumerate() {
            // the wheels move the left one
            let (x, y) = if i == 0 { (if held { self.bend } else { 0.0 }, self.wheel) } else { (0.0, 0.0) };
            let row = J::left_y as usize + 2 * i;
            self.put(row, STICK * square(k[at(s, 0, 3)]) * (k[at(s, 0, 1)] + y).clamp(-1.0, 1.0), RAIL);
            self.put(row + 1, STICK * square(k[at(s, 0, 2)]) * (k[at(s, 0, 0)] + x).clamp(-1.0, 1.0), RAIL);
        }
        if self.runs(places::RANDOM) {
            let s = at(set::RANDOM, 0, 0);
            let (v, first) = self.jumps.next(k[s].exp2(), k[s + 1], sr);
            self.put(J::random_key as usize, if first { SLOW * k[s + 4] } else { 0.0 }, RAIL);
            for i in 0..2 {
                let y = self.moves[i].next(SLOW * square(k[s + 2 + i]) * v[i], JUMP_S, sr);
                self.put(J::random1 as usize + i, y, RAIL);
            }
        }
        self.sequence(p, k);
        for i in 0..2 {
            if !self.runs(places::FOLLOWER + i) { continue }
            let x = self.col(J::follow1_in, i);
            let octaves = self.followers[i].next(x);
            self.put(J::follow1 as usize + i, octaves * k[at(set::FOLLOW, i, 0)], RAIL);
        }
        if self.runs(places::PITCH) {
            let x = self.col(J::pitch_in, 0);
            let octaves = self.timer.next(x).map_or(0.0, |hz| (hz / MIDDLE_C).log2());
            self.timed[0] += (octaves - self.timed[0]) * self.parts.pitch;
            self.timed[1] += (self.timed[0] - self.timed[1]) * self.parts.pitch;
            let octaves = self.timed[1];
            self.put(J::pitch_out as usize, octaves * k[at(set::PITCH, 0, 0)], RAIL);
        }
        for i in 0..3 {
            if !self.runs(places::SLEW + i) { continue }
            let s = (k[at(set::SLEW, i, 0)] + self.col(J::slew1_rate, i) / OCTAVE).exp2().clamp(0.001, 10.0);
            let x = self.col(J::slew1_in, i);
            let y = self.slews[i].next(x, s, sr);
            self.put(J::slew1 as usize + i, y, MOST);
        }
        for i in 0..3 {
            if self.runs(places::OSC + 9 + i) { self.pair(3 + i, k, sr) }
        }
        for i in 0..3 {
            if !self.runs(places::ENVELOPE + i) { continue }
            let (s, c) = (at(set::ENV, i, 0), 5 * i);
            let mode = match p.0[s] as i32 { 0 => Mode::Free, 1 => Mode::Hold, 2 => Mode::Single, _ => Mode::Multi };
            let key = p.on(s + 8) || self.col(J::env1_key, c) > PRESSED;
            let x = self.col(J::env1_trig, i);
            if self.trigger[i].next(x).is_some() { self.stages[i].trigger() }
            let times = std::array::from_fn(|n| (k[s + 1 + n] + self.col(J::env1_delay, c + n) / OCTAVE).exp2().clamp(0.001, LONGEST_S));
            let heights = self.stages[i].next(mode, key, times, sr);
            self.heights[i] = loudness(heights[0]);
            for n in 0..2 { self.put(J::env1_t1 as usize + 2 * i + n, SLOW * heights[n] * square(k[s + 5 + n]), RAIL) }
        }
    }

    #[inline]
    fn sequence(&mut self, p: &Patch, k: &Knobs) {
        let ways: [bool; 4] = std::array::from_fn(|n| {
            let column = J::seq_clock as usize + n;
            self.wires.fed(column) && { let x = self.wires.sum(column, &self.volts); self.ways[n].next(x) }
        });
        let song = p.0[set::CLOCK] > 0.5;
        let hz = set::clock_hz(k[set::RATE]);
        let run = p.0[set::RUN] as i32;
        self.seq.next(&Input {
            hz,
            by_song: song.then(|| set::DIVISIONS[(p.0[set::DIVISION] as usize).min(7)]),
            fed: self.wires.fed(J::seq_clock as usize),
            clock: ways[0],
            reset: ways[1] || p.on(set::RESET),
            start: ways[2],
            stop: ways[3],
            backwards: run == 2,
            halt: [Halt::Never, Halt::EachNote, Halt::NoteEnd][(p.0[set::HALT] as usize).min(2)],
            layer: p.0[set::LAYER] as u8,
            record: self.armed && p.on(set::RECORD),
            rewrite: p.on(set::REWRITE),
            erase: p.on(set::ERASE),
            key: self.col(J::seq_key_in, 0) > PRESSED,
            first: self.col(J::seq_ace_in, 0),
            second: self.col(J::seq_bdf_in, 0),
            looped: self.looped,
        });
        // a range in the middle of its travel gives back what was recorded
        for n in 0..3 {
            let (first, second, on) = self.seq.layer(n);
            let (row, s) = (J::seq_a as usize + 3 * n, at(set::SEQ, 0, 3 * n));
            self.put(row, 2.0 * k[s] * first, RAIL);
            self.put(row + 1, 2.0 * k[s + 1] * second, RAIL);
            self.put(row + 2, if on { SLOW * k[s + 2] } else { 0.0 }, RAIL);
        }
        let key4 = if self.seq.layer(3).2 { SLOW * k[at(set::SEQ, 0, 9)] } else { 0.0 };
        self.put(J::key4 as usize, key4, RAIL);
        self.put(J::seq_key4 as usize, key4, RAIL);
        self.put(J::clock as usize, self.seq.pulse() as u8 as f32, RAIL);
        self.put(J::seq_speed as usize, SLOW * hz.abs() / 200.0, RAIL);
    }
    /// The oscilloscope and the frequency meter.
    #[inline]
    fn look(&mut self) {
        if self.wires.fed(J::counter as usize) {
            let x = self.col(J::counter, 0);
            self.hertz = self.counter.next(x);
        }
        let round = self.wires.fed(J::scope_x as usize);
        let first = self.col(J::scope_y1, 0) + self.col(J::cv_scope, 0);
        let (x, point) = if round { ([self.col(J::scope_x, 0), first], 2) } else { ([first, self.col(J::scope_y2, 0)], (0.02 * self.sr) as u32 / show::TRACE as u32) };
        self.scope.next(x, point, round);
    }

    /// One step at twice the host's rate: the modules in a fixed order, each with the volts of those before it from this step and of those after it
    /// from the last. `second`: of the two steps in a sample.
    #[inline]
    fn step(&mut self, k: &Knobs, sr: f32, second: bool) {
        for i in 0..3 {
            if self.runs(places::OSC + 6 + i) { self.pair(i, k, sr) }
        }
        for i in 0..6 {
            if !self.runs(places::OSC + i) { continue }
            let s = at(set::OSC, i, 0);
            let volts = self.col(J::osc1_freq, i);
            let volts = self.summed(i, volts, self.parts.sum);
            let hz = (k[s] + volts / OCTAVE).exp2().clamp(0.25, 20_000.0);
            let pull = self.pulled(i);
            let [sine, ramp] = self.sines[i].next(hz / sr, 2.0 * k[s + 1] - 1.0, pull, self.parts.sine);
            self.put(J::osc1_sine as usize + 2 * i, sine * taper(k[s + 2]), RAIL);
            self.put(J::osc1_ramp as usize + 2 * i, ramp * taper(k[s + 3]), RAIL);
        }
        for i in 0..2 {
            if !self.runs(places::NOISE + i) { continue }
            let ([low, high], [l, h]) = (self.amps[i], self.parts.noise);
            let white = self.white[i].next();
            let low = low + (white - low) * l;
            let high = high + (white - low - high) * h;
            self.amps[i] = [low, high];
            let x = self.colour[i].next(high, k[at(set::NOISE, i, 0)], &self.parts.noise_tone);
            self.put(J::noise1 as usize + i, NOISE * x * taper(k[at(set::NOISE, i, 1)]), RAIL);
        }
        for i in 0..8 {
            if !self.runs(places::FILTER + i) { continue }
            let s = at(set::LOW, 0, 0) + 3 * i;
            let (x, volts) = (self.col(J::filter1_in, i), self.col(J::filter1_freq, i));
            let hiss = HISS * self.hiss.next();
            let y = if i < 4 {
                let fresh = std::mem::take(&mut self.fresh[i]);
                let volts = self.summed(12 + i, volts, if fresh { 1.0 } else { self.parts.sum });
                let to = (k[s] + volts / OCTAVE).clamp(0.0, 14.3);
                if fresh {
                    self.pitch[i] = to;
                    self.low[i].settle(to.exp2(), k[s + 1]);
                }
                let most = 1.0 / (FILTER_SLEW_S * sr);
                self.pitch[i] += (to - self.pitch[i]).clamp(-most, most);
                self.low[i].next(x + hiss, self.pitch[i].exp2(), k[s + 1])
            } else {
                let volts = self.summed(12 + i, volts, self.parts.high_sum);
                self.high[i - 4].next(x + hiss, (k[s] + volts / OCTAVE).clamp(0.0, 14.3).exp2(), k[s + 1])
            };
            self.put(J::filter1 as usize + i, RAIL * overload(y * taper(k[s + 2]) / RAIL), RAIL);
        }
        if self.runs(places::BANK) {
            let (x, s) = (self.col(J::bank_in, 0), at(set::BANK, 0, 0));
            let mut sum = 0.0;
            for i in 0..8 {
                if k[s + i] > 1e-4 { sum += taper(k[s + i]) * self.bank.band(i, x) }
            }
            self.put(J::bank as usize, RAIL * overload(sum / RAIL), RAIL);
        }
        for i in 0..3 {
            if !self.runs(places::RING + i) { continue }
            let x = [self.col(J::ring1_a, 2 * i), self.col(J::ring1_a, 2 * i + 1)];
            let y = self.rings[i].next(x);
            self.put(J::ring1 as usize + i, y * taper(k[at(set::RING, i, 0)]), RAIL);
        }
        for i in 0..3 {
            if !self.runs(places::ENVELOPE + i) { continue }
            let x = self.col(J::env1_in, i) * self.heights[i] * taper(k[at(set::ENV, i, 7)]);
            self.put(J::env1 as usize + i, RAIL * overload(x / RAIL), RAIL);
        }
        for i in 0..2 {
            if !self.runs(places::REVERB + i) { continue }
            // the level is ahead of the springs: what is in them rings on when it is turned down
            let dry = self.col(J::reverb1_in, i) * taper(k[at(set::REVERB, i, 1)]);
            // the springs pass nothing that needs the doubled rate
            if second {
                self.wet[i] = [self.wet[i][1], self.springs[i].next(0.5 * (self.wet_in[i] + dry))];
            } else {
                self.wet_in[i] = dry;
            }
            let wet = if second { self.wet[i][0] } else { 0.5 * (self.wet[i][0] + self.wet[i][1]) };
            let mix = (k[at(set::REVERB, i, 0)] + self.col(J::reverb1_mix, i) / 4.0).clamp(0.0, 1.0);
            // one resistance does both: less of the dry sound is more of the springs
            let y = dry * (1.0 - mix) + WET * wet * (LEAST_WET + (1.0 - LEAST_WET) * mix);
            self.put(J::reverb1 as usize + i, RAIL * overload(y / RAIL), RAIL);
        }
        for i in 0..8 {
            if !self.runs(places::OUT + i) { continue }
            let db = (channel_db(k[at(set::OUT, i, 3)]) + 20.0 * std::f32::consts::LOG10_2 * self.col(J::level1, i) / OCTAVE).min(20.0);
            let gain = ((std::f32::consts::LN_10 / 20.0 * db).exp() - 1e-3).max(0.0);
            let x = self.col(J::ch1, i) + if i < 4 { self.col(J::cv_ch1, i) } else { 0.0 };
            self.put(J::out1 as usize + i, RAIL * overload(x * gain / RAIL), RAIL);
            self.volts[J::cv_out1 as usize + i] = self.volts[J::out1 as usize + i];
        }
    }

    /// Once for each sample: the knobs come nearer to where they were put, so that a controller's 128 steps don't zip.
    #[inline]
    fn glide(&mut self, now: &mut Knobs) {
        if self.gliding == 0 { return }
        self.gliding -= 1;
        if self.gliding == 0 { return *now = self.goal }
        for (n, g) in now.iter_mut().zip(&self.goal) { *n += (g - *n) * self.glide }
    }
    /// The modules that run now; what one of them last did is forgotten when it stops.
    fn rerun(&mut self) {
        let (gone, come) = (self.run & !self.wires.run(), self.wires.run() & !self.run);
        self.run = self.wires.run();
        for i in 0..4 {
            self.fresh[i] |= come >> (places::FILTER + i) & 1 != 0;
            if come >> (places::FILTER + 4 + i) & 1 != 0 { self.high[i].sing(self.goal[at(set::HIGH, i, 1)]) }
        }
        if gone == 0 { return }
        for (v, p) in self.volts.iter_mut().zip(PLACES) {
            if gone >> p.module & 1 != 0 { *v = 0.0 }
        }
        for m in (0..MODULES.len()).filter(|m| gone >> m & 1 != 0) { self.rest(m) }
    }
    fn rest(&mut self, module: usize) {
        use places::*;
        match module {
            BANK => self.bank.reset(),
            m if (ENVELOPE..ENVELOPE + 3).contains(&m) => (self.stages[m - ENVELOPE], self.heights[m - ENVELOPE]) = (Stages::default(), 0.0),
            m if (REVERB..REVERB + 2).contains(&m) => {
                self.springs[m - REVERB].clear();
                (self.wet_in[m - REVERB], self.wet[m - REVERB]) = (0.0, [0.0; 2]);
            }
            m if (SLEW..SLEW + 3).contains(&m) => self.slews[m - SLEW].reset(),
            m if (FOLLOWER..FOLLOWER + 2).contains(&m) => self.followers[m - FOLLOWER] = Follower::new(self.sr),
            PITCH => (self.timer, self.timed) = (WaveTimer::new(self.sr), [0.0; 2]),
            RANDOM => self.moves = Default::default(),
            m if (RING..RING + 3).contains(&m) => self.rings[m - RING].settle(),
            SCOPE => (self.counter, self.hertz, self.scope) = (WaveTimer::new(self.sr), None, Scope::default()),
            m if m < 8 => self.meters[m] = 0.0,
            _ => {}
        }
    }
    /// Nothing goes on inside, and knobs that move until it sounds again don't glide.
    fn still(&mut self) {
        (0..MODULES.len()).for_each(|m| self.rest(m));
        self.volts = [0.0; wires::COUNT];
        (self.dc, self.stirred) = ([(0.0, 0.0); 2], false);
        self.dec.iter_mut().for_each(Decimate2::reset);
    }
    fn sleep(&mut self) {
        self.awake = false;
        self.seq.rest();
    }
    /// Something is touched: a sequence starts from its beginning.
    fn wake(&mut self, run: i32) {
        if !self.awake {
            self.seq.run([0, 1, -1][run.clamp(0, 2) as usize]);
            self.seq.home(run == 2, self.looped);
        }
        self.awake = true;
    }
    /// The switches that do something when they move.
    fn switches(&mut self, p: &Patch) {
        self.keys.share(p.share());
        let run = p.0[set::RUN] as i32;
        let now = ([p.on(at(set::ENV, 0, 8)), p.on(at(set::ENV, 1, 8)), p.on(at(set::ENV, 2, 8)), p.on(set::RECORD)], run);
        let first = self.was.is_none();
        let was = self.was.replace(now).unwrap_or(now);
        self.armed &= now.0[3];
        if first || self.since_load < LOADING_S * self.sr {
            // where a patch or a project puts them is where they are, not a touch
            if run != was.1 && self.awake { self.seq.run([0, 1, -1][run.clamp(0, 2) as usize]) }
            return;
        }
        if (0..3).any(|i| now.0[i] && !was.0[i]) { self.wake(run) }
        self.armed |= now.0[3] && !was.0[3];
        if run != was.1 {
            if self.awake { self.seq.run([0, 1, -1][run.clamp(0, 2) as usize]) } else if run != 0 { self.wake(run) }
        }
    }
    /// What each setting comes to before it is smoothed: octaves above 1 Hz, or above a second; the rest as they are.
    fn read(&mut self, p: &Patch) {
        if self.patch == Some(*p) { return }
        self.patch = Some(*p);
        self.gliding = (0.08 * self.sr) as u32;
        let mut i = 0;
        for s in SETS {
            for _ in 0..s.count {
                for (_, _, scale) in s.each {
                    self.goal[i] = match scale {
                        Scale::Hertz(_, hz) => hz(p.0[i]).log2(),
                        Scale::Seconds(..) => p.0[i].log2(),
                        Scale::KeysAnOctave => per_octave(p.0[i]),
                        _ => p.0[i],
                    };
                    i += 1;
                }
            }
        }
    }
}

// What never stops, as it is when the desk is switched on.
fn sines() -> [Sine; 6] {
    [0.13, 0.41, 0.77, 0.29, 0.63, 0.91].map(Sine::new)
}
fn pairs() -> [Pair; 6] {
    [0.57, 0.31, 0.83, 0.0, 0.0, 0.0].map(|at| Pair::new(&TRIANGLE, at))
}
fn whites() -> [Noise; 2] {
    [Noise::new(0x4b1d_7739), Noise::new(0x2e61_a35b)]
}
fn hiss() -> Noise {
    Noise::new(0x1f3d_5b79)
}
fn jumps() -> Jumps {
    Jumps::new(0x7c15_9e37)
}
impl Engine for Desk {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        let two = 2.0 * sr;
        let (low, high, ring) = (LowPass::new(two), HighPass::new(two), Ring::new(two));
        Self {
            sr,
            wires: Wires::new(sr),
            version: None,
            loads: 0,
            since_load: 0.0,
            volts: [0.0; wires::COUNT],
            run: 0,
            sines: sines(),
            pairs: pairs(),
            bent: [0.0; 20],
            white: whites(),
            amps: [[0.0; 2]; 2],
            colour: Default::default(),
            hiss: hiss(),
            low: std::array::from_fn(|_| low.clone()),
            high: std::array::from_fn(|_| high.clone()),
            pitch: [8.0; 4],
            fresh: [true; 4],
            bank: Bank::new(two),
            rings: std::array::from_fn(|_| ring.clone()),
            stages: Default::default(),
            heights: [0.0; 3],
            trigger: Default::default(),
            springs: PASS_S.map(|s| Springs::new(sr, s, DIES_S).reaching(REACH_HZ[0], REACH_HZ[1], sr)),
            wet_in: [0.0; 2],
            wet: [[0.0; 2]; 2],
            jumps: jumps(),
            moves: Default::default(),
            followers: [Follower::new(sr), Follower::new(sr)],
            timer: WaveTimer::new(sr),
            timed: [0.0; 2],
            slews: Default::default(),
            seq: Sequencer::new(sr),
            ways: Default::default(),
            armed: false,
            looped: false,
            song: false,
            due: false,
            tones: Default::default(),
            lifts: Default::default(),
            parts: Parts::new(sr),
            dec: Default::default(),
            dc: [(0.0, 0.0); 2],
            patch: None,
            goal: [0.0; COUNT],
            now: [0.0; COUNT],
            gliding: 0,
            glide: 1.0 - (-1.0 / (0.006 * sr)).exp(),
            keys: Manuals::new(sr),
            bend: 0.0,
            wheel: 0.0,
            was: None,
            awake: false,
            faded: false,
            pace: Pace::default(),
            stirred: false,
            open: 0.0,
            meters: [0.0; 8],
            gates: [0.0; 8],
            counter: WaveTimer::new(sr),
            hertz: None,
            scope: Scope::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.keys.share(p.share());
        self.keys.on(note, velocity, p.again());
        self.wake(p.0[set::RUN] as i32);
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.keys.off(note, p.again());
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.keys.pedal(on, p.again());
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.keys.clear();
        self.sleep();
        // a sequence that goes by the song starts again, if that plays
        self.due = self.song;
    }
    fn reset(&mut self) {
        let sr = self.sr;
        self.wires.renew();
        // the pins, the tape and the settings are read again. The switches stay as they are, and so does a sequencer that is told to record
        (self.version, self.run) = (None, 0);
        (self.patch, self.goal, self.now, self.gliding) = (None, [0.0; COUNT], [0.0; COUNT], 0);
        self.still();
        self.low.iter_mut().for_each(LowPass::renew);
        self.rings.iter_mut().for_each(Ring::renew);
        (self.sines, self.pairs, self.white, self.hiss, self.jumps) = (sines(), pairs(), whites(), hiss(), jumps());
        (self.bent, self.amps, self.colour, self.pitch, self.fresh) = ([0.0; 20], [[0.0; 2]; 2], Default::default(), [8.0; 4], [true; 4]);
        (self.trigger, self.ways, self.looped, self.song, self.due) = (Default::default(), Default::default(), false, false, false);
        (self.tones, self.lifts, self.gates) = (Default::default(), Default::default(), [0.0; 8]);
        self.seq.renew();
        self.keys.renew(sr);
        (self.awake, self.open, self.faded, self.pace) = (false, 0.0, false, Pace::default());
    }
    fn transport(&mut self, t: &Transport) {
        let plays = t.beat.is_some();
        self.due = plays && (self.due || !self.song);
        self.song = plays;
        self.seq.follow(t);
    }
    fn tape(&mut self, t: &Arc<Tape>) {
        if !Arc::ptr_eq(t, &self.seq.tape) { self.seq.tape = t.clone() }
    }
    fn pins(&mut self, b: &Board) {
        let (version, loads) = (b.version(), b.loads());
        if self.version != Some(version) {
            self.version = Some(version);
            self.wires.set(b);
            self.looped = b.pin(J::key4 as usize, J::seq_reset as usize).is_some();
            self.rerun();
        }
        if self.loads != loads {
            (self.loads, self.since_load, self.armed) = (loads, 0.0, false);
            // a patch must not start a drone by itself, nor may the last one's go on
            if !self.keys.down() { self.sleep() }
        }
    }
    fn show(&mut self, s: &Screen) {
        // no finer than can be seen, so that the panel isn't drawn again for nothing
        for (i, m) in self.meters.iter().enumerate() { s.put(show::METERS + i, (m * 25.0).round() / 25.0) }
        for (i, e) in self.stages.iter().enumerate() { s.put(show::LAMPS + i, (self.awake && e.lit()) as u8 as f32) }
        s.put(show::HERTZ, self.hertz.unwrap_or(0.0));
        s.put(show::COUNT, self.seq.count() as f32);
        s.put(show::GOING, if self.awake { self.seq.going() as f32 } else { 0.0 });
        s.put(show::RECORDS, self.armed as u8 as f32);
        if let Some(p) = &self.patch {
            s.put(show::BEAT, if p.0[set::CLOCK] > 0.5 { set::DIVISIONS[(p.0[set::DIVISION] as usize).min(7)] as f32 } else { 10.0 });
        }
        let on = [J::scope_y1, J::cv_scope, J::scope_y2, J::scope_x].map(|j| self.wires.fed(j as usize));
        let mode = if on[3] { 3.0 } else if on[2] { 2.0 } else if on[0] || on[1] { 1.0 } else { 0.0 };
        s.put(show::SCOPE, mode);
        if mode == 0.0 { return }
        for (k, trace) in self.scope.done.iter().enumerate() {
            for (i, v) in trace.iter().enumerate() { s.put(show::TRACES + k * show::TRACE + i, (v * 50.0).round() / 50.0) }
        }
    }
    fn sounding(&self) -> u128 {
        // the sequencer's steps are semitones, from the keyboard's low C
        let played = (0..3).filter_map(|n| { let (v, _, on) = self.seq.layer(n); on.then(|| 1u128 << (MIDDLE_KEY + v * 24.0).round() as u32) });
        self.keys.sounding() | if self.awake { played.fold(0, |a, b| a | b) } else { 0 }
    }
    fn silent(&self) -> bool {
        !self.awake && self.open == 0.0
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.switches(p);
        self.since_load += left.len() as f32;
        self.read(p);
        // a sequence that goes by the song starts with it
        if std::mem::take(&mut self.due) && p.0[set::CLOCK] > 0.5 && p.0[set::RUN] > 0.5 { self.wake(p.0[set::RUN] as i32) }
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Desk {
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        // that it has faded out is found out when it is time
        self.faded = self.silent() && (due || self.faded);
        if self.faded {
            // or the last patch's reverberation would come back with the next key
            if self.stirred { self.still() }
            self.wires.snap();
            self.rerun();
            // its switches still move it, for the panel
            if p.on(set::RESET) { self.seq.home(false, self.looped) }
            self.meters = [0.0; 8];
            left.fill(0.0);
            right.fill(0.0);
            return;
        }
        if !self.stirred {
            // knobs that moved in silence don't glide
            (self.now, self.gliding) = (self.goal, 0);
            self.fresh = [true; 4];
            for i in 0..4 { self.high[i].sing(self.goal[at(set::HIGH, i, 1)]) }
        }
        let sr = self.sr;
        let voltages = !p.on(at(set::METERS, 0, 0));
        // the gains to both sides, of the channels that are heard
        let on: [f32; 8] = std::array::from_fn(|i| p.on(at(set::OUT, i, 2)) as u8 as f32);
        if !self.stirred { self.gates = on }
        self.stirred = true;
        let fade = 1.0 / (0.004 * sr);
        // out of the engine for as long as the modules read them
        let mut now = self.now;
        for (l, r) in left.iter_mut().zip(right) {
            self.open = if self.awake { (self.open + fade).min(1.0) } else { (self.open - fade).max(0.0) };
            self.glide(&mut now);
            if self.wires.step() { self.rerun() }
            self.slow(p, &now);
            let sides: [Option<(f32, f32)>; 8] = std::array::from_fn(|i| {
                let gate = &mut self.gates[i];
                *gate += (on[i] - *gate).clamp(-fade, fade);
                let gate = *gate;
                (self.runs(places::OUT + i) && gate > 0.0).then(|| {
                    let to = now[at(set::OUT, i, 1)];
                    (gate * pan(to), gate * pan(1.0 - to))
                })
            });
            let mut heard = [[0.0f32; 2]; 2];
            for (n, to) in heard.iter_mut().enumerate() {
                self.step(&now, 2.0 * sr, n == 1);
                for (i, side) in sides.iter().enumerate() {
                    let Some((s, c)) = side else { continue };
                    let x = self.tones[i].next(self.volts[J::out1 as usize + i], now[at(set::OUT, i, 0)], &self.parts.tone);
                    let x = self.lifts[i].next(x, self.parts.lift);
                    to[0] += x * c;
                    to[1] += x * s;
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
            if self.runs(places::SCOPE) { self.look() }
            for i in 0..8 {
                if !self.runs(places::OUT + i) { continue }
                let x = self.volts[J::out1 as usize + i];
                self.meters[i] += (if voltages { x } else { x.abs() * std::f32::consts::FRAC_PI_2 } - self.meters[i]) / (0.06 * sr);
            }
        }
        self.now = now;
    }
}

#[cfg(test)]
mod tests;
