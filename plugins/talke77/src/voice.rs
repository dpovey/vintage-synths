//! The Talk-E77 sound: a voice is measured in 16 bands, and what is to speak, the excitation, is given those levels: oscillators played
//! from the keys or droning, noise, and whatever comes in at the side.

use synth_dsp::notes::Allocator;
use synth_dsp::osc::{Osc, Sub};
use synth_dsp::vocoder::bands::Shelf;
use synth_dsp::vocoder::{BANDS, Hiss, Levels, Listener, Motion, Speaker, Stuffer};
use synth_dsp::{Noise, Smooth};
use synth_dsp::unit::{Cents, Hz, Secs};
use synth_plugin::{BLOCK, Engine, READINGS};

const VOICES: usize = 8;
/// What is smoothed besides the bands' levels.
const KNOBS: usize = 19;
/// The key that plays the PITCH knob's own pitch.
const MIDDLE_C: u8 = 60;
/// How long the oscillator's pulse is, whatever its pitch.
const PULSE_S: f32 = 0.00026;
const ATTACK_S: f32 = 0.004;
const RELEASE_S: f32 = 0.05;
/// How fast a gate opens or shuts for voiced and unvoiced sounds.
const GATE_S: f32 = 0.003;
const BEND: f32 = 2.0;
/// How far the lowest band can push the pitch, for a full-scale level in it.
const VARY_HZ: f32 = 400.0;
/// The time constants of the pause stuffer's fade in.
const STUFF_S: [f32; 2] = [0.7, 0.1];
/// Moving a pin fades from the old patch to the new one.
const REPATCH_S: f32 = 0.012;

// Levels, set so that a chord is as loud as a track from another synth would be, and the test voice comes out about as loud as it went in.
const PULSE: f32 = 0.16;
const SAW: f32 = 0.094;
const NOISE: f32 = 0.44;
const VOCODER: f32 = 16.0;
/// The meter's 0, as a mean level, and how fast it moves.
const METER_ZERO: f32 = 0.09;
const METER_S: f32 = 0.12;

/// The lift before the bands suits a sound whose harmonics fall away, like a saw. A pulse and noise have as much treble as bass, so they lose 12 dB of it.
fn mellow(sr: f32) -> Shelf {
    Shelf::new(1.0, 1400.0, 350.0, sr)
}

/// When a source inside sounds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gate {
    /// With the voice: the oscillator while it is voiced, the noise while it is not.
    Voice,
    Off,
    On,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Select {
    Speech,
    Vocoder,
    Excitation,
}

#[derive(Clone, Copy)]
pub struct Patch {
    /// Knobs, 0..1, unless they say otherwise.
    pub speech: f32,
    pub meter_excitation: bool,
    pub excitation: f32,
    pub s_generator: bool,
    pub noise: f32,
    pub noise_gate: Gate,
    pub osc: f32,
    pub osc_gate: Gate,
    pub pitch: Hz,
    pub vary: bool,
    pub motion: Motion,
    pub stuff: bool,
    pub stuff_speech: bool,
    pub stuff_fast: bool,
    pub output: Select,
    pub swell_speech: bool,
    pub drone: bool,
    pub saw: bool,
    pub detune: Cents,
    pub glide: Secs,
    pub volume: f32,
    pub levels: Levels,
    /// For each band of the excitation, the band of the voice that opens it, from 1, or 0 for none.
    pub pins: [u8; BANDS],
}

/// A level knob: 0 dB at 7, and 6 dB more at the top.
fn knob(v: f32) -> f32 {
    let v = v / 0.7;
    v * v
}

#[derive(Clone)]
struct Voice {
    osc: [Osc; 2],
    /// Where the pitch is on its way to the note, in semitones.
    at: f32,
    note: u8,
    open: bool,
    env: f32,
}

