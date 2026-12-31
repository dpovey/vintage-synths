//! The two ends of a change: who makes it, and who plays on meanwhile.
use super::{
    Change, Fault, Kind, List, Report, Why,
    build::{Built, build},
};
use crate::steps::Written;
use std::sync::{Arc, Mutex, atomic::{AtomicU32, Ordering}};

/// The new circuit first runs unheard, so that what jumps in it has gone by the time it is heard; then one fades into the other. In seconds.
const RUN_IN: f64 = 0.005;
const FADE: f64 = 0.02;
/// Back from one that fails: there isn't much to be heard of it.
const BACK: f64 = 0.002;
/// So many steps are counted together before a circuit is judged, and at most so many of them may be missed, or take so many rounds on average.
const WATCH: usize = 4096;
const MISSED: usize = WATCH / 50;
const ROUNDS: usize = 16 * WATCH;
/// Of so many circuits the board remembers the changes.
const KEPT: usize = 32;
/// Nothing louder leaves, in volts.
const CEILING: f64 = 20.0;

/// What lies between the two threads: at most one circuit each way. Neither waits for the other.
struct Post<const N: usize> {
    /// To be played, and done with: only the board frees one.
    new: Mutex<Option<Box<Built<N>>>>,
    done: Mutex<Option<Box<Built<N>>>>,
    /// The number of the circuit that sounds, or is about to. And of the last one that failed, 0 for none, and whether that was because it took too long.
    playing: AtomicU32,
    fell: [AtomicU32; 2],
}

/// Where changes are made. It belongs to the panel, or to a thread that works for it.
pub struct Board<const N: usize> {
    stock: List,
    /// What was changed in each of the last circuits, by its number. The last is the latest.
    made: Vec<(u32, Vec<(String, Change)>)>,
    turns: Vec<f64>,
    rate: f64,
    written: Option<Written<N>>,
    dearest: f64,
    /// How loud the stock circuit played the trial, if every circuit shall be as loud.
    even: Option<f64>,
    post: Arc<Post<N>>,
}

