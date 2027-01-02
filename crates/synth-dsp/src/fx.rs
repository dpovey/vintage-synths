//! Effects: stereo in, stereo out, each with its own few knobs. They know nothing about notes, synths or hosts, so a synth, a
//! plug-in of their own or a modular can use the same parts.
//!
//! An effect is an [`Info`] (its name, its knobs and how to make one) and an [`Effect`], which makes the effect's own sound. A
//! [`Slot`] holds one and does what they all need: switching, mixing with the dry sound, and resting when there is nothing to hear.
//! To add one: write those two in a file here, and put the `Info` in a chain such as `ALL`.
//!
//! What a mix of 40 % means, in every effect: 40 parts of the effect's sound to 60 of the dry. Both are then scaled together, so the
//! whole stays about as loud as the dry sound alone.

pub mod chorus;
pub mod compressor;
pub mod crossed;
pub mod dimension;
pub mod drive;
pub mod echo;
pub mod energizer;
pub mod ensemble;
pub mod eq;
pub mod face;
pub mod flange;
pub mod fortyfive;
mod guitar;
pub mod hold;
pub mod hundred;
pub mod leveler;
pub mod muff;
pub mod ninety;
pub mod octave;
pub mod overdrive;
pub mod passive;
pub mod percolator;
pub mod phase;
pub mod pitch;
pub mod plate;
pub mod plate_steel;
pub mod rat;
pub mod reverb;
pub mod scoop;
pub mod stone;
pub mod shunt;
pub mod sweeps;
mod switched;
mod table;
pub mod threefold;
pub mod throb;
pub mod touch;
pub mod turning;
pub mod twofold;
pub mod variable;
pub mod wah;
pub mod widest;

use crate::door;

/// The effects a synth has, in the order of their parameters: add new ones at the end, so that the others keep their numbers.
pub const ALL: &[&Info] = &[&eq::INFO, &chorus::INFO, &echo::INFO, &reverb::INFO, &phase::INFO, &drive::INFO, &compressor::INFO, &pitch::INFO];
/// The order a synth runs them in, as places in `ALL`. Tone first, so that it shapes the synth and not the room, and a bass cut
/// also keeps the bass from working the compressor. That comes before the drive, which then distorts every note about as much, and
/// before all that rings on, or it would pump the tails. The phase unit follows the level of the notes, so it too comes before the
/// echoes. The pitch shifter repeats a sound at other pitches, and the chorus thickens the sound before it is repeated; the reverb is last, so that the echoes are in the room too.
pub const ORDER: [usize; ALL.len()] = [0, 6, 5, 4, 7, 1, 2, 3];

/// All of them: the chain's, and those that are only plug-ins of their own.
pub fn every() -> impl Iterator<Item = &'static Info> {
    ALL.iter().copied().chain([&sweeps::INFO, &ensemble::INFO, &throb::INFO, &wah::INFO, &rat::INFO, &muff::INFO, &passive::INFO, &hold::INFO, &touch::INFO, &twofold::INFO, &flange::INFO, &dimension::INFO, &crossed::INFO, &ninety::INFO, &fortyfive::INFO, &stone::INFO, &hundred::INFO, &face::INFO, &octave::INFO, &overdrive::INFO, &leveler::INFO, &threefold::INFO, &shunt::INFO, &scoop::INFO, &plate::INFO, &turning::INFO, &widest::INFO, &energizer::INFO, &percolator::INFO, &variable::INFO])
}

pub struct Info {
    /// Lower-case, for parameter ids.
    pub id: &'static str,
    pub name: &'static str,
    pub knobs: &'static [Knob],
    /// For this sample rate.
    pub make: fn(f32) -> Box<dyn Effect>,
}

