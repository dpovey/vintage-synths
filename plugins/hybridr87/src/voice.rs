//! The sound: 32 partials, two to a voice, in one tone of sixteen voices or two of eight.
//!
//! Panel values stay in the original's numbers until `Law` turns them into seconds, hertz and levels. The end points of those scales are from
//! its service notes; how the values between are spread is ours, and so are the effects' details. The findings say which is which.

use crate::values::{self, Pa, Patch, Pt, To};
use synth_dsp::hybrid::eight::{Eight, Motion};
use synth_dsp::hybrid::equal::{Bands, Equal};
use synth_dsp::hybrid::rooms::Rooms;
use synth_dsp::hybrid::sounds::{self, CYCLE, Play, Sound};
use synth_dsp::hybrid::stages::Stages;
use synth_dsp::hybrid::wave::Shape;
use synth_dsp::notes::{Allocator, NoteStack};
use synth_dsp::oversample::Decimate2;
use synth_dsp::resample::Resample;
use synth_dsp::{Noise, Smooth};
use synth_plugin::{Engine, Expression};

pub const VOICES: usize = 16;
/// The original's sample rate: its crystal, 32.768 MHz, divided by 1024.
pub const CHIP: f32 = 32000.0;
/// A partial at full level, of the original's 16 bits: sixteen of them in step reach the end, four keys of a patch with
/// all its partials, or six partials that touch has made 8 dB louder. How much room the original leaves is not known.
const FULL: f32 = 2048.0;
const WORD: f32 = 32768.0;
/// How often levels, pitch and modulation are worked out; in between they move in straight lines.
const TICKS: f32 = 1000.0;
/// Middle C, where keyfollow turns.
const MIDDLE: f32 = 60.0;

/// What the panel's numbers mean.
mod law {
    /// 4 ms to 80 s.
    pub fn seconds(v: f32) -> f32 { if v < 0.5 { 0.001 } else { 0.004 * 20000f32.powf(v / 100.0) } }
    /// The pitch envelope's: 9 ms to 9 s for 0 to 50.
    pub fn pitch_seconds(v: f32) -> f32 { if v < 0.5 { 0.001 } else { 0.009 * 1000f32.powf(v / 50.0) } }
    /// Twice as fast every ten steps. This and the three below: measured on a D-550 (F-463).
    pub fn lfo_hz(v: f32) -> f32 { 0.02385 * (v / 10.0).exp2() }
    /// Until an LFO is first heard, in seconds; it comes in over half as long again.
    pub fn delay(v: f32) -> f32 { if v < 0.5 { 0.0 } else { 0.55 * ((v - 50.0) / 13.0).exp2() } }
    /// How far an LFO bends the pitch to either side, in semitones, for `yet` 0..1 of its depth: in steps of 9 cents, and up to 5 not at all.
    pub fn vibrato(v: f32, yet: f32) -> f32 { 0.0875 * (68.5 * (v / 100.0).powf(1.5) * yet).floor() }
    /// How far down an LFO takes the level, in decibels.
    pub fn sway(v: f32) -> f32 { 0.185 * v }
    pub fn glide(v: f32) -> f32 { if v < 0.5 { 0.0 } else { 0.01 * 500f32.powf(v / 100.0) } }
    pub fn chase(v: f32) -> f32 { 0.01 * 200f32.powf(v / 100.0) }
    /// 100 is 1, 50 is 18 dB below.
    pub fn level(v: f32) -> f32 { (v / 100.0).max(0.0).powi(3) }
    /// The gains of partials 1 and 2 for their balance: both in full at 50, the first alone at 0 (F-465).
    pub fn partials(v: f32) -> [f32; 2] { [(100.0 - v) / v.max(1e-3), v / (100.0 - v).max(1e-3)].map(|x| x.min(1.0).powf(1.15)) }
    /// What touch does to a level, in decibels, at a setting of -50 to 50: nothing at a strength of 100, more over it and less under it (F-465).
    /// Under 0, which wasn't measured, it goes the other way, and adds no more than it does over 0.
    pub fn touch(v: f32, velocity: f32) -> f32 { (0.72 * v * (velocity - 0.78)).min(0.72 * 0.22 * v.abs()) }
    /// How far over a partial's own pitch its cutoff lies on middle C: at it for 38, and eight steps are an octave. Fitted, like the rest of the
    /// filter here, to eight patches of a D-550 (F-461).
    pub fn over(v: f32) -> f32 { ((v - 38.0) / 8.0).exp2() }
    /// How far its envelope opens the filter, in steps of the cutoff and up to six octaves. `touch`: its setting; it works both ways from a
    /// middling strength. `follow`: how much more it is on this key.
    pub fn sweep(v: f32, touch: f32, velocity: f32, follow: f32) -> f32 { (0.36 * v * (1.0 + touch / 100.0 * (velocity - 0.5)) * follow).min(48.0) }
    /// The filter's envelope takes this much of the time that the level's does.
    pub const CUT_TIME: f32 = 0.65;
    /// The high part of a pulse, from an even one at 0: straight on to 56, and slowly from there. Measured up to 40, and by one patch at two
    /// strengths beyond it (F-594); 98.5 % at 100 is where that leads.
    pub fn duty(width: f32) -> f32 { let w = width.clamp(0.0, 100.0); 0.5 + 0.008 * w.min(56.0) + 0.00083 * (w - 56.0).max(0.0) }
    /// Under this height, 54 dB down, dB no longer lead anywhere: from there it is a cube again, down to nothing.
    const LOW: f32 = 0.1;
    /// Where a level of 0 to 1 lies on the way from nothing to full. The level envelope moves along this, so evenly in dB: a tenth is 6 dB.
    pub fn height(level: f32) -> f32 {
        let low = 10f32.powf(LOW - 1.0);
        if level > low { 1.0 + level.log10() } else { level.max(0.0) * LOW / low }
    }
    /// The gain at a height: the cube of the level that lies there.
    pub fn gain(height: f32) -> f32 {
        let level = |height: f32| 10f32.powf(height - 1.0);
        (if height > LOW { level(height) } else { height * level(LOW) / LOW }).powi(3)
    }
    /// How long the level envelope takes from one height to another at a set time: falls all of it, rises 0.6 of it, or as little as
    /// 0.3 from silence, as measured on a D-550. A move of under 3 dB takes less.
    pub fn stage(time: f32, from: f32, to: f32) -> f32 {
        let share = if to > from { 0.3 + 0.3 * (from / 0.4).min(1.0) } else { 1.0 };
        time * share * ((to - from).abs() / 0.05).min(1.0)
    }
    /// Times shrink up the keys by a quarter octave of time for each octave and step.
    pub fn follow(steps: f32, octaves: f32) -> f32 { (-0.25 * steps * octaves).exp2() }
}

