//! Eight voice cards, each playing one sound out of a memory of its own at the pace of its note: a converter's staircase, an envelope of 8 bits that the
//! converter multiplies by, four poles that follow the note's octave, and a level. Page R plays its tracks on the same cards.

use crate::page_r::{Event, Player, Plays};
use crate::settings::{GLOBALS, Global, OF, Of, SETS};
use std::sync::{Arc, atomic::Ordering::Relaxed};
use synth_dsp::{around::{Pace, Turn}, arp::Transport, note_hz, oversample::Decimate2, stairs::Stairs};
use synth_plugin::{BLOCK, Composer, Engine, Expression, Screen};
use synth_samples::{Bank, LENGTH, SEGMENT, SEGMENTS, TIMES, bank::Heard, level};

pub const CARDS: usize = 8;
/// The note of a segment with one cycle at pitch 0 in octave 0.
pub const LOWEST_HZ: f32 = 16.32;
/// Octaves of the pitch register. Below the lowest are four of ours, for sounds with many cycles in a segment.
const OCTAVES: f32 = 8.0;
const BELOW: f32 = -4.0;
/// Four equal poles are 3 dB down together at this share of their own frequency.
const FOUR: f32 = 0.434_979;
/// With all bits on the filter goes no further: 3 dB down here.
const OPEN_HZ: f32 = 14_600.0;
/// A card that is needed lets its note go in this time, as does one whose sound is replaced.
const CUT_S: f32 = 0.003;
/// Samples in which a card's filter and gain go to those of a note that takes it over.
const RAMP: usize = 64;
/// How far down an envelope of 8 bits can be told from nothing.
const DEPTH_DB: f32 = 48.0;

