//! The Organ-H55 sound: 91 wheels that always turn, nine contacts under each key that lead them to the drawbars, one preamplifier for all, and the cabinet.
//! No key ever takes another's place, and the sound doesn't know how hard one is struck: only its contacts close faster.

use crate::{
    Patch,
    circuits::{Load, SECONDARY, mixer::Mixer, output::{Output, share}, percussion::{self, Percussion}, vibrato::{Driver, Line, TURNS_HZ}},
    wheels::{self, Loud, SINES, WHEELS, Wheels},
    wiring::{self, BARS, Brought, FIRST_KEY, FIRST_PEDAL, Manual},
};
use synth_dsp::{
    Smooth,
    around::Pace,
    oversample::Doubled,
    rotary::{Amplifier, Mics, Rotors, Turning},
};
use synth_plugin::{Engine, Expression};

/// The contacts under a key close one after the other. How long that takes goes with how fast the key goes down: assumed, as nobody has published it for this organ.
fn spread_s(velocity: f32) -> f32 { 0.0015 + 0.02 * (1.0 - velocity.clamp(0.0, 1.0)).powi(2) }
const RELEASE_S: f32 = 0.005;
/// Steps, two for each of the host's samples, in which a contact closes, and in which a drawbar or a tablet gets where it goes.
const CONTACT: usize = 2;
const HAND: usize = 128;
/// Full scale for a volt on the line, and for one at the loudspeakers.
const LINE: f32 = 0.05;
const CABINET: f32 = 0.0095;
/// So long after the last contact has opened nothing is calculated any more, and so long after the last sound in them the vibrato and percussion rest.
const REST_S: f32 = 1.5;
const IDLE_S: f32 = 0.5;
/// How fast the shaft follows the pitch wheel, in semitones to either side.
const BEND: f32 = 2.0;
/// The contact that is lost to percussion, and the harmonics that it takes: of the 4' drawbar or the 2 2/3'.
const TRIGGER: usize = 8;
const HARMONICS: [usize; 2] = [3, 4];

/// The rows of `Loud`: the manual's drawbars, the pedals', and the harmonic that percussion takes.
const MANUAL: usize = 0;
const PEDALS: usize = 1;
const STRUCK: usize = 2;

/// What the player sets that changes a circuit or the loudness of a wheel, besides the contacts.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Hands {
    bars: [usize; BARS],
    pedals: [usize; 2],
    percussion: bool,
    soft: bool,
    third: bool,
    shakes: [bool; 2],
    chorus: bool,
}

pub struct Organ {
    sr: f32,
    hertz: Box<[f64; SINES]>,
    wheels: Box<Wheels>,
    tuned: f32,
    loud: Box<[Loud; 3]>,
    manual: Manual,
    /// Semitones of pedals whose contacts are closed.
    pressed: u32,
    hands: Option<Hands>,
    loads: [Load; 2],

    down: u128,
    /// Keys let go while the sustain pedal is down.
    held_over: u128,
    pedal: bool,
    /// Keys whose first to ninth contact is closed.
    closed: [u128; BARS],
    /// Contacts that are on their way, and after how many samples each arrives.
    going: [u128; BARS],
    due: Box<[[u16; 128]; BARS]>,
    /// How far into the spread each key's contacts close: every key is bent a little differently.
    early: Box<[[f32; 128]; BARS]>,
    spread: [f32; 128],

    mixer: Mixer,
    driver: Driver,
    line: Line,
    percussion: Percussion,
    output: Output,
    amplifier: Amplifier,
    rotors: Rotors,
    /// On the way down to the host's rate: the cabinet's volts, and the line's.
    down_rate: [Doubled; 2],
    /// How much of what is heard comes out of the cabinet, as CABINET goes on and off.
    through: f32,
    /// Turns of the scanner.
    scanner: f64,
    smooth: Smooth<4>,
    trimmer: f32,
    tone: (f32, bool),
    fresh: bool,
    bend: f32,
    wheel: f32,
    swell: f32,
    idle_s: f32,
    /// Since the vibrato and the percussion last had something to do.
    still_s: [f32; 2],
    pace: Pace,
    /// The last run ended before anything changed: the wheels go on as they were.
    midway: bool,
    /// Samples the rotors haven't been told of, in which they were not heard.
    unheard: usize,
}

