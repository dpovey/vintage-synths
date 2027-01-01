//! Table-P82's sound. Eight voices, each with a main and a sub oscillator that read one wavetable, a four-pole low-pass, an amplifier and
//! three envelopes; two groups of settings, and an LFO for each. notes/findings.md says where the numbers come from and which are ours.
//!
//! The original works out envelopes, waves and pitches in software and sends them out from time to time, so they move in steps. `Patch::clean`
//! moves them smoothly, and reads the waves without the hardware's own overtones.

mod keys;

use keys::{Change, Keys, VOICES};
use synth_dsp::{
    Noise,
    arp::{Climb, Clock, OctaveArp, Transport},
    env::{Adsr, Env, Stage},
    filter::OtaLadder,
    lfo::{Lfo, LfoShape},
    note_hz,
    oversample::Decimate2,
    resample::Resample,
    wavetable::{CHIP, Clean, LAST, POSITIONS, Stepped, TABLES, UPPER, Waves, waves},
};
use synth_dsp::unit::Hz;
use synth_plugin::{Engine, Expression, READINGS};

pub use keys::MODES;

/// What the panel sets for a group. Knobs count 0..63, as the display does.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub lfo_delay: f32,
    pub lfo_wave: u8,
    pub lfo_rate: f32,
    pub attack_3: f32,
    pub decay_3: f32,
    pub amount_3: f32,
    /// Attack, decay, sustain, release.
    pub env_1: [f32; 4],
    pub env_2: [f32; 4],
    pub cutoff: f32,
    pub emphasis: f32,
    pub waves_osc: f32,
    pub waves_sub: f32,
    pub env_filter: f32,
    pub env_loud: f32,
    pub env_waves: f32,
    // the digital page
    pub upper: bool,
    pub sub: u8,
    pub key_waves: u8,
    pub key_filter: u8,
    pub key_loud: u8,
    pub mod_waves: bool,
    pub mod_filter: bool,
    pub mod_loud: bool,
    pub bend_to: u8,
    pub bend_by: u8,
    pub touch_waves: bool,
    pub touch_filter: bool,
    pub touch_loud: bool,
    pub touch_mod: bool,
    pub vel_filter: bool,
    pub vel_loud: bool,
    // the tuning page
    pub detune: u8,
    pub mod_main: bool,
    pub mod_sub: bool,
    pub env_main: bool,
    pub env_sub: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pattern { Up, UpTwice, Down, Alternating, Random }

#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub groups: [Group; 2],
    /// The one on the panel, which mode 0 plays.
    pub heard: usize,
    pub table: usize,
    pub mode: u8,
    /// The lowest key of the upper part.
    pub split: u8,
    /// Semitones above the key, voice by voice.
    pub semitones: [f32; VOICES],
    /// Of the A above middle C.
    pub tune: Hz,
    /// 0..63, as if the modulation wheel stood there.
    pub depth: f32,
    /// 0 mono, 1 one group on each side.
    pub basis: f32,
    pub volume: f32,
    /// None while the arpeggiator is stopped.
    pub pattern: Option<Pattern>,
    /// Beats from one of its notes to the next.
    pub beat: f64,
    pub hold: bool,
    pub clean: bool,
}

// What the knobs mean; `v` is 0..63. The Wave 2's manual gives the longest times, and the rest of the curves are ours.
const TOP: f32 = 63.0;
pub fn attack_s(v: f32) -> f32 { 0.002 * 7500f32.powf(v / TOP) }
pub fn fall_s(v: f32) -> f32 { 0.006 * 5000f32.powf(v / TOP) }
pub fn lfo_hz(v: f32) -> f32 { 0.05 * 500f32.powf(v / TOP) }
pub fn delay_s(v: f32) -> f32 { 4.0 * (v / TOP).powi(2) }
/// Steps of the CUTOFF knob to hertz. At the top nothing is cut.
pub fn cutoff_hz(steps: f32) -> f32 { 20.0 * (10.0 * steps.clamp(-6.0, TOP) / TOP).exp2() }
/// From here on an attack runs to its end and falls again whether the key is held or not.
pub const AUTOMATIC: f32 = 52.0;

