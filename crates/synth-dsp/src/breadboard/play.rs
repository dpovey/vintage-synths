//! The two ends of a change: who makes it, and who plays on meanwhile.
use super::{
    Change, Fault, Kind, List, Report, Why,
    build::{Built, Rest, as_many_as_play, build, loudness, rest, stock, suspect},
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
/// Sums that a step may take in the trial, if the board isn't told otherwise: nearly half of a core for a chord in stereo at 384 kHz.
const DEAREST: f64 = 450.0;
/// A circuit is known to be good when it has stood up to this for so many watches, a quarter of a second at 384 kHz, in each of which the sound came to so many volts.
const STOOD: usize = 24;
const LOUD: f64 = 0.2;
/// So many circuits can be on their way back at once: one that is no longer kept, and two that failed one after the other.
const WAYS: usize = 4;

type Waste<const N: usize> = [Option<Box<Built<N>>>; WAYS];
/// For each circuit by its number where it rests, and when that was worked out.
type Rests = Vec<(u32, Option<(u32, Rest)>)>;

/// What lies between the two threads. Neither waits for the other.
struct Post<const N: usize> {
    /// To be played, and done with: only the board frees one.
    new: Mutex<Option<Box<Built<N>>>>,
    done: Mutex<Waste<N>>,
    /// The numbers of the circuit that sounds, or is about to, of the one before, and of the one that is known to be good.
    playing: [AtomicU32; 3],
    /// That of the latest one that failed, 0 for none, and how many times too dear it was, or 0, as the bits of an f32.
    fell: [AtomicU32; 2],
    /// How much is left of each pot, as the bits of an f64: where the player has them, and the board solves by.
    turns: Vec<AtomicU64>,
    /// What `Board::rest_here` worked out. The player takes it, and leaves what it had instead.
    rests: Mutex<Rests>,
}

/// Where changes are made. It belongs to the panel, or to a thread that works for it.
pub struct Board<const N: usize> {
    stock: List,
    /// What was changed in the circuits that sound or may come back, by their numbers. The last is the one that sounds or is about to. The stock circuit always stays: its number is 0.
    made: Vec<(u32, Vec<(String, Change)>)>,
    /// The last number that was given to a circuit, or to a time when the rests were worked out.
    count: u32,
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
    pub fn new(list: List, changes: Vec<(String, Change)>, turns: &[f64], rate: f64, written: Option<Written<N>>, even: bool) -> Result<(Self, Player<N>, Vec<Fault>), Fault> {
        assert_eq!(list.parts.iter().filter(|p| matches!(p.kind, Kind::Pot(_))).count(), turns.len());
        let (mut first, changes, faults) = as_many_as_play::<N>(&list, changes, turns, rate, written, DEAREST)?;
        let post = Arc::new(Post {
            new: Mutex::new(None), done: Mutex::new([const { None }; WAYS]), playing: [0; 3].map(AtomicU32::new), fell: [0; 2].map(AtomicU32::new), turns: turns.iter().map(|x| AtomicU64::new(x.to_bits())).collect(),
            rests: Mutex::new(vec![]),
        });
        // the first lock may take memory
        drop((post.new.lock(), post.done.lock(), post.rests.lock()));
        let mut board = Self { stock: list, made: vec![(0, vec![])], count: 0, rate, written, dearest: DEAREST, even, stock_loud: None, post: post.clone() };
        first.level = board.level(turns, first.report.loud);
        // a project begins with a circuit that nobody has heard yet, so the stock one waits beside it
        let mut waits = None;
        if !changes.is_empty() {
            board.count = 1;
            first.number = 1;
            first.others = board.rests(turns);
            post.playing[0].store(1, Relaxed);
            board.made.push((1, changes));
            waits = Some(Box::new(stock(&board.stock, turns, rate, written)?));
        }
        let steps = |seconds: f64| (seconds * rate) as usize;
        let player = Player {
            now: Box::new(first), last: None, good: None, stock: waits, waste: [const { None }; WAYS], going: Going::Steady, at: 0, heard: 1.0, turns: turns.into(), post,
            run_in: steps(RUN_IN), fade: steps(FADE), back: steps(BACK), watched: Watched::default(), worked: [0.0; 2],
        };
        Ok((board, player, faults))
    }
    pub fn stock(&self) -> &List {
        &self.stock
    }
    pub fn changes(&self) -> &[(String, Change)] {
        &self.made.last().unwrap().1
    }
    /// The most sums that a step of the solver may take, as `Report::sums` counts them for one that goes by lists. Written code may take two and a half times as many, in the same time.
    pub fn dearest(&mut self, sums: f64) {
        self.dearest = sums;
    }
    /// What brings a circuit that played the trial this loud to the loudness that the stock circuit has with the same knobs.
    fn level(&mut self, turns: &[f64], loud: f64) -> f64 {
        if !self.even { return 1.0 }
        if self.stock_loud.as_ref().is_none_or(|s| s.0 != turns) { self.stock_loud = loudness::<N>(&self.stock, turns, self.rate, self.written).map(|loud| (turns.into(), loud)) }
        self.stock_loud.as_ref().map_or(1.0, |stock| (stock.1 / loud.max(1e-9)).clamp(0.05, 20.0))
    }
    fn turns(&self) -> Vec<f64> {
        self.post.turns.iter().map(|x| f64::from_bits(x.load(Relaxed))).collect()
    }
    /// Where each of the circuits that are remembered rests.
    fn rests(&self, turns: &[f64]) -> Vec<(u32, Rest)> {
        self.made.iter().filter_map(|(number, changes)| Some((*number, rest(&self.stock.wired(changes).ok()?, turns)?))).collect()
    }
    /// To be called when a knob has come to rest, if it may have moved the circuit's balance: where each circuit rests is worked out again, some milliseconds for each. Then the sound begins
    /// there after a `Player::clear`, and a circuit that comes back does so without a bang.
    pub fn rest_here(&mut self) {
        self.count += 1;
        let rests = self.rests(&self.turns()).into_iter().map(|(number, rest)| (number, Some((self.count, rest)))).collect();
        // what was there is freed after the lock is gone
        let old = std::mem::replace(&mut *self.post.rests.lock().unwrap(), rests);
        drop(old);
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
        let turns = self.turns();
        let mut built = build(&self.stock, &changes, &turns, self.rate, self.written, self.dearest)?;
        built.level = self.level(&turns, built.report.loud);
        let report = built.report;
        self.count += 1;
        built.number = self.count;
        // one that was never taken is freed here, and so is what came back. With nothing to take, the player goes on with what it has while its rest is worked out
        self.empty();
        drop(self.post.new.lock().unwrap().take());
        let held = [0, 1, 2].map(|i| self.post.playing[i].load(Acquire));
        self.made.retain(|m| m.0 == 0 || held.contains(&m.0));
        built.others = self.rests(&turns);
        self.made.push((built.number, changes));
        *self.post.new.lock().unwrap() = Some(Box::new(built));
        Ok(report)
    }
    fn empty(&self) {
        let done = std::mem::take(&mut *self.post.done.lock().unwrap());
        drop(done);
    }
    /// To be asked now and then: whether the player had to go back to another circuit, after this one had sounded for a while. The changes are then that one's. If more than one change may be at
    /// fault, the circuit is tried without each of them, which takes as long as a few changes do.
    pub fn fell_back(&mut self) -> Option<Fault> {
        self.empty();
        let failed = self.post.fell[0].swap(0, Acquire);
        // a later change is on its way already, or there is none
        if failed == 0 || failed != self.made.last().unwrap().0 { return None }
        let times = f32::from_bits(self.post.fell[1].load(Relaxed));
        let playing = self.post.playing[0].load(Acquire);
        let at = self.made.iter().position(|m| m.0 == playing)?;
        let left = self.made.remove(at);
        let part = suspect::<N>(&self.stock, self.changes(), &left.1, times > 0.0, &self.turns(), self.rate, self.written).unwrap_or_default();
        self.made.push(left);
        Some(Fault { part, why: if times > 0.0 { Why::TooDear(times as f64) } else { Why::Unsteady } })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Going { Steady, Over, Back }
#[derive(Clone, Copy, Default)]
struct Watched { steps: usize, rounds: usize, slow_rounds: usize, missed: usize, loud: f64 }

/// What sounds. It takes and frees no memory.
pub struct Player<const N: usize> {
    now: Box<Built<N>>,
    /// The one that is heard too while they change over.
    last: Option<Box<Built<N>>>,
    /// For when `now` fails: the last one that stood up to loud sound, or the one before if none has; and behind it the stock circuit, unless that is `now`.
    good: Option<Box<Built<N>>>,
    stock: Option<Box<Built<N>>>,
    /// On their way back to the board.
    waste: Waste<N>,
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
    worked: [f64; 2],
}

impl<const N: usize> Player<N> {
    /// Before each block: looks whether there is a new circuit.
    pub fn begin(&mut self) {
        if let Ok(mut rests) = self.post.rests.try_lock() {
            for (number, rest) in rests.iter_mut() {
                let Some(it) = [Some(&mut self.now), self.last.as_mut(), self.good.as_mut(), self.stock.as_mut()].into_iter().flatten().find(|it| it.number == *number) else { continue };
                // the board frees what it had. No circuit has that number
                std::mem::swap(rest, &mut it.here);
                *number = u32::MAX;
            }
        }
        if let Ok(mut done) = self.post.done.try_lock() {
            for waste in &mut self.waste { if let Some(free) = done.iter_mut().find(|d| d.is_none()) { *free = waste.take() } }
        }
        if self.going != Going::Steady || self.waste.iter().any(Option::is_some) { return }
        let Ok(mut post) = self.post.new.try_lock() else { return };
        let Some(mut new) = post.take() else { return };
        // before the lock goes: the board counts on it
        self.post.playing[1].store(self.now.number, Relaxed);
        self.post.playing[0].store(new.number, Release);
        for (i, share) in self.turns.iter().enumerate() { new.turn(i, *share) }
        new.carry(&self.now);
        self.last = Some(std::mem::replace(&mut self.now, new));
        (self.going, self.at, self.heard, self.watched) = (Going::Over, 0, 0.0, self.watch());
    }
    fn throw(&mut self, old: Option<Box<Built<N>>>) {
        if let Some(free) = self.waste.iter_mut().find(|w| w.is_none()) { *free = old }
    }
    /// The one before is no longer heard. It is kept if it is the stock circuit, or if nothing better is: one that stood up to loud sound isn't given for one that hasn't yet, and no
    /// circuit for one that plays the same.
    fn put_by(&mut self) {
        let Some(old) = self.last.take() else { return };
        if old.kin == 0 && self.stock.is_none() { self.stock = Some(old); return }
        let better = self.good.as_ref().is_none_or(|good| old.stood >= STOOD || good.stood < STOOD || good.kin == self.now.kin);
        if old.kin == 0 || old.kin == self.now.kin || !better { return self.throw(Some(old)) }
        self.post.playing[2].store(old.number, Release);
        let good = self.good.replace(old);
        self.throw(good);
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
        for x in x { self.watched.loud = self.watched.loud.max(x.abs()) }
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
            if let Some(good) = self.last.take() { let failed = std::mem::replace(&mut self.now, good); self.throw(Some(failed)) }
            self.watched = self.watch();
        } else {
            self.put_by();
        }
        (self.going, self.heard) = (Going::Steady, 1.0);
    }
    fn watch(&self) -> Watched {
        Watched { steps: 0, rounds: 0, slow_rounds: self.now.steps.slow_rounds, missed: self.now.steps.missed, loud: 0.0 }
    }
    /// How many sums the circuits have taken so far, each for all voices together: those that written code takes less time for, and those of the solver's slow way. Counted every 4096 steps.
    pub fn worked(&self) -> [f64; 2] {
        self.worked
    }
    /// Whether the circuit is one that can't be followed, or not in time. Then the one that is known to be good comes back, and the stock circuit if that fails too, which never does.
    #[cold]
    fn judge(&mut self) {
        let now = self.watch();
        let was = std::mem::replace(&mut self.watched, now);
        let sums = self.now.sums(was.steps, was.rounds, now.slow_rounds - was.slow_rounds);
        let times = self.now.too_dear(sums, self.now.most);
        for (all, sums) in self.worked.iter_mut().zip(sums) { *all += sums * was.steps as f64 }
        if now.missed - was.missed <= MISSED * N && times.is_none() {
            if was.loud >= LOUD { self.now.stood += 1 }
            return;
        }
        if self.now.kin == 0 || self.going == Going::Back || self.waste.iter().all(Option::is_some) { return }
        if self.going == Going::Steady {
            self.last = self.good.take().or_else(|| self.stock.take());
            let Some(last) = &mut self.last else { return };
            // it has stood still since it faded out
            for (i, share) in self.turns.iter().enumerate() { last.turn(i, *share) }
            last.carry(&self.now);
        }
        let Some(last) = &self.last else { return };
        (self.going, self.at) = (Going::Back, 0);
        self.post.playing[0].store(last.number, Release);
        // the board hasn't heard of a later one yet: that is the one it asks about
        if self.post.fell[0].load(Acquire) > self.now.number { return }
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
        for it in [&mut self.last, &mut self.good, &mut self.stock].into_iter().flatten() { it.clear() }
    }
}
