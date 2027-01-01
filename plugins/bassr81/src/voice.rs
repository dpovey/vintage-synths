//! Bass-R81's sound: the TB-303's circuits, solved part by part, and a sixteen-step pattern to play them.
//! What is worked out from the original's circuit, and what is our choice, is in notes/findings.md under Bass-R81.

use crate::circuits::{amplifier::Amplifier, control::{Control, Knobs}, oscillator::Oscillator};
use synth_dsp::{
    Smooth,
    arp::Transport,
    bass_filter::{Loaded, Parts},
    notes::NoteStack,
    oversample::Decimate2,
    pattern::{Event, Pattern, Player},
    stepped::{Machine, Stepped},
    unit::Cents,
};
use synth_plugin::Engine;

/// When the pattern plays, besides while `Patch::run` is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Never.
    Keys,
    /// While a key is down.
    HeldKey,
    /// While the song plays.
    Song,
}

/// Everything the panel sets, in plain units. Unlabelled amounts are 0..1, as the knobs turn.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub tuning: Cents,
    pub square: bool,
    pub cutoff: f32,
    pub resonance: f32,
    pub env_mod: f32,
    pub decay: f32,
    pub accent: f32,
    pub volume: f32,
    /// While the song does not play.
    pub tempo: f32,
    pub mode: Mode,
    pub run: bool,
    /// The host is told of `LATE_S`.
    pub reported: bool,
    pub pattern: Pattern,
}

/// The key that plays the pattern as it is written, and the lowest C of the pattern.
pub const LOW_C: i32 = 36;
/// Keys struck harder than this are accented: MIDI velocity 105 and up.
pub const HARD: f32 = 104.5 / 127.0;
/// A slide is a voltage through 100 k into 0.22 uF, so it takes the same time however far it goes.
const SLIDE_S: f32 = 0.022;
/// How long the circuit takes from a key or step until a plain note rises: it is at a tenth of its height just before, at half just after. Accents take 6 ms less.
const LATE_S: f32 = 0.015;
/// Semitones at either end of a keyboard's pitch wheel.
const BEND: f32 = 2.0;
/// What the saw and the square stand at on average, in volts: C17 holds that off the filter.
const MEAN: [f64; 2] = [8.09, 6.95];
/// Below these the amplifier is shut, in amperes, and nothing is left at the socket, in volts.
const SHUT: f64 = 1e-10;
const NOTHING: f64 = 1e-5;

/// What the sound goes through: solved in several steps for each of the host's samples.
struct Sound {
    osc: Oscillator,
    filter: Loaded,
    amplifier: Amplifier,
    square: bool,
    /// Nothing has sounded since it was settled: C17 is still to get the mean of the wave that comes.
    fresh: bool,
}
impl Sound {
    fn start(&mut self, square: bool) {
        let mean = MEAN[square as usize];
        self.osc.rest(mean);
        self.filter.rest(mean);
        (self.square, self.fresh) = (square, false);
    }
}
impl Machine for Sound {
    fn new(sr: f32) -> Self {
        let sr = sr as f64;
        let mut s = Self { osc: Oscillator::new(sr), filter: Loaded::new(Parts::STOCK, sr).expect("the stock parts make a circuit"), amplifier: Amplifier::new(sr), square: false, fresh: true };
        s.settle();
        s
    }
    fn settle(&mut self) {
        self.fresh = true;
        self.osc.settle();
        self.amplifier.steps.reset();
    }
}

pub struct Voice {
    sr: f32,
    /// The processor's gate, and what the envelopes and the accent make of it.
    gate: bool,
    control: Control,
    /// Into the ladder and the amplifier, a sample ago.
    amperes: [f64; 2],
    sound: Stepped<Sound, 1>,
    /// The last note that was started has an accent.
    accent: bool,
    notes: NoteStack,
    player: Player,
    /// Where the song is, until the player has been told.
    news: Option<Transport>,
    playing: bool,
    /// The pattern has run at the TEMPO knob's tempo since the song last played.
    own: bool,
    note: f32,
    target: f32,
    slide: bool,
    bend: f32,
    smooth: Smooth<7>,
    /// Samples in a row in which nothing came out.
    quiet: usize,
    idle: bool,
}

