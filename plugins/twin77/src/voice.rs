//! Twin-77's sound. Eight voices, each of two complete layers: an oscillator, a high-pass and a low-pass filter with an
//! envelope of their own, a sine that goes round them, and an amplifier. How hard a key is struck and pressed moves the
//! brightness and level of each layer, and its vibrato. Then one ring modulator and one chorus for all.
//! notes/findings.md says where the numbers come from and which are estimates.

use synth_dsp::{
    Noise, Smooth,
    env::{Adsr, Contour, Env, Levels},
    lfo::{Lfo, LfoShape},
    note_hz, overload,
    notes::Allocator,
    osc::{Osc, Sub},
    oversample::Decimate2,
    ring::ring,
    rotor::Rotor,
    multimode::{Svf, Tuned},
};
use synth_plugin::{Engine, Expression};

/// The sliders of one layer, 0 to 10 as on the panel, in its order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone(pub [f32; Tone::LEN]);

/// Where each slider is in a `Tone`. `F_*` is the filter's envelope, `A` to `R` the amplifier's; `INIT_*` is what striking a key
/// does, `AFTER_*` what pressing it does.
pub mod at {
    pub const SPEED: usize = 0;
    pub const PWM: usize = 1;
    pub const PW: usize = 2;
    pub const SQUARE: usize = 3;
    pub const SAW: usize = 4;
    pub const NOISE: usize = 5;
    pub const HPF: usize = 6;
    pub const RES_H: usize = 7;
    pub const LPF: usize = 8;
    pub const RES_L: usize = 9;
    pub const F_INITIAL: usize = 10;
    pub const F_PEAK: usize = 11;
    pub const F_A: usize = 12;
    pub const F_D: usize = 13;
    pub const F_R: usize = 14;
    pub const VCF: usize = 15;
    pub const SINE: usize = 16;
    pub const A: usize = 17;
    pub const D: usize = 18;
    pub const S: usize = 19;
    pub const R: usize = 20;
    pub const LEVEL: usize = 21;
    pub const INIT_BRIL: usize = 22;
    pub const INIT_LEVEL: usize = 23;
    pub const AFTER_BRIL: usize = 24;
    pub const AFTER_LEVEL: usize = 25;
}

impl Tone {
    pub const LEN: usize = 26;
    fn v(&self, i: usize) -> f32 { self.0[i] }
    /// 0..1
    fn part(&self, i: usize) -> f32 { self.0[i] * 0.1 }
    fn contour(&self) -> Levels {
        Levels {
            initial: -self.part(at::F_INITIAL), peak: self.part(at::F_PEAK),
            attack_s: attack_s(self.v(at::F_A)), decay_s: fall_s(self.v(at::F_D)), release_s: fall_s(self.v(at::F_R)),
        }
    }
}

/// Everything the panel sets. Levers are 0..1, or -1..1 where they rest in the middle.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub tones: [Tone; 2],
    pub tune_cents: f32,
    /// Of layer II.
    pub detune_cents: f32,
    /// Times the pitch of 8'.
    pub feet: [f32; 2],
    pub ring_a: f32,
    pub ring_d: f32,
    pub ring_depth: f32,
    pub ring_speed: f32,
    pub ring_mod: f32,
    /// `None` stops it.
    pub sub: Option<LfoShape>,
    pub sub_speed: f32,
    pub sub_vco: f32,
    pub sub_vcf: f32,
    pub sub_vca: f32,
    /// 0 is layer I, 1 is layer II.
    pub mix: f32,
    pub brilliance: f32,
    pub resonance: f32,
    pub pitchbend: f32,
    pub after_speed: f32,
    pub after_vco: f32,
    pub after_vcf: f32,
    /// Low and high end of the keyboard.
    pub key_bril: [f32; 2],
    pub key_level: [f32; 2],
    pub volume: f32,
    /// The expression pedal moves the filters too.
    pub wah: bool,
    pub sustain: f32,
    pub glide: f32,
    /// These work only while the foot switch is down.
    pub foot_sustain: bool,
    pub foot_glide: bool,
    /// Each new note ends the tails of the last ones.
    pub one_tail: bool,
    pub glissando: bool,
    pub trem_on: bool,
    pub trem_fast: bool,
    pub trem_speed: f32,
    pub trem_depth: f32,
    /// How far apart the voices are, 0..1.
    pub spread: f32,
    pub bend_range: f32,
}

