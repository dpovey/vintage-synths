//! The audio thread's part: the guitar goes in as one channel, through the pedals in their order, and comes out as two.
//!
//! Nothing here allocates, locks or waits. Pedals come and go in queues of a fixed size, already made and started elsewhere. One change is made at a time, at
//! the pedal that changes: it fades to its input and back while the others play on. A pedal can't play in two chains at once, so a new chain is never faded over
//! an old one, except when another board is opened: then the sound goes out and comes back.

use crate::guard::Guard;
use crossbeam_queue::ArrayQueue;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
use synth_dsp::door;
use synth_host::clap::{MAX_EVENTS, MAX_FRAMES, Synth};

/// On one board: room for one of each, and some twice.
pub const MOST: usize = 48;
const _: () = assert!(crate::pedals::ALL.len() <= MOST);
/// Inputs whose level is measured, for the player to pick one.
pub const INPUTS: usize = 64;
/// Seconds that a pedal takes to fade in or out; that a new one plays unheard before that; and the same for the whole board when it starts.
const FADE: f32 = 0.01;
const WARM: f32 = 0.01;
const RISE: f32 = 0.05;
const SETTLE: f32 = 0.05;
/// Seconds in which the last of a pedal that broke dies away to a third.
const DIE: f32 = 0.002;
/// Seconds in which the limit at the output lets go again, to a third.
const LET_GO: f32 = 0.1;
/// Volts: a pedal that gave more than this and then a block of exact silence has started as new.
const CUT: f32 = 1e-3;
/// A tail has ended when it has been below this, in volts, for so many seconds: an echo is silent between two repeats.
const HUSH: f32 = 1e-5;
const GAP: f32 = 2.0;
/// As if it had been silent for hours: nothing has been played yet.
const NEVER: u32 = 1 << 30;

/// A pedal on its way to the audio thread, on it, or on its way back.
pub struct Pedal {
    pub id: u32,
    pub synth: Synth,
    /// The board's own switch, for a unit without a footswitch.
    pub on: bool,
    /// An echo or a reverb: switched off, it gets no more sound but is heard until what it has in it has died away. Hidden or moved, it goes as any other.
    rings: bool,
    /// For how many samples it has been silent while it rang out.
    hushed: u32,
    /// How much of the pedal is heard.
    wet: f32,
    /// How much of its input it gets; the rest goes past it. That rises and falls too: a sound that began at full inside an echo would be a click later on.
    feed: f32,
    /// Samples yet to play unheard.
    warm: u32,
    /// Not heard and not run: it costs nothing. What it had in it is forgotten.
    asleep: bool,
    /// It gave something absurd, and plays no more.
    pub broken: bool,
    /// The last it gave.
    last: [f32; 2],
    /// How far that was from its input when it broke or cut out, on the way to nothing.
    off: [f32; 2],
}

impl Pedal {
    fn lie_down(&mut self) {
        if !std::mem::replace(&mut self.asleep, true) { self.synth.stop() }
        (self.wet, self.feed, self.warm, self.hushed) = (0.0, 0.0, 0, 0);
    }
    /// What is left of where it was, dying away over what there is now.
    fn die_away(&mut self, l: &mut [f32], r: &mut [f32], rate: f32) {
        if self.off == [0.0; 2] { return }
        let k = (-1.0 / (DIE * rate)).exp();
        for (l, r) in l.iter_mut().zip(r) {
            *l += self.off[0];
            *r += self.off[1];
            self.off = self.off.map(|x| x * k);
        }
        if self.off.iter().all(|x| x.abs() < 1e-7) { self.off = [0.0; 2] }
    }
    fn sleep(mut self) -> Self {
        self.lie_down();
        self
    }
    pub fn new(id: u32, synth: Synth, on: bool, rings: bool) -> Self {
        Self { id, synth, on, rings, hushed: 0, wet: 0.0, feed: 0.0, warm: 0, asleep: true, broken: false, last: [0.0; 2], off: [0.0; 2] }
    }
}

/// What the main thread asks for. Each waits until the one before is done.
pub enum Order {
    Add(Pedal, usize),
    Take(u32),
    Move(u32, usize),
    Switch(u32, bool),
    /// These instead of all there are. The list has room for `MOST`.
    Open(Vec<Pedal>),
}

/// What comes back.
pub enum Back {
    One(Pedal),
    All(Vec<Pedal>),
}

