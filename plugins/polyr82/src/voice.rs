//! Poly-R82's sound. Six voices, each with one oscillator (saw, pulse, sub and noise at once), a four-pole filter and one
//! envelope; then, for all of them together, a high-pass filter, the level control and a stereo chorus.
//! notes/findings.md says where the ranges come from.

use crate::Patch;
use synth_dsp::{
    Noise,
    around::Pace,
    chorus::{Chorus, Sweep},
    env::Env,
    filter::OtaLadder,
    lfo::{Lfo, LfoShape, stepped_delay},
    notes::Allocator,
    osc::{Osc, Sub, divided_hz},
    oversample::Decimate2,
    smoothed,
    smoothed::Smoothed,
    unit::{Cycles, Host, Hz, Octaves, Pair, Pitch, Rate, Semis, Twice},
};
use synth_plugin::Engine;

/// What brings the LFO in: a key, after the delay, or only the trigger button and the wheel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trig { Auto, Manual }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pwm { Lfo, Manual, Env }
/// Which way the envelope moves the filter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Swing { Normal, Inverted }
/// What the amplifier follows: the envelope, or the key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Amp { Env, Gate }

smoothed! {
    /// What goes to where the panel and the wheels have it sample by sample.
    struct Knobs {
        pwm: f32, pulse: f32, saw: f32, sub: f32, noise: f32, cutoff: f32, resonance: f32, env_amt: Octaves, vcf_lfo: Octaves, track: f32,
        dco_lfo: Semis, level: f32, volume: f32, bend_dco: Semis, bend_vcf: Octaves, by_hand: f32, tune: Semis, faded: f32,
    }
}

const VOICES: usize = 6;
/// The filter: 248 Hz at 3 on the slider with the keyboard control at 0, or at middle C with it at 10.
const VCF_HZ: Hz = Hz(248.0);
const VCF_MARK: f32 = 3.0;
const VCF_PER_MARK: Octaves = Octaves(1.4);
/// Full travel of what moves the filter.
const VCF_ENV: Octaves = Octaves(11.1);
const VCF_LFO: Octaves = Octaves(3.3);
const VCF_BEND: Octaves = Octaves(4.0);
const MIDDLE_C: Pitch = Pitch(60.0);
const TRANSPOSE: [Octaves; 3] = [Octaves(-1.0), Octaves(0.0), Octaves(1.0)];
const SWEEPS: [Option<Sweep>; 4] = [None, Some(Sweep::SLOW), Some(Sweep::FAST), Some(Sweep::SHIMMER)];
/// Corners of the high-pass filter. The first position is a direct path; 5 Hz stands for the coupling capacitors.
const HPF_HZ: [f32; 4] = [5.0, 235.0, 516.0, 1098.0];
/// Full scale of the four sources, the pulse at 1.
const SAW: f32 = 1.06;
const SUB: f32 = 0.94;
/// Noise at 10, as RMS against the pulse's.
const NOISE: f32 = 0.4;
const NOISE_POLE_HZ: f32 = 4500.0;
/// The attack's curve: an RC charge that ends at 63 % of where it was going.
const ATTACK_TARGET: f32 = 1.58;

struct Voice {
    osc: Osc,
    filter: OtaLadder,
    env: Env,
    /// Follows the key, with its corners rounded.
    gate_level: f32,
    key: u8,
    velocity: f32,
    gate: bool,
    /// Its filter's own trace. With one for all voices, their filters would ring in step.
    trace: Noise,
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
            trace: Noise::new(0x51ed_270b_u32.wrapping_mul(2 * i as u32 + 3)),
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.env.release();
    }
    fn active(&self, follows: Amp) -> bool {
        self.gate || self.gate_level > 1e-4 || (follows == Amp::Env && self.env.active())
    }
}

