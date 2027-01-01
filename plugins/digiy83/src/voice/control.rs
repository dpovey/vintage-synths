//! The original's processor: what it works out at every tick from the keys, the wheels, the LFO and the pitch envelope.

use super::{Patch, VOICES, key_pitch, scaled};

/// The key the scales and the pitch are read at.
pub fn key(note: u8, p: &Patch) -> i32 {
    note as i32 + p.transpose as i32
}

/// Speeds of the pitch envelope and of portamento at these panel values, with straight lines between them.
const SPEEDS: [(u8, i32); 13] = [
    (0, 1), (30, 18), (50, 41), (60, 58), (70, 79), (75, 94), (80, 115), (85, 141), (90, 171), (94, 202), (95, 211), (98, 254), (99, 255),
];
fn speed(v: u8) -> i32 {
    let v = v.min(99);
    let n = SPEEDS.iter().position(|s| s.0 >= v).unwrap_or(0).max(1);
    let ((v0, s0), (v1, s1)) = (SPEEDS[n - 1], SPEEDS[n]);
    s0 + ((s1 - s0) * (v - v0) as i32 * 2 + (v1 - v0) as i32) / ((v1 - v0) as i32 * 2)
}

/// A pitch envelope level in 1/4096 octave: 50 is none, and only the ends reach four octaves.
fn pitch_level(v: u8) -> i32 {
    const LOW: [i32; 17] = [0, 12, 24, 33, 43, 52, 60, 67, 72, 76, 79, 82, 85, 87, 89, 91, 93];
    const HIGH: [i32; 14] = [166, 168, 171, 174, 177, 181, 186, 193, 201, 210, 220, 231, 243, 255];
    let v = v.min(99) as usize;
    let steps = if v < 17 { LOW[v] } else if v < 86 { v as i32 + 78 } else { HIGH[v - 86] };
    (steps - 128) * 128
}

fn toward(from: i32, to: i32, by: i32) -> i32 {
    if from < to { (from + by).min(to) } else { (from - by).max(to) }
}

/// What one voice's pitch does.
#[derive(Clone, Copy, Default)]
struct Glide {
    target: i32,
    now: i32,
    /// The pitch envelope.
    bend: i32,
    stage: usize,
    /// Its key is down.
    down: bool,
}

pub struct Control {
    pub bend: f32,
    /// Mod wheel, foot, breath, aftertouch: 0..1.
    pub inputs: [f32; 4],
    /// The portamento pedal. As on the original, portamento works when there is none.
    pub porta_pedal: bool,
    /// For every voice, in 1/16384 octave: the bend and the LFO.
    pub pitch_mod: i32,
    /// Attenuation for operators that take all of it, 3/16 dB a step.
    pub amp_mod: i32,

    odd: bool,
    phase: u16,
    /// -128..127
    lfo: i32,
    random: u8,
    delay: u32,
    fade: i32,
    glides: [Glide; VOICES],
    /// Where the last key was, for the next one to glide from.
    last: Option<i32>,
    glissando: bool,

    /// Mono: the keys down, whether the highest of them sounds, and the one that does.
    keys: u128,
    highest: bool,
    current: u8,
    pedal: bool,
    /// Keys are up but the pedal holds the note.
    kept: bool,

    lfo_step: i32,
    delay_step: u32,
    porta: i32,
    pitch_rates: [i32; 4],
    pitch_levels: [i32; 4],
}

impl Default for Control {
    fn default() -> Self {
        Self {
            bend: 0.0, inputs: [0.0; 4], porta_pedal: true, pitch_mod: 0, amp_mod: 0,
            odd: false, phase: 0, lfo: 0, random: 0, delay: 0, fade: 0, glides: Default::default(), last: None, glissando: false,
            keys: 0, highest: true, current: 0, pedal: false, kept: false,
            lfo_step: 0, delay_step: 0, porta: 255, pitch_rates: [0; 4], pitch_levels: [0; 4],
        }
    }
}

