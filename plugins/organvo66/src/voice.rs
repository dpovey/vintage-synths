//! The Organ-Vo66 sound: twelve cards that always run, four contacts under each key that lead their outputs to the drawbars, and one preamplifier for all.
//! No key ever takes another's place, and none knows how hard it is struck.

use crate::Patch;
use crate::circuits::{
    preamp::{ISOLATOR, PEDAL, Preamp, footage},
    vibrato::{Vibrato, pulled},
    waves::WAVES,
};
use std::sync::{Arc, OnceLock};
use synth_dsp::{Smooth, divider::Divider, oversample::Doubled, partials::Cycle};
use synth_plugin::{BLOCK, Engine, Expression};

/// The keys of the original.
#[cfg(test)]
pub const KEYS: std::ops::RangeInclusive<u8> = 48..=96;
/// The highest note of a card's own, and the lowest: below it, further flip-flops go on.
const HIGHEST: usize = 119;
const LOWEST: usize = 36;
/// The contacts under a key, by drawbar, and what each leads there: semitones above the key.
const RANKS: [&[usize]; 4] = [&[0], &[12], &[24], &[31, 36, 40, 48]];
/// Every rank's semitones are counted from here, so that none is below nothing.
const BELOW: usize = 12;
/// The two ranks that lead the highest C again to the one key whose own would be the C above it.
const AGAIN: [usize; 2] = [36, 48];

/// Contacts close and open one after the other, over this long: assumed, as nobody has published it.
const SPREAD_S: f32 = 0.006;
/// They do so only so many times a second, or 61 keys at once would cut each block into single samples.
const MOMENTS_HZ: f32 = 5500.0;
/// How often the vibrato moves the cards, in samples at the usual rates.
const TURN: usize = 32;
/// Full scale for a volt at the swell pedal.
const LEVEL: f32 = 0.42;
/// The amplifiers' capacitors recover for seconds from a loud chord. Once what is left has stayed below this, of full scale with the swell pedal open, for so long,
/// nothing is calculated any more but the vibrato and the clocks.
const QUIET: f32 = 1e-5;
const REST_S: f32 = 0.5;
/// From this rate on, the amplifiers are solved once a sample and not twice.
const FAST_HZ: f32 = 88_000.0;
const BEND: f32 = 2.0;

/// The waves of all 84 outputs, C to B and high to low.
struct Waves([[Cycle; 7]; 12]);
impl Waves {
    fn build(sr: f32) -> Self {
        Self(std::array::from_fn(|n| std::array::from_fn(|k| {
            let hz = 440.0 * ((39 + n) as f32 / 12.0 - k as f32).exp2();
            Cycle::new(WAVES[n][k], (0.45 * sr / hz) as usize)
        })))
    }
    /// The same ones for every host at 44.1 kHz or more: they have nothing above 20 kHz.
    fn at(sr: f32) -> Arc<Self> {
        static USUAL: OnceLock<Arc<Waves>> = OnceLock::new();
        if sr >= 44_100.0 { USUAL.get_or_init(|| Arc::new(Self::build(48_000.0))).clone() } else { Arc::new(Self::build(sr)) }
    }
    fn of(&self, note: usize) -> &Cycle {
        &self.0[note % 12][(9usize).saturating_sub(note.max(LOWEST) / 12)]
    }
}
/// The generators' notes behind a key's contact. A rank that goes beyond them is silent there.
pub fn notes(key: u8, contact: usize) -> impl Iterator<Item = usize> {
    RANKS[contact].iter().filter_map(move |rank| match (key as usize + rank).checked_sub(BELOW)? {
        120 if AGAIN.contains(rank) => Some(108),
        n => (n <= HIGHEST).then_some(n),
    })
}

pub struct Organ {
    sr: f32,
    clock: Divider,
    waves: Arc<Waves>,
    vibrato: Vibrato,
    /// Samples until it moves the cards again, and semitones of each now.
    until: usize,
    /// Samples between two moments at which contacts close and open.
    apart: usize,
    pulled: [f32; 12],
    down: u128,
    /// Keys let go while the pedal is down.
    pedalled: u128,
    pedal: bool,
    /// Keys whose first, second, third and fourth contact is closed.
    closed: [u128; 4],
    /// Contacts that are on their way, and after how many samples each arrives.
    going: [u128; 4],
    due: [[u16; 128]; 4],
    /// How far into the spread each key's contacts close: every key is bent a little differently.
    early: [[f32; 128]; 4],
    /// How many closed contacts lead each generator to each drawbar, and which generators sound at all.
    wanted: [[u8; 4]; 128],
    heard: u128,
    /// How many outputs hang on each drawbar.
    hanging: [usize; 4],
    drawn: Option<([usize; 4], [usize; 4])>,
    shares: ([f64; 4], f64),
    rate: Doubled,
    preamp: Preamp,
    smooth: Smooth<5>,
    bend: f32,
    wheel: f32,
    swell: f32,
    idle_s: f32,
    /// Samples since the clock stood as it does and nothing has changed but where the host's blocks end, and the loudest of them.
    gone: usize,
    loudest: f32,
}