impl Organ {
    fn held(&self) -> u128 { self.down | self.held_over }
    /// Sends a key's contacts to where the key is.
    fn throw(&mut self, key: u8, down: bool) {
        if key < FIRST_PEDAL { return }
        let bit = 1u128 << key;
        for c in 0..BARS {
            if (self.closed[c] & bit != 0) == down && self.going[c] & bit == 0 { continue }
            // the last to close is the first to open
            let early = self.early[c][key as usize];
            self.due[c][key as usize] = ((if down { early * self.spread[key as usize] } else { (1.0 - early) * RELEASE_S }) * self.sr) as u16;
            self.going[c] |= bit;
        }
    }
    fn follow(&mut self, before: u128) {
        let mut changed = before ^ self.held();
        while changed != 0 {
            let key = changed.trailing_zeros() as u8;
            changed &= changed - 1;
            self.throw(key, self.held() >> key & 1 == 1);
        }
    }
    /// Lets the contacts that are due arrive, and says how many samples there are until the next one does, `most` at the most; and whether any has.
    fn arrive(&mut self, most: usize) -> (usize, bool) {
        let held = self.held();
        let (mut next, mut any) = (most, false);
        for c in 0..BARS {
            let mut keys = self.going[c];
            while keys != 0 {
                let key = keys.trailing_zeros() as u8;
                keys &= keys - 1;
                let due = self.due[c][key as usize] as usize;
                if due > 0 { next = next.min(due); continue }
                let bit = 1u128 << key;
                self.going[c] &= !bit;
                let is = held & bit != 0;
                if (self.closed[c] & bit != 0) == is { continue }
                self.closed[c] ^= bit;
                any = true;
                if key >= FIRST_KEY { self.manual.contact(key, c, is) }
            }
        }
        if any {
            // a pedal's contacts are as good as together: what it plays has no treble to tell them apart by
            let pedals = (self.closed[0] >> FIRST_PEDAL) as u32 & 0xfff;
            self.pressed = pedals;
        }
        (next, any)
    }
    fn pass(&mut self, samples: usize) {
        for c in 0..BARS {
            let mut keys = self.going[c];
            while keys != 0 {
                let key = keys.trailing_zeros() as usize;
                keys &= keys - 1;
                self.due[c][key] -= samples as u16;
            }
        }
    }
    fn hands(p: &Patch, percussion: bool) -> Hands {
        Hands {
            bars: [p.feet16, p.feet513, p.feet8, p.feet4, p.feet223, p.feet2, p.feet135, p.feet113, if percussion { 0 } else { p.feet1 }].map(|b| b.min(8)),
            pedals: [p.pedal16.min(8), p.pedal8.min(8)], percussion, soft: p.soft, third: p.third, shakes: [p.shake, p.shake_pedals], chorus: p.kind >= 3,
        }
    }
    /// What every wheel is to be now, in so many steps.
    fn bring(&mut self, h: Hands, steps: usize) {
        let single = |x: &[f64; SINES]| -> [f32; SINES] { x.map(|x| x as f32) };
        let manual = self.manual.bring(h.bars, SECONDARY);
        let pedals: Brought = wiring::pedals(self.pressed, h.pedals, SECONDARY);
        self.loud[MANUAL].go(&single(&manual.amperes), steps);
        self.loud[PEDALS].go(&single(&pedals.amperes), steps);
        let struck = if h.percussion { self.manual.busbar(HARMONICS[h.third as usize], percussion::LOAD) } else { [0.0; SINES] };
        self.loud[STRUCK].go(&single(&struck), steps);
        for (i, load) in self.loads.iter_mut().enumerate() {
            let here = |shakes: bool| shakes == (i == 1);
            // a transformer without closed contacts is open, and holds what its own resistor does
            *load = Load { bars: if here(h.shakes[0]) { manual.siemens } else { 0.0 }, pedals: if here(h.shakes[1]) { pedals.siemens } else { 0.0 }, lifted: h.percussion && !h.soft && here(h.shakes[0]) };
        }
        self.mixer.slide(self.loads[0]);
        self.driver.slide(self.loads[1]);
        self.percussion.slide(h.soft);
        self.line.open(h.chorus);
    }
    fn turning(&self, p: &Patch) -> Turning {
        match (p.rotor, self.wheel >= 0.5) { (0, false) => Turning::Still, (1, false) | (2, true) => Turning::Slow, _ => Turning::Fast }
    }
    fn clear(&mut self) {
        self.mixer.solved.reset();
        self.driver.solved.reset();
        self.line.clear();
        self.percussion.clear();
        self.output.solved.reset();
        self.amplifier.clear();
        self.rotors.clear();
        for d in &mut self.down_rate { d.clear() }
        self.smooth = Smooth::new(self.sr);
    }
}