/// DETU, in cents. The first four are ours; the original's manual only says "weak" to "strongest".
pub const DETUNE: [f32; 8] = [0.0, 3.0, 6.0, 12.0, 20.0, 700.0, 1200.0, 2400.0];
/// BI, in semitones.
pub const INTERVAL: [f32; 4] = [2.0, 4.0, 7.0, 12.0];
/// KF: octaves of cutoff to an octave of keys. 0, 3 and 7 are documented.
pub const KEY_FILTER: [f32; 8] = [0.0, 0.33, 0.67, 1.0, 1.25, 1.5, 1.75, 2.0];
/// KW: positions to a key. At 4 the table lies evenly over the keyboard.
pub const KEY_WAVES: [f32; 8] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 4.0];
/// What the bender moves, by BD: pitch, filter, waves, and the sub's pitch alone.
const BENDS: [[bool; 4]; 8] = {
    const O: bool = true;
    const N: bool = false;
    [[N, N, N, N], [O, N, N, N], [N, O, N, N], [N, N, O, N], [N, N, N, O], [O, O, N, N], [O, N, O, N], [N, O, O, N]]
};
/// At full bend, by BI: steps of cutoff, and positions.
const BEND_STEPS: [f32; 4] = [8.0, 16.0, 32.0, 63.0];

/// The lowest key of the original, where a table laid over the keyboard starts, and the key at which KF leaves the cutoff alone.
const LOWEST: f32 = 36.0;
const MIDDLE: f32 = 60.0;
const STEPS_PER_OCTAVE: f32 = 6.3;
// how far modulation and pressure go at full; ours
const VIBRATO: f32 = 1.0;
const MOD_WAVES: f32 = 32.0;
const MOD_FILTER: f32 = 20.0;
const MOD_LOUD: f32 = 0.45;
const TOUCH_WAVES: f32 = 32.0;
const TOUCH_FILTER: f32 = 24.0;
const ENV_3_PITCH: f32 = 12.0;
/// The filter chip rings on its own above about 0.91 of this model's resonance; the factory set it just below.
const RESONANCE: f32 = 0.88;
const DRIVE: f32 = 0.5;
const OUTPUT: f32 = 0.30;

/// Seconds between two looks of the original's software at a voice. Not documented; ours.
const LOOK_S: f32 = 0.005;
/// Samples between two looks when it is clean.
const CLOSE: usize = 16;
/// How fast voltages follow, and clean waves.
const SETTLE_S: f32 = 0.0012;

struct Voice {
    stepped: [Stepped; 2],
    clean: [Clean; 2],
    resample: Resample,
    filter: OtaLadder,
    env: [Env; 3],
    lit: bool,
    key: u8,
    velocity: f32,
    gate: bool,
    /// Which group it plays, from the moment its note began.
    group: usize,
    /// Its filter is not quite like the others'.
    quirk: f32,
    now: Looked,
    // on their way to what was looked up last
    cutoff: f32,
    amp: f32,
    at: [f32; 2],
}
/// What the software sets a voice to.
#[derive(Clone, Copy, Default)]
struct Looked {
    hz: [f32; 2],
    /// Places in the table, and whether the sub sounds.
    at: [f32; 2],
    sub: bool,
    cutoff: f32,
    resonance: f32,
    amp: f32,
}

/// A straight rise, then the curve of a voltage that leaks away.
fn envelope() -> Env {
    Env::with_target(8.0)
}

impl Voice {
    fn new(i: usize, sr2: f32) -> Self {
        let (phase, quirk) = Self::own(i);
        Self {
            stepped: phase.map(Stepped::at_phase),
            clean: phase.map(Clean::at_phase),
            resample: Resample::new(CHIP, sr2 as f64),
            filter: OtaLadder::new(0.0),
            env: std::array::from_fn(|_| envelope()),
            lit: false,
            key: 60,
            velocity: 1.0,
            gate: false,
            group: 0,
            quirk,
            now: Looked::default(),
            cutoff: 1000.0,
            amp: 0.0,
            at: [0.0; 2],
        }
    }
    /// Where its oscillators start, and its quirk.
    fn own(i: usize) -> ([f32; 2], f32) {
        let mut n = Noise::new(0x6d2b_79f5_u32.wrapping_mul(2 * i as u32 + 3));
        for _ in 0..8 { n.next(); }
        ([0.5 + 0.49 * n.next(), 0.5 + 0.49 * n.next()], 1.0 + 0.015 * n.next())
    }
    /// As a new one, without taking memory.
    fn renew(&mut self, i: usize) {
        let phase = Self::own(i).0;
        (self.stepped, self.clean) = (phase.map(Stepped::at_phase), phase.map(Clean::at_phase));
        self.resample.renew();
        self.filter.reset();
        self.env = std::array::from_fn(|_| envelope());
        (self.lit, self.key, self.velocity, self.gate, self.group) = (false, 60, 1.0, false, 0);
        (self.now, self.cutoff, self.amp, self.at) = (Looked::default(), 1000.0, 0.0, [0.0; 2]);
    }
    fn release(&mut self, p: &Patch) {
        self.gate = false;
        let g = &p.groups[self.group];
        for (e, attack) in [(0, g.env_1[0]), (1, g.env_2[0])] {
            // an automatic one falls by itself when it has risen
            if attack < AUTOMATIC || self.env[e].stage().1 != Stage::Attack { self.env[e].release() }
        }
    }
    fn start(&mut self, note: u8, velocity: f32, group: usize) {
        (self.key, self.velocity, self.gate, self.group) = (note, velocity, true, group);
        // the loudness goes on from where it is, or it would click
        (self.env[0], self.env[2]) = (envelope(), envelope());
        self.env.iter_mut().for_each(Env::trigger);
    }
    fn active(&self) -> bool {
        self.env[1].active() || self.amp > 1e-5
    }
}

