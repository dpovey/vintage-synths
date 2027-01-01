//! Mono-R82's sound: one oscillator (saw, pulse, sub), noise, four-pole filter, one envelope, one LFO.
//! The pulse's width, the sub's height and the filter's slope agree with samples titled as an SH-101's; the other control ranges are plausible, not measured (notes/findings.md F-376 and F-419).

use crate::Patch;
use synth_dsp::{
    Noise,
    around::{self, Coupling},
    arp::{Arp, Clock, Transport},
    env::Env,
    filter::OtaLadder,
    lfo::{Lfo, LfoShape},
    notes::NoteStack,
    osc::{Osc, Sub},
    oversample::Decimate2,
    smoothed,
    smoothed::Smoothed,
    unit::{Host, Hz, Octaves, Pitch, Rate, Semis},
};
use synth_plugin::Engine;

/// The sub oscillator's height at the same slider, the saw's being 1: as in two samples of an SH-101, and close to its mixer's resistors, 470 k for 820.
const SUB: f32 = 0.52;
const SHAPES: [LfoShape; 4] = [LfoShape::Triangle, LfoShape::Square, LfoShape::Random, LfoShape::Noise];
const SUBS: [Sub; 3] = [Sub::Oct1, Sub::Oct2, Sub::Oct2Pulse];
/// From 8'.
const RANGES: [Octaves; 4] = [Octaves(-1.0), Octaves(0.0), Octaves(1.0), Octaves(2.0)];
const TRANSPOSE: [Octaves; 3] = [Octaves(-1.0), Octaves(0.0), Octaves(1.0)];
const MIDDLE_C: Pitch = Pitch(60.0);
/// The cutoff at the bottom of its fader, which goes up 11 octaves, to 20 kHz.
const LOWEST: Hz = Hz(10.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PwmSource { Lfo, Manual, Env }
/// What the amplifier follows: the envelope, or the key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Amp { Env, Gate }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trigger { GateTrig, Gate, Lfo }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glide { Off, Auto, On }

smoothed! {
    /// What goes to where the panel has it sample by sample.
    struct Knobs {
        pitch_mod: f32, width: f32, pulse: f32, saw: f32, sub: f32, noise: f32, cutoff: f32, resonance: f32, env_amt: f32, filter_mod: f32,
        volume: f32, bend_vcf: f32, bend_mod: f32,
    }
}

pub struct Voice {
    rate: Rate<Host>,
    osc: Osc,
    noise: Noise,
    lfo: Lfo,
    env: Env,
    filter: OtaLadder,
    dec: Decimate2,
    notes: NoteStack,
    arp: Arp,
    clock: Clock,
    /// The arpeggiator was on when last looked at.
    arping: bool,
    pedal: bool,
    /// By the pedal or the button.
    holding: bool,
    note: Pitch,
    /// The key it is on, or gliding to.
    target: u8,
    velocity: f32,
    gate: bool,
    bend: f32,
    wheel: f32,
    gate_amp: f32,
    sounding: bool,
    knobs: Smoothed<Knobs>,
    coupling: Coupling,
}

impl Voice {
    /// Takes up a change of the hold and arpeggio buttons.
    fn settle(&mut self, p: &Patch) {
        let hold = self.pedal || p.hold;
        if hold != self.holding {
            self.holding = hold;
            self.notes.pedal(hold);
            self.arp.hold(hold);
            self.after_release(p);
        }
        if p.order().is_some() != self.arping {
            self.arping = !self.arping;
            if self.arping {
                self.arp.start(self.target);
                self.restart_clock(p);
            }
            self.after_release(p);
        }
    }
    fn restart_clock(&mut self, p: &Patch) {
        match p.beats() {
            Some(step) => self.clock.restart(step),
            None => self.lfo.restart(),
        }
    }
    /// A tick of the arpeggiator's clock: the next key of the chord, played legato.
    fn step(&mut self, p: &Patch) {
        let Some(order) = p.order() else { return };
        if let Some(n) = self.arp.next(order).filter(|n| *n != self.target) {
            self.play(n, self.velocity, true, p);
        }
    }
    fn after_release(&mut self, p: &Patch) {
        if self.arping && !self.arp.is_empty() {
            // the next tick moves on from a key let go
            return;
        }
        match self.notes.current().filter(|_| !self.arping) {
            None => {
                self.gate = false;
                self.env.release();
            }
            Some(h) if h.note != self.target => self.play(h.note, h.velocity, true, p),
            Some(_) => {}
        }
    }
    fn play(&mut self, note: u8, velocity: f32, legato: bool, p: &Patch) {
        self.target = note;
        // arpeggios glide only with the switch at On
        if p.glide_mode == Glide::Off || (p.glide_mode == Glide::Auto && (!legato || self.arping)) {
            self.note = Pitch(note as f32);
        }
        if !legato {
            self.velocity = velocity;
        }
        self.gate = true;
        if p.trigger == Trigger::GateTrig || (p.trigger == Trigger::Gate && !legato) {
            self.env.trigger();
        }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            rate: Rate::host(sr),
            osc: Osc::default(),
            noise: Noise::new(0x1234_5678),
            lfo: Lfo::new(0x9e37_79b9),
            env: Env::default(),
            filter: OtaLadder::default(),
            dec: Decimate2::default(),
            notes: NoteStack::default(),
            arp: Arp::default(),
            clock: Clock::default(),
            arping: false,
            pedal: false,
            holding: false,
            note: MIDDLE_C,
            target: 60,
            velocity: 1.0,
            gate: false,
            bend: 0.0,
            wheel: 0.0,
            gate_amp: 0.0,
            sounding: false,
            knobs: Smoothed::new(sr),
            coupling: Coupling::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.settle(p);
        let legato = self.gate;
        self.notes.on(note, velocity);
        let first = self.arp.on(note);
        if self.arping && !first {
            return; // it joins the pattern
        }
        if first && (self.arping || p.hold) {
            self.velocity = velocity; // though the gate may be open, for what was held
        }
        if self.arping {
            self.restart_clock(p);
            if p.trigger == Trigger::Lfo { self.env.trigger() }
        }
        if let Some(h) = self.notes.current() { self.play(h.note, h.velocity, legato, p) }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.settle(p);
        self.notes.off(note);
        self.arp.off(note);
        self.after_release(p);
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.pedal = on;
        self.settle(p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    // vibrato from the LFO
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.notes.clear();
        self.arp.clear();
        self.gate = false;
        self.env.release();
    }
    fn reset(&mut self) {
        *self = Self { pedal: self.pedal, bend: self.bend, wheel: self.wheel, ..Self::new(self.rate.hz()) };
    }
    fn transport(&mut self, t: &Transport) {
        self.clock.follow(t);
    }
    fn light(&self) -> bool {
        self.lfo.lit()
    }
    fn sounding(&self) -> u128 {
        if self.gate { 1 << self.target } else { 0 }
    }
    fn strength(&self, _: u8) -> Option<f32> {
        self.arping.then_some(self.velocity)
    }
    fn silent(&self) -> bool {
        !self.sounding
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        let rate = self.rate;
        let goal = Knobs {
            pitch_mod: p.pitch_mod, width: p.width, pulse: p.pulse, saw: p.saw, sub: p.sub, noise: p.noise, cutoff: p.cutoff, resonance: p.resonance,
            env_amt: p.env_amt, filter_mod: p.filter_mod, volume: p.volume, bend_vcf: p.bend_vcf, bend_mod: p.bend_mod,
        };
        let (stages, beats) = (p.env(), p.beats());
        let (shape, sub) = (SHAPES[p.lfo_shape.min(3)], SUBS[p.sub_mode.min(2)]);
        let (range, transpose) = (RANGES[p.range.min(3)], TRANSPOSE[p.transpose.min(2)]);
        let glide = around::Glide::share(p.glide_time, 4.6, rate);
        let gate_sm = 1.0 - (-1.0 / (0.0015 * rate.hz())).exp();
        let vel_gain = 1.0 - p.velocity * (1.0 - self.velocity);
        for o in out.iter_mut() {
            let k = self.knobs.next(&goal);

            let (lfo, cycle) = self.lfo.next(p.lfo_rate.0, shape, rate.hz());
            // the song's clock takes the LFO's place for the envelope too, so both keep time
            let tick = match beats {
                Some(step) => self.clock.next(step, rate.hz()),
                None => cycle,
            };
            if tick {
                self.step(p);
                if self.gate && p.trigger == Trigger::Lfo {
                    self.env.trigger();
                }
            }
            let env = self.env.run(&stages, rate);
            self.gate_amp += (if self.gate { 1.0 } else { 0.0 } - self.gate_amp) * gate_sm;
            let amp = match p.vca_mode { Amp::Env => env, Amp::Gate => self.gate_amp };
            self.sounding = self.env.active() || self.gate_amp > 1e-5;

            self.note.0 += (self.target as f32 - self.note.0) * glide;
            let push = lfo * self.wheel * self.wheel * k.bend_mod;
            // half way up it is a semitone each way, at the top four
            let vibrato = lfo * k.pitch_mod * k.pitch_mod * Semis(12.0) + push * k.bend_mod * Semis(4.0);
            let key = self.note + transpose;
            let hz = (key + range + p.tune + self.bend * p.bend_range + vibrato).hz();
            let width = 0.5 + 0.45 * match p.pwm {
                PwmSource::Manual => k.width,
                PwmSource::Lfo => k.width * (0.5 + 0.5 * lfo),
                PwmSource::Env => k.width * env,
            };
            let open = k.cutoff * Octaves(11.0) + k.env_amt * env * Octaves(10.0) + k.filter_mod * lfo * Octaves(4.0)
                + Octaves::from(p.key_follow * (key - MIDDLE_C)) + (self.bend + push) * k.bend_vcf * Octaves(5.0);
            let cutoff = LOWEST.up(open.clamp(Octaves(-1.0), Octaves(11.2)));

            let y = rate.twice(|fast, _| {
                let v = self.osc.next((hz / fast).0, width, sub);
                let mix = 0.45 * (k.saw * v.saw + k.pulse * v.pulse + SUB * k.sub * v.sub + (k.noise + Noise::TRACE) * self.noise.next());
                self.filter.process(mix, cutoff.0, k.resonance, fast.hz()) * amp
            });
            let x = self.dec.halve(y);
            *o = 1.6 * self.coupling.next(x, rate) * vel_gain * k.volume * k.volume;
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;
    use synth_dsp::unit::{Cents, Secs};

    /// The saw through an open filter, everything else off.
    fn test_patch() -> Patch {
        Patch {
            lfo_rate: Hz(5.0), lfo_shape: 0, range: 1, tune: Cents(0.0), pitch_mod: 0.0, width: 0.0, pwm: PwmSource::Manual, pulse: 0.0, saw: 1.0,
            sub: 0.0, noise: 0.0, sub_mode: 0, cutoff: 1.0, resonance: 0.0, env_amt: 0.0, filter_mod: 0.0, key_follow: 1.0, vca_mode: Amp::Gate,
            velocity: 0.0, trigger: Trigger::GateTrig, attack: Secs(0.002), decay: Secs(0.3), sustain: 1.0, release: Secs(0.05),
            glide_time: Secs(0.0), glide_mode: Glide::Off, bend_range: Semis(2.0), volume: 0.8, bend_vcf: 0.0, bend_mod: 0.5, transpose: 1, arp: 0,
            hold: false, clock: 0,
        }
    }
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
        out.chunks_mut(16).for_each(|c| v.render(p, c, &mut [0.0; 16][..c.len()]));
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
    fn the_sub_is_half_the_height_of_the_saw() {
        // held low and unfiltered, by the level of each wave's own lowest partial: 2/pi of a saw's height, 4/pi of a square's
        let height = |saw: f32, sub: f32, hz: f64, share: f64| {
            let x = play(&Patch { saw, sub, volume: 0.3, ..test_patch() }, 57, 48000.0, 1.0);
            level(&x[24000..], hz, 48000.0) / share
        };
        let got = height(0.0, 1.0, 110.0, 2.0) / height(1.0, 0.0, 220.0, 1.0);
        assert!((got - 0.52).abs() < 0.02, "{got}");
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
        p.vca_mode = Amp::Env;
        let mut v = Voice::new(48000.0);
        v.note_on(60, 1.0, &p);
        let mut b = vec![0.0; 24000];
        b.chunks_mut(16).for_each(|c| v.render(&p, c, &mut [0.0; 16][..c.len()]));
        assert!(b.iter().any(|x| x.abs() > 0.1));
        v.note_off(60, &p);
        for _ in 0..3 { b.chunks_mut(16).for_each(|c| v.render(&p, c, &mut [0.0; 16][..c.len()])); }
        assert!(v.silent() && b.iter().all(|x| x.abs() < 1e-3));
        for (res, cut, m) in [(1.0, 1.0, 1.0), (1.0, 0.0, 1.0), (0.95, 0.5, 0.3)] {
            let mut p = test_patch();
            (p.resonance, p.cutoff, p.filter_mod, p.pitch_mod, p.env_amt) = (res, cut, m, 1.0, 1.0);
            (p.pulse, p.sub, p.noise, p.lfo_shape, p.volume) = (1.0, 1.0, 1.0, 3, 1.0);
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
        assert_eq!(v.sounding(), 1 << 64);
        v.note_off(64, &p);
        assert_eq!(v.sounding(), 1 << 60);
        v.pedal(true, &p);
        v.note_off(60, &p);
        assert_eq!(v.sounding(), 1 << 60);
        v.pedal(false, &p);
        assert_eq!(v.sounding(), 0);
    }

    /// The key sounding at the end of each stretch of `n` samples.
    fn keys(v: &mut Voice, p: &Patch, n: usize, times: usize) -> Vec<u32> {
        let mut b = [0.0; 16];
        (0..times).map(|_| {
            for _ in 0..n / 16 { v.render(p, &mut b, &mut [0.0; 16]) }
            if v.sounding() == 0 { 0 } else { v.sounding().trailing_zeros() }
        }).collect()
    }

    #[test]
    fn arpeggio_runs_on_the_lfo_or_the_song() {
        for clock in [0, 4] {
            // the LFO's 8 cycles a second and the song's sixteenths: 6000 samples each
            let p = Patch { arp: 2, lfo_rate: Hz(8.0), clock, ..test_patch() };
            let mut v = Voice::new(48000.0);
            v.transport(&Transport::default());
            for n in [60, 64, 67] { v.note_on(n, 1.0, &p) }
            assert_eq!(keys(&mut v, &p, 3008, 1), [60], "starts at once");
            assert_eq!(keys(&mut v, &p, 6000, 5), [64, 67, 64, 60, 64], "clock {clock}");
            v.note_off(64, &p);
            assert_eq!(keys(&mut v, &p, 6000, 2), [67, 60]);
            v.note_off(60, &p);
            v.note_off(67, &p);
            assert_eq!(v.sounding(), 0);
        }
    }

    #[test]
    fn hold_latches_a_note_or_a_chord_and_lets_go() {
        let mut p = Patch { hold: true, lfo_rate: Hz(8.0), ..test_patch() };
        let mut v = Voice::new(48000.0);
        v.note_on(60, 1.0, &p);
        v.note_off(60, &p);
        assert_eq!(keys(&mut v, &p, 6000, 1), [60]);
        v.pedal(true, &p);
        p.hold = false;
        assert_eq!(keys(&mut v, &p, 16, 1), [60], "the pedal still holds it");
        v.pedal(false, &p);
        assert_eq!(v.sounding(), 0);
        (p.hold, p.arp) = (true, 3);
        for n in [60, 64] { v.note_on(n, 1.0, &p) }
        for n in [60, 64] { v.note_off(n, &p) }
        assert_eq!(keys(&mut v, &p, 3008, 1), [60]);
        assert_eq!(keys(&mut v, &p, 6000, 2), [64, 60]);
        v.note_on(50, 0.3, &p);
        assert_eq!(v.velocity, 0.3, "with its own velocity");
        assert_eq!(keys(&mut v, &p, 6000, 2), [50, 50], "a new chord takes its place");
        p.hold = false;
        assert_eq!(keys(&mut v, &p, 6000, 1), [50], "still down");
        v.note_off(50, &p);
        assert_eq!(v.sounding(), 0);
    }

    #[test]
    fn switching_the_arpeggiator_while_keys_are_down() {
        let mut p = Patch { lfo_rate: Hz(8.0), ..test_patch() };
        let mut v = Voice::new(48000.0);
        for n in [60, 64, 67] { v.note_on(n, 1.0, &p) }
        p.arp = 1;
        assert_eq!(keys(&mut v, &p, 3008, 1), [67]);
        assert_eq!(keys(&mut v, &p, 6000, 2), [60, 64]);
        p.arp = 0;
        assert_eq!(keys(&mut v, &p, 16, 1), [67], "back to the last key");
        for n in [60, 64, 67] { v.note_off(n, &p) }
        assert_eq!(v.sounding(), 0);
    }

    #[test]
    fn transpose_moves_the_octave_and_not_the_key() {
        for (transpose, hz) in [(0, 220.0), (2, 880.0)] {
            let p = Patch { transpose, ..test_patch() };
            let x = play(&p, 69, 48000.0, 1.2);
            let f = peak_hz(&x[9600..], hz, 48000.0);
            assert!((1200.0 * (f / hz).log2()).abs() <= 1.0, "{f}");
        }
        let mut v = Voice::new(48000.0);
        v.note_on(69, 1.0, &Patch { transpose: 2, ..test_patch() });
        assert_eq!(v.sounding(), 1 << 69);
    }

    #[test]
    fn the_bender_opens_the_filter_by_its_slider() {
        let level = |bend: f32, bend_vcf: f32| {
            let p = Patch { cutoff: 0.5, key_follow: 0.0, bend_range: Semis(0.0), bend_vcf, ..test_patch() };
            let mut v = Voice::new(48000.0);
            v.bend(bend);
            v.note_on(60, 1.0, &p);
            let mut x = vec![0.0; 24000];
            x.chunks_mut(16).for_each(|c| v.render(&p, c, &mut [0.0; 16][..c.len()]));
            super::tests::level(&x[12000..], 261.626 * 4.0, 48000.0)
        };
        let flat = level(0.0, 1.0);
        assert!(level(1.0, 1.0) > 2.0 * flat && level(-1.0, 1.0) < 0.1 * flat);
        assert!((level(1.0, 0.0) / flat - 1.0).abs() < 1e-3);
    }

    /// With every source off, on a synth that has made no sound yet. What starts it is too faint to hear by itself.
    #[test]
    fn the_filter_starts_to_ring_from_silence() {
        let last = |cutoff: f32, resonance: f32| {
            let p = Patch { saw: 0.0, cutoff, resonance, ..test_patch() };
            let x = play(&p, 60, 48000.0, 2.5);
            let end = &x[72000..];
            let rms = (end.iter().map(|v| v * v).sum::<f32>() / end.len() as f32).sqrt();
            (rms, x.iter().position(|v| v.abs() > 0.7 * rms).unwrap() as f32 / 48.0)
        };
        for cutoff in [0.3, 0.5, 0.7] {
            let ((rings, ms), (hiss, _)) = (last(cutoff, 1.0), last(cutoff, 0.0));
            println!("{cutoff}: {:.1} dB, half of it after {ms:.0} ms, without resonance {:.1}", 20.0 * rings.log10(), 20.0 * hiss.log10());
            assert!(rings > 0.05 && hiss < 1e-4 && ms < 1000.0, "{cutoff}: {rings} {hiss} {ms}");
        }
    }
}
