//! The Talk-E76 sound: a voice is measured in 22 bands, and a patchboard says which of them give their level to which bands of the excitation:
//! two oscillators played from the keys or droning, noise, what comes in at the side, or the voice itself. A frequency shifter can sit at one of
//! four places, and a pitch reader lets the oscillators and the shifter follow the voice.

use synth_dsp::freq_shift::FreqShift;
use synth_dsp::notes::Allocator;
use synth_dsp::osc::{Osc, Sub};
use synth_dsp::pitch_reader::PitchReader;
use synth_dsp::vocoder::Motion;
use synth_dsp::vocoder::full::{BANDS, Levels, Listener, Speaker, centre_hz};
use synth_dsp::{Noise, Smooth};
use synth_dsp::unit::{Hz, Secs};
use synth_plugin::{BLOCK, Engine, READINGS};

pub const OSCS: usize = 2;
/// The oscillators, the two from outside, and noise.
const SOURCES: usize = OSCS + 3;
const VOICES: usize = 8;
/// The key that plays the FREQUENCY dials' own pitch.
const MIDDLE_C: u8 = 60;
const ATTACK_S: f32 = 0.004;
const RELEASE_S: f32 = 0.05;
/// How fast a gate opens or shuts for voiced and unvoiced sounds.
const GATE_S: f32 = 0.003;
const BEND: f32 = 2.0;
/// How many octaves the wheel raises what listens to it.
const WHEEL_OCTAVES: f32 = 2.0;
/// Full PITCH knob: this many octaves for each octave of the voice.
pub const MOST_FOLLOW: f32 = 2.2;
/// A meter's time constant upwards: it gets there in about 10 ms.
const METER_S: f32 = 0.004;
/// Moving a pin, or the shifter, fades from the old patch to the new one.
const REPATCH_S: f32 = 0.012;
/// What of the voice and of the excitation comes through beside the bands, and what is left of either with the squelch.
const BREAKTHROUGH: [f32; 2] = [0.003_162_3, 0.001];
const SQUELCHED: f32 = 0.000_316_2;

// Levels, set so that a chord is as loud as a track from another synth would be, and the test voice comes out about as loud as it went in.
const RAMP: f32 = 0.094;
const SQUARE: f32 = 0.066;
const NOISE: f32 = 0.22;
const VOCODER: f32 = 16.0;
/// What each band of the excitation is turned down by, so that the test voice comes out about as bright as it went in: higher bands are wider and hold
/// more, both of the voice and of the excitation. The highest has no upper edge and holds more still. The original's own balance isn't known.
fn balance(band: usize) -> f32 {
    let slope = (1000.0 / centre_hz(band)).powf(0.5);
    if band == BANDS - 1 { 0.5 * slope } else { slope }
}

/// When a source sounds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gate {
    Off,
    On,
    Voiced,
    Unvoiced,
}
impl Gate {
    /// How far it is open always, on voiced sounds, and on unvoiced ones.
    fn open(self) -> [f32; 3] {
        [Gate::On, Gate::Voiced, Gate::Unvoiced].map(|g| (self == g) as u8 as f32)
    }
}

#[derive(Clone, Copy)]
pub struct OscPatch {
    pub pitch: Hz,
    /// Octaves for each octave that the voice moves away from the pitch reader's zero.
    pub follow: f32,
    pub wheel: bool,
    pub keys: bool,
    pub square: bool,
    pub gate: Gate,
    pub level: f32,
}

#[derive(Clone, Copy)]
pub struct ShiftPatch {
    pub on: bool,
    pub by: Hz,
    pub follow: f32,
    pub wheel: bool,
    /// 0 only the down mix, 1 only the up mix.
    pub pan: f32,
    /// Each from the pure sound to the shifted one.
    pub up: f32,
    pub down: f32,
    pub squelch: f32,
    /// 0 the voice and 1 the excitation, both before the bands; 2 after the bands; 3 after the mixer.
    pub at: u8,
}