/// The state of a group's modulation.
struct Motion {
    lfo: Lfo,
    /// Seconds since a key was struck while none was down.
    since: f32,
    value: f32,
    fade: f32,
}

fn motion() -> [Motion; 2] {
    [1, 3].map(|seed| Motion { lfo: Lfo::new(seed), since: 0.0, value: 0.0, fade: 1.0 })
}

pub struct Poly {
    sr: f32,
    voices: [Voice; VOICES],
    keys: Keys,
    heard: usize,
    motion: [Motion; 2],
    /// Voices that started since the last look.
    fresh: u8,
    due: f32,
    bend: f32,
    wheel: f32,
    /// Of the whole keyboard, and of each key.
    pressure: f32,
    pressed: [f32; 128],
    velocity: f32,
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    arp: OctaveArp,
    clock: Clock,
    pattern: Option<Pattern>,
    pedal: bool,
    /// The arpeggio's note, whether it still sounds, and whether it is the second time.
    step: Option<u8>,
    again: bool,
    volume: f32,
    /// The voice that started last, group by group.
    last: [Option<usize>; 2],
    dec: [Decimate2; 2],
}

fn climb(p: Pattern) -> Climb {
    match p {
        Pattern::Up | Pattern::UpTwice => Climb::Up,
        Pattern::Down => Climb::Down,
        Pattern::Alternating => Climb::UpDown,
        Pattern::Random => Climb::Random,
    }
}

impl Poly {
    fn apply(&mut self, c: Change, p: &Patch) {
        for i in 0..VOICES {
            let is = |bits: u8| bits >> i & 1 == 1;
            if is(c.stop) { self.voices[i].release(p) }
            if is(c.moved) { self.voices[i].key = c.note }
            if is(c.start) {
                let group = self.keys.group(i, self.heard);
                if !self.voices.iter().any(|v| v.gate && v.group == group) { self.motion[group].since = 0.0 }
                self.voices[i].start(c.note, self.velocity, group);
                self.last[group] = Some(i);
                self.fresh |= 1 << i;
            }
        }
    }
    fn start(&mut self, note: u8, p: &Patch) {
        let c = self.keys.on(note, p.split);
        self.apply(c, p);
    }
    fn stop(&mut self, note: u8, p: &Patch) {
        for c in self.keys.off(note) { self.apply(c, p) }
    }
    fn hush(&mut self, p: &Patch) {
        self.keys.clear();
        for v in self.voices.iter_mut().filter(|v| v.gate) { v.release(p) }
    }
    fn end_step(&mut self, p: &Patch) {
        if let Some(n) = self.step.take() { self.stop(n, p) }
    }
    fn next_step(&mut self, p: &Patch, first: bool) {
        let Some(pattern) = self.pattern else { return };
        let was = self.step;
        self.end_step(p);
        // not one that was let go meanwhile
        self.again = pattern == Pattern::UpTwice && !first && !self.again && self.arp.keys().any(|k| Some(k.0) == was);
        let next = match was {
            _ if first => self.arp.start(climb(pattern)),
            Some(n) if self.again => Some(n),
            _ => self.arp.next(climb(pattern)),
        };
        if let Some(n) = next {
            self.start(n, p);
            self.fresh_keys |= 1 << (n & 127);
        }
        self.step = next;
    }
    /// Takes up a change of the buttons that say who plays.
    fn settle(&mut self, p: &Patch) {
        // the group on the panel is heard in mode 0 alone
        if p.mode != self.keys.mode() || (p.mode == 0 && p.heard != self.heard) {
            self.hush(p);
            self.keys.switch(p.mode);
        }
        self.heard = p.heard;
        self.arp.hold(p.hold || self.pedal);
        if self.arp.is_empty() { self.end_step(p) }
        if p.pattern != self.pattern {
            let was = std::mem::replace(&mut self.pattern, p.pattern);
            match (was, p.pattern) {
                (None, Some(_)) => {
                    self.hush(p);
                    for c in self.keys.pedal(false) { self.apply(c, p) }
                    self.clock.restart(p.beat);
                    self.next_step(p, true);
                }
                (Some(_), None) => {
                    self.end_step(p);
                    self.keys.pedal(self.pedal);
                    // keys that are still down play as they would have
                    for (n, down) in self.arp.keys() { if down { self.start(n, p) } }
                }
                _ => {}
            }
        }
    }

