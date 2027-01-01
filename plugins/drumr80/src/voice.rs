//! Drum-R80's engine: which key or step strikes which sound and how hard, what each of the eleven channels then gives, and their mix.

use crate::kit::{CHANNELS, Channel, Kit, Sound};
use synth_dsp::{
    Smooth,
    taper::audio_taper,
    arp::Transport,
    overload,
    rhythm::{Drummer, Part, Rhythm},
    made::Made,
    stepped::{Machine, Stepped},
};
use synth_plugin::{BLOCK, Engine, READINGS};

/// A pattern's rows: the accents, then the channels in their order. Bit 0 is step 1.
pub const ROWS: usize = CHANNELS + 1;
pub const PARTS: usize = 3;
pub type Rows = [u16; ROWS];

/// Everything the panel sets.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// Knobs are 0..1. The channel's switch says which of its two sounds the pattern plays.
    pub sound: Sound,
    pub accent: f32,
    pub volume: f32,
    /// While the song does not play.
    pub tempo: f32,
    pub run: bool,
    /// It also runs while the song plays.
    pub with_song: bool,
    pub fill: bool,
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

/// What a key plays, by General MIDI's drum map; the rest of its cymbals are this one, and an electronic kit's second zones are the drum's.
/// The second is which of the channel's two sounds, where it has two: `true` is the upper one on the panel.
pub fn struck(key: u8) -> Option<(Channel, bool)> {
    use Channel::*;
    Some(match key {
        35 | 36 => (Bass, false),
        38 | 40 => (Snare, false),
        41 | 43 | 58 => (LowTom, false),
        45 | 47 => (MidTom, false),
        48 | 50 => (HighTom, false),
        64 => (LowTom, true),
        63 => (MidTom, true),
        62 => (HighTom, true),
        37 => (Rim, false),
        75 => (Rim, true),
        39 => (Clap, false),
        69 | 70 | 82 => (Clap, true),
        56 => (Bell, false),
        49 | 51 | 52 | 53 | 55 | 57 | 59 => (Cymbal, false),
        26 | 46 => (OpenHat, false),
        22 | 42 | 44 => (ClosedHat, false),
        _ => return None,
    })
}
/// The key a channel's sound is shown by.
pub const fn key_of(c: Channel, upper: bool) -> u8 {
    use Channel::*;
    match (c, upper) {
        (Bass, _) => 36,
        (Snare, _) => 38,
        (LowTom, false) => 43,
        (LowTom, true) => 64,
        (MidTom, false) => 45,
        (MidTom, true) => 63,
        (HighTom, false) => 48,
        (HighTom, true) => 62,
        (Rim, false) => 37,
        (Rim, true) => 75,
        (Clap, false) => 39,
        (Clap, true) => 70,
        (Bell, _) => 56,
        (Cymbal, _) => 49,
        (OpenHat, _) => 46,
        (ClosedHat, _) => 42,
    }
}

/// The height of the trigger for a plain step, and what a full accent adds.
const PLAIN: f32 = 4.4;
const MORE: f32 = 10.0;
/// The velocity that plays like a plain step. From there up it leads to an accented step as ACCENT has it; below, the sound of a plain step
/// is turned down, which the original can't do.
const MIDDLE: f32 = 64.0 / 127.0;
/// Trigger volts, and how loud what they start is.
fn strike(velocity: f32, accent: f32) -> (f32, f32) {
    let over = ((velocity - MIDDLE) / (1.0 - MIDDLE)).clamp(0.0, 1.0);
    let under = (velocity / MIDDLE).clamp(0.0, 1.0);
    (PLAIN + MORE * accent * over, under * under)
}

/// How loud a channel is in the mix, from the resistors that lead there: volts there for a volt at its own output.
const MIX: [f32; CHANNELS] = [33.0 / 22.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 33.0 / 47.0, 33.0 / 47.0, 33.0 / 56.0, 33.0 / 47.0];
/// The mixer's amplifier can go no further than this many volts, and that is full scale here.
const RAIL: f32 = 13.0;
/// The mixer then has much to spare: a drum's peaks are far above how loud it seems. This makes a kit about as loud as the other synths.
/// A channel's own output goes without, so a channel is there as loud as it is in the mix with VOLUME at 0.7.
const MAKE_UP: f32 = 2.5;

