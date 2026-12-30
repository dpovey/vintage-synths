//! Bass-R81's sound: one oscillator, a diode ladder, a decay-only envelope with an accent, and a sixteen-step pattern to play them.
//! What is worked out from the original's circuit, and what is our choice, is in notes/findings.md under Bass-R81.

use synth_dsp::{
    Smooth,
    accent::{Accent, Knobs, audio_taper},
    arp::Transport,
    bass_filter::{Linked, Parts},
    diode::DiodeLadder,
    highpass::HighPass,
    note_hz,
    notes::NoteStack,
    oversample::Decimate2,
    pattern::{Event, Pattern, Player},
    saw_square::SawSquare,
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
    pub pattern: Pattern,
}

/// The key that plays the pattern as it is written, and the lowest C of the pattern.
pub const LOW_C: i32 = 36;
/// Keys struck harder than this are accented: MIDI velocity 105 and up.
pub const HARD: f32 = 104.5 / 127.0;
/// A slide is a voltage through 100 k into 0.22 uF, so it takes the same time however far it goes.
const SLIDE_S: f32 = 0.022;
/// Semitones at either end of a keyboard's pitch wheel.
const BEND: f32 = 2.0;
/// The saw at the filter's input pair, in units of its tanh.
const DRIVE: f32 = 0.63;
/// How often the filter is fed back at full resonance: just short of ringing by itself, as the original is.
const FEEDBACK: f32 = 16.6;

/// Where the filter rings with its envelope at rest, in Hz.
fn cutoff_hz(knob: f32) -> f32 {
    311.0 * (0.87 + 7.28 * audio_taper(knob))
}

/// What calculates the filter: the formula, or the circuit from its parts, which costs several times as much and lets them be changed.
enum Filter {
    Formula(DiodeLadder),
    Circuit(Box<Linked>),
}
impl Filter {
    #[inline]
    fn process(&mut self, x: f32, hz: f32, resonance: f32, sr: f32) -> f32 {
        match self {
            Self::Formula(f) => f.process(x, hz, FEEDBACK * resonance, sr),
            Self::Circuit(f) => f.process(x as f64, hz as f64, resonance as f64) as f32,
        }
    }
}

pub struct Voice {
    sr: f32,
    osc: SawSquare,
    filter: Filter,
    /// The filter reaches the amplifier twice: through one capacitor, and by way of the resonance knob through another.
    taps: [HighPass; 2],
    contour: Accent,
    /// The last note that was started has an accent.
    accent: bool,
    dec: Decimate2,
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
    idle: bool,
}

impl Voice {
    /// Calculates the filter from these parts instead of by the formula. It allocates, so not while it plays.
    pub fn with_parts(mut self, parts: Parts) -> Self {
        self.filter = Filter::Circuit(Box::new(Linked::new(parts, 2.0 * self.sr as f64)));
        self
    }
    fn start(&mut self, note: i32, accent: bool) {
        self.target = note.clamp(0, 127) as f32;
        (self.note, self.slide) = (self.target, false);
        self.contour.trigger(accent);
        self.accent = accent;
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
            Event::End => self.contour.release(),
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
        self.contour.release();
        if on { self.player.start(&p.pattern) } else { self.player.stop(); }
    }
    fn after_release(&mut self, p: &Patch) {
        self.settle(p);
        if self.player.running() { return }
        match self.notes.current() {
            None => self.contour.release(),
            Some(h) if h.note as f32 != self.target && self.contour.gate() => self.slide(h.note as i32),
            Some(_) => {}
        }
    }
}

impl Engine for Voice {
    type Patch = Patch;
    fn new(sr: f32) -> Self {
        Self {
            sr,
            osc: SawSquare::default(),
            filter: Filter::Formula(DiodeLadder::default()),
            taps: Default::default(),
            contour: Accent::new(sr),
            accent: false,
            dec: Decimate2::default(),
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
            idle: true,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.settle(p);
        let legato = self.contour.gate() && self.notes.current().is_some();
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
        self.contour.release();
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
        if self.contour.gate() { 1 << self.target as u8 } else { 0 }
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
        let (sr, sr2) = (self.sr, 2.0 * self.sr);
        let goal = [p.tuning.0, p.cutoff, p.resonance, p.env_mod, p.decay, p.accent, p.volume];
        let glide = 1.0 - (-1.0 / (SLIDE_S * sr)).exp();
        for o in out.iter_mut() {
            if let Some(e) = self.player.next(&p.pattern, sr) { self.play(e) }
            let [tuning, cutoff, resonance, env_mod, decay, accent, volume] = self.smooth.next(&goal);
            self.note = if self.slide { self.note + (self.target - self.note) * glide } else { self.target };
            let c = self.contour.next(&Knobs { env_mod, decay, accent, resonance });
            self.idle = self.contour.silent();
            let mut y = [0.0; 2];
            if !self.idle {
                let hz = note_hz(self.note + 0.01 * tuning + BEND * self.bend);
                let fc = (cutoff_hz(cutoff) * c.cutoff.exp()).min(28_000.0);
                for y in &mut y {
                    let x = DRIVE * self.osc.next(hz, p.square, sr2);
                    let f = self.filter.process(x, fc, resonance, sr2);
                    let [straight, by_knob] = &mut self.taps;
                    *y = c.level * (straight.process(f, 72.0, sr2) + 2.2 * resonance * by_knob.process(f, 159.0, sr2));
                }
            }
            *o = LEVEL * volume * volume * self.dec.process(y[0], y[1]);
        }
        right.copy_from_slice(out);
    }
}

/// Puts a plain note at the level of the other synths.
const LEVEL: f32 = 1.5;

#[cfg(test)]
mod tests;
