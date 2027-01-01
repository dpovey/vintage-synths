//! Drum-R83's engine: which key or step strikes which drum and how hard, what each of the ten channels then gives, and their mix in stereo.

use crate::kit::{CHANNELS, Channel, KNOBS as TRACKS, Kit, Sound};
use synth_dsp::{
    Smooth,
    taper::audio_taper,
    arp::Transport,
    overload,
    rhythm::{Drummer, Part, Rhythm},
    stepped::{Machine, Stepped},
};
use synth_plugin::{BLOCK, Engine, READINGS};

/// What a row of the pattern strikes: a channel, and for the hi-hat whether it is shut.
pub type Drum = (Channel, bool);
pub const DRUMS: [Drum; 11] = {
    use Channel::*;
    [(Bass, false), (Snare, false), (LowTom, false), (MidTom, false), (HighTom, false), (Rim, false), (Clap, false), (Hat, true), (Hat, false), (Crash, false), (Ride, false)]
};
/// A pattern's rows: the accents, the drums, and the flams. Bit 0 is step 1.
pub const ROWS: usize = DRUMS.len() + 2;
const FLAMS: usize = ROWS - 1;
/// The drums that a flam strikes twice: the ones with a trigger. The metal ones start their memory again.
const FLAMMED: usize = 7;
pub const PARTS: usize = 3;
pub type Rows = [u16; ROWS];

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub sound: Sound,
    pub accent: f32,
    pub volume: f32,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    pub fill: bool,
    /// What `Drummer::swing` takes.
    pub shuffle: (f64, u32),
    /// Seconds between the two strokes of a flam.
    pub flam: f32,
    pub rhythm: Rhythm,
    /// A, B and the fill.
    pub rows: [Rows; PARTS],
    /// Each channel has an output of its own and is out of the mix.
    pub apart: bool,
    /// Its circuits are solved in finer steps than live playing needs.
    pub fine: bool,
}

/// The keys that run the pattern while they are down, and ask for a fill.
pub const RUN_KEY: u8 = 24;
pub const FILL_KEY: u8 = 25;

/// What a key plays: the original's own map, and General MIDI's for what that leaves out.
pub fn struck(key: u8) -> Option<Drum> {
    use Channel::*;
    Some(match key {
        35 | 36 => (Bass, false),
        38 | 40 => (Snare, false),
        41 | 43 => (LowTom, false),
        45 | 47 => (MidTom, false),
        48 | 50 => (HighTom, false),
        37 => (Rim, false),
        39 => (Clap, false),
        22 | 42 | 44 => (Hat, true),
        26 | 46 => (Hat, false),
        49 | 52 | 55 | 57 => (Crash, false),
        51 | 53 | 59 => (Ride, false),
        _ => return None,
    })
}
/// The key a drum is shown by.
pub const fn key_of(d: Drum) -> u8 {
    use Channel::*;
    match d {
        (Bass, _) => 36,
        (Snare, _) => 38,
        (LowTom, _) => 43,
        (MidTom, _) => 47,
        (HighTom, _) => 50,
        (Rim, _) => 37,
        (Clap, _) => 39,
        (Hat, true) => 42,
        (Hat, false) => 46,
        (Crash, _) => 49,
        (Ride, _) => 51,
    }
}

/// The velocity that plays like a plain step. From there up it leads to an accented step as ACCENT has it; below, the sound of a plain step
/// is turned down, which the original can't do.
const MIDDLE: f32 = 64.0 / 127.0;
/// How much of an accent, 0..1, and how loud what it starts is.
fn strike(velocity: f32, accent: f32) -> (f32, f32) {
    let over = ((velocity - MIDDLE) / (1.0 - MIDDLE)).clamp(0.0, 1.0);
    let under = (velocity / MIDDLE).clamp(0.0, 1.0);
    (accent * over, under * under)
}

/// Each channel's resistors into the mixer in kilohms, left and right; the 1k at its jack comes on top.
const MIX: [[f32; 2]; CHANNELS] = [[12.0, 12.0], [12.0, 12.0], [8.2, 15.0], [12.0, 12.0], [15.0, 8.2], [12.0, 12.0], [12.0, 12.0], [15.0, 8.2], [12.0, 10.0], [8.2, 15.0]];
/// Volts in the mix for a volt at a channel's output, with the bass drum's as 1.
fn gains() -> [[f32; 2]; CHANNELS] { MIX.map(|m| m.map(|k| 13.0 / (1.0 + k))) }
/// The mixer's capacitor, C153 and C154, against all of those resistors side by side: the mix has less below this than the separate outputs.
fn low_end() -> [f32; 2] {
    std::array::from_fn(|side| MIX.iter().map(|m| 1e-3 / (1.0 + m[side])).sum::<f32>() / (std::f32::consts::TAU * 1e-6))
}
/// What is full scale here, in the bass drum's volts at its output.
const RAIL: f32 = 13.0;
/// The mixer then has much to spare: a drum's peaks are far above how loud it seems. This makes a kit about as loud as the other synths.
/// A channel's own output goes without.
const MAKE_UP: f32 = 2.5;