pub struct Poly {
    rate: Rate<Host>,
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
    knobs: Smoothed<Knobs>,
    dec: Decimate2,
    low: f32,
    chorus: Chorus,
    /// Since the last voice stopped, which the chorus outlasts.
    idle_s: f32,
    /// Bit n: voice n sounds.
    busy: u32,
    pace: Pace,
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
            pace: Pace::default(),
            rate: Rate::host(sr),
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
            knobs: Smoothed::new(sr),
            dec: Default::default(),
            low: 0.0,
            chorus: Chorus::new(sr),
            idle_s: f32::MAX,
            busy: 0,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.follow_hold(p);
        if self.voices.iter().all(|v| !v.gate) { self.phrase_s = 0.0 }
        let i = self.alloc.on(note);
        self.busy |= 1 << i;
        let v = &mut self.voices[i];
        // an envelope left part of the way does not start the next note there
        if !v.active(p.vca_mode) { v.env = Env::with_target(ATTACK_TARGET) }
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
    fn reset(&mut self) {
        self.pace = Pace::default();
        self.alloc.clear();
        self.voices = std::array::from_fn(Voice::new);
        (self.lfo, self.phrase_s, self.idle_s, self.busy) = (Lfo::new(1), 0.0, f32::MAX, 0);
        (self.noise, self.noise_z, self.low) = (Noise::new(0x2545_f491), 0.0, 0.0);
        (self.knobs, self.dec) = (Smoothed::new(self.rate.hz()), Default::default());
        self.chorus.renew();
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.idle_s > Chorus::TAIL_S
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.follow_hold(p);
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Poly {
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        let rate = self.rate;
        let on = |b: bool| b as u8 as f32;
        let run = if due { rate.length(Pace::EVERY).0 } else { 0.0 };

        // what holds for this whole run, per voice
        struct Fixed { step: Cycles<Twice>, track: Octaves, vel_filter: f32, vel_amp: f32 }
        // that a voice has ended is found out when it is time. With its VCA on GATE its envelope may still be on its way down, and would be heard again on ENV
        if due { for v in &mut self.voices { if !v.active(p.vca_mode) { v.env = Env::with_target(ATTACK_TARGET) } } }
        if due { self.busy = (0..VOICES).filter(|i| self.voices[*i].active(p.vca_mode)).fold(0, |b, i| b | 1 << i) }
        let busy = self.busy;
        let fixed: [Fixed; VOICES] = std::array::from_fn(|i| {
            let v = &self.voices[i];
            let note = Pitch(v.key as f32) + TRANSPOSE[p.octave.min(2)];
            Fixed {
                step: Hz(divided_hz(note.0)) / rate.doubled(),
                track: (note - MIDDLE_C).into(),
                vel_filter: 1.0 - p.vel_vcf * (1.0 - v.velocity),
                vel_amp: 1.0 - p.vel_vca * (1.0 - v.velocity * v.velocity),
            }
        });
        self.idle_s = if busy != 0 { 0.0 } else { self.idle_s + run };

        self.phrase_s += run;
        let (wait, rise) = stepped_delay(p.lfo_delay);
        let goal = Knobs {
            pwm: p.pwm, pulse: on(p.pulse), saw: on(p.saw) * SAW, sub: on(p.sub) * p.sub_level * SUB, noise: p.noise,
            cutoff: p.cutoff, resonance: p.resonance, vcf_lfo: p.vcf_lfo * VCF_LFO, track: p.track,
            env_amt: match p.env_dir { Swing::Normal => p.env_amt, Swing::Inverted => -p.env_amt } * VCF_ENV,
            // up to 3 semitones; the slider is tapered, and 1 at its middle
            dco_lfo: Semis(3.0) * p.dco_lfo.powf(1.6),
            // 2 dB for each mark
            level: 10f32.powf(0.1 * p.level), volume: p.volume * p.volume,
            // up to 7 semitones, 1.3 at the slider's middle
            bend_dco: self.bend * Semis(7.0) * p.bend_dco.powf(2.4),
            bend_vcf: self.bend * VCF_BEND * p.bend_vcf,
            by_hand: if p.lfo_trig { 1.0 } else { self.wheel }, tune: p.tune.into(),
            faded: match p.lfo_mode { Trig::Auto => ((self.phrase_s - wait) / rise.max(1e-3)).clamp(0.0, 1.0), Trig::Manual => 0.0 },
        };
        let gate_k = 1.0 - (-1.0 / (0.002 * rate.hz())).exp();
        let g = (std::f32::consts::PI * HPF_HZ[p.hpf.min(3)].min(0.45 * rate.hz()) / rate.hz()).tan();
        let hpf_k = g / (1.0 + g);
        let stages = p.env();
        let sweep = SWEEPS[p.chorus.min(3)].as_ref();

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let k = self.knobs.next(&goal);

            let (wave, _) = self.lfo.next(p.lfo_rate.0, LfoShape::Triangle, rate.hz());
            let lfo = wave * k.faded.max(k.by_hand);
            let pitch = Octaves::from(lfo * k.dco_lfo + k.bend_dco + k.tune).ratio();
            let common = VCF_PER_MARK * (10.0 * k.cutoff - VCF_MARK) + lfo * k.vcf_lfo + k.bend_vcf;
            let hiss = [(); 2].map(|_| {
                self.noise_z += (self.noise.next() - self.noise_z) * self.noise_k;
                k.noise * self.noise_gain * self.noise_z
            });

            let mut sum = Pair::default();
            for (i, (v, f)) in self.voices.iter_mut().zip(&fixed).enumerate() {
                if busy >> i & 1 == 0 { continue }
                let env = v.env.run(&stages, rate);
                v.gate_level += (on(v.gate) - v.gate_level) * gate_k;
                let amp = f.vel_amp * match p.vca_mode { Amp::Env => env, Amp::Gate => v.gate_level };
                // the LFO reaches the width without its delay, and only narrows the pulse, as the envelope does
                let narrow = k.pwm * match p.pwm_mode { Pwm::Lfo => 0.5 + 0.5 * wave, Pwm::Manual => 1.0, Pwm::Env => env };
                let open = common + k.track * f.track + k.env_amt * f.vel_filter * env;
                let hz = VCF_HZ.up(open.clamp(Octaves(-6.0), Octaves(8.0)));
                sum += rate.twice(|fast, half| {
                    let o = v.osc.next((f.step * pitch).0, 0.5 - 0.45 * narrow, Sub::Oct1);
                    let x = k.pulse * o.pulse + k.saw * o.saw + k.sub * o.sub + hiss[half] + Noise::TRACE * v.trace.next();
                    v.filter.process(0.4 * x, hz.0, k.resonance, fast.hz()) * amp
                });
            }
            let x = self.dec.halve(sum);
            // one pole, by the trapezoidal rule: what is left after its low-pass
            let step = (x - self.low) * hpf_k;
            let high = x - self.low - step;
            self.low += 2.0 * step;
            let x = 0.45 * k.level * high;
            let (a, b) = self.chorus.process(x, x, sweep);
            (*l, *r) = (k.volume * a, k.volume * b);
        }
    }
}

#[cfg(test)]
mod tests;