impl Organ {
    fn held(&self) -> u128 {
        self.down | self.pedalled
    }
    /// A whole number of turns, longer than any contact takes.
    fn due_most(&self) -> usize { ((SPREAD_S * self.sr) as usize / TURN + 1) * TURN }
    /// Sends a key's contacts to where the key is.
    fn throw(&mut self, key: u8, down: bool) {
        let bit = 1u128 << key;
        for c in 0..4 {
            if (self.closed[c] & bit != 0) == down && self.going[c] & bit == 0 { continue }
            // the last to close is the first to open
            let early = self.early[c][key as usize];
            let due = ((if down { early } else { 1.0 - early }) * SPREAD_S * self.sr) as usize;
            self.due[c][key as usize] = (due + (self.until + self.due_most() - due) % self.apart) as u16;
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
    /// Lets the contacts that are due arrive, and says how many samples there are until the next one does, `most` at the most.
    fn arrive(&mut self, most: usize) -> usize {
        let held = self.held();
        let mut next = most;
        for c in 0..4 {
            let mut keys = self.going[c];
            while keys != 0 {
                let key = keys.trailing_zeros() as u8;
                keys &= keys - 1;
                let due = self.due[c][key as usize] as usize;
                if due > 0 { next = next.min(due); continue }
                let bit = 1u128 << key;
                self.going[c] &= !bit;
                let (was, is) = (self.closed[c] & bit != 0, held & bit != 0);
                if was == is { continue }
                self.closed[c] ^= bit;
                for note in notes(key, c) {
                    let wanted = &mut self.wanted[note];
                    if is { wanted[c] += 1; self.hanging[c] += 1 } else { wanted[c] -= 1; self.hanging[c] -= 1 }
                    if *wanted == [0; 4] { self.heard &= !(1 << note) } else { self.heard |= 1 << note }
                }
            }
        }
        next
    }
    /// `whole`: something changes after these.
    fn pass(&mut self, samples: usize, whole: bool) {
        for c in 0..4 {
            let mut keys = self.going[c];
            while keys != 0 {
                let key = keys.trailing_zeros() as usize;
                keys &= keys - 1;
                self.due[c][key] -= samples as u16;
            }
        }
        if whole { self.clock.advance(std::mem::take(&mut self.gone)) }
        self.until -= samples;
    }
    fn tune(&mut self, p: &Patch) {
        self.vibrato.set(p.speed, p.vibrato || self.wheel >= 0.5);
        self.pulled = pulled(self.vibrato.next());
        let tune = 0.01 * p.tune.0 + BEND * self.bend;
        self.clock.tune_each(&self.pulled.map(|x| x + tune), self.sr);
    }
}

impl Engine for Organ {
    type Patch = Patch;

    fn new(sr: f32) -> Self {
        let mut n = synth_dsp::Noise::new(0x066);
        // each contact has a place of its own in the spread, and some play in it
        let mut early = [[0.0f32; 128]; 4];
        for key in 0..128 { for c in 0..4 { early[(c + key * 7 / 4) % 4][key] = (c as f32 + 0.5 + 0.45 * n.next()) * 0.25 } }
        Self {
            sr,
            clock: Divider::default(),
            waves: Waves::at(sr),
            vibrato: Vibrato::new((sr / TURN as f32) as f64),
            until: 0,
            apart: 1 << ((sr / MOMENTS_HZ).max(1.0).log2() as u32).min(TURN.trailing_zeros()),
            pulled: [0.0; 12],
            down: 0,
            pedalled: 0,
            pedal: false,
            closed: [0; 4],
            going: [0; 4],
            due: [[0; 128]; 4],
            early,
            wanted: [[0; 4]; 128],
            heard: 0,
            hanging: [0; 4],
            drawn: None,
            shares: ([0.0; 4], 1e-4),
            rate: Doubled::default(),
            preamp: Preamp::new(if sr < FAST_HZ { 2.0 } else { 1.0 } * sr as f64),
            smooth: Smooth::new(sr),
            bend: 0.0,
            wheel: 0.0,
            swell: 1.0,
            idle_s: f32::MAX,
            gone: 0,
            loudest: 0.0,
        }
    }

    fn note_on(&mut self, note: u8, _velocity: f32, _: &Patch) {
        let before = self.held();
        self.down |= 1 << (note & 127);
        self.pedalled &= !(1 << (note & 127));
        self.follow(before);
    }
    fn note_off(&mut self, note: u8, _: &Patch) {
        let (before, key) = (self.held(), 1u128 << (note & 127));
        if self.pedal { self.pedalled |= self.down & key }
        self.down &= !key;
        self.follow(before);
    }
    fn pedal(&mut self, on: bool, _: &Patch) {
        let before = self.held();
        self.pedal = on;
        if !on { self.pedalled = 0 }
        self.follow(before);
    }
    fn bend(&mut self, v: f32) {
        self.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.wheel = v;
    }
    fn express(&mut self, how: Expression, v: f32) {
        if matches!(how, Expression::Pedal | Expression::Foot) { self.swell = v }
    }
    fn all_off(&mut self) {
        let before = self.held();
        (self.down, self.pedalled, self.pedal) = (0, 0, false);
        self.follow(before);
    }
    fn reset(&mut self) {
        // the pedal stays where the player has it
        (self.down, self.pedalled, self.closed, self.going) = (0, 0, [0; 4], [0; 4]);
        (self.wanted, self.heard, self.hanging) = ([[0; 4]; 128], 0, [0; 4]);
        (self.idle_s, self.gone, self.loudest) = (f32::MAX, 0, 0.0);
        self.preamp.clear();
        self.rate.clear();
        self.smooth = Smooth::new(self.sr);
        self.clock = Divider::default();
        (self.until, self.pulled, self.drawn) = (0, [0.0; 12], None);
        self.vibrato.restart();
    }
    fn sounding(&self) -> u128 {
        self.held()
    }
    fn silent(&self) -> bool {
        self.idle_s > REST_S
    }
    fn latency(&self, _: &Patch) -> f32 {
        if self.sr < FAST_HZ { LATENCY } else { 0.0 }
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let drawbars = [p.feet16, p.feet8, p.feet4, p.mixture];
        let waves = self.waves.clone();
        let mut from = 0;
        while from < n {
            if self.until == 0 {
                self.until = TURN;
                self.tune(p);
            }
            let next = self.arrive(self.until);
            let run = next.min(n - from);
            self.gone += run;
            let out = &mut left[from..from + run];
            from += run;
            if self.heard != 0 || self.going != [0; 4] { self.idle_s = 0.0 }
            if self.silent() {
                out.fill(0.0);
                self.pass(run, run == next);
                continue;
            }
            if self.drawn != Some((drawbars, self.hanging)) {
                self.drawn = Some((drawbars, self.hanging));
                self.shares = footage(std::array::from_fn(|c| (drawbars[c], self.hanging[c] as f64 / ISOLATOR)));
            }

            // each generator once, however many contacts lead it on
            let mut buses = [[0.0f32; BLOCK]; 4];
            let mut heard = self.heard;
            while heard != 0 {
                let note = heard.trailing_zeros() as usize;
                heard &= heard - 1;
                let mut wave = [0.0f32; BLOCK];
                let step = self.clock.step(note as u8);
                waves.of(note).read(self.clock.phase(note as u8).wrapping_add(step.wrapping_mul((self.gone - run) as u32)), step, &mut wave[..run]);
                for (bus, contacts) in buses.iter_mut().zip(self.wanted[note]) {
                    if contacts == 0 { continue }
                    let contacts = contacts as f32;
                    for (b, w) in bus[..run].iter_mut().zip(&wave[..run]) { *b += contacts * w }
                }
            }

            let swell = p.volume * self.swell;
            let ([a, b, c, d], beside) = self.shares;
            // a pot whose loudness goes about evenly with the foot
            let goal = [a as f32, b as f32, c as f32, d as f32, swell * swell * LEVEL * PEDAL as f32];
            for (i, y) in out.iter_mut().enumerate() {
                let [a, b, c, d, level] = self.smooth.next(&goal);
                // milliamperes
                let x = (a * buses[0][i] + b * buses[1][i] + c * buses[2][i] + d * buses[3][i]) * (1e3 / ISOLATOR) as f32;
                let mut amplify = |x: f32| {
                    self.preamp.slide(beside, [p.flutes, p.reeds], p.gain as f64);
                    self.preamp.process(1e-3 * x as f64) as f32
                };
                let volts = if self.sr < FAST_HZ { let up = self.rate.up(x).map(amplify); self.rate.down(up) } else { amplify(x) };
                self.loudest = self.loudest.max(volts.abs());
                *y = level * volts;
            }
            let whole = run == next;
            if whole { self.idle_s = if std::mem::take(&mut self.loudest) * LEVEL * PEDAL as f32 > QUIET { 0.0 } else { self.idle_s + self.gone as f32 / self.sr } }
            if self.silent() {
                self.preamp.clear();
                self.rate.clear();
                self.smooth = Smooth::new(self.sr);
            }
            self.pass(run, whole);
        }
        right.copy_from_slice(left);
    }
}
/// What `Doubled` holds back, up and down, where the ear is keenest: measured by a test.
const LATENCY: f32 = 4.0;

#[cfg(test)]
mod tests;
