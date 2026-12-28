//! Octa-80's sound. Eight voices, each with two oscillators that can be synced, a mixer of switches, two low-pass filters of which
//! one is heard, two envelopes and a place in the stereo picture. One LFO for all of them, and a second one for the levers beside
//! the keys. notes/findings.md says where the ranges come from.

use synth_dsp::{
    Noise, Pink, Smooth,
    env::{Adsr, Env},
    filter::{MAX_FEEDBACK, OtaLadder},
    highpass::HighPass,
    lfo::{Lfo, LfoShape},
    note_hz,
    notes::{Assign, Assigner, Changes, NoteStack},
    oversample::Decimate2,
    svf::StateVariable,
    vco::Vco,
};
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave { Saw, Pulse }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape { Sine, Square, Random }
/// Of the LFO beside the keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeverShape { Sine, Saw, Square }

/// Everything the panel sets. Knobs are 0..1, as on the panel; the laws below turn them into units.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub volume: f32,
    /// How far apart the voices stand.
    pub spread: f32,
    /// The oscillators are tuned to each other.
    pub auto: bool,
    pub hold: bool,
    pub chord: bool,
    pub tune_cents: f32,
    pub variation: f32,
    pub porta: f32,
    pub unison: bool,
    pub detune_cents: f32,
    pub lfo_rate: f32,
    pub lfo_shape: Shape,
    pub fm_depth: f32,
    pub fm_osc: [bool; 2],
    pub fm_filter: bool,
    pub pwm_depth: f32,
    pub pwm_osc: [bool; 2],
    /// Semitones above the key.
    pub freq: [f32; 2],
    pub wave: [Wave; 2],
    pub width: f32,
    pub sync: bool,
    pub f_env: bool,
    pub cutoff: f32,
    pub resonance: f32,
    pub env_amt: f32,
    pub osc_1: bool,
    /// 0, HALF or 1.
    pub osc_2: f32,
    pub noise: bool,
    pub four_pole: bool,
    pub track: bool,
    pub vcf: Adsr,
    pub vca: Adsr,
    pub steps: bool,
    pub offset: bool,
    pub vel_filter: bool,
    pub vel_amp: bool,
    pub lever_rate: f32,
    pub lever_shape: LeverShape,
    pub lever_depth: f32,
    pub lever_osc: [bool; 2],
    pub bend_osc_2: bool,
    pub narrow: bool,
    /// Octaves.
    pub transpose: f32,
}

// What the knobs mean. `v` is 0..1.
pub fn lfo_hz(v: f32) -> f32 { 0.14 * 200f32.powf(v) }
/// With TRACK on, for the lowest key.
pub fn cutoff_hz(v: f32) -> f32 { BASE_HZ * (CUTOFF_OCTAVES * v).exp2() }
pub fn attack_s(v: f32) -> f32 { 0.0017 * 12000f32.powf(v) }
/// Decay and release, to within 1 %.
pub fn fall_s(v: f32) -> f32 { 0.005 * 8000f32.powf(v) }
/// Seconds an octave.
pub fn glide_s(v: f32) -> f32 { 4.0 * v * v }
/// The high part of the pulse, 0..1.
pub fn width(v: f32) -> f32 { 0.5 + 0.37 * v }

pub const HALF: f32 = 0.5;

