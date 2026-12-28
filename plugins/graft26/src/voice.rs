//! Graft-26's sound. Eight voices with the same slots: two oscillators, a mixer with a ring modulator, a high-pass, a filter and
//! two envelopes, and a sample-and-hold; for all voices together an LFO, a second ring modulator, an amplifier and a chorus. `synth-parts` has what can go
//! in each slot. Six rows route any source to any destination. notes/modular.md explains the design.

use synth_dsp::{
    Noise, Pink, Smooth,
    divider::Divider,
    fm::pair::PairSet,
    notes::{Allocator, NoteStack},
    osc::Sub,
    overload,
    oversample::Decimate2,
    ring::ring,
};
use synth_parts::*;
use synth_plugin::{BLOCK, Engine, Expression};

/// Numbered in this order in patches: only add at the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin { Off, Lfo, LfoWheel, Held, Env1, Env2, Velocity, Key, Wheel, Osc1, Osc2, Noise, Pressure }
impl Origin {
    pub const ALL: [Self; 13] = [
        Self::Off, Self::Lfo, Self::LfoWheel, Self::Held, Self::Env1, Self::Env2, Self::Velocity, Self::Key, Self::Wheel, Self::Osc1, Self::Osc2, Self::Noise, Self::Pressure,
    ];
    /// It moves at audio rate.
    fn fast(self) -> bool {
        matches!(self, Self::Osc1 | Self::Osc2 | Self::Noise)
    }
}
/// The same.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target { Off, Pitch, Pitch1, Pitch2, Width, Cutoff, Resonance, HighPass, Osc1, Osc2, Ring, Noise, Amp, Pan, Index1, Index2, FilterHigh }
impl Target {
    pub const ALL: [Self; 17] = [
        Self::Off, Self::Pitch, Self::Pitch1, Self::Pitch2, Self::Width, Self::Cutoff, Self::Resonance, Self::HighPass,
        Self::Osc1, Self::Osc2, Self::Ring, Self::Noise, Self::Amp, Self::Pan, Self::Index1, Self::Index2, Self::FilterHigh,
    ];
    /// What a full amount does. Pitch and cutoffs get it by the square of the amount, so that slight ones are easy to set.
    fn depth(self, amount: f32) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Pitch | Self::Pitch1 | Self::Pitch2 => 48.0 * amount * amount.abs(),
            Self::Cutoff => 8.0 * amount * amount.abs(),
            Self::HighPass | Self::FilterHigh => 5.0 * amount * amount.abs(),
            _ => amount,
        }
    }
}
const ENDS: usize = Target::ALL.len();
pub const ROWS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Poly, Mono, Unison }

#[derive(Clone, Copy, Debug)]
pub struct Oscillating {
    pub part: usize,
    /// Semitones, with the fine tuning in them.
    pub tune: f32,
    pub wave: Wave,
    pub width: f32,
    /// The LFO's part in the width and in the pitch.
    pub width_lfo: f32,
    pub pitch_lfo: f32,
    pub sub: f32,
    pub sub_kind: Sub,
    /// For a part that is a pair of operators.
    pub pair: PairSet,
    pub sync: bool,
}

/// Everything the panel sets. Amounts without a unit are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub volume: f32,
    pub tune_cents: f32,
    pub mode: Mode,
    pub glide_s: f32,
    pub detune: f32,
    pub spread: f32,
    pub drift: f32,
    /// Semitones.
    pub bend: f32,
    pub osc: [Oscillating; 2],
    pub level: [f32; 2],
    pub ring: f32,
    pub noise: f32,
    pub pink: bool,
    pub drive_db: f32,
    pub high_pass: usize,
    pub high_hz: f32,
    /// For a high-pass that has only some cutoffs.
    pub high_step: usize,
    /// For a high-pass that can ring.
    pub high_peak: f32,
    pub filter: usize,
    pub cutoff_hz: f32,
    pub resonance: f32,
    /// For a filter that is a high-pass and a low-pass: the high-pass's.
    pub pair_hz: f32,
    pub pair_resonance: f32,
    /// -1..1.
    pub filter_env: f32,
    pub filter_lfo: f32,
    /// Octaves an octave.
    pub filter_key: f32,
    pub env: [(usize, EnvelopeSet); 2],
    pub lfo: usize,
    pub lfo_hz: f32,
    pub lfo_wave: LfoWave,
    pub lfo_delay: f32,
    pub sampler: usize,
    pub sample_hz: f32,
    pub sample_source: Source,
    pub sample_by_key: bool,
    pub sample_lag_s: f32,
    pub ring_part: usize,
    pub ring_set: RingSet,
    pub amp: usize,
    pub amp_drive: f32,
    pub velocity: f32,
    pub chorus: usize,
    pub chorus_setting: usize,
    /// Amounts are -1..1.
    pub rows: [(Origin, Target, f32); ROWS],
}

