//! The audio thread's part: the guitar goes in as one channel, through the pedals in their order, and comes out as two.
//!
//! Nothing here allocates, locks or waits. Pedals come and go in queues of a fixed size, already made and started elsewhere. One change is made at a time, at
//! the pedal that changes: it fades to its input and back while the others play on. A pedal can't play in two chains at once, so a new chain is never faded over
//! an old one, except when another board is opened: then the sound goes out and comes back.

use crate::guard::Guard;
use crossbeam_queue::ArrayQueue;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::*};
use synth_host::clap::{MAX_EVENTS, MAX_FRAMES, Synth};

/// On one board.
pub const MOST: usize = 32;
/// Inputs whose level is measured, for the player to pick one.
pub const INPUTS: usize = 64;
/// Seconds that a pedal takes to fade in or out; that a new one plays unheard before that; and the same for the whole board when it starts.
const FADE: f32 = 0.01;
const WARM: f32 = 0.01;
const RISE: f32 = 0.05;
const SETTLE: f32 = 0.05;
/// Seconds in which the last of a pedal that broke dies away to a third.
const DIE: f32 = 0.002;
/// A tail has ended when it has been below this, in volts, for so many seconds: an echo is silent between two repeats.
const HUSH: f32 = 1e-5;
const GAP: f32 = 2.0;
/// Volts. No pedal gives as much as that while it is right.
const MAD: f32 = 1000.0;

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
    /// It gave something that isn't a number, or is absurd, and plays no more.
    pub broken: bool,
    /// The last it gave; when it has broken, how far that is from its input, on the way to nothing.
    last: [f32; 2],
}

impl Pedal {
    fn lie_down(&mut self) {
        if !std::mem::replace(&mut self.asleep, true) { self.synth.stop() }
        (self.wet, self.feed, self.warm, self.hushed) = (0.0, 0.0, 0, 0);
    }
    fn sleep(mut self) -> Self {
        self.lie_down();
        self
    }
    pub fn new(id: u32, synth: Synth, on: bool, rings: bool) -> Self {
        Self { id, synth, on, rings, hushed: 0, wet: 0.0, feed: 0.0, warm: 0, asleep: true, broken: false, last: [0.0; 2] }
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
    /// Pedals that broke.
    pub broken: ArrayQueue<u32>,
    /// Channel messages for the pedals: a wah follows a foot controller.
    pub midi: ArrayQueue<[u8; 3]>,
    /// Which input is the guitar, and which outputs are left and right, counted from 0 over all the device has.
    pub input: AtomicU32,
    pub outputs: [AtomicU32; 2],
    /// Factors: from the interface's full scale to volts, and the volume.
    pub trim: Number,
    pub volume: Number,
    /// Whether the board is heard. The guard turns it off too.
    pub sound: AtomicBool,
    /// The guard found our own sound coming back.
    pub howled: AtomicBool,
    /// The loudest at each input as the device gives it, and at the output, since last taken.
    pub inputs: [Number; INPUTS],
    pub output: Number,
    /// The most of a block's time that calculating one took, since last taken.
    pub load: Number,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            orders: ArrayQueue::new(4 * MOST), back: ArrayQueue::new(4 * MOST), broken: ArrayQueue::new(MOST), midi: ArrayQueue::new(1024),
            input: AtomicU32::new(0), outputs: [AtomicU32::new(0), AtomicU32::new(1)], trim: Number::new(1.0), volume: Number::new(0.0),
            sound: AtomicBool::new(false), howled: AtomicBool::new(false),
            inputs: std::array::from_fn(|_| Number::default()), output: Number::default(), load: Number::default(),
        }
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
            match &mut o {
                Order::Add(p, _) => p.synth.activate(rate),
                Order::Open(list) => list.iter_mut().for_each(|p| p.synth.activate(rate)),
                _ => {}
            }
            let _ = link.orders.push(o);
        }
        if let Doing::Opening(list) = &mut self.doing { list.iter_mut().for_each(|p| p.synth.activate(rate)) }
        (self.risen, self.open) = (0.0, 0.0);
        self.settle = (SETTLE * self.rate) as u32;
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
            if p.last != [0.0; 2] {
                let k = (-1.0 / (DIE * self.rate)).exp();
                for (l, r) in l.iter_mut().zip(r) {
                    *l += p.last[0];
                    *r += p.last[1];
                    p.last = p.last.map(|x| x * k);
                }
                if p.last.iter().all(|x| x.abs() < 1e-7) { p.last = [0.0; 2] }
            }
            p.wet = 0.0;
            return;
        }
        if want == 0.0 && p.wet == 0.0 || !p.on && (p.asleep || p.hushed as f32 > GAP * self.rate) {
            // the sound passes, and a knob turned meanwhile still reaches it
            p.lie_down();
            p.synth.flush();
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
        let right = |x: f32| x.abs() < MAD; // also not if it isn't a number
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
            p.last = [p.last[0] - dl[good], p.last[1] - dr[good]];
            (p.broken, p.wet) = (true, 0.0);
            let k = (-1.0 / (DIE * self.rate)).exp();
            for i in good..n {
                (l[i], r[i]) = (dl[i] + p.last[0], dr[i] + p.last[1]);
                p.last = p.last.map(|x| x * k);
            }
            let _ = link.broken.push(p.id);
            return;
        }
        p.last = [l[n - 1], r[n - 1]];
    }

    /// Plays one block, of `MAX_FRAMES` at most: `guitar` as the device gives it. What `out` gets is within 1.
    pub fn render(&mut self, link: &Link, guitar: &[f32], out: [&mut [f32]; 2]) {
        let n = guitar.len();
        self.turn(link);
        let mut events = 0;
        while events < MAX_EVENTS && let Some(m) = link.midi.pop() {
            self.midi[events] = m;
            events += 1;
        }
        let slow = 1.0 - (-1.0 / (0.01 * self.rate)).exp();
        let trim = link.trim.get();
        for (k, x) in guitar.iter().enumerate() {
            self.trim += slow * (trim - self.trim);
            let x = if x.is_finite() { x * self.trim } else { 0.0 };
            (self.left[k], self.right[k]) = (x, x);
        }
        for i in 0..self.pedals.len() { self.play(i, n, events, link) }

        let opening = matches!(self.doing, Doing::Opening(_));
        let sound = link.sound.load(Relaxed);
        // somebody has turned it on again
        if sound && self.guard.is_shut() { self.guard = Guard::new(self.rate) }
        let (fast, rise) = (1.0 / (FADE * self.rate), 1.0 / (RISE * self.rate));
        let volume = link.volume.get();
        let mut peak = 0.0_f32;
        let [a, b] = out;
        for k in 0..n {
            self.volume += slow * (volume - self.volume);
            if self.settle > 0 { self.settle -= 1 } else { step(&mut self.risen, if opening { 0.0 } else { 1.0 }, if opening { fast } else { rise }); }
            step(&mut self.open, sound as u32 as f32, if sound { rise } else { fast });
            let g = self.volume * self.risen * self.open * self.guard.gain();
            (a[k], b[k]) = ((self.left[k] * g).clamp(-1.0, 1.0), (self.right[k] * g).clamp(-1.0, 1.0));
            if self.guard.hear(guitar[k], a[k].abs().max(b[k].abs())) {
                link.sound.store(false, Relaxed);
                link.howled.store(true, Release);
                self.open = 0.0; // the guard has it silent already
            }
            peak = peak.max((self.left[k] * g).abs()).max((self.right[k] * g).abs());
        }
        link.output.raise(peak);
    }
}