const VOICES: usize = 8;
/// The lowest of the original's keys.
const LOWEST: f32 = 36.0;
/// The filters' cutoff with the knob at 0 and TRACK on, for that key: its pitch.
const BASE_HZ: f32 = 65.406;
const CUTOFF_OCTAVES: f32 = 5.0;
/// TRACK off also takes away the volt that stands for "no transposition".
const UNTRACKED: f32 = -1.0;
/// The filter envelope at full, in octaves, and how the circuit squashes its top.
const VCF_ENV: f32 = 9.0;
const SQUASH: f32 = 2.0;
/// The same on oscillator 2, in semitones.
const F_ENV: f32 = 12.0;
/// The LFO at full depth: semitones, octaves of the filter, share of a cycle.
const FM_OSC: f32 = 6.0;
const FM_FILTER: f32 = 3.4;
const PWM: f32 = 0.31;
/// The second LFO's semitones by its knob, and by the lever.
const LEVER_KNOB: f32 = 3.2;
const LEVER: f32 = 4.0;
/// How hard the triangle is driven to round it to a sine.
const ROUNDING: f32 = 1.79;
/// Levels at the filters, a saw at 1. The two-pole's mixer has more noise and passes less of everything.
const PULSE: f32 = 0.78;
const NOISE: f32 = 0.67;
const TWO_POLE_NOISE: f32 = 1.42 / NOISE;
const TWO_POLE: f32 = 0.47;
const DRIVE: f32 = 0.45;
/// The four-pole's loop gain at full RESONANCE; it would oscillate at 4.
const FEEDBACK: f32 = 3.7;
/// The two-pole's damping without resonance and with all of it, and its diodes: `StateVariable`.
const DAMPING: f32 = 1.8;
const DAMPING_LEFT: f32 = 0.02;
const DIODES: (f32, f32) = (2.7 * TWO_POLE, 0.19);
const OUTPUT: f32 = 0.42;
/// How fast a voice's level and place follow the knobs.
const OUT_S: f32 = 0.005;
/// Where the voices stand at full SPREAD, in the order they are played: side to side, and never two in one place.
const PLACES: [f32; VOICES] = [-1.0, 1.0, -0.4, 0.4, -0.7, 0.7, -0.15, 0.15];

/// How one voice differs from an ideal one, each -1..1 before the Variation knob scales it.
#[derive(Clone, Copy)]
struct Quirks {
    pitch: [f32; 2],
    cutoff: f32,
    env_amt: f32,
    vcf: f32,
    vca: f32,
    width: f32,
    level: f32,
    glide: f32,
}

struct Voice {
    osc: [Vco; 2],
    couple: HighPass,
    two: StateVariable,
    four: OtaLadder,
    vcf: Env,
    vca: Env,
    /// Where the glide is. Its steps are too small to add up in single precision.
    note: f64,
    key: u8,
    velocity: f32,
    gate: bool,
    quirks: Quirks,
    /// Its level left and right, on the way to what the knobs say.
    out: [f32; 2],
    drift: [f32; 2],
    noise: Noise,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
}

