//! Mono-82's sound: one oscillator (saw, pulse, sub), noise, four-pole filter, one envelope, one LFO.
//! Control ranges are plausible for the type of synth, not measured from a real unit (notes/findings.md F-3).

use synth_dsp::{
    Noise,
    env::{Adsr, Env},
    filter::OtaLadder,
    lfo::{Lfo, LfoShape},
    note_hz,
    notes::NoteStack,
    osc::{Osc, Sub},
    oversample::Decimate2,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PwmSource { Lfo, Manual, Env }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trigger { GateTrig, Gate, Lfo }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glide { Off, Auto, On }

/// Everything the panel sets, in plain units. Unlabelled amounts are 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub lfo_hz: f32,
    pub lfo_shape: LfoShape,
    /// Octaves from 8'.
    pub range: f32,
    pub tune_cents: f32,
    pub pitch_mod: f32,
    pub width: f32,
    pub pwm: PwmSource,
    pub pulse: f32,
    pub saw: f32,
    pub sub: f32,
    pub noise: f32,
    pub sub_mode: Sub,
    pub cutoff: f32,
    pub resonance: f32,
    pub env_amt: f32,
    pub filter_mod: f32,
    pub key_follow: f32,
    pub vca_gate: bool,
    pub velocity: f32,
    pub trigger: Trigger,
    pub env: Adsr,
    pub glide_s: f32,
    pub glide: Glide,
    pub bend_range: f32,
    pub volume: f32,
}

/// Control moves are smoothed with this time constant, so a CC's 128 steps don't zip.
const SMOOTH_S: f32 = 0.006;

pub struct Voice {
    sr: f32,
    osc: Osc,
    noise: Noise,
    lfo: Lfo,
    env: Env,
    filter: OtaLadder,
    dec: Decimate2,
    notes: NoteStack,
    note: f32,
    target: f32,
    velocity: f32,
    gate: bool,
    bend: f32,
    wheel: f32,
    gate_amp: f32,
    sounding: bool,
    /// Smoothed copies of the continuous controls.
    z: [f32; 11],
    primed: bool,
    dc: (f32, f32),
}

