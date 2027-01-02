//! The Wire-Om75 sound: one pitch and one level that two hands play, the players who follow them, and four loudspeakers.

use crate::hands::{Hand, Press, level, travel_s};
use crate::waves::{Mix, Rates, Waves};
use std::f32::consts::{FRAC_PI_4, TAU};
use synth_dsp::around::Pace;
use synth_dsp::notes::NoteStack;
use synth_dsp::oversample::Decimate2;
use synth_dsp::speakers::{Cone, Gong, Palme, SpringSpeaker};
use synth_dsp::{Noise, Smooth, note_hz};
use synth_dsp::unit::{Hz, Secs};
use synth_plugin::{Engine, Expression};

/// The ring's reach, the same as the keyboard's: C1 to B6.
pub const RANGE: (f32, f32) = (24.0, 95.0);
pub const PLAYERS: usize = 8;

/// The mute: 14.3k into 33 nF.
const MUTE_HZ: f32 = 337.0;
/// The breath: the noise of a zener, whose amplifier runs out of speed early.
const BREATH_HZ: (f32, f32) = (72.0, 470.0);
const BREATH: f32 = 2.4;
/// In EASY the softest key is this much quieter than the hardest.
const SOFTEST_DB: f32 = -34.0;
/// Below this a new key has nothing to glide from.
const UNHEARD: f32 = 0.004;
/// How far the wheel or pressure takes a vibrato, in semitones.
const WHEEL_VIBRATO: f32 = 0.45;
/// How late the last player of a loose section may be, and how far off pitch, in seconds and semitones.
const LATE_S: f32 = 0.09;
const OFF: f32 = 0.16;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Touch {
    /// How high the finger is on the ring's strip gives the volume.
    Height,
    /// How hard it presses gives it.
    Force,
    /// Neither: the intensity key alone does.
    Key,
}

#[derive(Clone, Copy)]
pub struct Patch {
    pub mix: Mix,
    /// 0 for the tones alone, 1 for the noise alone.
    pub breath: f32,
    pub mute: f32,
    pub octave: bool,
    /// The transposition buttons and the tuning, in semitones.
    pub shift: f32,
    /// The keys pull the ring along, or step.
    pub glides: bool,
    pub hand: Secs,
    pub lowest: bool,
    /// The pitch and the left hand go on without a key.
    pub hold: bool,
    /// How far a key moves sideways, in semitones.
    pub sideways: f32,
    /// HAND, not EASY.
    pub by_hand: bool,
    pub intensity: f32,
    pub feel: f32,
    pub touch: Touch,
    pub press_shakes: bool,
    pub attack: Secs,
    pub fall: Secs,
    /// In semitones.
    pub vibrato: f32,
    pub vibrato_rate: Hz,
    /// The speakers that are on, and the way from the first alone to the others alone.
    pub speakers: [bool; 4],
    pub balance: f32,
    pub power: f32,
    pub apart: f32,
    pub valves: f32,
    pub players: usize,
    pub loose: f32,
    pub volume: f32,
    /// Where the host's automation has the ring, as a note.
    pub ring: f32,
}

/// What the hands do in one sample. The players hear it one after the other.
#[derive(Clone, Copy, Default)]
struct Played {
    note: f32,
    level: f32,
    vibrato: f32,
}

/// What makes a player different from the first, each about -1..1.
#[derive(Clone, Copy)]
struct Habit {
    late: f32,
    off: f32,
    rate: f32,
    depth: f32,
    side: f32,
}
const HABITS: [Habit; PLAYERS] = {
    const fn h(late: f32, off: f32, rate: f32, depth: f32, side: f32) -> Habit { Habit { late, off, rate, depth, side } }
    [
        h(0.0, 0.0, 0.0, 0.0, 0.0), h(0.45, 0.62, 0.7, -0.4, -0.7), h(0.8, -0.71, -0.55, 0.5, 0.7), h(0.27, -0.35, 0.35, 0.9, 0.35),
        h(1.0, 0.94, -0.9, -0.8, -0.35), h(0.6, -1.0, 0.95, 0.2, 1.0), h(0.15, 0.3, -0.25, 0.7, -1.0), h(0.9, 0.2, 0.15, -0.6, 0.1),
    ]
};

struct Player {
    waves: Waves,
    /// Of the vibrato, and of the slow wandering of its pitch, 0..1.
    shake: f32,
    wander: f32,
    lean: f32,
    share: f32,
    dec: Decimate2,
}