pub struct Vocoder {
    sr: f32,
    main: [f32; BLOCK],
    side: [f32; BLOCK],
    listener: Listener,
    speaker: Speaker,
    hiss: Hiss,
    stuffer: Stuffer,
    noise: Noise,
    /// For the pulses, and for the noise.
    mellow: [Shelf; 2],
    alloc: Allocator,
    voices: [Voice; VOICES],
    /// Sounds all the time when it is chosen, at the last key played.
    drone: Voice,
    /// The key before, from which a new one slides.
    last: Option<u8>,
    /// Keys down, for the panel.
    down: u128,
    smooth: Smooth<{ KNOBS + BANDS }>,
    /// How far the gates for voiced and unvoiced sounds are open.
    voiced: f32,
    pins: [[u8; BANDS]; 2],
    /// 1 when the new pins have taken over.
    repatch: f32,
    fresh: bool,
    bend: f32,
    wheel: f32,
    meter: f32,
    motion: Motion,
    quiet_s: f32,
}

fn pinned(levels: &Levels, pins: &[u8; BANDS]) -> Levels {
    pins.map(|p| if p == 0 { 0.0 } else { levels[(p as usize - 1).min(BANDS - 1)] })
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

fn voice(i: usize) -> Voice {
    Voice {
        // each starts at its own place in the cycle, so that a chord's pulses don't fall together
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
            hiss: Hiss::new(sr),
            stuffer: Stuffer::new(sr),
            noise: Noise::new(2000),
            mellow: [mellow(sr), mellow(sr)],
            alloc: Allocator::new(VOICES),
            voices: std::array::from_fn(voice),
            drone: voice(0),
            last: None,
            down: 0,
            smooth: Smooth::new(sr),
            voiced: 1.0,
            pins: [[0; BANDS]; 2],
            repatch: 1.0,
            fresh: true,
            bend: 0.0,
            wheel: 0.0,
            meter: 0.0,
            motion: Motion { speed: 1.0, quick_rise: false, freeze: false },
            quiet_s: 1.0,
        }
    }

    fn note_on(&mut self, note: u8, _: f32, p: &Patch) {
        self.down |= 1 << note;
        self.drone.note = note;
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
        (self.voices, self.drone) = (std::array::from_fn(voice), voice(0));
        (self.main, self.side, self.last, self.down) = ([0.0; BLOCK], [0.0; BLOCK], None, 0);
        // what is frozen stays: it can't come back by itself
        if !self.motion.freeze { self.listener.clear() }
        self.speaker.clear();
        self.hiss.clear();
        self.stuffer.clear();
        for m in &mut self.mellow { m.clear() }
        (self.noise, self.smooth, self.voiced) = (Noise::new(2000), Smooth::new(self.sr), 1.0);
        (self.repatch, self.fresh, self.meter, self.quiet_s) = (1.0, true, 0.0, 1.0);
    }
    fn hear(&mut self, main: &[f32], side: &[f32]) {
        for (to, from) in [(&mut self.main, main), (&mut self.side, side)] {
            for (t, x) in to.iter_mut().zip(from) { *t = safe(*x) }
        }
    }
    /// The lamps (1 voiced, 2 unvoiced, 4 frozen), and the needle: 0..1 over a VU meter's scale, which goes by level and not by dB, in
    /// steps too small to see.
    fn readings(&self) -> [f32; READINGS] {
        let lamps = (if self.listener.voiced() { 1 } else { 2 }) | (self.motion.freeze as u8) << 2;
        [lamps as f32, ((self.meter / METER_ZERO * 0.7).min(1.0) * 150.0).floor() / 150.0, 0.0, 0.0]
    }
    fn latency(&self, _: &Self::Patch) -> f32 {
        0.0
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let dt = 1.0 / self.sr;
        let k = |s: f32| 1.0 - (-dt / s).exp();
        let (attack, release, gate, metering) = (k(ATTACK_S), k(RELEASE_S), k(GATE_S), k(METER_S));
        let glide = if p.glide.0 < 1e-3 { 1.0 } else { k(p.glide.0 / 3.0) };
        self.motion = p.motion;
        if self.fresh { (self.pins, self.fresh) = ([p.pins; 2], false) }

        let on = |x: bool| x as u8 as f32;
        let select = |s: Select| on(p.output == s);
        let detune = p.detune.0 / 1200.0;
        let twin = (p.detune.0 / 3.0).min(1.0);
        let mut goal = [0.0; KNOBS + BANDS];
        goal[..KNOBS].copy_from_slice(&[
            knob(p.speech), knob(p.excitation), knob(p.noise), knob(p.osc), p.pitch.0.max(1.0).log2(), knob(p.volume),
            select(Select::Speech), select(Select::Vocoder), select(Select::Excitation), self.wheel,
            on(p.s_generator), on(p.stuff), on(p.stuff_speech), on(p.swell_speech), on(p.saw),
            on(p.osc_gate == Gate::On), on(p.osc_gate == Gate::Voice), on(p.noise_gate == Gate::On), on(p.noise_gate == Gate::Voice),
        ]);
        goal[KNOBS..].copy_from_slice(&p.levels.map(knob));

        let mut peak = 0.0f32;
        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let s = self.smooth.next(&goal);
            let [speech, excitation, noise, osc, pitch, volume, to_speech, to_vocoder, to_excitation, wheel, s_generator, stuff, stuff_speech, swell_speech, saw, osc_on, osc_gated, noise_on, noise_gated] = *s.first_chunk().unwrap();
            let voice = speech * self.main[i];
            self.listener.next(voice, &p.motion);
            self.voiced += (on(self.listener.voiced()) - self.voiced) * gate;

            // the oscillators: a key plays its distance from middle C away from the knob's pitch
            let knob_hz = pitch.exp2();
            let pushed = if p.vary { 1.0 + VARY_HZ * self.listener.levels()[0] / knob_hz } else { 1.0 };
            let base = knob_hz * pushed * dt * (self.bend * BEND / 12.0).exp2();
            let (mut saws, mut pulses) = (0.0, 0.0);
            self.drone.open = p.drone;
            for (n, v) in self.voices.iter_mut().chain([&mut self.drone]).enumerate() {
                let goal = on(v.open && (n == VOICES || !p.drone));
                v.env += (goal - v.env) * if goal > v.env { attack } else { release };
                if v.env < 1e-5 { continue }
                v.at += (v.note as f32 - v.at) * glide;
                let step = base * ((v.at - MIDDLE_C as f32) / 12.0).exp2();
                let mut sound = |o: usize, step: f32| {
                    let width = (PULSE_S / dt * step).max(2.0 * step).min(0.5);
                    let w = v.osc[o].next(step, width, Sub::Oct1);
                    [w.saw, w.pulse]
                };
                let both = if twin > 0.0 {
                    let (a, b) = (sound(0, step * (-0.5 * detune).exp2()), sound(1, step * (0.5 * detune).exp2()));
                    let even = 1.0 / (1.0 + twin * twin).sqrt();
                    [0, 1].map(|w| (a[w] + twin * b[w]) * even)
                } else { sound(0, step) };
                saws += v.env * both[0];
                pulses += v.env * both[1];
            }
            let tone = saw * SAW * saws + (1.0 - saw) * PULSE * self.mellow[0].next(pulses);
            let noise_sound = NOISE * self.mellow[1].next(self.noise.next());
            let outside = excitation * self.side[i];
            let unvoiced = 1.0 - self.voiced;
            let s_sound = 4.0 * s_generator * unvoiced * self.hiss.next(outside);
            let sources = outside + s_sound
                + osc * (osc_on + osc_gated * self.voiced) * tone
                + noise * (noise_on + noise_gated * unvoiced) * noise_sound;

            if self.repatch >= 1.0 && self.pins[1] != p.pins {
                self.pins = [self.pins[1], p.pins];
                self.repatch = 0.0;
            }
            let mut levels = pinned(self.listener.levels(), &self.pins[1]);
            if self.repatch < 1.0 {
                let old = pinned(self.listener.levels(), &self.pins[0]);
                for (l, o) in levels.iter_mut().zip(&old) { *l = o + (*l - o) * self.repatch }
                self.repatch += dt / REPATCH_S;
            }
            for (l, k) in levels.iter_mut().zip(&s[KNOBS..]) { *l *= k }
            let mut out = VOCODER * self.speaker.next(sources, &levels);
            let gap = self.stuffer.next(out, STUFF_S[p.stuff_fast as usize]);
            let either = |speech: f32| sources + speech * (voice - sources);
            out += stuff * gap * either(stuff_speech);

            let out = to_vocoder * out + to_speech * voice + to_excitation * sources;
            let out = volume * (out + wheel * (either(swell_speech) - out));
            self.meter += (if p.meter_excitation { sources } else { voice }.abs() - self.meter) * metering;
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
