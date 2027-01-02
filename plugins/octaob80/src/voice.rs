//! Octa-Ob80's sound. Eight voices, each with two oscillators that can be synced, a mixer of switches, two low-pass filters of which
//! one is heard, two envelopes and a place in the stereo picture. They play one patch, or two with four voices each: one below a key
//! and one above it, or both on every key. An LFO for each patch, and one for the levers beside the keys. notes/findings.md says
//! where the ranges come from.

use synth_dsp::{
    Noise, Pink, Smooth,
    around::Pace,
    env::{Adsr, Env},
    filter::{MAX_FEEDBACK, OtaLadder},
    highpass::HighPass,
    lfo::{Lfo, LfoShape},
    note_hz,
    notes::{Assign, Assigner, Changes, NoteStack},
    oversample::Decimate2,
    svf::StateVariable,
    vco::Vco,
};
use synth_dsp::unit::Cents;
use synth_plugin::Engine;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave { Saw, Pulse }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape { Sine, Square, Random }
/// Of the LFO beside the keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeverShape { Sine, Saw, Square }

/// How the keyboard is shared.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Play {
    /// All voices play this half's patch, on every key.
    One(usize),
    /// The upper half begins at this key.
    Split(u8),
    Double,
}

impl Play {
    /// The keys that play a half, as bits.
    fn keys(self, half: usize) -> u128 {
        match self {
            Play::One(h) => if h == half { u128::MAX } else { 0 },
            Play::Split(at) => {
                let below = (1 << (at & 127)) - 1;
                if half == LOWER { below } else { !below }
            }
            Play::Double => u128::MAX,
        }
    }
    /// The voices of a half: the first, and how many.
    fn voices(self, half: usize) -> (usize, usize) {
        match self {
            Play::One(_) => (0, VOICES),
            _ => (half * VOICES / 2, VOICES / 2),
        }
    }
    fn is_one(self) -> bool {
        matches!(self, Play::One(_))
    }
}
pub const LOWER: usize = 0;

/// Everything the panel sets: the patches of the lower and the upper half, and how they share the keys.
#[derive(Clone, Copy, Debug)]
pub struct Both {
    pub halves: [Patch; 2],
    pub play: Play,
    /// -1 (lower) to 1 (upper), 0 in the middle. Like the next two, only while two patches play.
    pub balance: f32,
    /// Semitones each half is moved by.
    pub shift: [f32; 2],
    /// The levers beside the keys act on this half.
    pub levers: [bool; 2],
}

/// What the panel sets for one half. The fields from `volume` to `variation`, `steps`, `offset` and those from `lever_rate` on
/// are the whole synth's, and the same in both. Knobs are 0..1, as on the panel; the laws below turn them into units.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub volume: f32,
    /// How far apart the voices stand.
    pub spread: f32,
    /// The oscillators are tuned to each other.
    pub auto: bool,
    pub hold: bool,
    pub chord: bool,
    pub tune: Cents,
    pub variation: f32,
    pub porta: f32,
    pub unison: bool,
    pub detune: Cents,
    pub lfo_rate: f32,
    pub lfo_shape: Shape,
    pub fm_depth: f32,
    pub fm_osc: [bool; 2],
    pub fm_filter: bool,
    pub pwm_depth: f32,
    pub pwm_osc: [bool; 2],
    /// Semitones above the key.
    pub freq: [f32; 2],
    pub wave: [Wave; 2],
    pub width: f32,
    pub sync: bool,
    pub f_env: bool,
    pub cutoff: f32,
    pub resonance: f32,
    pub env_amt: f32,
    pub osc_1: bool,
    /// 0, HALF or 1.
    pub osc_2: f32,
    pub noise: bool,
    pub four_pole: bool,
    pub track: bool,
    pub vcf: Adsr,
    pub vca: Adsr,
    pub steps: bool,
    pub offset: bool,
    pub vel_filter: bool,
    pub vel_amp: bool,
    pub lever_rate: f32,
    pub lever_shape: LeverShape,
    pub lever_depth: f32,
    pub lever_osc: [bool; 2],
    pub bend_osc_2: bool,
    pub narrow: bool,
    /// Octaves.
    pub transpose: f32,
}