/// A low-frequency oscillator's place in its cycle, and the random level it has now.
#[derive(Clone, Copy, Default)]
struct Slow { phase: f32, random: f32 }
impl Slow {
    fn step(&mut self, by: f32, noise: &mut Noise) {
        self.phase += by;
        if self.phase >= 1.0 { self.phase -= self.phase.floor(); self.random = noise.next() }
    }
    fn at(&self, wave: f32) -> f32 {
        match wave as u8 {
            // from its lowest point
            0 => 1.0 - 4.0 * (self.phase - 0.5).abs(),
            1 => 1.0 - 2.0 * self.phase,
            2 => if self.phase < 0.5 { 1.0 } else { -1.0 },
            _ => self.random,
        }
    }
}

#[derive(Clone, Copy)]
struct Partial {
    cut: Stages<5>,
    amp: Stages<5>,
    phase: f32,
    /// Cycles for each sample, and what is added to them for each.
    step: f32,
    step_by: f32,
    shape: Shape,
    shape_by: Shape,
    level: f32,
    level_by: f32,
    play: Play,
    done: bool,
}
impl Default for Partial {
    fn default() -> Self {
        let still = Shape::new(1000.0, 100.0, 1000.0, 0.5, 0.0);
        Self {
            cut: Stages::new(0.0), amp: Stages::new(0.0), phase: 0.0, step: 0.0, step_by: 0.0, shape: still, shape_by: still.toward(&still, 1.0),
            level: 0.0, level_by: 0.0, play: Play::default(), done: true,
        }
    }
}

/// The note that a voice takes up once the one before has faded.
#[derive(Clone, Copy)]
struct Next {
    tone: usize,
    note: u8,
    velocity: f32,
    /// The key that it glides from.
    from: Option<f32>,
}
#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    /// Begun, but not yet through its first tick.
    fresh: bool,
    released: bool,
    tone: usize,
    note: u8,
    velocity: f32,
    /// The key it plays, which glides to `note`, and semitones for each second.
    key: f32,
    slide: f32,
    /// Since the key went down, in seconds.
    age: f32,
    lfo: Slow,
    pitch: Stages<4>,
    parts: [Partial; 2],
    /// Pressed harder on its own, 0..1.
    press: f32,
    /// A note that waits for the one before to fade: the note, its velocity, and the key to glide from.
    next: Option<Next>,
}
impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false, fresh: false, released: true, tone: 0, note: 0xff, velocity: 0.0, key: MIDDLE, slide: 0.0, age: 0.0, lfo: Slow::default(), pitch: Stages::new(0.0),
            parts: Default::default(), press: 0.0, next: None,
        }
    }
}

/// What the hands do besides notes.
#[derive(Clone, Copy, Default)]
struct Hands { bend: f32, lever: f32, touch: f32 }

/// What a tone's voices share for one tick.
struct Shared<'a> {
    parts: [&'a [f32; values::PARTIALS]; 2],
    tone: &'a [f32; values::TONES],
    /// Whole semitones and parts of one.
    shift: f32,
    bend: f32,
    lfos: [Slow; 3],
    hands: Hands,
    /// Samples a second, and seconds to a tick.
    rate: f32,
    dt: f32,
    /// Samples to a tick.
    n: f32,
}
impl Shared<'_> {
    fn tone(&self, i: To) -> f32 { self.tone[i as usize] }
}

/// The kind of each partial, and whether the second is heard through a ring modulator: 1 to 7.
const STRUCTURES: [([bool; 2], bool); values::STRUCTURES] = [
    // (partials that play a sound rather than a wave, ring)
    ([false, false], false), ([false, false], true), ([true, false], false), ([true, false], true), ([false, true], true), ([true, true], false), ([true, true], true),
];
pub fn structure(v: f32) -> ([bool; 2], bool) {
    STRUCTURES[(v as usize).clamp(1, values::STRUCTURES) - 1]
}

/// Decibels, or steps of the cutoff, for how far a key lies beyond the bias point: octaves on the side that the point's value names.
fn beyond(point: f32, key: f32) -> f32 {
    let at = 33.0 + point % 64.0;
    (if point < 64.0 { at - key } else { key - at }).max(0.0) / 12.0
}

