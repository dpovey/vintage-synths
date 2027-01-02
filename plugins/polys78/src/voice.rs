//! Poly-S78's sound. Each voice: two oscillators (A can be hard-synced to B), mixer, four-pole filter, two envelopes, and
//! poly-mod, in which the filter envelope and oscillator B modulate A or the filter at audio rate. One LFO, pink
//! noise and the mod wheel are shared by all voices. notes/findings.md says which ranges come from the service manual.

use crate::Patch;
use synth_dsp::{
    Noise, Pink,
    around::{Coupling, Glide, Pace, Wander},
    env::{Adsr, Env},
    notes::{Allocator, NoteStack},
    oversample::Decimate2,
    smoothed,
    smoothed::Smoothed,
    unit::{Host, Hz, Octaves, Pair, Pitch, Rate, Semis},
    vco::Vco,
};
use synth_parts::filter::PolyS78 as Chip;
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track { Off, Half, Full }

/// How many voices play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Count { Five = 5, Ten = 10 }

smoothed! {
    /// What goes to where the panel and the wheels have it sample by sample.
    struct Knobs {
        a_width: f32, b_width: f32, b_fine: Semis, mix_a: f32, mix_b: f32, mix_noise: f32, cutoff: f32, resonance: f32, env_amt: f32, pm_env: f32,
        pm_b: f32, lfo_amt: f32, wheel_mix: f32, wheel: f32, bend: Semis, volume: f32,
    }
}

const VOICES: usize = 10;
/// The filter's cutoff with every control at zero. The service manual's filter trim sets 440 Hz at 2.000 V from the
/// cutoff knob plus the 3.75 V of the third A, at one volt an octave.
const CUTOFF_ZERO: Hz = Hz(8.18);
/// Key at which following the keys changes nothing.
const TRACK_ZERO: Pitch = Pitch(36.0);
const MIDDLE_C: Pitch = Pitch(60.0);
const FAST_RELEASE_S: f32 = 0.02;

/// How one voice differs from an ideal one, each -1..1 before the Vintage knob scales it.
#[derive(Clone, Copy)]
struct Quirks {
    a: f32,
    b: f32,
    cutoff: f32,
    filter_env: f32,
    amp_env: f32,
    width: f32,
    level: f32,
}

struct Voice {
    a: Vco,
    b: Vco,
    filter: Chip,
    filter_env: Env,
    amp_env: Env,
    pitch: Glide,
    key: u8,
    velocity: f32,
    gate: bool,
    quirks: Quirks,
    wander: Wander<2>,
    noise: Noise,
}

/// Oscillator B in Lo Freq: 0.1 to 40 Hz over the knob's -24..24, at middle C when it follows the keys.
/// `semis` is everything else that moves its pitch.
#[inline]
fn low_hz(knob: Semis, semis: Semis) -> Hz {
    Hz(2.0).up(knob * 4.32 * 0.5 + semis)
}

/// Where voice `i` of `n` stands, -1..1: for detuning in order, and for panning so that neighbours in time land apart.
/// Both add up to zero over the voices.
fn places(i: usize, n: usize) -> (f32, f32) {
    // a voice left over from a larger count keeps the place it had
    let n = if i < n { n } else { VOICES };
    let at = |k: usize| 2.0 * k as f32 / (n - 1) as f32 - 1.0;
    (at(i), at(i * if n == 5 { 2 } else { 3 } % n))
}