/// An f32 that both threads may touch.
#[derive(Default)]
pub struct Number(AtomicU32);
impl Number {
    pub fn new(x: f32) -> Self { Self(AtomicU32::new(x.to_bits())) }
    pub fn get(&self) -> f32 { f32::from_bits(self.0.load(Relaxed)) }
    pub fn set(&self, x: f32) { self.0.store(x.to_bits(), Relaxed) }
    /// The largest since it was last taken.
    pub fn raise(&self, x: f32) { if x > self.get() { self.set(x) } }
    pub fn take(&self) -> f32 { f32::from_bits(self.0.swap(0, Relaxed)) }
}

/// Between the audio thread and the rest.
pub struct Link {
    pub orders: ArrayQueue<Order>,
    pub back: ArrayQueue<Back>,
    /// Pedals that broke, and pedals that went silent in the middle of a sound, as one does that has started itself as new.
    pub broken: ArrayQueue<u32>,
    pub cut: ArrayQueue<u32>,
    /// Channel messages for the pedals: a wah follows a foot controller.
    pub midi: ArrayQueue<[u8; 3]>,
    /// Which input is the guitar, and which outputs are left and right, counted from 0 over all the device has.
    pub input: AtomicU32,
    pub outputs: [AtomicU32; 2],
    /// Factors: from the interface's full scale to volts, and the volume.
    pub trim: Number,
    pub volume: Number,
    /// Whether the board is to be heard. Only the main thread sets it.
    pub sound: AtomicBool,
    /// The guard found our own sound coming back, and keeps it off until `opened` has grown.
    pub howled: AtomicBool,
    /// How many times the sound was turned on, and how many times something changed that may let our sound come back: then the guard believes nobody any more.
    pub opened: AtomicU32,
    pub changed: AtomicU32,
    /// Samples from the output to the input outside, as the devices say: how long the guard waits for its silence to come back.
    pub delay: AtomicU32,
    /// Samples that the output has been silent for, at the end of the last block, and blocks that were played.
    pub silent: AtomicU32,
    pub calls: AtomicU32,
    /// The loudest at each input as the device gives it, and at the output, since last taken; and the most that came out of the last pedal, if that was over 1 V.
    pub inputs: [Number; INPUTS],
    pub output: Number,
    pub over: Number,
    /// The most of a block's time that calculating one took, since last taken.
    pub load: Number,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            orders: ArrayQueue::new(4 * MOST), back: ArrayQueue::new(4 * MOST), broken: ArrayQueue::new(MOST), cut: ArrayQueue::new(MOST), midi: ArrayQueue::new(1024),
            input: AtomicU32::new(0), outputs: [AtomicU32::new(0), AtomicU32::new(1)], trim: Number::new(1.0), volume: Number::new(0.0),
            sound: AtomicBool::new(false), howled: AtomicBool::new(false),
            opened: AtomicU32::new(0), changed: AtomicU32::new(0), delay: AtomicU32::new(0), silent: AtomicU32::new(0), calls: AtomicU32::new(0),
            inputs: std::array::from_fn(|_| Number::default()), output: Number::default(), over: Number::default(), load: Number::default(),
        }
    }
}

impl Link {
    /// Which input is the guitar, and which outputs are left and right.
    pub fn route(&self) -> [u32; 3] {
        [self.input.load(Relaxed), self.outputs[0].load(Relaxed), self.outputs[1].load(Relaxed)]
    }
}

/// At another sample rate. Main thread, before the chain gets it.
pub fn tune(o: &mut Order, rate: f64) {
    match o {
        Order::Add(p, _) => p.synth.activate(rate),
        Order::Open(list) => list.iter_mut().for_each(|p| p.synth.activate(rate)),
        _ => {}
    }
}

/// A change that is under way.
enum Doing {
    Nothing,
    Taking(u32),
    Moving(u32, usize),
    Opening(Vec<Pedal>),
}

pub struct Chain {
    pedals: Vec<Pedal>,
    doing: Doing,
    guard: Guard,
    rate: f32,
    trim: f32,
    volume: f32,
    /// How far the board has faded in, and the samples it plays unheard before that.
    risen: f32,
    settle: u32,
    /// The switch for the sound, as a factor on its way.
    open: f32,
    /// The input and the outputs in use, and how much of the input is let in: others are taken when both ends are silent.
    route: [u32; 3],
    into: f32,
    /// The limit at the output: what came out of the last pedal, rising at once and falling slowly, and never under 1.
    over: f32,
    /// What `opened` and `changed` were when the guard last heard of it.
    opened: u32,
    changed: u32,
    /// As `Link::silent`.
    silent: u32,
    left: [f32; MAX_FRAMES],
    right: [f32; MAX_FRAMES],
    dry: [[f32; MAX_FRAMES]; 2],
    /// A pedal's `feed` in this block.
    fed: [f32; MAX_FRAMES],
    midi: [[u8; 3]; MAX_EVENTS],
}