pub struct Ondes {
    sr: f32,
    keys: [NoteStack; 2],
    held: u128,
    /// The key that has the pitch.
    key: Option<u8>,
    pressures: [f32; 128],
    velocity: f32,
    bend: f32,
    wheel: f32,
    breath: f32,
    pressure: f32,
    pedal: f32,
    /// The expression pedal has been moved off its rest, so somebody has one.
    pedalled: bool,
    /// How many of the values that come with a reset of all controllers have come, one after the other.
    resets: u8,
    finger: Option<f32>,
    finger_press: f32,
    /// Where the panel's finger is now, for the next sound, and the seconds since one was there.
    next_finger: Option<f32>,
    alone_s: f32,
    /// The automated ring's last place.
    ring: f32,
    /// Something has been touched since the start.
    awake: bool,
    hand: Hand,
    easy: Press,
    left: Press,
    gate: Press,
    /// Grows from 0 after a new note, for the vibrato that comes by itself.
    settled: f32,
    past: Vec<Played>,
    at: usize,
    players: [Player; PLAYERS],
    rates: Rates,
    noise: Noise,
    hiss: [f32; 2],
    muted: [f32; 2],
    smooth: Smooth<21>,
    cones: [Cone; 2],
    springs: SpringSpeaker,
    gong: Gong,
    palme: Palme,
    level: f32,
    quiet: f32,
    pace: Pace,
}

impl Ondes {
    fn stack(&self, p: &Patch) -> &NoteStack { &self.keys[p.lowest as usize] }

    /// A key went down or up: which has the pitch now?
    fn choose(&mut self, p: &Patch, struck: bool) {
        let now = self.stack(p).current();
        let Some(h) = now else {
            self.key = None;
            return;
        };
        if self.key != Some(h.note) || struck {
            let alone = self.key.is_none();
            if alone || struck { self.velocity = h.velocity }
            if alone { self.settled = 0.0 }
            self.key = Some(h.note);
            if self.finger.is_none() { self.reach(h.note as f64, p) }
        }
    }
    /// Takes the ring to a key's note: at once, or as a hand would.
    fn reach(&mut self, note: f64, p: &Patch) {
        if p.glides && self.level > UNHEARD { self.hand.glide(note, travel_s(note - self.hand.at, p.hand.0 as f64)) } else { self.hand.jump(note) }
    }
    fn touched(&mut self, at: Option<f32>, p: &Patch) {
        let note = |x: f32| (RANGE.0 + (RANGE.1 - RANGE.0) * x) as f64;
        match (self.finger, at) {
            (None, Some(x)) => {
                self.awake = true;
                if self.level > UNHEARD { self.hand.follow(note(x)) } else {
                    self.settled = 0.0;
                    self.hand.jump(note(x));
                    self.hand.follow(note(x));
                }
            }
            (Some(was), Some(x)) if was != x => self.hand.follow(note(x)),
            (Some(_), None) => {
                self.hand.let_go();
                // a key that is still down takes the ring back
                if let Some(k) = self.key { self.hand.glide(k as f64, travel_s(k as f64 - self.hand.at, p.hand.0 as f64)) }
            }
            _ => {}
        }
        self.finger = at;
    }
    /// How far each hand wants the sound: struck keys in EASY, and the intensity key.
    fn wanted(&self, p: &Patch) -> (f32, f32, bool) {
        let pressed = self.key.map_or(0.0, |k| self.pressures[k as usize]).max(self.pressure);
        let pressed = if p.press_shakes { 0.0 } else { pressed };
        let finger = self.finger.filter(|_| p.touch != Touch::Key).map_or(0.0, |_| self.finger_press);
        let gate = self.key.is_some() || self.finger.is_some() || p.hold && self.awake;
        if p.by_hand {
            let pedal = if self.pedalled { self.pedal } else { 0.0 };
            let down = [p.intensity, self.wheel, self.breath, pressed, pedal, finger].into_iter().fold(0.0, f32::max);
            return (0.0, level(down, p.feel), gate);
        }
        let easy = if self.key.is_some() && self.finger.is_none() {
            let v = self.velocity + (1.0 - self.velocity) * pressed.max(self.breath);
            10f32.powf(SOFTEST_DB * (1.0 - v) / 20.0) * if self.pedalled { level(self.pedal, 1.0) } else { 1.0 }
        } else { 0.0 };
        (easy, level(finger.max(p.intensity), p.feel), gate)
    }
    fn hush(&mut self) {
        self.keys.iter_mut().for_each(NoteStack::clear);
        (self.held, self.key, self.finger, self.awake) = (0, None, None, false);
        self.pressures = [0.0; 128];
    }
}

