//! Duo-A78's sound: a two-note keyboard, two oscillators, a ring modulator and noise into a four-pole low-pass, a
//! high-pass and an amplifier; and the LFO, sample-and-hold and two envelopes that move them. Every modulation has a
//! switch that picks its source and a slider for its amount. notes/findings.md says which ranges are sourced and which
//! are only plausible.

use synth_dsp::{
    Noise, Pink, Smooth,
    around::Pace,
    cascade::{IntegratorCascade, ceiling},
    env::{Adsr, Ar, Env},
    highpass::HighPass,
    lfo::IntegratorLfo,
    notes::TwoNotes,
    note_hz,
    oversample::Decimate2,
    ring::ring,
    sample_hold::SampleHold,
    vco::Vco,
};
use synth_dsp::unit::{Hz, Secs};
use synth_plugin::Engine;

/// One oscillator's panel. Amounts are gains, 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Osc {
    /// Semitones from the key played.
    pub tune: f32,
    /// The first pitch modulation: the LFO, or by its switch the LFO's square (oscillator 1) or the sample-and-hold
    /// mixer itself (oscillator 2).
    pub fm1: f32,
    pub fm1_other: bool,
    /// The second: the sample-and-hold, or the ADSR.
    pub fm2: f32,
    pub fm2_env: bool,
    /// 0 for a square, 1 for the narrowest pulse.
    pub width: f32,
    pub pwm: f32,
    /// The ADSR moves the width, not the LFO.
    pub pwm_env: bool,
    pub level: f32,
    pub square: bool,
}

/// Everything the panel sets, in plain units. Unlabelled amounts are gains, 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub pink: bool,
    /// Time constant.
    pub glide: Secs,
    /// Octaves.
    pub transpose: f32,
    pub osc: [Osc; 2],
    /// Oscillator 1 a hundred times slower, and deaf to the keyboard.
    pub low: bool,
    pub sync: bool,
    pub lfo: Hz,
    pub sh1: f32,
    pub sh1_square: bool,
    pub sh2: f32,
    pub sh2_square: bool,
    /// Sampled on a new key, not by the LFO.
    pub sh_by_key: bool,
    pub lag: Secs,
    pub noise: f32,
    /// The ring modulator takes the noise's place in the mixer.
    pub ring: bool,
    pub cutoff: Hz,
    /// Loop gain.
    pub feedback: f32,
    pub hpf: Hz,
    /// The keyboard to the filter, or by its switch the sample-and-hold mixer.
    pub key_cv: f32,
    pub key_cv_mixer: bool,
    /// The sample-and-hold to the filter, or the LFO.
    pub sh_cv: f32,
    pub sh_cv_lfo: bool,
    /// The ADSR to the filter, or the AR.
    pub env_cv: f32,
    pub env_cv_ar: bool,
    /// Opens the amplifier for good.
    pub gain: f32,
    pub vca_env: f32,
    pub vca_adsr: bool,
    pub ar_attack: Secs,
    pub ar_release: Secs,
    pub adsr: Adsr,
    /// The LFO starts the ADSR over and over...
    pub adsr_repeat: bool,
    /// ... with no key held, too.
    pub auto_repeat: bool,
    pub ar_repeat: bool,
    pub volume: f32,
    /// Semitones.
    pub bend: f32,
}

/// The lowest key of the original's keyboard, which leaves the filter where its slider is.
pub const LOW_C: f32 = 48.0;
/// Octaves at full slider: the LFO's wave either way, its square upwards, each volt of the sample-and-hold or its
/// mixer, the ADSR.
const FM_LFO: f32 = 0.5;
const FM_SQUARE: f32 = 1.5;
const FM_VOLT: f32 = 0.83;
const FM_ENV: f32 = 9.0;
/// Shares of the cycle: the slider, the LFO either way, the ADSR.
const WIDTH: f32 = 0.45;
const PWM_LFO: f32 = 0.15;
const PWM_ENV: f32 = 0.45;
/// Octaves of the cutoff: the LFO either way, each volt of the sample-and-hold, an envelope. The keyboard and the
/// sample-and-hold mixer give an octave a volt.
const CV_LFO: f32 = 1.8;
const CV_SH: f32 = 2.0;
const CV_ENV: f32 = 10.0;
/// Volts at full slider in the sample-and-hold mixer: the saw and the squares from zero up, the noise either way.
const MIX_SAW: f32 = 2.4;
const MIX_SQUARE: f32 = 2.3;
const MIX_NOISE: f32 = 2.4;
/// Semitones of vibrato either way with the middle pad, or the wheel, all the way down.
const VIBRATO: f32 = 1.0;
/// One source at full slider, as the filter's limiter sees it.
const INTO_FILTER: f32 = 0.3;
/// The amplifier passes nothing until an envelope gets this far.
const VCA_DEAD: f32 = 0.06;
/// Semitones: how far each oscillator wanders by itself, about.
const DRIFT: f32 = 0.006;