// What the knobs mean. `v` is 0..1.
pub fn lfo_hz(v: f32) -> f32 { 0.14 * 200f32.powf(v) }
/// With TRACK on, for the lowest key.
pub fn cutoff_hz(v: f32) -> f32 { BASE_HZ * (CUTOFF_OCTAVES * v).exp2() }
pub fn attack_s(v: f32) -> f32 { 0.0017 * 12000f32.powf(v) }
/// Decay and release, to within 1 %.
pub fn fall_s(v: f32) -> f32 { 0.005 * 8000f32.powf(v) }
/// Seconds an octave.
pub fn glide_s(v: f32) -> f32 { 4.0 * v * v }
/// The high part of the pulse, 0..1.
pub fn width(v: f32) -> f32 { 0.5 + 0.37 * v }

/// The levels of the lower and the upper half with BALANCE at `at`: as one goes up the other goes down, and neither ever to
/// nothing.
pub fn balance(at: f32) -> [f32; 2] {
    let t = BALANCE * (0.94 * at).tanh();
    [1.0 - t, 1.0 + t]
}

pub const HALF: f32 = 0.5;

const VOICES: usize = 8;
/// The lowest of the original's keys.
const LOWEST: f32 = 36.0;
/// The filters' cutoff with the knob at 0 and TRACK on, for that key: its pitch.
const BASE_HZ: f32 = 65.406;
const CUTOFF_OCTAVES: f32 = 5.0;
/// TRACK off also takes away the volt that stands for "no transposition".
const UNTRACKED: f32 = -1.0;
/// The filter envelope at full, in octaves, and how the circuit squashes its top.
const VCF_ENV: f32 = 9.0;
const SQUASH: f32 = 2.0;
/// The same on oscillator 2, in semitones.
const F_ENV: f32 = 12.0;
/// The LFO at full depth: semitones, octaves of the filter, share of a cycle.
const FM_OSC: f32 = 6.0;
const FM_FILTER: f32 = 3.4;
const PWM: f32 = 0.31;
/// The second LFO's semitones by its knob, and by the lever.
const LEVER_KNOB: f32 = 3.2;
const LEVER: f32 = 4.0;
/// How hard the triangle is driven to round it to a sine.
const ROUNDING: f32 = 1.79;
/// Levels at the filters, a saw at 1. The two-pole's mixer has more noise and passes less of everything.
const PULSE: f32 = 0.78;
const NOISE: f32 = 0.67;
const TWO_POLE_NOISE: f32 = 1.42 / NOISE;
const TWO_POLE: f32 = 0.47;
const DRIVE: f32 = 0.45;
/// The four-pole's loop gain at full RESONANCE; it would oscillate at 4.
const FEEDBACK: f32 = 3.7;
/// The two-pole's damping without resonance and with all of it, and its diodes: `StateVariable`.
const DAMPING: f32 = 1.8;
const DAMPING_LEFT: f32 = 0.02;
const DIODES: (f32, f32) = (2.7 * TWO_POLE, 0.19);
const OUTPUT: f32 = 0.42;
/// What the drop across a transistor leaves of BALANCE at a high VOLUME.
const BALANCE: f32 = 0.85;
/// How fast a voice's level and place follow the knobs.
const OUT_S: f32 = 0.005;
/// Where the voices stand at full SPREAD, in the order they are played: side to side, and never two in one place.
const PLACES: [f32; VOICES] = [-1.0, 1.0, -0.4, 0.4, -0.7, 0.7, -0.15, 0.15];
/// And where the voices of each half do while two patches play: as the factory sets them.
const SIDES: [f32; 2] = [-1.0, 1.0];

/// How one voice differs from an ideal one, each -1..1 before the Variation knob scales it.
#[derive(Clone, Copy)]
struct Quirks {
    pitch: [f32; 2],
    cutoff: f32,
    env_amt: f32,
    vcf: f32,
    vca: f32,
    width: f32,
    level: f32,
    glide: f32,
}