pub struct Knob {
    pub id: &'static str,
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    /// The value is `min + (max - min) * travel^power`.
    pub power: f32,
    pub unit: Unit,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unit {
    /// 0..1, to be shown as 0 to 100 %.
    Share,
    Hertz,
    Seconds,
    Decibels,
    /// Hundredths of a semitone, as far down as up. The travel's `power` counts from the middle.
    Cents,
    /// A compressor's ratio, as the share of what is over the threshold that it takes off: 0 is 1:1, 0.75 is 4:1 and 1 has no end.
    Ratio,
    /// Whole numbers, each a setting of its own.
    Step,
}

/// `values` below are the knobs', in the order of `Info::knobs`.
pub trait Effect: Send {
    /// Replaces the sound with the effect's own, without the dry. Any length; knobs may jump, the sound may not.
    fn run(&mut self, values: &[f32], left: &mut [f32], right: &mut [f32]);
    /// How much of the dry sound and of the effect's own to hear.
    fn levels(&self, values: &[f32]) -> [f32; 2];
    /// The longest it can be silent and still have something to say, in seconds.
    fn gap_s(&self, values: &[f32]) -> f32;
    /// Whether `gap_s` also follows what goes on in the effect, not its knobs alone. It is then asked at every sample of a silence, as the sound after it mustn't depend on the host's blocks.
    fn gap_moves(&self) -> bool { false }
    /// How long it goes on after its input ends, if that depends on its knobs. Then `rest` has to follow them too.
    fn tail_s(&self) -> Option<f32> {
        None
    }
    /// Forgets all sound. Cheap enough for the audio thread.
    fn clear(&mut self);
    /// It is switched off and has faded out: as `clear`, but for what the original's foot switch leaves running.
    fn off(&mut self) { self.clear() }
    /// It is off, and this goes past it. For what goes on following in the original; the sound hasn't been through the door.
    fn pass(&mut self, _values: &[f32], _left: &[f32], _right: &[f32]) {}
    /// Whether `pass` listens. Switched on in the middle of a sound, such an effect gets all of it at once, or what it follows would sink while the sound fades in; what is heard of it still fades.
    fn follows(&self) -> bool { false }
    /// As a new one, for a host's reset: also what goes on when there is no sound, such as a sweep. As cheap.
    fn renew(&mut self) { self.clear() }
    /// Sound comes again after a silence in which it wasn't run: what follows a knob slowly has had the time to get there.
    fn wake(&mut self) {}
    /// It is on, but rests for so many samples: a sweep that never stops in the original goes on, and nothing else is worked out.
    fn rest(&mut self, _values: &[f32], _samples: usize) {}
    /// Whether its times follow a tempo, which may drift, and not a knob.
    fn follow(&mut self, _tempo: bool) {}
    /// By how many dB it turns the sound down at the moment, for a meter.
    fn reduction(&self) -> f32 {
        0.0
    }
    /// Where its own meter's needle is: 1 is 0 VU.
    fn needle(&self) -> f32 {
        0.0
    }
    /// Where what turns in it points to, in turns.
    fn points(&self) -> [f32; 2] {
        [0.0; 2]
    }
    /// How bright its lamps are, 0 to 1.
    fn lamps(&self) -> [f32; 2] {
        [0.0; 2]
    }
}

/// The levels for a mix of `share`, for an effect `power` times as strong as the dry sound (as a mean square).
fn blend(share: f32, power: f32) -> [f32; 2] {
    let (dry, wet) = (1.0 - share, share);
    let scale = 1.0 / (dry * dry + wet * wet * power).sqrt();
    [dry * scale, wet * scale]
}

pub const MAX_KNOBS: usize = 16;
const RUN: usize = 32;
/// -120 dB.
const HUSH: f32 = 1e-6;
/// So near its goal a fade of the mix is over.
const THERE: f32 = 1e-4;

/// One effect in a chain. Off, it passes the sound unchanged, to the bit, and costs nothing, unless it goes on following (`Effect::pass`). On, it rests once its input and its
/// tail are over. Switching it off fades it out within 0.1 s, tail and all.
pub struct Slot {
    effect: Box<dyn Effect>,
    knobs: usize,
    /// The knobs, but while it fades out those when it was last on.
    values: [f32; MAX_KNOBS],
    now: [f32; 2],
    /// How much of the input reaches the effect: rises from 0 when it is switched on in the middle of a sound, unless it has been following it.
    feed: f32,
    /// Smoothing per sample: 10 ms.
    k: f32,
    sr: f32,
    /// For how many samples nothing went in or came out.
    quiet: usize,
    running: bool,
    /// Fading out to forget its sound, though it is on.
    cut: bool,
    /// Nothing went through since it was made or cleared: if it is on, it starts at its full mix instead of fading in.
    fresh: bool,
}

impl Slot {
    pub fn new(info: &Info, sample_rate: f32) -> Self {
        Self::with(info, (info.make)(sample_rate), sample_rate)
    }
    /// With one that was made otherwise than `info` does.
    pub fn with(info: &Info, effect: Box<dyn Effect>, sample_rate: f32) -> Self {
        assert!(info.knobs.len() <= MAX_KNOBS);
        Self {
            feed: if effect.follows() { 1.0 } else { 0.0 }, effect, knobs: info.knobs.len(), values: [0.0; MAX_KNOBS], now: [1.0, 0.0],
            k: 1.0 - (-1.0 / (0.01 * sample_rate)).exp(), sr: sample_rate, quiet: 0, running: false, cut: false, fresh: true,
        }
    }
    /// There is or may be something to hear after its input has ended.
    pub fn sounding(&self) -> bool {
        self.running
    }
    pub fn follow(&mut self, tempo: bool) {
        self.effect.follow(tempo);
    }
    /// As the effect's; 0 while it is off or rests.
    pub fn reduction(&self) -> f32 {
        if self.running { self.effect.reduction() } else { 0.0 }
    }
    /// As the effect's.
    pub fn tail_s(&self) -> Option<f32> {
        self.effect.tail_s()
    }
    /// As the effect's, which stays where it is while it rests.
    pub fn needle(&self) -> f32 {
        self.effect.needle()
    }
    /// As the effect's, also while it is off or rests.
    pub fn points(&self) -> [f32; 2] {
        self.effect.points()
    }
    /// As the effect's; dark while it is off or rests.
    pub fn lamps(&self) -> [f32; 2] {
        if self.running { self.effect.lamps() } else { [0.0; 2] }
    }
    /// For a new start, as a new one: the next sound has the effect from its first sample.
    pub fn clear(&mut self) {
        self.stop();
        self.effect.renew();
        self.fresh = true;
    }
    fn stop(&mut self) {
        self.effect.off();
        (self.now, self.feed, self.quiet, self.running, self.cut) = ([1.0, 0.0], if self.effect.follows() { 1.0 } else { 0.0 }, 0, false, false);
    }
    /// Ends the tail as switching it off does, for a panic button. If it is on it then starts afresh.
    pub fn cut(&mut self) {
        self.cut = self.running;
    }