pub struct Voice {
    sr: f32,
    osc: [Vco; 2],
    wander: [f32; 2],
    noise: Noise,
    pink: Pink,
    lfo: IntegratorLfo,
    sh: SampleHold,
    /// The sample-and-hold mixer, in volts, as of the last sample.
    mixed: f32,
    adsr: Env,
    ar: Ar,
    /// The LFO's gate, as of the last sample.
    repeat: bool,
    /// It goes on with no key held.
    repeating: bool,
    /// Told to be quiet: auto repeat waits for the next key, or for its switch to be moved.
    hushed: bool,
    filter: IntegratorCascade,
    coupling: HighPass,
    hpf: HighPass,
    out: HighPass,
    dec: Decimate2,
    keys: TwoNotes,
    /// The low note, gliding. In f64, or the last of a slow glide rounds away and stays flat.
    note: f64,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
    /// A key went down since the last sample.
    struck: bool,
    bend: f32,
    wheel: f32,
    smooth: Smooth<26>,
    /// The amplifier's last gain.
    gain: f32,
    pace: Pace,
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            sr,
            osc: [0.13, 0.57].map(Vco::at_phase),
            wander: [0.0; 2],
            noise: Noise::new(0x3c6e_f372),
            pink: Pink::default(),
            lfo: IntegratorLfo::default(),
            sh: SampleHold::default(),
            mixed: 0.0,
            adsr: Env::default(),
            ar: Ar::default(),
            repeat: false,
            repeating: false,
            hushed: false,
            filter: IntegratorCascade::default(),
            coupling: HighPass::default(),
            hpf: HighPass::default(),
            out: HighPass::default(),
            dec: Decimate2::default(),
            keys: TwoNotes::default(),
            note: LOW_C as f64,
            fresh: true,
            struck: false,
            bend: 0.0,
            wheel: 0.0,
            smooth: Smooth::new(sr),
            gain: 0.0,
        }
    }

    // the original's keys have no velocity
    fn note_on(&mut self, note: u8, _: f32, _: &Patch) {
        self.keys.on(note & 127);
        self.struck = true;
        self.hushed = false;
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        self.keys.off(note & 127);
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        self.keys.pedal(on);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.keys.clear();
        self.struck = false;
        self.hushed = true;
    }
    /// Auto repeat waits for the next key, as after "all off".
    fn reset(&mut self) {
        self.keys.clear();
        *self = Self { keys: self.keys.clone(), bend: self.bend, wheel: self.wheel, hushed: true, ..Self::new(self.sr) };
    }
    fn sounding(&self) -> u128 {
        if self.keys.gate() { 1 << self.keys.low() | 1 << (self.keys.low() + self.keys.interval()) } else { 0 }
    }
    fn silent(&self) -> bool {
        self.gain < 1e-5 && !self.repeating && !self.keys.gate()
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(out.len()) { self.stretch(p, t.due, &mut out[t.at()], &mut right[t.at()]) }
    }
}