impl Default for Chain {
    fn default() -> Self {
        Self {
            pedals: Vec::with_capacity(MOST), doing: Doing::Nothing, guard: Guard::new(48000.0), rate: 48000.0, trim: 0.0, volume: 0.0, risen: 0.0, settle: 0, open: 0.0,
            route: [0, 0, 1], into: 0.0, over: 1.0, opened: 0, changed: 0, silent: 0,
            left: [0.0; MAX_FRAMES], right: [0.0; MAX_FRAMES], dry: [[0.0; MAX_FRAMES]; 2], fed: [0.0; MAX_FRAMES], midi: [[0; 3]; MAX_EVENTS],
        }
    }
}

fn step(x: &mut f32, to: f32, by: f32) -> f32 {
    *x = if *x < to { (*x + by).min(to) } else { (*x - by).max(to) };
    *x
}

impl Chain {
    /// Main thread, while no output is open: everything starts at this rate, unheard at first. What was on its way in is still to come.
    pub fn start(&mut self, rate: f64, link: &Link) {
        self.rate = rate as f32;
        self.guard = Guard::new(self.rate);
        for p in &mut self.pedals {
            p.synth.stop();
            p.synth.activate(rate);
            p.asleep = true;
        }
        // those that were sent but never fetched
        for _ in 0..link.orders.len() {
            let Some(mut o) = link.orders.pop() else { break };
            tune(&mut o, rate);
            let _ = link.orders.push(o);
        }
        if let Doing::Opening(list) = &mut self.doing { list.iter_mut().for_each(|p| p.synth.activate(rate)) }
        (self.risen, self.open, self.into, self.over) = (0.0, 0.0, 0.0, 1.0);
        self.settle = (SETTLE * self.rate) as u32;
        self.route = link.route();
        self.silent = NEVER;
        link.silent.store(NEVER, Release);
    }

    /// The input and the outputs for the next block. Others than before come in where there is silence on both sides of the change.
    pub fn route(&mut self, link: &Link) -> [u32; 3] {
        let want = link.route();
        if want != self.route && self.into == 0.0 && (self.risen == 0.0 || self.open == 0.0) {
            self.route = want;
            (self.risen, self.settle) = (0.0, (SETTLE * self.rate) as u32);
        }
        self.route
    }

    pub fn rate(&self) -> f64 {
        self.rate as f64
    }

    /// The pedals in the order of the sound.
    #[cfg(test)]
    pub fn order(&self) -> Vec<u32> {
        self.pedals.iter().map(|p| p.id).collect()
    }

    /// Main thread, while no output is open: all of them, stopped.
    pub fn empty(&mut self) -> Vec<Pedal> {
        let mut all = std::mem::replace(&mut self.pedals, Vec::with_capacity(MOST));
        all.iter_mut().for_each(Pedal::lie_down);
        if let Doing::Opening(list) = std::mem::replace(&mut self.doing, Doing::Nothing) { all.extend(list) }
        all
    }

    fn place(&self, id: u32) -> Option<usize> {
        self.pedals.iter().position(|p| p.id == id)
    }

    fn enter(&mut self, mut p: Pedal, at: usize) {
        (p.wet, p.feed) = (0.0, 0.0);
        if !p.asleep { p.warm = (WARM * self.rate) as u32 }
        self.pedals.insert(at.min(self.pedals.len()), p);
    }

