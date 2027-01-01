//! Drum-K79's engine: which key or step strikes which drum and how loud, and what the mixer makes of the ten.

use crate::beat::{Bar, Leader, Part, Score, Time, VARIATIONS, groups, has};
use crate::kit::{DRUMS, Drum, GROUPS, Kit, Sound, mixer_seconds};
use synth_dsp::{Smooth, taper::audio_taper, arp::Transport, made::Made, stepped::{Machine, Stepped}};
use synth_plugin::{BLOCK, Engine, READINGS};

/// Own steps: patterns A and B and the fill.
pub const OWN: usize = 3;

/// Which of the first two own patterns plays: one, both in turn, or the other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vary { A, Turns, B }
/// What plays.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plays {
    /// A button of the sixteen and one of the three.
    Rhythm { group: usize, variation: usize, time: Time },
    Own { rows: [Bar; OWN], len: usize, beats: f64, vary: Vary },
}
/// What the two tom circuits play in a rhythm.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skins { ByRhythm, Toms, Congas }

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// The balance knobs' are the shares of their tracks.
    pub sound: Sound,
    /// How loud each drum is beside what the original has: 1 is the same.
    pub level: [f32; DRUMS],
    pub accent: f32,
    /// How hard a key is struck counts.
    pub touch: bool,
    pub volume: f32,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    pub fill: bool,
    /// The last of so many bars is a fill; 0 is never.
    pub every: u32,
    /// Of a beat's time, what the first half of its steps get: from a half up. The second: other rhythms than the Swing ones have it too.
    pub swing: f64,
    pub swing_all: bool,
    pub plays: Plays,
    pub skins: Skins,
    /// Each drum has an output of its own and is out of the mix.
    pub apart: bool,
    /// Its circuits are solved in finer steps than live playing needs.
    pub fine: bool,
}

/// The keys that run the rhythm while they are down, and ask for the intro or a fill.
pub const RUN_KEY: u8 = 24;
pub const FILL_KEY: u8 = 25;
/// The button of the Swing rhythms.
const SWING: usize = 10;

/// What a key plays, by General MIDI's drum map; the rest of its cymbals are this one, and an electronic kit's second zones are the drum's.
/// The second: the tom circuit's conga.
pub fn struck(key: u8) -> Option<(Drum, bool)> {
    use Drum::*;
    Some(match key {
        35 | 36 => (Bass, false),
        38 | 40 => (Snare, false),
        41 | 43 | 45 | 58 => (Low, false),
        47 | 48 | 50 => (High, false),
        64 => (Low, true),
        62 | 63 => (High, true),
        37 => (Rim, false),
        56 => (Bell, false),
        75 => (Claves, false),
        49 | 51 | 52 | 53 | 55 | 57 | 59 => (Cymbal, false),
        26 | 46 => (Open, false),
        22 | 42 | 44 => (Closed, false),
        _ => return None,
    })
}
/// The key a drum is shown by.
pub const fn key_of(d: Drum, conga: bool) -> u8 {
    use Drum::*;
    match (d, conga) {
        (Bass, _) => 36,
        (Snare, _) => 38,
        (Low, false) => 45,
        (Low, true) => 64,
        (High, false) => 48,
        (High, true) => 63,
        (Rim, _) => 37,
        (Bell, _) => 56,
        (Claves, _) => 75,
        (Cymbal, _) => 49,
        (Open, _) => 46,
        (Closed, _) => 42,
    }
}

/// The velocity that plays like a plain step. From there up it leads to an accented one, and down to nothing.
const MIDDLE: f32 = 64.0 / 127.0;
/// How loud a stroke is. The original has one loudness for all; an accent, which it lacks, only makes a stroke louder, by up to 6 dB.
fn loud(velocity: f32, accent: f32) -> f32 {
    let over = ((velocity - MIDDLE) / (1.0 - MIDDLE)).clamp(0.0, 1.0);
    let under = (velocity / MIDDLE).clamp(0.0, 1.0);
    under * under * (1.0 + accent * over)
}
/// How long the line that strikes a drum is down: half a step, or for a key what that is at a middling tempo.
const KEY_S: f32 = 0.055;
const LINE_S: [f32; 2] = [0.01, 0.08];

