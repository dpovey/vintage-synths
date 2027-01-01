//! Octa-R81's sound. Eight voices, each with two oscillators, of which the second moves the first and the first restarts the second, a mixer, a high-pass
//! and a low-pass filter that play from their circuit, two envelopes and an amplifier. They play one patch, or two with four voices each. An LFO for each
//! patch. `laws.rs` says what the controls do, `keys.rs` who plays what.

use crate::keys::{Buttons, Keys, LOWER, Slot, UPPER, VOICES};
use crate::laws::*;
use synth_dsp::{
    Noise, Pink, Smooth,
    around::Pace,
    env::{Adsr, Env},
    jet_filter::{JetFilter, VOLTS},
    lfo::{Lfo, LfoShape, swell},
    note_hz,
    oversample::Decimate2,
    unit::Cents,
    vco::{Vco, VcoOut},
};
use synth_plugin::Engine;

/// Of VCO-1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave { Triangle, Saw, Pulse, Square }
/// Of VCO-2.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Second { Sine, Saw, Pulse, Noise }
/// What a modulation reaches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach { One, Both, Two }
/// What moves the pulse width.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mover { Lfo, Manual, Env }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glide { Upper, Off, All }

/// Everything the panel sets: the patches of the lower and the upper half, and what is the whole synth's.
#[derive(Clone, Copy, Debug)]
pub struct Both {
    pub halves: [Patch; 2],
    pub buttons: Buttons,
    pub volume: f32,
    /// -1 (lower) to 1 (upper), 0 in the middle. Only while two patches play.
    pub balance: f32,
    pub tune: Cents,
    pub arp_rate: f32,
    /// While two patches play, the lower on the left and the upper on the right.
    pub apart: bool,
    pub glide: f32,
    pub glides: Glide,
    /// The bender, on the oscillators and the filter, and which of the oscillators.
    pub bend: [f32; 2],
    pub bends: [bool; 3],
    /// The LFO by hand, on the oscillators and the filter.
    pub hand: [f32; 2],
    pub hands: [bool; 2],
    pub hand_on: bool,
    pub rise: f32,
    /// How hard a key is played opens the filter, or sets the level. The original can't.
    pub vel_filter: bool,
    pub vel_level: bool,
}

/// What the panel sets for one half. Sliders are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub lfo_rate: f32,
    pub lfo_delay: f32,
    pub lfo_shape: LfoShape,
    pub vco_lfo: f32,
    pub vco_env: f32,
    pub vco_mod: Reach,
    pub pw: f32,
    pub pw_by: Mover,
    pub cross: f32,
    /// Semitones from 8'.
    pub range: [f32; 2],
    pub wave: Wave,
    pub sync: bool,
    pub low: bool,
    pub fine: Cents,
    pub second: Second,
    pub mix: f32,
    pub hpf: f32,
    pub cutoff: f32,
    pub resonance: f32,
    pub four_pole: bool,
    pub env_amt: f32,
    /// ENV-2 moves the filter, not ENV-1.
    pub env_two: bool,
    pub vcf_lfo: f32,
    pub follow: f32,
    pub level: f32,
    /// 0 to 3.
    pub tremolo: usize,
    pub env: [Adsr; 2],
    pub env_follow: [bool; 2],
    /// ENV-1 goes down instead of up, wherever it goes.
    pub inverted: bool,
}

/// VCO-2 in its LOW FREQ position, in semitones.
const LOW: f32 = -36.0;
/// The attack: a capacitor charging towards this and stopping at 1. As measured on the same chip's in Poly-R82's original.
const ATTACK_TARGET: f32 = 1.58;
/// Semitones and octaves that the LFO MOD button and the bender add.
const HAND_VCO: f32 = 2.2;
const HAND_VCF: f32 = 3.4;
const BEND_VCO: f32 = 12.0;
const BEND_VCF: f32 = 1.0;
/// Volts up and down from 5.
const HISS: f32 = 4.0;
/// Cents that the oscillators are apart when all are in tune, VCO-1 and VCO-2 of each voice, and how far they wander.
const SPREAD: [[f32; 2]; VOICES] = [[-2.1, 1.3], [1.7, -0.6], [-0.4, -2.4], [2.6, 0.9], [-1.3, 2.2], [0.8, -1.7], [-2.7, 0.3], [1.2, 2.5]];
const WANDER: f32 = 0.5;
/// So quiet that the voice ends: the amplifier is shut long before the envelope is at 0.
const OVER: f32 = 0.018;
/// One oscillator all the way up, through the open filter, comes to this.
const OUTPUT: f32 = 0.6 / 2.27;
const LANES: usize = synth_dsp::jet_filter::VOICES;