// What the controls mean. Sliders are 0..10, levers 0..1.
pub fn attack_s(v: f32) -> f32 { 0.001 * 1000f32.powf(v * 0.1) }
/// The amplifier's decay until nothing is left; the filter's decay and both releases to within 1 %.
pub fn fall_s(v: f32) -> f32 { 0.01 * 1000f32.powf(v * 0.1) }
pub fn pwm_hz(v: f32) -> f32 { 6.67 * 30f32.powf(0.2 * v - 1.0) }
pub fn sub_hz(v: f32) -> f32 { 6.67 * 8.33f32.powf(2.0 * v - 1.0) }
pub fn ring_hz(v: f32) -> f32 { 0.22 * 900f32.powf(v) }
/// The cutoffs at the lowest key, with nothing else moving them.
pub fn lpf_hz(v: f32) -> f32 { 261.6 * (v - 3.3).exp2() }
pub fn hpf_hz(v: f32) -> f32 { 261.6 * (v - 4.0).exp2() }
/// Seconds a semitone; 0 is at once.
pub fn glide_s(v: f32) -> f32 { if v < 0.005 { 0.0 } else { 0.17e-3 * 1000f32.powf(v) } }
/// Seconds of the sustain slider; none at 0.
pub fn sustain_s(v: f32) -> f32 { if v < 0.005 { 0.0 } else { 0.01 * 1000f32.powf(v) } }
/// Of the chorus's fast oscillator, as a tremolo or as a chorus.
fn trem_hz(v: f32, fast: bool) -> f32 { if fast { 5.0 * 4f32.powf(v) } else { 0.5 * 10f32.powf(v) } }
/// The filter's peak from its slider, 0..1, and the RESONANCE lever, -1..1. The circuit takes the middle of the two voltages, so neither
/// alone goes the whole way from no peak to 5, and with the lever at rest there is always some.
fn q(slider: f32, lever: f32) -> f32 { 5.0 * 10f32.powf((0.5 * (slider - 1.0) + 0.25 * lever).min(0.0)) }
/// The sine is bent from a triangle, which leaves some of the 2nd and 3rd harmonic.
fn bent_sine(phase: f32) -> f32 {
    let s = (std::f32::consts::TAU * phase).sin();
    s + 0.0227 * (1.0 - 2.0 * s * s) + 0.0435 * s * (3.0 - 4.0 * s * s)
}

const VOICES: usize = 8;
/// The filters follow the keys from the lowest, octave for octave.
const LOWEST: f32 = 36.0;
/// Octaves of the low-pass filter. The high-pass filter moves by `HPF_SHARE` of the same.
const BRILLIANCE: f32 = 2.66;
const TOUCH: f32 = 6.4;
const SUB_VCF: f32 = 1.5;
const AFTER_VCF: f32 = 1.1;
const KEY_BRIL: f32 = 2.76;
const WAH: f32 = 3.0;
const HPF_SHARE: f32 = 0.325;
/// Octaves of the low-pass and the high-pass filter for all of the envelope's levels.
const CONTOUR: [f32; 2] = [4.15, 1.95];
/// Shares of the pitch.
const SUB_VCO: f32 = 0.0595;
const AFTER_VCO: f32 = 0.078;
const PITCHBEND: f32 = 0.2975;
/// Octaves of the sub oscillator's speed and of the ring modulator's.
const AFTER_SPEED: f32 = 3.67;
const RING_DEPTH: f32 = 5.5;
/// Parts of the level that the level slider at 10 is 1 of.
const TOUCH_LEVEL: f32 = 1.33;
const KEY_LEVEL: f32 = 0.57;
const SUB_VCA: f32 = 0.46;
/// Time constants: of the pressure, of the leak from what holds the velocity, and of the bend up to a struck key's pitch.
const PRESS_S: f32 = 0.1;
const HOLD_S: f32 = 3.3;
const BEND_S: f32 = 0.05;
/// What ends a tail that a new note does not leave.
const CUT_S: f32 = 0.01;
/// Levels of the sources, with the sine at 1.
const PULSE: f32 = 0.8;
const SAW: f32 = 0.8;
const NOISE: f32 = 0.7;
/// Noise as the sub oscillator's wave goes through a low-pass filter and is made as strong as the others.
const SUB_NOISE_HZ: f32 = 72.0;
/// Pitch along the ribbon, as a share for its whole length, and how far it goes at most.
const RIBBON: f32 = 2.8;
const RIBBON_TOP: f32 = 2.0;
/// What all of the spread is: cents, octaves of cutoff, and a share of the envelopes' times.
const SPREAD_CENTS: f32 = 12.0;
const SPREAD_CUTOFF: f32 = 0.2;
const SPREAD_TIME: f32 = 0.15;
const SPREAD_DB: f32 = 2.0;
/// The amplifier's decay with the sustain at 0 heads this far below nothing, so it ends instead of fading for ever.
const UNDER: f32 = 0.155;
/// Its time constants in the time it takes to end, for the 4.6 that `Env` puts there.
const DECAY: f32 = 4.6 / 2.0;
/// The noise falls from here to a flat part. These make it as strong as white noise from 0 to 20 kHz.
const HISS_HZ: f32 = 240.0;
const HISS_LOW: f32 = 3.0;
const HISS_FLAT: f32 = 0.855;
const OUTPUT: f32 = 0.28;