impl Voice {
    fn new(i: usize) -> Self {
        let mut n = Noise::new(0x51ed_270b_u32.wrapping_mul(2 * i as u32 + 3));
        for _ in 0..8 { n.next(); }
        let mut q = || n.next();
        let quirks = Quirks { a: q(), b: q(), cutoff: q(), filter_env: q(), amp_env: q(), width: q(), level: q() };
        let (pa, pb) = (0.5 + 0.49 * q(), 0.5 + 0.49 * q());
        Self {
            a: Vco::at_phase(pa),
            b: Vco::at_phase(pb),
            filter: Chip::default(),
            filter_env: Env::default(),
            amp_env: Env::default(),
            pitch: Glide::default(),
            key: 60,
            velocity: 1.0,
            gate: false,
            quirks,
            wander: Wander::default(),
            noise: n,
        }
    }
    fn start(&mut self, note: u8, velocity: f32, retrigger: bool) {
        self.pitch.to(note);
        self.key = note;
        self.gate = true;
        if retrigger {
            self.velocity = velocity;
            self.filter_env.trigger();
            self.amp_env.trigger();
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.filter_env.release();
        self.amp_env.release();
    }
}

pub struct Poly {
    rate: Rate<Host>,
    voices: [Voice; VOICES],
    alloc: Allocator,
    /// The keys, in unison mode.
    stack: NoteStack,
    unison: bool,
    count: Count,
    lfo: f32,
    noise: Noise,
    pink: Pink,
    bend: f32,
    wheel: f32,
    knobs: Smoothed<Knobs>,
    dec: [Decimate2; 2],
    coupling: [Coupling; 2],
    pace: Pace,
}

impl Poly {
    /// Changing how keys reach voices lets go of everything first.
    fn follow_mode(&mut self, p: &Patch) {
        if (p.unison, p.voices) != (self.unison, self.count) {
            self.all_off();
            (self.unison, self.count) = (p.unison, p.voices);
            let mut next = Allocator::new(self.count as usize);
            next.pedal(self.alloc.pedal_down());
            self.alloc = next;
        }
    }
    fn release(&mut self, voices: u32) {
        (0..VOICES).filter(|i| voices >> i & 1 == 1).for_each(|i| self.voices[i].release());
    }
    /// Sends every voice to the newest key still held, or lets go.
    fn unison_follow(&mut self) {
        let n = self.count as usize;
        match self.stack.current() {
            None => self.voices.iter_mut().for_each(Voice::release),
            Some(h) => for v in &mut self.voices[..n] {
                let legato = v.gate;
                v.start(h.note, h.velocity, !legato);
            },
        }
    }
}

impl Engine for Poly {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            rate: Rate::host(sr),
            voices: std::array::from_fn(Voice::new),
            alloc: Allocator::new(5),
            stack: NoteStack::default(),
            unison: false,
            count: Count::Five,
            lfo: 0.0,
            noise: Noise::new(0x2545_f491),
            pink: Pink::default(),
            bend: 0.0,
            wheel: 0.0,
            knobs: Smoothed::new(sr),
            dec: Default::default(),
            coupling: Default::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.follow_mode(p);
        if p.unison {
            self.stack.on(note, velocity);
            self.unison_follow();
            return;
        }
        let v = self.alloc.on(note);
        self.voices[v].start(note, velocity, true);
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.follow_mode(p);
        if p.unison {
            self.stack.off(note);
            self.unison_follow();
        } else {
            let gone = self.alloc.off(note);
            self.release(gone);
        }
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.follow_mode(p);
        self.stack.pedal(on);
        let gone = self.alloc.pedal(on);
        if p.unison { self.unison_follow() } else { self.release(gone) }
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.alloc.clear();
        self.stack.clear();
        self.voices.iter_mut().for_each(Voice::release);
    }
    fn reset(&mut self) {
        self.alloc.clear();
        self.stack.clear();
        *self = Self { alloc: self.alloc.clone(), stack: self.stack.clone(), unison: self.unison, count: self.count, bend: self.bend, wheel: self.wheel, ..Self::new(self.rate.hz()) };
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.amp_env.active())
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Poly {
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        self.follow_mode(p);
        let rate = self.rate;
        let n = self.count as usize;
        let goal = Knobs {
            a_width: p.a_width, b_width: p.b_width, b_fine: Semis(p.b_fine), mix_a: p.mix_a, mix_b: p.mix_b, mix_noise: p.mix_noise,
            cutoff: p.cutoff, resonance: p.resonance, env_amt: p.env_amt, pm_env: p.pm_env, pm_b: p.pm_b, lfo_amt: p.lfo_amt,
            wheel_mix: p.wheel_mix, wheel: self.wheel, bend: self.bend * p.bend_range, volume: p.volume,
        };
        let glide = Glide::share(p.glide, 4.6, rate);
        let on = |b: bool| b as u8 as f32;
        let track = match p.track { Track::Off => 0.0, Track::Half => 0.5, Track::Full => 1.0 };

        // what holds for this whole run, per voice
        struct Fixed { pan: [f32; 2], tune: [Semis; 2], cutoff: Octaves, width: f32, vel_filter: f32, fe: Adsr, ae: Adsr }
        let fixed: [Fixed; VOICES] = std::array::from_fn(|i| {
            let v = &mut self.voices[i];
            if due { v.wander.step(rate.length(Pace::EVERY), &mut v.noise) }
            let q = v.quirks;
            let (place, side) = places(i, n);
            let detune = if p.unison { 0.35 * p.detune * p.detune * place } else { 0.0 };
            let fit = |e: Adsr, k: f32| {
                let t = (0.5 * p.vintage * k).exp2();
                Adsr {
                    attack_s: e.attack_s * t,
                    decay_s: e.decay_s * t,
                    sustain: e.sustain,
                    release_s: if p.release_on { e.release_s * t } else { FAST_RELEASE_S },
                }
            };
            let angle = (side * p.spread + 1.0) * std::f32::consts::FRAC_PI_4;
            let vel = if p.vel_amp { 0.1 + 0.9 * v.velocity * v.velocity } else { 1.0 };
            let level = vel * (1.0 + 0.1 * p.vintage * q.level) * if p.unison { 1.6 / (n as f32).sqrt() } else { 1.0 };
            Fixed {
                pan: [angle.cos(), angle.sin()].map(|g| g * std::f32::consts::SQRT_2 * level),
                tune: [q.a, q.b].map(|q| Semis(0.14 * p.vintage * q + detune)),
                cutoff: Octaves(0.3 * p.vintage * q.cutoff),
                width: 0.03 * p.vintage * q.width,
                vel_filter: if p.vel_filter { 0.15 + 0.85 * v.velocity } else { 1.0 },
                fe: fit(p.filter_env(), q.filter_env),
                ae: fit(p.amp_env(), q.amp_env),
            }
        });

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let k = self.knobs.next(&goal);

            // The triangle swings both ways; saw and square only up, as the oscillator chip's outputs do.
            self.lfo += (p.lfo_rate / rate).0;
            self.lfo -= self.lfo.floor();
            let ph = self.lfo;
            let lfo = on(p.lfo_saw) * ph + on(p.lfo_square) * on(ph < 0.5)
                + on(p.lfo_tri) * (1.0 - 4.0 * ((ph + 0.75) % 1.0 - 0.5).abs());
            let pink = self.pink.next(self.noise.next());
            let depth = (k.lfo_amt + k.wheel).min(1.0);
            let common = depth * (lfo * (1.0 - k.wheel_mix) + pink * 2.0 * k.wheel_mix);
            // full depth is a fifth either way: the square law leaves room for slight vibrato
            let common_pitch = common * depth * Semis(7.0);
            let tune = Semis::from(p.tune) + k.bend;
            let white = [self.noise.next(), self.noise.next()];
            // square law: useful FM and sweeps both fit on the knob
            let (pm_env, pm_b) = (k.pm_env * k.pm_env, k.pm_b * k.pm_b);

            let mut sum = [Pair::default(); 2];
            for (v, f) in self.voices.iter_mut().zip(&fixed) {
                if !v.amp_env.active() { continue }
                let fe = v.filter_env.run(&f.fe, rate);
                let ae = v.amp_env.run(&f.ae, rate);
                let note = v.pitch.next(glide);

                let wander = v.wander.0.map(|w| Semis(0.03) * p.vintage * w);
                let a_hz = (note + p.a_freq + tune + f.tune[0] + wander[0] + on(p.wheel_a) * common_pitch).hz();
                let b_mod = tune + f.tune[1] + wander[1] + k.b_fine + on(p.wheel_b) * common_pitch;
                let key = if p.b_key { note } else { MIDDLE_C };
                let b_hz = if p.b_low { low_hz(p.b_freq, key - MIDDLE_C + b_mod) } else { (key + p.b_freq + b_mod).hz() };
                let wa = 0.5 + 0.48 * (2.0 * k.a_width - 1.0) + f.width + on(p.wheel_width_a) * common * 0.45;
                let wb = 0.5 + 0.48 * (2.0 * k.b_width - 1.0) + f.width + on(p.wheel_width_b) * common * 0.45;
                let open = k.cutoff * Octaves(10.0) + Octaves::from(track * (note - TRACK_ZERO + k.bend)) + k.env_amt * fe * f.vel_filter * Octaves(8.0)
                    + f.cutoff + on(p.wheel_filter) * common * Octaves(4.0);

                let y = rate.twice(|fast, half| {
                    let b = v.b.run(b_hz / fast, wb, None);
                    // saw and pulse swing 0..1 here, the triangle -1..1
                    let b_src = on(p.b_saw) * (0.5 + 0.5 * b.saw) + on(p.b_tri) * b.tri
                        + on(p.b_pulse) * (0.5 * b.pulse + wb.clamp(0.02, 0.98));
                    let pm = pm_env * fe + pm_b * b_src;
                    let a_step = if p.pm_freq { a_hz / fast * (pm * Octaves(5.0)).ratio() } else { a_hz / fast };
                    let wa = if p.pm_width { wa + 0.45 * pm } else { wa };
                    let a = v.a.run(a_step, wa, if p.sync { b.wrap } else { None });
                    let x = k.mix_a * (on(p.a_saw) * a.saw + on(p.a_pulse) * a.pulse)
                        + k.mix_b * (on(p.b_saw) * b.saw + on(p.b_tri) * b.tri + on(p.b_pulse) * b.pulse)
                        + k.mix_noise * white[half] + Noise::TRACE * v.noise.next();
                    let open = if p.pm_filter { open + pm * Octaves(5.0) } else { open };
                    v.filter.run(x, CUTOFF_ZERO.up(open.clamp(Octaves(-1.0), Octaves(12.0))), k.resonance, fast) * ae
                });
                for (sum, pan) in sum.iter_mut().zip(f.pan) { *sum += y * pan }
            }
            let gain = 1.1 * k.volume * k.volume;
            for (c, o) in [l, r].into_iter().enumerate() { *o = gain * self.coupling[c].next(self.dec[c].halve(sum[c]), rate) }
        }
    }
}

#[cfg(test)]
mod tests;
