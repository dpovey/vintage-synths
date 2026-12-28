//! Poly-78's sound. Each voice: two oscillators (A can be hard-synced to B), mixer, four-pole filter, two envelopes, and
//! poly-mod, in which the filter envelope and oscillator B modulate A or the filter at audio rate. One LFO, pink
//! noise and the mod wheel are shared by all voices. notes/findings.md says which ranges come from the service manual.

use synth_dsp::{
    Noise, Pink, Smooth,
    env::{Adsr, Env},
    filter::OtaLadder,
    note_hz,
    notes::{Allocator, NoteStack},
    oversample::Decimate2,
    vco::Vco,
};
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track { Off, Half, Full }

/// Everything the panel sets, in plain units. Unlabelled amounts are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// Semitones from concert pitch.
    pub a_freq: f32,
    pub a_saw: bool,
    pub a_pulse: bool,
    pub a_width: f32,
    pub sync: bool,
    pub b_freq: f32,
    /// Semitones, 0..1.
    pub b_fine: f32,
    pub b_saw: bool,
    pub b_tri: bool,
    pub b_pulse: bool,
    pub b_width: f32,
    pub b_low: bool,
    pub b_key: bool,
    pub mix_a: f32,
    pub mix_b: f32,
    pub mix_noise: f32,
    pub cutoff: f32,
    pub resonance: f32,
    pub env_amt: f32,
    pub track: Track,
    pub filter_env: Adsr,
    pub amp_env: Adsr,
    pub vel_filter: bool,
    pub vel_amp: bool,
    pub pm_env: f32,
    pub pm_b: f32,
    pub pm_freq: bool,
    pub pm_width: bool,
    pub pm_filter: bool,
    pub lfo_hz: f32,
    pub lfo_amt: f32,
    pub lfo_saw: bool,
    pub lfo_tri: bool,
    pub lfo_square: bool,
    /// LFO at 0, pink noise at 1.
    pub wheel_mix: f32,
    pub wheel_a: bool,
    pub wheel_b: bool,
    pub wheel_width_a: bool,
    pub wheel_width_b: bool,
    pub wheel_filter: bool,
    pub glide_s: f32,
    pub unison: bool,
    pub detune: f32,
    /// Off: both envelopes release fast, whatever their knobs say.
    pub release: bool,
    pub ten: bool,
    pub vintage: f32,
    pub spread: f32,
    pub tune_cents: f32,
    pub bend_range: f32,
    pub volume: f32,
}

const VOICES: usize = 10;
/// The filter's cutoff with every control at zero. The service manual's filter trim sets 440 Hz at 2.000 V from the
/// cutoff knob plus the 3.75 V of the third A, at one volt an octave.
const CUTOFF_ZERO: f32 = 8.18;
/// Resonance as the filter takes it at full travel. The manual has every filter oscillating between 7 and 9.5 on the
/// dial; this starts at 8.2.
const RESONANCE_TOP: f32 = 1.11;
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
    filter: OtaLadder,
    filter_env: Env,
    amp_env: Env,
    /// Pitch now, and where the glide is taking it.
    note: f32,
    target: f32,
    key: u8,
    velocity: f32,
    gate: bool,
    quirks: Quirks,
    drift: [f32; 2],
    noise: Noise,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
}

/// Oscillator B in Lo Freq: 0.1 to 40 Hz over the knob's -24..24, at middle C when it follows the keys.
/// `semis` is everything else that moves its pitch.
#[inline]
fn low_hz(knob: f32, semis: f32) -> f32 {
    2.0 * ((knob * 4.32 / 2.0 + semis) / 12.0).exp2()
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
            // the filter chip does not make up for the bass that resonance takes out
            filter: OtaLadder::new(0.0),
            filter_env: Env::default(),
            amp_env: Env::default(),
            note: 60.0,
            target: 60.0,
            key: 60,
            velocity: 1.0,
            gate: false,
            quirks,
            drift: [0.0; 2],
            noise: n,
            fresh: true,
        }
    }
    fn start(&mut self, note: u8, velocity: f32, retrigger: bool) {
        self.target = note as f32;
        if std::mem::take(&mut self.fresh) { self.note = self.target }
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
    sr: f32,
    voices: [Voice; VOICES],
    alloc: Allocator,
    /// The keys, in unison mode.
    stack: NoteStack,
    unison: bool,
    ten: bool,
    lfo: f32,
    noise: Noise,
    pink: Pink,
    bend: f32,
    wheel: f32,
    smooth: Smooth<16>,
    dec: [Decimate2; 2],
    dc: [(f32, f32); 2],
}