/// A channel rests once it has been this quiet, in volts, for this long. One whose LEVEL is down is given the longest any sound lasts.
const QUIET: f32 = 3e-5;
/// The same for what is chopped: the noise and the six oscillators never stop, and 0.1 to 0.25 mV of them always gets through the choppers' own capacitance.
const QUIET_CHOPPED: f32 = 3e-4;
/// The hand clap's tail ends ever more slowly, as one over the time: this is 75 dB below its peak, and comes some seconds after it.
const QUIET_CLAP: f32 = 1e-3;
const CHOPPED: [Channel; 4] = [Channel::Snare, Channel::Cymbal, Channel::OpenHat, Channel::ClosedHat];
const QUIET_S: f32 = 0.06;
/// `upper`: the second of a channel's two sounds, as the maracas are.
fn quiet(c: Channel, upper: bool) -> f32 {
    match c { Channel::Clap if !upper => QUIET_CLAP, c if CHOPPED.contains(&c) => QUIET_CHOPPED, _ => QUIET }
}
const LONGEST_S: f32 = 6.0;
/// The time in which a sound's loudness follows a soft or a hard stroke, and in which one that is stopped fades.
const TURN_S: f32 = 0.001;
const FADE_S: f32 = 0.01;
/// How long a channel's light stays on.
const LIGHT_S: f32 = 0.09;

#[derive(Clone, Default)]
struct Strip {
    awake: bool,
    /// Samples since it was struck, and since it was last heard.
    struck: u32,
    quiet: u32,
    /// Which of its two sounds was struck last.
    upper: bool,
    /// How loud that is to be, and is.
    goal: f32,
    gain: f32,
    /// The height of the last trigger.
    volts: f32,
}

/// The kit, and as it was when new.
struct Rested {
    kit: Kit,
    rest: Kit,
}
impl Machine for Rested {
    fn new(sr: f32) -> Self {
        static MADE: Made<Kit> = Made::new();
        let kit = MADE.at(sr, || Kit::new(sr));
        Self { rest: kit.clone(), kit }
    }
    fn settle(&mut self) { self.kit.settle(&self.rest) }
}

pub struct Voice {
    sr: f32,
    kit: Stepped<Rested, CHANNELS>,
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
}
/// The ones that glide: the levels, the volume and ten more.
const KNOBS: usize = CHANNELS + 11;

impl Voice {
    fn hit(&mut self, c: Channel, upper: bool, velocity: f32, p: &Patch) {
        let (volts, loud) = strike(velocity, p.accent);
        self.strike(c, upper, volts, loud, p);
    }
    fn strike(&mut self, c: Channel, upper: bool, volts: f32, loud: f32, p: &Patch) {
        let s = &mut self.strips[c as usize];
        if !s.awake { s.gain = loud }
        (s.awake, s.struck, s.quiet, s.upper, s.goal, s.volts) = (true, 0, 0, upper, loud, volts);
        self.fresh_keys |= 1 << key_of(c, upper);
        let sound = self.switched(p);
        self.kit.machine().kit.hit(c, volts, &sound);
    }
    /// The panel's knobs, with the switches as the last strokes had them.
    fn switched(&self, p: &Patch) -> Sound {
        let up = |c: Channel| self.strips[c as usize].upper;
        Sound { conga: [up(Channel::LowTom), up(Channel::MidTom), up(Channel::HighTom)], claves: up(Channel::Rim), maracas: up(Channel::Clap), ..p.sound }
    }
    fn step(&mut self, (part, step): (Part, usize), p: &Patch) {
        let rows = &p.rows[part as usize];
        let on = |row: usize| rows[row] >> step & 1 == 1;
        let volts = PLAIN + if on(0) { MORE * p.accent } else { 0.0 };
        for c in Channel::ALL {
            if on(1 + c as usize) { self.strike(c, upper(c, &p.sound), volts, 1.0, p) }
        }
    }
    /// Takes up what the song, the keys and the switches say about whether the pattern runs.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.drummer.follow(&Transport { tempo, ..t });
        }
        if p.fill && !self.fill_was { self.drummer.fill() }
        self.fill_was = p.fill;
        let on = p.run || self.run_key || p.with_song && self.playing;
        self.own = !self.playing && (self.own || on);
        if on == self.drummer.running() { return }
        if on { self.drummer.start(&p.rhythm) } else { self.drummer.stop() }
    }
}