impl Voice {
    fn new(i: usize) -> Self {
        let mut n = Noise::new(0x6d2b_79f5_u32.wrapping_mul(2 * i as u32 + 3));
        for _ in 0..8 { n.next(); }
        let mut q = || n.next();
        let quirks = Quirks { pitch: [q(), q()], cutoff: q(), env_amt: q(), vcf: q(), vca: q(), width: q(), level: q(), glide: q() };
        let phase = [0.5 + 0.49 * q(), 0.5 + 0.49 * q()];
        Self {
            osc: phase.map(Vco::at_phase),
            couple: HighPass::default(),
            two: StateVariable::new(DIODES.0, DIODES.1),
            four: OtaLadder::new(0.0),
            vcf: Env::default(),
            vca: Env::default(),
            note: 60.0,
            key: 60,
            velocity: 1.0,
            gate: false,
            quirks,
            out: [0.0; 2],
            drift: [0.0; 2],
            noise: n,
            fresh: true,
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.vcf.release();
        self.vca.release();
    }
}

/// The amplifier's control: a transistor that does nothing for the first tenth of the envelope, so that tails end sooner.
#[inline]
fn vca_gain(e: f32) -> f32 {
    let bent = |e: f32| {
        let x = (e - 0.12) / 0.88;
        0.5 * (x + (x * x + 0.01).sqrt())
    };
    const AT_0: f32 = 0.01637;
    const AT_1: f32 = 1.0025;
    ((bent(e) - AT_0) / (AT_1 - AT_0)).max(0.0)
}
/// What a pan pot between two mixing resistors passes to each side; 1 in the middle. `at`: -1..1.
fn pan(at: f32) -> [f32; 2] {
    let g = |t: f32| {
        let r = 10.0 * t * 62.0 / (10.0 * t + 62.0);
        r / (36.0 + r)
    };
    [0.5 - 0.5 * at, 0.5 + 0.5 * at].map(|t| g(t) / g(0.5))
}

pub struct Poly {
    sr: f32,
    voices: [Voice; VOICES],
    assign: Assigner,
    /// The keys: which one is lowest, for CHORD, and all that are down.
    keys: NoteStack,
    down: u128,
    /// Those, and the ones that HOLD or the pedal keeps.
    held: u128,
    velocity: f32,
    unison: bool,
    pedal: bool,
    /// By the pedal or the button.
    holding: bool,
    chord_on: bool,
    /// Semitones above the lowest note of the chord, as bits.
    chord: u128,
    /// The key the chord is sounding for.
    root: Option<u8>,
    lfo: Lfo,
    lever: Lfo,
    noise: Noise,
    pink: Pink,
    bend: f32,
    wheel: f32,
    smooth: Smooth<21>,
    dec: [Decimate2; 2],
}

fn how(unison: bool) -> Assign {
    if unison { Assign::Lowest } else { Assign::Rotate }
}
fn notes(set: u128) -> impl DoubleEndedIterator<Item = u8> {
    (0..128).filter(move |n| set >> n & 1 == 1)
}

impl Poly {
    fn apply(&mut self, c: Changes) {
        for (i, v) in self.voices.iter_mut().enumerate() {
            let is = |bits: u32| bits >> i & 1 == 1;
            if is(c.stop) { v.release() }
            if is(c.start | c.moved) {
                (v.key, v.gate) = (self.assign.note(i), true);
                if std::mem::take(&mut v.fresh) { v.note = v.key as f64 }
            }
            if is(c.start) {
                v.velocity = self.velocity;
                v.vcf.trigger();
                v.vca.trigger();
            }
        }
    }
    fn start(&mut self, note: u8) {
        let c = self.assign.on(note);
        self.apply(c);
    }
    fn stop(&mut self, note: u8) {
        let c = self.assign.off(note);
        self.apply(c);
    }
    fn chord_of(&self, root: u8) -> u128 {
        self.chord << root
    }
    /// Plays the chord on the lowest key, if that is another one or was `struck` again.
    fn follow_chord(&mut self, struck: Option<u8>) {
        let to = self.keys.current().map(|h| h.note);
        if to == self.root && (to.is_none() || to != struck) { return }
        if let Some(was) = std::mem::replace(&mut self.root, to) {
            notes(self.chord_of(was)).for_each(|n| self.stop(n));
        }
        if let Some(root) = to { notes(self.chord_of(root)).for_each(|n| self.start(n)) }
    }
    /// Lets all voices go, and plays the keys that are down or held in the way the buttons now say.
    fn share_out_again(&mut self) {
        let c = self.assign.switch(how(self.unison));
        self.apply(c);
        self.root = None;
        let c = self.assign.pedal(self.holding && !self.chord_on);
        self.apply(c);
        if self.chord_on { return self.follow_chord(None) }
        // the pedal keeps what is let go again at once; keys that are down come last, as they matter more if voices run short
        // downwards, so that unison ends on the lowest
        for n in notes(self.held & !self.down).rev() {
            self.start(n);
            self.stop(n);
        }
        notes(self.down).for_each(|n| self.start(n));
    }
    /// Takes up a change of the buttons and of the pedal.
    fn settle(&mut self, p: &Patch) {
        let hold = self.pedal || p.hold;
        if hold != self.holding {
            self.holding = hold;
            if !hold { self.held = self.down }
            self.keys.pedal(hold);
            if self.chord_on {
                self.follow_chord(None);
            } else {
                let c = self.assign.pedal(hold);
                self.apply(c);
            }
        }
        if (p.unison, p.chord) != (self.unison, self.chord_on) {
            if p.chord && !self.chord_on && self.held != 0 { self.chord = self.held >> self.held.trailing_zeros() }
            (self.unison, self.chord_on) = (p.unison, p.chord);
            self.share_out_again();
        }
    }
}

impl Engine for Poly {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        Self {
            sr,
            voices: std::array::from_fn(Voice::new),
            assign: Assigner::new(VOICES, how(false)),
            keys: NoteStack::lowest_first(),
            down: 0,
            held: 0,
            velocity: 1.0,
            unison: false,
            pedal: false,
            holding: false,
            chord_on: false,
            chord: 1,
            root: None,
            lfo: Lfo::new(1),
            lever: Lfo::new(3),
            noise: Noise::new(0x2545_f491),
            pink: Pink::default(),
            bend: 0.0,
            wheel: 0.0,
            smooth: Smooth::new(sr),
            dec: Default::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.settle(p);
        self.velocity = velocity;
        self.down |= 1 << (note & 127);
        self.held |= self.down;
        self.keys.on(note, velocity);
        if self.chord_on { self.follow_chord(Some(note)) } else { self.start(note) }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.settle(p);
        self.down &= !(1 << (note & 127));
        if !self.holding { self.held = self.down }
        self.keys.off(note);
        if self.chord_on { self.follow_chord(None) } else { self.stop(note) }
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.pedal = on;
        self.settle(p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.assign.clear();
        self.keys.clear();
        (self.down, self.held) = (0, 0);
        self.root = None;
        self.voices.iter_mut().for_each(Voice::release);
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.vca.active())
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let on = |b: bool, x: f32| if b { x } else { 0.0 };
        let dt = left.len() as f32 / sr;