impl Voice {
    fn start(&mut self, Next { tone, note, velocity, from }: Next, s: &Patch) {
        let kept = self.lfo;
        *self = Self { active: true, fresh: true, released: false, tone, note, velocity, key: from.unwrap_or(note as f32), lfo: Slow { phase: 0.0, random: -kept.random }, ..Self::default() };
        self.glide(s);
        self.pitch.start(Some(s.tone(tone, To::pl0) / 50.0));
        for p in &mut self.parts {
            p.done = false;
            p.cut.start(Some(0.0));
            p.amp.start(Some(0.0));
        }
    }
    /// Sets off from the key it is at towards `note`.
    fn glide(&mut self, s: &Patch) {
        let way = self.note as f32 - self.key;
        self.slide = if way == 0.0 { 0.0 } else { way / law::glide(s.own(Pt::porta_time)).max(1e-3) };
    }
    /// Nothing holds it any more, neither its note nor one that waits.
    fn drop_key(&mut self) {
        // one with a note waiting may be marked as released while its own note is still held
        if self.active && (!self.released || self.next.is_some()) { self.release() }
        self.next = None;
    }
    fn release(&mut self) {
        self.released = true;
        self.pitch.release();
        for p in &mut self.parts { p.cut.release(); p.amp.release() }
    }

    /// Works out where everything has to be a tick from now.
    fn tick(&mut self, s: &Shared) {
        let dt = s.dt;
        let left = self.note as f32 - self.key;
        let by = self.slide * dt;
        self.key = if by.abs() >= left.abs() || by == 0.0 { self.note as f32 } else { self.key + by };
        self.age += dt;
        let octaves = (self.key - MIDDLE) / 12.0;
        let touch = s.hands.touch.max(self.press);

        // the LFOs come in by and by after their delays
        let in_yet = |delay: f32| {
            let wait = law::delay(delay);
            if wait == 0.0 { 1.0 } else { ((self.age - wait) / (0.5 * wait)).clamp(0.0, 1.0) }
        };
        let first = if s.tone(To::l1_sync) as u8 == 2 { self.lfo } else { s.lfos[0] };
        let raw = first.at(s.tone(To::l1_wave));
        let lfos = [
            raw * in_yet(s.tone(To::l1_delay)),
            s.lfos[1].at(s.tone(To::l2_wave)) * in_yet(s.tone(To::l2_delay)),
            s.lfos[2].at(s.tone(To::l3_wave)) * in_yet(s.tone(To::l3_delay)),
        ];
        let chosen = |v: f32| { let v = v as usize; lfos[(v / 2).min(2)] * if v % 2 == 0 { 1.0 } else { -1.0 } };

        // semitones; the depths are squared, so that slight vibrato can be set
        let depth = |v: f32| 6.0 * (v / 100.0) * (v / 100.0);
        let by_hand = raw * (depth(s.tone(To::vib_lever)) * s.hands.lever + depth(s.tone(To::vib_touch)) * touch);
        let by_self = raw * law::vibrato(s.tone(To::vib_lfo), in_yet(s.tone(To::l1_delay)));
        let time = law::follow(s.tone(To::pe_follow), octaves);
        let times = [To::pt1, To::pt2, To::pt3, To::pt4].map(|i| law::pitch_seconds(s.tone(i)) * time);
        let levels = [To::pl1, To::pl2, To::psus, To::pend].map(|i| s.tone(i) / 50.0);
        let reach = match s.tone(To::pe_vel) as u8 { 0 => 12.0, 1 => 18.0 * self.velocity, _ => 24.0 * self.velocity };
        let env = self.pitch.next(dt, &times, &levels) * reach;

        let (sampled, ring) = structure(s.tone(To::structure));
        for n in 0..2 {
            let (p, v) = (&mut self.parts[n], s.parts[n]);
            // through the ring modulator the second partial is moved the way the first one is
            let moved = s.parts[if ring { 0 } else { n }];
            let get = |i: Pa| v[i as usize];
            let on = get(Pa::on) > 0.5;

            let follow = values::follow(get(Pa::follow));
            let vibrato = match get(Pa::lfo_mode) as u8 { 0 => 0.0, 1 => by_self + by_hand, 2 => -by_self - by_hand, _ => by_hand };
            let env = match get(Pa::env_mode) as u8 { 0 => 0.0, 1 => env, _ => -env };
            let bend = match get(Pa::bend_mode) as u8 { 0 => 0.0, 1 => s.bend * follow, _ => s.bend };
            let pitch = 24.0 + get(Pa::coarse) + get(Pa::fine) / 100.0 + (self.key - MIDDLE) * follow + s.shift + vibrato + env + bend;
            let hz = (440.0 * ((pitch - 69.0) / 12.0).exp2()).min(0.45 * s.rate);
            let step = hz / s.rate;

            let times = [Pa::at1, Pa::at2, Pa::at3, Pa::at4, Pa::at5].map(|i| law::seconds(get(i)));
            let time = law::follow(get(Pa::amp_time_follow), octaves);
            let mut times = times.map(|t| t * time);
            times[0] *= (-self.velocity * get(Pa::amp_vel_time)).exp2();
            let levels = [get(Pa::al1) / 100.0, get(Pa::al2) / 100.0, get(Pa::al3) / 100.0, get(Pa::asus) / 100.0, get(Pa::aend)].map(law::height);
            let shape = law::gain(p.amp.next_by(dt, &times, &levels, law::stage));
            let mut db = law::touch(get(Pa::vel), self.velocity) + 1.5 * get(Pa::amp_bias) * beyond(get(Pa::amp_bias_at), self.key);
            let mut level = law::level(get(Pa::level)) * shape;
            if !sampled[n] {
                let m = |i: Pa| moved[i as usize];
                db += 2.0 * m(Pa::amp_touch) * touch;
                // what bends the pitch up takes the level down
                db -= law::sway(m(Pa::amp_lfo)) * (0.5 + 0.5 * chosen(m(Pa::amp_sel)));

                let time = law::CUT_TIME * law::follow(get(Pa::cut_time_follow), octaves);
                let times = [Pa::ft1, Pa::ft2, Pa::ft3, Pa::ft4, Pa::ft5].map(|i| law::seconds(get(i)) * time);
                let levels = [get(Pa::fl1) / 100.0, get(Pa::fl2) / 100.0, get(Pa::fl3) / 100.0, get(Pa::fsus) / 100.0, get(Pa::fend)];
                let env = p.cut.next(dt, &times, &levels);
                let deep = law::sweep(get(Pa::cut_env), get(Pa::cut_vel), self.velocity, (0.25 * get(Pa::cut_env_follow) * octaves).exp2().min(4.0));
                let steps = get(Pa::cutoff) + 8.0 * values::follow(get(Pa::cut_follow)) * octaves + deep * env
                    + 8.0 / 7.0 * get(Pa::cut_bias) * beyond(get(Pa::cut_bias_at), self.key)
                    + 0.24 * m(Pa::cut_lfo) * chosen(m(Pa::cut_sel)) + 4.0 * m(Pa::cut_touch) * touch;
                let width = get(Pa::width) + 100.0 / 7.0 * get(Pa::width_vel) * (self.velocity - 0.5)
                    + 0.5 * m(Pa::width_lfo) * chosen(m(Pa::width_sel)) + 100.0 / 7.0 * m(Pa::width_touch) * touch;
                // counted from the pitch that the partial has on middle C, before anything bends it
                let own = 440.0 * ((24.0 + get(Pa::coarse) + s.shift - 69.0) / 12.0).exp2();
                let shape = Shape::new(own * law::over(steps), hz, (0.4375 * s.rate).min(16000.0), law::duty(width), get(Pa::resonance) / 30.0);
                if self.fresh { p.shape = shape }
                p.shape_by = p.shape.toward(&shape, s.n);
            }
            level *= 10f32.powf(db.min(12.0) / 20.0);
            if !on { level = 0.0 }
            if self.next.is_some() { level = 0.0 }
            if self.fresh {
                p.step = step;
                // a sound begins at nothing by itself, and its first moments matter; a wave has to be faded in
                p.level = if sampled[n] { level } else { 0.0 };
            }
            p.step_by = (step - p.step) / s.n;
            p.level_by = (level - p.level) / s.n;
            let over = sampled[n] && sounds::all()[(get(Pa::sound) as usize).min(99)].over(&p.play);
            p.done = over || (!on || p.amp.done() && get(Pa::aend) < 0.5) && p.level < 1e-5;
        }
        self.fresh = false;
        if self.parts.iter().all(|p| p.done) && self.next.is_none() { self.active = false }
    }
    /// A partial that has ended moves no more, whatever level it had then.
    fn level_is_down(&self) -> bool {
        self.parts.iter().all(|p| p.done || p.level < 1e-6)
    }

