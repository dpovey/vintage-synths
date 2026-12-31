//! The String-A74 sound: a clock and dividers that always run, one gate for each key, the registers' fixed filters, a bass that plays
//! the lowest key, a fade-in for the strings, and the ensemble. No key ever takes another's place.

use crate::Patch;
use crate::voicing::{Eight, GROUPS, four};
use std::f32::consts::TAU;
use synth_dsp::Smooth;
use synth_dsp::circuit::Filter;
use synth_dsp::divider::{Divider, Spikes};
use synth_dsp::ensemble::{Ensemble, Sweeps};
use synth_dsp::filter::LowPass;
use synth_dsp::highpass::HighPass;
use synth_dsp::oversample::Decimate2;
use synth_plugin::{BLOCK, Engine};

/// The lowest of the original's 49 keys; notes beyond either end use the nearest group's filter.
const LOWEST: u8 = 36;
const GROUP_KEYS: u8 = 10;
/// The bass listens to the lowest 20 keys.
const BASS_END: u8 = LOWEST + 20;

/// A gate opens through 820 ohm into 15 uF.
const OPEN_S: f32 = 0.012;
/// How a gate closes, from recordings of a real unit at either end of SUSTAIN LENGTH: the time constant, and the level below
/// nothing that it falls towards.
const CLOSE_S: [f32; 2] = [0.04, 0.52];
const CLOSE_TO: [f32; 2] = [-0.02, -0.004];
/// A new key cuts the tails of those let go: for this long they close as fast as they can.
const CUT_S: f32 = 0.07;

/// The fade-in's time constant, and what is left of the strings at its start.
const FADE_S: f32 = 0.55;
const FADE_FLOOR: f32 = 0.01;
/// Emptying the capacitor for a new fade takes a moment, or it would click.
const EMPTY_S: f32 = 0.006;
/// The bass's own envelope, which SUSTAIN LENGTH leaves alone. It falls towards a level below nothing.
const BASS_IN_S: f32 = 0.18;
const BASS_OUT_S: f32 = 0.48;
const BASS_OUT_TO: f32 = -0.233;
/// The bass's spikes, and the filter after them.
const BASS_SPIKE_S: f32 = 100e-6;
const BASS_FILTER: (f32, f32) = (209.0, 1.45);
/// The amplifier that fades the strings and the bass loses their lowest notes.
const STRINGS_LOW_CUT_HZ: f32 = 500.0;

// Levels, as in the recordings.
const VIOLA: f32 = 0.0126;
const VIOLIN: f32 = 0.0168;
const TRUMPET: f32 = 0.00188;
const HORN: f32 = 0.00178;
const BASS: f32 = 20.0;
const OUTPUT: f32 = 0.18;
/// Without the ensemble: as loud on either side as its lines are.
const PLAIN: f32 = 1.12;

const BEND: f32 = 2.0;
const VIBRATO_HZ: f32 = 5.8;
const VIBRATO: f32 = 0.35;
/// So long after the last key has closed nothing is calculated any more.
const REST_S: f32 = 0.25;

/// How long a key sounds after it is let go.
pub fn tail_s(sustain: f32) -> f32 {
    let (tau, to) = closing(sustain);
    // down to 60 dB below; the wave's level falls more slowly than the gate's
    tau * ((1.0 - to) / (1.1e-4 - to)).ln()
}
fn closing(sustain: f32) -> (f32, f32) {
    let between = |[a, b]: [f32; 2]| a * (b / a).powf(sustain);
    (between(CLOSE_S), between(CLOSE_TO))
}

/// The tone filter of the original's second output: the bottom, a little of everything, and the very top.
#[derive(Clone)]
struct LowOutput {
    bottom: [LowPass; 2],
    top: [HighPass; 2],
}
impl LowOutput {
    fn new(sr: f32) -> Self {
        Self { bottom: [LowPass::new(1137.0, 2.12, sr), LowPass::new(801.0, 0.66, sr)], top: Default::default() }
    }
    #[inline]
    fn next(&mut self, x: f32, sr: f32) -> f32 {
        let bottom = self.bottom.iter_mut().fold(x, |x, f| f.next(x));
        let top = self.top.iter_mut().fold(x, |x, f| f.process(x, 18000.0, sr));
        bottom + top + 0.13 * x
    }
}