struct Voice {
    osc: [Vco; 2],
    /// Volts of VCO-2's wave in the last sample.
    second: f32,
    env: [Env; 2],
    /// Where the glide is. Its steps are too small to add up in single precision.
    note: f64,
    gate: bool,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
    /// Volts that the mixer rests at, taken off so that a voice that wakes doesn't thump: the high-pass would have done it long before.
    rest: f32,
    drift: [f32; 2],
    noise: Noise,
}

impl Voice {
    fn new(i: usize) -> Self {
        let mut noise = Noise::new(0x6d2b_79f5_u32.wrapping_mul(2 * i as u32 + 3));
        for _ in 0..8 { noise.next(); }
        let phase = [0.5 + 0.49 * noise.next(), 0.5 + 0.49 * noise.next()];
        Self {
            osc: phase.map(Vco::at_phase),
            second: 0.0,
            env: [(); 2].map(|_| Env::with_target(ATTACK_TARGET)),
            note: 60.0,
            gate: false,
            fresh: true,
            rest: 0.0,
            drift: [0.0; 2],
            noise,
        }
    }
    fn active(&self) -> bool {
        self.env[1].active()
    }
}

/// VCO-1's wave in volts, 0 to 10.
#[inline]
fn first_volts(w: Wave, o: &VcoOut, width: f32) -> f32 {
    match w {
        Wave::Triangle => 5.0 + 5.0 * o.tri,
        Wave::Saw => 5.0 + 5.0 * o.saw,
        Wave::Pulse | Wave::Square => 5.0 * o.pulse + 10.0 * width,
    }
}
/// VCO-2's: the sine goes 5 V either way.
#[inline]
fn second_volts(w: Second, o: &VcoOut, width: f32, hiss: f32) -> f32 {
    match w {
        Second::Sine => 5.0 * sine(o.tri.clamp(-1.0, 1.0)),
        Second::Saw => 5.0 + 5.0 * o.saw,
        Second::Pulse => 5.0 * o.pulse + 10.0 * width,
        Second::Noise => 5.0 + HISS * hiss,
    }
}
/// What the mixer gives on average.
fn resting(p: &Patch, [one, two]: [f32; 2], width: f32) -> f32 {
    let one = one * match p.wave { Wave::Pulse => 10.0 * width, Wave::Square => 5.0, _ => MIXER_MEAN };
    one + two * match p.second { Second::Sine => 0.0, Second::Saw => MIXER_MEAN, Second::Pulse => 10.0 * width, Second::Noise => mixer(5.0) }
}

/// What each half has of its own besides its voices: its LFO, and its sliders on their way to where they are set.
struct Board {
    lfo: Lfo,
    /// Since the first key of a phrase went down.
    phrase_s: f32,
    /// How far in the LFO is by LFO DELAY, and where that is going: a new phrase starts it again under notes that still ring.
    faded: f32,
    fade: f32,
    smooth: Smooth<21>,
    awake: bool,
    /// Whether one of its voices sounded when that was last looked at.
    rings: bool,
}

fn boards(sr: f32) -> [Board; 2] {
    [1, 5].map(|seed| Board { lfo: Lfo::new(seed), phrase_s: 0.0, faded: 0.0, fade: 0.0, smooth: Smooth::new(sr), awake: false, rings: false })
}

pub struct Poly {
    sr: f32,
    keys: Keys,
    voices: [Voice; VOICES],
    /// The filters of the first four voices and of the others.
    filters: [JetFilter; 2],
    boards: [Board; 2],
    pace: Pace,
    noise: Noise,
    pink: Pink,
    bend: f32,
    wheel: f32,
    /// How far in the LFO MOD button is.
    hand: f32,
    /// Volume, OUTPUTS and the levels of the two halves.
    common: Smooth<4>,
    /// Left and right.
    dec: [Decimate2; 2],
}

/// A half's controls for one sample.
#[derive(Clone, Copy, Default)]
struct Now {
    lfo: f32,
    /// Semitones, and what ENV-1 adds.
    pitch: [f32; 2],
    env_pitch: [f32; 2],
    cross: f32,
    pw: f32,
    mix: [f32; 2],
    hpf: f32,
    cutoff: f32,
    back: f32,
    env_amt: f32,
    follow: f32,
    four_pole: f32,
    gain: f32,
}

