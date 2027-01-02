//! Quad-R78's sound. Four voices, each with one oscillator, a sub-oscillator, a high-pass and a four-pole low-pass filter and two
//! envelopes; one LFO and one trigger clock for all of them; then the level control, which can be overdriven, and an ensemble.
//! notes/findings.md says where the ranges come from.

use synth_dsp::{
    Noise, Smooth,
    around::Pace,
    arp::{Climb, Clock, OctaveArp, Transport},
    chorus::{Chorus, Sweep},
    env::{Adsr, Env},
    filter::{MAX_FEEDBACK, OtaLadder},
    highpass::HighPass,
    lfo::{Lfo, LfoShape, swell},
    note_hz, overload,
    notes::{Assign, Assigner, Changes},
    osc::{Osc, Sub},
    oversample::Decimate2,
    sample_hold::SampleHold,
};
use synth_dsp::unit::Cents;
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave { Off, Saw, Square, Pulse }
/// What the bender does to a block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lever { Lfo, Off, Bend }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Arp(Climb), Keys(Assign) }

/// Everything the panel sets. Sliders and knobs are 0..1, as on the panel; the laws below turn them into units.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub volume: f32,
    /// The song's clock: beats between its ticks.
    pub ext_step: f64,
    pub trig_rate: f32,
    /// These follow the song's clock instead of the trigger.
    pub arp_ext: bool,
    pub sh_ext: bool,
    pub sh_depth: f32,
    pub lfo_delay: f32,
    /// -1..1.
    pub lfo_bend: f32,
    pub lfo_wide: bool,
    pub lfo_shape: LfoShape,
    pub lfo_rate: f32,
    /// Octaves from 8'.
    pub range: f32,
    pub sub: bool,
    pub vco_lfo: f32,
    /// The LFO moves the width.
    pub pw_mod: bool,
    /// Position 1 to 4, wide to narrow.
    pub pw: usize,
    pub wave: Wave,
    pub noise: bool,
    pub hpf: f32,
    pub cutoff: f32,
    pub resonance: f32,
    /// Octaves an octave.
    pub follow: f32,
    pub vcf_lfo: f32,
    pub env_amt: f32,
    pub invert: bool,
    pub vcf: Adsr,
    pub vca: Adsr,
    pub level: f32,
    pub bend_sens: f32,
    pub lfo_mod: f32,
    pub bend_vco: Lever,
    pub bend_vcf: Lever,
    pub bend_vca: Lever,
    pub porta: f32,
    pub porta_on: bool,
    pub down: bool,
    pub tune: Cents,
    pub ensemble: bool,
    pub mode: Mode,
    pub hold: bool,
}

// What the sliders mean. `v` is 0..1.
pub fn trigger_hz(v: f32) -> f32 { 25f32.powf(v) }
pub fn lfo_hz(v: f32) -> f32 { 0.066 * 1209f32.powf(v) }
/// Seconds until the LFO is half way in.
pub fn delay_s(v: f32) -> f32 { 10.0 * v * v }
pub fn hpf_hz(v: f32) -> f32 { 40.0 * 125f32.powf(v) }
pub fn cutoff_hz(v: f32) -> f32 { 880.0 * (CUTOFF_OCTAVES * (v - 0.5)).exp2() }
pub fn attack_s(v: f32) -> f32 { 0.0006 * 5000f32.powf(v) }
/// Decay and release, to within 1 %.
pub fn fall_s(v: f32) -> f32 { 0.014 * (8.0f32 / 0.014).powf(v) }
/// Seconds an octave.
pub fn glide_s(v: f32) -> f32 { v * v }