        let bend = self.bend * if p.narrow { 2.0 } else { 12.0 };
        let goal = [
            on(p.osc_1 && p.wave[0] == Wave::Saw, 1.0), on(p.osc_1 && p.wave[0] == Wave::Pulse, PULSE),
            if p.wave[1] == Wave::Saw { p.osc_2 } else { 0.0 }, if p.wave[1] == Wave::Pulse { PULSE * p.osc_2 } else { 0.0 },
            on(p.noise, NOISE), width(p.width),
            CUTOFF_OCTAVES * p.cutoff, p.resonance, p.env_amt, on(p.track, 1.0), on(p.four_pole, 1.0),
            on(p.fm_osc[0], FM_OSC * p.fm_depth), on(p.fm_osc[1], FM_OSC * p.fm_depth), on(p.fm_filter, FM_FILTER * p.fm_depth),
            PWM * p.pwm_depth, on(!p.bend_osc_2, bend), bend, LEVER_KNOB * p.lever_depth + LEVER * self.wheel,
            p.tune_cents * 0.01, p.detune_cents * 0.01, p.volume * p.volume,
        ];
        let (lfo_rate, lever_rate) = (lfo_hz(p.lfo_rate), lfo_hz(p.lever_rate));
        let sine = |tri: f32| (ROUNDING * tri).tanh() / ROUNDING.tanh();
        let glide = 12.0 / (glide_s(p.porta).max(1e-4) * sr) as f64;
        let octaves = 12.0 * p.transpose;

        // what holds for this whole run, per voice
        struct Fixed { out: [f32; 2], tune: [f32; 2], cutoff: f32, env_amt: f32, width: f32, glide: f64, vcf: Adsr, vca: Adsr }
        let fixed: [Fixed; VOICES] = std::array::from_fn(|i| {
            let v = &mut self.voices[i];
            // so that an envelope left part of the way does not start the next note there
            if !v.vca.active() { v.vcf = Env::default() }
            // slow wander on top of what is fixed for the voice: about a second long, spread 1, however long the run is
            for d in &mut v.drift { *d += (6.0 * dt).sqrt() * v.noise.next() - *d * dt }
            // the estimates in notes/findings.md are at the middle of the knob
            let (q, k) = (v.quirks, 2.0 * p.variation);
            let fit = |e: &Adsr, q: f32| {
                let t = (0.2 * k * q).exp2();
                Adsr { attack_s: e.attack_s * t, decay_s: e.decay_s * t, sustain: e.sustain, release_s: e.release_s * t }
            };
            let cents = if p.auto { 1.6 } else { 12.0 };
            let velocity = if p.vel_amp { 0.1 + 0.9 * v.velocity * v.velocity } else { 1.0 };
            let level = velocity * (1.0 + 0.05 * k * q.level) * if p.unison { 1.6 / (VOICES as f32).sqrt() } else { 1.0 };
            Fixed {
                out: pan(p.spread * PLACES[i]).map(|g| g * level),
                tune: [0, 1].map(|o| 0.01 * k * (cents * q.pitch[o] + 0.5 * v.drift[o])),
                cutoff: 0.06 * k * q.cutoff,
                env_amt: (1.0 + 0.05 * k * q.env_amt) * if p.vel_filter { 0.15 + 0.85 * v.velocity } else { 1.0 },
                width: 0.01 * k * q.width,
                glide: if p.offset { glide * (0.25 * q.glide as f64).exp2() } else { glide },
                vcf: fit(&p.vcf, q.vcf),
                vca: fit(&p.vca, q.vca),
            }
        });

