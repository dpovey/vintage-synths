//! A tape recorder: it records a phrase, then plays it at any speed, either way, with a motor that takes its time. By hand, or run by the
//! position of a song, in which case the place on the tape is a function of that position: every pass sounds the same.
//!
//! The tape is made once, with [`Machine::new`]; nothing here allocates after that.

use crate::{oversample::Decimate2, sinc::Sinc, value::Position};
use std::f64::consts::TAU;

/// How long a phrase can be.
pub const LONGEST_S: f32 = 60.0;
pub const SLOWEST: f32 = 0.25;
pub const FASTEST: f32 = 4.0;
/// Fades where sound was cut: before and after a phrase, at joins, and after every jump.
const EDGE_S: f32 = 0.003;
/// The decimator's delay for the first of its two samples. The head reads this far ahead, so playing has no delay.
const AHEAD: f64 = 11.0;
/// Below this speed the sound gets softer, to nothing at a standstill.
const FAINT: f64 = 0.125;
/// WOW at its most: how far the speed strays, and how often a second.
const WOW: [(f64, f64); 3] = [(0.010, 0.6), (0.004, 4.1), (0.0015, 11.0)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Stop,
    Play,
    Record,
    /// The song's position runs the machine.
    Song,
}
impl Position for Key {
    const ALL: &'static [Self] = &[Self::Stop, Self::Play, Self::Record, Self::Song];
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub key: Key,
    pub speed: f32,
    pub reverse: bool,
    /// How long the motor takes for 98 % of a change.
    pub motor_s: f32,
    pub looped: bool,
    /// 0..1.
    pub wow: f32,
    /// 0..1.
    pub drive: f32,
    /// How much of the input is heard, and of the tape.
    pub input: f32,
    pub tape: f32,
    /// For `Key::Song`: the first bar to record, counted from 1; how many; and the bar to play from, or the first one after those.
    pub record_bar: u32,
    pub bars: u32,
    pub play_bar: u32,
}

/// Where the song is at the start of a block, in quarter notes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Song {
    pub playing: bool,
    pub beat: f64,
    pub tempo: f64,
    pub beats_in_bar: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    /// Stopped, with nothing on the tape.
    Empty,
    Stopped,
    /// Run by the song, before or between its two jobs, or while it is stopped.
    Waiting,
    Recording,
    /// The end of the tape was reached.
    Full,
    Playing,
    /// Played to the end of the phrase.
    Ended,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reading {
    pub state: State,
    /// Seconds along the tape, and the phrase's length.
    pub place_s: f32,
    pub length_s: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Before,
    Recording,
    Recorded,
    Playing,
}

pub struct Machine {
    sr: f64,
    edge: usize,
    /// `edge` samples from before the phrase, the phrase, and `edge` after it.
    tape: Box<[[f32; 2]]>,
    /// What was recorded since the tape was emptied, as places in `tape`; the rest reads as silence.
    held: std::ops::Range<usize>,
    /// The phrase's length in samples.
    length: usize,
    /// The latest `edge` samples of the input.
    before: Box<[[f32; 2]]>,
    before_at: usize,

    /// The next sample of the phrase to write, and where to stop.
    writing: Option<(usize, usize)>,
    /// Where writing began, for the fade into what was there.
    joined: usize,
    /// Samples still to write after the end.
    after: Option<(usize, usize)>,

    rolling: bool,
    speed: f64,
    place: f64,
    /// How much tape went past since playing began, either way.
    run: f64,
    level: f32,
    /// The last sound given, and what is added to hide a jump from it, times a fade that falls from 1.
    last: [f32; 2],
    step: [f32; 2],
    fade: f32,
    mend: bool,
    between: Sinc,
    halves: [Decimate2; 2],
    dull: [f32; 2],

    /// `input`, `tape`, `drive` and `wow` as they glide.
    knobs: Option<[f32; 4]>,
    key: Option<Key>,
    full: bool,
    phase: Phase,
    /// What the phase was worked out from, the beat at which the last block started, its length, and the beat at which the next one should start.
    plan: Option<([u32; 3], f64, f64, usize, f64)>,
}