struct Layer {
    osc: Osc,
    high: Svf,
    low: Svf,
    contour: Contour,
    env: Env,
    /// How this one differs from the rest, each -1..1: pitch, cutoff, times. The pitch also wanders.
    own: [f32; 3],
    /// And its level, a factor for all of the spread, in decibels.
    loud: f32,
    wander: f32,
    pace: f32,
}

struct Voice {
    layers: [Layer; 2],
    /// Where the glide is. Its steps can be too small for single precision.
    note: f64,
    key: u8,
    gate: bool,
    cut: bool,
    struck: f32,
    /// What is left of the bend after the key was struck.
    bent: f32,
    pressed: f32,
    ribbon: f32,
}

impl Voice {
    fn active(&self) -> bool { self.layers.iter().any(|l| l.env.active()) }
    fn release(&mut self) {
        self.gate = false;
        for l in &mut self.layers {
            l.contour.release();
            l.env.release();
        }
    }
}

pub struct Poly {
    sr: f32,
    voices: [Voice; VOICES],
    alloc: Allocator,
    /// The note played last, or none yet.
    last: Option<u8>,
    foot: bool,
    bend: f32,
    wheel: f32,
    channel: f32,
    keys: [f32; 128],
    pedal: f32,
    /// Where the finger went down on the ribbon and where it is.
    finger: Option<(f32, f32)>,
    sub: Lfo,
    sub_noise: [f32; 2],
    pwm: [Lfo; 2],
    noise: Noise,
    hiss: f32,
    ring_env: Env,
    ring_phase: f32,
    smooth: Smooth<26>,
    tone: [Smooth<12>; 2],
    dec: Decimate2,
    rotor: Rotor,
    /// Since the last voice stopped, which the chorus outlasts.
    idle_s: f32,
}

/// Where the amplifier's decay goes for a sustain of 0..1: low ones sink, and 0 ends below nothing.
fn sustained(s: f32) -> f32 { s - (UNDER - s).max(0.0) }

/// How far a key is towards the low and the high end, 0..1 each.
fn ends(note: f32) -> [f32; 2] {
    [((60.0 - note) / 12.0).clamp(0.0, 1.0), ((note - 73.0) / 12.0).clamp(0.0, 1.0)]
}

impl Poly {
    /// The foot switch holds notes like any other if the panel gives it nothing else to do.
    fn settle(&mut self, p: &Patch) {
        let hold = self.foot && !p.foot_sustain && !p.foot_glide;
        if hold != self.alloc.pedal_down() {
            let gone = self.alloc.pedal(hold);
            self.release(gone);
        }
    }
    /// What the ribbon multiplies the pitch by.
    fn slid(&self) -> f32 { self.finger.map_or(1.0, |(from, to)| (1.0 + (to - from) * RIBBON).clamp(0.0, RIBBON_TOP)) }
    /// Seconds the tails last at least.
    fn sustain(&self, p: &Patch) -> f32 {
        if !p.foot_sustain || self.foot { sustain_s(p.sustain) } else { 0.0 }
    }
    fn release(&mut self, gone: u32) {
        for (i, v) in self.voices.iter_mut().enumerate() { if gone >> i & 1 == 1 { v.release() } }
    }
}