pub struct Strings {
    sr: f32,
    clock: Divider,
    spikes: &'static Spikes,
    /// Every key's gate, 0..1.
    gate: [f32; 128],
    /// Keys whose gate is not shut, down or not.
    open: u128,
    down: u128,
    /// Keys let go while the pedal is down.
    pedalled: u128,
    pedal: bool,
    cut_s: f32,
    fade: f32,
    /// How much longer the fade's capacitor is being emptied.
    empty_s: f32,
    /// Keys that are to end now, whatever the slider says, and the same for the bass.
    hush: u128,
    hush_bass: bool,
    /// Levels of the 8' and 4' registers now, to skip what can't be heard.
    levels: [f32; 2],
    bass_note: u8,
    bass_env: f32,
    bass_spike: [f32; 2],
    bass_filter: LowPass,
    /// The 8' filters without and with the horn's parts.
    eight: [Eight; 2],
    four: Filter<GROUPS, 1>,
    horn: bool,
    low_cut: HighPass,
    ensemble: Ensemble,
    dec: [Decimate2; 2],
    low_out: [LowOutput; 2],
    smooth: Smooth<11>,
    bend: f32,
    wheel: f32,
    vibrato: f32,
    tune: f32,
    idle_s: f32,
}

impl Strings {
    fn held(&self) -> u128 {
        self.down | self.pedalled
    }
}