impl Poly {
    /// Takes up what the keys say.
    fn attend(&mut self, p: &Both) {
        let rang = [0, 1].map(|h| self.voices.iter().zip(&self.keys.slots).any(|(v, s)| s.half == h && v.active()));
        for (i, (v, s)) in self.voices.iter_mut().zip(&mut self.keys.slots).enumerate() {
            if v.gate && !s.gate { v.env.iter_mut().for_each(Env::release) }
            v.gate = s.gate;
            if !std::mem::take(&mut s.struck) { continue }
            self.boards[s.half].rings = true;
            if !v.active() {
                // an envelope left part of the way does not start the next note there
                v.env = [(); 2].map(|_| Env::with_target(ATTACK_TARGET));
                self.filters[i / LANES].circuit.empty(i % LANES);
                let q = &p.halves[s.half];
                v.rest = resting(q, mix(q.mix), start_width(q));
            }
            if std::mem::take(&mut v.fresh) { v.note = s.key as f64 }
            v.env.iter_mut().for_each(Env::trigger);
            // struck and let go in the same moment
            if !s.gate { v.env.iter_mut().for_each(Env::release) }
        }
        for (h, b) in self.boards.iter_mut().enumerate() {
            if !std::mem::take(&mut self.keys.phrase[h]) { continue }
            (b.phrase_s, b.fade) = (0.0, swell(0.0, delay_s(p.halves[h].lfo_delay)));
            if !rang[h] { b.faded = b.fade }
        }
    }
}

/// The pulse's width before its movers have begun.
fn start_width(p: &Patch) -> f32 {
    width(through(p.pw), match p.pw_by { Mover::Lfo => PWM_LFO, Mover::Manual => PWM_MANUAL, Mover::Env => 0.0 })
}

impl Engine for Poly {
    type Patch = Both;

    fn new(sr: f32) -> Self {
        let filter = JetFilter::new(2.0 * sr as f64);
        Self {
            sr,
            keys: Keys::new(),
            voices: std::array::from_fn(Voice::new),
            filters: [filter.clone(), filter],
            boards: boards(sr),
            pace: Pace::default(),
            noise: Noise::new(0x2545_f491),
            pink: Pink::default(),
            bend: 0.0,
            wheel: 0.0,
            hand: 0.0,
            common: Smooth::new(sr),
            dec: Default::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Both) {
        self.keys.on(note, velocity, &p.buttons);
        self.attend(p);
    }
    fn note_off(&mut self, note: u8, p: &Both) {
        self.keys.off(note, &p.buttons);
        self.attend(p);
    }
    fn pedal(&mut self, on: bool, p: &Both) {
        self.keys.pedal(on, &p.buttons);
        self.attend(p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.keys.all_off();
        for v in &mut self.voices {
            v.gate = false;
            v.env.iter_mut().for_each(Env::release);
        }
    }
    fn reset(&mut self) {
        self.keys.renew();
        self.voices = std::array::from_fn(Voice::new);
        self.filters.iter_mut().for_each(JetFilter::reset);
        (self.boards, self.pace) = (boards(self.sr), Pace::default());
        (self.noise, self.pink, self.hand) = (Noise::new(0x2545_f491), Pink::default(), 0.0);
        (self.common, self.dec) = (Smooth::new(self.sr), Default::default());
    }
    fn transport(&mut self, t: &synth_dsp::arp::Transport) {
        self.keys.follow(t);
    }
    fn light(&self) -> bool {
        self.boards[if self.keys.plays(LOWER) { LOWER } else { UPPER }].lfo.lit()
    }
    fn sounding(&self) -> u128 {
        self.keys.sounding()
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.keys.fresh)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        self.keys.slots.iter().find(|s| s.gate && s.key == key).map(|s| s.velocity)
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.active())
    }

    fn render(&mut self, p: &Both, left: &mut [f32], right: &mut [f32]) {
        self.keys.settle(&p.buttons);
        self.attend(p);
        let mut at = 0;
        while at < left.len() {
            let (due, run) = self.pace.next(left.len() - at);
            if due { self.slowly(p) }
            self.run(p, &mut left[at..at + run], &mut right[at..at + run]);
            at += run;
        }
    }
}