    /// One sample of both partials joined, -1..1 for each at full level.
    #[inline]
    fn sample(&mut self, mix: &Mix, clean: bool) -> f32 {
        let mut out = [0.0; 2];
        for ((p, y), sound) in self.parts.iter_mut().zip(&mut out).zip(mix.sounds) {
            if p.done { continue }
            let raw = match sound {
                Some(s) => {
                    let rate = p.step * CYCLE as f32;
                    s.next(&mut p.play, rate, if clean { Sound::level_for(rate) } else { 0 }, clean)
                }
                None => {
                    let y = p.shape.at(p.phase, mix.saw[0]);
                    p.shape.step(&p.shape_by);
                    p.phase += p.step;
                    if p.phase >= 1.0 { p.phase -= 1.0 }
                    y
                }
            };
            *y = raw * p.level;
            p.level += p.level_by;
            p.step += p.step_by;
        }
        let [a, b] = out;
        let b = if mix.ring { a * b * RING } else { b };
        if clean { a * mix.gains[0] + b * mix.gains[1] } else {
            // each partial leaves its generator as a whole number of 16 bits
            let whole = |x: f32| (x * FULL).round();
            (whole(a) * mix.gains[0]).round() + (whole(b) * mix.gains[1]).round()
        }
    }
}
/// The product of two partials at full level is 12 dB below either: fitted to two patches of a D-550 (F-461).
const RING: f32 = 0.35;