impl Engine for Strings {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let sr2 = 2.0 * sr;
        Self {
            sr,
            clock: Divider::default(),
            spikes: Spikes::shared(),
            gate: [0.0; 128],
            open: 0,
            down: 0,
            pedalled: 0,
            pedal: false,
            cut_s: 0.0,
            fade: 1.0,
            empty_s: 0.0,
            hush: 0,
            hush_bass: false,
            levels: [0.0; 2],
            bass_note: LOWEST,
            bass_env: 0.0,
            bass_spike: [0.0; 2],
            bass_filter: LowPass::new(BASS_FILTER.0, BASS_FILTER.1, sr2),
            eight: [Eight::new(false, sr2), Eight::new(true, sr2)],
            four: four(sr2),
            horn: false,
            low_cut: Default::default(),
            ensemble: Ensemble::new(sr2),
            dec: Default::default(),
            low_out: [LowOutput::new(sr), LowOutput::new(sr)],
            smooth: Smooth::new(sr),
            bend: 0.0,
            wheel: 0.0,
            vibrato: 0.0,
            tune: f32::NAN,
            idle_s: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, _velocity: f32, _: &Patch) {
        let key = 1u128 << (note & 127);
        if self.held() == 0 { self.empty_s = EMPTY_S }
        self.hush &= !key;
        if self.held() & key == 0 { self.cut_s = CUT_S }
        self.down |= key;
        self.pedalled &= !key;
        self.open |= key;
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        let key = 1u128 << (note & 127);
        if self.pedal { self.pedalled |= self.down & key }
        self.down &= !key;
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        self.pedal = on;
        if !on { self.pedalled = 0 }
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        (self.down, self.pedalled, self.pedal) = (0, 0, false);
        (self.hush, self.hush_bass) = (self.open, true);
    }
    fn reset(&mut self) {
        (self.clock, self.gate, self.open, self.down, self.pedalled) = (Divider::default(), [0.0; 128], 0, 0, 0);
        (self.cut_s, self.fade, self.empty_s, self.hush, self.hush_bass, self.levels) = (0.0, 1.0, 0.0, 0, false, [0.0; 2]);
        (self.bass_note, self.bass_env, self.bass_spike) = (LOWEST, 0.0, [0.0; 2]);
        self.bass_filter.reset();
        self.eight.iter_mut().for_each(Eight::settle);
        self.four.reset();
        (self.horn, self.low_cut, self.dec) = (false, Default::default(), Default::default());
        self.ensemble.renew();
        self.low_out = [LowOutput::new(self.sr), LowOutput::new(self.sr)];
        (self.smooth, self.vibrato, self.tune, self.idle_s) = (Smooth::new(self.sr), 0.0, f32::NAN, f32::MAX);
    }
    fn sounding(&self) -> u128 {
        self.held()
    }
    fn silent(&self) -> bool {
        self.idle_s > REST_S
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let (sr, sr2) = (self.sr, 2.0 * self.sr);
        let dt = n as f32 / sr;
        let on = |b: bool, x: f32| if b { x } else { 0.0 };

        self.vibrato = (self.vibrato + VIBRATO_HZ * dt).fract();
        let tune = 0.01 * p.tune.0 + BEND * self.bend + VIBRATO * self.wheel * (TAU * self.vibrato).sin();
        if tune != self.tune {
            // over a few blocks, so that a wheel's steps don't show
            self.tune = if self.tune.is_nan() || (tune - self.tune).abs() < 1e-4 { tune } else { self.tune + (tune - self.tune) * (1.0 - (-dt / 0.004).exp()) };
            self.clock.tune(self.tune, sr2);
        }

        let held = self.held();
        let low = held & ((1 << BASS_END) - 1);
        if low != 0 { (self.bass_note, self.hush_bass) = (low.trailing_zeros() as u8, false) }
        let bass_to = if low != 0 { (1.0, BASS_IN_S) } else if self.hush_bass { (BASS_OUT_TO, CLOSE_S[0]) } else { (BASS_OUT_TO, BASS_OUT_S) };
        self.idle_s = if self.open != 0 || self.bass_env > 0.0 { 0.0 } else { self.idle_s + dt };
        let resting = self.silent();
        // Many keys leave the brass's large capacitors off their rest, for seconds. Unheard, but it must not end in a step.
        let brass = if self.idle_s > 0.1 { 0.0 } else if p.horn { HORN } else { on(p.trumpet, TRUMPET) };
        let goal = [
            on(p.viola, VIOLA), on(p.violin, VIOLIN), brass, on(p.contrabass, BASS), on(p.cello, BASS), p.bass * p.bass, p.crescendo,
            OUTPUT * p.volume * p.volume, on(!p.modulation, PLAIN), on(p.modulation, 1.0), on(p.output, 1.0),
        ];
        if resting {
            // the clock and the sweeps run on; there is nothing else to hear
            self.clock.advance(2 * n);
            if self.idle_s - dt <= REST_S { self.eight.iter_mut().for_each(Eight::settle) }
            self.smooth = Smooth::new(sr);
            left.fill(0.0);
            right.fill(0.0);
            self.ensemble.rest(2 * n, &Sweeps::CLASSIC);
            return;
        }

        // the keys, into their groups
        let mut buses = [[[0.0f32; GROUPS]; 2 * BLOCK]; 2];
        let (tau, to) = closing(p.sustain);
        let quick = (CLOSE_S[0], CLOSE_TO[0]);
        let cutting = if self.cut_s > 0.0 { u128::MAX } else { self.hush };
        self.cut_s -= dt;
        let rate = |tau: f32| 1.0 - (-1.0 / (tau * sr)).exp();
        let mut keys = self.open;
        while keys != 0 {
            let key = keys.trailing_zeros() as u8;
            keys &= keys - 1;
            let (goal, k) = match held >> key & 1 {
                1 => (1.0, rate(OPEN_S)),
                _ if cutting >> key & 1 == 1 => (quick.1, rate(quick.0)),
                _ => (to, rate(tau)),
            };
            let mut gate = [0.0f32; BLOCK];
            let mut g = self.gate[key as usize];
            for x in &mut gate[..n] {
                g = (g + (goal - g) * k).max(0.0);
                *x = g;
            }
            if g > 0.9999 { g = 1.0 }
            if g <= 0.0 { (self.open, self.hush) = (self.open & !(1 << key), self.hush & !(1 << key)) }
            let steady = self.gate[key as usize] >= 1.0 && g >= 1.0;
            self.gate[key as usize] = g;
            let group = (key.saturating_sub(LOWEST) / GROUP_KEYS).min(GROUPS as u8 - 1) as usize;
            for (bus, (note, wanted)) in buses.iter_mut().zip([(key, p.viola || p.trumpet || p.horn), (key + 12, p.violin)]) {
                // a register just switched off fades out first
                if !wanted && self.levels[(note != key) as usize] < 1e-6 { continue }
                let Some(band) = Spikes::band(self.clock.rate(note)) else { continue };
                let (mut at, step) = (self.clock.phase(note), self.clock.step(note));
                for (i, b) in bus[..2 * n].iter_mut().enumerate() {
                    b[group] += self.spikes.at(band, at, if steady { 1.0 } else { gate[i / 2] });
                    at = at.wrapping_add(step);
                }
            }
        }

        if p.horn != self.horn {
            let [plain, horn] = &mut self.eight;
            if p.horn { horn.take_over(plain) } else { plain.take_over(horn) }
            self.horn = p.horn;
        }
        // the bass, an octave apart, both from the lowest key; there is no octave below the lowest twelve notes
        let bass = [self.bass_note.checked_sub(12), Some(self.bass_note)].map(|b| b.map_or((0, 0), |b| (self.clock.phase(b), self.clock.step(b))));
        self.clock.advance(2 * n);
        let spike_fall = (-1.0 / (BASS_SPIKE_S * sr2)).exp();
        let bass_k = rate(bass_to.1);
        let (fade_k, empty_k) = (rate(FADE_S), rate(0.25 * EMPTY_S));

        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let [viola, violin, brass, contrabass, cello, bass_level, crescendo, volume, plain, wet, low_output] = self.smooth.next(&goal);
            self.bass_env = (self.bass_env + (bass_to.0 - self.bass_env) * bass_k).max(0.0);
            if self.empty_s > 0.0 {
                self.empty_s -= 1.0 / sr;
                self.fade -= self.fade * empty_k;
            } else {
                self.fade += (1.0 - self.fade) * fade_k;
            }
            let fade = (1.0 - crescendo * (1.0 - self.fade)).max(FADE_FLOOR);
            self.levels = [viola + brass, violin];
            let mut out = [[0.0f32; 2]; 2];
            for (j, out) in out.iter_mut().enumerate() {
                let at = 2 * i + j;
                for (spike, (start, step)) in self.bass_spike.iter_mut().zip(bass) {
                    *spike *= spike_fall;
                    let now = start.wrapping_add(step.wrapping_mul(at as u32 + 1));
                    if now < step { *spike += spike_fall.powf(now as f32 / step as f32) }
                }
                let spikes = contrabass * self.bass_spike[0] + cello * self.bass_spike[1];
                let bass = self.bass_filter.next(spikes) * self.bass_env * bass_level;
                let [va, br] = self.eight[self.horn as usize].process(buses[0][at]);
                let [vi] = self.four.process(buses[1][at]);
                let strings = self.low_cut.process((viola * va + violin * vi + bass) * fade, STRINGS_LOW_CUT_HZ, sr2);
                let x = strings + brass * br;
                let (a, b) = self.ensemble.next(x, &Sweeps::CLASSIC);
                *out = [wet * a + plain * x, wet * b + plain * x];
            }
            for (k, side) in [l, r].into_iter().enumerate() {
                let x = self.dec[k].process(out[0][k], out[1][k]);
                let toned = self.low_out[k].next(x, sr);
                *side = volume * (x + low_output * (toned - x));
            }
        }
    }
}

#[cfg(test)]
mod tests;