        for (v, f) in self.voices.iter_mut().zip(&fixed) { if !v.vca.active() { v.out = f.out } }
        let nearer = 1.0 - (-1.0 / (OUT_S * sr)).exp();

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let [
                saw_1, pulse_1, saw_2, pulse_2, noise, wide, cutoff, resonance, env_amt, track, four_pole,
                fm_1, fm_2, fm_filter, pwm, bend_1, bend_2, lever, tune, detune, volume,
            ] = self.smooth.next(&goal);

            let lfo = match p.lfo_shape {
                Shape::Sine => sine(self.lfo.next(lfo_rate, LfoShape::Triangle, sr).0),
                // only up, as the circuit's
                Shape::Square => 0.5 + 0.5 * self.lfo.next(lfo_rate, LfoShape::Square, sr).0,
                Shape::Random => self.lfo.next(lfo_rate, LfoShape::Random, sr).0,
            };
            let vibrato = lever * match p.lever_shape {
                LeverShape::Sine => sine(self.lever.next(lever_rate, LfoShape::Triangle, sr).0),
                LeverShape::Saw => self.lever.next(lever_rate, LfoShape::Saw, sr).0,
                LeverShape::Square => self.lever.next(lever_rate, LfoShape::Square, sr).0,
            };
            let pitch = [
                octaves + p.freq[0] + tune + bend_1 + lfo * fm_1 + on(p.lever_osc[0], vibrato),
                octaves + p.freq[1] + tune + detune + bend_2 + lfo * fm_2 + on(p.lever_osc[1], vibrato),
            ];
            let widths = p.pwm_osc.map(|o| wide + on(o, pwm * lfo));
            let common = cutoff + lfo * fm_filter + (1.0 - track) * UNTRACKED;
            let hiss = [(); 2].map(|_| noise * self.pink.next(self.noise.next()));
            // 0 is heard, 1 is not worth computing
            let (hears_two, hears_four) = (four_pole < 0.999, four_pole > 0.001);
            let damping = DAMPING * (1.0 - resonance) + DAMPING_LEFT;
            let feedback = resonance * (FEEDBACK / MAX_FEEDBACK);

            let mut sum = [[0.0f32; 2]; 2];
            for (v, f) in self.voices.iter_mut().zip(&fixed) {
                let to = v.key as f64;
                v.note += (to - v.note).clamp(-f.glide, f.glide);
                if !v.vca.active() { continue }
                for (o, goal) in v.out.iter_mut().zip(f.out) { *o += nearer * (goal - *o) }
                let env = f.env_amt * env_amt * (SQUASH * v.vcf.next(&f.vcf, sr)).tanh() / SQUASH.tanh();
                let amp = vca_gain(v.vca.next(&f.vca, sr));
                let note = if p.steps { v.note.round() } else { v.note } as f32;
                let dt_1 = note_hz(note + pitch[0] + f.tune[0]) / sr2;
                let dt_2 = note_hz(note + pitch[1] + f.tune[1] + on(p.f_env, F_ENV * env)) / sr2;
                let oct = common + f.cutoff + VCF_ENV * env + track * (note + octaves - LOWEST) / 12.0;
                let hz = BASE_HZ * oct.clamp(-3.0, 8.3).exp2();
                for (k, hiss) in hiss.into_iter().enumerate() {
                    let a = v.osc[0].next(dt_1, widths[0] + f.width, None);
                    let b = v.osc[1].next(dt_2, widths[1] + f.width, if p.sync { a.wrap } else { None });
                    let x = v.couple.process(saw_1 * a.saw + pulse_1 * a.pulse + saw_2 * b.saw + pulse_2 * b.pulse, 2.0, sr2);
                    let mut y = 0.0;
                    if hears_two { y += (1.0 - four_pole) * v.two.process(TWO_POLE * (x + TWO_POLE_NOISE * hiss), hz, damping, sr2) }
                    if hears_four { y += four_pole / DRIVE * v.four.process(DRIVE * (x + hiss), hz, feedback, sr2) }
                    sum[0][k] += y * amp * v.out[0];
                    sum[1][k] += y * amp * v.out[1];
                }
                // whichever is not heard starts afresh when it is
                if !hears_two { v.two.reset() }
                if !hears_four { v.four.reset() }
            }
            *l = OUTPUT * volume * self.dec[0].process(sum[0][0], sum[0][1]);
            *r = OUTPUT * volume * self.dec[1].process(sum[1][0], sum[1][1]);
        }
    }
}

#[cfg(test)]
mod tests;