/// How a tone joins its partials.
#[derive(Clone, Copy)]
struct Mix {
    sounds: [Option<&'static Sound>; 2],
    saw: [bool; 2],
    ring: bool,
    gains: [f32; 2],
}
impl Mix {
    fn new(p: &Patch, tone: usize) -> Self {
        let (sampled, ring) = structure(p.tone(tone, To::structure));
        let of = |n: usize, i: Pa| p.parts[2 * tone + n][i as usize];
        Self {
            sounds: [0, 1].map(|n| sampled[n].then(|| &sounds::all()[(of(n, Pa::sound) as usize).min(99)])),
            saw: [0, 1].map(|n| of(n, Pa::wave) > 0.5),
            ring,
            gains: law::partials(p.tone(tone, To::part_bal)),
        }
    }
}

/// A tone's way to the output: equaliser and chorus, and what both share: the reverb.
struct Effects {
    equal: [Equal; 2],
    chorus: [Eight; 2],
    rooms: Rooms,
    levels: Smooth<5>,
}
struct Settings {
    bands: [Bands; 2],
    motion: [Motion; 2],
    /// Upper, lower, dry, wet, all.
    levels: [f32; 5],
    room: usize,
    mode: u8,
}
impl Settings {
    fn new(p: &Patch) -> Self {
        let both = [0, 1];
        let half = |v: f32| (v / 50.0).min(1.0);
        let (tones, room) = (p.own(Pt::balance), p.own(Pt::room_bal));
        let (upper, lower) = if two_tones(p.own(Pt::key_mode) as u8) { (half(tones), half(100.0 - tones)) } else { (1.0, 0.0) };
        Self {
            bands: both.map(|n| Bands {
                low_hz: values::low_hz(p.tone(n, To::lo_hz)), low_db: p.tone(n, To::lo_db),
                high_hz: values::high_hz(p.tone(n, To::hi_hz)), high_db: p.tone(n, To::hi_db), q: values::q(p.tone(n, To::hi_q)),
            }),
            motion: both.map(|n| Motion {
                kind: p.tone(n, To::ch_type) as usize, rate: p.tone(n, To::ch_rate), depth: p.tone(n, To::ch_depth),
                balance: p.tone(n, To::ch_bal) / 100.0, lower: n == 1,
            }),
            levels: [upper, lower, half(100.0 - room), half(room).powf(1.5), law::level(p.own(Pt::total)) * 1.95],
            room: p.own(Pt::room) as usize,
            mode: p.own(Pt::out_mode) as u8,
        }
    }
}
impl Effects {
    fn new(rate: f32) -> Self {
        Self { equal: [0, 1].map(|_| Equal::new(rate)), chorus: [0, 1].map(|_| Eight::new(rate)), rooms: Rooms::new(rate), levels: Smooth::new(rate) }
    }
    fn clear(&mut self) {
        self.equal.iter_mut().for_each(Equal::clear);
        self.chorus.iter_mut().for_each(Eight::clear);
        self.rooms.clear();
    }
    /// As a new one, without taking memory. `rate`: what it was made for.
    fn renew(&mut self, rate: f32) {
        self.equal = [0, 1].map(|_| Equal::new(rate));
        self.chorus.iter_mut().for_each(Eight::renew);
        self.rooms.choose(0);
        self.rooms.clear();
        self.levels = Smooth::new(rate);
    }
    fn set(&mut self, s: &Settings) {
        for (e, b) in self.equal.iter_mut().zip(&s.bands) { e.set(b) }
        self.rooms.choose(s.room);
    }
    #[inline]
    fn next(&mut self, tones: [f32; 2], s: &Settings) -> [f32; 2] {
        let [upper, lower, dry, wet, total] = self.levels.next(&s.levels);
        let mut sides = [0.0; 2];
        let mut into = [0.0; 2];
        for (n, gain) in [upper, lower].into_iter().enumerate() {
            let x = self.equal[n].next(tones[n]);
            let y = self.chorus[n].next(&s.motion[n], x).map(|y| y * gain);
            let mono = 0.5 * (y[0] + y[1]);
            // 1: both together; else the lower tone at the left, the upper at the right, as recorded, and one of them or both in the room
            if s.mode == 0 { for i in 0..2 { sides[i] += y[i]; into[i] += y[i] } } else {
                sides[1 - n] += mono;
                if s.mode == 1 { into[0] += mono; into[1] += mono } else if s.mode as usize == 2 + n { into[1 - n] += mono }
            }
        }
        let room = self.rooms.next(into);
        let kept = |i: usize| if s.mode < 2 || s.mode as usize == 3 - i { wet * room[i] } else { 0.0 };
        [0, 1].map(|i| (dry * sides[i] + kept(i)) * total)
    }
}

/// A tone's keys: which voices are its own, and who gets the next.
struct Keys {
    alloc: Allocator,
    stack: NoteStack,
    solo: bool,
    /// Its first voice, and how many it has: none if it is not heard.
    base: usize,
    count: usize,
    /// Where the next glide starts.
    last: Option<f32>,
    /// The keys that are down, for the LFOs that start again after a rest.
    down: u128,
    lfos: [Slow; 3],
}
impl Keys {
    fn new(base: usize, count: usize, solo: bool) -> Self {
        Self { alloc: Allocator::new(count), stack: NoteStack::default(), solo, base, count, last: None, down: 0, lfos: Default::default() }
    }
}
/// How the voices are shared, for a key mode.
fn shares(mode: u8) -> [(usize, usize, bool); 2] {
    match mode {
        0 => [(0, 16, false), (16, 0, false)],
        3 => [(0, 1, true), (16, 0, false)],
        _ => [(0, if matches!(mode, 4 | 5) { 1 } else { 8 }, matches!(mode, 4 | 5)), (8, if matches!(mode, 4 | 6) { 1 } else { 8 }, matches!(mode, 4 | 6))],
    }
}
fn two_tones(mode: u8) -> bool { !matches!(mode, 0 | 3) }
fn splits(mode: u8) -> bool { matches!(mode, 2 | 5 | 6) }

/// A note that chases another: in so many seconds.
#[derive(Clone, Copy)]
struct Due {
    left: f32,
    key: u8,
    velocity: f32,
    tone: usize,
    /// 1 for the first after the key.
    turn: u32,
    /// It began before, and ends then.
    ends: bool,
    /// The key was let go this long after it went down.
    held: Option<f32>,
    since: f32,
}
const QUEUE: usize = 48;

pub struct Hybrid {
    voices: [Voice; VOICES],
    keys: [Keys; 2],
    mixes: [Mix; 2],
    /// The patch the parts were set to.
    made: Option<Patch>,
    set: Settings,
    due: [Option<Due>; QUEUE],
    /// The keys it has struck since the panel last asked.
    fresh_keys: u128,
    hands: Hands,
    pedal: bool,
    porta_pedal: bool,
    noise: Noise,
    /// Samples until the next tick, and in one.
    until: u32,
    length: u32,
    sample_rate: f32,
    chip: Effects,
    pure: Effects,
    resample: [Resample; 2],
    decimate: [Decimate2; 2],
    /// Holds the clean sound back until the original's would come.
    late: Vec<[f32; 2]>,
    late_at: usize,
    volume: Smooth<1>,
    offset: [f32; 2],
    coupling: f32,
    tail: f32,
}
/// The highest corner of the output's coupling, in Hz.
const COUPLING: f32 = 5.0;
const OUTPUT: f32 = 2.5;

impl Hybrid {
    /// Brings everything that follows the panel up to date.
    fn prepare(&mut self, p: &Patch) {
        if self.made.as_ref() == Some(p) { return }
        let was = self.made.replace(*p);
        let clean = p.own(Pt::quality) > 0.5;
        if was.is_none_or(|w| w.own(Pt::key_mode) != p.own(Pt::key_mode)) {
            // the keys that are down belong to no tone any more
            self.voices.iter_mut().for_each(Voice::drop_key);
            self.keys = shares(p.own(Pt::key_mode) as u8).map(|(base, count, solo)| Keys::new(base, count, solo));
            self.due = [None; QUEUE];
        }
        if was.is_none_or(|w| w.own(Pt::split) != p.own(Pt::split)) && splits(p.own(Pt::key_mode) as u8) && was.is_some() { self.let_go() }
        self.set_pedals(p);
        if was.is_none_or(|w| w.own(Pt::quality) != p.own(Pt::quality)) {
            self.resample.iter_mut().for_each(Resample::reset);
            self.decimate.iter_mut().for_each(Decimate2::reset);
            self.late.fill([0.0; 2]);
            if clean { self.pure.clear() } else { self.chip.clear() }
            self.length = (self.rate(clean) / TICKS).round() as u32;
            // the waves' steps belong to the other rate
            for v in &mut self.voices { v.active = false; v.next = None }
            self.until = 0;
        }
        if was.is_none_or(|w| w.own(Pt::chase) != p.own(Pt::chase)) {
            // an answer that sounds has no key to end it
            for d in std::mem::replace(&mut self.due, [None; QUEUE]).into_iter().flatten() { if d.ends { self.tone_off(p, d.tone, d.key) } }
        }
        self.mixes = [0, 1].map(|n| Mix::new(p, n));
        self.set = Settings::new(p);
        if clean { self.pure.set(&self.set) } else { self.chip.set(&self.set) }
    }
    fn rate(&self, clean: bool) -> f32 {
        if clean { 2.0 * self.sample_rate } else { CHIP }
    }
    fn let_go(&mut self) {
        for k in &mut self.keys { k.alloc.clear(); k.stack.clear(); k.down = 0 }
        self.voices.iter_mut().for_each(Voice::drop_key);
        self.due = [None; QUEUE];
    }
    /// Whether a pedal's or portamento's mode includes a tone. A single tone always hears them.
    fn hears(p: &Patch, i: Pt, tone: usize) -> bool {
        !two_tones(p.own(Pt::key_mode) as u8) || match p.own(i) as u8 { 0 => tone == 0, 1 => tone == 1, _ => true }
    }
    fn set_pedals(&mut self, p: &Patch) {
        for t in 0..2 {
            let on = self.pedal && Self::hears(p, Pt::hold_mode, t);
            let gone = self.keys[t].alloc.pedal(on);
            self.free(t, gone);
            let was = self.keys[t].stack.current();
            self.keys[t].stack.pedal(on);
            if self.keys[t].solo && self.keys[t].stack.current() != was { self.solo_goes_on(p, t) }
        }
    }
    fn free(&mut self, tone: usize, gone: u32) {
        for i in 0..self.keys[tone].count { if gone >> i & 1 == 1 { self.end(self.keys[tone].base + i) } }
    }
    fn end(&mut self, v: usize) {
        let v = &mut self.voices[v];
        // one that waits is let go as soon as it has begun
        v.released = true;
        if v.next.is_none() { v.release() }
    }
    fn begin(&mut self, p: &Patch, v: usize, tone: usize, note: u8, velocity: f32) {
        let glides = p.own(Pt::porta) > 0.5 || self.porta_pedal;
        let from = self.keys[tone].last.filter(|_| glides && Self::hears(p, Pt::porta_mode, tone));
        self.keys[tone].last = Some(note as f32);
        let next = Next { tone, note, velocity, from };
        let voice = &mut self.voices[v];
        if voice.active && !voice.level_is_down() {
            voice.next = Some(next);
            voice.released = false;
        } else {
            voice.start(next, p);
        }
        // it begins with the next sample, not the next tick
        self.until = self.until.min(1);
    }