pub const VOICES: usize = 8;
/// Of one voice, with one oscillator at full level.
const VOICE: f32 = 0.4;
/// After the amplifier, so that it is about as loud as the other synths without overloading more.
const OUTPUT: f32 = 1.8;
/// Where the mixer clips. One oscillator at full level is 1.
const CLIP: f32 = 4.0;
/// How far a filter's own high-pass goes with its cutoff: when the envelope moves it, and when the LFO or the matrix does. As on Twin-77.
const PAIR_SHARE: [f32; 2] = [0.47, 0.325];
/// A trace of noise, which a filter needs to start ringing on its own.
const HISS: f32 = 1e-4;
/// Longer than any chorus goes on after its input stops.
const TAIL_S: f32 = synth_dsp::chorus::Chorus::TAIL_S;

struct Voice {
    osc: [Slot<dyn Oscillator>; 2],
    /// Before the filter and after it. Both follow the same choice.
    high: [Slot<HighPassPart>; 2],
    filter: Slot<dyn Filter>,
    env: [EnvelopeSlot; 2],
    sampler: Slot<dyn Sampler>,
    noise: Noise,
    pink: Pink,
    /// What the oscillators and the noise last gave, which is what they modulate with.
    last: [f32; 3],
    /// Pitch now, and where the glide is taking it. A slow glide's steps are too small to add up in single precision.
    note: f64,
    key: u8,
    velocity: f32,
    pressed: f32,
    gate: bool,
    /// A key has just started it.
    struck: bool,
    /// How far each oscillator and the filter are off, -1..1, and the oscillators' slow wander.
    off: [f32; 3],
    wander: [f32; 2],
}

/// Where voice `i` stands, -1..1: for detuning in order, and for panning so that neighbours in time land apart.
fn places(i: usize) -> (f32, f32) {
    let at = |k: usize| 2.0 * k as f32 / (VOICES - 1) as f32 - 1.0;
    (at(i), at(i * 3 % VOICES))
}