impl Poly {
    fn count(&self) -> usize {
        if self.ten { VOICES } else { 5 }
    }
    /// Changing how keys reach voices lets go of everything first.
    fn follow_mode(&mut self, p: &Patch) {
        if (p.unison, p.ten) != (self.unison, self.ten) {
            self.all_off();
            (self.unison, self.ten) = (p.unison, p.ten);
            let mut next = Allocator::new(self.count());
            next.pedal(self.alloc.pedal_down());
            self.alloc = next;
        }
    }
    fn release(&mut self, voices: u32) {
        (0..VOICES).filter(|i| voices >> i & 1 == 1).for_each(|i| self.voices[i].release());
    }
    /// Sends every voice to the newest key still held, or lets go.
    fn unison_follow(&mut self) {
        let n = self.count();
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
            sr,
            voices: std::array::from_fn(Voice::new),
            alloc: Allocator::new(5),
            stack: NoteStack::default(),
            unison: false,
            ten: false,
            lfo: 0.0,
            noise: Noise::new(0x2545_f491),
            pink: Pink::default(),
            bend: 0.0,
            wheel: 0.0,
            smooth: Smooth::new(sr),
            dec: Default::default(),
            dc: Default::default(),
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
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.amp_env.active())
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.follow_mode(p);
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let n = self.count();
        let goal = [
            p.a_width, p.b_width, p.mix_a, p.mix_b, p.mix_noise, p.cutoff, p.resonance, p.env_amt, p.pm_env, p.pm_b,
            p.lfo_amt, p.wheel_mix, p.volume, self.wheel, self.bend * p.bend_range, p.b_fine,
        ];
        let glide = if p.glide_s < 1e-3 { 1.0 } else { 1.0 - (-4.6 / (p.glide_s * sr)).exp() };
        let on = |b: bool| b as u8 as f32;
        let track = match p.track { Track::Off => 0.0, Track::Half => 0.5, Track::Full => 1.0 };

        // what holds for this whole run, per voice
        struct Fixed { pan: [f32; 2], tune: [f32; 2], cutoff: f32, width: f32, vel_filter: f32, fe: Adsr, ae: Adsr }
        let fixed: [Fixed; VOICES] = std::array::from_fn(|i| {
            let v = &mut self.voices[i];
            // slow wander on top of what is fixed for the voice: about a second long, spread 1, however long the run is
            let dt = left.len() as f32 / sr;
            for d in &mut v.drift {
                *d += (6.0 * dt).sqrt() * v.noise.next() - *d * dt;
            }
            let q = v.quirks;
            let (place, side) = places(i, n);
            let detune = if p.unison { 0.35 * p.detune * p.detune * place } else { 0.0 };
            let fit = |e: &Adsr, k: f32| {
                let t = (0.5 * p.vintage * k).exp2();
                Adsr {
                    attack_s: e.attack_s * t,
                    decay_s: e.decay_s * t,
                    sustain: e.sustain,
                    release_s: if p.release { e.release_s * t } else { FAST_RELEASE_S },
                }
            };
            let angle = (side * p.spread + 1.0) * std::f32::consts::FRAC_PI_4;
            let vel = if p.vel_amp { 0.1 + 0.9 * v.velocity * v.velocity } else { 1.0 };
            let level = vel * (1.0 + 0.1 * p.vintage * q.level) * if p.unison { 1.6 / (n as f32).sqrt() } else { 1.0 };
            Fixed {
                pan: [angle.cos(), angle.sin()].map(|g| g * std::f32::consts::SQRT_2 * level),
                tune: [q.a, q.b].map(|q| 0.14 * p.vintage * q + detune),
                cutoff: 0.3 * p.vintage * q.cutoff,
                width: 0.03 * p.vintage * q.width,
                vel_filter: if p.vel_filter { 0.15 + 0.85 * v.velocity } else { 1.0 },
                fe: fit(&p.filter_env, q.filter_env),
                ae: fit(&p.amp_env, q.amp_env),
            }
        });

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let [
                a_width, b_width, mix_a, mix_b, mix_noise, cutoff, resonance, env_amt, pm_env, pm_b,
                lfo_amt, wheel_mix, volume, wheel, bend, b_fine,
            ] = self.smooth.next(&goal);