    fn tone_on(&mut self, p: &Patch, tone: usize, note: u8, velocity: f32) {
        let k = &mut self.keys[tone];
        if k.count == 0 { return }
        for (i, sync) in [To::l1_sync, To::l2_sync, To::l3_sync].into_iter().enumerate() {
            if p.tone(tone, sync) as u8 == 1 && k.down == 0 { k.lfos[i] = Slow { phase: 0.0, random: self.noise.next() } }
        }
        k.down |= 1 << note;
        if k.solo {
            k.stack.on(note, velocity);
            let v = k.base;
            self.begin(p, v, tone, note, velocity);
        } else {
            let v = k.base + k.alloc.on(note);
            self.begin(p, v, tone, note, velocity);
        }
    }
    fn tone_off(&mut self, p: &Patch, tone: usize, note: u8) {
        let k = &mut self.keys[tone];
        k.down &= !(1 << note);
        if k.solo {
            let was = k.stack.current();
            k.stack.off(note);
            if k.stack.current() != was { self.solo_goes_on(p, tone) }
        } else {
            let gone = k.alloc.off(note);
            self.free(tone, gone);
        }
    }
    /// The newest key came up: an older one that is still down takes the pitch, without a new attack.
    fn solo_goes_on(&mut self, p: &Patch, tone: usize) {
        let (base, now) = (self.keys[tone].base, self.keys[tone].stack.current());
        let Some(held) = now else {
            if self.keys[tone].count > 0 { self.end(base) }
            return;
        };
        if self.voices[base].note == held.note && self.voices[base].next.is_none() { return }
        let glides = (p.own(Pt::porta) > 0.5 || self.porta_pedal) && Self::hears(p, Pt::porta_mode, tone);
        self.keys[tone].last = Some(held.note as f32);
        let v = &mut self.voices[base];
        if let Some(n) = &mut v.next { n.note = held.note; return }
        v.note = held.note;
        if glides { v.glide(p) } else { v.key = held.note as f32 }
    }

