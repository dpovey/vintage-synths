//! Frankensynth-26's sound. Eight voices with the same slots: two oscillators, a mixer with a ring modulator, a high-pass, a filter and
//! two envelopes, and a sample-and-hold; for all voices together an LFO, a second ring modulator, an amplifier and a chorus. `synth-parts` has what can go
//! in each slot. Six rows route any source to any destination, and cables take the place of the connections between the slots (`wires`).
//! notes/modular.md explains the design.

use synth_dsp::{
    Noise, Pink,
    around::{Coupling, Pace, Wander},
    divider::Divider,
    fm::pair::PairSet,
    notes::{Allocator, NoteStack},
    osc::Sub,
    overload,
    oversample::Decimate2,
    ring::ring,
    smoothed,
    smoothed::Smoothed,
    unit::{Cents, Host, Hz, Pitch, Rate, Secs, Semis},
    value::Position,
};
use synth_parts::*;
use synth_plugin::{BLOCK, Engine, Expression, Plugged};
use crate::wires::{self, AFTER, BUS, J, Outs, ROW, SHARED, Wires};

/// Numbered in this order in patches: only add at the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin { Off, Lfo, LfoWheel, Held, Env1, Env2, Velocity, Key, Wheel, Osc1, Osc2, Noise, Pressure }
impl Position for Origin {
    const ALL: &'static [Self] = &[
        Self::Off, Self::Lfo, Self::LfoWheel, Self::Held, Self::Env1, Self::Env2, Self::Velocity, Self::Key, Self::Wheel, Self::Osc1, Self::Osc2, Self::Noise, Self::Pressure,
    ];
}
impl Origin {
    /// It moves at audio rate.
    fn fast(self) -> bool {
        matches!(self, Self::Osc1 | Self::Osc2 | Self::Noise)
    }
}
/// The same.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target { Off, Pitch, Pitch1, Pitch2, Width, Cutoff, Resonance, HighPass, Osc1, Osc2, Ring, Noise, Amp, Pan, Index1, Index2, FilterHigh }
impl Position for Target {
    const ALL: &'static [Self] = &[
        Self::Off, Self::Pitch, Self::Pitch1, Self::Pitch2, Self::Width, Self::Cutoff, Self::Resonance, Self::HighPass,
        Self::Osc1, Self::Osc2, Self::Ring, Self::Noise, Self::Amp, Self::Pan, Self::Index1, Self::Index2, Self::FilterHigh,
    ];
}
impl Target {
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
const ENDS: usize = <Target as Position>::ALL.len();
pub const ROWS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Poly, Mono, Unison }
impl Position for Mode {
    const ALL: &'static [Self] = &[Self::Poly, Self::Mono, Self::Unison];
}

#[derive(Clone, Copy, Debug)]
pub struct Oscillating {
    pub part: usize,
    /// With the fine tuning in it.
    pub tune: Semis,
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
    pub tune: Cents,
    pub mode: Mode,
    pub glide: Secs,
    pub detune: f32,
    pub spread: f32,
    pub drift: f32,
    pub bend: Semis,
    pub osc: [Oscillating; 2],
    pub level: [f32; 2],
    pub ring: f32,
    pub noise: f32,
    pub pink: bool,
    pub drive_db: f32,
    pub high_pass: usize,
    pub high: Hz,
    /// For a high-pass that has only some cutoffs.
    pub high_step: usize,
    /// For a high-pass that can ring.
    pub high_peak: f32,
    pub filter: usize,
    pub cutoff: Hz,
    pub resonance: f32,
    /// For a filter that is a high-pass and a low-pass: the high-pass's.
    pub pair_high: Hz,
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

smoothed! {
    /// What goes to where the panel and the wheels have it sample by sample. `osc`: by oscillator.
    struct Knobs {
        volume: f32, bend: f32, wheel: f32, spread: f32, osc: [OscKnobs; 2], levels: [f32; 4], pinkness: f32, drive: f32,
        high: f32, high_peak: f32, cutoff: f32, resonance: f32, pair_high: f32, pair_resonance: f32, filter_env: f32, filter_lfo: f32, filter_key: f32,
        amp_drive: f32, velocity: f32, detune: f32, gain: f32, amounts: [f32; ROWS], ring_mix: f32, ring_log_hz: f32, ring_depth: f32,
    }
    struct OscKnobs { tune: f32, width: f32, pwm: f32, vibrato: f32, sub: f32, log_ratio: f32, index: f32, feedback: f32 }
}

pub const VOICES: usize = 8;
/// Of one voice, with one oscillator at full level.
const VOICE: f32 = 0.4;
/// After the amplifier, so that it is about as loud as the other synths without overloading more.
const OUTPUT: f32 = 1.8;
/// Where the mixer clips. One oscillator at full level is 1.
const CLIP: f32 = 4.0;
/// How far a filter's own high-pass goes with its cutoff: when the envelope moves it, and when the LFO or the matrix does. As on Twin-Y77.
const PAIR_SHARE: [f32; 2] = [0.47, 0.325];
/// Of envelope 2, with a cable in place of it: below this the voice fades out, so that it never stops with a step.
const CLOSING: f32 = 0.02;
/// With cables, what a voice's amplifier gets bends at the first of these, in oscillators at full level, and what it gives at the second.
/// Without, the first is under 4 and the second under 1.6, which this changes by less than a tenth.
const MOST: [f32; 2] = [6.0, 2.0];
/// Loops among what all voices share die away in this time after the last voice.
const LOOP_S: f32 = 1.0;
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
    /// The same and all else, for cables.
    outs: Outs,
    /// What a cable into envelope 1's gate last said, and into the sample-and-hold's trigger; and the last value at oscillator 2's sync.
    opened: [bool; 2],
    /// The gate as its jack gives it.
    risen: f32,
    edge: f32,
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
    wander: Wander<2>,
    /// It has ended, and so nothing of it needs a fade.
    rests: bool,
}

