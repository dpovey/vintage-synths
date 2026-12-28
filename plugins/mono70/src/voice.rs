//! Mono-70's sound: three oscillators, mixer with noise, transistor-ladder filter, and two contours. The third
//! oscillator, mixed with noise, is also the modulation source, and the wheel sets how much of it reaches the pitch and
//! the filter. notes/findings.md says which ranges are sourced and which are only plausible.

use synth_dsp::{
    Noise, Pink, Smooth,
    env::{Adsr, Env},
    ladder::TransistorLadder,
    note_hz,
    notes::NoteStack,
    oversample::Decimate2,
    vco::{Vco, VcoOut},
};
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Triangle,
    /// Triangle and sawtooth mixed.
    Shark,
    /// Oscillator 3 has this in place of the shark's tooth.
    Fall,
    Saw,
    Square,
    Wide,
    Narrow,
}

impl Shape {
    /// The share of the cycle the pulse is high. The square's and the narrow one's are measured from an original.
    fn width(self) -> f32 {
        match self {
            Shape::Wide => 0.35,
            Shape::Narrow => 0.166,
            Shape::Square => 0.482,
            _ => 0.5,
        }
    }
    #[inline]
    fn of(self, o: &VcoOut) -> f32 {
        match self {
            // both measured from the same original: its triangle has a trace of saw
            Shape::Triangle => 0.973 * o.tri + 0.027 * o.saw,
            Shape::Shark => 0.83 * o.tri + 0.17 * o.saw,
            Shape::Fall => -o.saw,
            Shape::Saw => o.saw,
            Shape::Square | Shape::Wide | Shape::Narrow => o.pulse,
        }
    }
    /// The same shape as modulation, within -1 to 1. The triangle has no step and the square goes as far down as up.
    #[inline]
    fn modulation(self, o: &VcoOut) -> f32 {
        let width = self.width();
        match self {
            Shape::Triangle => o.tri,
            Shape::Square => o.pulse + 2.0 * width - 1.0,
            // an uneven pulse swings further to one side; it must not pass the range
            Shape::Wide | Shape::Narrow => o.pulse * 0.5 / width.max(1.0 - width),
            _ => self.of(o),
        }
    }
}

/// Everything the panel sets, in plain units. Unlabelled amounts are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// Semitones.
    pub tune: f32,
    pub glide_s: f32,
    /// Oscillator 3 at 0, noise at 1.
    pub mod_mix: f32,
    pub mod_osc: bool,
    pub mod_filter: bool,
    /// Octaves from 8'.
    pub octave: [f32; 3],
    pub shape: [Shape; 3],
    /// Oscillators 2 and 3: semitones from the first, -7..7.
    pub freq: [f32; 2],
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

/// The LO range, in octaves from 8'.
pub const LO: f32 = -5.0;
/// Semitones the pitch wheel bends either way.
const BEND: f32 = 7.0;
/// Octaves the modulation reaches either way with the wheel up.
const MOD_RANGE: f32 = 1.25;
/// The filter's knob: 40 Hz to 20 kHz.
const CUTOFF: (f32, f32) = (40.0, 8.966);
/// Octaves of the filter's contour at full amount.
const CONTOUR: f32 = 4.0;
/// Key at which following the keys changes nothing: the bottom F of the original's keyboard.
const TRACK_ZERO: f32 = 29.0;
/// Loop gain with the emphasis at 10. The filter then starts to oscillate at 8 on the dial, later at low cutoffs.
const FEEDBACK: f32 = 5.0;
/// Where the filter's feedback stops passing the low end.
const LOW_CUT: f32 = 12.0;
/// One oscillator at 10, as the ladder sees it. Two or three push it into its bend.
const INTO_FILTER: f32 = 0.55;
/// What an early retrigger adds to a contour's peak.
const BUILD_UP: f32 = 0.08;
/// A release with the decay switch off.
pub const SHORT_S: f32 = 0.012;

/// Oscillator 3 let go of the keyboard: its frequency knob then covers 10.6 octaves in each range, so that the six
/// ranges span 0.1 Hz to 20 kHz.
fn free_hz(octave: f32, freq: f32) -> f32 {
    3.95 * (octave - LO + freq / 7.0 * 5.3).exp2()
}

/// Four time constants of the glide take an octave to within a quarter of a semitone.
fn glide_step(seconds: f32, sr: f32) -> f32 {
    if seconds < 1e-3 { 1.0 } else { 1.0 - (-4.0 / (seconds * sr)).exp() }
}