impl Machine {
    pub fn new(sample_rate: f32) -> Self {
        let edge = (EDGE_S * sample_rate) as usize;
        // written to now, so that the system finds the memory before the audio thread needs it
        let blank = |n: usize| vec![[f32::MIN_POSITIVE; 2]; n].into_boxed_slice();
        Self {
            sr: sample_rate as f64, edge, tape: blank((LONGEST_S * sample_rate) as usize + 2 * edge), held: 0..0, length: 0,
            before: blank(edge), before_at: 0, writing: None, joined: 0, after: None,
            rolling: false, speed: 0.0, place: 0.0, run: 0.0, level: 0.0, last: [0.0; 2], step: [0.0; 2], fade: 0.0, mend: false,
            between: Sinc::new(8, 8.0), halves: Default::default(), dull: [0.0; 2],
            knobs: None, key: None, full: false, phase: Phase::Before, plan: None,
        }
    }

    /// Stops at once and forgets everything except the tape. The key counts as pushed again, so PLAY starts from the start; but a take by
    /// hand goes on, since starting it again would lose it.
    pub fn clear(&mut self) {
        let by_hand = self.key == Some(Key::Record);
        if !by_hand { self.writing = None }
        if let Some((at, _)) = self.writing { self.joined = at }
        (self.after, self.rolling, self.speed) = (None, false, 0.0);
        (self.last, self.step, self.fade, self.mend) = ([0.0; 2], [0.0; 2], 0.0, false);
        self.halves.iter_mut().for_each(Decimate2::reset);
        (self.dull, self.knobs, self.key, self.plan) = ([0.0; 2], None, by_hand.then_some(Key::Record), None);
        self.before.fill([0.0; 2]);
    }

    /// It plays, or records, or may do so without being told again.
    pub fn busy(&self) -> bool {
        self.rolling || self.fade > 0.0 || self.key.is_some_and(|k| k != Key::Stop)
    }

    pub fn reading(&self) -> Reading {
        let state = match self.key {
            _ if self.writing.is_some() => State::Recording,
            Some(Key::Record) if self.full => State::Full,
            _ if self.rolling && self.past_end() => State::Ended,
            _ if self.rolling => State::Playing,
            Some(Key::Song) => State::Waiting,
            _ if self.length == 0 => State::Empty,
            _ => State::Stopped,
        };
        let place = match self.writing { Some((at, _)) => at as f64, _ if self.rolling => self.place.clamp(0.0, self.length as f64), _ => 0.0 };
        Reading { state, place_s: (place / self.sr) as f32, length_s: (self.length as f64 / self.sr) as f32 }
    }
    fn past_end(&self) -> bool {
        self.length == 0 || self.place >= self.length as f64 && self.speed > 0.0 || self.place <= 0.0 && self.speed < 0.0
    }

    /// Any length. The same settings and song give the same sound however it is cut into blocks.
    pub fn process(&mut self, s: &Settings, song: &Song, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        if n == 0 { return }
        let motor = if s.motor_s < 1e-3 { 1.0 } else { 1.0 - (-4.0 / (s.motor_s as f64 * self.sr)).exp() };
        let mut goal = (if s.reverse { -1.0 } else { 1.0 }) * s.speed.clamp(SLOWEST, FASTEST) as f64;
        let driven = s.key == Key::Song && song.playing && song.tempo > 0.0;
        if self.key != Some(s.key) { self.push(s.key) }
        let [record_at, play_at, length] = if driven { self.follow(s, song, n, goal, motor) } else {
            if self.plan.take().is_some() { self.finish() }
            [usize::MAX; 3]
        };
        if !driven && s.key != Key::Play || self.length == 0 { goal = 0.0 }

        let glide = 1.0 - (-1.0 / (0.01 * self.sr)).exp() as f32;
        let wanted = [s.input, s.tape, s.drive, s.wow];
        let mut knobs = self.knobs.unwrap_or(wanted);
        for i in 0..n {
            if i == record_at {
                self.phase = Phase::Recording;
                self.rolling = false;
                self.mend = true;
                self.take(0, length);
            }
            if i == play_at {
                self.phase = Phase::Playing;
                self.finish();
                goal = if s.reverse { -1.0 } else { 1.0 } * s.speed.clamp(SLOWEST, FASTEST) as f64;
                self.start(0, goal, motor);
            }
            for (now, to) in knobs.iter_mut().zip(wanted) {
                *now += (to - *now) * glide;
                if (*now - to).abs() < 1e-5 { *now = to }
            }
            let x = [left[i], right[i]];
            self.write(x);
            let mut out = x.map(|x| x * knobs[0]);
            if self.rolling || self.mend || self.fade > 0.0 {
                let y = self.play(goal, motor, s.looped, knobs[2], knobs[3]);
                for (o, y) in out.iter_mut().zip(y) { *o += y * knobs[1] }
            }
            [left[i], right[i]] = out;
        }
        self.knobs = Some(knobs);
    }