/// Where voice `i` stands, -1..1: for detuning in order, and for panning so that neighbours in time land apart.
fn places(i: usize) -> (f32, f32) {
    let at = |k: usize| 2.0 * k as f32 / (VOICES - 1) as f32 - 1.0;
    (at(i), at(i * 3 % VOICES))
}

impl Voice {
    fn new(voice: usize, sample_rate: f32) -> Self {
        let [make, other] = Self::makes(voice, sample_rate);
        let (noise, off) = Self::own(voice);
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
            outs: Outs::default(),
            opened: [false; 2],
            risen: 0.0,
            edge: 0.0,
            note: 60.0,
            key: 60,
            velocity: 1.0,
            pressed: 0.0,
            gate: false,
            struck: false,
            off,
            wander: Wander::default(),
            rests: true,
        }
    }
    /// What its parts are made with, and its second oscillator: two of the same kind must not start in step either.
    fn makes(voice: usize, sample_rate: f32) -> [Make; 2] {
        [voice, voice + VOICES].map(|voice| Make { sample_rate, voice })
    }
    /// Its noise, and how far it is off.
    fn own(voice: usize) -> (Noise, [f32; 3]) {
        let mut noise = Noise::new(0x51ed_270b_u32.wrapping_mul(2 * voice as u32 + 3));
        for _ in 0..8 { noise.next(); }
        let off = std::array::from_fn(|_| noise.next());
        (noise, off)
    }
    /// As a new one, without taking memory.
    fn renew(&mut self, voice: usize, sample_rate: f32) {
        let makes = Self::makes(voice, sample_rate);
        for (o, make) in self.osc.iter_mut().zip(&makes) { o.renew(make) }
        self.high.iter_mut().for_each(|h| h.renew(&makes[0]));
        self.filter.renew(&makes[0]);
        self.env.iter_mut().for_each(EnvelopeSlot::renew);
        self.sampler.renew(&makes[0]);
        (self.noise, self.pink) = (Self::own(voice).0, Pink::default());
        (self.last, self.outs, self.opened, self.risen, self.edge) = ([0.0; 3], Outs::default(), [false; 2], 0.0, 0.0);
        (self.note, self.key, self.velocity, self.pressed, self.gate, self.struck) = (60.0, 60, 1.0, 0.0, false, false);
        (self.wander, self.rests) = (Wander::default(), true);
    }
    /// `own`: envelope 1 hears of the key too, because no cable is in its gate.
    fn start(&mut self, note: u8, velocity: f32, retrigger: bool, own: bool) {
        self.key = note;
        self.gate = true;
        if retrigger {
            let key = if self.active() { Key::Again } else { Key::First };
            self.osc.iter_mut().for_each(|o| o.tell_all(|o| o.key(key)));
            (self.velocity, self.struck) = (velocity, true);
            if !self.active() { (self.pressed, self.outs, self.opened[0]) = (0.0, Outs::default(), false) }
            self.env[!own as usize..].iter_mut().for_each(EnvelopeSlot::trigger);
        }
    }
    fn release(&mut self, own: bool) {
        self.gate = false;
        self.osc.iter_mut().for_each(|o| o.tell_all(|o| o.key(Key::Up)));
        self.env[!own as usize..].iter_mut().for_each(EnvelopeSlot::release);
    }
    /// Envelope 1 starts or lets go, by whatever has its gate now.
    fn open(&mut self, on: bool) {
        if on { self.env[0].trigger() } else { self.env[0].release() }
    }
    fn active(&self) -> bool {
        self.env[1].active()
    }
}