/// The mixer's amplifier goes this many volts either way, and that is full scale.
const RAIL: f32 = 6.2;
/// Drums' peaks are far above how loud they seem. This makes a rhythm about as loud as the other synths.
const MAKE_UP: f32 = 1.9;
/// The hi-hats' treble was 2 to 3 dB too weak up to and with 0.4.0. With what they gained they are this much quieter than drawn, so that a rhythm made before keeps its
/// balance: closed 0.8 and open 1.2 LU.
fn kept(d: Drum) -> f32 {
    match d { Drum::Closed => 0.912, Drum::Open => 0.871, _ => 1.0 }
}
/// Straight nearly up to the supply, as an op-amp is.
#[inline]
fn limited(volts: f32) -> f32 {
    let x = volts / RAIL;
    let x8 = (x * x) * (x * x);
    x / (1.0 + x8 * x8).sqrt().sqrt().sqrt()
}

/// A drum rests once it has been this quiet, in volts, for this long. One whose balance is down is given the longest any sound lasts.
pub(crate) const QUIET: f32 = 3e-5;
const QUIET_S: f32 = 0.06;
pub(crate) const LONGEST_S: f32 = 8.0;
/// The time in which a sound's loudness follows a soft or a hard stroke, and in which one that is stopped fades.
const TURN_S: f32 = 0.001;
const FADE_S: f32 = 0.01;
/// After a stop the original shorts its mixer's amplifier, once a capacitor of 0.082 µF has emptied through 2.2M to where that switch closes. Ours silences what the
/// rhythm struck and leaves what keys strike.
const MUTE_S: f32 = 0.12;
/// How long a drum's light stays on.
const LIGHT_S: f32 = 0.09;

#[derive(Clone, Default)]
struct Strip {
    awake: bool,
    /// Samples since it was struck, and since it was last heard.
    struck: u32,
    quiet: u32,
    /// Its tom circuit was last struck as a conga.
    conga: bool,
    /// The rhythm struck it, and not a key.
    own: bool,
    /// How loud that is to be, and is.
    goal: f32,
    gain: f32,
    /// Volts across the mixer's capacitor, for an output of its own.
    held: f32,
}

impl Machine for Kit {
    fn new(sr: f32) -> Self {
        static MADE: Made<Kit> = Made::new();
        MADE.at(sr, || Kit::new(sr))
    }
    fn settle(&mut self) { Kit::settle(self) }
}

pub struct Voice {
    sr: f32,
    kit: Stepped<Kit, DRUMS>,
    strips: [Strip; DRUMS],
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    leader: Leader,
    /// What it plays from, and what that was made of.
    score: Score,
    made: Option<Plays>,
    /// Where the song is, until the leader has been told; and the tempo that goes by.
    news: Option<Transport>,
    tempo: f64,
    playing: bool,
    /// The rhythm has run at the TEMPO knob's tempo since the song last played.
    own: bool,
    /// Samples until a stop silences what the rhythm struck.
    mute: Option<u32>,
    run_key: bool,
    fill_was: bool,
    smooth: Smooth<KNOBS>,
    /// Volts across the mixer's capacitor.
    held: f32,
    parts: [[f32; BLOCK]; DRUMS],
}
/// The ones that glide: the balance knobs, each drum's level, tune and decay, and the volume.
const KNOBS: usize = GROUPS + 3 * DRUMS + 1;

fn score(plays: &Plays) -> Score {
    match *plays {
        Plays::Rhythm { group, variation, time } => {
            let all = groups();
            all[group.min(all.len() - 1)].score(variation.min(VARIATIONS - 1), time)
        }
        Plays::Own { rows: [a, b, fill], len, beats, vary } => {
            let (first, second) = match vary { Vary::A => (a, a), Vary::Turns => (a, b), Vary::B => (b, b) };
            Score { len, beats, bars: [first, second, fill, fill] }
        }
    }
}
/// Whether the tom circuits play congas.
pub fn congas(p: &Patch) -> bool {
    match (p.skins, &p.plays) {
        (Skins::Congas, _) => true,
        (Skins::ByRhythm, Plays::Rhythm { group, .. }) => groups().get(*group).is_some_and(|g| g.congas),
        _ => false,
    }
}