    /// What the software does for every voice, `dt` seconds after it last did.
    fn look(&mut self, p: &Patch, dt: f32) {
        let rate = 1.0 / dt;
        for (m, g) in self.motion.iter_mut().zip(&p.groups) {
            let shape = [LfoShape::Triangle, LfoShape::Saw, LfoShape::Fall, LfoShape::Square][g.lfo_wave.min(3) as usize];
            m.value = m.lfo.next(lfo_hz(g.lfo_rate), shape, rate).0;
            m.since += dt;
            let wait = delay_s(g.lfo_delay);
            m.fade = if wait == 0.0 || g.touch_mod { 1.0 } else { ((m.since - 0.5 * wait) / (0.5 * wait)).clamp(0.0, 1.0) };
        }
        let tune = 12.0 * (p.tune.0 / 440.0).log2();
        let depth = (p.depth / TOP).max(self.wheel);
        // one sensor under all the keys: the hardest pressed counts
        let pressure = self.pressed.iter().copied().fold(self.pressure, f32::max);
        for (i, v) in self.voices.iter_mut().enumerate() {
            if !v.active() && !v.gate { continue }
            let (g, m) = (&p.groups[v.group], &self.motion[v.group]);
            let adsr = |k: [f32; 4]| Adsr { attack_s: attack_s(k[0]), decay_s: fall_s(k[1]), sustain: k[2] / TOP, release_s: fall_s(k[3]) };
            let shape = [adsr(g.env_1), adsr(g.env_2), adsr([g.attack_3, g.decay_3, 0.0, g.decay_3])];
            let e: [f32; 3] = std::array::from_fn(|n| v.env[n].next(&shape[n], rate));
            for (n, attack) in [(0, g.env_1[0]), (1, g.env_2[0])] {
                if attack >= AUTOMATIC && v.env[n].stage().1 == Stage::Decay { v.env[n].release() }
            }

            let on = |b: bool, x: f32| if b { x } else { 0.0 };
            let lfo = m.value * depth * m.fade * if g.touch_mod { pressure } else { 1.0 };
            let [to_pitch, to_filter, to_waves, to_sub] = BENDS[g.bend_to.min(7) as usize];
            let (semitones, steps) = (self.bend * INTERVAL[g.bend_by.min(3) as usize], self.bend * BEND_STEPS[g.bend_by.min(3) as usize]);
            let note = v.key as f32 + p.semitones[i] + tune + on(to_pitch, semitones);
            let sweep = ENV_3_PITCH * e[2] * if g.amount_3 < 32.0 { (g.amount_3 - 32.0) / 32.0 } else { (g.amount_3 - 32.0) / 31.0 };
            let hz = [
                note + on(g.mod_main, VIBRATO * lfo) + on(g.env_main, sweep),
                note + on(g.mod_sub, VIBRATO * lfo) + on(g.env_sub, sweep) + 0.01 * DETUNE[g.detune.min(7) as usize] + on(to_sub, semitones),
            ].map(note_hz);

            let first = on(g.upper, POSITIONS as f32);
            let main = first + g.waves_osc + e[0] * g.env_waves + KEY_WAVES[g.key_waves.min(7) as usize] * (v.key as f32 - LOWEST)
                + on(g.mod_waves, MOD_WAVES * lfo) + on(g.touch_waves, TOUCH_WAVES * pressure) + on(to_waves, steps);
            let sub = match g.sub {
                0 => main + g.waves_sub,
                1 => first + g.waves_sub,
                _ => first + g.waves_sub + e[2] * g.amount_3,
            };

            let cut = g.cutoff + e[0] * g.env_filter + KEY_FILTER[g.key_filter.min(7) as usize] * (v.key as f32 - MIDDLE) / 12.0 * STEPS_PER_OCTAVE
                + on(g.mod_filter, MOD_FILTER * lfo) + on(g.touch_filter, TOUCH_FILTER * pressure) + on(to_filter, steps)
                + on(g.vel_filter, TOUCH_FILTER * v.velocity);
            let across = ((v.key as f32 - LOWEST) / 60.0).clamp(0.0, 1.0);
            let slope = g.key_loud.min(7) as f32;
            let keyed = if slope <= 4.0 { slope / 4.0 + (1.0 - slope / 4.0) * across } else { 1.0 - (slope - 4.0) / 3.0 * across };
            let amp = e[1] * g.env_loud / TOP * keyed
                * if g.mod_loud { 1.0 - MOD_LOUD * (1.0 - m.value) } else { 1.0 }
                * if g.touch_loud { 0.4 + 0.6 * pressure } else { 1.0 }
                * if g.vel_loud { 0.08 + 0.92 * v.velocity * v.velocity } else { 1.0 }
                * (self.keys.stack(i) as f32).powf(-0.35);
            v.now = Looked {
                hz,
                at: [main, sub].map(|x| x.clamp(0.0, LAST as f32)),
                sub: g.sub < 3,
                cutoff: cutoff_hz(cut) * v.quirk,
                resonance: RESONANCE * g.emphasis / TOP,
                amp,
            };
            // a new note begins on its own wave and brightness
            if self.fresh >> i & 1 == 1 {
                v.at = v.now.at;
                if v.amp < 1e-3 { v.cutoff = v.now.cutoff }
            }
        }
        self.fresh = 0;
    }
}