impl Engine for Poly {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let mut n = Noise::new(0x1f83_d9ab);
        (0..8).for_each(|_| { n.next(); });
        let mut louder = Noise::new(0x510e_527f);
        (0..8).for_each(|_| { louder.next(); });
        let mut layer = || Layer {
            osc: Osc::at_phase(0.5 + 0.5 * n.next()),
            high: Svf::default(),
            low: Svf::default(),
            contour: Contour::default(),
            env: Env::default(),
            own: std::array::from_fn(|_| n.next()),
            loud: SPREAD_DB * louder.next(),
            wander: 0.5 + 0.5 * n.next(),
            pace: 0.08 + 0.04 * n.next(),
        };
        Self {
            sr,
            voices: std::array::from_fn(|_| Voice {
                layers: [layer(), layer()], note: 60.0, key: 60, gate: false, cut: false, struck: 0.0, bent: 0.0, pressed: 0.0, ribbon: 1.0,
            }),
            alloc: Allocator::new(VOICES),
            last: None,
            foot: false,
            bend: 0.0,
            wheel: 0.0,
            channel: 0.0,
            keys: [0.0; 128],
            pedal: 1.0,
            finger: None,
            sub: Lfo::new(5),
            sub_noise: [0.0; 2],
            pwm: [Lfo::new(1), Lfo::new(3)],
            noise: Noise::new(0x2545_f491),
            hiss: 0.0,
            ring_env: Env::default(),
            ring_phase: 0.0,
            smooth: Smooth::new(sr),
            tone: [Smooth::new(sr), Smooth::new(sr)],
            dec: Default::default(),
            rotor: Rotor::new(sr),
            idle_s: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.settle(p);
        let note = note & 127;
        let held = self.voices.iter().any(|v| v.gate);
        if !held { self.ring_env.trigger() }
        if p.one_tail && self.sustain(p) > 0.0 { self.voices.iter_mut().filter(|v| !v.gate).for_each(|v| v.cut = true) }
        self.keys[note as usize] = 0.0;
        let last = self.last.replace(note);
        let (sr, slid) = (self.sr, self.slid());
        let v = &mut self.voices[self.alloc.on(note)];
        // alone, a note glides from the one before it; in a chord, each voice from its own
        if !held { v.note = last.unwrap_or(note) as f64 }
        if !v.active() {
            (v.pressed, v.ribbon) = (0.0, slid);
            for (l, t) in v.layers.iter_mut().zip(&p.tones) {
                l.contour.rest();
                l.contour.next(&t.contour(), sr);
            }
        }
        (v.key, v.gate, v.cut, v.struck, v.bent) = (note, true, false, velocity, velocity);
        for l in &mut v.layers {
            l.contour.trigger();
            // a decay that has ended is below nothing
            let (level, stage) = l.env.stage();
            if level < 0.0 { l.env.resume((0.0, stage)) }
            l.env.trigger();
        }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.settle(p);
        self.keys[note as usize & 127] = 0.0;
        let gone = self.alloc.off(note);
        self.release(gone);
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.foot = on;
        self.settle(p);
    }
    fn bend(&mut self, v: f32) { self.bend = v }
    fn wheel(&mut self, v: f32) { self.wheel = v }
    fn express(&mut self, w: Expression, v: f32) {
        match w {
            Expression::Pressure => self.channel = v,
            Expression::Pedal => self.pedal = v,
            _ => {}
        }
    }
    fn press(&mut self, note: u8, pressure: f32) { self.keys[note as usize & 127] = pressure }
    fn ribbon(&mut self, at: Option<f32>) {
        self.finger = at.map(|x| (self.finger.map_or(x, |f| f.0), x));
    }
    fn all_off(&mut self) {
        self.alloc.clear();
        self.keys = [0.0; 128];
        for v in &mut self.voices {
            v.release();
            v.cut = true;
        }
    }
    fn light(&self) -> bool { self.sub.lit() }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool { self.idle_s > Rotor::TAIL_S }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let dt = left.len() as f32 / sr;
        let slope = |s: f32| 1.0 - (-1.0 / (s * sr)).exp();
        let on = |b: bool, x: f32| if b { x } else { 0.0 };

        let any = self.voices.iter().any(Voice::active);
        self.idle_s = if any { 0.0 } else { self.idle_s + dt };
        for l in self.voices.iter_mut().flat_map(|v| &mut v.layers) { l.wander = (l.wander + l.pace * dt).fract() }