impl Voice {
    fn strike(&mut self, d: Drum, conga: bool, loud: f32, secs: f32, p: &Patch) {
        let s = &mut self.strips[d as usize];
        // also when a stop had silenced it and it still rings: a stroke begins whole
        if !s.awake || s.goal == 0.0 { s.gain = loud }
        (s.awake, s.struck, s.quiet, s.conga, s.own, s.goal) = (true, 0, 0, conga, false, loud);
        self.fresh_keys |= 1 << key_of(d, conga);
        let sound = self.switched(p);
        self.kit.machine().hit(d, secs, &sound);
    }
    /// The panel's knobs, with the toms' switches as the last strokes had them.
    fn switched(&self, p: &Patch) -> Sound {
        Sound { conga: [Drum::Low, Drum::High].map(|d| self.strips[d as usize].conga), ..p.sound }
    }
    fn step(&mut self, (part, step): (Part, usize), p: &Patch) {
        let bar = self.score.bars[part as usize];
        let loud = if has(&bar, None, step) { 1.0 + p.accent } else { 1.0 };
        let secs = 0.5 * self.leader.step_seconds() as f32;
        let congas = congas(p);
        // the closed hi-hat comes last: on the same step it stops the open one
        for d in Drum::ALL {
            if !has(&bar, Some(d), step) { continue }
            self.strike(d, congas && matches!(d, Drum::Low | Drum::High), loud, secs.clamp(LINE_S[0], LINE_S[1]), p);
            self.strips[d as usize].own = true;
        }
    }
}