impl Voice {
    fn new(voice: usize, sample_rate: f32) -> Self {
        let make = Make { sample_rate, voice };
        // two oscillators of the same kind must not start in step either
        let other = Make { sample_rate, voice: voice + VOICES };
        let mut noise = Noise::new(0x51ed_270b_u32.wrapping_mul(2 * voice as u32 + 3));
        for _ in 0..8 { noise.next(); }
        let off = std::array::from_fn(|_| noise.next());
        let fast = 2.0 * sample_rate;
        Self {
            osc: [Slot::new(OSCILLATORS, &make, fast), Slot::new(OSCILLATORS, &other, fast)],
            high: [(); 2].map(|_| Slot::new(HIGH_PASSES, &make, fast)),
            filter: Slot::new(FILTERS, &make, fast),
            env: [(); 2].map(|_| EnvelopeSlot::new(&make)),
            sampler: Slot::new(SAMPLERS, &make, sample_rate),
            noise,
            pink: Pink::default(),
            last: [0.0; 3],
            note: 60.0,
            key: 60,
            velocity: 1.0,
            pressed: 0.0,
            gate: false,
            struck: false,
            off,
            wander: [0.0; 2],
        }
    }
    fn start(&mut self, note: u8, velocity: f32, retrigger: bool) {
        self.key = note;
        self.gate = true;
        if retrigger {
            let key = if self.active() { Key::Again } else { Key::First };
            self.osc.iter_mut().for_each(|o| o.tell_all(|o| o.key(key)));
            (self.velocity, self.struck) = (velocity, true);
            if !self.active() { self.pressed = 0.0 }
            self.env.iter_mut().for_each(EnvelopeSlot::trigger);
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.osc.iter_mut().for_each(|o| o.tell_all(|o| o.key(Key::Up)));
        self.env.iter_mut().for_each(EnvelopeSlot::release);
    }
    fn active(&self) -> bool {
        self.env[1].active()
    }
}

pub struct Graft {
    sr: f32,
    voices: [Voice; VOICES],
    alloc: Allocator,
    /// The keys, when one note plays at a time.
    stack: NoteStack,
    mode: Mode,
    /// Where the next glide starts, once a key has been played.
    from: Option<u8>,
    /// The mode has changed since the last key, so the voices are not where its glide starts.
    changed: bool,
    /// For each oscillator, should its part be one whose notes come from a clock. They always run; the pitch they were last tuned to, not a
    /// number while no such part is there.
    clocks: [(Divider, f32); 2],
    lfo: Slot<dyn Lfo>,
    /// Since the first key of a phrase went down.
    phrase_s: f32,
    /// The rows as they are connected now: a new connection waits until the old one has faded out.
    rows: [(Origin, Target); ROWS],
    amounts: [f32; ROWS],
    /// Of the oscillators, the ring modulator and the noise, on their way to what the patch says: a source runs until it has faded out.
    levels: [f32; 4],
    bend: f32,
    wheel: f32,
    /// How hard the whole keyboard and each key are pressed.
    channel: f32,
    keys: [f32; 128],
    smooth: Smooth<48>,
    /// Works on the sum of the voices, as in its synth.
    ring: Slot<dyn RingMod>,
    amp: Slot<dyn Amplifier>,
    dec: [Decimate2; 2],
    dc: [(f32, f32); 2],
    chorus: Slot<dyn Chorus>,
    /// Since the last voice stopped, which the chorus outlasts.
    idle_s: f32,
}

impl Graft {
    /// Changing how keys reach voices lets go of everything first.
    fn follow_mode(&mut self, p: &Patch) {
        if p.mode != self.mode {
            self.all_off();
            (self.mode, self.changed) = (p.mode, true);
        }
    }
    fn release(&mut self, voices: u32) {
        (0..VOICES).filter(|i| voices >> i & 1 == 1).for_each(|i| self.voices[i].release());
    }
    /// Sends the voice, or in unison all of them, to the newest key still held, or lets go.
    fn follow_keys(&mut self) {
        let n = if self.mode == Mode::Unison { VOICES } else { 1 };
        match self.stack.current() {
            None => self.voices[..n].iter_mut().for_each(Voice::release),
            Some(h) => {
                for v in &mut self.voices[..n] {
                    let legato = v.gate;
                    v.start(h.note, h.velocity, !legato);
                }
            }
        }
    }
    /// Before the voices change: the phrase and the LFO begin with a key.
    fn key(&mut self) {
        if self.voices.iter().all(|v| !v.gate) { self.phrase_s = 0.0 }
        self.lfo.tell(|l| l.key());
    }
}

impl Engine for Graft {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let make = Make { sample_rate: sr, voice: 0 };
        Self {
            sr,
            voices: std::array::from_fn(|i| Voice::new(i, sr)),
            alloc: Allocator::new(VOICES),
            stack: NoteStack::default(),
            mode: Mode::Poly,
            from: None,
            changed: true,
            clocks: [(); 2].map(|_| (Divider::default(), f32::NAN)),
            lfo: Slot::new(LFOS, &make, sr),
            phrase_s: 0.0,
            rows: [(Origin::Off, Target::Off); ROWS],
            amounts: [0.0; ROWS],
            levels: [0.0; 4],
            bend: 0.0,
            wheel: 0.0,
            channel: 0.0,
            keys: [0.0; 128],
            smooth: Smooth::new(sr),
            ring: Slot::new(RING_MODS, &make, 2.0 * sr),
            amp: Slot::new(AMPS, &make, 2.0 * sr),
            dec: Default::default(),
            dc: Default::default(),
            chorus: Slot::new(CHORUSES, &make, sr),
            idle_s: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.follow_mode(p);
        // where one note plays at a time, one that only the pedal holds is over
        let phrase = if p.mode == Mode::Poly { self.voices.iter().all(|v| !v.gate) } else { !self.stack.key_down() };
        if phrase { self.ring.tell_all(|r| r.key()) }
        self.key();
        self.keys[note as usize & 127] = 0.0;
        if p.mode == Mode::Poly {
            let v = &mut self.voices[self.alloc.on(note)];
            v.note = self.from.unwrap_or(note) as f64;
            v.start(note, velocity, true);
        } else {
            let from = self.from.unwrap_or(note) as f64;
            // a note that only the pedal holds is over: the next one gets its own attack
            let held = self.stack.key_down();
            for v in &mut self.voices {
                if self.changed { v.note = from }
                v.gate &= held;
            }
            self.changed = false;
            self.stack.on(note, velocity);
            self.follow_keys();
        }
        self.from = Some(note);
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.follow_mode(p);
        if p.mode == Mode::Poly {
            let gone = self.alloc.off(note);
            self.release(gone);
        } else {
            self.stack.off(note);
            self.follow_keys();
        }
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.follow_mode(p);
        self.stack.pedal(on);
        let gone = self.alloc.pedal(on);
        if p.mode == Mode::Poly { self.release(gone) } else { self.follow_keys() }
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn express(&mut self, w: Expression, v: f32) {
        if w == Expression::Pressure { self.channel = v }
    }
    fn press(&mut self, note: u8, pressure: f32) {
        self.keys[note as usize & 127] = pressure;
    }
    fn all_off(&mut self) {
        self.alloc.clear();
        self.stack.clear();
        self.keys = [0.0; 128];
        self.voices.iter_mut().for_each(Voice::release);
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.idle_s > TAIL_S
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        debug_assert!(left.len() <= BLOCK);
        self.follow_mode(p);
        let (sr, sr2) = (self.sr, 2.0 * self.sr);
        let seconds = left.len() as f32 / sr;
        let quiet = !self.voices.iter().any(Voice::active);
        self.idle_s = if quiet { self.idle_s + seconds } else { 0.0 };
        self.phrase_s += seconds;

        for ((now, want), amount) in self.rows.iter_mut().zip(&p.rows).zip(&self.amounts) {
            if *now != (want.0, want.1) && (quiet || amount.abs() < 1e-3) { *now = (want.0, want.1) }
        }
        let rows = self.rows;
        let amount: [f32; ROWS] = std::array::from_fn(|i| if rows[i] == (p.rows[i].0, p.rows[i].1) { p.rows[i].2 } else { 0.0 });
        let connected = |i: usize| rows[i].0 != Origin::Off && rows[i].1 != Target::Off;
        let fast = |i: usize| connected(i) && rows[i].0.fast();
        let any_fast = (0..ROWS).any(fast);
        let from = |f: Origin| rows.iter().any(|r| r.0 == f && r.1 != Target::Off);
        let to = |t: Target| rows.iter().any(|r| r.1 == t && r.0 != Origin::Off);
        // an oscillator that nothing listens to rests
        let sampled = |s| p.sample_source == s && from(Origin::Held);
        let audible = |x: f32, now: usize, t| x > 0.0 || self.levels[now] > 1e-5 || to(t);
        let ringing = audible(p.ring, 2, Target::Ring);
        let synced = p.osc[1].sync && OSCILLATORS[p.osc[1].part.min(OSCILLATORS.len() - 1)].has.syncs;
        let second = audible(p.level[1], 1, Target::Osc2) || ringing || from(Origin::Osc2) || sampled(Source::Osc2);
        let needed = [audible(p.level[0], 0, Target::Osc1) || ringing || from(Origin::Osc1) || sampled(Source::Osc1) || second && synced, second];
        let noisy = audible(p.noise, 3, Target::Noise) || from(Origin::Noise);

        let high = &HIGH_PASSES[p.high_pass.min(HIGH_PASSES.len() - 1)].has.steps;
        let high_hz = if high.is_empty() { p.high_hz } else { high[p.high_step.min(high.len() - 1)] };
        let clocked = p.osc.map(|o| OSCILLATORS[o.part.min(OSCILLATORS.len() - 1)].has.clocked());
        let [a, b] = &p.osc;
        let log_ratios = [a, b].map(|o| o.pair.ratio.log2());
        let goal = [
            OUTPUT * p.volume * p.volume, p.tune_cents * 0.01 + p.bend * self.bend, self.wheel, p.spread,
            a.tune, a.width, a.width_lfo, 12.0 * a.pitch_lfo * a.pitch_lfo, a.sub,
            b.tune, b.width, b.width_lfo, 12.0 * b.pitch_lfo * b.pitch_lfo, b.sub,
            p.level[0], p.level[1], p.ring, p.noise, p.pink as u8 as f32, 10f32.powf(p.drive_db / 20.0),
            high_hz.log2(), p.high_peak, p.cutoff_hz.log2(), p.resonance, 8.0 * p.filter_env, 4.0 * p.filter_lfo * p.filter_lfo, p.filter_key,
            p.amp_drive, p.velocity, if p.mode == Mode::Unison { 0.35 * p.detune * p.detune } else { 0.0 },
            amount[0], amount[1], amount[2], amount[3], amount[4], amount[5], VOICE * if p.mode == Mode::Unison { 1.6 / (VOICES as f32).sqrt() } else { 1.0 },
            log_ratios[0], a.pair.index, a.pair.feedback, log_ratios[1], b.pair.index, b.pair.feedback, p.pair_hz.log2(), p.pair_resonance,
            p.ring_set.mix, p.ring_set.log_hz, p.ring_set.depth,
        ];
        // 20 ms: keyboards send pressure in steps
        let press_k = 1.0 - (-50.0 / sr).exp();
        let glide = if p.glide_s < 1e-3 { 1.0 } else { 1.0 - (-4.6 / (p.glide_s as f64 * sr as f64)).exp() };

        self.lfo.choose(p.lfo, quiet);
        self.ring.choose(p.ring_part, quiet);
        self.amp.choose(p.amp, quiet);
        self.chorus.choose(p.chorus, quiet);
        for v in &mut self.voices {
            let rests = !v.active();
            // so that an envelope left part of the way does not start the next note there
            if rests { v.env[0].stop() }
            for (o, set) in v.osc.iter_mut().zip(&p.osc) { o.choose(set.part, rests) }
            v.high.iter_mut().for_each(|h| h.choose(p.high_pass, rests));
            v.filter.choose(p.filter, rests);
            // in all of them together: those with a clock of their own have to stay in step
            v.sampler.choose(p.sampler, quiet);
            for (e, set) in v.env.iter_mut().zip(&p.env) { e.choose(set.0) }
            // about a second long, spread 1, however long the run is
            for w in &mut v.wander { *w += (6.0 * seconds).sqrt() * v.noise.next() - *w * seconds }
        }

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let [
                volume, bend, wheel, spread,
                tune1, width1, pwm1, vibrato1, sub1, tune2, width2, pwm2, vibrato2, sub2,
                level1, level2, ring_level, noise_level, pinkness, drive,
                high, high_peak, cutoff, resonance, filter_env, filter_lfo, filter_key,
                amp_drive, velocity, detune, a0, a1, a2, a3, a4, a5, gain,
                ratio1, index1, feedback1, ratio2, index2, feedback2, pair_high, pair_resonance,
                ring_mix, ring_log_hz, ring_depth,
            ] = self.smooth.next(&goal);
            self.amounts = [a0, a1, a2, a3, a4, a5];
            self.levels = [level1, level2, ring_level, noise_level];
            let depth: [f32; ROWS] = std::array::from_fn(|i| rows[i].1.depth(self.amounts[i]));
            let (tunes, widths, pwms, vibratos, subs) = ([tune1, tune2], [width1, width2], [pwm1, pwm2], [vibrato1, vibrato2], [sub1, sub2]);
            let (ratios, indexes, feedbacks) = ([ratio1, ratio2], [index1, index2], [feedback1, feedback2]);
            // smoothing stops just short, which would leave the two operators beating
            let ratios: [f32; 2] = std::array::from_fn(|k| if (ratios[k] - log_ratios[k]).abs() < 1e-3 { p.osc[k].pair.ratio } else { ratios[k].exp2() });

            let phrase_s = self.phrase_s;
            // whole, and as far as its delay has let it in
            let ([lfo, faded], cycle) = {
                let mut cycle = false;
                let v = self.lfo.run(|i, l| {
                    let has = &LFOS[i].has;
                    let (v, wrapped) = l.next(p.lfo_hz, has.wave(p.lfo_wave), sr);
                    cycle |= wrapped;
                    [v, v * has.delay.map_or(1.0, |d| d(phrase_s, p.lfo_delay))]
                });
                (v, cycle)
            };

            // what all voices share goes into the clock itself, which runs an octave low
            for k in 0..2 {
                if !clocked[k] {
                    self.clocks[k].1 = f32::NAN;
                    continue;
                }
                // set out together with the other one, or two alike would add up differently each time
                if self.clocks[k].1.is_nan() && !self.clocks[1 - k].1.is_nan() { self.clocks[k].0 = self.clocks[1 - k].0.clone() }
                let (clock, tuned) = &mut self.clocks[k];
                let tune = tunes[k] + bend + vibratos[k] * faded - 12.0;
                if tune != *tuned {
                    clock.tune(tune, sr2);
                    *tuned = tune;
                }
            }

            let mut sum = [[0.0f32; 2]; 2];
            for (n, v) in self.voices.iter_mut().enumerate() {
                let held = {
                    let s = Sample {
                        source: p.sample_source, osc: [v.last[0], v.last[1]], cycle, key: std::mem::take(&mut v.struck),
                        by_key: p.sample_by_key, rate_hz: p.sample_hz, lag_s: p.sample_lag_s,
                    };
                    v.sampler.run(|_, h| h.next(&s, sr))
                };
                v.note += (v.key as f64 - v.note) * glide;
                if !v.active() { continue }
                v.pressed += (self.keys[v.key as usize & 127].max(self.channel) - v.pressed) * press_k;
                let env = [v.env[0].next(&p.env[0].1, sr), v.env[1].next(&p.env[1].1, sr)];
                let note = v.note as f32;
                let alone = (v.note - v.key as f64) as f32 + detune * places(n).0;
                let (place, side) = places(n);

                let source = |f: Origin, last: &[f32; 3]| match f {
                    Origin::Off => 0.0,
                    Origin::Lfo => faded,
                    Origin::LfoWheel => lfo * wheel,
                    Origin::Held => held,
                    Origin::Env1 => env[0],
                    Origin::Env2 => env[1],
                    Origin::Velocity => v.velocity,
                    Origin::Key => (note - 60.0) / 36.0,
                    Origin::Wheel => wheel,
                    Origin::Osc1 => last[0],
                    Origin::Osc2 => last[1],
                    Origin::Noise => last[2],
                    Origin::Pressure => v.pressed,
                };
                let mut slow = [0.0f32; ENDS];
                for i in 0..ROWS {
                    if connected(i) && !fast(i) { slow[rows[i].1 as usize] += depth[i] * source(rows[i].0, &v.last) }
                }
                let pitch: [f32; 2] = std::array::from_fn(|k| {
                    note + bend + tunes[k] + vibratos[k] * faded + detune * place + p.drift * (0.14 * v.off[k] + 0.03 * v.wander[k])
                });
                let open = cutoff + filter_env * env[0] + filter_lfo * faded + filter_key * (note + bend - 60.0) / 12.0 + 0.3 * p.drift * v.off[2];
                let [by_env, by_rest] = PAIR_SHARE;
                let pair_high = pair_high + by_env * filter_env * env[0] + by_rest * filter_lfo * faded + filter_key * (note + bend - 60.0) / 12.0 + 0.3 * p.drift * v.off[2];
                let amp = gain * env[1] * (1.0 - velocity + velocity * (0.1 + 0.9 * v.velocity * v.velocity));

                for (half, out) in sum.iter_mut().enumerate() {
                    let mut m = slow;
                    if any_fast {
                        for i in 0..ROWS {
                            if fast(i) { m[rows[i].1 as usize] += depth[i] * source(rows[i].0, &v.last) }
                        }
                    }
                    let m = |t: Target| m[t as usize];
                    let bent = [m(Target::Pitch) + m(Target::Pitch1), m(Target::Pitch) + m(Target::Pitch2)];
                    let indexes = [indexes[0] + m(Target::Index1), indexes[1] + m(Target::Index2)];
                    let mut sounds = [Sound::default(); 2];
                    for k in 0..2 {
                        if !needed[k] { continue }
                        let set = &p.osc[k];
                        let sync = if k == 1 && set.sync { sounds[0].wrap } else { None };
                        let width = (widths[k] + pwms[k] * faded + m(Target::Width)).clamp(0.0, 1.0);
                        sounds[k] = v.osc[k].run(|i, o| {
                            let has = &OSCILLATORS[i].has;
                            let pair = if has.pair {
                                PairSet { ratio: ratios[k], index: indexes[k].clamp(0.0, 1.0), feedback: feedbacks[k], env: set.pair.env }
                            } else { Note::NO_PAIR };
                            let clock = has.clocked().then(|| {
                                let c = &self.clocks[k].0;
                                let phase = c.phase(v.key).wrapping_add(half as u32 * c.step(v.key));
                                Clock { phase, rate: c.rate(v.key), key: v.key, off: alone + bent[k], apart: p.mode == Mode::Unison }
                            });
                            let dt = (o.hz(pitch[k] + bent[k]) / sr2).min(0.45);
                            o.next(&Note { dt, wave: has.wave(set.wave), width, sub: has.sub(set.sub_kind).unwrap_or(Sub::Oct1), sync, pair, clock })
                        });
                    }
                    let [a, b] = sounds;
                    let white = v.noise.next();
                    let noise = if noisy { white + (2.0 * v.pink.next(white) - white) * pinkness } else { 0.0 };
                    v.last = [a.wave, b.wave, noise];
                    let x = (level1 + m(Target::Osc1)).max(0.0) * (a.wave + subs[0] * a.sub)
                        + (level2 + m(Target::Osc2)).max(0.0) * (b.wave + subs[1] * b.sub)
                        + if ringing { (ring_level + m(Target::Ring)).max(0.0) * ring(a.pulse, b.pulse) } else { 0.0 }
                        + (noise_level + m(Target::Noise)).max(0.0) * noise + HISS * white;
                    // the mixer clips softly, so that drive ends in a thicker sound and not only in a louder one
                    let x = CLIP * overload(x * drive / CLIP);
                    let high_hz = (high + m(Target::HighPass)).clamp(1.0, 14.0).exp2();
                    let cutoff_hz = (open + m(Target::Cutoff)).clamp(3.0, 14.4).exp2();
                    let resonance = (resonance + m(Target::Resonance)).clamp(0.0, 1.0);
                    let high_half = HighHalf { log_hz: (pair_high + by_rest * m(Target::Cutoff) + m(Target::FilterHigh)).clamp(3.0, 14.0), resonance: (pair_resonance + m(Target::Resonance)).clamp(0.0, 1.0) };
                    let x = v.high[0].run(|_, h| h.next(Side::Before, x, high_hz, high_peak, sr2));
                    let x = v.filter.run(|_, f| f.next_pair(x, high_half, cutoff_hz, resonance, sr2));
                    let x = v.high[1].run(|_, h| h.next(Side::After, x, high_hz, high_peak, sr2));
                    let x = x * amp * (1.0 + m(Target::Amp)).clamp(0.0, 2.0);
                    let angle = ((side * spread + m(Target::Pan)).clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
                    let (right, left) = angle.sin_cos();
                    out[0] += std::f32::consts::SQRT_2 * left * x;
                    out[1] += std::f32::consts::SQRT_2 * right * x;
                }
            }
            self.clocks.iter_mut().for_each(|c| c.0.advance(2));
            let ring = RingSet { mix: ring_mix, log_hz: ring_log_hz, depth: ring_depth, ..p.ring_set };
            let [first, second] = sum.map(|x| {
                let x = self.ring.run(|_, r| r.next(x, &ring));
                self.amp.run(|_, a| a.next(x, amp_drive))
            });
            let x = std::array::from_fn(|c| {
                let x = self.dec[c].process(first[c], second[c]);
                // output coupling capacitor: 5 Hz high-pass
                let y = x - self.dc[c].0 + (1.0 - std::f32::consts::TAU * 5.0 / sr) * self.dc[c].1;
                self.dc[c] = (x, y);
                y
            });
            let [a, b] = self.chorus.run(|_, c| c.next(x, p.chorus_setting));
            (*l, *r) = (volume * a, volume * b);
        }
    }
}

#[cfg(test)]
mod tests;