impl<const N: usize> Board<N> {
    /// `turns`: how much of each pot of the list is left, from 0 to 1. `written`: code for the stock circuit. `even`: whether a change is brought to the loudness of the stock circuit.
    pub fn new(stock: List, turns: &[f64], rate: f64, written: Option<Written<N>>, even: bool) -> Result<(Self, Player<N>), Fault> {
        assert_eq!(stock.parts.iter().filter(|p| matches!(p.kind, Kind::Pot(_))).count(), turns.len());
        let first = build(&stock, &[], turns, rate, written, f64::INFINITY)?;
        let post = Arc::new(Post { new: Mutex::new(None), done: Mutex::new(None), playing: AtomicU32::new(0), fell: [0, 0].map(AtomicU32::new) });
        // the first lock may take memory
        drop((post.new.lock(), post.done.lock()));
        let even = even.then_some(first.report.loud);
        let steps = |seconds: f64| (seconds * rate) as usize;
        let player = Player {
            now: Box::new(first), last: None, waste: None, going: Going::Steady, at: 0, heard: 1.0, turns: turns.into(), post: post.clone(), run_in: steps(RUN_IN), fade: steps(FADE), back: steps(BACK), watched: Watched::default(),
        };
        Ok((Self { stock, made: vec![(0, vec![])], turns: turns.into(), rate, written, dearest: f64::INFINITY, even, post }, player))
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
    /// Where the knobs are, for the next trial.
    pub fn turned(&mut self, pot: usize, share: f64) {
        self.turns[pot] = share;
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
        let mut built = build(&self.stock, &changes, &self.turns, self.rate, self.written, self.dearest)?;
        if let Some(loud) = self.even { built.level = (loud / built.report.loud.max(1e-9)).clamp(0.05, 20.0) }
        let report = built.report;
        built.number = self.made.last().unwrap().0 + 1;
        self.made.push((built.number, changes));
        if self.made.len() > KEPT { self.made.remove(0); }
        // one that was never taken is freed here, and so is what came back
        drop(self.post.done.lock().unwrap().take());
        drop(self.post.new.lock().unwrap().replace(Box::new(built)));
        Ok(report)
    }
    /// To be asked now and then: whether the player had to go back to the circuit before, after it had sounded for a while. The changes are then that one's.
    pub fn fell_back(&mut self) -> Option<Fault> {
        drop(self.post.done.lock().unwrap().take());
        let failed = self.post.fell[0].swap(0, Ordering::Acquire);
        // a later change is on its way already, or there is none
        if failed == 0 || failed != self.made.last().unwrap().0 { return None }
        let why = if self.post.fell[1].load(Ordering::Relaxed) == 0 { Why::Unsteady } else { Why::TooDear(f64::NAN) };
        let playing = self.post.playing.load(Ordering::Relaxed);
        let left = self.made.iter().find(|m| m.0 == playing).map_or(vec![], |m| m.1.clone());
        let part = self.changes().iter().rev().find(|c| !left.contains(c)).map_or(String::new(), |c| c.0.clone());
        self.made.last_mut().unwrap().1 = left;
        Some(Fault { part, why })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Going { Steady, Over, Back }
#[derive(Clone, Copy, Default)]
struct Watched { steps: usize, rounds: usize, strayed: usize, missed: usize }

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
        let Ok(Some(mut new)) = self.post.new.try_lock().map(|mut new| new.take()) else { return };
        for (i, share) in self.turns.iter().enumerate() { new.turn(i, *share) }
        // each capacitor is as far from its rest as it was from the old one, so nothing has to find a new balance before it sounds
        for (i, (name, rest)) in new.capacitors.iter().enumerate() {
            let Some(old) = self.now.capacitors.iter().position(|c| c.0 == *name) else { continue };
            for l in 0..N {
                let volts = rest + self.now.steps.charged(old, l) - self.now.capacitors[old].1;
                if volts.is_finite() { new.steps.charge(i, l, volts) }
            }
        }
        self.waste = self.last.replace(std::mem::replace(&mut self.now, new));
        self.post.playing.store(self.now.number, Ordering::Relaxed);
        (self.going, self.at, self.heard, self.watched) = (Going::Over, 0, 0.0, self.watch());
    }
    /// How much of a pot is left, from 0 to 1.
    pub fn turn(&mut self, pot: usize, share: f64) {
        if std::mem::replace(&mut self.turns[pot], share) == share { return }
        self.now.turn(pot, share);
        if self.going != Going::Steady && let Some(last) = &mut self.last { last.turn(pot, share) }
    }
    /// One step of the solver: volts at the jack, and what comes out.
    #[inline]
    pub fn process(&mut self, x: [f64; N]) -> [f64; N] {
        let mut y = sound(&mut self.now, x);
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
        let other = sound(last, x);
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
        Watched { steps: 0, rounds: 0, strayed: self.now.steps.strayed, missed: self.now.steps.missed }
    }
    /// Whether the circuit is one that can't be followed. Then the one before comes back, from its rest.
    #[cold]
    fn judge(&mut self) {
        let now = self.watch();
        let was = std::mem::replace(&mut self.watched, now);
        let (missed, strayed) = (self.watched.missed - was.missed, self.watched.strayed - was.strayed);
        let why = if missed > MISSED * N { 0 } else if was.rounds + 20 * strayed > ROUNDS { 1 } else { return };
        // while they change over, `waste` may still hold the one before
        if self.going == Going::Back || self.waste.is_some() { return }
        let Some(last) = &mut self.last else { return };
        if self.going == Going::Steady { last.steps.reset() }
        for (i, share) in self.turns.iter().enumerate() { last.turn(i, *share) }
        (self.going, self.at) = (Going::Back, 0);
        self.post.playing.store(last.number, Ordering::Relaxed);
        self.post.fell[1].store(why, Ordering::Relaxed);
        self.post.fell[0].store(self.now.number, Ordering::Release);
    }
    /// For a test: as if the circuit that sounds missed too many samples from now on.
    #[cfg(test)]
    pub(super) fn spoil(&mut self) {
        self.watched.missed = self.now.steps.missed;
        self.now.steps.missed += 2 * MISSED * N;
    }
    /// Forgets all sound.
    pub fn clear(&mut self) {
        self.now.steps.reset();
        if self.going == Going::Over { self.at = self.run_in + self.fade }
        if let Some(last) = &mut self.last { last.steps.reset() }
    }
}

#[inline]
fn sound<const N: usize>(it: &mut Built<N>, x: [f64; N]) -> [f64; N] {
    let level = it.level;
    it.process(x).map(|y| if y.is_finite() { (y * level).clamp(-CEILING, CEILING) } else { 0.0 })
}
