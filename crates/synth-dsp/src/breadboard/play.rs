//! The two ends of a change: who makes it, and who plays on meanwhile.
use super::{
    Change, Fault, Kind, List, Report, Why,
    build::{Built, Rest, build, loudness, rest},
};
use crate::steps::Written;
use std::sync::{Arc, Mutex, atomic::{AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}}};

/// The new circuit first runs unheard, so that what jumps in it has gone by the time it is heard; then one fades into the other. In seconds.
const RUN_IN: f64 = 0.005;
const FADE: f64 = 0.02;
/// Back from one that fails: there isn't much to be heard of it.
const BACK: f64 = 0.002;
/// So many steps are counted together before a circuit is judged, and at most so many of them may be missed.
const WATCH: usize = 4096;
const MISSED: usize = WATCH / 50;
/// Sums that a step may take in the trial, if the board isn't told otherwise: nearly half of a core for a chord in stereo at 384 kHz. And how many times that while it plays, where loud and
/// bright sound takes more than the trial does.
const DEAREST: f64 = 450.0;
const LATER: f64 = 2.0;

/// What lies between the two threads: at most one circuit each way. Neither waits for the other.
struct Post<const N: usize> {
    /// To be played, and done with: only the board frees one.
    new: Mutex<Option<Box<Built<N>>>>,
    done: Mutex<Option<Box<Built<N>>>>,
    /// The numbers of the circuit that sounds, or is about to, and of the one before.
    playing: [AtomicU32; 2],
    /// That of the last one that failed, 0 for none, and how many times too dear it was, or 0, as the bits of an f32.
    fell: [AtomicU32; 2],
    /// How much is left of each pot, as the bits of an f64: where the player has them, and the board solves by.
    turns: Vec<AtomicU64>,
}

/// Where changes are made. It belongs to the panel, or to a thread that works for it.
pub struct Board<const N: usize> {
    stock: List,
    /// What was changed in the circuits that sound or may come back, by their numbers. The last is the latest.
    made: Vec<(u32, Vec<(String, Change)>)>,
    rate: f64,
    written: Option<Written<N>>,
    dearest: f64,
    /// Whether every circuit is brought to the loudness of the stock circuit; and how loud that one played the trial, with the knobs as they were then.
    even: bool,
    stock_loud: Option<(Vec<f64>, f64)>,
    post: Arc<Post<N>>,
}

