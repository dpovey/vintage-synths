//! The engine: which key or step strikes which sound, how a stroke reads the memory, and the mix.
//!
//! Every sound has a voice of its own. One that has rung out costs nothing.

use crate::{
    circuit::{Circuit, HAT_S},
    DRUMS, Machine, OUTPUTS, STRIPS, TUNES,
};
use std::marker::PhantomData;
use synth_dsp::{
    Smooth,
    taper::audio_taper,
    arp::Transport,
    oversample::Decimate2,
    overload,
    rhythm::{Drummer, Part, Rhythm},
    stairs::Stairs,
};
use synth_plugin::{BLOCK, Engine, READINGS};

/// A pattern's rows: the accents, then the drums. Bit 0 is step 1.
pub const ROWS: usize = DRUMS + 1;
pub const PARTS: usize = 3;
pub type Rows = [u16; ROWS];

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// Of each strip, 0..1.
    pub level: [f32; STRIPS],
    /// -1..1
    pub pan: [f32; STRIPS],
    /// Of each tuning control, in semitones.
    pub tune: [f32; TUNES],
    /// How long a hi-hat with `Fade::Knob` takes to close, 0..1.
    pub hat_decay: f32,
    /// A drum with two chips has its second one in.
    pub chip: bool,
    pub volume: f32,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    pub fill: bool,
    pub rhythm: Rhythm,
    /// What the first of two notes gets beyond its half, and how many steps the two are.
    pub swing: (f64, u32),
    /// A, B and the fill.
    pub rows: [Rows; PARTS],
    /// Each drum has an output of its own and is out of the mix.
    pub apart: bool,
    /// Sounds that share a circuit ring on over each other. Only the hi-hats still stop each other, and a snare the one of the other chip.
    pub rings: bool,
}

/// The keys that run the pattern while they are down, and ask for a fill.
pub const RUN_KEY: u8 = 24;
pub const FILL_KEY: u8 = 25;

/// How hard a plain step is struck. An accented one is struck as hard as can be.
const PLAIN: f32 = 100.0 / 127.0;
/// How long a sound takes to end when another on its circuit is struck, and when it is choked.
const CUT_S: f32 = 0.003;
const FADE_S: f32 = 0.01;
/// What rings on in the filters after the memory's last value.
const TAIL_S: f32 = 0.02;
/// How long a drum's light stays on.
const LIGHT_S: f32 = 0.09;
/// A strip with its fader at the start, struck hard, comes to about this much of full scale.
const GAIN: f32 = 0.9;
/// After the volume, so that a kit is about as loud as Drum-R80's with VOLUME where it starts. It also makes up for the pan's 3 dB.
const MAKE_UP: f32 = 2.0 * std::f32::consts::SQRT_2;

struct Voice {
    circuit: Circuit,
    stairs: Stairs,
    awake: bool,
    /// The next value to read, and how far it is on the way there.
    at: usize,
    clock: f32,
    /// Values for each sample at twice the host's rate.
    by: f32,
    /// How hard it was struck, as the converter's reference has it.
    loud: f32,
    /// What is left while it is made to end, and how much less with each sample.
    left: f32,
    fade: f32,
    /// Samples at twice the host's rate since the stroke, and since the last value.
    struck: u32,
    over: u32,
}

/// Comes down to the host's rate, and rests once nothing is left in it.
#[derive(Clone, Default)]
struct Bus {
    down: Decimate2,
    /// Host samples since something came in.
    still: usize,
}
impl Bus {
    #[inline]
    fn next(&mut self, x: [f32; 2]) -> f32 {
        self.still = if x == [0.0; 2] { self.still + 1 } else { 0 };
        if self.still > Decimate2::TAPS / 2 + 1 { return 0.0 }
        self.down.process(x[0], x[1])
    }
}

/// Which machine a `Kit` is.
pub trait Drums: 'static {
    fn machine() -> &'static Machine;
}

pub struct Kit<D> {
    sr: f32,
    machine: &'static Machine,
    voices: Vec<Voice>,
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    memory: &'static [Box<[f32]>],
    drummer: Drummer,
    /// Where the song is, until the player has been told.
    news: Option<Transport>,
    playing: bool,
    /// The pattern has run at the TEMPO knob's tempo since the song last played.
    own: bool,
    run_key: bool,
    fill_was: bool,
    smooth: Smooth<GOALS>,
    mix: [Bus; 2],
    apart: [Bus; OUTPUTS],
    parts: [[f32; BLOCK]; OUTPUTS],
    drums: PhantomData<fn() -> D>,
}
/// The ones that glide: left and right of every strip, and the volume.
const GOALS: usize = 2 * STRIPS + 1;