    /// A key was pushed.
    fn push(&mut self, key: Key) {
        self.finish();
        (self.full, self.plan) = (false, None);
        let was = self.key.replace(key);
        match key {
            Key::Record => {
                (self.rolling, self.mend) = (false, true);
                self.length = 0;
                self.take(0, self.tape.len() - 2 * self.edge);
            }
            // while the reels still turn it carries on from there, if there is more to play
            Key::Play if self.rolling && self.speed.abs() > 0.01 && !self.past_end() && was != Some(Key::Song) => {}
            Key::Play => self.start(0, 0.0, 0.0),
            Key::Song | Key::Stop => {}
        }
    }

    /// Finds where the song has got to. Gives the samples of this block at which to record and to play, and the phrase's length.
    fn follow(&mut self, s: &Settings, song: &Song, n: usize, goal: f64, motor: f64) -> [usize; 3] {
        /// A song's position may be off by this many samples and still mean the same one.
        const SAME: f64 = 1e-3;
        let beat_len = 60.0 / song.tempo * self.sr;
        let bar = |b: u32| b as f64 * song.beats_in_bar;
        let (record, end) = (bar(s.record_bar.max(1) - 1), bar(s.record_bar.max(1) - 1 + s.bars));
        let play = bar(s.play_bar.max(1) - 1).max(end);
        let length = (((end - record) * beat_len).round() as usize).min(self.tape.len() - 2 * self.edge);
        let what = [s.record_bar, s.bars, s.play_bar];
        let went_on = self.plan.is_some_and(|(w, b, from, n, due)| {
            // a new tempo may have come anywhere in the last block: then the song is between where the old one and the new one would have taken it
            let (due, other) = (due, from + n as f64 / beat_len);
            let off = (song.beat - due.max(other)).max(due.min(other) - song.beat);
            w == what && b == song.beats_in_bar && off * beat_len < 0.005 * self.sr
        });
        if !went_on {
            self.finish();
            (self.rolling, self.mend) = (false, true);
            // what was heard before a jump does not lead up to this place
            self.before.fill([0.0; 2]);
            let since = |b: f64| (song.beat - b) * beat_len;
            self.phase = if since(record) < SAME { Phase::Before } else if since(end) < SAME {
                let at = (since(record) + SAME) as usize;
                if at < length { self.take(at, length) }
                Phase::Recording
            } else if since(play) < SAME { Phase::Recorded } else {
                self.start((since(play) + SAME) as u64, goal, motor);
                Phase::Playing
            };
        }
        self.plan = Some((what, song.beats_in_bar, song.beat, n, song.beat + n as f64 / beat_len));
        let at = |b: f64| ((b - song.beat) * beat_len - SAME).ceil().max(0.0) as usize;
        [if self.phase == Phase::Before { at(record) } else { usize::MAX }, if self.phase != Phase::Playing { at(play) } else { usize::MAX }, length]
    }