impl Voice {
    pub fn new(sr: f32) -> Self {
        Self {
            sr,
            osc: Osc::default(),
            noise: Noise::new(0x1234_5678),
            lfo: Lfo::new(0x9e37_79b9),
            env: Env::default(),
            filter: OtaLadder::default(),
            dec: Decimate2::default(),
            notes: NoteStack::default(),
            note: 60.0,
            target: 60.0,
            velocity: 1.0,
            gate: false,
            bend: 0.0,
            wheel: 0.0,
            gate_amp: 0.0,
            sounding: false,
            z: [0.0; 11],
            primed: false,
            dc: (0.0, 0.0),
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        let legato = self.gate;
        self.notes.on(note, velocity);
        self.play(legato, p);
    }
    pub fn note_off(&mut self, note: u8, p: &Patch) {
        self.notes.off(note);
        self.after_release(p);
    }
    pub fn pedal(&mut self, on: bool, p: &Patch) {
        self.notes.pedal(on);
        self.after_release(p);
    }
    fn after_release(&mut self, p: &Patch) {
        match self.notes.current() {
            None => {
                self.gate = false;
                self.env.release();
            }
            Some(h) if h.note as f32 != self.target => self.play(true, p),
            Some(_) => {}
        }
    }
    fn play(&mut self, legato: bool, p: &Patch) {
        let Some(h) = self.notes.current() else { return };
        self.target = h.note as f32;
        if p.glide == Glide::Off || (p.glide == Glide::Auto && !legato) {
            self.note = self.target;
        }
        if !legato {
            self.velocity = h.velocity;
        }
        self.gate = true;
        if p.trigger == Trigger::GateTrig || (p.trigger == Trigger::Gate && !legato) {
            self.env.trigger();
        }
    }
    /// -1..1
    pub fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    /// 0..1: vibrato from the LFO.
    pub fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    pub fn all_off(&mut self) {
        self.notes.clear();
        self.gate = false;
        self.env.release();
    }
    pub fn sounding_note(&self) -> Option<u8> {
        self.gate.then_some(self.target as u8)
    }
    pub fn silent(&self) -> bool {
        !self.sounding
    }

    pub fn render(&mut self, p: &Patch, out: &mut [f32]) {
        let sr = self.sr;
        let sr2 = sr * 2.0;
        let goal = [
            p.pitch_mod, p.width, p.pulse, p.saw, p.sub, p.noise, p.cutoff, p.resonance, p.env_amt, p.filter_mod, p.volume,
        ];
        if !self.primed {
            self.z = goal;
            self.primed = true;
        }
        let sm = 1.0 - (-1.0 / (SMOOTH_S * sr)).exp();
        let glide = if p.glide_s < 1e-3 { 1.0 } else { 1.0 - (-4.6 / (p.glide_s * sr)).exp() };
        let gate_sm = 1.0 - (-1.0 / (0.0015 * sr)).exp();
        let vel_gain = 1.0 - p.velocity * (1.0 - self.velocity);
        for o in out.iter_mut() {
            for (z, g) in self.z.iter_mut().zip(&goal) {
                *z += (g - *z) * sm;
            }
            let [pitch_mod, width, pulse, saw, sub, noise, cutoff, resonance, env_amt, filter_mod, volume] = self.z;

            let (lfo, cycle) = self.lfo.next(p.lfo_hz, p.lfo_shape, sr);
            if cycle && self.gate && p.trigger == Trigger::Lfo {
                self.env.trigger();
            }
            let env = self.env.next(&p.env, sr);
            self.gate_amp += (if self.gate { 1.0 } else { 0.0 } - self.gate_amp) * gate_sm;
            let amp = if p.vca_gate { self.gate_amp } else { env };
            self.sounding = self.env.active() || self.gate_amp > 1e-5;

            self.note += (self.target - self.note) * glide;
            let vib = lfo * (pitch_mod * pitch_mod * 12.0 + self.wheel * self.wheel);
            let pitch = self.note + p.range * 12.0 + p.tune_cents * 0.01 + self.bend * p.bend_range + vib;
            let dt = note_hz(pitch) / sr2;
            let w = 0.5
                + 0.45
                    * match p.pwm {
                        PwmSource::Manual => width,
                        PwmSource::Lfo => width * (0.5 + 0.5 * lfo),
                        PwmSource::Env => width * env,
                    };

            // cutoff is 10 Hz to 20 kHz over the fader's travel: 11 octaves
            let oct = cutoff * 11.0 + env_amt * env * 10.0 + filter_mod * lfo * 4.0 + p.key_follow * (self.note - 60.0) / 12.0;
            let fc = 10.0 * oct.clamp(-1.0, 11.2).exp2();

            let mut y = [0.0f32; 2];
            for y in &mut y {
                let v = self.osc.next(dt, w, p.sub_mode);
                let mix = 0.45 * (saw * v.saw + pulse * v.pulse + sub * v.sub + noise * self.noise.next());
                *y = self.filter.process(mix, fc, resonance, sr2) * amp;
            }
            let x = self.dec.process(y[0], y[1]);
            // output coupling capacitor: 5 Hz high-pass
            let hp = x - self.dc.0 + (1.0 - std::f32::consts::TAU * 5.0 / sr) * self.dc.1;
            self.dc = (x, hp);
            *o = 1.6 * hp * vel_gain * volume * volume;
        }
    }
}

#[cfg(test)]
pub(crate) fn test_patch() -> Patch {
    Patch {
        lfo_hz: 5.0, lfo_shape: LfoShape::Triangle, range: 0.0, tune_cents: 0.0, pitch_mod: 0.0, width: 0.0,
        pwm: PwmSource::Manual, pulse: 0.0, saw: 1.0, sub: 0.0, noise: 0.0, sub_mode: Sub::Oct1, cutoff: 1.0,
        resonance: 0.0, env_amt: 0.0, filter_mod: 0.0, key_follow: 1.0, vca_gate: true, velocity: 0.0,
        trigger: Trigger::GateTrig, env: Adsr { attack_s: 0.002, decay_s: 0.3, sustain: 1.0, release_s: 0.05 },
        glide_s: 0.0, glide: Glide::Off, bend_range: 2.0, volume: 0.8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// Level of one frequency, by a Hann-windowed single-bin transform. 1.0 for a full-scale sine.
    fn level(x: &[f32], hz: f64, sr: f64) -> f64 {
        let n = x.len() as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, &v) in x.iter().enumerate() {
            let w = 1.0 - (TAU * i as f64 / n).cos();
            let a = TAU * hz * i as f64 / sr;
            re += v as f64 * w * a.cos();
            im -= v as f64 * w * a.sin();
        }
        2.0 * (re * re + im * im).sqrt() / n
    }
    fn play(p: &Patch, note: u8, sr: f32, secs: f32) -> Vec<f32> {
        let mut v = Voice::new(sr);
        v.note_on(note, 1.0, p);
        let mut out = vec![0.0; (sr * secs) as usize];
        out.chunks_mut(16).for_each(|c| v.render(p, c));
        out
    }
    fn peak_hz(x: &[f32], around: f64, sr: f64) -> f64 {
        let cents = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
        (-60..=60).map(cents).max_by(|a, b| level(x, *a, sr).total_cmp(&level(x, *b, sr))).unwrap()
    }

    #[test]
    fn plays_in_tune_at_every_rate() {
        for sr in [44100.0, 48000.0, 96000.0] {
            let x = play(&test_patch(), 69, sr, 1.2);
            let f = peak_hz(&x[(sr * 0.2) as usize..], 440.0, sr as f64);
            assert!((1200.0 * (f / 440.0).log2()).abs() <= 1.0, "{sr}: {f}");
        }
    }

    #[test]
    fn aliases_stay_far_below_the_note() {
        // C7, 2093 Hz: harmonics past 24 kHz fold back between the real ones
        let sr = 48000.0f64;
        let x = play(&test_patch(), 96, sr as f32, 1.0);
        let x = &x[9600..];
        let f0 = 440.0 * 2f64.powf(27.0 / 12.0);
        let top = level(x, f0, sr);
        let mut worst = 0.0f64;
        for h in 12..60 {
            let mut f = (h as f64 * f0) % sr;
            if f > sr / 2.0 { f = sr - f; }
            let off = (f / f0 - (f / f0).round()).abs() * f0;
            if f < 16000.0 && off > 60.0 { worst = worst.max(level(x, f, sr)); }
        }
        let db = 20.0 * (worst / top).log10();
        println!("worst alias {db:.1} dB");
        assert!(db < -60.0, "{db}");
    }

    #[test]
    fn filter_oscillates_in_tune() {
        // full resonance, no input but a click: the filter rings at its cutoff
        let sr = 96000.0f32;
        for hz in [110.0f32, 440.0, 1760.0, 5000.0] {
            let mut f = OtaLadder::default();
            let x: Vec<f32> = (0..96000).map(|i| f.process(if (i as f32) < sr / hz / 2.0 { 0.3 } else { 0.0 }, hz, 1.0, sr)).collect();
            let y = &x[48000..];
            let got = peak_hz(y, hz as f64 * 0.99, sr as f64);
            let cents = 1200.0 * (got / hz as f64).log2();
            println!("{hz} Hz: {cents:.0} cents, level {:.2}", level(y, got, sr as f64));
            assert!(level(y, got, sr as f64) > 0.05, "{hz}: no oscillation");
            assert!(cents.abs() < 20.0, "{hz}: {cents}");
        }
    }

    #[test]
    fn filter_falls_24_db_per_octave() {
        let gain = |hz: f32| {
            let sr = 96000.0f32;
            let mut f = OtaLadder::default();
            let x: Vec<f32> = (0..48000)
                .map(|i| f.process(0.01 * (TAU as f32 * hz * i as f32 / sr).sin(), 500.0, 0.0, sr)).collect();
            20.0 * (level(&x[24000..], hz as f64, sr as f64) / 0.01).log10()
        };
        assert!(gain(50.0).abs() < 0.5);
        let slope = gain(8000.0) - gain(4000.0);
        assert!((-25.0..-23.0).contains(&slope), "{slope}");
    }

    #[test]
    fn releases_to_silence_and_survives_extremes() {
        let mut p = test_patch();
        p.vca_gate = false;
        let mut v = Voice::new(48000.0);
        v.note_on(60, 1.0, &p);
        let mut b = vec![0.0; 24000];
        b.chunks_mut(16).for_each(|c| v.render(&p, c));
        assert!(b.iter().any(|x| x.abs() > 0.1));
        v.note_off(60, &p);
        for _ in 0..3 { b.chunks_mut(16).for_each(|c| v.render(&p, c)); }
        assert!(v.silent() && b.iter().all(|x| x.abs() < 1e-3));
        for (res, cut, m) in [(1.0, 1.0, 1.0), (1.0, 0.0, 1.0), (0.95, 0.5, 0.3)] {
            let mut p = test_patch();
            (p.resonance, p.cutoff, p.filter_mod, p.pitch_mod, p.env_amt) = (res, cut, m, 1.0, 1.0);
            (p.pulse, p.sub, p.noise, p.lfo_shape, p.volume) = (1.0, 1.0, 1.0, LfoShape::Noise, 1.0);
            for note in [0, 60, 127] {
                let x = play(&p, note, 44100.0, 1.0);
                let pk = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
                assert!(x.iter().all(|v| v.is_finite()) && pk < 8.0, "note {note}: {pk}");
            }
        }
    }

    #[test]
    fn last_key_wins_and_legato_does_not_retrigger() {
        let mut p = test_patch();
        p.trigger = Trigger::Gate;
        let mut v = Voice::new(48000.0);
        v.note_on(60, 1.0, &p);
        v.note_on(64, 1.0, &p);
        assert_eq!(v.sounding_note(), Some(64));
        v.note_off(64, &p);
        assert_eq!(v.sounding_note(), Some(60));
        v.pedal(true, &p);
        v.note_off(60, &p);
        assert_eq!(v.sounding_note(), Some(60));
        v.pedal(false, &p);
        assert_eq!(v.sounding_note(), None);
    }
}