impl Poly {
    /// What is done every `Pace::EVERY` samples.
    fn slowly(&mut self, p: &Both) {
        let dt = Pace::EVERY as f32 / self.sr;
        let pressed = if p.hand_on { 1.0 } else { 0.0 };
        let rise = dt / rise_s(p.rise).max(0.005);
        self.hand = if pressed > self.hand { (self.hand + rise).min(pressed) } else { pressed };
        for (h, (b, q)) in self.boards.iter_mut().zip(&p.halves).enumerate() {
            b.rings = self.voices.iter().zip(&self.keys.slots).any(|(v, s)| s.half == h && v.active());
            b.phrase_s += dt;
            b.fade = swell(b.phrase_s, delay_s(q.lfo_delay));
        }
        for v in &mut self.voices {
            // slow wander, about a second long, spread 1
            for d in &mut v.drift { *d += (6.0 * dt).sqrt() * v.noise.next() - *d * dt }
        }
    }

    fn run(&mut self, p: &Both, left: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let on = |b: bool, x: f32| if b { x } else { 0.0 };
        let hand = self.hand.max(self.wheel);
        let goals = [0, 1].map(|h| {
            let q = &p.halves[h];
            let [reach_1, reach_2] = [q.vco_mod != Reach::Two, q.vco_mod != Reach::One];
            let (lfo, env) = (vco_lfo(q.vco_lfo), vco_env(q.vco_env));
            let bend = BEND_VCO * p.bend[0] * self.bend;
            let [one, two] = mix(q.mix);
            [
                on(reach_1, lfo), on(reach_2, lfo), on(reach_1, env), on(reach_2, env),
                on(p.hands[0], HAND_VCO * p.hand[0] * hand), on(p.hands[1], HAND_VCF * p.hand[1] * hand),
                on(p.bends[0], bend) + 0.01 * p.tune.0, on(p.bends[1], bend) + 0.01 * (p.tune.0 + q.fine.0),
                through(q.cross), through(q.pw), one, two, q.hpf,
                cutoff(q.cutoff) + on(p.bends[2], BEND_VCF * p.bend[1] * self.bend), RESONANCE * through(q.resonance),
                VCF_ENV * through(q.env_amt), VCF_LFO * through(q.vcf_lfo), FOLLOW * through(q.follow), on(q.four_pole, 1.0),
                through(q.level), TREMOLO[q.tremolo.min(3)],
            ]
        });
        let rates = [0, 1].map(|h| lfo_hz(p.halves[h].lfo_rate));
        let [lower, upper] = balance(p.balance);
        let common = [p.volume * p.volume, on(p.apart, 1.0), lower, upper];
        let fading = 1.0 - (-1.0 / (0.004 * sr)).exp();
        let arp_step = arp_hz(p.arp_rate) / sr;
        let glide = 12.0 / (glide_s(p.glide).max(1e-4) * sr) as f64;

        // a half that no key can play goes on for as long as its last notes ring
        let plays = [0, 1].map(|h| self.keys.plays(h) || self.boards[h].rings);
        for (b, plays) in self.boards.iter_mut().zip(plays) {
            // what its sliders did meanwhile is not to be heard
            if plays && !b.awake { b.smooth = Smooth::new(sr) }
            b.awake = plays;
        }

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            self.keys.tick(arp_step, sr);
            if self.keys.slots.iter().any(|s| s.struck) { self.attend(p) }

            let [volume, apart, lower, upper] = self.common.next(&common);
            let white = [self.noise.next(), self.noise.next()];
            let pink = white.map(|w| self.pink.next(w));
            let mut now = [Now::default(); 2];
            for h in (0..2).filter(|h| plays[*h]) {
                let (q, b) = (&p.halves[h], &mut self.boards[h]);
                let [
                    lfo_1, lfo_2, env_1, env_2, hand_vco, hand_vcf, pitch_1, pitch_2, cross, pw, one, two, hpf, cutoff, back, env_amt, vcf_lfo, follow,
                    four_pole, level, tremolo,
                ] = b.smooth.next(&goals[h]);
                let wave = b.lfo.next(rates[h], q.lfo_shape, sr).0;
                b.faded += (b.fade - b.faded) * fading;
                let lfo = wave * b.faded;
                now[h] = Now {
                    lfo,
                    pitch: [
                        q.range[0] + pitch_1 + lfo * lfo_1 + wave * hand_vco,
                        q.range[1] + on(q.low, LOW) + pitch_2 + lfo * lfo_2 + wave * hand_vco,
                    ],
                    env_pitch: [env_1, env_2],
                    cross,
                    pw,
                    mix: [one, two],
                    hpf: high_hz(hpf),
                    cutoff: cutoff + lfo * vcf_lfo + wave * hand_vcf,
                    back,
                    env_amt,
                    follow,
                    four_pole,
                    gain: level * (1.0 - tremolo * b.faded * (0.5 - 0.5 * wave)),
                };
            }

            // what goes into the filters, twice for each of the host's samples, and how loud each comes out
            let mut volts = [[0.0f32; VOICES]; 2];
            let mut out = [[0.0f32; VOICES]; 2];
            // how much of each goes left and right
            let mut pan = [[1.0f32; VOICES]; 2];
            let mut busy = [false; 2];
            for (i, (v, s)) in self.voices.iter_mut().zip(&self.keys.slots).enumerate() {
                let Slot { half, key, alone, .. } = *s;
                let glides = match p.glides { Glide::All => true, Glide::Off => false, Glide::Upper => alone || half == UPPER };
                let to = key as f64;
                v.note = if glides { v.note + (to - v.note).clamp(-glide, glide) } else { to };
                if !v.active() { continue }
                busy[i / LANES] = true;
                let (q, n) = (&p.halves[half], &now[half]);
                let times = [0, 1].map(|e| {
                    let t = if q.env_follow[e] { 1.0 / speed(key as f32) } else { 1.0 };
                    let a = &q.env[e];
                    Adsr { attack_s: a.attack_s * t, decay_s: a.decay_s * t, sustain: a.sustain, release_s: a.release_s * t }
                });
                let one = v.env[0].next(&times[0], sr);
                let two = v.env[1].next(&times[1], sr);
                if !v.gate && two < OVER {
                    v.env = [(); 2].map(|_| Env::with_target(ATTACK_TARGET));
                    continue;
                }
                let one = if q.inverted { -one } else { one };
                let note = v.note as f32;
                let step = [0, 1].map(|o| note_hz(note + n.pitch[o] + n.env_pitch[o] * one + 0.01 * (SPREAD[i][o] + WANDER * v.drift[o])) / sr2);
                let w = width(n.pw, match q.pw_by {
                    Mover::Lfo => PWM_LFO * (1.0 + n.lfo),
                    Mover::Manual => PWM_MANUAL,
                    Mover::Env => PWM_ENV * one,
                });
                let first_width = if q.wave == Wave::Pulse { w } else { 0.5 };
                for k in 0..2 {
                    let moved = if n.cross > 1e-4 { step[0] * cross(n.cross, v.second).exp2() } else { step[0] };
                    let a = v.osc[0].next(moved, first_width, None);
                    let b = v.osc[1].next(step[1], w, if q.sync { a.wrap } else { None });
                    v.second = second_volts(q.second, &b, w, if q.low { pink[k] } else { white[k] });
                    volts[k][i] = n.mix[0] * mixer(first_volts(q.wave, &a, first_width)) + n.mix[1] * mixer(v.second) - v.rest;
                }
                let e = if q.env_two { two } else { one };
                let hard = if p.vel_filter { 0.15 + 0.85 * s.velocity } else { 1.0 };
                let oct = n.cutoff + hard * n.env_amt * vcf_env(e) + n.follow * follow((note - 60.0) / 12.0);
                let hz = LOWEST_HZ * oct.clamp(-3.0, 10.0).exp2();
                self.filters[i / LANES].set(i % LANES, volts[0][i] as f64, n.hpf as f64, hz as f64, n.back as f64);
                let hard = if p.vel_level { 0.1 + 0.9 * s.velocity * s.velocity } else { 1.0 };
                let gain = n.gain * hard * loudness(two) * if alone { 1.0 } else { [lower, upper][half] };
                if !alone { pan[1 - half][i] = 1.0 - apart }
                out[0][i] = gain * (1.0 - n.four_pole);
                out[1][i] = gain * n.four_pole;
            }

            let mut sum = [[0.0f32; 2]; 2];
            for (b, filter) in self.filters.iter_mut().enumerate() {
                if !busy[b] { continue }
                for k in 0..2 {
                    if k == 1 { for lane in 0..LANES { filter.circuit.input(0, lane, volts[1][b * LANES + lane] as f64) } }
                    let [two, four] = filter.process();
                    for lane in 0..LANES {
                        let i = b * LANES + lane;
                        if out[0][i] + out[1][i] <= 0.0 { continue }
                        let x = out[0][i] * amplifier(two[lane] as f32) + out[1][i] * amplifier(four[lane] as f32);
                        for side in 0..2 { sum[side][k] += pan[side][i] * x }
                    }
                }
            }
            let [x, y] = [0, 1].map(|side| OUTPUT * volume * self.dec[side].process(sum[side][0], sum[side][1]));
            (*l, *r) = (x, y);
        }
    }
}

const _: () = assert!(VOLTS == 5.0);

#[cfg(test)]
mod tests;