/// The LFO's depth controls are exponential: semitones each way for a slider, off at 0. The oscillator's levels out.
fn vco_lfo(v: f32) -> f32 {
    40.0 * (0.78 * ((7.65 * (v - 0.5)).exp() - (-3.825f32).exp()) / 40.0).tanh()
}
/// The filter's resonance, as `OtaLadder` counts it: it rings at `RINGS_AT`, and from there a little harder up to the block's most.
fn ringing(v: f32) -> f32 {
    let at = 4.0 / MAX_FEEDBACK;
    if v < RINGS_AT { at * v / RINGS_AT } else { at + (1.0 - at) * (v - RINGS_AT) / (1.0 - RINGS_AT) }
}
fn vcf_lfo(v: f32) -> f32 {
    0.6 * ((7.4 * (v - 0.5)).exp() - (-3.7f32).exp())
}

const VOICES: usize = 4;
const CUTOFF_OCTAVES: f32 = 10.6;
/// Ringing hard at this cutoff, our filter sounds 880 Hz, which is how the original is adjusted.
const VCF_HZ: f32 = 880.0;
/// The filter's envelope, sample-and-hold and bender at full, in octaves.
const VCF_ENV: f32 = 9.0;
const VCF_SH: f32 = 2.0;
const VCF_BEND: f32 = 2.0;
/// The oscillator's, in semitones, and the amplifier's, in decibels.
const VCO_BEND: f32 = 12.0;
const VCA_BEND: f32 = 12.0;
/// Octaves the LFO's rate bends each way.
const LFO_WIDE: f32 = 3.3;
const LFO_NORMAL: f32 = 0.25;
/// The filter oscillates on its own from here on the slider.
const RINGS_AT: f32 = 0.75;
/// The key from which the filter follows the keyboard: the lowest.
const LOWEST: f32 = 48.0;
/// The highest: the arpeggiator climbs no further.
const HIGHEST: u8 = 96;
const ARP_OCTAVES: usize = 4;
/// Cents the four oscillators are apart when all are in tune, as far as a real one's are.
const SPREAD: [f32; VOICES] = [-3.1, 1.4, -1.4, 3.1];
/// Pulse widths at positions 1 to 4.
const WIDTHS: [f32; 4] = [0.5, 0.4, 0.2, 0.1];
/// Levels of the sources, the saw at 1.
const PULSE: f32 = 0.8;
const SUB: f32 = 0.8;
const NOISE: f32 = 0.5;
/// Into the low-pass filter.
const DRIVE: f32 = 0.4;
/// The attack's curve: a capacitor charging towards 15 V that stops at 10 V.
const ATTACK_TARGET: f32 = 1.5;
/// Level of the ensemble's delayed sound with the dry at 1.
const WET: f32 = 0.9;
/// Into the overload, which starts at about 1, and after it.
const LEVEL: f32 = 1.6;
const OUTPUT: f32 = 1.7;

struct Voice {
    osc: Osc,
    high: HighPass,
    filter: OtaLadder,
    vcf: Env,
    vca: Env,
    /// Where the glide is, and where it goes. A slow glide's steps are too small to add up in single precision.
    note: f64,
    key: u8,
    gate: bool,
    /// Its filter's own trace. With one for all voices, their filters would ring in step.
    trace: Noise,
}

