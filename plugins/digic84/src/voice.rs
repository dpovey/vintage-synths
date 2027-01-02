//! The sound: eight lines of the original's chip, and what its processor does with them: the envelopes' steps, the pitch, and which key gets which line.
//!
//! Numbers stay in the original's own units: pitch in 1/256 semitone with 62 for the A above middle C, panel values 0 to 99, a clock of 122 Hz. The findings
//! in notes/digi-c84.md say where each comes from.

use crate::output::{self, Output};
use synth_dsp::around::{Pace, Turn};
use synth_dsp::notes::NoteStack;
use synth_dsp::oversample::Decimate2;
use synth_dsp::phase_distortion::{Chip, LINES, Modulation, RATE, Wave, Window, amp_level, pitch_level, warp_level};
use synth_dsp::resample::Resample;
use synth_dsp::unit::Cents;
use synth_plugin::Engine;

/// How often the processor looks after vibrato, glide and bend.
const TICKS: f64 = 833_333.3 / (2.0 * 3413.5);
/// A semitone in the processor's units.
const SEMI: i32 = 256;
/// MIDI's number for a key less the chip's.
const KEY: i32 = 7;
/// The original plays the A above middle C at 442 Hz; ours at 440 when it is in tune.
const CONCERT: i32 = -20;
pub const STEPS: usize = 8;