impl Engine for Organ {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let rate = 2.0 * sr as f64;
        let mut n = synth_dsp::Noise::new(0x155);
        // each contact has a place of its own in the spread, and some play in it
        let mut early = Box::new([[0.0f32; 128]; BARS]);
        for key in 0..128 { for c in 0..BARS { early[(c * 2 + key * 5) % BARS][key] = (c as f32 + 0.5 + 0.45 * n.next()) / BARS as f32 } }
        Self {
            sr,
            hertz: Box::new(wheels::all_hertz()),
            wheels: Box::new(Wheels::new(rate)),
            tuned: 0.0,
            loud: Default::default(),
            manual: Manual::default(),
            pressed: 0,
            hands: None,
            loads: Default::default(),
            down: 0,
            held_over: 0,
            pedal: false,
            closed: [0; BARS],
            going: [0; BARS],
            due: Box::new([[0; 128]; BARS]),
            early,
            spread: [0.0; 128],
            mixer: Mixer::new(rate),
            driver: Driver::new(rate),
            line: Line::new(rate),
            percussion: Percussion::new(rate),
            output: Output::new(rate),
            amplifier: Amplifier::new(rate),
            rotors: Rotors::new(sr),
            down_rate: Default::default(),
            through: 1.0,
            scanner: 0.0,
            smooth: Smooth::new(sr),
            trimmer: -1.0,
            tone: (-1.0, false),
            fresh: true,
            bend: 0.0,
            wheel: 0.0,
            swell: 1.0,
            idle_s: f32::MAX,
            still_s: [f32::MAX; 2],
            pace: Pace::default(),
            midway: false,
            unheard: 0,
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, _: &Patch) {
        let (before, note) = (self.held(), note & 127);
        self.down |= 1 << note;
        self.held_over &= !(1 << note);
        self.spread[note as usize] = spread_s(velocity);
        self.follow(before);
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        let (before, key) = (self.held(), 1u128 << (note & 127));
        if self.pedal { self.held_over |= self.down & key }
        self.down &= !key;
        self.follow(before);
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        let before = self.held();
        self.pedal = on;
        if !on { self.held_over = 0 }
        self.follow(before);
    }
    fn bend(&mut self, v: f32) { self.bend = v }
    fn wheel(&mut self, v: f32) { self.wheel = v }
    fn express(&mut self, how: Expression, v: f32) {
        if matches!(how, Expression::Pedal | Expression::Foot) { self.swell = v }
    }
    fn all_off(&mut self) {
        let before = self.held();
        (self.down, self.held_over, self.pedal) = (0, 0, false);
        self.follow(before);
    }
    fn reset(&mut self) {
        // the wheels and the pedals stay where the player has them
        (self.down, self.held_over, self.closed, self.going, self.pressed) = (0, 0, [0; BARS], [0; BARS], 0);
        self.manual.clear();
        *self.loud = Default::default();
        self.clear();
        self.rotors.reset();
        (self.idle_s, self.still_s, self.hands, self.fresh) = (f32::MAX, [f32::MAX; 2], None, true);
        *self.wheels = Wheels::new(2.0 * self.sr as f64);
        (self.tuned, self.scanner, self.pace, self.midway, self.unheard) = (0.0, 0.0, Pace::default(), false, 0);
    }
    fn sounding(&self) -> u128 { self.held() }
    fn silent(&self) -> bool { self.idle_s > REST_S }
    fn latency(&self, p: &Patch) -> f32 { LATENCY + if p.cabinet { Rotors::LATENCY } else { 0.0 } }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let to = self.turning(p);
        if self.fresh { self.rotors.settle(to); self.percussion.settle(p.fast); self.fresh = false }
        let tune = 0.01 * p.tune.0 + BEND * self.bend;
        if tune != self.tuned {
            self.tuned = tune;
            self.wheels.tune(&self.hertz, 2.0 * self.sr as f64, (tune as f64 / 12.0).exp2());
        }
        if p.drive != self.trimmer { self.trimmer = p.drive; self.amplifier.volume((p.drive as f64).powi(2)) }
        if (p.tone, p.quiet) != self.tone { self.tone = (p.tone, p.quiet); self.output.slide(p.tone as f64, p.quiet) }
        let mics = Mics { metres: 0.3 * (p.distance * 10f32.ln()).exp(), apart: 0.5 * p.width };
        let hands = Self::hands(p, p.percussion);
        // a tablet stands where the whole block has it
        let pedal = (p.volume * self.swell).clamp(0.0, 1.0);
        let goal = [pedal, if p.cabinet { 1.0 } else { 0.0 }, p.level, 0.0];
        let turn = TURNS_HZ / (2.0 * self.sr as f64);
        let setting = p.kind % 3;