impl Control {
    pub fn set(&mut self, p: &Patch) {
        let v = scaled(p.lfo_speed).max(1);
        // the last third of the travel speeds up
        self.lfo_step = v * if v < 160 { 11 } else { 11 + (v - 160) / 4 };
        let d = 99 - p.lfo_delay.min(99) as u32;
        self.delay_step = ((d & 15 | 16) << 9) >> (7 - (d >> 4));
        self.porta = speed(99 - p.porta_time.min(99));
        self.glissando = p.glissando;
        self.pitch_rates = p.pitch_rates.map(speed);
        self.pitch_levels = p.pitch_levels.map(pitch_level);
        self.modulate(p);
    }

    /// Lets go of every key.
    pub fn clear(&mut self) {
        (self.keys, self.kept) = (0, false);
        self.glides.iter_mut().for_each(|g| (g.stage, g.down) = (3, false));
    }

    /// As a new one, but for what the player's hands and feet do.
    pub fn renew(&mut self) {
        *self = Self { bend: self.bend, inputs: self.inputs, porta_pedal: self.porta_pedal, pedal: self.pedal, ..Self::default() };
    }

    /// Above A4 in 1/4096 octave, modulation apart.
    pub fn pitch(&self, v: usize) -> i32 {
        let g = &self.glides[v];
        // glissando passes over the keys
        let at = if self.glissando && g.now != g.target {
            let k = 69 + (g.now * 12).div_euclid(4096);
            if key_pitch(k + 1) <= g.now { key_pitch(k + 1) } else { key_pitch(k) }
        } else { g.now };
        at + g.bend
    }
    /// The key that sounds in mono.
    pub fn current(&self) -> u8 {
        self.current
    }

    fn glides(&self) -> bool {
        self.porta < 255 && self.porta_pedal
    }

    fn strike(&mut self, v: usize, p: &Patch) {
        self.glides[v].bend = self.pitch_levels[3];
        (self.glides[v].stage, self.glides[v].down) = (0, true);
        if p.lfo_delay > 0 { (self.delay, self.fade) = (0, 0) }
        if p.lfo_sync { self.phase = 0x7fff }
    }

    /// Poly: a voice takes a key.
    pub fn on(&mut self, v: usize, note: u8, p: &Patch) {
        let to = key_pitch(key(note, p));
        self.strike(v, p);
        self.glides[v].target = to;
        self.glides[v].now = if self.glides() { self.last.unwrap_or(to) } else { to };
        if self.glides() && p.porta_full {
            self.glides.iter_mut().filter(|g| !g.down).for_each(|g| g.target = to);
        }
        self.last = Some(to);
    }
    /// The voice's key is up; the pedal may still hold the note.
    pub fn up(&mut self, v: usize) {
        self.glides[v].down = false;
    }
    /// The voice is let go.
    pub fn release(&mut self, v: usize) {
        (self.glides[v].stage, self.glides[v].down) = (3, false);
    }

    /// Mono: true if the note starts afresh.
    pub fn mono_on(&mut self, note: u8, p: &Patch) -> bool {
        let first = self.keys == 0;
        // the second key decides: above the first, the highest counts from now on, below it the lowest
        if self.keys.count_ones() == 1 { self.highest = note as u32 > self.keys.trailing_zeros() }
        self.keys |= 1 << (note & 127);
        self.kept = false;
        if first { self.strike(0, p) }
        self.settle(p, !first);
        first
    }
    /// Mono: true if the note ends.
    pub fn mono_off(&mut self, note: u8, p: &Patch) -> bool {
        if self.keys >> (note & 127) & 1 == 0 { return false }
        self.keys &= !(1 << (note & 127));
        if self.keys != 0 {
            self.settle(p, true);
            return false;
        }
        self.kept = self.pedal;
        !self.pedal
    }
    pub fn mono_pedal(&mut self, on: bool) -> bool {
        self.pedal = on;
        !on && std::mem::take(&mut self.kept)
    }
    fn settle(&mut self, p: &Patch, legato: bool) {
        self.current = if self.highest { 127 - self.keys.leading_zeros() } else { self.keys.trailing_zeros() } as u8;
        let to = key_pitch(key(self.current, p));
        if !(self.glides() && (legato || p.porta_full)) { self.glides[0].now = to }
        self.glides[0].target = to;
        self.last = Some(to);
    }