    /// `values` has the knobs' values, even when it is off.
    pub fn process(&mut self, on: bool, values: &[f32], left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(RUN).zip(right.chunks_mut(RUN)) {
            self.run(on, values, l, r);
        }
    }

    fn run(&mut self, switch: bool, knobs: &[f32], left: &mut [f32], right: &mut [f32]) {
        if switch || !self.running { self.values[..self.knobs].copy_from_slice(&knobs[..self.knobs]) }
        let on = switch && !self.cut;
        let values = &self.values[..self.knobs];
        let goal = if on { self.effect.levels(values) } else { [1.0, 0.0] };
        if std::mem::take(&mut self.fresh) && on { (self.now, self.feed) = (goal, 1.0) }
        if !on && self.now[1] == 0.0 && self.now[0] == 1.0 {
            // it may have been on, with a mix of 0
            if self.running { self.stop() }
            self.effect.pass(&self.values[..self.knobs], left, right);
            return;
        }
        for x in [&mut *left, &mut *right] { door::let_in(x) }
        // it goes to rest and wakes at a sample of the sound, not at the edge of a block: an effect would else start at another place in blocks of another size
        let mut from = 0;
        while from < left.len() {
            let gap = ((self.effect.gap_s(&self.values[..self.knobs]) + 0.05) * self.sr) as usize;
            let (l, r) = (&mut left[from..], &mut right[from..]);
            if self.quiet > gap {
                let silent = l.iter().zip(&*r).position(|(l, r)| l.abs().max(r.abs()) >= HUSH).unwrap_or(l.len());
                if silent > 0 {
                    // resting: nothing to fade either
                    (self.now, self.feed) = (goal, 1.0);
                    self.running = false;
                    if !on {
                        self.stop();
                        return self.run(switch, knobs, &mut left[from..], &mut right[from..]);
                    }
                    self.effect.rest(&self.values[..self.knobs], silent);
                    from += silent;
                    continue;
                }
                self.quiet = 0;
            }
            // no farther than to where it may rest
            let mut n = l.len().min(gap + 1 - self.quiet);
            if self.effect.gap_moves() {
                let least = (0.05 * self.sr) as usize;
                n = if self.quiet > least { 1 } else { n.min(least + 1 - self.quiet) };
            }
            // nor than to where it has faded out, so that it stops at that sample
            if !on { n = self.fades_in(goal, n) }
            self.play(on, goal, &mut l[..n], &mut r[..n]);
            from += n;
            // what is left of the block goes past, or to one that starts afresh
            if !self.running { return if from < left.len() { self.run(switch, knobs, &mut left[from..], &mut right[from..]) } }
        }
    }