/// An envelope: eight steps, of which one can hold while the key is down.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Steps {
    pub rates: [u8; STEPS],
    pub levels: [u8; STEPS],
    /// 1 to 8, or 0 for none.
    pub sustain: u8,
    /// 1 to 8; its level is always 0.
    pub end: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LineSet {
    /// In turn, a cycle each.
    pub waves: [Wave; 2],
    pub window: Window,
    pub pitch: Steps,
    pub warp: Steps,
    pub amp: Steps,
    /// 0 to 9: how much less warp and how much faster the amplitude's steps are for high keys.
    pub warp_follow: u8,
    pub amp_follow: u8,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Select { One, Two, OneAndTwo, OneTwice }
impl Select {
    pub fn paired(self) -> bool { matches!(self, Self::OneAndTwo | Self::OneTwice) }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vibrato {
    pub on: bool,
    /// 0 triangle, 1 saw up, 2 saw down, 3 square.
    pub wave: u8,
    pub delay: u8,
    pub rate: u8,
    pub depth: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Patch {
    pub lines: [LineSet; 2],
    pub select: Select,
    /// Of the second of two lines, in 1/256 semitone.
    pub detune: i32,
    /// What the first of two does to the second.
    pub modulation: Modulation,
    /// -1 to 1
    pub octave: i8,
    /// Semitones.
    pub transpose: i8,
    pub vibrato: Vibrato,
    pub solo: bool,
    pub porta: bool,
    pub porta_time: u8,
    pub bend_range: u8,
    pub tune: Cents,
    pub volume: f32,
    /// Without the original's steps, converter and filter.
    pub clean: bool,
}

/// How a panel value becomes what the chip takes. sysex.rs goes the other way.
pub mod scale {
    pub fn amp_rate(r: u8) -> u8 { (119 * r.min(99) as u32 / 99) as u8 }
    pub fn warp_rate(r: u8) -> u8 { amp_rate(r) + 8 }
    pub fn pitch_rate(r: u8) -> u8 { (127 * r.min(99) as u32 / 99) as u8 }
    pub fn amp_level(l: u8) -> u8 { if l == 0 { 0 } else { l.min(99) + 28 } }
    pub fn warp_level(l: u8) -> u8 { (127 * l.min(99) as u32 / 99) as u8 }
    /// 1/16 semitone a step up to 63, then a jump to a whole tone a step: 66 is an octave.
    pub fn pitch_level(l: u8) -> u8 { let l = l.min(99); if l < 64 { l } else { l + 4 } }
    /// What the settings of the two key follows, 0 to 9, are worth. Not measured: a sound file has these bytes beside the settings, and the descriptions of the
    /// format list them (notes/digi-c84.md); the original's program has the same.
    pub const AMP_FOLLOW: [u8; 10] = [0, 8, 17, 26, 36, 47, 58, 69, 82, 95];
    pub const WARP_FOLLOW: [u8; 10] = [0, 31, 44, 57, 70, 83, 96, 110, 146, 255];
    /// Numbers from 0 to 100 that double every 16: how long, how fast and how deep.
    pub fn doubling(x: i32) -> i32 {
        if x < 16 { return x }
        let by = (x >> 4) - 1;
        ((x & 15 | 16) << by) + (1 << by) - 1
    }
}

/// How far up the keys a note is, for the key follows: nothing at the lowest C of the original's keys, 127 from five octaves above it.
fn height(note: i32) -> i32 {
    const LOW: f64 = 4.095;
    let by = (127.0 / LOW + 1.0).ln() / 60.0;
    (LOW * ((by * (note - 29).clamp(0, 60) as f64).exp() - 1.0)).round() as i32
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Key { #[default] Up, Down, Pedal }

/// A key's voice: one line, or two.
#[derive(Clone, Copy, Default)]
struct Voice {
    key: Key,
    note: u8,
    /// When the key went down.
    since: u32,
}

/// A line as the processor sees it.
#[derive(Clone, Copy, Default)]
struct Running {
    /// The step each envelope is at, and whether it holds there. In the order amplitude, warp, pitch.
    step: [u8; 3],
    holds: [bool; 3],
    /// Where the pitch is and where it goes, with what `offset` says; and what a tick adds, 1/256 finer.
    at: i32,
    to: i32,
    by: i32,
    /// The key that starts once the last note is damped, and whether it is up again.
    next: Option<Start>,
}
#[derive(Clone, Copy)]
struct Start { note: u8, glide: bool, over: bool }

const AMP: usize = 0;
const WARP: usize = 1;

/// The original's one vibrato, which starts with the first of several keys.
#[derive(Clone, Copy, Default)]
struct Swing { wait: i32, phase: i32 }
impl Swing {
    fn start(&mut self, v: &Vibrato) { *self = Self { wait: scale::doubling(v.delay as i32), phase: 0 } }
    /// The pitch it adds.
    fn tick(&mut self, v: &Vibrato) -> i32 {
        if self.wait > 0 {
            self.wait -= 1;
            return 0;
        }
        let was = self.phase;
        self.phase += scale::doubling(v.rate as i32 + 1) << 5;
        // it always meets the middle and the end of its cycle
        if was < 0x8000 && self.phase > 0x8000 { self.phase = 0x8000 }
        if self.phase >= 0x10000 { self.phase = 0 }
        if v.depth == 0 { return 0 }
        let depth = if v.depth >= 99 { 0x300 } else { scale::doubling(v.depth as i32 + 1) };
        let (first, along) = (self.phase < 0x8000, self.phase * 2 >> 8 & 0xff);
        let x = match v.wave {
            0 => {
                let up = if along < 0x80 { 2 * along } else { 2 * (0xff - along) };
                if first { up } else { -up }
            }
            1 => if first { along } else { along - 0xff },
            2 => if first { 0xff - along } else { -along },
            _ => if first { 0 } else { 0xff },
        };
        (x.abs() * depth >> 8 << 2) * x.signum()
    }
}

/// Holds one sound back so that the original and the clean one come at the same time.
#[derive(Clone, Default)]
struct Late { held: Vec<f32>, at: usize }
impl Late {
    fn new(samples: f64) -> Self { Self { held: vec![0.0; samples.round().max(0.0) as usize], at: 0 } }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        if self.held.is_empty() { return x }
        self.at = (self.at + 1) % self.held.len();
        std::mem::replace(&mut self.held[self.at], x)
    }
}

pub struct Distorted {
    chip: Chip,
    voices: [Voice; LINES],
    running: [Running; LINES],
    stack: NoteStack,
    pedal: bool,
    /// The voice last given out, and how many keys there have been.
    last: usize,
    clock: u32,
    swing: Swing,
    bend: f32,
    wheel: f32,
    /// What the vibrato adds to all.
    swung: i32,
    /// The patch that the lines were set from, and that sounds until a switch is made.
    made: Option<Patch>,
    /// Keys and pedal that came while the sound goes down for a switch.
    waiting: Vec<Event>,
    /// From 1 to 0 for a switch, and back up.
    gain: f32,
    sample_rate: f64,
    tick: f64,
    output: Output,
    /// The second of the two values that the output gives for a sample of the chip's.
    second: Option<f32>,
    resample: Resample,
    decimate: Decimate2,
    late: [Late; 2],
    offset: f32,
    coupling: f32,
    /// The loudest of the last 32 samples.
    tail: f32,
    /// The same of those since.
    loud: f32,
    still: bool,
    volume: synth_dsp::Smooth<1>,
    pace: Pace,
}

#[derive(Clone, Copy)]
enum Event { On(u8, f32), Off(u8), Pedal(bool) }
/// Seconds for the sound to go down before a switch: about as long as the original damps its lines.
const FADE: f32 = 0.008;
/// A long line of events during a switch is played at once rather than lost.
const WAITING: usize = 64;

/// One line at its loudest is an eighth of what the converter takes. With this a line alone comes to half of full scale, and most chords stay below it with
/// the volume at three quarters.
const OUTPUT: f32 = 4.0;
/// Quieter than this the output counts as silent.
const SILENT: f32 = 1e-6;
/// With all lines at rest, what is left of the last note may be cut off below this, 67 dB under full scale at the highest volume.
const FAINT: f32 = 1e-4;

fn paired(p: &Patch) -> bool { p.select.paired() }
/// Whether LINE SELECT or SOLO has moved, for which the original lets go of every key, also between two choices that share the lines out alike.
fn shared_anew(a: &Patch, b: &Patch) -> bool { a.solo != b.solo || a.select != b.select }
/// The lines of a voice.
fn lines(p: &Patch, v: usize) -> std::ops::Range<usize> { if paired(p) { 2 * v..2 * v + 2 } else { v..v + 1 } }
fn count(p: &Patch) -> usize { match (p.solo, paired(p)) { (true, _) => 1, (_, true) => LINES / 2, _ => LINES } }

/// Which of the patch's two lines this one plays, and what it is above its key, in 1/256 semitone.
fn role(p: &Patch, line: usize) -> (&LineSet, i32) {
    let second = paired(p) && line & 1 == 1;
    let set = match p.select { Select::One | Select::OneTwice => 0, Select::Two => 1, Select::OneAndTwo => second as usize };
    (&p.lines[set], p.octave as i32 * 12 * SEMI + if second { p.detune } else { 0 })
}

impl Distorted {
    /// Sends an envelope to the step it is at.
    fn send(&mut self, p: &Patch, line: usize, which: usize) {
        let (set, _) = role(p, line);
        let r = &mut self.running[line];
        let e = [&set.amp, &set.warp, &set.pitch][which];
        let end = (e.end.clamp(1, 8) - 1) as usize;
        let k = (r.step[which] as usize).min(end);
        r.step[which] = k as u8;
        let last = k == end;
        let down = last || k > 0 && e.levels[k] < e.levels[k - 1];
        let (note, holds) = (r.to >> 8, r.holds[which]);
        let l = &mut self.chip.lines[line];
        match which {
            AMP => {
                let by = height(note) * scale::AMP_FOLLOW[set.amp_follow.min(9) as usize] as i32 >> 8;
                let rate = (scale::amp_rate(e.rates[k]) as i32 + by).min(if last { 0x66 } else { 0x7f });
                l.amp.go(rate as u8, amp_level(if last { 0 } else { scale::amp_level(e.levels[k]) }), down, holds);
            }
            WARP => {
                let by = height(note) * scale::WARP_FOLLOW[set.warp_follow.min(9) as usize] as i32 >> 8;
                // at 0 a resonance would stand still and be silent; at 7 it goes round nearly once, almost a sine
                let least = if set.waves.contains(&Wave::Resonance) { 7 } else { 0 };
                let to = if last { 0 } else { scale::warp_level(e.levels[k]) as i32 - by };
                l.warp.go(scale::warp_rate(e.rates[k]), warp_level(to.max(least) as u8), down, holds || last);
            }
            _ => {
                // high notes can't rise as far: half the way to the chip's highest pitch, and near it less by half a semitone a key
                let most = match note { ..36 => 127, 36..106 => 102 - (note - 36) / 2, _ => (8 * (113 - note)).max(0) };
                let to = if last { 0 } else { (scale::pitch_level(e.levels[k]) as i32).min(most) };
                l.glide.go(scale::pitch_rate(e.rates[k]), pitch_level(to as u8), down, holds || last);
            }
        }
    }

    /// What the processor does when an envelope says that it has arrived.
    #[inline]
    fn arrivals(&mut self, p: &Patch) {
        for line in 0..LINES {
            let l = &mut self.chip.lines[line];
            if !l.on { continue }
            let arrived = [l.amp.arrived(), l.warp.arrived(), l.glide.arrived()];
            if arrived == [false; 3] { continue }
            if arrived[AMP] && self.damped(p, line) { continue }
            for which in 0..3 {
                if arrived[which] { self.arrived(p, line, which) }
            }
        }
    }
    fn arrived(&mut self, p: &Patch, line: usize, which: usize) {
        let (set, _) = role(p, line);
        let e = [&set.amp, &set.warp, &set.pitch][which];
        let r = &mut self.running[line];
        let k = r.step[which];
        if k + 1 >= e.end.clamp(1, 8) {
            if which == AMP { self.rest(line) }
        } else if k + 1 == e.sustain {
            r.holds[which] = true;
        } else {
            r.step[which] += 1;
            self.send(p, line, which);
        }
    }
    /// The line is at the end of its note, and the next one starts from nothing.
    fn rest(&mut self, line: usize) {
        let l = &mut self.chip.lines[line];
        l.on = false;
        l.amp.rest(0);
        l.warp.rest(0);
        l.glide.rest(0);
    }
    /// If the line was damped for another note: starts it, once its partner has come to rest too.
    fn damped(&mut self, p: &Patch, line: usize) -> bool {
        if self.running[line].next.is_none() { return false }
        self.rest(line);
        let all = if paired(p) { line & !1..(line & !1) + 2 } else { line..line + 1 };
        if all.clone().all(|i| !self.chip.lines[i].on) {
            for i in all { self.start_waiting(p, i) }
        }
        true
    }
    fn start_waiting(&mut self, p: &Patch, line: usize) {
        if let Some(s) = self.running[line].next.take() {
            self.start(p, line, s.note, s.glide);
            if s.over { self.release(p, line) }
        }
    }

    /// Sets a line's waves, and what goes on from a line before it.
    fn dress(&mut self, p: &Patch, line: usize) {
        let l = &mut self.chip.lines[line];
        let (set, _) = role(p, line);
        (l.waves, l.window) = (set.waves, set.window);
        l.modulate(if paired(p) && line & 1 == 1 { p.modulation } else { Modulation::default() });
    }
    /// The pitch a key has in this line, in the processor's units.
    fn pitch_of(p: &Patch, line: usize, note: u8) -> i32 {
        ((note as i32 + p.transpose as i32 - KEY) * SEMI + role(p, line).1).max(0)
    }
    fn retune(&mut self, p: &Patch, line: usize) {
        let tune = CONCERT + (p.tune.0 * SEMI as f32 / 100.0).round() as i32;
        let bend = (self.bend * p.bend_range as f32 * SEMI as f32).round() as i32;
        let pitch = (self.running[line].at + self.swung + bend + tune).clamp(0, 0x7100);
        self.chip.lines[line].set_pitch(2 * pitch);
    }

    fn start(&mut self, p: &Patch, line: usize, note: u8, glide: bool) {
        self.dress(p, line);
        self.glide(p, line, note, glide);
        self.running[line].step = [0; 3];
        self.running[line].holds = [false; 3];
        let l = &mut self.chip.lines[line];
        l.on = true;
        l.restart();
        for which in 0..3 { self.send(p, line, which) }
        self.retune(p, line);
    }
    /// Sends a line's pitch to a key, at once or in the time that the portamento is set to, whatever the distance.
    fn glide(&mut self, p: &Patch, line: usize, note: u8, glide: bool) {
        let r = &mut self.running[line];
        let to = Self::pitch_of(p, line, note);
        if !glide || r.to == 0 { r.at = to }
        r.to = to;
        const FAST: [i32; 5] = [0x800, 0x400, 0x380, 0x300, 0x280];
        let rate = FAST.get(p.porta_time as usize).copied().unwrap_or_else(|| scale::doubling(100 - p.porta_time.min(99) as i32));
        r.by = (to - r.at).abs() * rate / 0x800;
        if to != r.at { r.by = r.by.max(1) }
    }

    /// Starts a key's lines; those that sound are damped first, which takes up to 9 ms.
    fn strike(&mut self, p: &Patch, v: usize, note: u8, glide: bool) {
        let all = lines(p, v);
        let busy = all.clone().any(|i| self.chip.lines[i].on);
        for line in all {
            self.running[line].next = None;
            if !busy {
                self.start(p, line, note, glide);
                continue;
            }
            self.running[line].next = Some(Start { note, glide, over: false });
            if self.chip.lines[line].on { self.chip.lines[line].amp.go(0x6b, 0, true, false) }
        }
    }
    fn release(&mut self, p: &Patch, line: usize) {
        if let Some(s) = &mut self.running[line].next {
            s.over = true;
            return;
        }
        if !self.chip.lines[line].on { return }
        for which in 0..3 {
            let r = &mut self.running[line];
            // from where it holds the next step follows, and from anywhere before that the last
            if std::mem::take(&mut r.holds[which]) { r.step[which] += 1 } else { r.step[which] = 7 }
            self.send(p, line, which);
        }
    }
    fn stop(&mut self, p: &Patch, v: usize) {
        self.voices[v].key = Key::Up;
        for line in lines(p, v) { self.release(p, line) }
    }

    /// The voice for a key: the next one in turn that is free, or with portamento the first; then the one that only the pedal has held longest; and with all
    /// keys down the next in turn, as on the original.
    fn voice_for(&self, p: &Patch, note: u8) -> usize {
        let n = count(p);
        let same = (0..n).find(|&v| self.voices[v].key != Key::Up && self.voices[v].note == note);
        let from = if p.porta { 0 } else { self.last + 1 };
        same.or_else(|| (0..n).map(|i| (from + i) % n).find(|&v| self.voices[v].key == Key::Up))
            .or_else(|| (0..n).filter(|&v| self.voices[v].key == Key::Pedal).min_by_key(|&v| self.voices[v].since))
            .unwrap_or((self.last + 1) % n)
    }

    /// Everything off at once, for a change of how the lines are shared out.
    fn cut(&mut self) {
        for line in 0..LINES {
            self.rest(line);
            self.running[line].next = None;
        }
        self.voices = Default::default();
        self.stack.clear();
        self.last = 0;
    }

    /// Whether the sound has to go down before this patch can be played.
    fn switching(&self, p: &Patch) -> bool { self.made.is_some_and(|was| was.clean != p.clean || shared_anew(&was, p)) }
    /// Brings what sounds up to date with the panel, unless that has to wait for the sound to go down: then it is `false`.
    fn prepare(&mut self, p: &Patch) -> bool {
        if self.switching(p) {
            if !self.resting() || self.tail > FAINT { return false }
            self.switch(p);
        }
        self.update(p);
        self.catch_up(p);
        true
    }
    /// The sound is down: shares the lines out anew, or sends them another way.
    fn switch(&mut self, p: &Patch) {
        if self.made.is_some_and(|was| shared_anew(&was, p)) { self.cut() }
        self.clear();
        // what is held goes on from nothing, and what is struck now is whole
        self.gain = if self.resting() { 1.0 } else { 0.0 };
        self.update(p);
        self.catch_up(p);
    }
    /// Plays what came in the meantime.
    fn catch_up(&mut self, p: &Patch) {
        for i in 0..self.waiting.len() {
            match self.waiting[i] {
                Event::On(note, velocity) => self.press(note, velocity, p),
                Event::Off(note) => self.let_go(note, p),
                Event::Pedal(on) => self.tread(on, p),
            }
        }
        self.waiting.clear();
    }
    /// Plays an event now, or after the switch that is under way.
    fn event(&mut self, e: Event, p: &Patch) {
        if self.waiting.len() == WAITING { self.switch(p) }
        self.waiting.push(e);
        self.prepare(p);
    }
    fn update(&mut self, p: &Patch) {
        if self.made == Some(*p) { return }
        self.made = Some(*p);
        for line in 0..LINES {
            if !self.chip.lines[line].on { continue }
            self.dress(p, line);
            if self.running[line].next.is_none() {
                for which in 0..3 { self.send(p, line, which) }
                let note = self.voices[if paired(p) { line / 2 } else { line }].note;
                let r = &mut self.running[line];
                let (to, there) = (Self::pitch_of(p, line, note), r.at == r.to);
                r.to = to;
                if there { r.at = to }
            }
            self.retune(p, line);
        }
    }

    /// Runs the processor when its time has come. `rate` is the caller's sample rate.
    #[inline]
    fn clock(&mut self, p: &Patch, rate: f64) {
        self.arrivals(p);
        self.tick += TICKS / rate;
        if self.tick < 1.0 { return }
        self.tick -= 1.0;
        // the wheel switches the vibrato on, as MIDI's controller 1 does there
        self.swung = if p.vibrato.on || self.wheel >= 0.5 { self.swing.tick(&p.vibrato) } else { 0 };
        for line in 0..LINES {
            if !self.chip.lines[line].on { continue }
            let r = &mut self.running[line];
            r.at = if r.at < r.to { (r.at + r.by).min(r.to) } else { (r.at - r.by).max(r.to) };
            self.retune(p, line);
        }
    }

    fn clear(&mut self) {
        self.output.reset();
        self.second = None;
        self.resample.reset();
        self.decimate.reset();
        self.late.iter_mut().for_each(|l| l.held.fill(0.0));
        (self.offset, self.tail, self.loud) = (0.0, 0.0, 0.0);
    }
    fn resting(&self) -> bool { self.chip.lines.iter().all(|l| !l.on) }
}

impl Engine for Distorted {
    type Patch = Patch;

    fn new(sample_rate: f32) -> Self {
        let sr = sample_rate as f64;
        // how long after a key each of the two sounds comes, in samples
        let (original, clean) = ((Resample::DELAY as f64 / output::OUT + output::DELAY) * sr, Decimate2::DELAY as f64);
        Self {
            pace: Pace::default(),
            chip: Chip::default(),
            voices: Default::default(),
            running: Default::default(),
            stack: NoteStack::default(),
            pedal: false,
            last: 0,
            clock: 0,
            swing: Swing::default(),
            bend: 0.0,
            wheel: 0.0,
            swung: 0,
            made: None,
            waiting: Vec::with_capacity(WAITING),
            gain: 1.0,
            sample_rate: sr,
            tick: 0.0,
            output: Output::default(),
            second: None,
            resample: Resample::filtered(output::OUT, sr),
            decimate: Decimate2::default(),
            late: [Late::new(clean - original), Late::new(original - clean)],
            offset: 0.0,
            coupling: 1.0 - (-std::f32::consts::TAU * 5.0 / sample_rate).exp(),
            tail: 0.0,
            loud: 0.0,
            still: false,
            volume: synth_dsp::Smooth::new(sample_rate),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) { self.event(Event::On(note, velocity), p) }
    fn note_off(&mut self, note: u8, p: &Patch) { self.event(Event::Off(note), p) }
    fn pedal(&mut self, on: bool, p: &Patch) { self.event(Event::Pedal(on), p) }

    fn bend(&mut self, v: f32) { self.bend = v }
    fn wheel(&mut self, v: f32) { self.wheel = v }

    fn all_off(&mut self) {
        self.cut();
        self.clear();
        // a pedal that has moved stays where it is
        for e in self.waiting.drain(..) {
            if let Event::Pedal(on) = e {
                self.pedal = on;
                self.stack.pedal(on);
            }
        }
        self.gain = 1.0;
    }
    fn reset(&mut self) {
        self.pace = Pace::default();
        self.all_off();
        (self.chip, self.running, self.swing) = (Chip::default(), Default::default(), Swing::default());
        (self.clock, self.swung, self.made, self.tick) = (0, 0, None, 0.0);
        self.resample.renew();
        for l in &mut self.late { l.at = 0 }
        self.volume = synth_dsp::Smooth::new(self.sample_rate as f32);
    }

    fn latency(&self, _: &Patch) -> f32 {
        Decimate2::DELAY + self.late[1].held.len() as f32
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(left.len()) { self.stretch(p, t, &mut left[t.at()], &mut right[t.at()]) }
    }

    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.key != Key::Up).fold(0, |k, v| k | 1 << v.note.min(127))
    }
    fn silent(&self) -> bool { self.resting() && self.tail < SILENT }
}

impl Distorted {
    fn stretch(&mut self, p: &Patch, t: Turn, left: &mut [f32], right: &mut [f32]) {
        self.prepare(p);
        // until a switch is made, the patch before it
        let mut now = self.made.unwrap_or(*p);
        let mut switching = self.switching(p);
        let fade = 1.0 / (FADE * self.sample_rate as f32);
        // that it is silent is found out when it is time
        self.still = if t.due { self.silent() } else { self.still && self.resting() };
        if self.still {
            if self.tail != 0.0 { self.clear() }
            left.fill(0.0);
            right.fill(0.0);
            return;
        }
        let twice = 2.0 * self.sample_rate;
        for (l, r) in left.iter_mut().zip(right) {
            if switching && self.gain <= 0.0 {
                self.switch(p);
                (now, switching) = (*p, false);
            }
            let p = &now;
            let x = if p.clean {
                let [a, b] = std::array::from_fn(|_| {
                    self.clock(p, twice);
                    self.chip.pure(twice) / 32768.0
                });
                let x = self.decimate.process(a, b);
                self.offset += (x - self.offset) * self.coupling;
                x - self.offset
            } else {
                for _ in 0..self.resample.wants() {
                    // two of these are one of the chip's
                    let x = match self.second.take() {
                        Some(x) => x,
                        None => {
                            self.clock(p, RATE);
                            let [a, b] = self.output.next(self.chip.next());
                            self.second = Some(b);
                            a
                        }
                    };
                    self.resample.push(x);
                }
                self.resample.read()
            };
            let mut x = self.late[p.clean as usize].next(x);
            if switching || self.gain < 1.0 {
                self.gain = (self.gain + if switching { -fade } else { fade }).clamp(0.0, 1.0);
                x *= self.gain * self.gain * (3.0 - 2.0 * self.gain);
            }
            self.loud = self.loud.max(x.abs());
            *l = x * self.volume.next(&[p.volume.powi(3) * OUTPUT])[0];
            *r = *l;
        }
        if t.whole() { self.tail = std::mem::take(&mut self.loud) }
    }
}

impl Distorted {
    fn press(&mut self, note: u8, velocity: f32, p: &Patch) {
        if self.voices.iter().all(|v| v.key == Key::Up) {
            self.swing.start(&p.vibrato);
            self.swung = 0;
        }
        self.clock += 1;
        if p.solo {
            let held = self.stack.key_down();
            self.stack.on(note, velocity);
            self.voices[0] = Voice { key: Key::Down, note, since: self.clock };
            self.legato(p, note, held);
        } else {
            let v = self.voice_for(p, note);
            self.last = v;
            self.voices[v] = Voice { key: Key::Down, note, since: self.clock };
            self.strike(p, v, note, p.porta);
        }
    }
    fn let_go(&mut self, note: u8, p: &Patch) {
        if p.solo {
            self.stack.off(note);
            self.follow(p);
            return;
        }
        for v in 0..count(p) {
            if self.voices[v].key == Key::Down && self.voices[v].note == note {
                if self.pedal { self.voices[v].key = Key::Pedal } else { self.stop(p, v) }
            }
        }
    }
    fn tread(&mut self, on: bool, p: &Patch) {
        self.pedal = on;
        self.stack.pedal(on);
        if on { return }
        if p.solo {
            self.follow(p);
            return;
        }
        for v in 0..count(p) {
            if self.voices[v].key == Key::Pedal { self.stop(p, v) }
        }
    }

    /// One voice for all keys: with the portamento on, a key that comes before the last is let go only moves the pitch.
    fn legato(&mut self, p: &Patch, note: u8, held: bool) {
        if held && p.porta && lines(p, 0).all(|i| self.chip.lines[i].on && self.running[i].next.is_none()) {
            for line in lines(p, 0) {
                self.glide(p, line, note, true);
            }
        } else {
            self.strike(p, 0, note, false);
        }
    }
    /// After a key or the pedal came up: back to the key before it, if that is still down.
    fn follow(&mut self, p: &Patch) {
        match self.stack.current() {
            Some(h) if h.note == self.voices[0].note => {}
            Some(h) => {
                self.voices[0].note = h.note;
                self.legato(p, h.note, true);
            }
            None => if self.voices[0].key != Key::Up { self.stop(p, 0) }
        }
    }
}

#[cfg(test)]
mod tests;