impl Voice {
    fn start(&mut self, note: i32, accent: bool) {
        self.target = note.clamp(0, 127) as f32;
        (self.note, self.slide) = (self.target, false);
        (self.gate, self.accent) = (true, accent);
        self.control.strike();
    }
    fn slide(&mut self, note: i32) {
        self.target = note.clamp(0, 127) as f32;
        self.slide = true;
    }
    /// The pattern's note at the key that is held.
    fn placed(&self, note: i8) -> i32 {
        self.notes.current().map_or(LOW_C, |h| h.note as i32) + note as i32
    }
    fn play(&mut self, e: Event) {
        match e {
            Event::Start { note, accent } => self.start(self.placed(note), accent),
            Event::Slide { note } => self.slide(self.placed(note)),
            Event::End => self.gate = false,
        }
    }
    /// Takes up what the song, the keys and the switches say about who plays: the pattern or the keyboard.
    fn settle(&mut self, p: &Patch) {
        if let Some(t) = self.news.take() {
            self.playing = t.beat.is_some();
            let tempo = if self.playing { t.tempo } else { p.tempo as f64 };
            self.player.follow(&Transport { tempo, ..t });
        }
        let on = p.run || match p.mode {
            Mode::Keys => false,
            Mode::HeldKey => self.notes.current().is_some(),
            Mode::Song => self.playing,
        };
        self.own = !self.playing && (self.own || on);
        if on == self.player.running() { return }
        self.gate = false;
        if on { self.player.start(&p.pattern) } else { self.player.stop(); }
    }
    fn after_release(&mut self, p: &Patch) {
        self.settle(p);
        if self.player.running() { return }
        match self.notes.current() {
            None => self.gate = false,
            Some(h) if h.note as f32 != self.target && self.gate => self.slide(h.note as i32),
            Some(_) => {}
        }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            sr,
            gate: false,
            control: Control::new(sr as f64),
            amperes: [0.0; 2],
            sound: Stepped::new(sr),
            accent: false,
            notes: NoteStack::default(),
            player: Player::default(),
            news: None,
            playing: false,
            own: false,
            note: LOW_C as f32,
            target: LOW_C as f32,
            slide: false,
            bend: 0.0,
            smooth: Smooth::new(sr),
            quiet: 0,
            idle: true,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.settle(p);
        let legato = self.gate && self.notes.current().is_some();
        self.notes.on(note, velocity);
        self.settle(p);
        if self.player.running() { return }
        if legato { self.slide(note as i32) } else { self.start(note as i32, velocity > HARD) }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        self.notes.off(note);
        self.after_release(p);
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.notes.pedal(on);
        self.after_release(p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    // the original has nothing to modulate with
    fn wheel(&mut self, _: f32) {}
    fn all_off(&mut self) {
        self.notes.clear();
        self.player.cut();
        self.gate = false;
    }
    fn reset(&mut self) {
        self.notes.clear();
        self.control.steps.reset();
        self.sound.settle();
        (self.gate, self.accent, self.amperes, self.quiet, self.idle) = (false, false, [0.0; 2], 0, true);
        (self.player, self.news, self.playing, self.own) = (Player::default(), None, false, false);
        (self.note, self.target, self.slide, self.smooth) = (LOW_C as f32, LOW_C as f32, false, Smooth::new(self.sr));
    }
    fn latency(&self, p: &Patch) -> f32 {
        if p.reported { LATE_S * self.sr } else { Decimate2::DELAY }
    }
    fn ahead(&mut self, on: bool) {
        self.sound.ahead(on);
    }
    fn transport(&mut self, t: &Transport) {
        self.news = Some(*t);
    }
    fn tempo(&self, p: &Patch) -> Option<f64> {
        // also after it has stopped, for the echoes that still sound
        self.own.then_some(p.tempo as f64)
    }
    fn light(&self) -> bool {
        self.player.running()
    }
    fn step(&self) -> Option<usize> {
        self.player.step()
    }
    fn sounding(&self) -> u128 {
        if self.gate { 1 << self.target as u8 } else { 0 }
    }
    fn strength(&self, _: u8) -> Option<f32> {
        self.player.running().then_some(if self.accent { 1.0 } else { 64.0 / 127.0 })
    }
    fn silent(&self) -> bool {
        // RUN or a song may start it without a note, and a host might not wake it for that
        false
    }

    fn render(&mut self, p: &Patch, out: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        self.sound.fine(false);
        let sr = self.sr;
        let goal = [p.tuning.0, p.cutoff, p.resonance, p.env_mod, p.decay, p.accent, p.volume];
        let glide = 1.0 - (-1.0 / (SLIDE_S * sr)).exp();
        for o in out.iter_mut() {
            if let Some(e) = self.player.next(&p.pattern, sr) { self.play(e) }
            let [tuning, cutoff, resonance, env_mod, decay, accent, volume] = self.smooth.next(&goal);
            self.note = if self.slide { self.note + (self.target - self.note) * glide } else { self.target };
            let pitch = self.note + 0.01 * tuning + BEND * self.bend;
            let was = self.amperes;
            self.amperes = self.control.next(self.gate, self.accent, &Knobs { cutoff, resonance, env_mod, decay, accent });
            let shut = !self.gate && self.amperes[1] < SHUT;
            if self.idle && shut {
                let steps = self.sound.steps();
                let s = self.sound.machine();
                s.osc.pass(pitch, steps);
                s.fresh |= s.square != p.square;
                *o = 0.0;
                continue;
            }
            let (now, steps) = (self.amperes, self.sound.steps() as f64);
            let (mut at, mut loudest) = (0.0, 0.0f64);
            let [y] = self.sound.next(&[true], |s| {
                at += 1.0 / steps;
                let [ladder, gain] = [0, 1].map(|i| was[i] + (now[i] - was[i]) * at);
                if s.fresh { s.start(p.square) }
                s.square = p.square;
                let wave = s.osc.next(pitch, p.square);
                let line = s.amplifier.next(s.filter.process(wave, ladder, resonance as f64), gain, volume);
                loudest = loudest.max(line.abs());
                [line as f32]
            });
            self.quiet = if shut && loudest < NOTHING { self.quiet + 1 } else { 0 };
            // what is still in the way down is as quiet
            self.idle = self.quiet > 64;
            *o = LEVEL * y;
        }
        right.copy_from_slice(out);
    }
}

/// Puts a plain note at the level of the other synths.
const LEVEL: f32 = 0.7;

#[cfg(test)]
mod tests;