    /// Between two blocks: ends the change that has faded out, and begins the next.
    fn turn(&mut self, link: &Link) {
        let gone = |c: &Self, id| c.place(id).filter(|&i| c.pedals[i].wet == 0.0);
        match std::mem::replace(&mut self.doing, Doing::Nothing) {
            Doing::Taking(id) => match gone(self, id) {
                Some(i) => {
                    let p = self.pedals.remove(i).sleep();
                    let _ = link.back.push(Back::One(p)); // there is room for all there can be
                }
                None => self.doing = Doing::Taking(id),
            },
            Doing::Moving(id, to) => match gone(self, id) {
                Some(i) => {
                    let p = self.pedals.remove(i);
                    self.enter(p, to);
                }
                None => self.doing = Doing::Moving(id, to),
            },
            Doing::Opening(mut list) if self.risen == 0.0 => {
                std::mem::swap(&mut list, &mut self.pedals);
                list.iter_mut().for_each(|p| p.lie_down());
                let _ = link.back.push(Back::All(list));
                (self.risen, self.settle) = (0.0, (SETTLE * self.rate) as u32);
            }
            other => self.doing = other,
        }
        while matches!(self.doing, Doing::Nothing) && let Some(o) = link.orders.pop() {
            match o {
                Order::Add(p, at) if self.pedals.len() < MOST => self.enter(p, at),
                Order::Add(p, _) => { let _ = link.back.push(Back::One(p)); }
                Order::Switch(id, on) => if let Some(i) = self.place(id) { self.pedals[i].on = on },
                Order::Take(id) => if self.place(id).is_some() { self.doing = Doing::Taking(id) },
                Order::Move(id, to) => if self.place(id).is_some() { self.doing = Doing::Moving(id, to) },
                Order::Open(list) => self.doing = Doing::Opening(list),
            }
        }
    }

    /// One pedal, in place.
    fn play(&mut self, i: usize, n: usize, events: usize, link: &Link) {
        let (by, leaving) = (1.0 / (FADE * self.rate), matches!(self.doing, Doing::Taking(id) | Doing::Moving(id, _) if id == self.pedals[i].id));
        let p = &mut self.pedals[i];
        let (l, r) = (&mut self.left[..n], &mut self.right[..n]);
        let (feed, want) = (if leaving || !p.on { 0.0 } else { 1.0 }, if leaving || !p.on && !p.rings { 0.0 } else { 1.0 });
        if p.broken {
            p.die_away(l, r, self.rate);
            p.wet = 0.0;
            return;
        }
        if want == 0.0 && p.wet == 0.0 || !p.on && (p.asleep || p.hushed as f32 > GAP * self.rate) {
            // the sound passes, and a knob turned meanwhile still reaches it
            p.lie_down();
            p.synth.flush();
            p.die_away(l, r, self.rate);
            return;
        }
        if std::mem::take(&mut p.asleep) {
            p.synth.start();
            p.warm = (WARM * self.rate) as u32;
        }
        let [dl, dr] = &mut self.dry;
        let (dl, dr) = (&mut dl[..n], &mut dr[..n]);
        dl.copy_from_slice(l);
        dr.copy_from_slice(r);
        let whole = p.wet == 1.0 && want == 1.0 && p.feed == 1.0 && feed == 1.0;
        if !whole {
            for (f, (l, r)) in self.fed.iter_mut().zip(l.iter_mut().zip(r.iter_mut())) {
                *f = step(&mut p.feed, feed, by);
                (*l, *r) = (*l * *f, *r * *f);
            }
        }
        p.synth.process(&self.midi[..events], l, r);
        // exact silence in the middle of a sound: it has started itself as new. Then it dies away instead, and comes back as a new pedal does
        let nothing = |x: &[f32]| x.iter().all(|x| *x == 0.0);
        if n > 8 && p.wet > 0.0 && p.last.iter().any(|x| x.abs() > CUT) && nothing(l) && nothing(r) && !(nothing(dl) && nothing(dr)) {
            (p.wet, p.feed, p.warm) = (0.0, 0.0, (WARM * self.rate) as u32);
            p.off = [p.last[0] - dl[0], p.last[1] - dr[0]];
            l.copy_from_slice(dl);
            r.copy_from_slice(dr);
            p.die_away(l, r, self.rate);
            p.last = [l[n - 1], r[n - 1]];
            let _ = link.cut.push(p.id);
            return;
        }
        let right = |x: f32| x.abs() <= door::MOST; // also not if it isn't a number
        let good = l.iter().zip(r.iter()).position(|(a, b)| !(right(*a) && right(*b))).unwrap_or(n);
        if !p.on { p.hushed = if l.iter().chain(r.iter()).all(|x| x.abs() < HUSH) { p.hushed + n as u32 } else { 0 } } else { p.hushed = 0 }
        if !whole {
            for k in 0..good {
                let w = if p.warm > 0 { p.warm -= 1; p.wet } else { step(&mut p.wet, want, by) };
                let past = 1.0 - w * self.fed[k];
                l[k] = dl[k] * past + w * l[k];
                r[k] = dr[k] * past + w * r[k];
            }
        }
        if good < n {
            // what it was away from its input dies away, and that is the last of it
            if good > 0 { p.last = [l[good - 1], r[good - 1]] }
            p.off = [p.last[0] - dl[good], p.last[1] - dr[good]];
            (p.broken, p.wet) = (true, 0.0);
            l[good..].copy_from_slice(&dl[good..]);
            r[good..].copy_from_slice(&dr[good..]);
            p.die_away(&mut l[good..], &mut r[good..], self.rate);
            let _ = link.broken.push(p.id);
            return;
        }
        p.die_away(l, r, self.rate);
        p.last = [l[n - 1], r[n - 1]];
    }