/// Each at its own place in all that turns.
fn players() -> [Player; PLAYERS] {
    std::array::from_fn(|i| Player {
        waves: Waves::at_phase(i as f64 * 0.381966 % 1.0), shake: i as f32 * 0.27 % 1.0, wander: i as f32 * 0.43 % 1.0, lean: 0.0, share: 0.0, dec: Default::default(),
    })
}

impl Engine for Ondes {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        Self {
            pace: Pace::default(),
            sr,
            keys: [NoteStack::default(), NoteStack::lowest_first()],
            held: 0,
            key: None,
            pressures: [0.0; 128],
            velocity: 0.0,
            bend: 0.0,
            wheel: 0.0,
            breath: 0.0,
            pressure: 0.0,
            pedal: 1.0,
            pedalled: false,
            resets: 0,
            finger: None,
            finger_press: 0.0,
            next_finger: None,
            alone_s: f32::MAX,
            ring: f32::NAN,
            awake: false,
            hand: Hand::new(sr),
            easy: Press::default(),
            left: Press::default(),
            gate: Press::default(),
            settled: 0.0,
            past: vec![Played::default(); (LATE_S * sr) as usize + 2],
            at: 0,
            players: players(),
            rates: Rates::new(2.0 * sr),
            noise: Noise::new(0x4f43),
            hiss: [0.0; 2],
            muted: [0.0; 2],
            smooth: Smooth::new(sr),
            cones: [Cone::new(sr), Cone::new(sr)],
            springs: SpringSpeaker::new(sr),
            gong: Gong::new(sr),
            palme: Palme::new(sr),
            level: 0.0,
            quiet: f32::MAX,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        let note = note & 127;
        self.keys.iter_mut().for_each(|k| k.on(note, velocity));
        self.held |= 1 << note;
        self.pressures[note as usize] = 0.0;
        self.awake = true;
        let mine = self.stack(p).current().is_some_and(|h| h.note == note);
        self.choose(p, mine);
    }
    fn note_off(&mut self, note: u8, p: &Patch) {
        let note = note & 127;
        self.keys.iter_mut().for_each(|k| k.off(note));
        self.held &= !(1 << note);
        self.choose(p, false);
    }
    fn pedal(&mut self, on: bool, p: &Patch) {
        self.keys.iter_mut().for_each(|k| k.pedal(on));
        self.choose(p, false);
    }
    fn bend(&mut self, v: f32) { self.bend = v }
    fn wheel(&mut self, v: f32) { self.wheel = v }
    fn express(&mut self, e: Expression, v: f32) {
        // at rest the pedal is at 1, which must not count as a key pressed down: it counts once it has moved, until all controllers are
        // reset, which comes as these four values in this order
        let order = [(Expression::Breath, 0.0), (Expression::Foot, 0.0), (Expression::Pressure, 0.0), (Expression::Pedal, 1.0)];
        self.resets = if order[self.resets as usize] == (e, v) { self.resets + 1 } else { (order[0] == (e, v)) as u8 };
        match e {
            Expression::Breath => self.breath = v,
            Expression::Pressure => self.pressure = v,
            Expression::Pedal => (self.pedal, self.pedalled) = (v, self.resets < 4 && (v < 1.0 || self.pedalled)),
            Expression::Foot | Expression::Portamento => {}
        }
        self.resets %= 4;
    }
    fn press(&mut self, note: u8, pressure: f32) { self.pressures[note as usize & 127] = pressure }
    fn ribbon(&mut self, at: Option<f32>) {
        // which patch it is comes with the sound
        self.next_finger = at;
    }
    fn ribbon_press(&mut self, press: f32) { self.finger_press = press }
    fn all_off(&mut self) { self.hush() }
    fn reset(&mut self) {
        self.pace = Pace::default();
        self.hush();
        (self.velocity, self.resets, self.finger_press, self.next_finger, self.alone_s, self.ring) = (0.0, 0, 0.0, None, f32::MAX, f32::NAN);
        self.hand = Hand::new(self.sr);
        (self.easy, self.left, self.gate, self.settled, self.level, self.at) = Default::default();
        self.past.fill(Played::default());
        self.cones.iter_mut().for_each(Cone::clear);
        self.springs.clear();
        self.gong.clear();
        self.palme.clear();
        self.players = players();
        (self.noise, self.smooth) = (Noise::new(0x4f43), Smooth::new(self.sr));
        (self.hiss, self.muted, self.quiet) = ([0.0; 2], [0.0; 2], f32::MAX);
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(left.len()) { self.stretch(p, t.due, &mut left[t.at()], &mut right[t.at()]) }
    }