    /// Which tones a key plays at once.
    fn tones(p: &Patch, note: u8) -> [bool; 2] {
        let mode = p.own(Pt::key_mode) as u8;
        let split = 36.0 + p.own(Pt::split);
        if splits(mode) { let upper = note as f32 >= split; [upper, !upper] } else { [true, two_tones(mode)] }
    }
    fn chases(p: &Patch) -> bool {
        p.own(Pt::chase) > 0.5 && matches!(p.own(Pt::key_mode) as u8, 0 | 1)
    }
    /// The tone that sounds at a turn of the chase, or none after the last.
    fn chaser(p: &Patch, turn: u32) -> Option<usize> {
        let lower = two_tones(p.own(Pt::key_mode) as u8) as usize;
        match p.own(Pt::chase_mode) as u8 { 0 => (turn == 1).then_some(lower), 1 => Some(lower), _ => Some(lower * (turn as usize % 2)) }
    }
    fn queue(&mut self, d: Due) {
        if let Some(free) = self.due.iter_mut().find(|d| d.is_none()) { *free = Some(d) }
    }
    /// `dt` seconds on: the notes whose time has come.
    fn chase(&mut self, p: &Patch, dt: f32) {
        for i in 0..QUEUE {
            let Some(d) = &mut self.due[i] else { continue };
            d.left -= dt;
            d.since += dt;
            if d.left > 0.0 { continue }
            let d = *d;
            self.due[i] = None;
            if d.ends { self.tone_off(p, d.tone, d.key); continue }
            self.tone_on(p, d.tone, d.key, d.velocity);
            self.fresh_keys |= 1 << (d.key & 127);
            // a short touch still gets its first answer, just as short
            if let Some(held) = d.held { self.queue(Due { left: held.max(0.03), ends: true, ..d }); continue }
            self.follow(p, d.key, d.velocity, d.turn + 1, d.since);
        }
    }
    fn follow(&mut self, p: &Patch, key: u8, velocity: f32, turn: u32, since: f32) {
        let velocity = velocity * p.own(Pt::chase_level) / 100.0;
        if velocity < 0.03 { return }
        if let Some(tone) = Self::chaser(p, turn) {
            self.queue(Due { left: law::chase(p.own(Pt::chase_time)), key, velocity, tone, turn, ends: false, held: None, since });
        }
    }

    /// Moves everything that isn't sound by a tick.
    fn tick(&mut self, p: &Patch, rate: f32) {
        let dt = self.length as f32 / rate;
        self.chase(p, dt);
        let bend = self.hands.bend * p.own(Pt::bend) + self.hands.touch * p.own(Pt::touch_bend);
        let shared: [Shared; 2] = std::array::from_fn(|t| {
            for (l, i) in self.keys[t].lfos.iter_mut().zip([To::l1_rate, To::l2_rate, To::l3_rate]) { l.step(law::lfo_hz(p.tone(t, i)) * dt, &mut self.noise) }
            let (shift, fine) = if t == 0 { (Pt::u_shift, Pt::u_fine) } else { (Pt::l_shift, Pt::l_fine) };
            Shared {
                parts: [&p.parts[2 * t], &p.parts[2 * t + 1]], tone: &p.tones[t],
                shift: p.own(shift) + (p.own(fine) + p.own(Pt::tune)) / 100.0,
                bend, lfos: self.keys[t].lfos, hands: self.hands, rate, dt, n: self.length as f32,
            }
        });
        for v in &mut self.voices {
            if !v.active { continue }
            if let Some(next) = v.next && v.level_is_down() {
                let gone = v.released;
                v.start(next, p);
                if gone { v.release() }
            }
            v.lfo.step(law::lfo_hz(p.tone(v.tone, To::l1_rate)) * dt, &mut self.noise);
            v.tick(&shared[v.tone]);
        }
        self.until = self.length;
    }

    #[inline]
    fn partials(&mut self, p: &Patch, clean: bool, rate: f32) -> [f32; 2] {
        if self.until == 0 { self.tick(p, rate) }
        self.until -= 1;
        let mut tones = [0.0; 2];
        for v in &mut self.voices { if v.active { tones[v.tone] += v.sample(&self.mixes[v.tone], clean) } }
        tones
    }
    #[inline]
    fn chip_sample(&mut self, p: &Patch) -> [f32; 2] {
        // sums that don't fit in 16 bits are cut off
        let word = |x: f32| x.round().clamp(-WORD, WORD - 1.0);
        let tones = self.partials(p, false, CHIP).map(|x| word(x) / WORD);
        self.chip.next(tones, &self.set).map(|x| word(x * WORD) / WORD)
    }
    #[inline]
    fn pure_sample(&mut self, p: &Patch) -> [f32; 2] {
        let rate = 2.0 * self.sample_rate;
        let (a, b) = (self.partials(p, true, rate), self.partials(p, true, rate));
        let tones = [0, 1].map(|i| self.decimate[i].process(a[i], b[i]) * FULL / WORD);
        self.pure.next(tones, &self.set)
    }
}

impl Engine for Hybrid {
    type Patch = Patch;