impl<D> Kit<D> {
    fn of(machine: &'static Machine, sr: f32) -> Self {
        Self {
            sr,
            machine,
            voices: machine.sounds.iter().map(|s| Voice {
                circuit: Circuit::new(s.filter, s.fade, machine.stage, 2.0 * sr), stairs: Stairs::default(), awake: false, at: 0, clock: 0.0, by: 0.0, loud: 0.0, left: 1.0, fade: 0.0, struck: 0, over: 0,
            }).collect(),
            fresh_keys: 0, memory: machine.memory(), drummer: Drummer::default(), news: None, playing: false, own: false, run_key: false, fill_was: false,
            smooth: Smooth::new(sr), mix: Default::default(), apart: Default::default(), parts: [[0.0; BLOCK]; OUTPUTS], drums: PhantomData,
        }
    }

    /// Strikes a sound; `velocity` is 0..1. A snare that is ringing keeps its chip when the switch moves.
    fn strike(&mut self, i: usize, velocity: f32, p: &Patch) {
        let i = self.machine.on_chip(i, p.chip);
        let now = &self.machine.sounds[i];
        for (k, (s, v)) in self.machine.sounds.iter().zip(&mut self.voices).enumerate() {
            let same = s.circuit == now.circuit && (!p.rings || s.hat() || s.key == now.key);
            if k != i && same && v.awake { v.end(1.0 / (CUT_S * 2.0 * self.sr)) }
        }
        let v = &mut self.voices[i];
        // as in the originals the counter starts again and the filter behind it goes on
        if !v.awake { v.rest() }
        (v.awake, v.at, v.clock, v.loud) = (true, 0, 1.0, velocity * velocity);
        (v.fade, v.struck, v.over) = (0.0, 0, 0);
        v.circuit.strike();
        self.fresh_keys |= 1 << now.key;
    }
    fn step(&mut self, (part, step): (Part, usize), p: &Patch) {
        let rows = &p.rows[part as usize];
        let on = |row: usize| rows[row] >> step & 1 == 1;
        let accent = on(0);
        for drum in 0..self.machine.rows.len() {
            if on(1 + drum) && let Some(i) = self.machine.row(drum, accent) { self.strike(i, if accent { 1.0 } else { PLAIN }, p) }
        }
    }
    /// Takes up what the song, the keys and the switches say about whether the pattern runs.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.drummer.follow(&Transport { tempo, ..t });
        }
        self.drummer.swing(p.swing.0, p.swing.1);
        if p.fill && !self.fill_was { self.drummer.fill() }
        self.fill_was = p.fill;
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == self.drummer.running() { return }
        if on { self.drummer.start(&p.rhythm) } else { self.drummer.stop() }
    }
}

impl Voice {
    fn end(&mut self, fade: f32) {
        self.fade = self.fade.max(fade);
    }
    fn rest(&mut self) {
        self.circuit.rest();
        self.stairs.reset();
        (self.awake, self.left, self.fade) = (false, 1.0, 0.0);
    }
    /// One sample at twice the host's rate.
    #[inline]
    fn next(&mut self, memory: &[f32], tail: u32) -> f32 {
        self.clock += self.by;
        while self.clock >= 1.0 {
            self.clock -= 1.0;
            let x = memory.get(self.at).map_or(0.0, |x| x * self.loud);
            self.stairs.step(x, (self.clock / self.by).min(1.0));
            self.at = (self.at + 1).min(memory.len() + 1);
        }
        self.struck = self.struck.saturating_add(1);
        if self.at > memory.len() || self.circuit.shut() { self.over += 1 }
        // a stroke on a sound that was ending brings it back as fast
        self.left = if self.fade > 0.0 { (self.left - self.fade).max(0.0) } else { (self.left + BACK).min(1.0) };
        let y = self.circuit.next(self.stairs.next()) * self.left;
        if self.over > tail || self.left == 0.0 { self.rest() }
        y
    }
}
/// For each sample at twice the host's rate, when a sound that was ending is struck again.
const BACK: f32 = 0.02;

