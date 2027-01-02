//! Mono-M70's sound: three oscillators, mixer with noise, transistor-ladder filter, and two contours. The third
//! oscillator, mixed with noise, is also the modulation source, and the wheel sets how much of it reaches the pitch and
//! the filter. notes/findings.md says which ranges are sourced and which are only plausible.

use synth_dsp::{
    Noise, Pink,
    around::{Coupling, Glide, Pace, Wander},
    env::{Adsr, Env},
    notes::NoteStack,
    oversample::Decimate2,
    smoothed,
    smoothed::Smoothed,
    unit::{Host, Hz, Octaves, Pitch, Rate, Secs, Semis},
    vco::{Shape, Vco},
};
use synth_parts::filter::MonoM70 as Ladder;
use synth_plugin::Engine;

/// Everything the panel sets, in plain units. Unlabelled amounts are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub tune: Semis,
    pub glide: Secs,
    /// Oscillator 3 at 0, noise at 1.
    pub mod_mix: f32,
    pub mod_osc: bool,
    pub mod_filter: bool,
    /// From 8'.
    pub octave: [Octaves; 3],
    pub shape: [Shape; 3],
    /// Oscillators 2 and 3, from the first: -7..7.
    pub freq: [Semis; 2],
    /// Oscillator 3 follows the keys, the pitch wheel and the modulation.
    pub three_follows: bool,
    /// The oscillators' levels; 0 when switched off.
    pub level: [f32; 3],
    pub noise: f32,
    pub pink: bool,
    /// The knob's travel.
    pub cutoff: f32,
    pub emphasis: f32,
    pub contour: f32,
    /// How far the cutoff follows the keys: 0, 1/3, 2/3 or 1.
    pub track: f32,
    pub filter_env: Adsr,
    pub amp_env: Adsr,
    pub volume: f32,
    pub a440: bool,
    pub drift: f32,
}

smoothed! {
    /// What goes to where the panel and the wheels have it sample by sample.
    struct Knobs {
        tune: Semis, bend: Semis, freq: [Semis; 2], level: [f32; 3], noise: f32, cutoff: f32, emphasis: f32, contour: f32, volume: f32, beep: f32,
        wheel: f32, mod_mix: f32, mod_osc: f32, mod_filter: f32,
    }
}

/// The LO range, from 8'.
pub const LO: Octaves = Octaves(-5.0);
/// How far the pitch wheel bends either way.
const BEND: Semis = Semis(7.0);
/// How far the modulation reaches either way with the wheel up.
const MOD_RANGE: Octaves = Octaves(1.25);
/// The filter's knob: 40 Hz to 20 kHz.
const CUTOFF: (Hz, Octaves) = (Hz(40.0), Octaves(8.966));
/// The filter's contour at full amount.
const CONTOUR: Octaves = Octaves(4.0);
/// Key at which following the keys changes nothing: the bottom F of the original's keyboard.
const TRACK_ZERO: Pitch = Pitch(29.0);
/// What an early retrigger adds to a contour's peak.
const BUILD_UP: f32 = 0.08;
/// A release with the decay switch off.
pub const SHORT_S: f32 = 0.012;

/// Oscillator 3 let go of the keyboard: its frequency knob then covers 10.6 octaves in each range, so that the six
/// ranges span 0.1 Hz to 20 kHz.
fn free_hz(octave: Octaves, freq: Semis) -> Hz {
    Hz(3.95).up(octave - LO + Octaves(freq.0 / 7.0 * 5.3))
}

pub struct Voice {
    rate: Rate<Host>,
    osc: [Vco; 3],
    /// What oscillator 3 put out last: it modulates the next sample, its own included.
    three: f32,
    wander: Wander<3>,
    noise: Noise,
    pink: Pink,
    red: f32,
    filter_env: Env,
    amp_env: Env,
    filter: Ladder,
    dec: Decimate2,
    notes: NoteStack,
    pitch: Glide,
    gate: bool,
    bend: f32,
    wheel: f32,
    reference: f32,
    beep: f32,
    knobs: Smoothed<Knobs>,
    coupling: Coupling,
    pace: Pace,
}