struct Voice {
    osc: [Vco; 2],
    couple: HighPass,
    two: StateVariable,
    four: OtaLadder,
    vcf: Env,
    vca: Env,
    /// Where the glide is. Its steps are too small to add up in single precision.
    note: f64,
    key: u8,
    velocity: f32,
    gate: bool,
    /// Whose patch it plays, until its tail has ended or it is given another note; with how many other voices, and where it stands.
    half: usize,
    crew: usize,
    place: f32,
    /// It began as one patch on all voices, so nothing that is for two reaches it.
    alone: bool,
    quirks: Quirks,
    /// Its level left and right, on the way to what the knobs say.
    out: [f32; 2],
    drift: [f32; 2],
    noise: Noise,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
}

impl Voice {
    fn new(i: usize) -> Self {
        let mut n = Noise::new(0x6d2b_79f5_u32.wrapping_mul(2 * i as u32 + 3));
        for _ in 0..8 { n.next(); }
        let mut q = || n.next();
        let quirks = Quirks { pitch: [q(), q()], cutoff: q(), env_amt: q(), vcf: q(), vca: q(), width: q(), level: q(), glide: q() };
        let phase = [0.5 + 0.49 * q(), 0.5 + 0.49 * q()];
        Self {
            osc: phase.map(Vco::at_phase),
            couple: HighPass::default(),
            two: StateVariable::new(DIODES.0, DIODES.1),
            four: OtaLadder::new(0.0),
            vcf: Env::default(),
            vca: Env::default(),
            note: 60.0,
            key: 60,
            velocity: 1.0,
            gate: false,
            half: LOWER,
            crew: VOICES,
            place: PLACES[i],
            alone: true,
            quirks,
            out: [0.0; 2],
            drift: [0.0; 2],
            noise: n,
            fresh: true,
        }
    }
    fn release(&mut self) {
        self.gate = false;
        self.vcf.release();
        self.vca.release();
    }
}

/// The amplifier's control: a transistor that does nothing for the first tenth of the envelope, so that tails end sooner.
#[inline]
fn vca_gain(e: f32) -> f32 {
    let bent = |e: f32| {
        let x = (e - 0.12) / 0.88;
        0.5 * (x + (x * x + 0.01).sqrt())
    };
    const AT_0: f32 = 0.01637;
    const AT_1: f32 = 1.0025;
    ((bent(e) - AT_0) / (AT_1 - AT_0)).max(0.0)
}
/// What a pan pot between two mixing resistors passes to each side; 1 in the middle. `at`: -1..1.
fn pan(at: f32) -> [f32; 2] {
    let g = |t: f32| {
        let r = 10.0 * t * 62.0 / (10.0 * t + 62.0);
        r / (36.0 + r)
    };
    [0.5 - 0.5 * at, 0.5 + 0.5 * at].map(|t| g(t) / g(0.5))
}

/// What each half has of its own: who plays its notes, its LFO, and its knobs on their way to where they are set.
struct Board {
    assign: Assigner,
    unison: bool,
    lfo: Lfo,
    smooth: Smooth<21>,
    awake: bool,
    /// Whether one of its voices sounded when that was last looked at.
    rings: bool,
}

pub struct Poly {
    sr: f32,
    voices: [Voice; VOICES],
    play: Play,
    boards: [Board; 2],
    /// The keys: which one is lowest, for CHORD, and all that are down.
    keys: NoteStack,
    down: u128,
    /// Those, and the ones that HOLD or the pedal keeps.
    held: u128,
    velocity: f32,
    /// How hard each key was last played.
    touch: [f32; 128],
    pedal: bool,
    /// By the pedal or the button.
    holding: bool,
    chord_on: bool,
    /// The keys that CHORD took, none before it is used.
    chord: u128,
    /// The key the chord is sounding for.
    root: Option<u8>,
    lever: Lfo,
    noise: Noise,
    pink: Pink,
    bend: f32,
    wheel: f32,
    volume: Smooth<1>,
    dec: [Decimate2; 2],
    pace: Pace,
}