    /// Plays one block, of `MAX_FRAMES` at most: `guitar` as the device gives it. What `out` gets is within the volume.
    pub fn render(&mut self, link: &Link, guitar: &[f32], out: [&mut [f32]; 2]) {
        let n = guitar.len();
        if n == 0 { return }
        self.turn(link);
        let mut events = 0;
        while events < MAX_EVENTS && let Some(m) = link.midi.pop() {
            self.midi[events] = m;
            events += 1;
        }
        let slow = 1.0 - (-1.0 / (0.01 * self.rate)).exp();
        let (fast, rise) = (1.0 / (FADE * self.rate), 1.0 / (RISE * self.rate));
        let trim = link.trim.get();
        let elsewhere = link.route() != self.route;
        for (k, x) in guitar.iter().enumerate() {
            self.trim += slow * (trim - self.trim);
            self.left[k] = x * self.trim * step(&mut self.into, if elsewhere { 0.0 } else { 1.0 }, fast);
        }
        door::let_in(&mut self.left[..n]);
        self.right[..n].copy_from_slice(&self.left[..n]);
        for i in 0..self.pedals.len() { self.play(i, n, events, link) }

        let away = elsewhere || matches!(self.doing, Doing::Opening(_));
        let sound = link.sound.load(Acquire);
        let (opened, changed) = (link.opened.load(Acquire), link.changed.load(Acquire));
        if std::mem::replace(&mut self.opened, opened) != opened {
            if self.guard.is_shut() { self.open = 0.0 }
            self.guard.open();
        }
        if std::mem::replace(&mut self.changed, changed) != changed { self.guard.doubt() }
        self.guard.delay(link.delay.load(Relaxed));
        let volume = link.volume.get();
        let let_go = (-1.0 / (LET_GO * self.rate)).exp();
        let (mut peak, mut over) = (0.0_f32, 0.0_f32);
        let [a, b] = out;
        for k in 0..n {
            self.volume += slow * (volume - self.volume);
            if self.settle > 0 { self.settle -= 1 } else { step(&mut self.risen, if away { 0.0 } else { 1.0 }, if away { fast } else { rise }); }
            step(&mut self.open, sound as u32 as f32, if sound { rise } else { fast });
            // the limit comes before the volume, so that the volume is the loudest that can come out
            let most = self.left[k].abs().max(self.right[k].abs());
            self.over = (1.0 + (self.over - 1.0) * let_go).max(most);
            let g = self.volume * self.risen * self.open;
            let asks = self.guard.gain();
            (a[k], b[k]) = ((self.left[k] / self.over).clamp(-1.0, 1.0) * g, (self.right[k] / self.over).clamp(-1.0, 1.0) * g);
            if self.guard.hear(guitar[k], [a[k], b[k]], most / self.over) { link.howled.store(true, Release) }
            (a[k], b[k]) = (a[k] * asks, b[k] * asks);
            let loud = a[k].abs().max(b[k].abs());
            peak = peak.max(loud);
            over = over.max(self.over);
            self.silent = if loud == 0.0 { self.silent.saturating_add(1) } else { 0 };
        }
        link.output.raise(peak);
        if over > 1.0 { link.over.raise(over) }
        link.silent.store(self.silent, Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_way_in_or_out_is_taken_when_both_ends_are_silent() {
        let link = Link::default();
        for (into, risen, open, goes) in [(0.0, 0.0, 1.0, true), (0.0, 1.0, 0.0, true), (0.1, 0.0, 0.0, false), (0.0, 0.1, 0.1, false)] {
            link.input.store(0, Relaxed);
            let mut c = Chain::default();
            c.start(48000.0, &link);
            (c.into, c.risen, c.open) = (into, risen, open);
            link.input.store(1, Relaxed);
            assert_eq!(c.route(&link)[0] == 1, goes, "{into}, {risen}, {open}");
        }
    }
}
