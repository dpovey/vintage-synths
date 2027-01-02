//! Drum-R81's engine: which key or step strikes which drum and how hard, the tempo's clock that the open hi-hat hears, and how loud the jack is for the host.

use crate::kit::{DRUMS, Drum, KNOBS, Kit};
use synth_dsp::{
    copies::COPIES,
    Smooth,
    arp::{Clock, Transport},
    overload,
    rhythm::{Drummer, Part, Rhythm},
    stepped::{Machine, Stepped},
};
use synth_plugin::{Engine, READINGS};

/// A pattern's rows: the accents, then the drums in their order. Bit 0 is step 1.
pub const ROWS: usize = DRUMS + 1;
pub const PARTS: usize = 3;
pub type Rows = [u16; ROWS];

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// The five levels and VOLUME, as the kit wants them.
    pub knobs: [f32; KNOBS],
    pub accent: f32,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    pub fill: bool,
    pub rhythm: Rhythm,
    /// A, B and the fill.
    pub rows: [Rows; PARTS],
    /// Its circuits are solved in finer steps than live playing needs.
    pub fine: bool,
}

/// The keys that run the pattern while they are down, and ask for a fill.
pub const RUN_KEY: u8 = 24;
pub const FILL_KEY: u8 = 25;
/// What a key plays, by General MIDI's drum map; its other toms and cymbals are these, and an electronic kit's second zones are the drum's.
pub fn struck(key: u8) -> Option<Drum> {
    use Drum::*;
    Some(match key {
        35 | 36 => Bass,
        38 | 40 => Snare,
        41 | 43 | 45 | 58 => LowTom,
        47 | 48 | 50 => HighTom,
        49 | 51 | 52 | 53 | 55 | 57 | 59 => Cymbal,
        26 | 46 => OpenHat,
        22 | 42 | 44 => ClosedHat,
        _ => return None,
    })
}
/// The key a drum is shown by.
pub const fn key_of(d: Drum) -> u8 {
    match d { Drum::Bass => 36, Drum::Snare => 38, Drum::LowTom => 43, Drum::HighTom => 48, Drum::Cymbal => 49, Drum::OpenHat => 46, Drum::ClosedHat => 42 }
}
/// The velocity that plays like a plain step. From there up it leads to an accented step as ACCENT has it; below, the sound of a plain step is turned down, which the original can't do.
const MIDDLE: f32 = 64.0 / 127.0;
/// The tempo's clock ticks this often in a beat.
const TICK: f64 = 1.0 / 48.0;
/// Full scale in volts at the jack, which makes a kit about as loud as the other synths.
pub const FULL: f32 = 1.3;
/// How long a drum's light stays on.
const LIGHT_S: f32 = 0.09;

impl Machine for Kit {
    fn new(sr: f32) -> Self { Self::new(sr) }
    fn settle(&mut self) { self.settle() }
}

pub struct Voice {
    sr: f32,
    kit: Stepped<Kit, 1>,
    drummer: Drummer,
    ticks: Clock,
    /// Samples since each drum was struck, and how hard that was, from 0 to 1 as a velocity.
    since: [u32; DRUMS],
    hard: [f32; DRUMS],
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    /// Where the song is, until the player has been told.
    news: Option<Transport>,
    playing: bool,
    /// The pattern has run at the TEMPO knob's tempo since the song last played.
    own: bool,
    run_key: bool,
    fill_was: bool,
    smooth: Smooth<KNOBS>,
}

