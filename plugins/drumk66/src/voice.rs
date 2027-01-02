//! Drum-K66's engine: which key or clock strikes which voice, and how loud the jack is for the host.

use crate::beat::{self, Leader, Rows, Score};
use crate::kit::{DRUMS, Drum, KNOBS, Kit, Panel};
use synth_dsp::{
    Smooth,
    arp::Transport,
    overload,
    stepped::{Machine, Stepped},
};
use synth_plugin::Engine;

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub panel: Panel,
    pub score: Score,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    /// Its circuits are solved in finer steps than live playing needs.
    pub fine: bool,
}

/// The key that runs the rhythm while it is down.
pub const RUN_KEY: u8 = 24;
/// What a key plays: General MIDI's map, where these voices have a place in it. The guiro has a long and a short scrape.
pub fn struck(key: u8) -> Option<(Drum, bool)> {
    use Drum::*;
    Some(match key {
        35 | 36 => (Bass, false),
        38 => (Snare1, false),
        40 => (Snare2, false),
        37 => (Rim, false),
        42 | 44 | 46 => (Hat, false),
        49 | 52 | 55 | 57 => (Cymbal1, false),
        51 | 53 | 59 => (Cymbal2, false),
        56 => (CowBell, false),
        62..=64 => (Conga, false),
        61 => (LargeBongo, false),
        60 => (SmallBongo, false),
        75 => (Claves, false),
        58 => (Quijada, false),
        74 => (Guiro, false),
        73 => (Guiro, true),
        54 => (Tambourine, false),
        _ => return None,
    })
}
/// The key a voice is shown by.
pub const fn key_of(d: Drum) -> u8 {
    use Drum::*;
    match d {
        Bass => 36, Snare1 => 38, Snare2 => 40, Rim => 37, Hat => 42, Cymbal1 => 49, Cymbal2 => 51, CowBell => 56, Conga => 64, LargeBongo => 61, SmallBongo => 60, Claves => 75, Quijada => 58, Guiro => 74,
        Tambourine => 54,
    }
}
/// How long a stroke lasts. The voices take only its start; only the guiro's goes on with it.
const STROKE_S: f64 = 0.005;
/// How many clocks a key's scrape lasts, long and short.
const SCRAPES: [f64; 2] = [11.0, 5.0];
/// From this velocity up a key plays as the rhythm does; from here down it turns its voice down, which the original can't do.
const PLAIN: f32 = 90.0 / 127.0;

/// Full scale in volts at the jack, and how much the sound is turned up to be about as loud as the other synths.
pub const FULL: f32 = 1.0;
/// How long a voice's light stays on.
const LIGHT_S: f32 = 0.09;

/// Where the circuits are solved more often than `DEAR_HZ` in real time, only so many sounds ring at once, in all copies together. Without a limit all voices by hand in sixteenths can take longer than they last (F-2075).
const DEAR_HZ: f32 = 130e3;
const MOST: usize = 18;

impl Machine for Kit {
    fn new(sr: f32) -> Self { Self::new(sr) }
    fn settle(&mut self) { self.settle() }
}

pub struct Voice {
    sr: f32,
    kit: Stepped<Kit, 1>,
    leader: Leader,
    /// Samples since each voice was struck.
    since: [u32; DRUMS],
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    /// Where the song is, until the leader has been told.
    news: Option<Transport>,
    playing: bool,
    /// The rhythm has run at the TEMPO knob's tempo since the song last played.
    own: bool,
    run_key: bool,
    /// The switch said so at the last block.
    on: bool,
    smooth: Smooth<KNOBS>,
}