        let goal = [
            p.tune_cents * 0.01 + self.bend * p.bend_range, p.detune_cents * 0.01, p.feet[0], p.feet[1],
            on(p.sub.is_some(), p.sub_vco), on(p.sub.is_some(), p.sub_vcf), on(p.sub.is_some(), p.sub_vca),
            on(p.sub.is_some(), p.after_vco), on(p.sub.is_some(), p.after_vcf),
            (2.0 - 2.0 * p.mix).min(1.0), (2.0 * p.mix).min(1.0),
            BRILLIANCE * p.brilliance + on(p.wah, WAH * (self.pedal - 1.0)), p.resonance, p.pitchbend,
            p.key_bril[0], p.key_bril[1], p.key_level[0], p.key_level[1],
            p.volume * p.volume * self.pedal * self.pedal * OUTPUT, p.ring_speed, p.ring_depth, p.ring_mod, p.trem_depth,
            trem_hz(p.trem_speed, p.trem_fast), sub_hz(p.sub_speed), p.after_speed,
        ];
        let tone_goal: [[f32; 12]; 2] = std::array::from_fn(|i| {
            let t = &p.tones[i];
            [
                SAW * t.v(at::SAW), PULSE * t.v(at::SQUARE), NOISE * t.part(at::NOISE), t.part(at::SINE), t.part(at::VCF),
                0.5 + 0.4 * t.part(at::PW), 0.4 * t.part(at::PWM), t.v(at::HPF), t.v(at::LPF), t.part(at::RES_H), t.part(at::RES_L), t.part(at::LEVEL),
            ]
        });
        let sustain = self.sustain(p);
        let glide = on(!p.foot_glide || self.foot, glide_s(p.glide));
        let glide = if glide > 0.0 { 1.0 / (glide * sr) as f64 } else { f64::MAX };
        let envs: [(Levels, Adsr); 2] = p.tones.map(|t| (
            t.contour(),
            Adsr { attack_s: attack_s(t.v(at::A)), decay_s: DECAY * fall_s(t.v(at::D)), sustain: sustained(t.part(at::S)), release_s: fall_s(t.v(at::R)).max(sustain) },
        ));
        let ring_env = Adsr { attack_s: attack_s(10.0 * p.ring_a), decay_s: fall_s(10.0 * p.ring_d), sustain: 0.0, release_s: 1.0 };
        let pwm_rate = p.tones.map(|t| pwm_hz(t.v(at::SPEED)));
        let loud: [[f32; 2]; VOICES] = std::array::from_fn(|v| [0, 1].map(|i| 10f32.powf(0.05 * p.spread * self.voices[v].layers[i].loud)));
        let hiss_k = 1.0 - (-std::f32::consts::TAU * HISS_HZ / sr2).exp();
        let sub_shape = p.sub.unwrap_or(LfoShape::Sine);
        let ribbon = self.slid();
        let [press_k, hold_k, bend_k, quick_k] = [slope(PRESS_S), slope(HOLD_S), slope(BEND_S), slope(0.005)];
        let sub_k = slope(1.0 / (std::f32::consts::TAU * SUB_NOISE_HZ));
        // each pole takes noise down to the root of a half of what it lets through
        let sub_gain = 0.6 / sub_k.sqrt();

        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let [
                tune, detune, feet_1, feet_2, sub_vco, sub_vcf, sub_vca, after_vco, after_vcf, mix_1, mix_2, brilliance, resonance, pitchbend,
                low_bril, high_bril, low_level, high_level, volume, ring_speed, ring_depth, ring_mod, trem_depth, trem_rate, sub_rate, after_speed,
            ] = self.smooth.next(&goal);
            let tones = [self.tone[0].next(&tone_goal[0]), self.tone[1].next(&tone_goal[1])];

            // the key pressed hardest speeds the sub oscillator up
            let hardest = self.voices.iter().fold(0.0f32, |a, v| a.max(v.pressed));
            let (wave, _) = self.sub.next(sub_rate * (AFTER_SPEED * after_speed * hardest).exp2(), sub_shape, sr);
            let wave = if sub_shape == LfoShape::Noise {
                let z = &mut self.sub_noise;
                z[0] += (wave - z[0]) * sub_k;
                (z[0] * sub_gain * 1.7).clamp(-1.0, 1.0)
            } else { wave };
            let widths = [0, 1].map(|i| {
                let (w, _) = self.pwm[i].next(pwm_rate[i], LfoShape::Sine, sr);
                (tones[i][5] + tones[i][6] * w).clamp(0.05, 0.95)
            });
            let hiss = [(); 2].map(|_| {
                let white = self.noise.next();
                self.hiss += (white - self.hiss) * hiss_k;
                HISS_LOW * self.hiss + HISS_FLAT * white
            });