impl Voice {
    /// Takes up what the song, the keys and the switches say about whether the rhythm runs, and which it is.
    fn settle(&mut self, p: &Patch) {
        if self.made.as_ref() != Some(&p.plays) { (self.score, self.made) = (score(&p.plays), Some(p.plays)) }
        let swings = p.swing_all || matches!(p.plays, Plays::Rhythm { group: SWING, .. });
        self.leader.swing(if swings { p.swing } else { 0.5 }, &self.score);
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            self.tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.leader.follow(&Transport { tempo: self.tempo, ..t });
        }
        if p.fill && !self.fill_was { self.leader.fill() }
        self.fill_was = p.fill;
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == self.leader.running() { return }
        self.mute = (!on).then_some((MUTE_S * self.sr) as u32);
        if on { self.leader.start(&self.score) } else {
            self.leader.stop();
            // the same line stops the rhythm and lets go of the open hi-hat, but not of one that a key struck
            if self.strips[Drum::Open as usize].own { self.kit.machine().choke() }
        }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        let first = Plays::Rhythm { group: 0, variation: 0, time: Time::Own };
        Self {
            sr, kit: Stepped::new(sr), strips: Default::default(), fresh_keys: 0, leader: Leader::default(), score: score(&first), made: Some(first), news: None, tempo: 120.0,
            playing: false, own: false, mute: None, run_key: false, fill_was: false, smooth: Smooth::new(sr), held: 0.0, parts: [[0.0; BLOCK]; DRUMS],
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        // before the stroke, or a change of steps would silence it
        self.kit.fine(p.fine);
        match note {
            RUN_KEY => self.run_key = true,
            FILL_KEY => self.leader.fill(),
            _ => if let Some((d, conga)) = struck(note) {
                self.strike(d, conga, loud(if p.touch { velocity } else { MIDDLE }, p.accent), KEY_S, p);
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
        if let Some((d @ (Drum::Cymbal | Drum::Open), _)) = struck(note) && pressure >= 0.5 { self.strips[d as usize].goal = 0.0 }
    }
    fn all_off(&mut self) {
        self.run_key = false;
        for s in &mut self.strips { s.goal = 0.0 }
    }
    fn reset(&mut self) {
        self.kit.settle();
        self.strips = Default::default();
        (self.leader, self.news, self.tempo, self.playing, self.own, self.mute) = (Leader::default(), None, 120.0, false, false, None);
        (self.run_key, self.fill_was, self.fresh_keys, self.smooth, self.held) = (false, false, 0, Smooth::new(self.sr), 0.0);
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
        self.leader.running()
    }
    fn step(&self) -> Option<usize> {
        self.leader.place().map(|p| p.1)
    }
    /// The bar that plays, from 0 (the first, the second, the intro, the fill), whether an intro or a fill plays or is to come, and a beat's steps.
    fn readings(&self) -> [f32; READINGS] {
        [self.leader.place().map_or(0.0, |p| p.0 as u8 as f32), self.leader.filling() as u8 as f32, self.score.per_beat() as f32, 0.0]
    }
    fn sounding(&self) -> u128 {
        let long = (LIGHT_S * self.sr) as u32;
        Drum::ALL.iter().zip(&self.strips).filter(|(_, s)| s.awake && s.struck < long).fold(0, |keys, (d, s)| keys | 1 << key_of(*d, s.conga))
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        let loud = Drum::ALL.iter().zip(&self.strips).find(|(d, s)| key_of(**d, s.conga) == key)?.1.goal;
        Some(MIDDLE + (1.0 - MIDDLE) * (loud - 1.0).clamp(0.0, 1.0))
    }
    fn silent(&self) -> bool {
        // the rhythm may start without a note, and a host might not wake it for that
        false
    }
    fn part(&self, i: usize) -> &[f32] {
        &self.parts[i]
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.kit.fine(p.fine);
        self.settle(p);
        let mut goal = [0.0; KNOBS];
        let own = &p.sound;
        for (g, k) in goal.iter_mut().zip(own.balance.iter().chain(&p.level).chain(&own.tune).chain(&own.decay).chain(&[audio_taper(p.volume)])) { *g = *k }
        let [turn, fade] = [TURN_S, FADE_S].map(|t| 1.0 - (-1.0 / (t * self.sr)).exp());
        let (still, longest) = ((QUIET_S * self.sr) as u32, (LONGEST_S * self.sr) as u32);
        let mut sound = self.switched(p);
        for (i, o) in out.iter_mut().enumerate() {
            if let Some(place) = self.leader.next(&self.score, p.every, self.sr) {
                self.step(place, p);
                sound = self.switched(p);
            }
            if let Some(left) = &mut self.mute {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    self.mute = None;
                    for s in self.strips.iter_mut().filter(|s| s.own) { s.goal = 0.0 }
                }
            }
            let k = self.smooth.next(&goal);
            let (balance, rest) = k.split_at(GROUPS);
            let (level, rest) = rest.split_at(DRUMS);
            let (tune, rest) = rest.split_at(DRUMS);
            sound.balance.copy_from_slice(balance);
            sound.tune.copy_from_slice(tune);
            sound.decay.copy_from_slice(&rest[..DRUMS]);
            let volume = rest[DRUMS];
            // all of them share one capacitor before the mixer's amplifier, and every balance knob is part of how fast that follows
            let follow = 1.0 / (0.5 + mixer_seconds(&sound.balance) * self.sr);

            let awake = self.strips.each_ref().map(|s| s.awake);
            let y = self.kit.next(&awake, |kit| kit.next(&sound, &awake));
            let mut mix = 0.0;
            for (d, s) in self.strips.iter_mut().enumerate() {
                let mut v = 0.0;
                if s.awake {
                    s.gain += (s.goal - s.gain) * if s.goal > 0.0 { turn } else { fade };
                    let x = y[d];
                    v = s.gain * level[d] * kept(Drum::ALL[d]) * x;
                    (s.struck, s.quiet) = (s.struck.saturating_add(1), if x.abs() > QUIET { 0 } else { s.quiet + 1 });
                    if s.quiet > if sound.balance[Drum::ALL[d].group()] > 1e-3 { still } else { longest } {
                        s.awake = false;
                        self.kit.quiet(d);
                        self.kit.machine().rest(Drum::ALL[d]);
                    }
                }
                s.held += (v - s.held) * follow;
                self.parts[d][i] = if p.apart { -limited(v - s.held) } else { 0.0 };
                mix += if p.apart { 0.0 } else { v };
            }
            self.held += (mix - self.held) * follow;
            // the amplifier turns it over
            *o = -volume * MAKE_UP * limited(mix - self.held);
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