#[derive(Clone, Copy)]
pub struct Patch {
    /// Levels are knobs, 0..1.
    pub speech: f32,
    pub squelch: bool,
    /// The mixer gets the voice through the level knobs, as from an equaliser.
    pub equalised: bool,
    pub loose: bool,
    pub quality: Hz,
    pub zero: Hz,
    pub slew: f32,
    pub run: bool,
    pub slew_wheel: f32,
    pub osc: [OscPatch; OSCS],
    /// What comes in at the side, and the voice itself.
    pub outside: [(f32, Gate); 2],
    pub noise: f32,
    pub noise_gate: Gate,
    pub colour: Hz,
    /// Voice, excitation and vocoder; then all of it.
    pub mix: [f32; 3],
    pub volume: f32,
    pub shift: ShiftPatch,
    pub spread: f32,
    pub glide: Secs,
    pub levels: Levels,
    /// For each band of the excitation, the bands of the voice that open it, the lowest band in the lowest bit.
    pub pins: [u32; BANDS],
}

/// A level knob: 0 dB at 7, and 6 dB more at the top.
fn knob(v: f32) -> f32 {
    let v = v / 0.7;
    v * v
}

#[derive(Clone)]
struct Voice {
    osc: [Osc; OSCS],
    /// Where the pitch is on its way to the note, in semitones.
    at: f32,
    note: u8,
    open: bool,
    env: f32,
}

/// A peak programme meter: 10 ms up, and 24 dB down in 2.5 s.
#[derive(Clone, Copy, Default)]
struct Ppm(f32);
impl Ppm {
    #[inline]
    fn next(&mut self, x: f32, up: f32, down: f32) {
        let x = x.abs();
        self.0 = if x > self.0 { self.0 + (x - self.0) * up } else { self.0 * down };
    }
    /// 0..1 over the scale, where 1 to 7 are 4 dB apart and 4 is 18 dB below full scale.
    fn place(self) -> f32 {
        ((20.0 * self.0.max(1e-6).log10() + 34.0) / 32.0).clamp(0.0, 1.0)
    }
}

/// The shifter where it stands. It fades out before it is moved.
struct Shifter {
    core: FreqShift,
    at: u8,
    /// How far it is faded in.
    share: f32,
    follower: f32,
    gate: f32,
}
impl Shifter {
    /// Anew at this place, with nothing left of what it heard before.
    fn start(&mut self, at: u8) {
        self.at = at;
        self.core.clear();
        (self.follower, self.gate) = (0.0, 1.0);
    }
    /// What goes on from place `here`.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn next(&mut self, here: u8, x: f32, hz: f32, pan: f32, up: f32, down: f32, squelch: f32, dt: f32) -> f32 {
        if here != self.at || self.share <= 0.0 { return x }
        let s = self.core.next(x, hz);
        let mixed = pan * (s.level + up * (s.up - s.level)) + (1.0 - pan) * (s.level + down * (s.down - s.level));
        // the squelch shuts it in the pauses, from 70 to 20 dB below full scale
        self.follower = (self.follower - self.follower * 20.0 * dt).max(x.abs());
        let open = squelch < 1e-3 || self.follower > 10f32.powf(-3.5 + 2.5 * squelch);
        self.gate += (open as u8 as f32 - self.gate) * dt / if open { 0.002 } else { 0.03 };
        x + self.share * (mixed * self.gate - x)
    }
}

pub struct Vocoder {
    sr: f32,
    main: [f32; BLOCK],
    side: [f32; BLOCK],
    listener: Listener,
    speaker: Speaker,
    reader: PitchReader,
    shifter: Shifter,
    noise: Noise,
    colour: f32,
    alloc: Allocator,
    voices: [Voice; VOICES],
    /// The oscillators while no key plays them.
    drone: Voice,
    /// The key before, from which a new one slides.
    last: Option<u8>,
    /// Keys down, for the panel.
    down: u128,
    knobs: Smooth<17>,
    dials: Smooth<{ 5 * OSCS }>,
    /// For each source, how loud it is always, on voiced sounds and on unvoiced ones.
    gates: Smooth<{ 3 * SOURCES }>,
    levels: Smooth<BANDS>,
    balance: Levels,
    /// How far the gates for voiced and unvoiced sounds are open.
    voiced: f32,
    pins: [[u32; BANDS]; 2],
    /// 1 when the new pins have taken over.
    repatch: f32,
    loose: bool,
    fresh: bool,
    bend: f32,
    wheel: f32,
    meters: [Ppm; 3],
    frozen: bool,
    quiet_s: f32,
}