pub struct Voice {
    sr: f32,
    osc: [Vco; 3],
    /// What oscillator 3 put out last: it modulates the next sample, its own included.
    three: f32,
    /// Slow wander of each oscillator's pitch, and what drives it.
    wander: [f32; 3],
    noise: Noise,
    pink: Pink,
    red: f32,
    filter_env: Env,
    amp_env: Env,
    filter: TransistorLadder,
    dec: Decimate2,
    notes: NoteStack,
    note: f32,
    target: f32,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
    gate: bool,
    bend: f32,
    wheel: f32,
    reference: f32,
    beep: f32,
    smooth: Smooth<17>,
    dc: (f32, f32),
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
                self.target = h.note as f32;
                if std::mem::take(&mut self.fresh) { self.note = self.target }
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
            sr,
            osc: [0.13, 0.57, 0.81].map(Vco::at_phase),
            three: 0.0,
            wander: [0.0; 3],
            noise: Noise::new(0x3c6e_f372),
            pink: Pink::default(),
            red: 0.0,
            filter_env: Env::building_up(BUILD_UP),
            amp_env: Env::building_up(BUILD_UP),
            filter: TransistorLadder::new(LOW_CUT),
            dec: Decimate2::default(),
            notes: NoteStack::lowest_first(),
            note: 60.0,
            target: 60.0,
            fresh: true,
            gate: false,
            bend: 0.0,
            wheel: 0.0,
            reference: 0.0,
            beep: 0.0,
            smooth: Smooth::new(sr),
            dc: (0.0, 0.0),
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
    fn sounding(&self) -> u128 {
        if self.gate { 1 << self.target as u8 } else { 0 }
    }
    fn silent(&self) -> bool {
        !self.amp_env.active() && self.beep < 1e-5
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let goal = [
            p.tune, p.mod_mix, p.freq[0], p.freq[1], p.level[0], p.level[1], p.level[2], p.noise, p.cutoff, p.emphasis,
            p.contour, p.volume, self.wheel, self.bend * BEND, p.a440 as u8 as f32, p.mod_osc as u8 as f32,
            p.mod_filter as u8 as f32,
        ];
        let glide = glide_step(p.glide_s, sr);
        let width = p.shape.map(Shape::width);

        // Slow wander, about a second long, that grows to the original's 0.25 % at full drift.
        let dt = out.len() as f32 / sr;
        for w in &mut self.wander {
            *w += (6.0 * dt).sqrt() * self.noise.next() - *w * dt;
        }
        let wander = self.wander.map(|w| 0.043 * p.drift * w);

        for o in out.iter_mut() {
            let [
                tune, mod_mix, freq2, freq3, level1, level2, level3, noise, cutoff, emphasis,
                contour, volume, wheel, bend, beep, mod_osc, mod_filter,
            ] = self.smooth.next(&goal);

            let fe = self.filter_env.next(&p.filter_env, sr);
            let ae = self.amp_env.next(&p.amp_env, sr);
            self.note += (self.target - self.note) * glide;

            // the noise switch also colours the modulation: pink with white, red with pink
            let white = [self.noise.next(), self.noise.next()];
            let pink = self.pink.next(0.5 * (white[0] + white[1])) * 2.0;
            self.red += (pink - self.red) * (std::f32::consts::TAU * 30.0 / sr);
            let mod_noise = if p.pink { 3.0 * self.red } else { pink };

            let pitch = self.note + tune + bend;
            let hz = [
                note_hz(pitch + 12.0 * p.octave[0] + wander[0]),
                note_hz(pitch + 12.0 * p.octave[1] + freq2 + wander[1]),
                if p.three_follows {
                    note_hz(pitch + 12.0 * p.octave[2] + freq3 + wander[2])
                } else {
                    free_hz(p.octave[2], freq3) * (wander[2] / 12.0).exp2()
                },
            ];
            // square law: slight vibrato is easy to find
            let depth = MOD_RANGE * wheel * wheel;
            let oct = CUTOFF.1 * cutoff + p.track * (self.note + bend - TRACK_ZERO) / 12.0 + CONTOUR * contour * fe;

            let mut y = [0.0f32; 2];
            for (y, white) in y.iter_mut().zip(white) {
                let m = depth * (self.three * (1.0 - mod_mix) + mod_noise * mod_mix);
                let bent = if depth * mod_osc > 1e-6 { (m * mod_osc).exp2() } else { 1.0 };
                let bent3 = if p.three_follows { bent } else { 1.0 };
                let one = self.osc[0].next(hz[0] * bent / sr2, width[0], None);
                let two = self.osc[1].next(hz[1] * bent / sr2, width[1], None);
                let three = self.osc[2].next(hz[2] * bent3 / sr2, width[2], None);
                self.three = p.shape[2].modulation(&three);
                let mix = level1 * p.shape[0].of(&one) + level2 * p.shape[1].of(&two) + level3 * p.shape[2].of(&three)
                    + noise * if p.pink { pink } else { white };
                let fc = CUTOFF.0 * (oct + m * mod_filter).clamp(-3.0, 9.6).exp2();
                *y = self.filter.process(INTO_FILTER * mix, fc, emphasis * FEEDBACK, sr2) * ae;
            }
            let x = self.dec.process(y[0], y[1]);
            // output coupling capacitor: 5 Hz high-pass
            let hp = x - self.dc.0 + (1.0 - std::f32::consts::TAU * 5.0 / sr) * self.dc.1;
            self.dc = (x, hp);
            self.beep = beep;
            self.reference = (self.reference + 440.0 / sr).fract();
            let tone = 0.2 * beep * (std::f32::consts::TAU * self.reference).sin();
            *o = (1.9 * hp + tone) * volume * volume;
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