    fn readings(&self) -> [f32; synth_plugin::READINGS] {
        let step = |x: f32| (x * 48.0).round() / 48.0;
        let x = (self.hand.at as f32 - RANGE.0) / (RANGE.1 - RANGE.0);
        let db = |x: f32| step((1.0 + x.max(1e-3).log10() / 3.0).clamp(0.0, 1.0));
        // the ring, the intensity key, and how much the springs and gong and the palme's strings move
        [(x.clamp(0.0, 1.0) * 2000.0).round() / 2000.0, step(self.level.sqrt()), db(self.springs.level().max(self.gong.level())), db(self.palme.level())]
    }
    fn sounding(&self) -> u128 { self.held }
    fn silent(&self) -> bool { self.quiet > 0.2 }
}

impl Ondes {
    fn stretch(&mut self, p: &Patch, due: bool, left: &mut [f32], right: &mut [f32]) {
        let sr = self.sr;
        if self.next_finger != self.finger { self.touched(self.next_finger, p) }
        // the switch between the two priorities may give the pitch to another key
        if self.stack(p).current().map(|h| h.note) != self.key { self.choose(p, false) }
        if p.ring != self.ring {
            // the first is where a project left it, and what the panel's finger does has come already
            if self.ring.is_nan() { if self.key.is_none() && self.finger.is_none() { self.hand.jump(p.ring as f64) } }
            else if self.finger.is_none() && self.alone_s > 0.1 && (p.ring as f64 - self.hand.target()).abs() > 0.02 {
                self.awake = true;
                self.hand.follow(p.ring as f64);
            }
            self.ring = p.ring;
        }
        let dt = if due { Pace::EVERY as f32 / sr } else { 0.0 };
        self.alone_s = if self.finger.is_some() { 0.0 } else { self.alone_s + dt };
        let (easy, by_hand, gate) = self.wanted(p);
        let shaken = self.key.map_or(0.0, |k| self.pressures[k as usize]).max(self.pressure);
        let shake = if p.by_hand { 0.0 } else { self.wheel }.max(if p.press_shakes { shaken } else { 0.0 });
        let on = |b: bool| b as u8 as f32;
        // a hand that hits a key hard is also quicker
        let attack = p.attack.0 * (1.5 - self.velocity);
        let many = p.players.clamp(1, PLAYERS);
        let share = 1.0 / (many as f32).sqrt();
        let plain = (2.0 - 2.0 * p.balance).min(1.0);
        let others = (2.0 * p.balance).min(1.0);
        let goal = [
            p.mix.onde, p.mix.creux, p.mix.gambe, p.mix.petit, p.mix.nasillard, p.mix.octaviant, p.breath, p.mute, p.shift + if p.octave { 12.0 } else { 0.0 },
            self.bend * p.sideways, p.vibrato, p.power, on(p.speakers[0]) * plain, on(p.speakers[1]) * others, on(p.speakers[2]) * others,
            on(p.speakers[3]) * others, p.apart, p.volume, p.valves, p.loose, shake * WHEEL_VIBRATO,
        ];
        let per = |hz: f32| 1.0 - (-TAU * hz / sr).exp();
        let (mute_k, low_k, high_k, share_k) = (per(MUTE_HZ), per(BREATH_HZ.0), per(BREATH_HZ.1), per(20.0));
        // as much noise in a band at any sample rate
        let hush = BREATH * (sr / 48000.0).sqrt();
        let n = self.past.len();
        for (q, h) in self.players.iter_mut().zip(&HABITS) {
            q.wander = (q.wander + (0.21 + 0.07 * h.rate) * dt).fract();
            q.lean = (TAU * q.wander).sin();
        }
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let [onde, creux, gambe, petit, nasillard, octaviant, breath, mute, shift, bend, vibrato, power, d1, d2, d3, d4, apart, volume, valves, loose, shake] = self.smooth.next(&goal);
            let mix = Mix { onde, creux, gambe, petit, nasillard, octaviant };
            // the hands
            let gate = self.gate.next(on(gate), if gate { 0.004 } else { p.fall.0 }, sr);
            let struck = self.easy.next(easy, if easy > self.easy.now() { attack } else { p.fall.0 }, sr);
            let pressed = self.left.next(by_hand, 0.012, sr);
            self.level = struck.max(pressed * gate);
            self.settled = (self.settled + 1.0 / (0.7 * sr)).min(1.0);
            let slow = ((self.settled - 0.25) / 0.75).max(0.0);
            self.past[self.at] = Played { note: self.hand.next() as f32 + shift + bend, level: self.level, vibrato: shake + vibrato * slow * slow * (3.0 - 2.0 * slow) };
            // the players
            let (tones, air) = ((2.0 - 2.0 * breath).min(1.0), (2.0 * breath).min(1.0));
            let mut heard = [0.0f32; 2];
            for (i, (q, h)) in self.players.iter_mut().zip(&HABITS).enumerate() {
                let goal = if i < many { share } else { 0.0 };
                if q.share == 0.0 && goal == 0.0 { if i == 0 { continue } else { break } }
                q.share += (goal - q.share) * share_k;
                if goal == 0.0 && q.share < 1e-5 { q.share = 0.0 }
                let late = (h.late * loose * (n - 2) as f32) as usize;
                let now = self.past[(self.at + n - late) % n];
                q.shake = (q.shake + p.vibrato_rate.0 * (1.0 + 0.13 * h.rate * loose) / sr).fract();
                let off = loose * OFF * (0.7 * h.off + 0.3 * h.late * q.lean);
                let hz = note_hz(now.note + off + now.vibrato * (1.0 + 0.5 * h.depth * loose) * (TAU * q.shake).sin()).clamp(8.0, 9000.0);
                let gain = now.level * q.share * tones;
                let two = [0, 1].map(|_| gain * q.waves.next(hz, &mix, valves, &self.rates));
                let y = q.dec.process(two[0], two[1]);
                let side = h.side * loose * apart;
                heard[0] += y * (1.0 - side).min(1.0);
                heard[1] += y * (1.0 + side).min(1.0);
            }
            self.at = (self.at + 1) % n;
            let x = self.noise.next();
            self.hiss[0] += (x - self.hiss[0]) * high_k;
            self.hiss[1] += (self.hiss[0] - self.hiss[1]) * low_k;
            let air = air * hush * (self.hiss[0] - self.hiss[1]) * self.level;
            heard.iter_mut().for_each(|h| *h += air);
            // the mute works on what goes to all speakers; two sides differ only in a section
            for (h, m) in heard.iter_mut().zip(&mut self.muted) {
                *m += (*h - *m) * mute_k;
                *h += (*m - *h) * mute;
            }
            // up to where the amplifier runs out
            let drive = 0.25 * 16f32.powf(power);
            let back = 1.1 / drive.sqrt();
            let heard = heard.map(|h| h * drive);
            let one = 0.5 * (heard[0] + heard[1]);
            let same = heard[0] == heard[1];
            let c = self.cones[0].next(heard[0] * d1);
            let c = [c, if same && many == 1 { self.cones[1] = self.cones[0].clone(); c } else { self.cones[1].next(heard[1] * d1) }];
            let still = |on: f32, level: f32| on > 1e-4 || level > 1e-5;
            let s = if still(d2, self.springs.level()) { 1.5 * self.springs.next(one * d2) } else { 0.0 };
            let g = if still(d3, self.gong.level()) { 1.2 * self.gong.next(one * d3) } else { 0.0 };
            let t = if still(d4, self.palme.level()) { self.palme.next(one * d4) } else { [0.0; 2] };
            // they stand beside each other: springs left, gong right, the palme in the middle with its faces to either side
            let (near, far) = (((1.0 + apart) * FRAC_PI_4).sin(), ((1.0 - apart) * FRAC_PI_4).sin());
            let t = [t[0] + (1.0 - apart) * 0.5 * (t[1] - t[0]), t[1] + (1.0 - apart) * 0.5 * (t[0] - t[1])];
            let gain = back * volume * volume;
            *l = gain * (c[0] + near * s + far * g + t[0]);
            *r = gain * (c[1] + far * s + near * g + t[1]);
            if l.abs().max(r.abs()) > 1e-5 || self.level > 1e-5 { self.quiet = 0.0 } else { self.quiet += 1.0 / sr }
        }
    }
}

#[cfg(test)]
mod tests;