    fn new(sample_rate: f32) -> Self {
        // makes the sounds, which takes a moment, before any is due
        let _ = sounds::all();
        let p = Patch::default();
        Self {
            voices: Default::default(),
            keys: [Keys::new(0, 16, false), Keys::new(16, 0, false)],
            mixes: [0, 1].map(|n| Mix::new(&p, n)),
            made: None,
            set: Settings::new(&p),
            due: [None; QUEUE],
            fresh_keys: 0,
            hands: Hands::default(),
            pedal: false,
            porta_pedal: false,
            noise: Noise::new(0x1987),
            until: 0,
            length: 32,
            sample_rate,
            chip: Effects::new(CHIP),
            pure: Effects::new(sample_rate),
            resample: [0, 1].map(|_| Resample::new(CHIP as f64, sample_rate as f64)),
            decimate: Default::default(),
            late: vec![[0.0; 2]; (Resample::DELAY * sample_rate / CHIP - Decimate2::DELAY).round().max(0.0) as usize],
            late_at: 0,
            volume: Smooth::new(sample_rate),
            offset: [0.0; 2],
            coupling: 1.0 - (-std::f32::consts::TAU * COUPLING / sample_rate).exp(),
            tail: 0.0,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.prepare(p);
        let note = note.min(127);
        let velocity = velocity.clamp(1.0 / 127.0, 1.0);
        let chases = Self::chases(p);
        for (t, plays) in Self::tones(p, note).into_iter().enumerate() {
            if plays && !(chases && t == 1) { self.tone_on(p, t, note, velocity) }
        }
        if chases {
            // where the key plays the answering tone itself, the end of an earlier answer would cut it off
            for d in &mut self.due { if d.is_some_and(|d| d.key == note && (!d.ends || d.tone == 0)) { *d = None } }
            self.follow(p, note, velocity, 1, 0.0);
        }
    }

    fn note_off(&mut self, note: u8, p: &Patch) {
        self.prepare(p);
        let note = note.min(127);
        for t in 0..2 { if self.keys[t].count > 0 { self.tone_off(p, t, note) } }
        for d in &mut self.due {
            if let Some(w) = d && w.key == note && !w.ends {
                if w.turn == 1 { w.held = Some(w.since) } else { *d = None }
            }
        }
    }

    fn pedal(&mut self, on: bool, p: &Patch) {
        self.prepare(p);
        self.pedal = on;
        self.set_pedals(p);
    }

    fn bend(&mut self, v: f32) { self.hands.bend = v }
    fn wheel(&mut self, v: f32) { self.hands.lever = v }
    fn express(&mut self, w: Expression, v: f32) {
        match w {
            Expression::Pressure => self.hands.touch = v,
            Expression::Portamento => self.porta_pedal = v >= 0.5,
            _ => {}
        }
    }
    fn press(&mut self, note: u8, pressure: f32) {
        for v in &mut self.voices { if v.active && v.note == note { v.press = pressure } }
    }

    fn all_off(&mut self) {
        self.let_go();
        self.voices = Default::default();
    }
    fn reset(&mut self) {
        // the next patch that comes sets up the rest, as in a new one
        self.made = None;
        self.voices = Default::default();
        (self.keys, self.due) = ([Keys::new(0, 16, false), Keys::new(16, 0, false)], [None; QUEUE]);
        (self.noise, self.until, self.length, self.fresh_keys) = (Noise::new(0x1987), 0, 32, 0);
        self.chip.renew(CHIP);
        self.pure.renew(self.sample_rate);
        self.resample.iter_mut().for_each(Resample::renew);
        self.decimate = Default::default();
        self.late.fill([0.0; 2]);
        self.late_at = 0;
        (self.volume, self.offset, self.tail) = (Smooth::new(self.sample_rate), [0.0; 2], 0.0);
    }

    fn latency(&self, _: &Self::Patch) -> f32 {
        Decimate2::DELAY + self.late.len() as f32
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        self.prepare(p);
        let clean = p.own(Pt::quality) > 0.5;
        let volume = p.own(Pt::volume).clamp(0.0, 1.0).powi(3) * OUTPUT * 1.953;
        for (l, r) in left.iter_mut().zip(&mut *right) {
            let x = if clean {
                let x = self.pure_sample(p);
                if self.late.is_empty() { x } else {
                    self.late_at = (self.late_at + 1) % self.late.len();
                    std::mem::replace(&mut self.late[self.late_at], x)
                }
            } else {
                let [a, b] = &mut self.resample;
                let n = a.wants();
                b.wants();
                for _ in 0..n {
                    let y = self.chip_sample(p);
                    self.resample[0].push(y[0]);
                    self.resample[1].push(y[1]);
                }
                [self.resample[0].read(), self.resample[1].read()]
            };
            let volume = self.volume.next(&[volume])[0];
            for (x, offset) in x.iter().zip(&mut self.offset) { *offset += (x - *offset) * self.coupling }
            (*l, *r) = ((x[0] - self.offset[0]) * volume, (x[1] - self.offset[1]) * volume);
        }
        if self.voices.iter().any(|v| v.active) || self.due.iter().any(Option::is_some) {
            self.tail = 0.1 + if p.own(Pt::room_bal) > 0.0 { if clean { self.pure.rooms.tail_s() } else { self.chip.rooms.tail_s() } } else { 0.0 };
        } else {
            self.tail -= left.len() as f32 / self.sample_rate;
        }
    }

    fn sounding(&self) -> u128 {
        self.voices.iter().filter(|v| v.active && !v.released).fold(0, |k, v| k | 1 << v.next.map_or(v.note, |n| n.note).min(127))
    }
    fn struck(&mut self) -> u128 {
        std::mem::take(&mut self.fresh_keys)
    }
    fn strength(&self, key: u8) -> Option<f32> {
        self.voices.iter().filter(|v| v.active && !v.released).map(|v| v.next.map_or((v.note, v.velocity), |n| (n.note, n.velocity))).find(|v| v.0 == key).map(|v| v.1)
    }
    fn silent(&self) -> bool {
        self.tail <= 0.0 && self.voices.iter().all(|v| !v.active)
    }
}

#[cfg(test)]
mod tests;