impl Voice {
    /// The contours start only when a key goes down with no other held.
    fn follow(&mut self) {
        match self.notes.current() {
            None => {
                self.gate = false;
                self.filter_env.release();
                self.amp_env.release();
            }
            Some(h) => {
                self.pitch.to(h.note);
                if !self.gate {
                    self.filter_env.trigger();
                    self.amp_env.trigger();
                }
                self.gate = true;
            }
        }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            rate: Rate::host(sr),
            osc: [0.13, 0.57, 0.81].map(Vco::at_phase),
            three: 0.0,
            wander: Wander::default(),
            noise: Noise::new(0x3c6e_f372),
            pink: Pink::default(),
            red: 0.0,
            filter_env: Env::building_up(BUILD_UP),
            amp_env: Env::building_up(BUILD_UP),
            filter: Ladder::default(),
            dec: Decimate2::default(),
            notes: NoteStack::lowest_first(),
            pitch: Glide::default(),
            gate: false,
            bend: 0.0,
            wheel: 0.0,
            reference: 0.0,
            beep: 0.0,
            knobs: Smoothed::new(sr),
            coupling: Coupling::default(),
        }
    }

    // the original's keys have no velocity
    fn note_on(&mut self, note: u8, velocity: f32, _: &Patch) {
        // a note the pedal holds is no key: the next one starts the contours
        self.gate &= self.notes.key_down();
        self.notes.on(note, velocity);
        self.follow();
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        self.notes.off(note);
        self.follow();
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        self.notes.pedal(on);
        self.follow();
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.notes.clear();
        self.follow();
    }
    fn reset(&mut self) {
        self.notes.clear();
        *self = Self { notes: self.notes.clone(), bend: self.bend, wheel: self.wheel, ..Self::new(self.rate.hz()) };
    }
    fn sounding(&self) -> u128 {
        if self.gate { 1 << self.pitch.key() } else { 0 }
    }
    fn silent(&self) -> bool {
        !self.amp_env.active() && self.beep < 1e-5
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(out.len()) { self.stretch(p, t.due, &mut out[t.at()], &mut right[t.at()]) }
    }
}

impl Voice {
    fn stretch(&mut self, p: &Patch, due: bool, out: &mut [f32], right: &mut [f32]) {
        let rate = self.rate;
        let on = |b: bool| b as u8 as f32;
        let goal = Knobs {
            tune: p.tune, bend: self.bend * BEND, freq: p.freq, level: p.level, noise: p.noise, cutoff: p.cutoff, emphasis: p.emphasis,
            contour: p.contour, volume: p.volume, beep: on(p.a440), wheel: self.wheel, mod_mix: p.mod_mix, mod_osc: on(p.mod_osc),
            mod_filter: on(p.mod_filter),
        };
        // four time constants take an octave to within a quarter of a semitone
        let glide = Glide::share(p.glide, 4.0, rate);
        let width = p.shape.map(Shape::width);
        // it grows to the original's 0.25 % at full drift
        if due { self.wander.step(rate.length(Pace::EVERY), &mut self.noise) }
        let wander = self.wander.0.map(|w| Semis(0.043) * p.drift * w);

        for o in out.iter_mut() {
            let k = self.knobs.next(&goal);
            let fe = self.filter_env.run(&p.filter_env, rate);
            let ae = self.amp_env.run(&p.amp_env, rate);
            let note = self.pitch.next(glide);

            // the noise switch also colours the modulation: pink with white, red with pink
            let white = [self.noise.next(), self.noise.next()];
            let pink = self.pink.next(0.5 * (white[0] + white[1])) * 2.0;
            self.red += (pink - self.red) * (std::f32::consts::TAU * 30.0 / rate.hz());
            let mod_noise = if p.pink { 3.0 * self.red } else { pink };

            let pitch = note + k.tune + k.bend;
            let hz = [
                (pitch + p.octave[0] + wander[0]).hz(),
                (pitch + p.octave[1] + k.freq[0] + wander[1]).hz(),
                if p.three_follows { (pitch + p.octave[2] + k.freq[1] + wander[2]).hz() } else { free_hz(p.octave[2], k.freq[1]).up(wander[2]) },
            ];
            // square law: slight vibrato is easy to find
            let depth = MOD_RANGE * k.wheel * k.wheel;
            let open = CUTOFF.1 * k.cutoff + Octaves::from(p.track * (note + k.bend - TRACK_ZERO)) + CONTOUR * k.contour * fe;

            let y = rate.twice(|fast, half| {
                let m = depth * (self.three * (1.0 - k.mod_mix) + mod_noise * k.mod_mix);
                let bent = if depth.0 * k.mod_osc > 1e-6 { (m * k.mod_osc).ratio() } else { 1.0 };
                let bent3 = if p.three_follows { bent } else { 1.0 };
                let one = self.osc[0].run(hz[0] * bent / fast, width[0], None);
                let two = self.osc[1].run(hz[1] * bent / fast, width[1], None);
                let three = self.osc[2].run(hz[2] * bent3 / fast, width[2], None);
                self.three = p.shape[2].modulation(&three);
                let mix = k.level[0] * p.shape[0].of(&one) + k.level[1] * p.shape[1].of(&two) + k.level[2] * p.shape[2].of(&three)
                    + k.noise * if p.pink { pink } else { white[half] } + Noise::TRACE * white[half];
                let cutoff = CUTOFF.0.up((open + m * k.mod_filter).clamp(Octaves(-3.0), Octaves(9.6)));
                self.filter.run(mix, cutoff, k.emphasis, fast) * ae
            });
            let x = self.coupling.next(self.dec.halve(y), rate);
            self.beep = k.beep;
            self.reference = (self.reference + 440.0 / rate.hz()).fract();
            let tone = 0.2 * k.beep * (std::f32::consts::TAU * self.reference).sin();
            *o = (1.9 * x + tone) * k.volume * k.volume;
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
