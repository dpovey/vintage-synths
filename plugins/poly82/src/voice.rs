//! Poly-82's sound. Six voices, each with one oscillator (saw, pulse, sub and noise at once), a four-pole filter and one
//! envelope; then, for all of them together, a high-pass filter, the level control and a stereo chorus.
//! notes/findings.md says where the ranges come from.

use synth_dsp::{
    Noise, Smooth,
    chorus::{Chorus, Sweep},
    env::{Adsr, Env},
    filter::OtaLadder,
    lfo::{Lfo, LfoShape},
    note_hz,
    notes::Allocator,
    osc::{Osc, Sub},
    oversample::Decimate2,
};
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pwm { Lfo, Manual, Env }

/// Everything the panel sets, in plain units. Unlabelled amounts are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub hold: bool,
    pub tune_cents: f32,
    /// How much velocity matters: to the filter's envelope, and to loudness.
    pub vel_vcf: f32,
    pub vel_vca: f32,
    pub lfo_hz: f32,
    pub lfo_delay: f32,
    /// The LFO fades in after a key; otherwise only the trigger button or the wheel brings it in.
    pub lfo_auto: bool,
    pub lfo_trig: bool,
    pub dco_lfo: f32,
    pub pwm: f32,
    pub pwm_mode: Pwm,
    pub pulse: bool,
    pub saw: bool,
    pub sub: bool,
    pub sub_level: f32,
    pub noise: f32,
    /// Position 0 to 3.
    pub hpf: usize,
    pub cutoff: f32,
    pub resonance: f32,
    pub invert: bool,
    pub env_amt: f32,
    pub vcf_lfo: f32,
    pub track: f32,
    /// The amplifier follows the key instead of the envelope.
    pub gate: bool,
    /// -5..5, as marked.
    pub level: f32,
    pub env: Adsr,
    pub chorus: Option<Sweep>,
    pub bend_dco: f32,
    pub bend_vcf: f32,
    pub octave: i32,
    pub volume: f32,
}

const VOICES: usize = 6;
/// The filter: 248 Hz at 3 on the slider with the keyboard control at 0, or at middle C with it at 10.
const VCF_HZ: f32 = 248.0;
const VCF_MARK: f32 = 3.0;
const VCF_OCTAVES_PER_MARK: f32 = 1.4;
/// Full travel of what moves the filter, in octaves.
const VCF_ENV: f32 = 11.1;
const VCF_LFO: f32 = 3.3;
const VCF_BEND: f32 = 4.0;
/// Corners of the high-pass filter. The first position is a direct path; 5 Hz stands for the coupling capacitors.
const HPF_HZ: [f32; 4] = [5.0, 235.0, 516.0, 1098.0];
/// The oscillators divide one clock by whole numbers. This is the one for A 440.
const A4_DIVISOR: f32 = 4305.0;
/// Full scale of the four sources, the pulse at 1.
const SAW: f32 = 1.06;
const SUB: f32 = 0.94;
/// Noise at 10, as RMS against the pulse's.
const NOISE: f32 = 0.4;
const NOISE_POLE_HZ: f32 = 4500.0;
/// The attack's curve: an RC charge that ends at 63 % of where it was going.
const ATTACK_TARGET: f32 = 1.58;

/// Seconds before the LFO fades in and seconds the fade takes, at 0, 2.5, 5, 7.5 and 10 on the slider.
const LFO_DELAY: [(f32, f32); 5] = [(0.0, 0.0), (0.064, 0.053), (0.85, 0.188), (1.2, 0.348), (2.786, 1.0)];