        // a stretch ends when it is time, when a contact arrives or a loudness has; a run may end before, where the host's block does
        let (mut from, mut until, mut whole) = (0, 0, 0);
        let mut turns = self.pace.turns(n);
        while from < n {
            if from == until && let Some(t) = turns.next() { (until, whole) = (t.at().end, t.from + t.left) }
            let (mut next, any) = self.arrive(whole - from);
            let moved = self.hands != Some(hands);
            if any || moved {
                let steps = if moved && self.hands.is_some() && !any { HAND } else { CONTACT };
                self.hands = Some(hands);
                self.bring(hands, steps);
            }
            for l in self.loud.iter() { if let Some(left) = l.left() { next = next.min(left.div_ceil(2)) } }
            let run = next.min(until - from);
            let first = !std::mem::replace(&mut self.midway, run < next);
            let (out, other) = (&mut left[from..from + run], &mut right[from..from + run]);
            from += run;
            let seconds = if first { next as f32 / self.sr } else { 0.0 };
            let quiet: [bool; 3] = std::array::from_fn(|i| self.loud[i].silent());
            let key = self.closed[TRIGGER] >> FIRST_KEY != 0;
            let was = self.idle_s;
            self.idle_s = if !quiet[MANUAL] || !quiet[PEDALS] || !quiet[STRUCK] || self.going != [0; BARS] { 0.0 } else { self.idle_s + seconds };
            let shaken = (hands.shakes[0] && !quiet[MANUAL]) || (hands.shakes[1] && !quiet[PEDALS]);
            let struck = hands.percussion && !quiet[STRUCK];
            let resting: [bool; 2] = std::array::from_fn(|i| {
                let was = self.still_s[i];
                self.still_s[i] = if [shaken, struck][i] { 0.0 } else { was + seconds };
                let rests = self.still_s[i] > IDLE_S;
                if rests && was <= IDLE_S { if i == 0 { self.driver.solved.reset(); self.line.clear() } else { self.percussion.strike.reset(); self.percussion.pair.reset() } }
                rests
            });
            self.scanner = self.scanner.fract();
            if self.silent() {
                out.fill(0.0);
                other.fill(0.0);
                if was <= REST_S { self.clear() }
                self.percussion.rest(2.0 * run as f64, key, p.fast);
                self.scanner += 2.0 * run as f64 * turn;
                self.unheard += run;
                if run == next { self.rotors.rest(to, std::mem::take(&mut self.unheard)) }
                self.wheels.pass(2 * run);
                self.pass(run);
                continue;
            }
            if resting[1] { self.percussion.rest(2.0 * run as f64, key, p.fast) }

            if first || any || moved { self.wheels.begin() }
            self.wheels.pass(2 * run);
            let many = if quiet[PEDALS] { WHEELS } else { SINES };
            for (l, r) in out.iter_mut().zip(other.iter_mut()) {
                let [pedal, cabinet, level, _] = self.smooth.next(&goal);
                self.output.press(share(pedal as f64));
                let (wet, dry) = (p.cabinet || cabinet > 1e-3, !p.cabinet || cabinet < 0.999);
                if !wet { self.unheard += 1 } else if self.unheard > 0 { self.rotors.rest(to, std::mem::take(&mut self.unheard)) }
                let mut line = [0.0; 2];
                let two = [0, 1].map(|i| {
                    let y = self.wheels.next(&mut self.loud, many).map(|y| y as f64);
                    let of = |way: bool| [if hands.shakes[0] == way { y[MANUAL] } else { 0.0 }, if hands.shakes[1] == way { y[PEDALS] } else { 0.0 }];
                    let scan = if resting[0] { 0.0 } else {
                        let [bars, pedals] = of(true);
                        let volts = self.driver.process(bars, pedals);
                        self.line.process(volts);
                        self.scanner += turn;
                        if self.scanner >= 1.0 { self.scanner -= 1.0 }
                        self.line.scan(setting, self.scanner)
                    };
                    let drum = if resting[1] { 0.0 } else { self.percussion.process(y[STRUCK], key, p.fast) };
                    let [bars, pedals] = of(false);
                    let volts = self.output.process(self.mixer.process(bars, pedals, scan, drum));
                    line[i] = volts as f32 * LINE;
                    if wet { self.amplifier.process(volts) as f32 * CABINET } else { 0.0 }
                });
                [*l, *r] = if wet { self.rotors.process(self.down_rate[0].down(two), to, mics).map(|y| y * cabinet * level) } else { [0.0; 2] };
                if dry {
                    let y = self.down_rate[1].down(line) * (1.0 - cabinet) * level;
                    *l += y;
                    *r += y;
                }
                self.through = cabinet;
            }
            // what is switched off starts afresh
            if !p.cabinet && self.through <= 1e-3 {
                if self.through > 0.0 {
                    self.amplifier.clear();
                    self.rotors.clear();
                    self.down_rate[0].clear();
                    self.through = 0.0;
                }
                if run == next { self.rotors.rest(to, std::mem::take(&mut self.unheard)) }
            }
            if resting[0] { self.scanner += 2.0 * run as f64 * turn }
            for l in self.loud.iter_mut() { let steps = l.left().map_or(0, |left| left.min(2 * run)); l.pass(steps) }
            self.pass(run);
        }
    }
}
/// What `Doubled` holds back on its way down, where the ear is keenest: measured by a test.
const LATENCY: f32 = 1.8;

#[cfg(test)]
mod tests;