fn how(unison: bool) -> Assign {
    if unison { Assign::Lowest } else { Assign::Rotate }
}
fn notes(set: u128) -> impl DoubleEndedIterator<Item = u8> {
    (0..128).filter(move |n| set >> n & 1 == 1)
}

impl Poly {
    fn apply(&mut self, half: usize, c: Changes) {
        let (first, crew) = self.play.voices(half);
        for i in 0..crew {
            let v = &mut self.voices[first + i];
            let is = |bits: u32| bits >> i & 1 == 1;
            if is(c.stop) { v.release() }
            if is(c.start | c.moved) {
                (v.key, v.gate) = (self.boards[half].assign.note(i), true);
                (v.half, v.crew) = (half, crew);
                v.alone = self.play.is_one();
                v.place = if v.alone { PLACES[i] } else { SIDES[half] };
                if std::mem::take(&mut v.fresh) { v.note = v.key as f64 }
            }
            if is(c.start) {
                v.velocity = self.velocity;
                // an envelope left part of the way does not start the next note there
                if !v.vca.active() { v.vcf = Env::default() }
                self.boards[half].rings = true;
                v.vcf.trigger();
                v.vca.trigger();
            }
        }
    }
    fn start(&mut self, half: usize, note: u8) {
        let c = self.boards[half].assign.on(note);
        self.apply(half, c);
    }
    fn stop(&mut self, half: usize, note: u8) {
        let c = self.boards[half].assign.off(note);
        self.apply(half, c);
    }
    /// The halves this key plays.
    fn played_by(&self, note: u8) -> impl Iterator<Item = usize> + use<> {
        let play = self.play;
        [0, 1].into_iter().filter(move |h| play.keys(*h) >> (note & 127) & 1 == 1)
    }
    /// A half's notes of the chord on this key. In a split each note stays with the half that it was taken from.
    fn chord_of(&self, half: usize, root: u8) -> u128 {
        let mine = self.play.keys(half);
        if self.chord == 0 { return 1 << root & mine }
        (self.chord & mine) >> self.chord.trailing_zeros() << root
    }
    /// Plays the chord on the lowest key, if that is another one or was `struck` again.
    fn follow_chord(&mut self, struck: Option<u8>) {
        let to = self.keys.current().map(|h| h.note);
        if to == self.root && (to.is_none() || to != struck) { return }
        let was = std::mem::replace(&mut self.root, to);
        for h in 0..2 {
            if let Some(was) = was { notes(self.chord_of(h, was)).for_each(|n| self.stop(h, n)) }
            if let Some(root) = to { notes(self.chord_of(h, root)).for_each(|n| self.start(h, n)) }
        }
    }
    /// The keys that are down, and of those that are only held the ones that still have a voice or, in unison, that a new key
    /// has not taken the place of.
    fn heard(&self) -> u128 {
        if self.chord_on { return self.held }
        (0..2).fold(self.down, |k, h| {
            let (first, crew) = self.play.voices(h);
            let mine = if self.boards[h].unison { self.boards[h].assign.held() } else { self.voices[first..first + crew].iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key) };
            k | mine & self.held & self.play.keys(h)
        })
    }
    /// Lets a half's voices go, and plays these keys of it in the way the buttons now say: as hard as `each` was played, or as the last one.
    fn deal(&mut self, h: usize, keys: u128, each: bool) {
        let last = self.velocity;
        let c = self.boards[h].assign.switch(how(self.boards[h].unison));
        self.apply(h, c);
        let c = self.boards[h].assign.pedal(self.holding && !self.chord_on);
        self.apply(h, c);
        if self.chord_on {
            if let Some(root) = self.root {
                if each { self.velocity = self.touch[root as usize] }
                notes(self.chord_of(h, root)).for_each(|n| self.start(h, n));
            }
        } else {
            let mine = self.play.keys(h);
            // the pedal keeps what is let go again at once; keys that are down come last, as they matter more if voices run short
            // downwards, so that unison ends on the lowest
            for n in notes(keys & !self.down & mine).rev() {
                if each { self.velocity = self.touch[n as usize] }
                self.start(h, n);
                self.stop(h, n);
            }
            for n in notes(self.down & mine) {
                if each { self.velocity = self.touch[n as usize] }
                self.start(h, n);
            }
        }
        self.velocity = last;
    }
    /// Takes up a change of the buttons, the split point and the pedal.
    fn settle(&mut self, p: &Both) {
        let common = &p.halves[LOWER];
        let hold = self.pedal || common.hold;
        if hold != self.holding {
            self.holding = hold;
            if !hold { self.held = self.down }
            self.keys.pedal(hold);
            if self.chord_on {
                self.follow_chord(None);
            } else {
                for h in 0..2 {
                    let c = self.boards[h].assign.pedal(hold);
                    self.apply(h, c);
                }
            }
        }
        let keys = self.heard();
        // one patch plays its keys again as it did before there were two
        let each = self.play != p.play || !p.play.is_one();
        let mut deal = [0, 1].map(|h| std::mem::replace(&mut self.boards[h].unison, p.halves[h].unison) != p.halves[h].unison);
        if common.chord != self.chord_on {
            if common.chord && self.held != 0 { self.chord = self.held }
            self.chord_on = common.chord;
            deal = [true; 2];
        }
        match (self.play, p.play) {
            (was, now) if was == now => {}
            (Play::Split(_), Play::Split(_)) if deal == [false; 2] => self.move_split(p.play, keys),
            (Play::Split(_), Play::Split(_)) => {
                self.play = p.play;
                deal = [true; 2];
            }
            _ => {
                for h in 0..2 {
                    let c = self.boards[h].assign.switch(Assign::Rotate);
                    self.apply(h, c);
                }
                self.play = p.play;
                for h in 0..2 { self.boards[h].assign = Assigner::new(self.play.voices(h).1, Assign::Rotate) }
                deal = [true; 2];
            }
        }
        if deal != [false; 2] {
            self.root = self.keys.current().filter(|_| self.chord_on).map(|h| h.note);
            (0..2).filter(|h| deal[*h]).for_each(|h| self.deal(h, if each { keys } else { self.held }, each));
        }
    }
    /// The notes that change sides start again in the other half; the others go on.
    fn move_split(&mut self, to: Play, keys: u128) {
        let root = self.root;
        let playing = |s: &Self| [0, 1].map(|h| if s.chord_on { root.map_or(0, |r| s.chord_of(h, r)) } else { keys & s.play.keys(h) });
        let was = playing(self);
        self.play = to;
        let now = playing(self);
        let last = self.velocity;
        for h in 0..2 {
            for n in notes(was[h] & !now[h]) {
                let c = self.boards[h].assign.cut(n);
                self.apply(h, c);
            }
        }
        for h in 0..2 {
            let new = now[h] & !was[h];
            let down = if self.chord_on { new } else { self.down };
            for n in notes(new & !down).chain(notes(new & down)) {
                self.velocity = self.touch[root.filter(|_| self.chord_on).unwrap_or(n) as usize];
                let c = self.boards[h].assign.take(n, down >> n & 1 == 1);
                self.apply(h, c);
            }
        }
        self.velocity = last;
    }
}