/// Every setting in its own unit, by sound, and the ones they share.
#[derive(Clone, Copy)]
pub struct Patch {
    pub of: [[f32; OF]; SETS],
    pub all: [f32; GLOBALS],
}
impl Patch {
    fn get(&self, sound: usize, i: Of) -> f32 { self.of[sound][i as usize] }
    fn on(&self, sound: usize, i: Of) -> bool { self.get(sound, i) > 0.5 }
    fn all(&self, i: Global) -> f32 { self.all[i as usize] }
    fn plays(&self) -> Plays {
        let on = |i| self.all(i) > 0.5;
        Plays { run: on(Global::run), with_host: on(Global::with_host), song: on(Global::plays), pattern: self.all(Global::pattern) as u8 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Off,
    Attack,
    Hold,
    /// The key is up: down to nothing in the time of DAMPING.
    Damping,
    /// The key is up with SUSTAIN: what is left of the sound plays, and no loop.
    Tail,
    Cut,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Start {
    pub sound: usize,
    pub note: u8,
    pub velocity: f32,
    /// The key is still down.
    pub gate: bool,
    /// It begins at the loop, for SLUR.
    pub inside: bool,
    /// Page R plays it: no key lets it go.
    pub track: bool,
}

/// One pole, solved for the sample it is at.
#[derive(Clone, Copy, Default)]
struct Pole(f32);
impl Pole {
    #[inline]
    fn next(&mut self, x: f32, k: f32) -> f32 {
        let v = (x - self.0) * k;
        let y = v + self.0;
        self.0 = y + v;
        y
    }
}

#[derive(Clone)]
struct Card {
    stage: Stage,
    now: Start,
    /// Starts once this card is quiet.
    next: Option<Start>,
    /// Its first sample is yet to come.
    fresh: bool,
    /// When it last started or was let go, to find the oldest.
    since: u64,
    segment: usize,
    at: usize,
    /// How far it is on the way to its next sample.
    clock: f32,
    /// For a timed sound: where it would be, in segments, whatever the pitch.
    place: f32,
    /// 0..1
    env: f32,
    /// The pitch that slides, in semitones, and where it goes.
    pitch: f32,
    slide: f32,
    swing: f32,
    stairs: Stairs,
    poles: [Pole; 4],
    k: f32,
    gain: [f32; 2],
    /// Samples until its filter and gain are those of a note that took it over.
    ramp: usize,
}
impl Card {
    fn new() -> Self {
        Self {
            stage: Stage::Off, now: Start { sound: 0, note: 60, velocity: 0.0, gate: false, inside: false, track: false }, next: None, fresh: false, since: 0, segment: 0, at: 0, clock: 0.0, place: 0.0, env: 0.0,
            pitch: 60.0, slide: 0.0, swing: 0.0, stairs: Stairs::default(), poles: [Pole::default(); 4], k: 0.0, gain: [0.0; 2], ramp: 0,
        }
    }
    fn on(&self) -> bool {
        self.stage != Stage::Off
    }
    /// Its filter and converter still have something to give.
    fn rings(&self) -> bool {
        self.on() || self.poles.iter().any(|p| p.0.abs() > 1e-6) || self.stairs.level() != 0.0
    }
    fn held(&self) -> bool {
        self.next.map_or(self.on() && self.stage != Stage::Cut && self.now.gate, |n| n.gate)
    }
    /// What plays, or will as soon as the card is quiet.
    fn coming(&self) -> Start {
        self.next.unwrap_or(self.now)
    }
}

/// What a card needs for a run of samples; worked out once for each.
struct Going {
    /// Samples of the memory for one of ours.
    by: f32,
    k: f32,
    gain: [f32; 2],
    /// How much the envelope moves in one of our samples.
    env: f32,
    looped: Option<(usize, usize)>,
    /// Segments in one of our samples, for a timed sound.
    timed: Option<f32>,
}

pub struct Voices {
    sr: f32,
    cards: [Card; CARDS],
    count: u64,
    bank: Option<Arc<Bank>>,
    memory: Box<[Heard; SETS]>,
    /// (version, loads) of what is in the memory.
    seen: [(u32, u32); SETS],
    /// The last pitch of each sound, where a slide starts.
    last: [Option<f32>; SETS],
    pedal: bool,
    /// Keys let go while the pedal is down, by card.
    kept: u32,
    bend: f32,
    wheel: f32,
    pressure: f32,
    volume: f32,
    /// Left and right, at twice the host's rate.
    bus: [[f32; 2 * BLOCK]; 2],
    down: [Decimate2; 2],
    player: Player,
    composer: Option<Arc<Composer>>,
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    /// The key played last, and how hard, for the panel.
    key: (u8, f32),
    /// Runs since the last card was heard: the low-pass before the output has a little left.
    quiet: u32,
    pace: Pace,
}

/// The pitch as the original's registers hold it: an octave, and 1,024 steps in it. In samples a second.
pub fn grid(clock: f32) -> f32 {
    let lowest = LOWEST_HZ * SEGMENT as f32;
    let up = (clock / lowest).log2().clamp(BELOW, OCTAVES - 1e-4);
    let octave = up.floor();
    lowest * octave.exp2() * ((up - octave).exp2() * 1024.0).round() / 1024.0
}

/// Where the filter is 3 dB down. `setting` is FILTER's, 1 to 15.
pub fn cutoff(clock: f32, setting: f32, by_key: bool) -> f32 {
    if setting >= 14.5 { return OPEN_HZ }
    let up = (clock / (LOWEST_HZ * SEGMENT as f32)).log2().clamp(0.0, OCTAVES - 1e-4);
    // the pitch's octave goes to the filter, not the steps in it
    let octave = if by_key { up } else { up.floor() };
    (LOWEST_HZ * (octave + setting.max(0.0) * 16.0 / 32.0).exp2()).min(OPEN_HZ)
}

impl Voices {
    /// Takes over sounds that changed. One that is another now waits until nothing plays the old one.
    fn refresh(&mut self) {
        let Some(bank) = &self.bank else { return };
        for i in 0..SETS {
            // read first: if it changes while it is copied, it is copied again
            let now = (bank.version_of(i), bank.loads_of(i));
            if now == self.seen[i] { continue }
            if now.1 != self.seen[i].1 {
                let mut playing = false;
                for c in self.cards.iter_mut().filter(|c| c.on() && c.now.sound == i) {
                    c.stage = Stage::Cut;
                    playing = true;
                }
                if playing { continue }
            }
            bank.read(i, &mut self.memory[i]);
            self.seen[i] = now;
        }
    }

    /// The sound that is to play is the one in the memory.
    fn ready(&self, sound: usize) -> bool {
        self.bank.as_ref().is_none_or(|b| b.loads_of(sound) == self.seen[sound].1)
    }

    fn begin(&mut self, n: usize, s: Start, p: &Patch) {
        self.count += 1;
        let c = &mut self.cards[n];
        c.since = self.count;
        self.kept &= !(1 << n);
        if c.on() { c.stage = Stage::Cut }
        c.next = Some(s);
        if !self.cards[n].on() && self.ready(s.sound) { self.start(n, s, p) }
    }
    fn start(&mut self, n: usize, s: Start, p: &Patch) {
        let goal = s.note as f32;
        let from = if p.all(Global::glide) > 0.5 { self.last[s.sound].unwrap_or(goal) } else { goal };
        self.last[s.sound] = Some(goal);
        let looped = p.on(s.sound, Of::looped);
        let first = if s.inside && looped { p.get(s.sound, Of::loop_start) } else { p.get(s.sound, Of::start) } as usize;
        let segment = first.clamp(1, SEGMENTS) - 1;
        let c = &mut self.cards[n];
        (c.now, c.next, c.stage, c.fresh) = (s, None, Stage::Attack, true);
        (c.segment, c.at, c.clock, c.place, c.env, c.swing) = (segment, 0, 1.0, segment as f32, 0.0, 0.0);
        c.pitch = from;
        c.slide = (goal - from).abs();
    }

    /// The card for a note: its own if it plays there already, a quiet one, or the one let go longest ago, then the oldest. Those of Page R's `lines`, a bit for
    /// each, come last.
    fn card(&self, sound: usize, note: u8, lines: u8) -> usize {
        (0..CARDS).min_by_key(|&i| {
            let c = &self.cards[i];
            let (same, busy) = (c.coming(), c.on() || c.next.is_some());
            (!(busy && !same.track && same.sound == sound && same.note == note), busy, c.held() || self.kept >> i & 1 == 1, lines >> i & 1, c.since)
        }).unwrap_or(0)
    }

    /// Which sounds a key plays.
    fn sounds(p: &Patch, note: u8) -> impl Iterator<Item = usize> + use<'_> {
        let one = (p.all(Global::keys) < 0.5).then_some(p.all(Global::sound) as usize);
        (0..SETS).filter(move |&i| match one {
            Some(s) => i == s,
            None => (p.get(i, Of::low)..=p.get(i, Of::high)).contains(&(note as f32)),
        })
    }

    fn let_go(&mut self, n: usize, p: &Patch) {
        self.count += 1;
        let c = &mut self.cards[n];
        c.since = self.count;
        self.kept &= !(1 << n);
        if let Some(next) = &mut c.next {
            next.gate = false;
            return;
        }
        c.now.gate = false;
        if matches!(c.stage, Stage::Attack | Stage::Hold) { c.stage = Self::after(p, c.now.sound) }
    }
    /// What the end of a key does.
    fn after(p: &Patch, sound: usize) -> Stage {
        if p.on(sound, Of::sustain) { Stage::Tail } else { Stage::Damping }
    }

    /// What Page R does; a track has the card of its number.
    fn play_track(&mut self, e: Event, p: &Patch) {
        match e {
            Event::On { track, key, velocity } => {
                let c = &self.cards[track];
                let inside = p.on(track, Of::slur) && c.held() && c.coming().track;
                self.begin(track, Start { sound: track, note: key, velocity, gate: true, inside, track: true }, p);
                self.fresh_keys |= 1 << (key & 127);
            }
            Event::Off { track } => if self.cards[track].coming().track && self.cards[track].held() { self.let_go(track, p) },
        }
    }

    /// All cards for a run without anything of Page R's in it.
    fn cards(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(left.len()) { self.stretch(p, t, &mut left[t.at()], &mut right[t.at()]) }
    }
    fn stretch(&mut self, p: &Patch, t: Turn, left: &mut [f32], right: &mut [f32]) {
        let len = left.len();
        if t.due { self.refresh() }
        self.bus.iter_mut().for_each(|b| b[..2 * len].fill(0.0));
        if t.due { self.quiet = (self.quiet + 1).min(100) }
        for n in 0..CARDS {
            if self.cards[n].rings() || self.cards[n].next.is_some() {
                self.play(n, p, t);
                self.quiet = 0;
            }
        }
        if self.quiet > Decimate2::TAPS as u32 {
            left.fill(0.0);
            right.fill(0.0);
            return;
        }
        let goal = p.all(Global::volume).powi(2);
        if self.volume < 0.0 { self.volume = goal }
        let by = (goal - self.volume) / t.left as f32;
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            self.volume += by;
            *l = self.down[0].process(self.bus[0][2 * i], self.bus[0][2 * i + 1]) * self.volume;
            *r = self.down[1].process(self.bus[1][2 * i], self.bus[1][2 * i + 1]) * self.volume;
        }
    }

    fn going(&mut self, n: usize, p: &Patch, samples: usize) -> Going {
        let dt = samples as f32 / self.sr;
        let c = &mut self.cards[n];
        let s = c.now.sound;
        let get = |i| p.get(s, i);
        // the slide: 4 s for an octave at the slowest
        let goal = c.now.note as f32;
        if c.pitch != goal {
            let t = 4.0 * (0.002f32 / 4.0).powf(p.all(Global::speed) / 127.0);
            let way = if p.all(Global::constant) > 0.5 { c.slide.max(0.1) } else { 12.0 };
            let by = way * dt / t;
            c.pitch = if (goal - c.pitch).abs() <= by { goal } else { c.pitch + by * (goal - c.pitch).signum() };
        }
        let pitch = if p.all(Global::glissando) > 0.5 { goal + (c.pitch - goal).trunc() } else { c.pitch };
        c.swing = (c.swing + dt * 0.5 * 24f32.powf(get(Of::vib_speed) / 127.0)).fract();
        let depth = get(Of::vib_depth) / 127.0 + 0.5 * (self.wheel + self.pressure).min(1.0);
        let vibrato = depth * (c.swing * std::f32::consts::TAU).sin();
        let note = pitch + get(Of::tune) + (get(Of::fine) + p.all(Global::tune)) / 100.0 + vibrato + self.bend * p.all(Global::bend);
        let clock = grid(SEGMENT as f32 * note_hz(note) / self.memory[s].cycles as f32);
        let soft = 1.0 - c.now.velocity;
        // the open position is a switch in the original: an offset below it leaves it
        let filter = (get(Of::filter) + p.all(Global::filter)).min(15.0) - get(Of::touch_filter) * soft;
        let hz = cutoff(clock, filter, p.all(Global::follow) > 0.5);
        let g = (std::f32::consts::PI * (hz / (2.0 * self.sr)).min(0.46)).tan() / FOUR;
        let db = -(255.0 - get(Of::level)) * 0.25 - soft * get(Of::touch_level) * 0.4;
        let amp = if get(Of::level) < 0.5 { 0.0 } else { 10f32.powf(db / 20.0) };
        let pan = (get(Of::pan) / 200.0 + 0.5).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
        let env = match c.stage {
            Stage::Attack => 1.0 / (((get(Of::attack) + soft * get(Of::touch_attack)) / 1000.0 * self.sr).max(1.0) * 2.0),
            // so many dB in each sample
            Stage::Damping => 10f32.powf(-DEPTH_DB / 20.0 / (get(Of::damping) / 1000.0 * self.sr * 2.0).max(1.0)),
            Stage::Cut => 1.0 / (CUT_S * self.sr * 2.0),
            _ => 0.0,
        };
        let first = (get(Of::loop_start) as usize).clamp(1, SEGMENTS) - 1;
        let looped = (p.on(s, Of::looped) && c.stage != Stage::Tail).then(|| (first, (first + get(Of::loop_length).max(1.0) as usize).min(SEGMENTS)));
        let timed = p.on(s, Of::timed).then(|| SEGMENTS as f32 / (get(Of::time) * self.sr * 2.0));
        Going { by: clock / (2.0 * self.sr), k: g / (1.0 + g), gain: [amp * pan.cos(), amp * pan.sin()].map(|x| x * std::f32::consts::SQRT_2), env, looped, timed }
    }

    /// A run of samples of one card, added to the bus.
    fn play(&mut self, n: usize, p: &Patch, t: Turn) {
        // the slides and the vibrato go on when it is time, and what follows them gets there by the next
        let mut pace = self.going(n, p, if t.due { Pace::EVERY } else { 0 });
        for i in 0..t.run {
            if self.cards[n].stage == Stage::Off && let Some(s) = self.cards[n].next && self.ready(s.sound) {
                self.start(n, s, p);
                pace = self.going(n, p, 0);
            }
            let c = &mut self.cards[n];
            if c.fresh {
                // a new note is at its own level and filter at once, unless the filter still rings from the last: then it goes there slowly, however short the runs
                if c.poles.iter().all(|p| p.0.abs() < 1e-3) { (c.k, c.gain, c.ramp) = (pace.k, pace.gain, 0) } else { c.ramp = RAMP }
                c.fresh = false;
                if !c.now.gate { c.stage = Self::after(p, c.now.sound); c.env = 1.0; pace = self.going(n, p, 0); }
            }
            let c = &mut self.cards[n];
            let sound = &self.memory[c.now.sound];
            let near = 1.0 / (t.left - i).max(c.ramp) as f32;
            c.ramp = c.ramp.saturating_sub(1);
            c.k += (pace.k - c.k) * near;
            for (g, to) in c.gain.iter_mut().zip(pace.gain) { *g += (to - *g) * near }
            for j in 2 * i..2 * i + 2 {
                match c.stage {
                    Stage::Attack => {
                        c.env += pace.env;
                        if c.env >= 1.0 { (c.env, c.stage) = (1.0, Stage::Hold) }
                    }
                    Stage::Damping => {
                        c.env *= pace.env;
                        if c.env < 1.0 / 255.0 { c.env = 0.0 }
                    }
                    Stage::Cut => c.env = (c.env - pace.env).max(0.0),
                    _ => {}
                }
                if let Some(by) = pace.timed && c.on() {
                    c.place += by;
                    if let Some((a, z)) = pace.looped && c.place >= z as f32 { c.place = a as f32 + (c.place - z as f32) % (z - a) as f32 }
                }
                if c.on() && c.env <= 0.0 && matches!(c.stage, Stage::Damping | Stage::Cut) {
                    c.stage = Stage::Off;
                    c.stairs.step(0.0, 0.0);
                }
                if c.on() {
                    c.clock += pace.by;
                    while c.clock >= 1.0 {
                        c.clock -= 1.0;
                        if c.at == SEGMENT {
                            c.at = 0;
                            c.segment = match (pace.timed, pace.looped) {
                                (Some(_), _) => c.place as usize,
                                (None, Some((a, z))) if c.segment + 1 >= z => a,
                                _ => c.segment + 1,
                            };
                            if c.segment >= SEGMENTS {
                                (c.stage, c.segment) = (Stage::Off, SEGMENTS - 1);
                                c.stairs.step(0.0, c.clock / pace.by);
                                break;
                            }
                        }
                        // the envelope's 8 bits are the converter's reference
                        let env = (c.env * sound.energy[c.segment * TIMES / SEGMENTS] as f32).round() / 255.0;
                        c.stairs.step(level(sound.wave[(c.segment * SEGMENT + c.at).min(LENGTH - 1)]) * env, (c.clock / pace.by).min(1.0));
                        c.at += 1;
                    }
                }
                let k = c.k;
                let x = c.poles.iter_mut().fold(c.stairs.next(), |x, p| p.next(x, k));
                self.bus[0][j] += x * c.gain[0];
                self.bus[1][j] += x * c.gain[1];
            }
        }
    }
}

impl Engine for Voices {
    type Patch = Patch;
    fn new(sample_rate: f32) -> Self {
        Self {
            sr: sample_rate, cards: std::array::from_fn(|_| Card::new()), count: 0, bank: None, memory: Box::new(std::array::from_fn(|_| Heard::default())), seen: [(0, 0); SETS], last: [None; SETS],
            pedal: false, kept: 0, bend: 0.0, wheel: 0.0, pressure: 0.0, volume: -1.0, bus: [[0.0; 2 * BLOCK]; 2], down: Default::default(), player: Player::default(), composer: None, fresh_keys: 0, key: (0, 0.0), quiet: 9, pace: Pace::default(),
        }
    }
    fn bank(&mut self, b: &Arc<Bank>) {
        if self.bank.as_ref().is_none_or(|x| !Arc::ptr_eq(x, b)) {
            self.bank = Some(b.clone());
            self.seen = [(u32::MAX, u32::MAX); SETS];
            self.refresh();
        }
    }
    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.key = (note, velocity);
        let lines = self.composer.as_ref().map_or(0, |c| self.player.lines(c, &p.plays()));
        for sound in Self::sounds(p, note) {
            if let Some(c) = &self.composer && c.record.load(Relaxed) { self.player.record(c, &p.plays(), sound, note, velocity) }
            let inside = p.on(sound, Of::slur) && self.cards.iter().any(|c| c.held() && !c.coming().track && c.coming().sound == sound);
            let n = self.card(sound, note, lines);
            self.begin(n, Start { sound, note, velocity, gate: true, inside, track: false }, p);
        }
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        if let Some(c) = &self.composer { self.player.stop(c, note) }
        for n in 0..CARDS {
            if self.cards[n].held() && self.cards[n].coming().note == note && !self.cards[n].coming().track && self.kept >> n & 1 == 0 {
                if self.pedal { self.kept |= 1 << n } else { self.let_go(n, p) }
            }
        }
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.pedal = on;
        if !on { for n in 0..CARDS { if self.kept >> n & 1 == 1 { self.let_go(n, p) } } }
    }
    fn bend(&mut self, v: f32) { self.bend = v }
    fn wheel(&mut self, v: f32) { self.wheel = v }
    fn express(&mut self, e: Expression, v: f32) {
        if e == Expression::Pressure { self.pressure = v }
    }
    fn all_off(&mut self) {
        self.kept = 0;
        for c in &mut self.cards {
            c.next = None;
            if c.on() { c.stage = Stage::Cut }
        }
    }
    fn reset(&mut self) {
        // the sounds stay in the memory
        self.cards = std::array::from_fn(|_| Card::new());
        (self.count, self.kept, self.last, self.fresh_keys) = (0, 0, [None; SETS], 0);
        self.player.reset();
        (self.volume, self.bus, self.down, self.quiet, self.pace) = (-1.0, [[0.0; 2 * BLOCK]; 2], Default::default(), 0, Pace::default());
    }
    fn show(&mut self, s: &Screen) {
        for (i, c) in self.cards.iter().enumerate() {
            s.put(i * 3, if c.on() { c.now.sound as f32 + 1.0 } else { 0.0 });
            s.put(i * 3 + 1, c.segment as f32);
            s.put(i * 3 + 2, if c.on() { c.env } else { 0.0 });
        }
        let at = self.player.place();
        let inner = at.and_then(|a| a.inner);
        let more = [
            self.key.0 as f32, (self.key.1 * 8.0).ceil(), self.player.running() as u8 as f32, at.map_or(0.0, |a: synth_plugin::composer::Place| a.pattern as f32), at.map_or(0.0, |a| a.tick as f32),
            at.map_or(-1.0, |a| a.step as f32), inner.map_or(-1.0, |i| i.0 as f32), inner.map_or(0.0, |i| i.1 as f32),
        ];
        for (i, v) in more.into_iter().enumerate() { s.put(3 * CARDS + i, v) }
    }
    fn composer(&mut self, c: &Arc<Composer>) {
        if self.composer.as_ref().is_none_or(|x| !Arc::ptr_eq(x, c)) { self.composer = Some(c.clone()) }
    }
    fn transport(&mut self, t: &Transport) { self.player.follow(t) }
    fn latency(&self, _: &Self::Patch) -> f32 {
        Decimate2::DELAY + Stairs::DELAY / 2.0
    }
    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let Some(c) = self.composer.clone() else { return self.cards(p, left, right) };
        let plays = p.plays();
        if self.player.set(&plays, &c) { for track in 0..CARDS { self.play_track(Event::Off { track }, p) } }
        // up to each event, then on from there
        let mut from = 0;
        for i in 0..left.len() {
            let mut events = [None; 2 * CARDS];
            let mut n = 0;
            self.player.next(&c, &plays, self.sr, &mut |e| if n < events.len() { events[n] = Some(e); n += 1 });
            if n == 0 { continue }
            self.cards(p, &mut left[from..i], &mut right[from..i]);
            from = i;
            for e in events.into_iter().flatten() { self.play_track(e, p) }
        }
        self.cards(p, &mut left[from..], &mut right[from..]);
    }
    fn sounding(&self) -> u128 {
        self.cards.iter().filter(|c| c.held()).fold(0, |k, c| k | 1 << (c.coming().note & 127))
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        self.cards.iter().filter(|c| c.held()).map(|c| c.coming()).find(|s| s.note == key).map(|s| s.velocity)
    }
    fn silent(&self) -> bool {
        !self.player.running() && self.quiet > Decimate2::TAPS as u32 && self.cards.iter().all(|c| !c.rings() && c.next.is_none())
    }
}