pub struct Frankensynth {
    rate: Rate<Host>,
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
    knobs: Smoothed<Knobs>,
    /// Works on the sum of the voices, as in its synth.
    ring: Slot<dyn RingMod>,
    amp: Slot<dyn Amplifier>,
    dec: [Decimate2; 2],
    coupling: [Coupling; 2],
    chorus: Slot<dyn Chorus>,
    /// Since the last voice stopped, which the chorus outlasts.
    idle_s: f32,
    /// No voice sounds, and this of each level, as far as has been looked.
    quiet: bool,
    heard: [bool; 4],
    pace: Pace,
    plugged: Plugged,
    wires: Wires,
    /// No cable is in envelope 1's gate.
    own: bool,
    /// What the `BUS` jacks last gave, left and right; and for the voices, both sides together at each half of the last sample.
    bus: [[f32; 2]; BUS.len()],
    feed: [[f32; BUS.len()]; 2],
    /// The chorus runs once a sample: its last output and the one before.
    slow: [[f32; 2]; 2],
    /// How much of a loop among them goes on: all, until the last voice stops.
    alive: f32,
    /// The way of a cable to the output.
    out_dec: [Decimate2; 2],
    out_coupling: [Coupling; 2],
}

impl Frankensynth {
    /// Changing how keys reach voices lets go of everything first.
    fn follow_mode(&mut self, p: &Patch) {
        if p.mode != self.mode {
            self.all_off();
            (self.mode, self.changed) = (p.mode, true);
        }
    }
    fn release(&mut self, voices: u32) {
        (0..VOICES).filter(|i| voices >> i & 1 == 1).for_each(|i| self.voices[i].release(self.own));
    }
    /// Sends the voice, or in unison all of them, to the newest key still held, or lets go.
    fn follow_keys(&mut self) {
        let n = if self.mode == Mode::Unison { VOICES } else { 1 };
        match self.stack.current() {
            None => self.voices[..n].iter_mut().for_each(|v| v.release(self.own)),
            Some(h) => {
                for v in &mut self.voices[..n] {
                    let legato = v.gate;
                    v.start(h.note, h.velocity, !legato, self.own);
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

impl Engine for Frankensynth {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let make = Make { sample_rate: sr, voice: 0 };
        Self {
            rate: Rate::host(sr),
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
            knobs: Smoothed::new(sr),
            ring: Slot::new(RING_MODS, &make, Rate::host(sr).doubled().hz()),
            amp: Slot::new(AMPS, &make, Rate::host(sr).doubled().hz()),
            dec: Default::default(),
            coupling: Default::default(),
            chorus: Slot::new(CHORUSES, &make, sr),
            idle_s: f32::MAX,
            quiet: true,
            heard: [false; 4],
            pace: Pace::default(),
            plugged: Plugged::default(),
            wires: Wires::new(sr),
            own: true,
            bus: Default::default(),
            feed: Default::default(),
            slow: Default::default(),
            alive: 0.0,
            out_dec: Default::default(),
            out_coupling: Default::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.follow_mode(p);
        // while it is still quiet, so that the first note of a new patch has all its cables
        self.quiet = !self.voices.iter().any(Voice::active);
        self.follow_cables(p, true);
        // where one note plays at a time, one that only the pedal holds is over
        let phrase = if p.mode == Mode::Poly { self.voices.iter().all(|v| !v.gate) } else { !self.stack.key_down() };
        if phrase { self.ring.tell_all(|r| r.key()) }
        self.key();
        self.keys[note as usize & 127] = 0.0;
        if p.mode == Mode::Poly {
            let v = &mut self.voices[self.alloc.on(note)];
            v.note = self.from.unwrap_or(note) as f64;
            v.start(note, velocity, true, self.own);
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
        self.voices.iter_mut().for_each(|v| v.release(self.own));
    }
    fn reset(&mut self) {
        let sr = self.rate.hz();
        let make = Make { sample_rate: sr, voice: 0 };
        self.alloc.clear();
        self.stack.clear();
        for (i, v) in self.voices.iter_mut().enumerate() { v.renew(i, sr) }
        self.lfo.renew(&make);
        self.ring.renew(&make);
        self.amp.renew(&make);
        self.chorus.renew(&make);
        (self.mode, self.from, self.changed) = (Mode::Poly, None, true);
        (self.clocks, self.phrase_s) = ([(); 2].map(|_| (Divider::default(), f32::NAN)), 0.0);
        (self.rows, self.amounts, self.levels) = ([(Origin::Off, Target::Off); ROWS], [0.0; ROWS], [0.0; 4]);
        (self.keys, self.knobs, self.idle_s) = ([0.0; 128], Smoothed::new(sr), f32::MAX);
        (self.quiet, self.heard, self.pace) = (true, [false; 4], Pace::default());
        (self.dec, self.coupling, self.out_dec, self.out_coupling) = Default::default();
        // the cables are still plugged in, and taken up again with the next note
        (self.wires, self.own) = (Wires::new(sr), true);
        (self.bus, self.feed, self.slow, self.alive) = (Default::default(), Default::default(), Default::default(), 0.0);
    }
    fn cables(&mut self, c: &Plugged) {
        self.plugged = *c;
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.idle_s > if self.wires.any() { TAIL_S + LOOP_S } else { TAIL_S }
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        debug_assert!(left.len() <= BLOCK);
        self.follow_mode(p);
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Frankensynth {
    /// As far as what changes slowly stays where it is. `due`: it is time for its next step.
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        // that a voice has ended is found out when it is time
        let active = self.voices.iter().any(Voice::active);
        self.quiet = !active && (due || self.quiet);
        for v in &mut self.voices { v.rests = !v.active() && (due || v.rests) }
        self.follow_cables(p, due);
        if self.wires.any() { self.run::<true>(p, due, left, right) } else { self.run::<false>(p, due, left, right) }
    }
    /// Takes up the cables that are plugged in now, as far as fades under way let it.
    fn follow_cables(&mut self, p: &Patch, due: bool) {
        let after = HIGH_PASSES[p.high_pass.min(HIGH_PASSES.len() - 1)].has.after;
        // what the voices share may still sound when they don't
        let (quiet, silent) = (self.quiet, self.silent());
        self.wires.follow(&self.plugged, after, quiet, silent, due);
        let own = self.wires.source(J::gate1).is_none();
        if own != self.own {
            self.own = own;
            for v in &mut self.voices {
                // the key and the cable hand envelope 1 over as it is
                if !own { v.opened[0] = v.gate } else if v.opened[0] != v.gate { v.open(v.gate) }
            }
        }
    }
    /// `WIRED`: with what cables need. Without it a patch without cables costs nothing more and gives the same samples as before there were any.
    fn run<const WIRED: bool>(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        let (rate, sr) = (self.rate, self.rate.hz());
        let quiet = self.quiet;
        let run = rate.length(Pace::EVERY);
        let seconds = if due { run.0 } else { 0.0 };
        self.idle_s = if quiet { self.idle_s + seconds } else { 0.0 };
        self.phrase_s += seconds;

        for ((now, want), amount) in self.rows.iter_mut().zip(&p.rows).zip(&self.amounts) {
            if *now != (want.0, want.1) && (quiet || due && amount.abs() < 1e-3) { *now = (want.0, want.1) }
        }
        let rows = self.rows;
        let amount: [f32; ROWS] = std::array::from_fn(|i| if rows[i] == (p.rows[i].0, p.rows[i].1) { p.rows[i].2 } else { 0.0 });
        let connected = |i: usize| rows[i].0 != Origin::Off && rows[i].1 != Target::Off;
        let fast = |i: usize| connected(i) && rows[i].0.fast();
        let any_fast = (0..ROWS).any(fast);
        // the outputs that cables listen to
        let used = |j: J| WIRED && self.wires.uses(j);
        let from = |f: Origin| rows.iter().any(|r| r.0 == f && r.1 != Target::Off) || f == Origin::Held && used(J::held);
        let to = |t: Target| rows.iter().enumerate().any(|(i, r)| r.1 == t && (r.0 != Origin::Off || WIRED && self.wires.on(ROW[i])));
        // an oscillator that nothing listens to rests
        let sampled = |s| p.sample_source == s && from(Origin::Held);
        // that one is down is found out when it is time
        for ((heard, want), now) in self.heard.iter_mut().zip([p.level[0], p.level[1], p.ring, p.noise]).zip(self.levels) { *heard = want > 0.0 || if due { now > 1e-5 } else { *heard } }
        let audible = |now: usize, t| self.heard[now] || to(t);
        let ringing = audible(2, Target::Ring) || used(J::ring);
        let synced = p.osc[1].sync && OSCILLATORS[p.osc[1].part.min(OSCILLATORS.len() - 1)].has.syncs;
        let second = audible(1, Target::Osc2) || ringing || from(Origin::Osc2) || sampled(Source::Osc2) || used(J::osc2) || used(J::sub2);
        let needed = [audible(0, Target::Osc1) || ringing || from(Origin::Osc1) || sampled(Source::Osc1) || second && synced || used(J::osc1) || used(J::sub1), second];
        let noisy = audible(3, Target::Noise) || from(Origin::Noise) || used(J::noise);

        let high = &HIGH_PASSES[p.high_pass.min(HIGH_PASSES.len() - 1)].has.steps;
        let high_hz = if high.is_empty() { p.high.0 } else { high[p.high_step.min(high.len() - 1)] };
        let clocked = p.osc.map(|o| OSCILLATORS[o.part.min(OSCILLATORS.len() - 1)].has.clocked());
        let unison = p.mode == Mode::Unison;
        let goal = Knobs {
            volume: OUTPUT * p.volume * p.volume,
            bend: (Semis::from(p.tune) + p.bend * self.bend).0,
            wheel: self.wheel,
            spread: p.spread,
            osc: p.osc.map(|o| OscKnobs {
                tune: o.tune.0, width: o.width, pwm: o.width_lfo, vibrato: 12.0 * o.pitch_lfo * o.pitch_lfo, sub: o.sub,
                log_ratio: o.pair.ratio.log2(), index: o.pair.index, feedback: o.pair.feedback,
            }),
            levels: [p.level[0], p.level[1], p.ring, p.noise],
            pinkness: p.pink as u8 as f32,
            drive: 10f32.powf(p.drive_db / 20.0),
            high: high_hz.log2(),
            high_peak: p.high_peak,
            cutoff: p.cutoff.0.log2(),
            resonance: p.resonance,
            pair_high: p.pair_high.0.log2(),
            pair_resonance: p.pair_resonance,
            filter_env: 8.0 * p.filter_env,
            filter_lfo: 4.0 * p.filter_lfo * p.filter_lfo,
            filter_key: p.filter_key,
            amp_drive: p.amp_drive,
            velocity: p.velocity,
            detune: if unison { 0.35 * p.detune * p.detune } else { 0.0 },
            gain: VOICE * if unison { 1.6 / (VOICES as f32).sqrt() } else { 1.0 },
            amounts: amount,
            ring_mix: p.ring_set.mix,
            ring_log_hz: p.ring_set.log_hz,
            ring_depth: p.ring_set.depth,
        };
        // 20 ms: keyboards send pressure in steps
        let press_k = 1.0 - (-50.0 / sr).exp();
        let rise = 1.0 / (0.003 * sr);
        let glide = if p.glide < Secs(1e-3) { 1.0 } else { 1.0 - (-4.6 / (p.glide.0 as f64 * sr as f64)).exp() };

        // that a fade is over, and the next part's turn, is found out when it is time
        if due || quiet {
            self.lfo.choose(p.lfo, quiet);
            self.ring.choose(p.ring_part, quiet);
            self.amp.choose(p.amp, quiet);
            self.chorus.choose(p.chorus, quiet);
        }
        for v in &mut self.voices {
            let rests = v.rests;
            // so that an envelope left part of the way does not start the next note there
            if rests {
                v.env[0].stop();
                v.risen = 0.0;
            }
            if due || rests {
                for (o, set) in v.osc.iter_mut().zip(&p.osc) { o.choose(set.part, rests) }
                v.high.iter_mut().for_each(|h| h.choose(p.high_pass, rests));
                v.filter.choose(p.filter, rests);
            }
            // in all of them together: those with a clock of their own have to stay in step
            if due || quiet { v.sampler.choose(p.sampler, quiet) }
            for (e, set) in v.env.iter_mut().zip(&p.env) { e.choose(set.0) }
            if due { v.wander.step(run, &mut v.noise) }
        }

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let Knobs {
                volume, bend, wheel, spread, osc, levels, pinkness, drive, high, high_peak, cutoff, resonance, pair_high, pair_resonance,
                filter_env, filter_lfo, filter_key, amp_drive, velocity, detune, gain, amounts, ring_mix, ring_log_hz, ring_depth,
            } = self.knobs.next(&goal);
            (self.amounts, self.levels) = (amounts, levels);
            let depth: [f32; ROWS] = std::array::from_fn(|i| rows[i].1.depth(amounts[i]));
            // smoothing stops just short, which would leave the two operators beating
            let ratios: [f32; 2] = std::array::from_fn(|k| if (osc[k].log_ratio - goal.osc[k].log_ratio).abs() < 1e-3 { p.osc[k].pair.ratio } else { osc[k].log_ratio.exp2() });

            if WIRED {
                self.wires.advance();
                self.alive = if quiet { (self.alive - 1.0 / (LOOP_S * sr)).max(0.0) } else { (self.alive + 100.0 / sr).min(1.0) };
            }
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
                let mut tune = osc[k].tune + bend + osc[k].vibrato * faded - 12.0;
                // a cable for the vibrato belongs to each voice, so the clock leaves that out
                if WIRED { tune = osc[k].tune + bend + osc[k].vibrato * faded * self.wires.split(&Outs::default(), [J::fm1, J::fm2][k]).0 - 12.0 }
                if tune != *tuned {
                    clock.tune(tune, rate.doubled().hz());
                    *tuned = tune;
                }
            }

            let mut sum = [[0.0f32; 2]; 2];
            // from the voices straight to a shared module, by the half, the module and the side
            let mut taps = [[[0.0f32; 2]; SHARED.len()]; 2];
            for (n, v) in self.voices.iter_mut().enumerate() {
                let struck = std::mem::take(&mut v.struck);
                let held = {
                    let mut s = Sample {
                        source: p.sample_source, osc: [v.last[0], v.last[1]], cycle, key: struck,
                        by_key: p.sample_by_key, rate_hz: p.sample_hz, lag_s: p.sample_lag_s,
                    };
                    if WIRED {
                        if let Some(x) = self.wires.moment(&v.outs, J::sh_in, v.gate) { (s.source, s.osc[0]) = (Source::Osc1, x) }
                        if let Some(x) = self.wires.moment(&v.outs, J::sh_trig, v.gate && !struck) {
                            let on = wires::high(v.opened[1], x);
                            (s.cycle, s.by_key) = (on && !v.opened[1], false);
                            v.opened[1] = on;
                        }
                    }
                    v.sampler.run(|_, h| h.next(&s, sr))
                };
                v.note += (v.key as f64 - v.note) * glide;
                if !v.active() { continue }
                v.pressed += (self.keys[v.key as usize & 127].max(self.channel) - v.pressed) * press_k;
                if WIRED {
                    // as a level it takes a moment to rise and fall, or it would click
                    v.risen = if v.gate { (v.risen + rise).min(1.0) } else { (v.risen - rise).max(0.0) };
                    for (jack, x) in [
                        (J::lfo, faded), (J::held, held), (J::key, (v.note as f32 - 60.0) / 36.0), (J::gate, v.risen), (J::velocity, v.velocity),
                        (J::wheel, wheel), (J::pressure, v.pressed),
                    ] { v.outs.put(jack, x); }
                    // a key struck again is let go of for a moment, so that what waits for the gate hears it
                    if let Some(x) = self.wires.moment(&v.outs, J::gate1, v.gate && !struck) {
                        let on = wires::high(v.opened[0], x);
                        if on != v.opened[0] { v.open(on) }
                        v.opened[0] = on;
                    }
                }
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
                    note + bend + osc[k].tune + osc[k].vibrato * faded + detune * place + p.drift * (0.14 * v.off[k] + 0.03 * v.wander.0[k])
                });
                let open = cutoff + filter_env * env[0] + filter_lfo * faded + filter_key * (note + bend - 60.0) / 12.0 + 0.3 * p.drift * v.off[2];
                let [by_env, by_rest] = PAIR_SHARE;
                let pair_high = pair_high + by_env * filter_env * env[0] + by_rest * filter_lfo * faded + filter_key * (note + bend - 60.0) / 12.0 + 0.3 * p.drift * v.off[2];
                let amp = gain * env[1] * (1.0 - velocity + velocity * (0.1 + 0.9 * v.velocity * v.velocity));

                if WIRED {
                    v.outs.put(J::env1, env[0]);
                    v.outs.put(J::env2, env[1]);
                }

                rate.twice(|twice, half| {
                    let mut m = slow;
                    if WIRED {
                        for (jack, x) in BUS.into_iter().zip(self.feed[half]) { v.outs.put(jack, x); }
                        for i in (0..ROWS).filter(|i| self.wires.on(ROW[*i])) {
                            // what the row says is in there already, but for a fast source
                            let (share, cable) = self.wires.split(&v.outs, ROW[i]);
                            let inside = if connected(i) { source(rows[i].0, &v.last) } else { 0.0 };
                            let there = if fast(i) { 0.0 } else { inside };
                            m[rows[i].1 as usize] += depth[i] * (inside * share + cable - there);
                        }
                    }
                    if any_fast {
                        for i in 0..ROWS {
                            if fast(i) && !(WIRED && self.wires.on(ROW[i])) { m[rows[i].1 as usize] += depth[i] * source(rows[i].0, &v.last) }
                        }
                    }
                    let m = |t: Target| m[t as usize];
                    let bent = [m(Target::Pitch) + m(Target::Pitch1), m(Target::Pitch) + m(Target::Pitch2)];
                    let indexes = [osc[0].index + m(Target::Index1), osc[1].index + m(Target::Index2)];
                    let mut sounds = [Sound::default(); 2];
                    for k in 0..2 {
                        if !needed[k] { continue }
                        let set = &p.osc[k];
                        let sync = if k == 1 && set.sync { sounds[0].wrap } else { None };
                        let width = (osc[k].width + osc[k].pwm * faded + m(Target::Width)).clamp(0.0, 1.0);
                        // with cables, where the pitch is and how far from what all voices of a clock share
                        let (sync, width, pitch, alone) = if WIRED {
                            let (by_key, by_lfo, by_width) = [(J::key1, J::fm1, J::pw1), (J::key2, J::fm2, J::pw2)][k];
                            let sync = match self.wires.moment(&v.outs, J::sync2, v.gate).filter(|_| k == 1) {
                                Some(x) => {
                                    let was = std::mem::replace(&mut v.edge, x);
                                    (set.sync && was <= 0.0 && x > 0.0).then(|| x / (x - was))
                                }
                                None => sync,
                            };
                            let width = osc[k].width + osc[k].pwm * self.wires.at(&v.outs, by_width, faded) + m(Target::Width);
                            let (share, cable) = self.wires.split(&v.outs, by_key);
                            let height = (note * share + 60.0 * (1.0 - share) + 36.0 * cable).clamp(-36.0, 156.0);
                            let (share, cable) = self.wires.split(&v.outs, by_lfo);
                            let vibrato = osc[k].vibrato * cable;
                            (sync, width.clamp(0.0, 1.0), pitch[k] + (height - note) + osc[k].vibrato * faded * (share - 1.0) + vibrato, alone + (height - note) + vibrato)
                        } else { (sync, width, pitch[k], alone) };
                        sounds[k] = v.osc[k].run(|i, o| {
                            let has = &OSCILLATORS[i].has;
                            let pair = if has.pair {
                                PairSet { ratio: ratios[k], index: indexes[k].clamp(0.0, 1.0), feedback: osc[k].feedback, env: set.pair.env }
                            } else { Note::NO_PAIR };
                            let clock = has.clocked().then(|| {
                                let c = &self.clocks[k].0;
                                let phase = c.phase(v.key).wrapping_add(half as u32 * c.step(v.key));
                                Clock { phase, rate: c.rate(v.key), key: v.key, off: alone + bent[k], apart: p.mode == Mode::Unison }
                            });
                            let step = (o.hz(Pitch(pitch + bent[k])) / twice).min(0.45);
                            o.next(&Note { step, wave: has.wave(set.wave), width, sub: has.sub(set.sub_kind).unwrap_or(Sub::Oct1), sync, pair, clock })
                        });
                        if WIRED {
                            let [wave, sub] = [[J::osc1, J::sub1], [J::osc2, J::sub2]][k];
                            v.outs.put(wave, sounds[k].wave);
                            v.outs.put(sub, sounds[k].sub);
                        }
                    }
                    let [a, b] = sounds;
                    let white = v.noise.next();
                    let noise = if noisy { white + (2.0 * v.pink.next(white) - white) * pinkness } else { 0.0 };
                    v.last = [a.wave, b.wave, noise];
                    let levels = [levels[0] + m(Target::Osc1), levels[1] + m(Target::Osc2), levels[2] + m(Target::Ring), levels[3] + m(Target::Noise)].map(|l| l.max(0.0));
                    let x = if WIRED {
                        let (w, o) = (&self.wires, &mut v.outs);
                        o.put(J::noise, noise);
                        let product = if ringing { ring(w.at(o, J::ring_a, a.pulse), w.at(o, J::ring_b, b.pulse)) } else { 0.0 };
                        o.put(J::ring, product);
                        let inside = [a.wave + osc[0].sub * a.sub, b.wave + osc[1].sub * b.sub, product, noise];
                        [J::in1, J::in2, J::in_ring, J::in_noise].into_iter().enumerate().map(|(i, j)| levels[i] * w.at(o, j, inside[i])).sum::<f32>() + Noise::TRACE * white
                    } else {
                        levels[0] * (a.wave + osc[0].sub * a.sub)
                            + levels[1] * (b.wave + osc[1].sub * b.sub)
                            + if ringing { levels[2] * ring(a.pulse, b.pulse) } else { 0.0 }
                            + levels[3] * noise + Noise::TRACE * white
                    };
                    // the mixer clips softly, so that drive ends in a thicker sound and not only in a louder one
                    let x = CLIP * overload(x * drive / CLIP);
                    let high_cutoff = Hz((high + m(Target::HighPass)).clamp(1.0, 14.0).exp2());
                    let x = if WIRED {
                        let x = v.outs.put(J::mix, x);
                        self.wires.at(&v.outs, J::hpf_in, x)
                    } else { x };
                    let x = v.high[0].run(|_, h| h.next(Side::Before, x, high_cutoff, high_peak, twice));
                    // a loop must not leave a filter broken for good
                    if WIRED && !x.is_finite() { v.high[0].tell(|h| h.clear()) }
                    let x = if WIRED { v.outs.put(J::hpf, x) } else { x };
                    let (open, pair_high) = if WIRED {
                        let w = |j, inside| self.wires.at(&v.outs, j, inside);
                        let (env, lfo) = (filter_env * (w(J::cut_env, env[0]) - env[0]), filter_lfo * (w(J::cut_lfo, faded) - faded));
                        let height = (note + bend - 60.0) / 12.0;
                        // a cable has three octaves as 1, as the pitch has them
                        let (share, cable) = self.wires.split(&v.outs, J::cut_key);
                        let key = filter_key * (height * (share - 1.0) + 3.0 * cable);
                        (open + env + lfo + key, pair_high + by_env * env + by_rest * lfo + key)
                    } else { (open, pair_high) };
                    let cutoff = Hz((open + m(Target::Cutoff)).clamp(3.0, 14.4).exp2());
                    let resonance = (resonance + m(Target::Resonance)).clamp(0.0, 1.0);
                    let high_half = HighHalf { log_hz: (pair_high + by_rest * m(Target::Cutoff) + m(Target::FilterHigh)).clamp(3.0, 14.0), resonance: (pair_resonance + m(Target::Resonance)).clamp(0.0, 1.0) };
                    let x = if WIRED { self.wires.at(&v.outs, J::filter_in, x) } else { x };
                    let x = v.filter.run(|_, f| f.next_pair(x, high_half, cutoff, resonance, twice));
                    let x = if WIRED {
                        if !x.is_finite() { v.filter.tell(|f| f.clear()) }
                        let x = v.outs.put(J::filter, x);
                        self.wires.at_place(&v.outs, AFTER, x)
                    } else { x };
                    let x = v.high[1].run(|_, h| h.next(Side::After, x, high_cutoff, high_peak, twice));
                    if WIRED && !x.is_finite() { v.high[1].tell(|h| h.clear()) }
                    let swell = (1.0 + m(Target::Amp)).clamp(0.0, 2.0);
                    let (x, amp) = if WIRED {
                        let (w, o) = (&self.wires, &mut v.outs);
                        let x = o.put_at(AFTER, x);
                        let x = w.at(o, J::vca_in, x) + w.split(o, J::vca_add).1;
                        // loops through a filter can swell far beyond what it gives without cables
                        let x = MOST[0] * overload(x / MOST[0]);
                        let (share, cable) = w.split(o, J::vca_cv);
                        let opened = env[1] * share + cable.clamp(0.0, 1.0) * (env[1] / CLOSING).min(1.0);
                        (x, gain * opened * (1.0 - velocity + velocity * (0.1 + 0.9 * v.velocity * v.velocity)))
                    } else { (x, amp) };
                    let x = x * amp * swell;
                    let x = if WIRED { MOST[1] * overload(x / MOST[1]) } else { x };
                    let angle = ((side * spread + m(Target::Pan)).clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
                    let (right, left) = angle.sin_cos();
                    if WIRED {
                        v.outs.put(J::voice, x / VOICE);
                        for (i, tap) in taps[half].iter_mut().enumerate() {
                            for (from, share) in self.wires.from_voice(i) {
                                // through the voice's amplifier, unless it has been
                                let x = share * if from == J::voice as usize { x } else { v.outs.get(from) * amp * swell };
                                tap[0] += std::f32::consts::SQRT_2 * left * x;
                                tap[1] += std::f32::consts::SQRT_2 * right * x;
                            }
                        }
                    }
                    sum[half][0] += std::f32::consts::SQRT_2 * left * x;
                    sum[half][1] += std::f32::consts::SQRT_2 * right * x;
                });
            }
            self.clocks.iter_mut().for_each(|c| c.0.advance(2));
            let ring = RingSet { mix: ring_mix, log_hz: ring_log_hz, depth: ring_depth, ..p.ring_set };
            let ([first, second], past) = if WIRED { self.shared(&sum, &taps, &ring, amp_drive) } else {
                let x = sum.map(|x| {
                    let x = self.ring.run(|_, r| r.next(x, &ring));
                    self.amp.run(|_, a| a.next(x, amp_drive))
                });
                (x, x)
            };
            let x = std::array::from_fn(|c| {
                let x = self.dec[c].process(first[c], second[c]);
                self.coupling[c].next(x, rate)
            });
            let out = self.chorus.run(|_, c| c.next(x, p.chorus_setting));
            let [a, b] = if WIRED { self.leave(out, &past) } else { out };
            (*l, *r) = (volume * a, volume * b);
        }
    }
}

/// What all voices share, with cables.
impl Frankensynth {
    /// What reaches one of the `SHARED` inputs that has `inside` connected to it. A loop bends around full scale and dies away with the last voice.
    #[inline]
    fn reach(&self, i: usize, inside: [f32; 2], tap: &[f32; 2]) -> [f32; 2] {
        let (share, cables) = self.wires.from_shared(i);
        let mut x = [inside[0] * share + tap[0], inside[1] * share + tap[1]];
        for (from, share) in cables {
            for (x, b) in x.iter_mut().zip(self.bus[from]) { *x += share * if from > i { self.alive * overload(b) } else { b } }
        }
        x
    }
    /// The ring modulator and the amplifier, for both halves of a sample: what the chorus gets, and what cables take past it to the output.
    fn shared(&mut self, sum: &[[f32; 2]; 2], taps: &[[[f32; 2]; SHARED.len()]; 2], ring: &RingSet, drive: f32) -> ([[f32; 2]; 2], [[f32; 2]; 2]) {
        let (mut on, mut past) = ([[0.0; 2]; 2], [[0.0; 2]; 2]);
        let [was, now] = self.slow;
        for half in 0..2 {
            self.bus[3] = if half == 0 { std::array::from_fn(|c| 0.5 * (was[c] + now[c])) } else { now };
            self.bus[0] = sum[half];
            let x = self.reach(0, sum[half], &taps[half][0]);
            self.bus[1] = self.ring.run(|_, r| r.next(x, ring));
            let x = self.reach(1, self.bus[1], &taps[half][1]);
            self.bus[2] = self.amp.run(|_, a| a.next(x, drive));
            on[half] = self.reach(2, self.bus[2], &taps[half][2]);
            // the chorus has yet to run
            let chorus = std::mem::take(&mut self.bus[3]);
            past[half] = self.reach(3, [0.0; 2], &taps[half][3]);
            self.bus[3] = chorus;
            for (feed, [l, r]) in self.feed[half].iter_mut().zip(self.bus) { *feed = self.alive * overload(0.5 * (l + r)) / VOICE }
        }
        (on, past)
    }
    /// The output: the chorus, unless a cable has taken its place.
    fn leave(&mut self, chorus: [f32; 2], past: &[[f32; 2]; 2]) -> [f32; 2] {
        self.slow = [self.slow[1], chorus];
        let (inside, cables) = self.wires.from_shared(3);
        let share = inside + cables.filter(|c| c.0 == 3).map(|c| c.1).sum::<f32>();
        std::array::from_fn(|c| {
            let x = self.out_dec[c].process(past[0][c], past[1][c]);
            share * chorus[c] + self.out_coupling[c].next(x, self.rate)
        })
    }
}

#[cfg(test)]
mod cable_tests;
#[cfg(test)]
mod tests;