/// A half's controls for one sample.
#[derive(Clone, Copy, Default)]
struct Now {
    /// The levels of oscillator 1's saw and pulse, oscillator 2's, and the noise.
    mix: [f32; 5],
    /// Of voices that began as one patch, and of the others.
    pitch: [[f32; 2]; 2],
    widths: [f32; 2],
    cutoff: f32,
    damping: f32,
    feedback: f32,
    env_amt: f32,
    track: f32,
    four_pole: f32,
}

impl Engine for Poly {
    type Patch = Both;

    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            sr,
            voices: std::array::from_fn(Voice::new),
            play: Play::One(LOWER),
            boards: [1, 5].map(|seed| Board { assign: Assigner::new(VOICES, how(false)), unison: false, lfo: Lfo::new(seed), smooth: Smooth::new(sr), awake: false, rings: false }),
            keys: NoteStack::lowest_first(),
            down: 0,
            held: 0,
            velocity: 1.0,
            touch: [1.0; 128],
            pedal: false,
            holding: false,
            chord_on: false,
            chord: 0,
            root: None,
            lever: Lfo::new(3),
            noise: Noise::new(0x2545_f491),
            pink: Pink::default(),
            bend: 0.0,
            wheel: 0.0,
            volume: Smooth::new(sr),
            dec: Default::default(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Both) {
        self.settle(p);
        self.velocity = velocity;
        self.touch[note as usize & 127] = velocity;
        self.down |= 1 << (note & 127);
        self.held |= self.down;
        self.keys.on(note, velocity);
        if self.chord_on { self.follow_chord(Some(note)) } else { self.played_by(note).for_each(|h| self.start(h, note)) }
    }
    fn note_off(&mut self, note: u8, p: &Both) {
        self.settle(p);
        self.down &= !(1 << (note & 127));
        if !self.holding { self.held = self.down }
        self.keys.off(note);
        if self.chord_on { self.follow_chord(None) } else { self.played_by(note).for_each(|h| self.stop(h, note)) }
    }
    fn pedal(&mut self, on: bool, p: &Both) {
        self.pedal = on;
        self.settle(p);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn all_off(&mut self) {
        self.boards.iter_mut().for_each(|b| b.assign.clear());
        self.keys.clear();
        (self.down, self.held) = (0, 0);
        self.root = None;
        self.voices.iter_mut().for_each(Voice::release);
    }
    fn reset(&mut self) {
        *self = Self { pedal: self.pedal, bend: self.bend, wheel: self.wheel, ..Self::new(self.sr) };
    }
    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.gate).fold(0, |k, v| k | 1 << v.key)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        self.voices.iter().find(|v| v.gate && v.key == key).map(|v| v.velocity)
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.vca.active())
    }

    fn render(&mut self, p: &Both, left: &mut [f32], right: &mut [f32]) {
        self.settle(p);
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }
}