impl Voice {
    fn new(i: usize) -> Self {
        Self {
            osc: Osc::at_phase(0.618 * i as f32 % 1.0),
            high: HighPass::default(),
            filter: OtaLadder::new(0.0),
            vcf: Env::with_target(ATTACK_TARGET),
            vca: Env::with_target(ATTACK_TARGET),
            note: 60.0,
            key: 60,
            gate: false,
            trace: Noise::new(0x51ed_270b_u32.wrapping_mul(2 * i as u32 + 3)),
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.vcf.release();
        self.vca.release();
    }
}

pub struct Poly {
    sr: f32,
    voices: [Voice; VOICES],
    assign: Assigner,
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    arp: OctaveArp,
    /// The arpeggio's note.
    step: Option<u8>,
    mode: Mode,
    pedal: bool,
    /// By the pedal or the button.
    holding: bool,
    lfo: Lfo,
    /// Since the first key of a phrase went down.
    phrase_s: f32,
    trigger: f32,
    clock: Clock,
    noise: Noise,
    sh: SampleHold,
    bend: f32,
    wheel: f32,
    smooth: Smooth<23>,
    dec: Decimate2,
    chorus: Chorus,
    /// Since the last voice stopped, which the ensemble outlasts.
    idle_s: f32,
    pace: Pace,
}

fn arpeggio(m: Mode) -> Option<Climb> {
    match m { Mode::Arp(c) => Some(c), Mode::Keys(_) => None }
}

impl Poly {
    fn apply(&mut self, c: Changes, p: &Patch) {
        if c.start != 0 && self.voices.iter().all(|v| !v.gate) { self.phrase_s = 0.0 }
        for (i, v) in self.voices.iter_mut().enumerate() {
            let is = |bits: u32| bits >> i & 1 == 1;
            if is(c.stop) { v.release() }
            if is(c.start | c.moved) {
                (v.key, v.gate) = (self.assign.note(i), true);
                if !p.porta_on { v.note = v.key as f64 }
            }
            if is(c.start) {
                // an envelope left part of the way does not start the next note there
                if !v.vca.active() { v.vcf = Env::with_target(ATTACK_TARGET) }
                v.vcf.trigger();
                v.vca.trigger();
            }
        }
    }
    /// Takes up a change of the mode and hold buttons, and of the pedal.
    fn settle(&mut self, p: &Patch) {
        let hold = self.pedal || p.hold;
        if hold != self.holding {
            self.holding = hold;
            self.arp.hold(hold);
            if arpeggio(self.mode).is_none() {
                let c = self.assign.pedal(hold);
                self.apply(c, p);
            } else if self.arp.is_empty() {
                self.stop_step(p);
            }
        }
        if p.mode != self.mode {
            let was = std::mem::replace(&mut self.mode, p.mode);
            let how = match p.mode {
                Mode::Keys(how) => how,
                // an arpeggio takes the voices in turn, so that its notes ring on over each other
                Mode::Arp(_) if arpeggio(was).is_some() => return,
                Mode::Arp(_) => Assign::Rotate,
            };
            // the notes that are held go on in the new way
            let c = self.assign.switch(how);
            self.apply(c, p);
            self.step = None;
            self.assign.pedal(false);
            if arpeggio(p.mode).is_some() {
                self.start_arpeggio(p);
            } else {
                for (n, _) in self.arp.keys() {
                    let c = self.assign.on(n);
                    self.apply(c, p);
                }
                self.assign.pedal(self.holding);
                for (n, _) in self.arp.keys().filter(|k| !k.1) { self.assign.off(n); }
            }
        }
    }
    fn stop_step(&mut self, p: &Patch) {
        if let Some(n) = self.step.take() {
            let c = self.assign.off(n);
            self.apply(c, p);
        }
    }
    fn start_arpeggio(&mut self, p: &Patch) {
        self.trigger = 0.0;
        self.clock.restart(p.ext_step);
        if let Some(n) = arpeggio(p.mode).and_then(|c| self.arp.start(c)) { self.play_step(n, p) }
    }
    /// The arpeggio's next note; the last one ends where it begins.
    fn play_step(&mut self, n: u8, p: &Patch) {
        let mut c = self.step.replace(n).map(|n| self.assign.off(n)).unwrap_or_default();
        c.start = self.assign.on(n).start;
        self.apply(c, p);
        self.fresh_keys |= 1 << (n & 127);
    }
}

impl Engine for Poly {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            sr,
            voices: std::array::from_fn(Voice::new),
            assign: Assigner::new(VOICES, Assign::Rotate),
            fresh_keys: 0,
            arp: OctaveArp::new(ARP_OCTAVES, HIGHEST, 0x3c6e_f372),
            step: None,
            mode: Mode::Keys(Assign::Rotate),
            pedal: false,
            holding: false,
            lfo: Lfo::new(1),
            phrase_s: 0.0,
            trigger: 0.0,
            clock: Clock::default(),
            noise: Noise::new(0x2545_f491),
            sh: SampleHold::default(),
            bend: 0.0,
            wheel: 0.0,
            smooth: Smooth::new(sr),
            dec: Default::default(),
            chorus: Chorus::new(sr),
            idle_s: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, _velocity: f32, p: &Patch) {
        self.settle(p);
        let first = self.arp.on(note);
        if arpeggio(self.mode).is_none() {
            let c = self.assign.on(note);
            self.apply(c, p);
        } else if first {
            self.start_arpeggio(p);
        }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.settle(p);
        self.arp.off(note);
        if arpeggio(self.mode).is_none() {
            let c = self.assign.off(note);
            self.apply(c, p);
        } else if self.arp.is_empty() {
            self.stop_step(p);
        }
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
        self.arp.clear();
        self.step = None;
        self.voices.iter_mut().for_each(Voice::release);
    }
    fn reset(&mut self) {
        self.pace = Pace::default();
        self.voices = std::array::from_fn(Voice::new);
        (self.assign, self.mode) = (Assigner::new(VOICES, Assign::Rotate), Mode::Keys(Assign::Rotate));
        (self.arp, self.step, self.fresh_keys) = (OctaveArp::new(ARP_OCTAVES, HIGHEST, 0x3c6e_f372), None, 0);
        // where the pedal is, the next note finds out
        self.holding = false;
        (self.lfo, self.phrase_s, self.trigger, self.clock) = (Lfo::new(1), 0.0, 0.0, Clock::default());
        (self.noise, self.sh) = (Noise::new(0x2545_f491), SampleHold::default());
        (self.smooth, self.dec, self.idle_s) = (Smooth::new(self.sr), Default::default(), f32::MAX);
        self.chorus.renew();
    }
    fn transport(&mut self, t: &Transport) {
        self.clock.follow(t);
    }
    fn light(&self) -> bool {
        self.lfo.lit()
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn silent(&self) -> bool {
        self.idle_s > Chorus::TAIL_S
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Poly {
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let on = |b: bool, x: f32| if b { x } else { 0.0 };
        let dt = if due { Pace::EVERY as f32 / sr } else { 0.0 };

        // so that an envelope left part of the way is not there when it is wanted again
        if due { for v in &mut self.voices { if !v.vca.active() { v.vcf = Env::with_target(ATTACK_TARGET) } } }
        self.idle_s = if self.voices.iter().any(|v| v.vca.active()) { 0.0 } else { self.idle_s + dt };
        self.phrase_s += dt;

        // the lever, and the wheel in its place; the wheel gives vibrato if no block is switched to the LFO
        let blocks = [p.bend_vco, p.bend_vcf, p.bend_vca];
        let wheel_only = blocks.iter().all(|b| *b != Lever::Lfo);
        let by_hand = p.lfo_mod * self.wheel.max(self.bend.abs());
        let [vco_hand, vcf_hand, vca_hand] = blocks.map(|b| on(b == Lever::Lfo, by_hand));
        let vco_hand = if wheel_only { p.lfo_mod * self.wheel } else { vco_hand };
        let [vco_bend, vcf_bend, vca_bend] = blocks.map(|b| on(b == Lever::Bend, p.bend_sens * self.bend));

        let wait = delay_s(p.lfo_delay);
        let faded = swell(self.phrase_s, wait);
        // the delay holds back the slider's share, not the lever's; together they reach no further than the slider does
        let depth = |law: fn(f32) -> f32, v: f32, hand: f32| law(v) * faded + law((v + hand).min(1.0)) - law(v);
        let swing = 0.5 - WIDTHS[p.pw.clamp(1, 4) - 1];
        let goal = [
            on(p.wave == Wave::Saw, 1.0), on(matches!(p.wave, Wave::Square | Wave::Pulse), PULSE), on(p.sub, SUB), on(p.noise, NOISE),
            on(p.wave == Wave::Pulse && !p.pw_mod, swing), on(p.wave == Wave::Pulse && p.pw_mod, swing),
            p.hpf, CUTOFF_OCTAVES * (p.cutoff - 0.5), ringing(p.resonance), p.follow,
            p.env_amt * if p.invert { -VCF_ENV } else { VCF_ENV },
            depth(vco_lfo, p.vco_lfo, vco_hand), depth(vcf_lfo, p.vcf_lfo, vcf_hand) / 12.0, vca_hand,
            p.sh_depth * VCF_SH, vco_bend * VCO_BEND, vcf_bend * VCF_BEND, vca_bend,
            p.range * 12.0 + p.tune.0 * 0.01, on(p.ensemble, WET), p.level, p.volume * p.volume, on(p.down, -12.0),
        ];
        let lfo_rate = lfo_hz(p.lfo_rate) * (p.lfo_bend * if p.lfo_wide { LFO_WIDE } else { LFO_NORMAL }).exp2();
        let trigger_step = trigger_hz(p.trig_rate) / sr;
        let glide = 12.0 / (glide_s(p.porta).max(1e-4) * sr) as f64;

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let [
                saw, pulse, sub, noise, narrow, swing, hpf, cutoff, resonance, follow, env_amt, vco_lfo, vcf_lfo, vca_lfo,
                sh_depth, vco_bend, vcf_bend, vca_bend, tune, wet, level, volume, transpose,
            ] = self.smooth.next(&goal);

            // both clocks always run; a switch says which one each part hears
            self.trigger += trigger_step;
            let own = self.trigger >= 1.0;
            if own { self.trigger -= 1.0 }
            let song = self.clock.next(p.ext_step, sr);
            if if p.arp_ext { song } else { own } {
                if let Some(n) = arpeggio(self.mode).and_then(|c| self.arp.next(c)) { self.play_step(n, p) }
            }
            // noise through a filter: near the middle more often than at the ends
            let soft = (self.noise.next() + self.noise.next() + self.noise.next()) / 3.0;
            let held = self.sh.next(soft, if p.sh_ext { song } else { own }, 0.0005, sr);

            let (wave, _) = self.lfo.next(lfo_rate, p.lfo_shape, sr);
            let pitch = tune + transpose + wave * vco_lfo + vco_bend;
            let common = cutoff + wave * vcf_lfo + held * sh_depth + vcf_bend;
            let width = 0.5 - narrow + swing * wave;
            let high_hz = hpf_hz(hpf);
            let gain = LEVEL * level * 10f32.powf(VCA_BEND / 20.0 * (vca_bend + wave * vca_lfo));
            let hiss = [(); 2].map(|_| noise * self.noise.next());

            let mut sum = [0.0f32; 2];
            for (v, spread) in self.voices.iter_mut().zip(SPREAD) {
                let to = v.key as f64;
                v.note = if p.porta_on { v.note + (to - v.note).clamp(-glide, glide) } else { to };
                if !v.vca.active() { continue }
                let env = v.vcf.next(&p.vcf, sr);
                let amp = v.vca.next(&p.vca, sr);
                let note = v.note as f32;
                let dt = note_hz(note + pitch + 0.01 * spread) / sr2;
                let oct = common + env_amt * env + follow * (note + transpose - LOWEST) / 12.0;
                let hz = VCF_HZ * oct.clamp(-7.0, 5.0).exp2();
                for (sum, hiss) in sum.iter_mut().zip(hiss) {
                    let o = v.osc.next(dt, width, Sub::Oct1);
                    let x = saw * o.saw + pulse * o.pulse + sub * o.sub + hiss + Noise::TRACE * v.trace.next();
                    *sum += v.filter.process(DRIVE * v.high.process(x, high_hz, sr2), hz, resonance, sr2) * amp;
                }
            }
            let [a, b] = sum.map(|x| overload(gain * x));
            let x = OUTPUT * self.dec.process(a, b);
            let (a, b) = self.chorus.delayed(x, x, p.ensemble.then_some(&Sweep::DEEP));
            (*l, *r) = (volume * (x + wet * a), volume * (x + wet * b));
        }
    }
}

#[cfg(test)]
mod tests;