/// Which of a channel's two sounds the panel's switch has.
pub fn upper(c: Channel, s: &Sound) -> bool {
    match c {
        Channel::LowTom => s.conga[0],
        Channel::MidTom => s.conga[1],
        Channel::HighTom => s.conga[2],
        Channel::Rim => s.claves,
        Channel::Clap => s.maracas,
        _ => false,
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            sr, kit: Stepped::new(sr), strips: Default::default(), fresh_keys: 0, drummer: Drummer::default(), news: None, playing: false, own: false,
            run_key: false, fill_was: false, smooth: Smooth::new(sr), parts: [[0.0; BLOCK]; CHANNELS],
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        // before the stroke, or a change of steps would silence it
        self.kit.fine(p.fine);
        match note {
            RUN_KEY => self.run_key = true,
            FILL_KEY => self.drummer.fill(),
            _ => if let Some((c, upper)) = struck(note) { self.hit(c, upper, velocity, p) },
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
        if let Some((c @ (Channel::Cymbal | Channel::OpenHat), _)) = struck(note) && pressure >= 0.5 {
            self.strips[c as usize].goal = 0.0;
        }
    }
    fn all_off(&mut self) {
        self.run_key = false;
        for s in &mut self.strips { s.goal = 0.0 }
    }
    fn reset(&mut self) {
        self.kit.settle();
        self.strips = Default::default();
        (self.drummer, self.news, self.playing, self.own) = (Drummer::default(), None, false, false);
        (self.run_key, self.fill_was, self.fresh_keys, self.smooth) = (false, false, 0, Smooth::new(self.sr));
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
        Channel::ALL.iter().zip(&self.strips).filter(|(_, s)| s.awake && s.struck < long).fold(0, |keys, (c, s)| keys | 1 << key_of(*c, s.upper))
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        let volts = Channel::ALL.iter().zip(&self.strips).find(|(c, s)| key_of(**c, s.upper) == key)?.1.volts;
        Some(MIDDLE + (1.0 - MIDDLE) * (volts - PLAIN) / MORE)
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
        let s = &p.sound;
        let mut goal = [0.0; KNOBS];
        for (g, k) in goal.iter_mut().zip(&s.level) { *g = k.audio }
        goal[CHANNELS..].copy_from_slice(&[
            audio_taper(p.volume), s.bass_tone.audio, s.bass_decay.at, s.snare_tone.at, s.snappy.at, s.tuning[0].at, s.tuning[1].at, s.tuning[2].at,
            s.cymbal_tone.at, s.cymbal_decay.at, s.open_decay.at,
        ]);
        let [turn, fade] = [TURN_S, FADE_S].map(|t| 1.0 - (-1.0 / (t * self.sr)).exp());
        let (still, longest) = ((QUIET_S * self.sr) as u32, (LONGEST_S * self.sr) as u32);
        let mut sound = self.switched(p);
        for (i, o) in out.iter_mut().enumerate() {
            if let Some(place) = self.drummer.next(&p.rhythm, self.sr) {
                self.step(place, p);
                sound = self.switched(p);
            }
            let k = self.smooth.next(&goal);
            for (l, k) in sound.level.iter_mut().zip(&k) { l.audio = *k }
            let [volume, bass_tone, bass_decay, snare_tone, snappy, low, mid, high, cymbal_tone, cymbal_decay, open_decay] = std::array::from_fn(|i| k[CHANNELS + i]);
            sound.bass_tone.audio = bass_tone;
            sound.bass_decay.at = bass_decay;
            sound.snare_tone.at = snare_tone;
            sound.snappy.at = snappy;
            for (t, k) in sound.tuning.iter_mut().zip([low, mid, high]) { t.at = k }
            sound.cymbal_tone.at = cymbal_tone;
            sound.cymbal_decay.at = cymbal_decay;
            sound.open_decay.at = open_decay;

            let awake = self.strips.each_ref().map(|s| s.awake);
            let y = self.kit.next(&awake, |m| m.kit.next(&sound, &awake));
            let mut mix = 0.0;
            for (c, s) in self.strips.iter_mut().enumerate() {
                let mut v = 0.0;
                if s.awake {
                    s.gain += (s.goal - s.gain) * if s.goal > 0.0 { turn } else { fade };
                    let x = y[c].clamp(-RAIL, RAIL);
                    v = s.gain * x;
                    (s.struck, s.quiet) = (s.struck.saturating_add(1), if x.abs() > quiet(Channel::ALL[c], s.upper) { 0 } else { s.quiet + 1 });
                    if s.quiet > if sound.level[c].audio > 1e-3 { still } else { longest } {
                        s.awake = false;
                        self.kit.quiet(c);
                    }
                }
                self.parts[c][i] = if p.apart { v * MIX[c] / RAIL } else { 0.0 };
                mix += if p.apart { 0.0 } else { v * MIX[c] };
            }
            *o = volume * MAKE_UP * overload(mix / RAIL);
        }
        right.copy_from_slice(out);
    }
}

#[cfg(test)]
mod tests;