            // The triangle swings both ways; saw and square only up, as the oscillator chip's outputs do.
            self.lfo += p.lfo_hz / sr;
            self.lfo -= self.lfo.floor();
            let ph = self.lfo;
            let lfo = on(p.lfo_saw) * ph + on(p.lfo_square) * on(ph < 0.5)
                + on(p.lfo_tri) * (1.0 - 4.0 * ((ph + 0.75) % 1.0 - 0.5).abs());
            let pink = self.pink.next(self.noise.next());
            let depth = (lfo_amt + wheel).min(1.0);
            let common = depth * (lfo * (1.0 - wheel_mix) + pink * 2.0 * wheel_mix);
            // full depth is a fifth either way: the square law leaves room for slight vibrato
            let common_pitch = common * depth * 7.0;
            let pitch = p.tune_cents * 0.01 + bend;
            let white = [self.noise.next(), self.noise.next()];
            // square law: useful FM and sweeps both fit on the knob
            let (pm_env, pm_b) = (pm_env * pm_env, pm_b * pm_b);

            let mut sum = [[0.0f32; 2]; 2];
            for (v, f) in self.voices.iter_mut().zip(&fixed) {
                if !v.amp_env.active() { continue }
                let fe = v.filter_env.next(&f.fe, sr);
                let ae = v.amp_env.next(&f.ae, sr);
                v.note += (v.target - v.note) * glide;

                let wander = 0.03 * p.vintage;
                let a_pitch = v.note + p.a_freq + pitch + f.tune[0] + wander * v.drift[0] + on(p.wheel_a) * common_pitch;
                let b_mod = pitch + f.tune[1] + wander * v.drift[1] + b_fine + on(p.wheel_b) * common_pitch;
                let key = if p.b_key { v.note } else { 60.0 };
                let b_hz = if p.b_low {
                    low_hz(p.b_freq, key - 60.0 + b_mod)
                } else {
                    note_hz(key + p.b_freq + b_mod)
                };
                let (a_dt, b_dt) = (note_hz(a_pitch) / sr2, b_hz / sr2);
                let wa = 0.5 + 0.48 * (2.0 * a_width - 1.0) + f.width + on(p.wheel_width_a) * common * 0.45;
                let wb = 0.5 + 0.48 * (2.0 * b_width - 1.0) + f.width + on(p.wheel_width_b) * common * 0.45;
                let oct = cutoff * 10.0 + track * (v.note - 36.0 + bend) / 12.0 + env_amt * fe * f.vel_filter * 8.0
                    + f.cutoff + on(p.wheel_filter) * common * 4.0;

                for k in 0..2 {
                    let b = v.b.next(b_dt, wb, None);
                    // saw and pulse swing 0..1 here, the triangle -1..1
                    let b_src = on(p.b_saw) * (0.5 + 0.5 * b.saw) + on(p.b_tri) * b.tri
                        + on(p.b_pulse) * (0.5 * b.pulse + wb.clamp(0.02, 0.98));
                    let pm = pm_env * fe + pm_b * b_src;
                    let a_dt = if p.pm_freq { a_dt * (pm * 5.0).exp2() } else { a_dt };
                    let wa = if p.pm_width { wa + 0.45 * pm } else { wa };
                    let a = v.a.next(a_dt, wa, if p.sync { b.wrap } else { None });
                    let x = mix_a * (on(p.a_saw) * a.saw + on(p.a_pulse) * a.pulse)
                        + mix_b * (on(p.b_saw) * b.saw + on(p.b_tri) * b.tri + on(p.b_pulse) * b.pulse)
                        + mix_noise * white[k];
                    let oct = if p.pm_filter { oct + pm * 5.0 } else { oct };
                    let fc = CUTOFF_ZERO * oct.clamp(-1.0, 12.0).exp2();
                    let y = v.filter.process(0.45 * x, fc, resonance * RESONANCE_TOP, sr2) * ae;
                    sum[0][k] += y * f.pan[0];
                    sum[1][k] += y * f.pan[1];
                }
            }
            let gain = 1.1 * volume * volume;
            for (c, o) in [l, r].into_iter().enumerate() {
                let x = self.dec[c].process(sum[c][0], sum[c][1]);
                // output coupling capacitor: 5 Hz high-pass
                let hp = x - self.dc[c].0 + (1.0 - std::f32::consts::TAU * 5.0 / sr) * self.dc[c].1;
                self.dc[c] = (x, hp);
                *o = gain * hp;
            }
        }
    }
}

#[cfg(test)]
mod tests;