fn lfo_delay(v: f32) -> (f32, f32) {
    let x = v.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    let (a, b, t) = (LFO_DELAY[i], LFO_DELAY[i + 1], x - i as f32);
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// The pitch the clock divider really gives for a note.
fn dco_hz(note: f32) -> f32 {
    440.0 * A4_DIVISOR / (440.0 * A4_DIVISOR / note_hz(note)).round().max(1.0)
}

struct Voice {
    osc: Osc,
    filter: OtaLadder,
    env: Env,
    /// Follows the key, with its corners rounded.
    gate_level: f32,
    key: u8,
    velocity: f32,
    gate: bool,
}

impl Voice {
    fn new(i: usize) -> Self {
        Self {
            osc: Osc::at_phase(0.618 * i as f32 % 1.0),
            filter: OtaLadder::new(0.0),
            env: Env::with_target(ATTACK_TARGET),
            gate_level: 0.0,
            key: 60,
            velocity: 1.0,
            gate: false,
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.env.release();
    }
    fn active(&self, gate_mode: bool) -> bool {
        self.gate || self.gate_level > 1e-4 || (!gate_mode && self.env.active())
    }
}

pub struct Poly {
    sr: f32,
    voices: [Voice; VOICES],
    alloc: Allocator,
    pedal: bool,
    lfo: Lfo,
    /// Since the first key of a phrase went down.
    phrase_s: f32,
    noise: Noise,
    noise_z: f32,
    noise_k: f32,
    noise_gain: f32,
    bend: f32,
    wheel: f32,
    smooth: Smooth<18>,
    dec: Decimate2,
    low: f32,
    chorus: Chorus,
    /// Since the last voice stopped, which the chorus outlasts.
    idle_s: f32,
}

impl Poly {
    fn release(&mut self, voices: u32) {
        (0..VOICES).filter(|i| voices >> i & 1 == 1).for_each(|i| self.voices[i].release());
    }
    /// The hold button is a second pedal.
    fn follow_hold(&mut self, p: &Patch) {
        let on = self.pedal || p.hold;
        if on != self.alloc.pedal_down() {
            let gone = self.alloc.pedal(on);
            self.release(gone);
        }
    }
}

impl Engine for Poly {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let noise_k = 1.0 - (-std::f32::consts::TAU * NOISE_POLE_HZ / (2.0 * sr)).exp();
        Self {
            sr,
            voices: std::array::from_fn(Voice::new),
            alloc: Allocator::new(VOICES),
            pedal: false,
            lfo: Lfo::new(1),
            phrase_s: 0.0,
            noise: Noise::new(0x2545_f491),
            noise_z: 0.0,
            noise_k,
            // white noise has a variance of 1/3, of which the pole passes k / (2 - k)
            noise_gain: NOISE / (noise_k / (2.0 - noise_k) / 3.0).sqrt(),
            bend: 0.0,
            wheel: 0.0,
            smooth: Smooth::new(sr),
            dec: Default::default(),
            low: 0.0,
            chorus: Chorus::new(sr),
            idle_s: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.follow_hold(p);
        if self.voices.iter().all(|v| !v.gate) { self.phrase_s = 0.0 }
        let v = &mut self.voices[self.alloc.on(note)];
        (v.key, v.velocity, v.gate) = (note, velocity, true);
        v.env.trigger();
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.follow_hold(p);
        let gone = self.alloc.off(note);
        self.release(gone);
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.pedal = on;
        self.follow_hold(p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.alloc.clear();
        self.voices.iter_mut().for_each(Voice::release);
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.idle_s > Chorus::TAIL_S
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.follow_hold(p);
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let on = |b: bool| b as u8 as f32;
        let dt = left.len() as f32 / sr;

        let mut busy = 0u32;
        // pitch, filter tracking and velocity hold for this whole run
        let fixed: [(f32, f32, f32, f32); VOICES] = std::array::from_fn(|i| {
            let v = &mut self.voices[i];
            if v.active(p.gate) { busy |= 1 << i } else { v.env = Env::with_target(ATTACK_TARGET) }
            let note = v.key as f32 + 12.0 * p.octave as f32;
            (dco_hz(note) / sr2, (note - 60.0) / 12.0, 1.0 - p.vel_vcf * (1.0 - v.velocity), 1.0 - p.vel_vca * (1.0 - v.velocity * v.velocity))
        });
        self.idle_s = if busy != 0 { 0.0 } else { self.idle_s + dt };

        self.phrase_s += dt;
        let (wait, rise) = lfo_delay(p.lfo_delay);
        let goal = [
            p.pwm, on(p.pulse), on(p.saw) * SAW, on(p.sub) * p.sub_level * SUB, p.noise, p.cutoff, p.resonance,
            p.env_amt * if p.invert { -VCF_ENV } else { VCF_ENV },
            p.vcf_lfo * VCF_LFO, p.track,
            // up to 3 semitones; the slider is tapered, and 1 at its middle
            3.0 * p.dco_lfo.powf(1.6),
            // 2 dB for each mark
            10f32.powf(0.1 * p.level), p.volume * p.volume,
            // up to 7 semitones, 1.3 at the slider's middle
            self.bend * 7.0 * p.bend_dco.powf(2.4),
            self.bend * VCF_BEND * p.bend_vcf,
            if p.lfo_trig { 1.0 } else { self.wheel }, p.tune_cents * 0.01,
            if p.lfo_auto { ((self.phrase_s - wait) / rise.max(1e-3)).clamp(0.0, 1.0) } else { 0.0 },
        ];
        let gate_k = 1.0 - (-1.0 / (0.002 * sr)).exp();
        let g = (std::f32::consts::PI * HPF_HZ[p.hpf.min(3)] / sr).tan();
        let hpf_k = g / (1.0 + g);

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let [
                pwm, pulse, saw, sub, noise, cutoff, resonance, env_amt, vcf_lfo, track, dco_lfo, level, volume,
                bend_dco, bend_vcf, by_hand, tune, faded,
            ] = self.smooth.next(&goal);

            let (wave, _) = self.lfo.next(p.lfo_hz, LfoShape::Triangle, sr);
            let lfo = wave * faded.max(by_hand);
            let pitch = ((lfo * dco_lfo + bend_dco + tune) / 12.0).exp2();
            let common = VCF_OCTAVES_PER_MARK * (10.0 * cutoff - VCF_MARK) + lfo * vcf_lfo + bend_vcf;
            let hiss = [(); 2].map(|_| {
                self.noise_z += (self.noise.next() - self.noise_z) * self.noise_k;
                noise * self.noise_gain * self.noise_z
            });

            let mut sum = [0.0f32; 2];
            for (i, (v, f)) in self.voices.iter_mut().zip(&fixed).enumerate() {
                if busy >> i & 1 == 0 { continue }
                let env = v.env.next(&p.env, sr);
                v.gate_level += (on(v.gate) - v.gate_level) * gate_k;
                let amp = f.3 * if p.gate { v.gate_level } else { env };
                // the LFO reaches the width without its delay, and only narrows the pulse, as the envelope does
                let narrow = pwm * match p.pwm_mode { Pwm::Lfo => 0.5 + 0.5 * wave, Pwm::Manual => 1.0, Pwm::Env => env };
                let oct = common + track * f.1 + env_amt * f.2 * env;
                let hz = VCF_HZ * oct.clamp(-6.0, 8.0).exp2();
                for (sum, hiss) in sum.iter_mut().zip(hiss) {
                    let o = v.osc.next(f.0 * pitch, 0.5 - 0.45 * narrow, Sub::Oct1);
                    let x = pulse * o.pulse + saw * o.saw + sub * o.sub + hiss;
                    *sum += v.filter.process(0.4 * x, hz, resonance, sr2) * amp;
                }
            }
            let x = self.dec.process(sum[0], sum[1]);
            // one pole, by the trapezoidal rule: what is left after its low-pass
            let step = (x - self.low) * hpf_k;
            let high = x - self.low - step;
            self.low += 2.0 * step;
            let x = 0.45 * level * high;
            let (a, b) = self.chorus.process(x, x, p.chorus.as_ref());
            (*l, *r) = (volume * a, volume * b);
        }
    }
}

#[cfg(test)]
mod tests;