impl<const N: usize> Board<N> {
    /// `changes`: a project's, so that it begins with them; what can't be played of these is left out, and told. `turns`: how much of each pot of the list is left, from 0 to 1.
    /// `written`: code for the stock circuit. `even`: whether a change is brought to the loudness of the stock circuit.
    pub fn new(stock: List, mut changes: Vec<(String, Change)>, turns: &[f64], rate: f64, written: Option<Written<N>>, even: bool) -> Result<(Self, Player<N>, Vec<Fault>), Fault> {
        assert_eq!(stock.parts.iter().filter(|p| matches!(p.kind, Kind::Pot(_))).count(), turns.len());
        let mut faults = vec![];
        let mut first = loop {
            match build(&stock, &changes, turns, rate, written, DEAREST) {
                Ok(first) => break first,
                Err(fault) if changes.is_empty() => return Err(fault),
                Err(fault) => {
                    let all = changes.len();
                    changes.retain(|c| c.0 != fault.part);
                    if changes.len() == all { changes.clear() }
                    faults.push(fault);
                }
            }
        };
        let post = Arc::new(Post {
            new: Mutex::new(None), done: Mutex::new(None), playing: [0, 0].map(AtomicU32::new), fell: [0, 0].map(AtomicU32::new), turns: turns.iter().map(|x| AtomicU64::new(x.to_bits())).collect(),
        });
        // the first lock may take memory
        drop((post.new.lock(), post.done.lock()));
        let mut board = Self { stock, made: vec![(0, changes)], rate, written, dearest: DEAREST, even, stock_loud: None, post: post.clone() };
        first.level = board.level(turns, first.report.loud);
        let steps = |seconds: f64| (seconds * rate) as usize;
        let player = Player {
            now: Box::new(first), last: None, waste: None, going: Going::Steady, at: 0, heard: 1.0, turns: turns.into(), post, run_in: steps(RUN_IN), fade: steps(FADE), back: steps(BACK),
            watched: Watched::default(),
        };
        Ok((board, player, faults))
    }
    pub fn stock(&self) -> &List {
        &self.stock
    }
    pub fn changes(&self) -> &[(String, Change)] {
        &self.made.last().unwrap().1
    }
    /// The most sums that a step of the solver may take, as `Report::sums` counts them for one that goes by lists; twice as many by written code, as measured with the Rat.
    pub fn dearest(&mut self, sums: f64) {
        self.dearest = sums;
    }
    /// What brings a circuit that played the trial this loud to the loudness that the stock circuit has with the same knobs.
    fn level(&mut self, turns: &[f64], loud: f64) -> f64 {
        if !self.even { return 1.0 }
        if self.stock_loud.as_ref().is_none_or(|s| s.0 != turns) { self.stock_loud = loudness::<N>(&self.stock, turns, self.rate, self.written).map(|loud| (turns.into(), loud)) }
        self.stock_loud.as_ref().map_or(1.0, |stock| (stock.1 / loud.max(1e-9)).clamp(0.05, 20.0))
    }
    /// Where one of the circuits that are remembered rests.
    fn rest(&self, number: u32, turns: &[f64]) -> Option<Rest> {
        let changes = &self.made.iter().find(|m| m.0 == number)?.1;
        rest(&self.stock.wired(changes).ok()?, turns)
    }
    /// One more change. If it can't be played nothing happens, but for what is told.
    pub fn change(&mut self, part: &str, change: Change) -> Result<Report, Fault> {
        let mut all = self.changes().to_vec();
        let added = all.iter().any(|(name, c)| name == part && matches!(c, Change::Add(..)));
        all.retain(|(name, old)| name != part || match (&change, old) {
            // a part that was added and is taken out again leaves nothing
            (Change::Out, _) if added => false,
            (Change::Be(_), Change::Be(_)) | (Change::Out | Change::Bridged, Change::Out | Change::Bridged) => false,
            (Change::Move(a, _), Change::Move(b, _)) => a != b,
            _ => true,
        });
        if !(added && change == Change::Out) { all.push((part.into(), change)) }
        self.set(all)
    }
    /// A part as it was.
    pub fn restore(&mut self, part: &str) -> Result<Report, Fault> {
        self.set(self.changes().iter().filter(|c| c.0 != part).cloned().collect())
    }
    /// All changes at once: a project's, a ready-made modification's, or none.
    pub fn set(&mut self, changes: Vec<(String, Change)>) -> Result<Report, Fault> {
        let turns: Vec<f64> = self.post.turns.iter().map(|x| f64::from_bits(x.load(Relaxed))).collect();
        let mut built = build(&self.stock, &changes, &turns, self.rate, self.written, self.dearest)?;
        built.level = self.level(&turns, built.report.loud);
        if !changes.is_empty() { built.most = LATER * self.dearest }
        let report = built.report;
        built.number = self.made.last().unwrap().0 + 1;
        // one that was never taken is freed here, and so is what came back. With nothing to take, the player goes on with what it has while its rest is worked out
        drop(self.post.done.lock().unwrap().take());
        drop(self.post.new.lock().unwrap().take());
        let [playing, before] = [0, 1].map(|i| self.post.playing[i].load(Acquire));
        built.left = self.rest(playing, &turns).map(|rest| (playing, rest));
        self.made.retain(|m| m.0 == playing || m.0 == before);
        self.made.push((built.number, changes));
        *self.post.new.lock().unwrap() = Some(Box::new(built));
        Ok(report)
    }
    /// To be asked now and then: whether the player had to go back to the circuit before, after it had sounded for a while. The changes are then that one's.
    pub fn fell_back(&mut self) -> Option<Fault> {
        drop(self.post.done.lock().unwrap().take());
        let failed = self.post.fell[0].swap(0, Acquire);
        // a later change is on its way already, or there is none
        if failed == 0 || failed != self.made.last().unwrap().0 { return None }
        let times = f32::from_bits(self.post.fell[1].load(Relaxed));
        let playing = self.post.playing[0].load(Acquire);
        let left = self.made.iter().find(|m| m.0 == playing).map(|m| m.1.clone()).unwrap_or_default();
        let part = self.changes().iter().rev().find(|c| !left.contains(c)).map_or(String::new(), |c| c.0.clone());
        self.made.last_mut().unwrap().1 = left;
        Some(Fault { part, why: if times > 0.0 { Why::TooDear(times as f64) } else { Why::Unsteady } })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Going { Steady, Over, Back }
#[derive(Clone, Copy, Default)]
struct Watched { steps: usize, rounds: usize, slow_rounds: usize, missed: usize }

/// What sounds. It takes and frees no memory.
pub struct Player<const N: usize> {
    now: Box<Built<N>>,
    /// The one before, which is still heard while they change over, and is kept in case the new one fails.
    last: Option<Box<Built<N>>>,
    /// On its way back to the board.
    waste: Option<Box<Built<N>>>,
    going: Going,
    at: usize,
    /// How much of `now` is heard, and the rest is `last`.
    heard: f64,
    turns: Vec<f64>,
    post: Arc<Post<N>>,
    run_in: usize,
    fade: usize,
    back: usize,
    watched: Watched,
}

impl<const N: usize> Player<N> {
    /// Before each block: looks whether there is a new circuit.
    pub fn begin(&mut self) {
        if let Some(waste) = self.waste.take() {
            match self.post.done.try_lock() { Ok(mut done) if done.is_none() => *done = Some(waste), _ => self.waste = Some(waste) }
        }
        if self.going != Going::Steady || self.waste.is_some() { return }
        let Ok(mut post) = self.post.new.try_lock() else { return };
        let Some(mut new) = post.take() else { return };
        // before the lock goes: the board counts on it
        self.post.playing[1].store(self.now.number, Relaxed);
        self.post.playing[0].store(new.number, Release);
        for (i, share) in self.turns.iter().enumerate() { new.turn(i, *share) }
        new.carry(&self.now);
        self.waste = self.last.replace(std::mem::replace(&mut self.now, new));
        (self.going, self.at, self.heard, self.watched) = (Going::Over, 0, 0.0, self.watch());
    }
    /// How much of a pot is left, from 0 to 1.
    pub fn turn(&mut self, pot: usize, share: f64) {
        if std::mem::replace(&mut self.turns[pot], share) == share { return }
        self.post.turns[pot].store(share.to_bits(), Relaxed);
        self.now.turn(pot, share);
        if self.going != Going::Steady && let Some(last) = &mut self.last { last.turn(pot, share) }
    }
    /// One step of the solver: volts at the jack, and what comes out.
    #[inline]
    pub fn process(&mut self, x: [f64; N]) -> [f64; N] {
        let mut y = self.now.sound(x);
        self.watched.steps += 1;
        self.watched.rounds += self.now.steps.rounds;
        if self.watched.steps == WATCH { self.judge() }
        if self.going == Going::Steady { return y }
        self.change_over(x, &mut y);
        y
    }
    #[inline(never)]
    fn change_over(&mut self, x: [f64; N], y: &mut [f64; N]) {
        let Some(last) = &mut self.last else { self.going = Going::Steady; return };
        let other = last.sound(x);
        self.at += 1;
        let (start, long) = if self.going == Going::Over { (self.run_in, self.fade) } else { (0, self.back) };
        let far = (self.at.saturating_sub(start) as f64 / long as f64).min(1.0);
        let share = 0.5 - 0.5 * (std::f64::consts::PI * far).cos();
        let of_now = if self.going == Going::Over { share } else { self.heard * (1.0 - share) };
        for (y, other) in y.iter_mut().zip(other) { *y = of_now * *y + (1.0 - of_now) * other }
        if self.going == Going::Over { self.heard = of_now }
        if far < 1.0 { return }
        if self.going == Going::Back {
            if let Some(good) = self.last.take() { self.waste = Some(std::mem::replace(&mut self.now, good)) }
            self.watched = self.watch();
        }
        (self.going, self.heard) = (Going::Steady, 1.0);
    }
    fn watch(&self) -> Watched {
        Watched { steps: 0, rounds: 0, slow_rounds: self.now.steps.slow_rounds, missed: self.now.steps.missed }
    }
    /// Whether the circuit is one that can't be followed, or not in time. Then the one before comes back.
    #[cold]
    fn judge(&mut self) {
        let now = self.watch();
        let was = std::mem::replace(&mut self.watched, now);
        let sums = self.now.sums(was.steps, was.rounds, now.slow_rounds - was.slow_rounds);
        let times = self.now.too_dear(sums, self.now.most);
        if now.missed - was.missed <= MISSED * N && times.is_none() { return }
        // while they change over, `waste` may still hold the one before
        if self.going == Going::Back || self.waste.is_some() { return }
        let Some(last) = &mut self.last else { return };
        for (i, share) in self.turns.iter().enumerate() { last.turn(i, *share) }
        // it has stood still since it faded out
        if self.going == Going::Steady { last.carry(&self.now) }
        (self.going, self.at) = (Going::Back, 0);
        self.post.playing[0].store(last.number, Release);
        self.post.fell[1].store(times.map_or(0.0, |x| x as f32).to_bits(), Relaxed);
        self.post.fell[0].store(self.now.number, Release);
    }
    /// For a test: as if the circuit that sounds missed too many samples from now on.
    #[cfg(test)]
    pub(super) fn spoil(&mut self) {
        self.watched.missed = self.now.steps.missed;
        self.now.steps.missed += 2 * MISSED * N;
    }
    /// Forgets all sound.
    pub fn clear(&mut self) {
        self.now.clear();
        if self.going == Going::Over { self.at = self.run_in + self.fade }
        if let Some(last) = &mut self.last { last.clear() }
    }
}
