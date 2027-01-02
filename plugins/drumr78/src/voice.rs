//! Drum-R78's engine: which key or clock triggers which voice and for how long, when the gate before the jacks opens and closes, and the two jacks.

use crate::beat::{self, ACCENT, FAST, Leader, Rows, SOFT, Score};
use crate::kit::{Drum, Fades, KNOBS, Kit, Panel};
use synth_dsp::{
    Smooth,
    arp::Transport,
    overload,
    stepped::{Machine, Stepped},
};
use synth_plugin::{BLOCK, Engine, READINGS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outputs { Low, High, Apart }

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub panel: Panel,
    pub score: Score,
    /// CANCEL VOICE: cymbal and hi-hat, bass drum, snare drum, cow bell and claves.
    pub cancel: [bool; 4],
    /// FADE IN and FADE OUT: off, short, long.
    pub fades: [usize; 2],
    pub manual: bool,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    pub outputs: Outputs,
    /// Its circuits are solved in finer steps than live playing needs.
    pub fine: bool,
}

/// The keys that run the rhythm while they are down, and ask for the variation.
pub const RUN_KEY: u8 = 24;
pub const VARY_KEY: u8 = 25;
/// What a key plays: General MIDI's map, where these voices have a place in it. Tambourine and guiro have a second stroke, softer or shorter.
pub fn struck(key: u8) -> Option<(Drum, bool)> {
    use Drum::*;
    Some(match key {
        35 | 36 => (Bass, false),
        38 | 40 => (Snare, false),
        37 => (Rim, false),
        42 | 44 | 46 => (Hat, false),
        49 | 51 | 52 | 55 | 57 | 59 => (Cymbal, false),
        69 | 70 => (Maracas, false),
        75 => (Claves, false),
        56 => (Bell, false),
        60 => (HighBongo, false),
        61 => (LowBongo, false),
        62..=64 => (Conga, false),
        54 => (Tambourine, false),
        82 => (Tambourine, true),
        74 => (Guiro, false),
        73 => (Guiro, true),
        53 => (Metal, false),
        _ => return None,
    })
}
/// The key a voice is shown by.
pub const fn key_of(d: Drum) -> u8 {
    use Drum::*;
    match d {
        Bass => 36, Snare => 38, Rim => 37, Hat => 42, Cymbal => 49, Maracas => 70, Claves => 75, Bell => 56, HighBongo => 60, LowBongo => 61, Conga => 64, Tambourine => 54, Guiro => 74, Metal => 53,
    }
}
/// A trigger lasts for the high part of the clock. The service notes draw it a little longer than the low part, at 58 to 67 %.
const DUTY: f64 = 0.6;
/// How long a key's trigger lasts. The voices take only its start, and can be struck again once it is over.
const KEY_S: f64 = 0.005;
/// How many clocks a key's scrape lasts, slow and fast.
const SCRAPES: [f64; 2] = [11.0, 5.0];
/// From this velocity up, a key also triggers the accent; from here down it turns its voice down, which the original can't do.
const HARD: f32 = 112.0 / 127.0;
const PLAIN: f32 = 90.0 / 127.0;
/// The rhythm whose maracas also sound in the metallic beat (S104b on the logic board).
const SWING: usize = 9;

/// Full scale in volts at either jack: about what the amplifier can give LOW with VOLUME up (`the_jacks_are_within_full_scale`).
pub const FULL: f32 = 2.5;
/// The two outputs of their own go without this, which makes a rhythm about as loud as the other synths.
const MAKE_UP: f32 = 3.5;
/// How long OUTPUT takes from one jack to the other.
const CROSS_S: f32 = 0.005;
/// How long a voice's light stays on.
const LIGHT_S: f32 = 0.09;