impl<D: Drums> Engine for Kit<D> {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self::of(D::machine(), sr)
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        match note {
            RUN_KEY => self.run_key = true,
            FILL_KEY => self.drummer.fill(),
            _ => if let Some(i) = self.machine.struck(note) { self.strike(i, velocity, p) },
        }
        self.settle(p);
    }
    // a drum sounds as long as it does, however short the key
    fn note_off(&mut self, note: u8, p: &Patch) {
        if note == RUN_KEY { self.run_key = false }
        self.settle(p);
    }
    fn pedal(&mut self, _: bool, _: &Patch) {}
    // the originals have nothing for these to move
    fn bend(&mut self, _: f32) {}
    fn wheel(&mut self, _: f32) {}
    /// An electronic kit sends this when a cymbal is held between the fingers.
    fn press(&mut self, note: u8, pressure: f32) {
        if let Some(i) = self.machine.struck(note) && self.machine.sounds[i].metal() && pressure >= 0.5 { self.voices[i].end(1.0 / (FADE_S * 2.0 * self.sr)) }
    }
    fn all_off(&mut self) {
        self.run_key = false;
        for v in self.voices.iter_mut().filter(|v| v.awake) { v.end(1.0 / (FADE_S * 2.0 * self.sr)) }
    }
    fn reset(&mut self) {
        for v in &mut self.voices { v.rest() }
        (self.mix, self.apart) = Default::default();
        (self.drummer, self.news, self.playing, self.own) = (Drummer::default(), None, false, false);
        (self.run_key, self.fill_was, self.fresh_keys, self.smooth) = (false, false, 0, Smooth::new(self.sr));
    }
    fn transport(&mut self, t: &Transport) {
        self.news = Some(*t);
    }
    fn tempo(&self, p: &Patch) -> Option<f64> {
        // also after it has stopped, for the echoes that still sound
        self.own.then_some(p.tempo as f64)
    }
    fn light(&self) -> bool {
        self.drummer.running()
    }
    fn step(&self) -> Option<usize> {
        self.drummer.place().map(|p| p.1)
    }
    /// The part that plays, from 0.
    fn readings(&self) -> [f32; READINGS] {
        [self.drummer.place().map_or(0.0, |p| p.0 as u8 as f32), 0.0, 0.0, 0.0]
    }
    fn latency(&self, _: &Self::Patch) -> f32 {
        Decimate2::DELAY + Stairs::DELAY / 2.0
    }
    fn sounding(&self) -> u128 {
        let long = (LIGHT_S * 2.0 * self.sr) as u32;
        self.machine.sounds.iter().zip(&self.voices).filter(|(_, v)| v.awake && v.struck < long).fold(0, |keys, (s, _)| keys | 1 << s.key)
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        let long = (LIGHT_S * 2.0 * self.sr) as u32;
        self.machine.sounds.iter().zip(&self.voices).find(|(s, v)| s.key == key && v.awake && v.struck < long).map(|(_, v)| v.loud.sqrt())
    }
    fn silent(&self) -> bool {
        // the pattern may start without a note, and a host might not wake it for that
        false
    }
    fn part(&self, i: usize) -> &[f32] {
        &self.parts[i]
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        let mut goal = [0.0; GOALS];
        for i in 0..STRIPS {
            let (level, at) = (GAIN * audio_taper(p.level[i]), (p.pan[i] + 1.0) * std::f32::consts::FRAC_PI_4);
            goal[2 * i] = level * at.cos();
            goal[2 * i + 1] = level * at.sin();
        }
        goal[GOALS - 1] = audio_taper(p.volume);
        let shut = HAT_S[0] * (HAT_S[1] / HAT_S[0]).powf(p.hat_decay);
        for (s, v) in self.machine.sounds.iter().zip(&mut self.voices) {
            v.by = s.clock * (p.tune[s.tune] / 12.0).exp2() / (2.0 * self.sr);
            v.circuit.close_in(shut);
        }
        let tail = (TAIL_S * 2.0 * self.sr) as u32;

        for i in 0..left.len() {
            if let Some(place) = self.drummer.next(&p.rhythm, self.sr) { self.step(place, p) }
            let k = self.smooth.next(&goal);
            let mut bus = [[0.0; 2]; 2];
            let mut apart = [[0.0; 2]; OUTPUTS];
            for (n, (s, v)) in self.machine.sounds.iter().zip(&mut self.voices).enumerate() {
                if !v.awake { continue }
                let y = [0; 2].map(|_| if v.awake { v.next(&self.memory[n], tail) } else { 0.0 });
                let (l, r) = (k[2 * s.strip], k[2 * s.strip + 1]);
                for j in 0..2 {
                    if p.apart { apart[s.out][j] += y[j] * (l * l + r * r).sqrt() } else { bus[0][j] += y[j] * l; bus[1][j] += y[j] * r }
                }
            }
            let volume = k[GOALS - 1] * MAKE_UP;
            let [l, r] = [0, 1].map(|c| overload(self.mix[c].next(bus[c]) * volume));
            (left[i], right[i]) = (l, r);
            for ((d, y), out) in self.apart.iter_mut().zip(apart).zip(&mut self.parts) { out[i] = d.next(y) }
        }
    }
}

#[cfg(test)]
mod tests;
