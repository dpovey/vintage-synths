//! The two ends of a change: who makes it, and who plays on meanwhile.
use super::{
    Change, Fault, Kind, List, Report, Why,
    build::{Built, Rest, as_many_as_play, build, loudness, rest, stock, suspect, sways},
};
use crate::steps::Written;
use std::sync::{Arc, Mutex, MutexGuard, atomic::{AtomicBool, AtomicU32, Ordering::{Acquire, Relaxed, Release}}};

/// The new circuit first runs unheard, so that what jumps in it has gone by the time it is heard; then one fades into the other. In seconds.
const RUN_IN: f64 = 0.005;
const FADE: f64 = 0.02;
/// Back from one that fails: there isn't much to be heard of it.
const BACK: f64 = 0.002;
/// After a reset the knobs go from where the circuit's rest was worked out to where they are now, if that moves its balance: as if somebody turned them. In seconds. Quicker than
/// half of this is as loud as a quick turn of the knob.
const EASE: f64 = 0.2;
/// Most pots do as much of their ohms for each bit of a turn, but near their end, and that is where this share of them is left: as `taper::audio_taper`.
const END: f64 = 0.03;
/// Nothing to ease.
const EASED: usize = usize::MAX;
/// So many steps are counted together before a circuit is judged, and at most so many of them may be missed.
const WATCH: usize = 4096;
const MISSED: usize = WATCH / 50;
/// Sums that a step may take in the trial, if the board isn't told otherwise: nearly half of a core for a chord in stereo at 384 kHz.
const DEAREST: f64 = 450.0;
/// A circuit is known to be good when it has stood up to this for so many watches, a quarter of a second at 384 kHz, in each of which the sound came to so many volts.
const STOOD: usize = 24;
const LOUD: f64 = 0.2;
/// So many circuits can be on their way back at once: one that is no longer kept, and two that had failed one after the other.
const WAYS: usize = 4;

type Waste<const N: usize> = [Option<Box<Built<N>>>; WAYS];
/// For each circuit by its number where it rests, and when that was worked out.
type Rests = Vec<(u32, Option<(u32, Rest)>)>;

/// What lies between the two threads. Neither waits for the other.
struct Post<const N: usize> {
    /// To be played, and done with: only the board frees one.
    new: Mutex<Option<Box<Built<N>>>>,
    done: Mutex<Waste<N>>,
    /// The numbers of the circuit that sounds, or is about to, of the one before, of the one that is known to be good, and of those that failed. Where one goes is written before it leaves its
    /// place, and the board reads them in this order, so it misses none; only under the lock of `new` may one come forward.
    playing: [AtomicU32; 5],
    /// That of the latest one that failed, 0 for none, and how many times too dear it was, or 0, as the bits of an f32.
    fell: [AtomicU32; 2],
    /// What `Board::look` worked out. The player takes it, and leaves what it had instead.
    rests: Mutex<Rests>,
}

/// The player doesn't wait, but the board holds a lock for next to no time, so it looks a few times.
fn grab<T>(it: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    (0..1000).find_map(|_| { let got = it.try_lock().ok(); if got.is_none() { std::hint::spin_loop() } got })
}

/// What `Board::look` found.
#[derive(Default, Debug)]
pub struct Looked {
    /// The player had to go back to another circuit, after this one had sounded for a while: `changes` are now that one's.
    pub fell: Option<Fault>,
    /// The knobs have come to rest somewhere else.
    pub moved: bool,
}