impl Voice {
    fn stretch(&mut self, p: &Patch, due: bool, out: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let [a, b] = &p.osc;
        let goal = [
            a.tune, b.tune, a.fm1, b.fm1, a.fm2, b.fm2, a.width, b.width, a.pwm, b.pwm, a.level, b.level, p.noise,
            p.cutoff.0.log2(), p.feedback, p.hpf.0.log2(), p.gain, p.volume, self.bend * p.bend, self.wheel,
            p.key_cv, p.sh_cv, p.env_cv, p.vca_env, p.sh1, p.sh2,
        ];
        let glide = if p.glide.0 < 1e-4 { 1.0 } else { -(-1.0 / (p.glide.0 * sr) as f64).exp_m1() };
        self.hushed &= p.auto_repeat;
        let auto_repeat = p.auto_repeat && !self.hushed;
        self.repeating = auto_repeat && (p.adsr_repeat || p.ar_repeat);

        if due {
            let dt = Pace::EVERY as f32 / sr;
            for w in &mut self.wander { *w += (6.0 * dt).sqrt() * self.noise.next() - *w * dt }
        }

        for o in out.iter_mut() {
            let [
                tune1, tune2, lfo1, lfo2, step1, step2, width1, width2, pwm1, pwm2, level1, level2, noise,
                cutoff, feedback, hpf, gain, volume, bend, wheel, cv_key, cv_sh, cv_env, cv_vca, sh1, sh2,
            ] = self.smooth.next(&goal);

            // Keyboard. A low note glides, and only while a key is down; the way up to a second one does not.
            let struck = std::mem::take(&mut self.struck);
            let gate = self.keys.gate();
            if gate {
                let low = self.keys.low() as f64;
                if std::mem::take(&mut self.fresh) { self.note = low }
                self.note += (low - self.note) * glide;
            }
            if struck { self.lfo.restart_triangle() }
            let (tri, high, rose) = self.lfo.next(p.lfo.0, sr);
            // diodes round the triangle's corners
            let sine = (std::f32::consts::FRAC_PI_2 * tri).sin();
            let square = high as u8 as f32;
            // square law: slight vibrato is easy to find
            let played = self.note as f32 + 12.0 * p.transpose + bend + VIBRATO * wheel * wheel * sine;

            // Envelopes
            let repeat = high && (gate || auto_repeat);
            if if p.adsr_repeat { repeat && !self.repeat } else { struck } { self.adsr.trigger() }
            self.repeat = repeat;
            if !if p.adsr_repeat { repeat } else { gate } { self.adsr.release() }
            let adsr = self.adsr.next(&p.adsr, sr);
            let ar = self.ar.next(if p.ar_repeat { repeat } else { gate }, p.ar_attack.0, p.ar_release.0, sr);

            let sh = self.sh.next(self.mixed, if p.sh_by_key { struck } else { rose }, p.lag.0, sr);
            let white = [self.noise.next(), self.noise.next()];
            let pink = 2.0 * self.pink.next(0.5 * (white[0] + white[1]));

            // Oscillators: semitones and widths from what moves slowly, then the mixer at audio rate
            let semis = |o: &Osc, fm1: f32, fm2: f32| {
                12.0 * (if o.fm1_other { 0.0 } else { fm1 * FM_LFO * sine } + fm2 * if o.fm2_env { FM_ENV * adsr } else { FM_VOLT * sh })
            };
            let square1 = if a.fm1_other { 12.0 * lfo1 * FM_SQUARE * square } else { 0.0 };
            let one = tune1 + semis(a, lfo1, step1) + square1 + DRIFT * self.wander[0];
            let two = tune2 + semis(b, lfo2, step2) + DRIFT * self.wander[1] + self.keys.interval() as f32;
            let hz1 = if p.low { 0.01 * note_hz(LOW_C + one) } else { note_hz(played + one) };
            let hz2 = note_hz(played + two);
            let width = |o: &Osc, width: f32, pwm: f32| {
                (0.5 - WIDTH * width - pwm * if o.pwm_env { PWM_ENV * adsr } else { PWM_LFO * sine }).clamp(0.03, 0.97)
            };
            let (w1, w2) = (width(a, width1, pwm1), width(b, width2, pwm2));
            let fm2 = if b.fm1_other { lfo2 * FM_VOLT } else { 0.0 };

            let oct = cutoff
                + if p.key_cv_mixer { 0.0 } else { cv_key * (played - LOW_C) / 12.0 }
                + cv_sh * if p.sh_cv_lfo { CV_LFO * sine } else { CV_SH * sh }
                + cv_env * CV_ENV * if p.env_cv_ar { ar } else { adsr };
            let oct_mixed = if p.key_cv_mixer { cv_key } else { 0.0 };

            let mut y = [0.0f32; 2];
            for (y, white) in y.iter_mut().zip(white) {
                let bent = if fm2 > 1e-6 { (fm2 * self.mixed).exp2() } else { 1.0 };
                let one = self.osc[0].next(hz1 / sr2, w1, None);
                let two = self.osc[1].next(hz2 * bent / sr2, w2, if p.sync { one.wrap } else { None });
                // the pulses as they leave the oscillators, -1 to 1 whatever their width
                let (p1, p2) = (one.pulse + 2.0 * w1 - 1.0, two.pulse + 2.0 * w2 - 1.0);
                self.mixed = sh1 * if p.sh1_square { MIX_SQUARE * 0.5 * (p1 + 1.0) } else { MIX_SAW * 0.5 * (one.saw + 1.0) }
                    + sh2 * if p.sh2_square { MIX_SQUARE * 0.5 * (p2 + 1.0) } else { MIX_NOISE * pink };
                let hiss = if p.ring { ring(p1, p2) } else if p.pink { pink } else { white };
                let mix = Noise::TRACE * white + noise * hiss + level1 * if a.square { p1 } else { one.saw } + level2 * if b.square { p2 } else { two.saw };
                let x = self.coupling.process(INTO_FILTER * mix, 5.0, sr2);
                let fc = ceiling((oct + oct_mixed * self.mixed).clamp(-1.0, 20.0).exp2());
                *y = self.filter.process(x, fc, feedback, sr2);
            }
            let x = self.hpf.process(self.dec.process(y[0], y[1]), hpf.exp2(), sr);
            let env = (if p.vca_adsr { adsr } else { ar } - VCA_DEAD).max(0.0) / (1.0 - VCA_DEAD);
            self.gain = gain + cv_vca * env;
            *o = 2.9 * self.out.process(x * self.gain, 5.0, sr) * volume;
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