/// A channel rests once it has been this quiet, in volts, for this long. One whose LEVEL is down is given the longest any sound lasts.
const QUIET: f32 = 1e-4;
/// The hand clap's amplifier lets a little noise through for ever. C65, its slowest envelope, falls with 0.23 s, so after this long nothing of a stroke is left in that.
const CLAP_S: f32 = 2.5;
const QUIET_S: f32 = 0.06;
const LONGEST_S: f32 = 6.0;
/// The time in which a sound's loudness follows a soft or a hard stroke, and in which one that is stopped fades.
const TURN_S: f32 = 0.001;
const FADE_S: f32 = 0.01;
/// How long a channel's light stays on.
const LIGHT_S: f32 = 0.09;

/// How many second strokes can wait: with the longest flam, the shortest steps and the most shuffle there are three.
const WAITING: usize = 4;

#[derive(Clone, Default)]
struct Strip {
    awake: bool,
    /// Samples since it was struck, and since it was last heard.
    struck: u32,
    quiet: u32,
    /// It was the closed hi-hat.
    shut: bool,
    /// Samples until the second strokes of flams, and their accents. Steps can be shorter than a flam, so several wait.
    again: [Option<(u32, f32)>; WAITING],
    /// How loud that is to be, and is.
    goal: f32,
    gain: f32,
    /// The last stroke's accent.
    accent: f32,
}

impl Machine for Kit {
    fn new(sr: f32) -> Self { Self::new(sr) }
    fn settle(&mut self) { self.settle() }
}

pub struct Voice {
    sr: f32,
    kit: Stepped<Kit, CHANNELS>,
    strips: [Strip; CHANNELS],
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    drummer: Drummer,
    /// Where the song is, until the player has been told.
    news: Option<Transport>,
    playing: bool,
    /// The pattern has run at the TEMPO knob's tempo since the song last played.
    own: bool,
    run_key: bool,
    fill_was: bool,
    smooth: Smooth<KNOBS>,
    parts: [[f32; BLOCK]; CHANNELS],
    gains: [[f32; 2]; CHANNELS],
    /// What C153 and C154 hold, and how much of what comes they take in a sample.
    holds: [f32; 2],
    takes: [f32; 2],
}
/// The ones that glide: the drums' and the volume.
const KNOBS: usize = TRACKS + 1;