/// Where changes are made. It belongs to the panel, or to a thread that works for it.
pub struct Board<const N: usize> {
    stock: List,
    /// What was changed in the circuits that sound or may come back, by their numbers. The last is the one that sounds or is about to. The stock circuit always stays: its number is 0.
    made: Vec<(u32, Vec<(String, Change)>, Report)>,
    /// The last number that was given to a circuit, or to a time when the rests were worked out.
    count: u32,
    rate: f64,
    written: Option<Written<N>>,
    /// How much was left of each pot at the last look, and when the rests were last worked out.
    turns: Vec<f64>,
    rested: Vec<f64>,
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
        first.sways = sways(&list.wired(&changes)?);
        let post = Arc::new(Post {
            new: Mutex::new(None), done: Mutex::new([const { None }; WAYS]), playing: [0; 5].map(AtomicU32::new), fell: [0; 2].map(AtomicU32::new),
            rests: Mutex::new(vec![]),
        });
        // the first lock may take memory
        drop((post.new.lock(), post.done.lock(), post.rests.lock()));
        let mut board = Self { stock: list, made: vec![(0, vec![], first.report)], count: 0, rate, written, turns: turns.into(), rested: turns.into(), dearest: DEAREST, even, stock_loud: None, post: post.clone() };
        first.level = board.level(turns, first.report.loud);
        // a project begins with a circuit that nobody has heard yet, so the stock one waits beside it
        let mut waits = None;
        if !changes.is_empty() {
            board.count = 1;
            first.number = 1;
            first.others = board.rests(turns);
            post.playing[0].store(1, Relaxed);
            board.made.push((1, changes, first.report));
            let mut other = stock(&board.stock, turns, rate, written)?;
            other.sways = board.sways();
            board.made[0].2 = other.report;
            waits = Some(Box::new(other));
        }
        let steps = |seconds: f64| (seconds * rate) as usize;
        let player = Player {
            now: Box::new(first), last: None, good: None, stock: waits, fallen: [None, None], offline: Arc::default(), waste: [const { None }; WAYS], going: Going::Steady, at: 0, heard: 1.0, turns: turns.into(), post,
            run_in: steps(RUN_IN), fade: steps(FADE), back: steps(BACK), ease: steps(EASE), eased: 0, from: turns.into(), watched: Watched::default(), worked: [0.0; 2],
        };
        Ok((board, player, faults))
    }
    pub fn stock(&self) -> &List {
        &self.stock
    }
    pub fn changes(&self) -> &[(String, Change)] {
        &self.made.last().unwrap().1
    }
    /// What the trial found of that circuit.
    pub fn report(&self) -> Report {
        self.made.last().unwrap().2
    }
    /// The most sums that a step of the solver may take, as `Report::sums` counts them for one that goes by lists. Written code may take two and a half times as many, in the same time.
    pub fn dearest(&mut self, sums: f64) {
        self.dearest = sums;
    }
    /// Whether the circuits from now on are brought to the loudness of the stock circuit.
    pub fn even(&mut self, even: bool) {
        self.even = even;
    }
    /// How much is left of each pot, for the circuits that are made from now on. `look` takes it too.
    pub fn turned(&mut self, turns: &[f64]) {
        assert_eq!(turns.len(), self.turns.len());
        self.turns.copy_from_slice(turns);
    }
    /// What brings a circuit that played the trial this loud to the loudness that the stock circuit has with the same knobs.
    fn level(&mut self, turns: &[f64], loud: f64) -> f64 {
        if !self.even { return 1.0 }
        if self.stock_loud.as_ref().is_none_or(|s| s.0 != turns) { self.stock_loud = loudness::<N>(&self.stock, turns, self.rate, self.written).map(|loud| (turns.into(), loud)) }
        self.stock_loud.as_ref().map_or(1.0, |stock| (stock.1 / loud.max(1e-9)).clamp(0.05, 20.0))
    }
    /// Where each of the circuits that are remembered rests.
    fn rests(&self, turns: &[f64]) -> Vec<(u32, Rest)> {
        self.made.iter().filter_map(|(number, changes, _)| Some((*number, rest(&self.stock.wired(changes).ok()?, turns)?))).collect()
    }
    /// Whether the stock circuit rests elsewhere when its knobs are. Takes some milliseconds.
    pub(super) fn sways(&self) -> bool {
        self.stock.wired(&[]).is_ok_and(|w| sways(&w))
    }
    /// Where each circuit rests is worked out again, some milliseconds for each. Then the sound begins there after a `Player::clear`, and a circuit that comes back does so without a bang.
    fn rest_here(&mut self) {
        self.count += 1;
        let rests = self.rests(&self.turns).into_iter().map(|(number, rest)| (number, Some((self.count, rest)))).collect();
        // what was there is freed after the lock is gone
        let old = std::mem::replace(&mut *self.post.rests.lock().unwrap(), rests);
        drop(old);
    }
    /// To be called a few times a second for as long as there is a player, also while the host stands still. `turns`: how much is left of each pot, from where the knobs are kept and not from
    /// the player, which hears of them only when it plays. When they have been the same for two looks, the circuits are told where they rest now.
    /// If the player went back to another circuit and more than one change may be at fault, the circuit is tried without each of them, which takes as long as a few changes do.
    pub fn look(&mut self, turns: &[f64]) -> Looked {
        self.empty();
        let fell = self.what_plays();
        let moved = self.turns == turns && self.rested != turns;
        self.turned(turns);
        if moved {
            self.rested.copy_from_slice(turns);
            self.rest_here();
        }
        Looked { fell, moved }
    }
    /// One more change. If it can't be played nothing happens, but for what is told.
    pub fn change(&mut self, part: &str, change: Change) -> Result<Report, Fault> {
        self.set(self.stock.with(self.changes(), part, change))
    }
    /// A part as it was.
    pub fn restore(&mut self, part: &str) -> Result<Report, Fault> {
        self.set(self.changes().iter().filter(|c| c.0 != part).cloned().collect())
    }
    /// All changes at once: a project's, a ready-made modification's, or none.
    pub fn set(&mut self, changes: Vec<(String, Change)>) -> Result<Report, Fault> {
        let turns = self.turns.clone();
        let mut built = build(&self.stock, &changes, &turns, self.rate, self.written, self.dearest)?;
        built.level = self.level(&turns, built.report.loud);
        built.sways = sways(&self.stock.wired(&changes)?);
        let report = built.report;
        self.count += 1;
        built.number = self.count;
        // one that was never taken is freed here, and so is what came back. With nothing to take, the player goes on with what it has while its rest is worked out
        self.empty();
        let (never, held) = {
            let mut new = self.post.new.lock().unwrap();
            (new.take(), self.post.playing.each_ref().map(|p| p.load(Acquire)))
        };
        drop(never);
        self.made.retain(|m| m.0 == 0 || held.contains(&m.0));
        built.others = self.rests(&turns);
        self.made.push((built.number, changes, report));
        *self.post.new.lock().unwrap() = Some(Box::new(built));
        Ok(report)
    }
    fn empty(&self) {
        let done = std::mem::take(&mut *self.post.done.lock().unwrap());
        drop(done);
    }
    /// Has `changes` be those of the circuit that sounds. What failed is told once.
    fn what_plays(&mut self) -> Option<Fault> {
        let failed = self.post.fell[0].load(Acquire);
        let playing = {
            let new = self.post.new.lock().unwrap();
            // with one on its way, that is what it is about
            if new.is_some() { return None }
            self.post.playing[0].load(Acquire)
        };
        let last = self.made.last().unwrap().0;
        // one that fails at this moment is seen at the next look
        let told = failed != 0 && failed == last;
        if playing == last && told { return None }
        // the player may have told of another meanwhile
        let _ = self.post.fell[0].compare_exchange(failed, 0, Relaxed, Relaxed);
        if playing == last { return None }
        let it = self.made.remove(self.made.iter().position(|m| m.0 == playing)?);
        // otherwise it failed before, and `Player::renew` has brought it back
        let fault = told.then(|| {
            let times = f32::from_bits(self.post.fell[1].load(Relaxed));
            let part = suspect::<N>(&self.stock, self.changes(), &it.1, times > 0.0, &self.turns, self.rate, self.written).unwrap_or_default();
            Fault { part, why: if times > 0.0 { Why::TooDear(times as f64) } else { Why::Unsteady } }
        });
        self.made.push(it);
        fault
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
    /// Those that failed since the last change, the first one first: the project still has its changes, so it is tried again at a new start.
    fallen: [Option<Box<Built<N>>>; 2],
    /// Nobody waits for the sound, so it may take as long as it likes.
    offline: Arc<AtomicBool>,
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
    /// How long the knobs take to where they are after a reset, how far that is, and from where.
    ease: usize,
    eased: usize,
    from: Vec<f64>,
    watched: Watched,
    worked: [f64; 2],
}