/// Live and in steps so fine as with FINE, all seven drums by hand with four copies take more than a core, so strokes then get only two. A host that renders ahead of time can wait.
const DEAR_HZ: f32 = 130e3;
impl Voice {
    fn steps(&mut self, p: &Patch) {
        self.kit.fine(p.fine);
        let room = if self.kit.live_hz() > DEAR_HZ { 2 } else { COPIES };
        self.kit.machine().room(room);
    }
    fn strike(&mut self, d: Drum, velocity: f32, p: &Patch) {
        let (over, under) = (((velocity - MIDDLE) / (1.0 - MIDDLE)).clamp(0.0, 1.0), (velocity / MIDDLE).clamp(0.0, 1.0));
        (self.since[d as usize], self.hard[d as usize]) = (0, velocity);
        self.fresh_keys |= 1 << key_of(d);
        let kit = self.kit.machine();
        let [plain, accented] = kit.trigger(p.accent);
        kit.hit(d, plain + (accented - plain) * over as f64, under * under);
    }
    fn step(&mut self, (part, step): (Part, usize), p: &Patch) {
        let rows = &p.rows[part as usize];
        let on = |row: usize| rows[row] >> step & 1 == 1;
        for d in Drum::ALL { if on(1 + d as usize) { self.strike(d, if on(0) { 1.0 } else { MIDDLE }, p) } }
    }
    /// Takes up what the song, the keys and the switches say about whether the pattern runs.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let t = Transport { tempo: if self.playing { t.tempo } else { p.tempo as f64 }, ..t };
            self.drummer.follow(&t);
            self.ticks.follow(&t);
        }
        if p.fill && !self.fill_was { self.drummer.fill() }
        self.fill_was = p.fill;
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == self.drummer.running() { return }
        if on {
            self.drummer.start(&p.rhythm);
            self.ticks.restart(TICK);
        } else { self.drummer.stop() }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            sr, kit: Stepped::new(sr), drummer: Drummer::default(), ticks: Clock::default(), since: [u32::MAX; DRUMS], hard: [0.0; DRUMS], fresh_keys: 0, news: None, playing: false, own: false,
            run_key: false, fill_was: false, smooth: Smooth::new(sr),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        // before the stroke, or a change of steps would silence it
        self.steps(p);
        match note {
            RUN_KEY => self.run_key = true,
            FILL_KEY => self.drummer.fill(),
            _ => if let Some(d) = struck(note) { self.strike(d, velocity, p) },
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
        if let Some(d @ (Drum::Cymbal | Drum::OpenHat)) = struck(note) && pressure >= 0.5 { self.kit.machine().end(d) }
    }
    fn all_off(&mut self) {
        self.run_key = false;
        self.kit.machine().silence();
    }
    fn reset(&mut self) {
        self.kit.settle();
        (self.drummer, self.ticks, self.news, self.playing, self.own) = (Drummer::default(), Clock::default(), None, false, false);
        (self.run_key, self.fill_was, self.fresh_keys, self.smooth, self.since) = (false, false, 0, Smooth::new(self.sr), [u32::MAX; DRUMS]);
    }
    fn ahead(&mut self, on: bool) { self.kit.ahead(on) }
    fn transport(&mut self, t: &Transport) { self.news = Some(*t) }
    fn tempo(&self, p: &Patch) -> Option<f64> {
        // also after it has stopped, for the echoes that still sound
        self.own.then_some(p.tempo as f64)
    }
    fn light(&self) -> bool { self.drummer.running() }
    fn step(&self) -> Option<usize> { self.drummer.place().map(|p| p.1) }
    /// The part that plays, from 0.
    fn readings(&self) -> [f32; READINGS] { [self.drummer.place().map_or(0.0, |p| p.0 as u8 as f32), 0.0, 0.0, 0.0] }
    fn sounding(&self) -> u128 {
        let long = (LIGHT_S * self.sr) as u32;
        Drum::ALL.iter().zip(&self.since).filter(|(_, s)| **s < long).fold(0, |keys, (d, _)| keys | 1 << key_of(*d))
    }
    fn struck(&mut self) -> u128 { std::mem::take(&mut self.fresh_keys) }
    fn strength(&self, key: u8) -> Option<f32> { struck(key).map(|d| self.hard[d as usize]) }
    fn silent(&self) -> bool {
        // the pattern may start without a note, and a host might not wake it for that
        false
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.steps(p);
        self.settle(p);
        for (l, r) in out.iter_mut().zip(right.iter_mut()) {
            if self.ticks.next(TICK, self.sr) { self.kit.machine().tick() }
            if let Some(place) = self.drummer.next(&p.rhythm, self.sr) { self.step(place, p) }
            let knobs = self.smooth.next(&p.knobs);
            let [y] = self.kit.next(&[true], |kit| [kit.next(&knobs)]);
            for s in &mut self.since { *s = s.saturating_add(1) }
            let y = overload(y / FULL);
            (*l, *r) = (y, y);
        }
    }
}

#[cfg(test)]
mod tests;