/// Several pins in one column add up.
fn pinned(levels: &Levels, pins: &[u32; BANDS]) -> Levels {
    pins.map(|mut p| {
        let mut sum = 0.0;
        while p != 0 {
            sum += levels.get(p.trailing_zeros() as usize).copied().unwrap_or(0.0);
            p &= p - 1;
        }
        sum
    })
}
/// A sound that isn't a number would stay in the filters for good.
fn safe(x: f32) -> f32 {
    if x.is_finite() { x.clamp(-8.0, 8.0) } else { 0.0 }
}

impl Vocoder {
    fn release(&mut self, voices: u32) {
        for (i, v) in self.voices.iter_mut().enumerate() { if voices >> i & 1 == 1 { v.open = false } }
    }
}

const MIDDLE_HZ: f32 = 261.625_58;
fn voice(i: usize) -> Voice {
    Voice {
        // each starts at its own place in the cycle, so that a chord's edges don't fall together
        osc: [0.0, 0.37].map(|p| Osc::at_phase((p + i as f32 * 0.618).fract())),
        at: MIDDLE_C as f32, note: MIDDLE_C, open: false, env: 0.0,
    }
}

impl Engine for Vocoder {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        Self {
            sr,
            main: [0.0; BLOCK],
            side: [0.0; BLOCK],
            listener: Listener::new(sr),
            speaker: Speaker::new(sr),
            reader: PitchReader::new(MIDDLE_HZ, sr),
            shifter: Shifter { core: FreqShift::new(sr), at: 0, share: 0.0, follower: 0.0, gate: 1.0 },
            noise: Noise::new(2000),
            colour: 0.0,
            alloc: Allocator::new(VOICES),
            voices: std::array::from_fn(voice),
            drone: Voice { env: 1.0, open: true, ..voice(VOICES) },
            last: None,
            down: 0,
            knobs: Smooth::new(sr),
            dials: Smooth::new(sr),
            gates: Smooth::new(sr),
            levels: Smooth::new(sr),
            balance: std::array::from_fn(balance),
            voiced: 1.0,
            pins: [[0; BANDS]; 2],
            repatch: 1.0,
            loose: false,
            fresh: true,
            bend: 0.0,
            wheel: 0.0,
            meters: [Ppm::default(); 3],
            frozen: false,
            quiet_s: 1.0,
        }
    }

    fn note_on(&mut self, note: u8, _: f32, p: &Patch) {
        self.down |= 1 << note;
        let i = self.alloc.on(note);
        let v = &mut self.voices[i];
        // a silent voice starts on the note, or with glide on the one before
        if v.env < 1e-3 { v.at = self.last.filter(|_| p.glide.0 >= 1e-3).unwrap_or(note) as f32 }
        self.last = Some(note);
        (v.note, v.open) = (note, true);
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        self.down &= !(1 << note);
        let gone = self.alloc.off(note);
        self.release(gone);
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        let gone = self.alloc.pedal(on);
        self.release(gone);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.alloc.clear();
        self.down = 0;
        self.release(!0);
    }
    fn reset(&mut self) {
        self.alloc.clear();
        (self.voices, self.drone) = (std::array::from_fn(voice), Voice { env: 1.0, open: true, ..voice(VOICES) });
        (self.main, self.side, self.last, self.down) = ([0.0; BLOCK], [0.0; BLOCK], None, 0);
        // what is frozen stays: it can't come back by itself
        if !self.frozen { self.listener.clear() }
        self.speaker.clear();
        self.reader = PitchReader::new(MIDDLE_HZ, self.sr);
        self.shifter.start(0);
        self.shifter.share = 0.0;
        (self.noise, self.colour, self.voiced, self.meters) = (Noise::new(2000), 0.0, 1.0, [Ppm::default(); 3]);
        (self.knobs, self.dials, self.gates, self.levels) = (Smooth::new(self.sr), Smooth::new(self.sr), Smooth::new(self.sr), Smooth::new(self.sr));
        (self.repatch, self.fresh, self.quiet_s) = (1.0, true, 1.0);
    }
    fn hear(&mut self, main: &[f32], side: &[f32]) {
        for (to, from) in [(&mut self.main, main), (&mut self.side, side)] {
            for (t, x) in to.iter_mut().zip(from) { *t = safe(*x) }
        }
    }
    /// The lamps (1 voiced, 2 unvoiced, 4 frozen); the three needles, seven bits each; and the bands' lamps, two bits each, the lowest band in the
    /// lowest bits, eleven bands in each of the last two. All are whole numbers that a float holds exactly.
    fn readings(&self) -> [f32; READINGS] {
        let lamps = (if self.listener.voiced() { 1 } else { 2 }) | (self.frozen as u8) << 2;
        let needles = self.meters.iter().rev().fold(0u32, |a, m| a << 7 | (m.place() * 127.0).round() as u32);
        let bright = |l: &f32| [0.0015, 0.006, 0.024].iter().filter(|t| *l > **t).count() as u32;
        let lit = |l: &[f32]| l.iter().rev().fold(0u32, |a, l| a << 2 | bright(l)) as f32;
        let (low, high) = self.listener.levels().split_at(BANDS / 2);
        [lamps as f32, needles as f32, lit(low), lit(high)]
    }
    fn latency(&self, _: &Self::Patch) -> f32 {
        0.0
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let dt = 1.0 / self.sr;
        let k = |s: f32| 1.0 - (-dt / s).exp();
        let (attack, release, gate, up) = (k(ATTACK_S), k(RELEASE_S), k(GATE_S), k(METER_S));
        // 24 dB in 2.5 s
        let fall = (-dt * 24.0 / 2.5 / 8.686).exp();
        let glide = if p.glide.0 < 1e-3 { 1.0 } else { k(p.glide.0 / 3.0) };
        if self.loose != p.loose {
            self.loose = p.loose;
            self.listener.loosen(p.loose);
            self.speaker.loosen(p.loose);
        }
        if self.fresh { (self.pins, self.fresh) = ([p.pins; 2], false) }

        // the knob's 0 is a freeze too, as on the original
        let speed = p.slew * (1.0 - p.slew_wheel * self.wheel);
        let motion = Motion { speed, quick_rise: false, freeze: !p.run || speed < 1e-3 };
        self.frozen = motion.freeze;

        let on = |x: bool| x as u8 as f32;
        let knobs = [
            knob(p.speech), on(p.squelch), on(p.equalised), knob(p.mix[0]), knob(p.mix[1]), knob(p.mix[2]), knob(p.volume),
            p.shift.pan, p.shift.up, p.shift.down, p.shift.by.0, p.shift.follow, on(p.shift.wheel),
            p.spread, p.colour.0.max(20.0).log2(), self.wheel, p.zero.0.max(1.0).log2(),
        ];
        let dials: [f32; 5 * OSCS] = std::array::from_fn(|i| {
            let o = &p.osc[i / 5];
            [o.pitch.0.max(0.1).log2(), o.follow, on(o.wheel), on(o.keys), on(o.square)][i % 5]
        });
        let sources = [(p.osc[0].level, p.osc[0].gate), (p.osc[1].level, p.osc[1].gate), p.outside[0], p.outside[1], (p.noise, p.noise_gate)];
        let gates: [f32; 3 * SOURCES] = std::array::from_fn(|i| { let (level, gate) = sources[i / 3]; knob(level) * gate.open()[i % 3] });
        let levels = p.levels.map(knob);

        let mut peak = 0.0f32;
        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let [speech, squelch, equalised, to_speech, to_excitation, to_vocoder, volume, pan, shift_up, shift_down, shift_hz, shift_follow, shift_wheel, spread, colour, wheel, zero] = self.knobs.next(&knobs);
            let dial = self.dials.next(&dials);
            let gates = self.gates.next(&gates);
            let levels = self.levels.next(&levels);

            let plain = speech * self.main[i];
            self.reader.next(plain, p.quality.0, self.listener.voiced());
            // how far the voice is from the reader's zero, in octaves
            let sung = self.reader.octaves() - zero;

            // the shifter: it moves while it is faded out
            if p.shift.on && self.shifter.share <= 0.0 { self.shifter.start(p.shift.at) }
            let stays = p.shift.on && p.shift.at == self.shifter.at;
            self.shifter.share = (self.shifter.share + if stays { dt } else { -dt } / REPATCH_S).clamp(0.0, 1.0);
            let hz = (shift_hz * (shift_follow * sung + shift_wheel * wheel * WHEEL_OCTAVES).min(10.0).exp2()).min(5000.0);
            let shifter = &mut self.shifter;
            let mut shift = |here: u8, x: f32| shifter.next(here, x, hz, pan, shift_up, shift_down, p.shift.squelch, dt);

            let voice = shift(0, plain);
            self.listener.next(voice, &motion);
            self.voiced += (on(self.listener.voiced()) - self.voiced) * gate;
            let opened = |n: usize| gates[3 * n] + gates[3 * n + 1] * self.voiced + gates[3 * n + 2] * (1.0 - self.voiced);

            // the oscillators: a key plays its distance from middle C away from the dial's pitch
            let base: [f32; OSCS] = std::array::from_fn(|o| {
                let d = &dial[5 * o..];
                let octaves = d[0] + d[1] * sung + d[2] * wheel * WHEEL_OCTAVES + self.bend * BEND / 12.0;
                octaves.clamp(-6.0, 15.0)
            });
            let mut tones = [[0.0; 2]; OSCS];
            let heard: [bool; OSCS] = std::array::from_fn(|o| opened(o) > 1e-6);
            for (n, v) in self.voices.iter_mut().chain([&mut self.drone]).enumerate() {
                let drone = n == VOICES;
                let goal = on(v.open);
                v.env += (goal - v.env) * if goal > v.env { attack } else { release };
                if v.env < 1e-5 { continue }
                v.at += (v.note as f32 - v.at) * glide;
                for o in 0..OSCS {
                    let share = v.env * if drone { 1.0 - dial[5 * o + 3] } else { dial[5 * o + 3] };
                    if !heard[o] || share < 1e-5 { continue }
                    let away = if drone { 0.0 } else { spread * (v.at - MIDDLE_C as f32) / 12.0 };
                    let w = v.osc[o].next(((base[o] + away).exp2() * dt).min(0.45), 0.5, Sub::Oct1);
                    tones[o][0] += share * w.saw;
                    tones[o][1] += share * w.pulse;
                }
            }
            // one pole down: like a ramp's harmonics, which is what the lift before the bands is for
            let dull = 1.0 - (-std::f32::consts::TAU * colour.exp2() * dt).exp();
            self.colour += (self.noise.next() - self.colour) * dull;
            // about as loud at any setting
            let hiss = NOISE * self.colour * ((2.0 - dull) / dull).sqrt().min(40.0);
            let tone = |o: usize| { let square = dial[5 * o + 4]; (1.0 - square) * RAMP * tones[o][0] + square * SQUARE * tones[o][1] };
            let sources = opened(0) * tone(0) + opened(1) * tone(1) + opened(2) * self.side[i] + opened(3) * voice + opened(4) * hiss;
            let excitation = shift(1, sources);

            if self.repatch >= 1.0 && self.pins[1] != p.pins {
                self.pins = [self.pins[1], p.pins];
                self.repatch = 0.0;
            }
            let mut open = pinned(self.listener.levels(), &self.pins[1]);
            if self.repatch < 1.0 {
                let old = pinned(self.listener.levels(), &self.pins[0]);
                for (l, o) in open.iter_mut().zip(&old) { *l = o + (*l - o) * self.repatch }
                self.repatch += dt / REPATCH_S;
            }
            for ((l, k), b) in open.iter_mut().zip(&levels).zip(&self.balance) { *l *= k * b }
            let through = BREAKTHROUGH.map(|b| b + (SQUELCHED - b) * squelch);
            let bands = VOCODER * self.speaker.next(excitation, &open) + through[0] * voice + through[1] * excitation;
            let vocoder = shift(2, bands);

            // the voice goes round the bands or through them
            let straight = if equalised > 1e-4 { voice + equalised * (self.listener.equalised(&levels) - voice) } else { voice };
            let mixed = to_speech * straight + to_excitation * excitation + to_vocoder * vocoder;
            let out = volume * shift(3, mixed);
            for (m, x) in self.meters.iter_mut().zip([voice, excitation, out]) { m.next(x, up, fall) }
            peak = peak.max(out.abs());
            (*l, *r) = (out, out);
        }
        self.quiet_s = if peak < 1e-5 { self.quiet_s + left.len() as f32 * dt } else { 0.0 };
    }
    fn sounding(&self) -> u128 {
        self.down
    }
    fn silent(&self) -> bool {
        self.quiet_s > 0.5
    }
}

#[cfg(test)]
mod tests;