    /// Records from this place in the phrase up to `end`. At 0 the tape is emptied first.
    fn take(&mut self, from: usize, end: usize) {
        let at = from + self.edge;
        if from == 0 || self.key == Some(Key::Song) && self.length != end { (self.held, self.length) = (0..0, 0) }
        if self.key == Some(Key::Song) { self.length = end }
        if from == 0 {
            let (new, old) = self.before.split_at(self.before_at);
            self.tape[..old.len()].copy_from_slice(old);
            self.tape[old.len()..self.edge].copy_from_slice(new);
            self.held = 0..self.edge;
        } else if self.held.is_empty() || !(self.held.start..=self.held.end).contains(&at) {
            // clearing the gap would take too long, so what was beyond it goes
            self.held = at..at;
        }
        (self.joined, self.after, self.full) = (from, None, false);
        self.writing = Some((from, end));
    }
    fn finish(&mut self) {
        if let Some((at, _)) = self.writing.take() {
            if self.key == Some(Key::Record) { self.length = at }
            self.after = Some((at, 0));
        }
    }
    fn write(&mut self, x: [f32; 2]) {
        if self.edge > 0 {
            if let Some((at, end)) = self.writing {
                let share = if self.joined == 0 { 1.0 } else { ((at - self.joined + 1) as f32 / self.edge as f32).min(1.0) };
                self.put(at + self.edge, x, share);
                self.writing = Some((at + 1, end));
                if at + 1 == end {
                    self.full = self.key == Some(Key::Record);
                    self.finish();
                }
            } else if let Some((from, done)) = self.after {
                self.put(from + done + self.edge, x, 1.0 - (done + 1) as f32 / self.edge as f32);
                self.after = (done + 1 < self.edge).then_some((from, done + 1));
            }
            self.before[self.before_at] = x;
            self.before_at = (self.before_at + 1) % self.edge;
        }
    }
    /// Writes one sample over what is there, keeping the rest of that.
    fn put(&mut self, i: usize, x: [f32; 2], share: f32) {
        let old = self.cell(i);
        self.tape[i] = [0, 1].map(|c| x[c] * share + old[c] * (1.0 - share));
        self.held.end = self.held.end.max(i + 1);
    }
    #[inline]
    fn cell(&self, i: usize) -> [f32; 2] {
        if self.held.contains(&i) { self.tape[i] } else { [0.0; 2] }
    }

    /// Starts from the phrase's start, or its end in reverse, as if it had been playing for this many samples.
    fn start(&mut self, samples: u64, goal: f64, motor: f64) {
        let left = 1.0 - motor;
        let gone = left.powi(samples.min(i32::MAX as u64) as i32);
        self.speed = goal * (1.0 - gone);
        self.run = if motor > 0.0 { goal.abs() * (samples as f64 - left * (1.0 - gone) / motor) } else { 0.0 };
        // by hand, the goal comes with the first sample
        self.place = f64::NAN;
        self.level = f32::NAN;
        (self.rolling, self.mend) = (self.length > 0, true);
    }