impl Voice {
    fn strike(&mut self, (c, shut): Drum, accent: f32, loud: f32) {
        let s = &mut self.strips[c as usize];
        if !s.awake { s.gain = loud }
        (s.awake, s.struck, s.quiet, s.shut, s.goal, s.accent) = (true, 0, 0, shut, loud, accent);
        self.fresh_keys |= 1 << key_of((c, shut));
        self.kit.machine().hit(c, accent, shut);
    }
    fn step(&mut self, (part, step): (Part, usize), p: &Patch) {
        let rows = &p.rows[part as usize];
        let on = |row: usize| rows[row] >> step & 1 == 1;
        let accent = if on(0) { p.accent } else { 0.0 };
        for (i, d) in DRUMS.into_iter().enumerate() {
            if !on(1 + i) { continue }
            // a flam leads with a plain stroke, and the step's own comes after it
            let flam = i < FLAMMED && on(FLAMS);
            self.strike(d, if flam { 0.0 } else { accent }, 1.0);
            if !flam { continue }
            if let Some(free) = self.strips[d.0 as usize].again.iter_mut().find(|a| a.is_none()) { *free = Some(((p.flam * self.sr) as u32, accent)) }
        }
    }
    /// Takes up what the song, the keys and the switches say about whether the pattern runs.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.drummer.follow(&Transport { tempo, ..t });
        }
        self.drummer.swing(p.shuffle.0, p.shuffle.1);
        if p.fill && !self.fill_was { self.drummer.fill() }
        self.fill_was = p.fill;
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == self.drummer.running() { return }
        if on { return self.drummer.start(&p.rhythm) }
        self.drummer.stop();
        for s in &mut self.strips { s.again = Default::default() }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            sr, kit: Stepped::new(sr), strips: Default::default(), fresh_keys: 0, drummer: Drummer::default(), news: None, playing: false, own: false,
            run_key: false, fill_was: false, smooth: Smooth::new(sr), parts: [[0.0; BLOCK]; CHANNELS],
            gains: gains(), holds: [0.0; 2], takes: low_end().map(|hz| 1.0 - (-std::f32::consts::TAU * hz / sr).exp()),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        // before the stroke, or a change of steps would silence it
        self.kit.fine(p.fine);
        match note {
            RUN_KEY => self.run_key = true,
            FILL_KEY => self.drummer.fill(),
            _ => if let Some(d) = struck(note) {
                let (accent, loud) = strike(velocity, p.accent);
                self.strike(d, accent, loud);
            },
        }
        self.settle(p);
    }
    // a drum sounds as long as it does, however short the key
    fn note_off(&mut self, note: u8, p: &Patch) {
        if note == RUN_KEY { self.run_key = false }
        self.settle(p);
    }
    fn pedal(&mut self, _: bool, _: &Patch) {}
    // the original has nothing for these to move
    fn bend(&mut self, _: f32) {}
    fn wheel(&mut self, _: f32) {}
    /// An electronic kit sends this when a cymbal is held between the fingers.
    fn press(&mut self, note: u8, pressure: f32) {
        if let Some((c @ (Channel::Hat | Channel::Crash | Channel::Ride), _)) = struck(note) && pressure >= 0.5 {
            self.strips[c as usize].goal = 0.0;
        }
    }
    fn all_off(&mut self) {
        self.run_key = false;
        for s in &mut self.strips { (s.goal, s.again) = (0.0, Default::default()) }
    }
    fn reset(&mut self) {
        self.kit.settle();
        self.strips = Default::default();
        (self.drummer, self.news, self.playing, self.own) = (Drummer::default(), None, false, false);
        (self.run_key, self.fill_was, self.fresh_keys, self.smooth, self.holds) = (false, false, 0, Smooth::new(self.sr), [0.0; 2]);
    }
    fn ahead(&mut self, on: bool) { self.kit.ahead(on) }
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
    fn sounding(&self) -> u128 {
        let long = (LIGHT_S * self.sr) as u32;
        Channel::ALL.iter().zip(&self.strips).filter(|(_, s)| s.awake && s.struck < long).fold(0, |keys, (c, s)| keys | 1 << key_of((*c, s.shut)))
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        let accent = Channel::ALL.iter().zip(&self.strips).find(|(c, s)| key_of((**c, s.shut)) == key)?.1.accent;
        Some(MIDDLE + (1.0 - MIDDLE) * accent)
    }
    fn silent(&self) -> bool {
        // the pattern may start without a note, and a host might not wake it for that
        false
    }
    fn part(&self, i: usize) -> &[f32] {
        &self.parts[i]
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.kit.fine(p.fine);
        self.settle(p);
        let mut goal = [0.0; KNOBS];
        goal[..TRACKS].copy_from_slice(&p.sound.tracks());
        goal[TRACKS] = audio_taper(p.volume);
        let [turn, fade] = [TURN_S, FADE_S].map(|t| 1.0 - (-1.0 / (t * self.sr)).exp());
        let [still, longest, clapped] = [QUIET_S, LONGEST_S, CLAP_S].map(|t| (t * self.sr) as u32);
        for (i, (l, r)) in out.iter_mut().zip(right.iter_mut()).enumerate() {
            // before the step, which may bring a new one
            for (c, shut) in DRUMS.iter().take(FLAMMED).copied() {
                for k in 0..WAITING {
                    match self.strips[c as usize].again[k] {
                        Some((0, accent)) => {
                            self.strips[c as usize].again[k] = None;
                            self.strike((c, shut), accent, 1.0);
                        }
                        Some((n, accent)) => self.strips[c as usize].again[k] = Some((n - 1, accent)),
                        None => {}
                    }
                }
            }
            if let Some(place) = self.drummer.next(&p.rhythm, self.sr) { self.step(place, p) }
            let k = self.smooth.next(&goal);
            let tracks: [f32; TRACKS] = std::array::from_fn(|i| k[i]);
            let awake = self.strips.each_ref().map(|s| s.awake);
            let y = self.kit.next(&awake, |kit| kit.next(&tracks, &awake));
            let mut mix = [0.0; 2];
            for (c, s) in self.strips.iter_mut().enumerate() {
                let mut v = 0.0;
                if s.awake {
                    s.gain += (s.goal - s.gain) * if s.goal > 0.0 { turn } else { fade };
                    let x = y[c].clamp(-RAIL, RAIL);
                    v = s.gain * x;
                    (s.struck, s.quiet) = (s.struck.saturating_add(1), if x.abs() > QUIET { 0 } else { s.quiet + 1 });
                    let over = c == Channel::Clap as usize && s.struck > clapped;
                    if (over || s.quiet > if tracks[c] > 1e-3 { still } else { longest }) && s.again.iter().all(|a| a.is_none()) {
                        s.awake = false;
                        self.kit.machine().rest(c);
                        self.kit.quiet(c);
                    }
                }
                self.parts[c][i] = if p.apart { v / RAIL } else { 0.0 };
                if !p.apart { for (m, g) in mix.iter_mut().zip(self.gains[c]) { *m += v * g } }
            }
            for ((m, held), takes) in mix.iter_mut().zip(&mut self.holds).zip(self.takes) {
                *held += (*m - *held) * takes;
                *m -= *held;
            }
            [*l, *r] = mix.map(|m| k[TRACKS] * MAKE_UP * overload(m / RAIL));
        }
    }
}

#[cfg(test)]
mod tests;