impl Machine for Kit {
    fn new(sr: f32) -> Self { Self::new(sr) }
    fn settle(&mut self) { self.settle() }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gate {
    /// Open: for the rhythm, or for the keys while that stands still.
    Up,
    /// The rhythm was stopped and fades; it goes on until nothing is heard of it.
    Closing,
}

pub struct Voice {
    sr: f32,
    kit: Stepped<Kit, 2>,
    leader: Leader,
    gate: Gate,
    /// Samples since each voice was struck, and how hard.
    since: [u32; Drum::ALL.len()],
    hard: [bool; Drum::ALL.len()],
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
    manual_was: bool,
    smooth: Smooth<KNOBS>,
    /// How much of each jack is in the mix, once anything has played.
    mixed: Option<[f32; 2]>,
    parts: [[f32; BLOCK]; 2],
}

impl Voice {
    fn strike(&mut self, d: Drum, second: bool, seconds: f64, loud: f32, hard: bool, past: bool) {
        (self.since[d as usize], self.hard[d as usize]) = (0, hard);
        self.fresh_keys |= 1 << key_of(d);
        self.kit.machine().hit(d, second, seconds, loud, past);
    }
    fn clock(&mut self, rows: &Rows, at: usize, p: &Patch) {
        let clock = self.leader.clock_seconds();
        let begins = |row: usize| beat::begins(rows[row], at);
        let [cymbals, bass, snare, bells] = p.cancel;
        let silent = |d: Drum| match d {
            Drum::Cymbal | Drum::Hat => cymbals,
            Drum::Bass => bass,
            Drum::Snare => snare,
            Drum::Bell | Drum::Claves => bells,
            Drum::Tambourine => p.panel.tambourine == 0.0,
            Drum::Guiro => p.panel.guiro == 0.0,
            _ => false,
        };
        let hard = begins(ACCENT);
        for d in Drum::ALL {
            if begins(d as usize) && !silent(d) {
                let clocks = if d == Drum::Guiro { beat::lasts(rows[d as usize], at) as f64 } else { DUTY };
                self.strike(d, false, clocks * clock, 1.0, hard, false);
            }
        }
        if begins(SOFT) && !silent(Drum::Tambourine) { self.strike(Drum::Tambourine, true, DUTY * clock, 1.0, hard, false) }
        if begins(FAST) && !silent(Drum::Guiro) { self.strike(Drum::Guiro, true, beat::lasts(rows[FAST], at) as f64 * clock, 1.0, hard, false) }
        // it has no trigger of its own: it hangs on cymbal's and hi-hat's, or on the tambourine's when those are cancelled
        let jingles = begins(SOFT) || begins(Drum::Tambourine as usize);
        let metal = if cymbals { jingles } else { begins(Drum::Cymbal as usize) || begins(Drum::Hat as usize) || p.score.rhythm == SWING && begins(Drum::Maracas as usize) };
        if metal && p.panel.metal > 0.0 { self.strike(Drum::Metal, false, DUTY * clock, 1.0, hard, false) }
        if hard { self.kit.machine().accent(DUTY * clock, false) }
    }
    /// Takes up what the song, the keys and the switches say about whether the rhythm runs.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.leader.follow(&Transport { tempo, ..t });
        }
        if p.manual && !self.manual_was { self.leader.vary() }
        self.manual_was = p.manual;
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == std::mem::replace(&mut self.on, on) { return }
        if on {
            // the gate comes up from where it is: shut, unless it was still closing
            if self.gate == Gate::Up && p.fades[0] > 0 { self.kit.machine().shut() }
            self.gate = Gate::Up;
            self.leader.start();
        } else {
            self.gate = Gate::Closing;
            if p.fades[1] == 0 { self.leader.stop() }
        }
    }
    /// It is silent after a stop: open again.
    fn reopen(&mut self) {
        self.leader.stop();
        self.gate = Gate::Up;
        self.kit.machine().open();
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        // read here, and not when the first rhythm starts
        beat::book();
        Self {
            sr, kit: Stepped::new(sr), leader: Leader::default(), gate: Gate::Up, since: [u32::MAX; Drum::ALL.len()], hard: [false; Drum::ALL.len()], fresh_keys: 0, news: None, playing: false, own: false,
            run_key: false, on: false, manual_was: false, smooth: Smooth::new(sr), mixed: None, parts: [[0.0; BLOCK]; 2],
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        // before the stroke, or a change of steps would silence it
        self.kit.fine(p.fine);
        match note {
            RUN_KEY => self.run_key = true,
            VARY_KEY => self.leader.vary(),
            _ => if let Some((d, second)) = struck(note) {
                // a key is as loud while the rhythm fades as at any other time
                let past = self.gate == Gate::Closing || !self.kit.machine().full();
                let hard = velocity >= HARD;
                let seconds = if d == Drum::Guiro { SCRAPES[second as usize] * self.leader.clock_seconds() } else { KEY_S };
                let loud = (velocity / PLAIN).min(1.0).powi(2);
                self.strike(d, second, seconds, loud, hard, past);
                if matches!(d, Drum::Hat | Drum::Cymbal) && p.panel.metal > 0.0 { self.strike(Drum::Metal, false, KEY_S, loud, hard, past) }
                if hard { self.kit.machine().accent(KEY_S, past) }
            },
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
    fn press(&mut self, _: u8, _: f32) {}
    // the rhythm runs on, as it does not hang on a note
    fn all_off(&mut self) {
        self.run_key = false;
        self.kit.machine().silence();
    }
    fn reset(&mut self) {
        self.kit.settle();
        (self.leader, self.news, self.playing, self.own, self.gate) = (Leader::default(), None, false, false, Gate::Up);
        (self.run_key, self.on, self.manual_was, self.fresh_keys, self.smooth) = (false, false, false, 0, Smooth::new(self.sr));
        (self.since, self.hard, self.mixed) = ([u32::MAX; Drum::ALL.len()], [false; Drum::ALL.len()], None);
    }
    fn ahead(&mut self, on: bool) { self.kit.ahead(on) }
    fn transport(&mut self, t: &Transport) { self.news = Some(*t) }
    fn tempo(&self, p: &Patch) -> Option<f64> {
        // also after it has stopped, for the echoes that still sound
        self.own.then_some(p.tempo as f64)
    }
    fn light(&self) -> bool { self.leader.running() }
    /// The clock within two measures, which is as long as a program is.
    fn step(&self) -> Option<usize> { self.leader.place().map(|(n, at)| n.rem_euclid(2) as usize * beat::CLOCKS + at) }
    /// 1 while the variation plays or is to come.
    fn readings(&self) -> [f32; READINGS] { [self.leader.varies() as u8 as f32, 0.0, 0.0, 0.0] }
    fn sounding(&self) -> u128 {
        let long = (LIGHT_S * self.sr) as u32;
        Drum::ALL.iter().zip(&self.since).filter(|(_, s)| **s < long).fold(0, |keys, (d, _)| keys | 1 << key_of(*d))
    }
    fn struck(&mut self) -> u128 { std::mem::take(&mut self.fresh_keys) }
    fn strength(&self, key: u8) -> Option<f32> {
        let (d, _) = struck(key)?;
        Some(if self.hard[d as usize] { 1.0 } else { PLAIN })
    }
    fn silent(&self) -> bool {
        // the rhythm may start without a note, and a host might not wake it for that
        false
    }
    fn part(&self, i: usize) -> &[f32] { &self.parts[i] }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.kit.fine(p.fine);
        self.settle(p);
        let goal = p.panel.knobs();
        let jacks = match p.outputs { Outputs::Low => [1.0, 0.0], Outputs::High => [0.0, 1.0], Outputs::Apart => [0.0; 2] };
        let (mut mixed, step) = (self.mixed.unwrap_or(jacks), 1.0 / (CROSS_S * self.sr));
        for (i, (l, r)) in out.iter_mut().zip(right.iter_mut()).enumerate() {
            if let Some((rows, at)) = self.leader.next(&p.score, self.sr) { let rows = *rows; self.clock(&rows, at, p) }
            let knobs = self.smooth.next(&goal);
            let fades = Fades { up: self.gate == Gate::Up, each: p.fades };
            let y = self.kit.next(&[true; 2], |kit| kit.next(&knobs, fades)).map(|y| y / FULL);
            if self.gate == Gate::Closing && self.kit.machine().faded() { self.reopen() }
            for s in &mut self.since { *s = s.saturating_add(1) }
            for (m, to) in mixed.iter_mut().zip(jacks) { *m += (to - *m).clamp(-step, step) }
            let apart = (1.0 - mixed[0] - mixed[1]).max(0.0);
            for (part, y) in self.parts.iter_mut().zip(y) { part[i] = apart * y }
            let y = overload(MAKE_UP * (mixed[0] * y[0] + mixed[1] * y[1]));
            (*l, *r) = (y, y);
        }
        self.mixed = Some(mixed);
    }
}

#[cfg(test)]
mod tests;