    /// After how many samples, `most` at most, the mix is where it is going.
    fn fades_in(&self, goal: [f32; 2], most: usize) -> usize {
        let mut now = self.now;
        (1..most).find(|_| {
            for (now, goal) in now.iter_mut().zip(goal) { *now += (goal - *now) * self.k }
            now.iter().zip(goal).all(|(now, goal)| (now - goal).abs() < THERE)
        }).unwrap_or(most)
    }

    /// The effect itself, and how much of it is heard.
    fn play(&mut self, on: bool, goal: [f32; 2], left: &mut [f32], right: &mut [f32]) {
        let values = &self.values[..self.knobs];
        if !std::mem::replace(&mut self.running, true) { self.effect.wake() }
        let n = left.len();
        let (mut l, mut r) = ([0.0; RUN], [0.0; RUN]);
        for i in 0..n {
            self.feed += (1.0 - self.feed) * self.k;
            (l[i], r[i]) = (left[i] * self.feed, right[i] * self.feed);
        }
        self.effect.run(values, &mut l[..n], &mut r[..n]);
        if !door::is_sound(&l[..n], &r[..n]) {
            self.effect.clear();
            (l, r) = ([0.0; RUN], [0.0; RUN]);
        }
        let sounds = |i: &usize| [left[*i], right[*i], l[*i], r[*i]].iter().any(|x| x.abs() >= HUSH);
        self.quiet = (0..n).rev().find(sounds).map_or(self.quiet.saturating_add(n), |i| n - 1 - i);
        for i in 0..n {
            for (now, goal) in self.now.iter_mut().zip(goal) {
                *now += (goal - *now) * self.k;
            }
            left[i] = self.now[0] * left[i] + self.now[1] * l[i];
            right[i] = self.now[0] * right[i] + self.now[1] * r[i];
        }
        for (now, goal) in self.now.iter_mut().zip(goal) {
            if (*now - goal).abs() < THERE { *now = goal }
        }
        if !on && self.now == goal { self.stop() }
    }
}

/// A delay line that can be emptied without touching its memory.
pub(crate) struct Line {
    held: Box<[f32]>,
    at: usize,
    /// How many of the latest samples count; older ones read as silence.
    filled: usize,
}
impl Line {
    /// Room for delays up to `longest` samples.
    pub(crate) fn new(longest: usize) -> Self {
        Self { held: vec![0.0; (longest + 2).next_power_of_two()].into(), at: 0, filled: 0 }
    }
    #[inline]
    pub(crate) fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (self.held.len() - 1);
        self.held[self.at] = x;
        self.filled = (self.filled + 1).min(self.held.len());
    }
    /// What was pushed `delay` pushes before the next one: 1 is the latest.
    #[inline]
    pub(crate) fn read(&self, delay: usize) -> f32 {
        if delay > self.filled { return 0.0 }
        self.held[(self.at + self.held.len() + 1 - delay) & (self.held.len() - 1)]
    }
    #[inline]
    fn read_between(&self, delay: f32) -> f32 {
        let whole = delay as usize;
        let (a, b) = (self.read(whole), self.read(whole + 1));
        a + (b - a) * (delay - whole as f32)
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.filled == 0
    }
    pub(crate) fn clear(&mut self) {
        self.filled = 0;
    }
}

/// `Effect::gap_s` of a circuit whose last knob is how loud it is. Turned down, nothing says whether what came before that knob has died away, and the next note would begin with what is left of the last
/// one: then it goes on for its whole tail.
fn unheard_s(volume: f32, tail_s: f32) -> f32 {
    if volume < 0.05 { tail_s } else { 0.0 }
}

/// Smoothing per sample for a corner in Hz.
fn pole(hz: f32, sr: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / sr).exp()
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod rest_tests;