            let mut sum = [0.0f32; 2];
            for (v, loud) in self.voices.iter_mut().zip(&loud) {
                // in a voice that has ended too, as the hardest pressed counts for all of them
                let want = if v.gate { self.keys[v.key as usize & 127].max(self.channel).max(self.wheel) } else { 0.0 };
                v.pressed += (want - v.pressed) * press_k;
                if !v.active() { continue }
                let to = v.key as f64;
                v.note += (to - v.note).clamp(-glide, glide);
                v.struck -= v.struck * hold_k;
                v.bent -= v.bent * bend_k;
                v.ribbon += (if v.gate || p.one_tail { ribbon } else { 1.0 } - v.ribbon) * quick_k;

                let key = v.key as f32;
                let note = if p.glissando { v.note.round() as f32 } else { v.note as f32 } + tune;
                // the ribbon at its low end stops the oscillators; the filters go down with them as far as they can
                let slid = if (v.ribbon - 1.0).abs() < 1e-5 { 0.0 } else { v.ribbon.max(0.01).log2() };
                let track = (note - LOWEST) / 12.0 + slid;
                let vibrato = wave * (SUB_VCO * sub_vco + AFTER_VCO * after_vco * v.pressed);
                let hz = note_hz(note) * v.ribbon * (1.0 + vibrato) * (1.0 - PITCHBEND * pitchbend * v.bent);
                let [low, high] = ends(key);
                let shared = brilliance + KEY_BRIL * (low * low_bril + high * high_bril) + wave * (SUB_VCF * sub_vcf + AFTER_VCF * after_vcf * v.pressed);
                let key_level = KEY_LEVEL * (low * low_level + high * high_level);
                let tremble = 1.0 + SUB_VCA * sub_vca * wave;

                for (i, l) in v.layers.iter_mut().enumerate() {
                    let t = &p.tones[i];
                    let [saw, square, noise, sine, vcf, _, _, hpf, lpf, res_h, res_l, level] = tones[i];
                    let (mut contour, mut env) = envs[i];
                    let time = 1.0 + SPREAD_TIME * p.spread * l.own[2];
                    for s in [&mut contour.attack_s, &mut contour.decay_s, &mut contour.release_s, &mut env.attack_s, &mut env.decay_s, &mut env.release_s] { *s *= time }
                    if v.cut { env.release_s = CUT_S }
                    let moved = l.contour.next(&contour, sr);
                    let gain = l.env.next(&env, sr).max(0.0) * loud[i];

                    let cents = SPREAD_CENTS * p.spread * (0.7 * l.own[0] + 0.3 * (std::f32::consts::TAU * l.wander).sin());
                    let feet = if i == 0 { feet_1 } else { feet_2 };
                    let off = if i == 0 { 0.0 } else { detune } + 0.01 * cents;
                    let step = hz * feet * (1.0 + off * 0.057_762 + off * off * 0.001_668) / sr2;

                    let bright = shared + TOUCH * (t.part(at::INIT_BRIL) * v.struck + t.part(at::AFTER_BRIL) * v.pressed);
                    let own = SPREAD_CUTOFF * p.spread * l.own[1];
                    let high = Tuned::new(261.6 * (hpf - 4.0 + track + own + HPF_SHARE * bright + CONTOUR[1] * moved).exp2(), q(res_h, resonance), sr2);
                    let low = Tuned::new(261.6 * (lpf - 3.3 + track + own + bright + CONTOUR[0] * moved).exp2(), q(res_l, resonance), sr2);
                    let level = level + TOUCH_LEVEL * (t.part(at::INIT_LEVEL) * v.struck + t.part(at::AFTER_LEVEL) * v.pressed) + key_level;
                    let gain = gain * level.max(0.0) * tremble * if i == 0 { mix_1 } else { mix_2 };

                    for (y, hiss) in sum.iter_mut().zip(hiss) {
                        let (o, phase) = l.osc.next_with_phase(step, widths[i], Sub::Oct1);
                        let x = saw * o.saw + square * o.pulse + noise * hiss;
                        let x = l.low.next(l.high.next(x, &high).high, &low).low;
                        *y += gain * (vcf * x + sine * bent_sine(phase));
                    }
                }
            }

            let swept = self.ring_env.next(&ring_env, sr);
            let step = ring_hz(ring_speed) * (RING_DEPTH * ring_depth * swept).exp2() / sr2;
            let [a, b] = sum.map(|x| {
                self.ring_phase = (self.ring_phase + step).fract();
                x + ring_mod * (ring(x, (std::f32::consts::TAU * self.ring_phase).sin()) - x)
            });
            let x = overload(self.dec.process(a, b) * volume);
            (*left, *right) = self.rotor.next(x, p.trem_on, trem_rate, trem_depth);
        }
    }
}

#[cfg(test)]
mod tests;