impl<const N: usize> Player<N> {
    /// Where to look whether the host plays to a file and not to somebody: then no circuit is too dear, and the file has what the project says.
    pub fn offline(&mut self, offline: Arc<AtomicBool>) {
        self.offline = offline;
    }
    /// Takes what the board says of the rests, and gives back what it is done with.
    fn exchange(&mut self) {
        if let Some(mut rests) = grab(&self.post.rests) {
            for (number, rest) in rests.iter_mut() {
                let [one, two] = &mut self.fallen;
                let all = [Some(&mut self.now), self.last.as_mut(), self.good.as_mut(), self.stock.as_mut(), one.as_mut(), two.as_mut()];
                let Some(it) = all.into_iter().flatten().find(|it| it.number == *number) else { continue };
                // the board frees what it had. No circuit has that number
                std::mem::swap(rest, &mut it.here);
                *number = u32::MAX;
            }
        }
        if let Ok(mut done) = self.post.done.try_lock() {
            for waste in &mut self.waste { if let Some(free) = done.iter_mut().find(|d| d.is_none()) { *free = waste.take() } }
        }
    }
    /// Before each block: looks whether there is a new circuit. While the knobs are on their way after a reset it waits, as it would cut that short: a turn all at once.
    pub fn begin(&mut self) {
        self.exchange();
        if !matches!(self.eased, 0 | EASED) || self.going != Going::Steady || self.waste.iter().any(Option::is_some) { return }
        let post = self.post.clone();
        let Ok(mut waits) = post.new.try_lock() else { return };
        let Some(mut new) = waits.take() else { return };
        if self.eased == 0 {
            // nothing has been heard since the reset: it begins with this one, as if the reset had found it
            self.follow(new);
            self.put_by();
            self.tell();
            drop(waits);
            self.clear();
            self.watched = self.watch();
            return;
        }
        for (i, share) in self.turns.iter().enumerate() { new.turn(i, *share) }
        new.carry(&self.now, &self.turns);
        // before the lock goes: the board counts on it
        self.follow(new);
        (self.going, self.at, self.heard, self.watched) = (Going::Over, 0, 0.0, self.watch());
    }
    /// What sounds becomes the one before. To be called with the lock of `new`.
    fn follow(&mut self, new: Box<Built<N>>) {
        for it in std::mem::take(&mut self.fallen) { self.throw(it) }
        self.last = Some(std::mem::replace(&mut self.now, new));
        self.eased = EASED;
        self.tell();
    }
    /// To be called with the lock of `new`.
    fn tell(&self) {
        let [one, two] = &self.fallen;
        let all = [Some(&self.now), self.last.as_ref(), self.good.as_ref(), one.as_ref(), two.as_ref()];
        for (told, it) in self.post.playing.iter().zip(all) { told.store(it.map_or(0, |it| it.number), Release) }
    }
    fn throw(&mut self, old: Option<Box<Built<N>>>) {
        if old.is_none() { return }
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
        if std::mem::replace(&mut self.turns[pot], share) == share || self.eased != EASED { return }
        self.now.turn(pot, share);
        if self.going != Going::Steady && let Some(last) = &mut self.last { last.turn(pot, share) }
    }
    /// The next step after a reset. All of a knob's turn at once would be a thump, and its rest with the knob there takes some milliseconds to work out, which is the board's to do.
    #[cold]
    fn goes_on(&mut self) {
        // as the knobs are for the first sound: a host may have turned them while nothing played
        if self.eased == 0 && (!self.now.sways || self.from == self.turns) {
            self.eased = EASED;
            for (i, share) in self.turns.iter().enumerate() { self.now.turn(i, *share) }
            return;
        }
        let far = self.eased as f64 / self.ease as f64;
        let share = 0.5 - 0.5 * (std::f64::consts::PI * far).cos();
        if self.eased % 8 == 0 { for (i, (from, to)) in self.from.iter().zip(&self.turns).enumerate() { self.now.turn(i, (from + END) * ((to + END) / (from + END)).powf(share) - END) } }
        self.eased += 1;
        if self.eased <= self.ease { return }
        self.eased = EASED;
        for (i, share) in self.turns.iter().enumerate() { self.now.turn(i, *share) }
    }
    /// One step of the solver: volts at the jack, and what comes out.
    #[inline]
    pub fn process(&mut self, x: [f64; N]) -> [f64; N] {
        if self.eased != EASED { self.goes_on() }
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
            self.give_way();
        } else {
            self.put_by();
        }
        (self.going, self.heard) = (Going::Steady, 1.0);
    }
    /// The one that failed goes, and the one that came back is all that sounds.
    fn give_way(&mut self) {
        if let Some(good) = self.last.take() {
            let failed = Some(std::mem::replace(&mut self.now, good));
            if let Some(free) = self.fallen.iter_mut().find(|f| f.is_none()) { *free = failed } else { self.throw(failed) }
        }
        self.watched = self.watch();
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
        let times = if self.offline.load(Relaxed) { None } else { self.now.too_dear(sums, self.now.most) };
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
            last.carry(&self.now, &self.turns);
        }
        let Some(last) = &self.last else { return };
        (self.going, self.at) = (Going::Back, 0);
        let (good, failed) = (last.number, self.now.number);
        // the board hasn't heard of a later one yet: that is the one it asks about
        if self.post.fell[0].load(Acquire) <= failed {
            self.post.fell[1].store(times.map_or(0.0, |x| x as f32).to_bits(), Relaxed);
            self.post.fell[0].store(failed, Release);
        }
        let free = if self.fallen[0].is_none() { 3 } else { 4 };
        self.post.playing[free].store(failed, Release);
        self.post.playing[0].store(good, Release);
    }
    /// For a test: what isn't heard has become no number.
    #[cfg(test)]
    pub(super) fn broken(&mut self) {
        self.now.broken()
    }
    /// For a test: as if the circuit that sounds missed too many samples from now on.
    #[cfg(test)]
    pub(super) fn spoil(&mut self) {
        self.watched.missed = self.now.steps.missed;
        self.now.steps.missed += 2 * MISSED * N;
    }
    /// Forgets all sound.
    pub fn clear(&mut self) {
        // what was told since the last block: where it rests is where it begins
        self.exchange();
        self.now.clear();
        if self.going == Going::Over { self.at = self.run_in + self.fade }
        let [one, two] = &mut self.fallen;
        for it in [&mut self.last, &mut self.good, &mut self.stock, one, two].into_iter().flatten() { it.clear() }
        self.from.copy_from_slice(&self.now.rests().turns);
        self.eased = 0;
    }
    /// As a new one, for a host's reset: it begins with the circuit that the project has, at rest and without a fade. That is the one that waits, or the one that failed, which is tried once more.
    pub fn renew(&mut self) {
        match self.going { Going::Steady => {} Going::Over => self.put_by(), Going::Back => self.give_way() }
        (self.going, self.heard) = (Going::Steady, 1.0);
        self.exchange();
        let post = self.post.clone();
        if let Some(mut waits) = grab(&post.new) {
            let room = self.waste.iter().all(Option::is_none);
            if let Some(new) = waits.take_if(|_| room) {
                self.follow(new);
                self.put_by();
            } else if waits.is_none() && let Some(first) = self.fallen[0].take() {
                // each goes back to where it was
                let sounded = std::mem::replace(&mut self.now, first);
                let second = self.fallen[1].take();
                if sounded.kin == 0 { self.stock = Some(sounded) } else { self.good = Some(sounded) }
                if second.is_some() { self.good = second }
                post.fell[0].store(0, Release);
            }
            self.tell();
            for (i, share) in self.turns.iter().enumerate() { self.now.turn(i, *share) }
        }
        self.clear();
        self.watched = self.watch();
    }
    #[cfg(test)]
    pub(crate) fn steps(&mut self) -> &mut crate::steps::Steps<N> {
        &mut self.now.steps
    }
}