impl Engine for Poly {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        waves();
        Self {
            sr,
            voices: std::array::from_fn(|i| Voice::new(i, 2.0 * sr)),
            keys: Keys::new(),
            heard: 0,
            motion: motion(),
            fresh: 0,
            due: 0.0,
            bend: 0.0,
            wheel: 0.0,
            pressure: 0.0,
            pressed: [0.0; 128],
            velocity: 1.0,
            fresh_keys: 0,
            arp: OctaveArp::new(1, 127, 5),
            clock: Clock::default(),
            pattern: None,
            pedal: false,
            step: None,
            again: false,
            volume: 0.0,
            last: [None; 2],
            dec: Default::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.settle(p);
        self.velocity = velocity;
        let first = self.arp.on(note);
        if self.pattern.is_none() { return self.start(note, p) }
        if first {
            self.clock.restart(p.beat);
            self.next_step(p, true);
        }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.settle(p);
        self.pressed[note as usize & 127] = 0.0;
        self.arp.off(note);
        if self.pattern.is_none() { return self.stop(note, p) }
        if self.arp.is_empty() { self.end_step(p) }
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.pedal = on;
        self.settle(p);
        if self.pattern.is_none() {
            for c in self.keys.pedal(on) { self.apply(c, p) }
        } else if self.arp.is_empty() {
            self.end_step(p);
        }
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn express(&mut self, how: Expression, v: f32) {
        if how == Expression::Pressure { self.pressure = v }
    }
    fn press(&mut self, note: u8, pressure: f32) {
        self.pressed[note as usize & 127] = pressure;
    }
    fn all_off(&mut self) {
        self.arp.clear();
        self.keys.clear();
        self.step = None;
        self.pressed = [0.0; 128];
        for v in &mut self.voices {
            v.gate = false;
            v.env.iter_mut().for_each(Env::release);
        }
    }
    fn reset(&mut self) {
        for (i, v) in self.voices.iter_mut().enumerate() { v.renew(i) }
        self.keys.renew();
        // the arpeggio lifts it there as long as it runs
        self.keys.pedal(self.pedal);
        (self.heard, self.motion, self.fresh, self.due) = (0, motion(), 0, 0.0);
        (self.pressed, self.velocity, self.fresh_keys) = ([0.0; 128], 1.0, 0);
        (self.arp, self.clock, self.pattern, self.step, self.again) = (OctaveArp::new(1, 127, 5), Clock::default(), None, None, false);
        (self.volume, self.last, self.dec) = (0.0, [None; 2], Default::default());
    }
    fn transport(&mut self, t: &Transport) {
        self.clock.follow(t);
    }
    /// Where the main and the sub oscillator of each group's last note are in the table, counted from 1; 0 for one that is silent.
    fn readings(&self) -> [f32; READINGS] {
        let mut r = [0.0; READINGS];
        for (g, last) in self.last.iter().enumerate() {
            if let Some(v) = last.map(|i| &self.voices[i]).filter(|v| v.active() && v.group == g) {
                r[2 * g] = 1.0 + v.now.at[0].floor();
                if v.now.sub { r[2 * g + 1] = 1.0 + v.now.at[1].floor() }
            }
        }
        r
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << (v.key & 127))
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        self.voices.iter().find(|v| v.gate && v.key == key).map(|v| v.velocity)
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.active()) && (self.pattern.is_none() || self.arp.is_empty())
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        let (sr, sr2) = (self.sr, 2.0 * self.sr);
        let nearer = 1.0 - (-1.0 / (SETTLE_S * sr)).exp();
        let apart = p.basis.clamp(0.0, 1.0);
        let w = waves();
        let table = p.table.min(UPPER);
        let every = if p.clean { CLOSE as f32 } else { (LOOK_S * sr).round() };
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let tick = self.clock.next(p.beat, sr);
            if self.pattern.is_some() {
                if tick {
                    self.next_step(p, false);
                } else if self.step.is_some() && self.clock.progress() > 0.6 && self.sounding() != 0 {
                    // the note ends, but which it was is needed for the next
                    let n = self.step.take();
                    if let Some(n) = n { self.stop(n, p) }
                    self.step = n;
                }
            }
            self.due -= 1.0;
            if self.due <= 0.0 || self.fresh != 0 {
                // a new note is looked at once, without moving the others on
                let dt = if self.due <= 0.0 { every / sr } else { 1e-6 };
                if self.due <= 0.0 { self.due = every }
                self.look(p, dt);
            }
            self.volume += nearer * (p.volume * p.volume - self.volume);