    /// One sample of the tape, as it is heard.
    fn play(&mut self, goal: f64, motor: f64, looped: bool, drive: f32, wow: f32) -> [f32; 2] {
        // our own curve: a rounded limit that comes down as DRIVE rises, made up for in part
        let bend = 6.0 * drive * drive.sqrt();
        let up = (1.0 + 0.5 * bend).sqrt();
        let round = |x: f32| if drive > 0.0 { x * up / (1.0 + (bend * x) * (bend * x)).sqrt() } else { x };
        let mut y = [0.0; 2];
        if self.rolling && goal == 0.0 && self.speed.abs() < 1e-3 && self.level < 0.01 { (self.rolling, self.speed, self.mend) = (false, 0.0, true) }
        if self.rolling {
            let was = self.speed;
            self.speed += (goal - self.speed) * motor;
            // turned round or stopped without a motor
            self.mend |= (self.speed - was).abs() > 0.05;
            let level = ((self.speed.abs() / FAINT) as f32).min(1.0);
            if self.place.is_nan() {
                self.place = if goal < 0.0 { self.length as f64 - 1.0 - self.run } else { self.run };
                self.level = level;
            }
            if looped && !(0.0..self.length as f64).contains(&self.place) {
                // it had run off the end when LOOP was switched on, or has just started
                self.place = self.place.rem_euclid(self.length as f64);
                self.mend = true;
            }
            self.level += (level - self.level) * (1.0 / (0.002 * self.sr as f32)).min(1.0);
            let sway = if wow > 0.0 {
                let t = self.run / self.sr * TAU;
                WOW.iter().map(|(by, hz)| by / hz * (hz * t).sin()).sum::<f64>() / TAU * self.sr * wow as f64
            } else { 0.0 };
            // the head reads twice a sample; after a jump, also what it would have read just before
            let at = self.place + sway + AHEAD * self.speed;
            let cut = (2.0 / self.speed.abs()).min(1.0) as f32;
            let first = if self.mend { -(Decimate2::TAPS as i32 - 1) / 2 } else { 0 };
            for k in first..=0 {
                let [a, b] = [0.0, 0.5].map(|half| {
                    let at = at + (k as f64 + half) * self.speed;
                    let whole = at.floor();
                    let y = self.between.read((at - whole) as f32, cut, |i| self.sound(whole as isize + i, looped));
                    y.map(|y| round(y * self.level))
                });
                for c in 0..2 { y[c] = self.halves[c].process(a[c], b[c]) }
            }
            self.place += self.speed;
            self.run += self.speed.abs();
            let n = self.length as f64;
            // far enough out that WOW can't sway the head back into the phrase: it moves it by less than `edge`
            let room = 2.0 * self.edge as f64 + 64.0;
            self.place = if looped { self.place.rem_euclid(n) } else { self.place.clamp(-room, n + room) };
        }
        if self.mend || !self.rolling { self.dull = y }
        let top = 1.0 - (-(TAU as f32) * 6000.0 / self.sr as f32).exp();
        for (y, dull) in y.iter_mut().zip(&mut self.dull) {
            *dull += (*y - *dull) * top;
            *y += (*dull - *y) * 0.6 * drive;
        }
        if self.mend {
            // the step that a jump makes goes into `step`, which then fades
            self.step = [0, 1].map(|c| self.last[c] - y[c]);
            (self.fade, self.mend) = (1.0, false);
        }
        for ((y, step), last) in y.iter_mut().zip(self.step).zip(&mut self.last) {
            *y += step * self.fade;
            *last = *y;
        }
        self.fade = (self.fade - 1.0 / self.edge.max(1) as f32).max(0.0);
        if !self.rolling && self.fade == 0.0 { self.last = [0.0; 2] }
        y
    }

    /// A sample of the phrase, with its ends faded or joined.
    #[inline]
    fn sound(&self, i: isize, looped: bool) -> [f32; 2] {
        let (n, edge) = (self.length as isize, self.edge as isize);
        let cell = |i: isize| if i + edge < 0 { [0.0; 2] } else { self.cell((i + edge) as usize) };
        if looped {
            let i = if (0..n).contains(&i) { i } else { i.rem_euclid(n) };
            let edge = edge.min(n / 2);
            let into = i - (n - edge);
            if into <= 0 { return cell(i) }
            // towards the end, what came before the phrase comes in, and runs into its start
            let t = into as f32 / edge as f32;
            let (a, b) = (cell(i), cell(i - n));
            [0, 1].map(|c| a[c] * (1.0 - t) + b[c] * t)
        } else if i < 0 {
            cell(i).map(|x| x * (1.0 + i as f32 / edge as f32).max(0.0))
        } else if i >= n && (i + edge) as usize >= self.held.end {
            // just recorded, and what came after is not written yet
            cell(n - 1).map(|x| x * (1.0 - (i - n) as f32 / edge as f32).max(0.0))
        } else {
            cell(i)
        }
    }
}

#[cfg(test)]
mod tests;