impl Poly {
    fn stretch(&mut self, p: &Both, due: bool, left: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        let sr2 = 2.0 * sr;
        let on = |b: bool, x: f32| if b { x } else { 0.0 };

        let common = &p.halves[LOWER];
        let levers = p.levers.map(|lit| on(lit, 1.0));
        let loud = balance(p.balance);
        let octaves = 12.0 * common.transpose;
        let goals = [0, 1].map(|h| {
            let p = &p.halves[h];
            let bend = self.bend * if p.narrow { 2.0 } else { 12.0 };
            [
                on(p.osc_1 && p.wave[0] == Wave::Saw, 1.0), on(p.osc_1 && p.wave[0] == Wave::Pulse, PULSE),
                if p.wave[1] == Wave::Saw { p.osc_2 } else { 0.0 }, if p.wave[1] == Wave::Pulse { PULSE * p.osc_2 } else { 0.0 },
                on(p.noise, NOISE), width(p.width),
                CUTOFF_OCTAVES * p.cutoff, p.resonance, p.env_amt, on(p.track, 1.0), on(p.four_pole, 1.0),
                on(p.fm_osc[0], FM_OSC * p.fm_depth), on(p.fm_osc[1], FM_OSC * p.fm_depth), on(p.fm_filter, FM_FILTER * p.fm_depth),
                PWM * p.pwm_depth, on(!p.bend_osc_2, bend), bend, LEVER_KNOB * p.lever_depth + LEVER * self.wheel,
                p.tune.0 * 0.01, p.detune.0 * 0.01, levers[h],
            ]
        });
        let lfo_rate = p.halves.map(|p| lfo_hz(p.lfo_rate));
        let p_shift = p.shift;
        let lever_rate = lfo_hz(common.lever_rate);
        let sine = |tri: f32| (ROUNDING * tri).tanh() / ROUNDING.tanh();
        // a half that no key can play goes on for as long as its last notes ring
        if due { for (h, b) in self.boards.iter_mut().enumerate() { b.rings = self.voices.iter().any(|v| v.half == h && v.vca.active()) } }
        let plays = [0, 1].map(|h| p.play.keys(h) != 0 || self.boards[h].rings);
        for (b, plays) in self.boards.iter_mut().zip(plays) {
            // what its knobs did meanwhile is not to be heard
            if plays && !std::mem::replace(&mut b.awake, plays) { b.smooth = Smooth::new(sr) }
            b.awake = plays;
        }

        // what holds for this whole run, per voice
        struct Fixed { octaves: f32, out: [f32; 2], tune: [f32; 2], cutoff: f32, env_amt: f32, width: f32, glide: f64, vcf: Adsr, vca: Adsr }
        let fixed: [Fixed; VOICES] = std::array::from_fn(|i| {
            let v = &mut self.voices[i];
            let (loud, octaves) = if v.alone { (1.0, octaves) } else { (loud[v.half], octaves + p.shift[v.half]) };
            let p = &p.halves[v.half];
            // slow wander on top of what is fixed for the voice: about a second long, spread 1
            let dt = Pace::EVERY as f32 / sr;
            if due && !v.vca.active() { v.vcf = Env::default() }
            if due { for d in &mut v.drift { *d += (6.0 * dt).sqrt() * v.noise.next() - *d * dt } }
            // the estimates in notes/findings.md are at the middle of the knob
            let (q, k) = (v.quirks, 2.0 * p.variation);
            let fit = |e: &Adsr, q: f32| {
                let t = (0.2 * k * q).exp2();
                Adsr { attack_s: e.attack_s * t, decay_s: e.decay_s * t, sustain: e.sustain, release_s: e.release_s * t }
            };
            let cents = if p.auto { 1.6 } else { 12.0 };
            let velocity = if p.vel_amp { 0.1 + 0.9 * v.velocity * v.velocity } else { 1.0 };
            let level = velocity * (1.0 + 0.05 * k * q.level) * if p.unison { 1.6 / (v.crew as f32).sqrt() } else { 1.0 };
            let glide = 12.0 / (glide_s(p.porta).max(1e-4) * sr) as f64;
            Fixed {
                octaves,
                out: pan(p.spread * v.place).map(|g| g * level * loud),
                tune: [0, 1].map(|o| 0.01 * k * (cents * q.pitch[o] + 0.5 * v.drift[o])),
                cutoff: 0.06 * k * q.cutoff,
                env_amt: (1.0 + 0.05 * k * q.env_amt) * if p.vel_filter { 0.15 + 0.85 * v.velocity } else { 1.0 },
                width: 0.01 * k * q.width,
                glide: if p.offset { glide * (0.25 * q.glide as f64).exp2() } else { glide },
                vcf: fit(&p.vcf, q.vcf),
                vca: fit(&p.vca, q.vca),
            }
        });

        if due { for (v, f) in self.voices.iter_mut().zip(&fixed) { if !v.vca.active() { v.out = f.out } } }
        let nearer = 1.0 - (-1.0 / (OUT_S * sr)).exp();

        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let lever_wave = match common.lever_shape {
                LeverShape::Sine => sine(self.lever.next(lever_rate, LfoShape::Triangle, sr).0),
                LeverShape::Saw => self.lever.next(lever_rate, LfoShape::Saw, sr).0,
                LeverShape::Square => self.lever.next(lever_rate, LfoShape::Square, sr).0,
            };
            let hiss = [(); 2].map(|_| self.pink.next(self.noise.next()));
            let mut now = [Now::default(); 2];
            for h in (0..2).filter(|h| plays[*h]) {
                let (p, b) = (&p.halves[h], &mut self.boards[h]);
                let [
                    saw_1, pulse_1, saw_2, pulse_2, noise, wide, cutoff, resonance, env_amt, track, four_pole,
                    fm_1, fm_2, fm_filter, pwm, bend_1, bend_2, lever, tune, detune, reach,
                ] = b.smooth.next(&goals[h]);
                let lfo = match p.lfo_shape {
                    Shape::Sine => sine(b.lfo.next(lfo_rate[h], LfoShape::Triangle, sr).0),
                    // only up, as the circuit's
                    Shape::Square => 0.5 + 0.5 * b.lfo.next(lfo_rate[h], LfoShape::Square, sr).0,
                    Shape::Random => b.lfo.next(lfo_rate[h], LfoShape::Random, sr).0,
                };
                let vibrato = lever * lever_wave;
                now[h] = Now {
                    mix: [saw_1, pulse_1, saw_2, pulse_2, noise],
                    pitch: [(octaves, 1.0), (octaves + p_shift[h], reach)].map(|(octaves, reach)| [
                        octaves + p.freq[0] + tune + reach * bend_1 + lfo * fm_1 + on(p.lever_osc[0], reach * vibrato),
                        octaves + p.freq[1] + tune + detune + reach * bend_2 + lfo * fm_2 + on(p.lever_osc[1], reach * vibrato),
                    ]),
                    widths: p.pwm_osc.map(|o| wide + on(o, pwm * lfo)),
                    cutoff: cutoff + lfo * fm_filter + (1.0 - track) * UNTRACKED,
                    damping: DAMPING * (1.0 - resonance) + DAMPING_LEFT,
                    feedback: resonance * (FEEDBACK / MAX_FEEDBACK),
                    env_amt,
                    track,
                    four_pole,
                };
            }

            let mut sum = [[0.0f32; 2]; 2];
            for (v, f) in self.voices.iter_mut().zip(&fixed) {
                let to = v.key as f64;
                v.note += (to - v.note).clamp(-f.glide, f.glide);
                if !v.vca.active() { continue }
                let (p, n) = (&p.halves[v.half], &now[v.half]);
                let [saw_1, pulse_1, saw_2, pulse_2, noise] = n.mix;
                let pitch = n.pitch[!v.alone as usize];
                // 0 is heard, 1 is not worth computing
                let (hears_two, hears_four) = (n.four_pole < 0.999, n.four_pole > 0.001);
                for (o, goal) in v.out.iter_mut().zip(f.out) { *o += nearer * (goal - *o) }
                let env = f.env_amt * n.env_amt * (SQUASH * v.vcf.next(&f.vcf, sr)).tanh() / SQUASH.tanh();
                let amp = vca_gain(v.vca.next(&f.vca, sr));
                let note = if p.steps { v.note.round() } else { v.note } as f32;
                let dt_1 = note_hz(note + pitch[0] + f.tune[0]) / sr2;
                let dt_2 = note_hz(note + pitch[1] + f.tune[1] + on(p.f_env, F_ENV * env)) / sr2;
                let oct = n.cutoff + f.cutoff + VCF_ENV * env + n.track * (note + f.octaves - LOWEST) / 12.0;
                let hz = BASE_HZ * oct.clamp(-3.0, 8.3).exp2();
                for (k, hiss) in hiss.into_iter().enumerate() {
                    let hiss = noise * hiss;
                    let a = v.osc[0].next(dt_1, n.widths[0] + f.width, None);
                    let b = v.osc[1].next(dt_2, n.widths[1] + f.width, if p.sync { a.wrap } else { None });
                    let x = v.couple.process(saw_1 * a.saw + pulse_1 * a.pulse + saw_2 * b.saw + pulse_2 * b.pulse, 2.0, sr2);
                    let mut y = 0.0;
                    if hears_two { y += (1.0 - n.four_pole) * v.two.process(TWO_POLE * (x + TWO_POLE_NOISE * hiss), hz, n.damping, sr2) }
                    if hears_four { y += n.four_pole / DRIVE * v.four.process(DRIVE * (x + hiss), hz, n.feedback, sr2) }
                    sum[0][k] += y * amp * v.out[0];
                    sum[1][k] += y * amp * v.out[1];
                }
                // whichever is not heard starts afresh when it is
                if !hears_two { v.two.reset() }
                if !hears_four { v.four.reset() }
            }
            let [volume] = self.volume.next(&[common.volume * common.volume]);
            *l = OUTPUT * volume * self.dec[0].process(sum[0][0], sum[0][1]);
            *r = OUTPUT * volume * self.dec[1].process(sum[1][0], sum[1][1]);
        }
    }
}

#[cfg(test)]
mod tests;