            let mut sum = [[0.0f32; 2]; 2];
            for (i, v) in self.voices.iter_mut().enumerate() {
                if !v.active() { v.lit = false; continue }
                if !std::mem::replace(&mut v.lit, true) {
                    v.resample.reset();
                    v.filter.reset();
                }
                v.cutoff += nearer * (v.now.cutoff - v.cutoff);
                v.amp += nearer * (v.now.amp - v.amp);
                let two: [f32; 2] = if p.clean {
                    for (at, goal) in v.at.iter_mut().zip(v.now.at) { *at += nearer * (goal - *at) }
                    [(); 2].map(|_| {
                        let main = v.clean[0].next(w, v.now.hz[0] / sr2, table, v.at[0]);
                        main + if v.now.sub { v.clean[1].next(w, v.now.hz[1] / sr2, table, v.at[1]) } else { 0.0 }
                    })
                } else {
                    let step = v.now.hz.map(Stepped::step);
                    let wave = v.now.at.map(|at| w.stored(table, at as usize));
                    [(); 2].map(|_| {
                        for _ in 0..v.resample.wants() {
                            let main = v.stepped[0].next(step[0], wave[0]);
                            v.resample.push(main + if v.now.sub { v.stepped[1].next(step[1], wave[1]) } else { 0.0 });
                        }
                        v.resample.read()
                    })
                };
                // voices 1, 3, 5 and 7 on the left
                let side = [1.0 - apart * (i % 2) as f32, 1.0 - apart * (1 - i % 2) as f32];
                for (k, x) in two.into_iter().enumerate() {
                    let y = v.filter.process(DRIVE * x, v.cutoff, v.now.resonance, sr2) * v.amp / DRIVE;
                    sum[0][k] += y * side[0];
                    sum[1][k] += y * side[1];
                }
            }
            *l = OUTPUT * self.volume * self.dec[0].process(sum[0][0], sum[0][1]);
            *r = OUTPUT * self.volume * self.dec[1].process(sum[1][0], sum[1][1]);
        }
    }
}

/// For the panel.
pub fn picture() -> &'static Waves {
    waves()
}
pub const LAST_TABLE: usize = TABLES - 1;

#[cfg(test)]
mod tests;