    /// One turn, about 375 times a second.
    pub fn tick(&mut self, p: &Patch) {
        self.odd = !self.odd;
        if self.odd {
            let on = self.glides();
            for g in &mut self.glides {
                let to = self.pitch_levels[g.stage];
                g.bend = toward(g.bend, to, self.pitch_rates[g.stage]);
                if g.bend == to && g.stage < 2 { g.stage += 1 }
                let far = (g.target - g.now).abs();
                let step = if !on { far } else { self.porta * if self.glissando { 3 } else { (far >> 10) + 1 } };
                g.now = toward(g.now, g.target, step);
            }
        }
        self.wave(p);
        self.modulate(p);
    }

    fn wave(&mut self, p: &Patch) {
        self.delay += self.delay_step;
        if self.delay > 0xffff {
            self.delay = 0xffff;
            self.fade = (self.fade + (self.delay_step as i32 >> 8).max(1)).min(255);
        }
        let was = self.phase;
        self.phase = was.wrapping_add(self.lfo_step as u16);
        let (at, turned) = (self.phase, was < 0x8000 && self.phase >= 0x8000);
        let high = (at >> 8) as i32;
        self.lfo = match p.lfo_wave {
            0 => ((at << 1 >> 8) as i32 ^ if at >= 0x8000 { 0xff } else { 0 }) - 128,
            1 => (!high as i8) as i32,
            2 => (high as i8) as i32,
            3 => if at < 0x8000 { 127 } else { -128 },
            4 => ((at as f32 / 65536.0 * std::f32::consts::TAU).sin() * 127.0) as i32,
            _ => {
                if turned { self.random = self.random.wrapping_mul(179).wrapping_add(17) }
                (self.random as i8) as i32
            }
        };
    }

    /// Adds up what the wheels, the bend and the LFO do to pitch and loudness.
    fn modulate(&mut self, p: &Patch) {
        let (mut pitch, mut amp, mut bias) = (0, 0, 0);
        for (s, input) in p.sources.iter().zip(self.inputs) {
            let range = scaled(s.range);
            let by = (range as f32 * input.clamp(0.0, 1.0)) as i32;
            if s.pitch { pitch += by }
            if s.amp { amp += by }
            // it opens the sound: at rest the whole range is missing
            if s.bias { bias += range - by }
        }
        const SENS: [i32; 8] = [0, 10, 20, 33, 55, 92, 153, 255];
        let depth = (pitch + (self.fade * scaled(p.lfo_pitch) >> 8)).min(255);
        let vibrato = (self.lfo * SENS[p.pitch_sens.min(7) as usize] >> 8) * depth >> 1;
        let bend = if p.bend_step == 0 {
            self.bend * p.bend_range as f32
        } else {
            (self.bend * 12.0 / p.bend_step as f32).trunc() * p.bend_step as f32
        };
        self.pitch_mod = vibrato + (bend * (16384.0 / 12.0)).round() as i32;

        let bias = bias.min(255);
        let depth = (amp + (self.fade * scaled(p.lfo_amp) >> 8)).min(255 - bias);
        let down = (depth * (127 - self.lfo) >> 8) + bias;
        self.amp_mod = if down == 0 { 0 } else { (-32.0 * ((256 - down.min(255)) as f32 / 256.0).log2()).round().min(255.0) as i32 };
    }
}