impl Voice {
    fn strike(&mut self, d: Drum, seconds: f64, loud: f32) {
        self.since[d as usize] = 0;
        self.fresh_keys |= 1 << key_of(d);
        // a bounce can wait, and there `live_hz` is 0
        let most = if self.kit.live_hz() > DEAR_HZ { MOST } else { usize::MAX };
        let kit = self.kit.machine();
        kit.most(most);
        kit.hit(d, seconds, loud);
    }
    fn clock(&mut self, rows: &Rows, at: usize, p: &Patch) {
        let clock = self.leader.clock_seconds();
        let silent = |d: Drum| match d { Drum::Quijada => p.panel.quijada == 0.0, Drum::Guiro => p.panel.guiro == 0.0, Drum::Tambourine => p.panel.tambourine == 0.0, _ => false };
        for d in Drum::ALL {
            let row = rows[d as usize];
            if beat::begins(row, at) && !silent(d) { self.strike(d, if d == Drum::Guiro { beat::lasts(row, at) as f64 * clock } else { STROKE_S }, 1.0) }
        }
    }
    /// Takes up what the song, the keys and the switches say about whether the rhythm runs.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.leader.follow(&Transport { tempo, ..t });
        }
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == std::mem::replace(&mut self.on, on) { return }
        if on { self.leader.start() } else { self.leader.stop() }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        // read here, and not when the first rhythm starts
        beat::book();
        Self { sr, kit: Stepped::new(sr), leader: Leader::default(), since: [u32::MAX; DRUMS], fresh_keys: 0, news: None, playing: false, own: false, run_key: false, on: false, smooth: Smooth::new(sr) }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        // before the stroke, or a change of steps would silence it
        self.kit.fine(p.fine);
        if note == RUN_KEY { self.run_key = true }
        else if let Some((d, short)) = struck(note) {
            let seconds = if d == Drum::Guiro { SCRAPES[short as usize] * if self.playing { self.leader.clock_seconds() } else { beat::CLOCK * 60.0 / p.tempo as f64 } } else { STROKE_S };
            self.strike(d, seconds, (velocity / PLAIN).min(1.0).powi(2));
        }
        self.settle(p);
    }
    // a voice sounds as long as it does, however short the key
    fn note_off(&mut self, note: u8, p: &Patch) {
        if note == RUN_KEY { self.run_key = false }
        self.settle(p);
    }
    fn pedal(&mut self, _: bool, _: &Patch) {}
    // the original has nothing for these to move
    fn bend(&mut self, _: f32) {}
    fn wheel(&mut self, _: f32) {}
    // the rhythm runs on, as it does not hang on a note
    fn all_off(&mut self) {
        self.run_key = false;
        self.kit.machine().silence();
    }
    fn reset(&mut self) {
        self.kit.settle();
        (self.leader, self.news, self.playing, self.own) = (Leader::default(), None, false, false);
        (self.run_key, self.on, self.fresh_keys, self.smooth, self.since) = (false, false, 0, Smooth::new(self.sr), [u32::MAX; DRUMS]);
    }
    fn ahead(&mut self, on: bool) { self.kit.ahead(on) }
    fn transport(&mut self, t: &Transport) { self.news = Some(*t) }
    fn tempo(&self, p: &Patch) -> Option<f64> {
        // also after it has stopped, for the echoes that still sound
        self.own.then_some(p.tempo as f64)
    }
    fn light(&self) -> bool { self.leader.running() }
    fn step(&self) -> Option<usize> { self.leader.place() }
    fn sounding(&self) -> u128 {
        let long = (LIGHT_S * self.sr) as u32;
        Drum::ALL.iter().zip(&self.since).filter(|(_, s)| **s < long).fold(0, |keys, (d, _)| keys | 1 << key_of(*d))
    }
    fn struck(&mut self) -> u128 { std::mem::take(&mut self.fresh_keys) }
    fn strength(&self, key: u8) -> Option<f32> { struck(key).map(|_| PLAIN) }
    fn silent(&self) -> bool {
        // the rhythm may start without a note, and a host might not wake it for that
        false
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.kit.fine(p.fine);
        self.settle(p);
        let goal = p.panel.knobs();
        for (l, r) in out.iter_mut().zip(right.iter_mut()) {
            if let Some((rows, at)) = self.leader.next(&p.score, self.sr) { let rows = *rows; self.clock(&rows, at, p) }
            let knobs = self.smooth.next(&goal);
            let [y] = self.kit.next(&[true], |kit| [kit.next(&knobs)]);
            for s in &mut self.since { *s = s.saturating_add(1) }
            let y = overload(y / FULL);
            (*l, *r) = (y, y);
        }
    }
}

#[cfg(test)]
mod tests;
