//! What a plug-in, its project and its window share of a circuit that a player may change, and the thread that makes the circuits meanwhile.
//!
//! The window says what it wants and never waits. The thread makes the latest of what was wanted, and what lies between is never made: so a value can be dragged. What
//! can't be played takes itself back.
use super::{
    Board, Change, Fault, List, Looked, Player, Report, Why,
    build::looks,
    list::{Changes, Left, read, write},
};
use crate::steps::Written;
use std::{
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}},
    thread::JoinHandle,
    time::Duration,
};

/// How often the thread looks where the knobs are and whether a circuit has failed, while there is a changed one.
const LOOK: Duration = Duration::from_millis(150);
/// A window that hasn't said for so many looks that it is open is closed: none says that it goes. Three seconds.
const LOOKS: u32 = 20;
/// So many steps can be undone.
const STEPS: usize = 200;

/// All that can be changed: the circuit, and whether it is brought to the stock circuit's loudness.
#[derive(Clone, PartialEq, Default, Debug)]
struct Made {
    changes: Changes,
    even: bool,
    left: Left,
}
impl Made {
    fn read(text: &str, stock: &List) -> Self {
        let (changes, even, left) = read(text, stock);
        Self { changes, even, left }
    }
    fn text(&self) -> String {
        write(&self.changes, self.even, &self.left)
    }
    /// With what couldn't be played before as changes again, if this circuit can have them.
    fn whole(&self, stock: &List) -> Self {
        if self.left == Left::default() { self.clone() } else { Self::read(&self.text(), stock) }
    }
    /// What is left when the player has made these changes of it.
    fn to(&self, changes: Changes) -> Self {
        let mut left = self.left.clone();
        let about = |all: &Changes, part: &str| all.iter().filter(|c| c.0 == part).cloned().collect::<Changes>();
        left.forget(|part| about(&self.changes, part) != about(&changes, part));
        Self { changes, even: self.even, left }
    }
}

/// What came of the last change.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum Said {
    #[default]
    Nothing,
    Plays(Report),
    /// It can't be played, and what was before goes on.
    Refused(Fault),
    /// It played for a while and then couldn't be followed, so what was before came back. The project keeps it, and it is tried again with the next change and at the next start.
    FellBack(Fault),
    /// Of a project's changes these don't fit the circuit or can't be played: its lines, or the faults. It is said until the player changes something.
    LeftOut(Vec<String>),
}

/// What a window shows.
#[derive(Clone, Debug)]
pub struct Shown {
    pub changes: Changes,
    /// What the project has besides, and isn't played.
    pub left: Left,
    pub even: bool,
    pub said: Said,
    /// The latest change isn't heard yet.
    pub busy: bool,
    pub undo: bool,
    pub redo: bool,
}

/// How much is left of each pot, from where the host keeps the knobs: it may turn them while nothing plays.
pub type Turns = Box<dyn Fn() -> Vec<f64> + Send>;

/// A `Board`, whatever its number of voices.
trait Maker: Send {
    fn make(&mut self, wanted: &Made, turns: Option<Vec<f64>>) -> Result<Report, Fault>;
    /// Looks after what plays.
    fn look(&mut self, turns: Option<Vec<f64>>) -> Looked;
    /// What sounds, or is about to.
    fn has(&self) -> (Changes, Report);
}
struct Making<const N: usize> {
    board: Board<N>,
    /// As they were last.
    turns: Vec<f64>,
}
impl<const N: usize> Maker for Making<N> {
    fn make(&mut self, wanted: &Made, turns: Option<Vec<f64>>) -> Result<Report, Fault> {
        if let Some(turns) = turns { self.turns = turns }
        self.board.turned(&self.turns);
        self.board.even(wanted.even);
        self.board.set(wanted.changes.clone())
    }
    fn look(&mut self, turns: Option<Vec<f64>>) -> Looked {
        if let Some(turns) = turns { self.turns = turns }
        self.board.look(&self.turns)
    }
    fn has(&self) -> (Changes, Report) {
        (self.board.changes().to_vec(), self.board.report())
    }
}

#[derive(Default)]
struct Inner {
    /// What the project has.
    now: Made,
    /// The last that the thread made.
    good: Made,
    /// The step that `good` belongs to, if it is one of the player's. A drag has many values, and one that can't be played goes back to the last that could.
    good_step: Option<usize>,
    /// Counts the steps, as what is at work may belong to one before, or to one that was taken back.
    steps: usize,
    /// What the player has: another than `good` while that has failed.
    plays: Made,
    said: Said,
    undo: Vec<Made>,
    redo: Vec<Made>,
    /// What there was before the latest step, for what belongs to that one too. It is `now` or the newest in `undo`.
    before: Made,
    /// `now` is to be made.
    wanted: bool,
    /// The thread is at it.
    busy: bool,
    maker: Option<Box<dyn Maker>>,
    /// There is sound, and no other project has come since it began: that one waits for a new start of the sound.
    started: bool,
    /// Counts the makers, as one can come while the one before is at work.
    makers: usize,
    /// The knobs move the balance of the stock circuit already.
    sways: bool,
    worker: Option<JoinHandle<()>>,
    stop: bool,
}
impl Inner {
    /// What sounds has to be looked after. The stock circuit never fails, and most rest in one place whatever the knobs say.
    fn watches(&self) -> bool {
        self.started && (self.sways || !self.plays.changes.is_empty() || !self.good.changes.is_empty())
    }
    /// `new`: it can be undone by itself. Otherwise it belongs to the step before, which may have been taken back meanwhile: it couldn't be played, or the value was for a moment what it had been.
    fn step(&mut self, to: Made, new: bool) {
        if new { self.begins() }
        self.now = to;
        if self.now != self.before && self.undo.last() != Some(&self.before) {
            self.undo.push(self.before.clone());
            if self.undo.len() > STEPS { self.undo.remove(0); }
            self.redo.clear();
        }
    }
    /// What comes from here on is another step than what is at work.
    fn begins(&mut self) {
        self.before = self.now.clone();
        self.steps += 1;
    }
    /// A refused circuit leaves the lists, and if it is the one that is shown, the newest that isn't refused is shown instead. True if that has to be made: it may be refused in its turn, and
    /// as the list gets shorter each time, that ends.
    fn refuse(&mut self, tried: &Made) -> bool {
        // it was made before, and goes on sounding: a knob has made it dearer
        if *tried == self.good { return false }
        for list in [&mut self.undo, &mut self.redo] { list.retain(|m| m != tried); list.dedup(); }
        let shown = self.now == *tried;
        if shown {
            if self.good_step == Some(self.steps) {
                self.now = self.good.clone();
            } else {
                self.now = self.undo.pop().unwrap_or_else(|| self.good.clone());
                self.begins();
            }
            self.wanted = self.now != self.good;
        }
        // a drag can pass the very circuit that it began with, so this can be while that one is shown as well
        if self.before == *tried { self.before = self.undo.last().unwrap_or(&self.now).clone() }
        self.tidy();
        shown && self.wanted
    }
    /// A start of the sound made `plays` of `made`, which was there at that step. The player may have changed something meanwhile.
    fn begin(&mut self, maker: Box<dyn Maker>, (made, step): &(Made, usize), plays: Made, said: Said) {
        if self.now == *made { self.said = said }
        for m in self.undo.iter_mut().chain(&mut self.redo).chain([&mut self.now, &mut self.before]) { if m == made { *m = plays.clone() } }
        // one that lost a part is the player's only if it is still there
        self.good_step = (plays == *made || self.now == plays).then_some(*step);
        self.started = true;
        self.maker = Some(maker);
        self.makers += 1;
        self.wanted = self.now != plays;
        (self.good, self.plays) = (plays.clone(), plays);
    }
    /// Hands the thread its work. `making`: the circuit that is wanted. Otherwise it only looks. `back`: as `Job::back`.
    fn take(&mut self, making: bool, back: bool) -> Option<Job> {
        let maker = self.maker.take()?;
        (self.wanted, self.busy) = (self.wanted && !making, making);
        Some(Job { maker, which: self.makers, step: self.steps, tried: self.now.clone(), making, back: making && back })
    }
    /// A step that changed nothing in the end is none.
    fn tidy(&mut self) {
        for list in [&mut self.undo, &mut self.redo] { while list.last() == Some(&self.now) { list.pop(); } }
    }
}
/// What the thread has in its hand while the lock is free.
struct Job {
    maker: Box<dyn Maker>,
    which: usize,
    step: usize,
    tried: Made,
    making: bool,
    /// It is what was there before a refusal, which goes on being said.
    back: bool,
}

pub struct Workbench {
    stock: List,
    inner: Mutex<Inner>,
    woken: Condvar,
    /// Goes up with all that a window shows.
    version: AtomicU32,
    sings: AtomicBool,
    /// For how many looks more a window counts as open.
    open: AtomicU32,
    turns: Mutex<Option<Turns>>,
    offline: Arc<AtomicBool>,
}

impl Workbench {
    pub fn new(stock: List) -> Arc<Self> {
        Arc::new(Self { stock, inner: Mutex::default(), woken: Condvar::new(), version: AtomicU32::new(0), sings: AtomicBool::new(false), open: AtomicU32::new(0), turns: Mutex::default(), offline: Arc::default() })
    }
    /// Where to ask for the knobs from now on; nobody asks there any more when this is over. Without it they are where they were at the start.
    pub fn follow(&self, turns: Option<Turns>) {
        *self.turns.lock().unwrap_or_else(PoisonError::into_inner) = turns;
    }
    /// Whether it is told where to ask.
    pub fn follows(&self) -> bool {
        self.turns.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }
    fn turns(&self) -> Option<Vec<f64>> {
        self.turns.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|ask| ask())
    }
    /// Before each block: as `Player::offline`.
    pub fn offline(&self, offline: bool) {
        self.offline.store(offline, Relaxed);
    }
    /// What it was last told.
    pub fn is_offline(&self) -> bool {
        self.offline.load(Relaxed)
    }
    pub fn stock(&self) -> &List {
        &self.stock
    }
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The circuit as it is now, for a new start of the sound; with what the project has, if one was read. Takes some milliseconds and memory. `turns`: as for `Board::new`.
    pub fn start<const N: usize>(self: &Arc<Self>, turns: &[f64], rate: f64, written: Option<Written<N>>) -> Player<N> {
        self.start_while(turns, rate, written, || ())
    }
    /// `meanwhile`: what the player does while the circuit is made, for the tests.
    fn start_while<const N: usize>(self: &Arc<Self>, turns: &[f64], rate: f64, written: Option<Written<N>>, meanwhile: impl FnOnce()) -> Player<N> {
        let was = { let g = self.lock(); (g.now.clone(), g.steps) };
        let mut plays = was.0.whole(&self.stock);
        let (board, mut player, faults) = Board::new(self.stock.clone(), plays.changes.clone(), turns, rate, written, was.0.even).expect("the stock circuit plays");
        player.offline(self.offline.clone());
        let (sways, report) = (board.sways(), board.report());
        let told: Vec<String> = plays.left.told().into_iter().chain(faults.iter().map(|f| f.to_string())).collect();
        plays.left.add_all(&plays.changes, board.changes());
        plays.changes = board.changes().to_vec();
        meanwhile();
        let mut g = self.lock();
        self.sings.store(report.sings.is_some(), Relaxed);
        g.sways = sways;
        let said = if !told.is_empty() { Said::LeftOut(told) } else if plays.changes.is_empty() { Said::Nothing } else { Said::Plays(report) };
        g.begin(Box::new(Making { board, turns: turns.into() }), &was, plays, said);
        self.work(g);
        player
    }
    /// Has the thread see to it, if there is something to see to.
    fn work(self: &Arc<Self>, mut g: MutexGuard<'_, Inner>) {
        self.version.fetch_add(1, Relaxed);
        let needed = g.started && !g.stop && (g.wanted || g.watches());
        if needed && g.worker.is_none() {
            let bench = self.clone();
            // without a thread the circuit stays as it was, and the window goes on saying that it isn't heard
            g.worker = std::thread::Builder::new().name("breadboard".into()).spawn(move || bench.run()).ok();
        }
        drop(g);
        self.woken.notify_all();
    }
    fn run(&self) {
        let mut g = self.lock();
        let mut back = false;
        while !g.stop {
            let making = g.wanted && g.maker.is_some();
            if !making {
                if !g.watches() { g = self.woken.wait(g).unwrap_or_else(PoisonError::into_inner); continue }
                let (h, late) = self.woken.wait_timeout(g, LOOK).unwrap_or_else(PoisonError::into_inner);
                g = h;
                if !late.timed_out() { continue }
            }
            let Some(mut job) = g.take(making, std::mem::take(&mut back)) else { continue };
            drop(g);
            let open = self.open.load(Relaxed);
            if !making && open > 0 { self.open.store(open - 1, Relaxed) }
            let (made, looked) = if making { (Some(job.maker.make(&job.tried, self.turns())), Looked::default()) } else { (None, job.maker.look(self.turns())) };
            g = self.lock();
            back = self.give(&mut g, job, made, looked, open > 0);
        }
    }
    /// What came of the thread's work. True if what was there before a refusal is to be made next, before the lock is free.
    fn give(&self, g: &mut Inner, job: Job, made: Option<Result<Report, Fault>>, looked: Looked, open: bool) -> bool {
        let Job { maker, which, step, tried, back, .. } = job;
        g.busy = false;
        // a new start of the sound took what was wanted with it
        if g.makers != which { return false }
        let (has, report) = maker.has();
        self.sings.store(report.sings.is_some(), Relaxed);
        if let Some(fault) = looked.fell {
            g.said = Said::FellBack(fault);
        } else if made.is_none() && g.plays.changes != has && matches!(g.said, Said::FellBack(_)) {
            // a new start has brought it back
            g.said = Said::Nothing;
        }
        if made.is_none() { g.plays.changes = has }
        let mut again = false;
        match made {
            Some(Ok(report)) => {
                (g.good, g.good_step, g.plays) = (tried.clone(), Some(step), tried);
                // a knob may have been the reason, and not the player
                if !back && !matches!(g.said, Said::LeftOut(_)) { g.said = Said::Plays(report) }
            }
            Some(Err(fault)) => {
                // or the player has come back to this one since
                if !back || g.steps != step { g.said = Said::Refused(fault) }
                again = g.refuse(&tried);
            }
            // a knob may have made it louder than the stock circuit
            None => g.wanted |= looked.moved && tried.even && open && g.plays == g.now,
        }
        g.maker = Some(maker);
        self.version.fetch_add(1, Relaxed);
        again
    }
    /// Ends the thread, before the code that it runs can go. Nothing is made after it.
    pub fn stop(&self) {
        let mut g = self.lock();
        g.stop = true;
        let worker = g.worker.take();
        drop(g);
        self.woken.notify_all();
        if let Some(w) = worker { let _ = w.join(); }
    }

    /// Goes up when there is something new to `look` at.
    pub fn version(&self) -> u32 {
        self.version.load(Relaxed)
    }
    pub fn look(&self) -> Shown {
        let g = self.lock();
        Shown { changes: g.now.changes.clone(), left: g.now.left.clone(), even: g.now.even, said: g.said.clone(), busy: g.wanted || g.busy, undo: !g.undo.is_empty(), redo: !g.redo.is_empty() }
    }
    /// A window shows the circuit, and says so each time it draws. The loudness follows the knobs only then: in a project it is what it was at its start or at the last change.
    pub fn open(&self) {
        self.open.store(LOOKS, Relaxed);
    }
    /// The project has another circuit than the stock one, whether all of it can be played or not.
    pub fn is_changed(&self) -> bool {
        let g = self.lock();
        !g.now.changes.is_empty() || !g.now.left.is_empty()
    }
    /// It goes on by itself when nothing comes in.
    pub fn sings(&self) -> bool {
        self.sings.load(Relaxed)
    }

    /// All changes at once. `step`: it can be undone by itself; without it, it belongs to the one before, as while a value is dragged. False if a look is enough to see that it can't be.
    pub fn set(self: &Arc<Self>, changes: Changes, step: bool) -> bool {
        // the usual way to see it is to try it, but a short circuit needn't wait for that
        let looks = looks(&self.stock, &changes);
        let mut g = self.lock();
        if let Err(fault) = looks {
            g.said = Said::Refused(fault);
            self.work(g);
            return false;
        }
        self.put(g, changes, step);
        true
    }
    fn put(self: &Arc<Self>, mut g: MutexGuard<'_, Inner>, changes: Changes, step: bool) {
        let to = g.now.to(changes);
        let same = to == g.now;
        g.step(to, step);
        if same { return }
        g.tidy();
        self.want(g);
    }
    /// The stock circuit, and nothing is kept of what a project had.
    pub fn original(self: &Arc<Self>) {
        let mut g = self.lock();
        let to = Made { even: g.now.even, ..Made::default() };
        g.step(to, true);
        g.tidy();
        self.want(g);
    }
    pub fn change(self: &Arc<Self>, part: &str, change: Change, step: bool) -> bool {
        let to = self.stock.with(&self.lock().now.changes, part, change);
        self.set(to, step)
    }
    /// A part as it was; one that was added goes.
    pub fn restore(self: &Arc<Self>, part: &str) -> bool {
        let to = self.lock().now.changes.iter().filter(|c| c.0 != part).cloned().collect();
        self.set(to, true)
    }
    pub fn even(self: &Arc<Self>, even: bool) {
        let mut g = self.lock();
        let to = Made { even, ..g.now.clone() };
        g.step(to, true);
        g.tidy();
        self.want(g);
    }
    pub fn undo(self: &Arc<Self>) {
        self.turn_back(true);
    }
    pub fn redo(self: &Arc<Self>) {
        self.turn_back(false);
    }
    fn turn_back(self: &Arc<Self>, back: bool) {
        let mut g = self.lock();
        let Some(to) = (if back { g.undo.pop() } else { g.redo.pop() }) else { return };
        let was = std::mem::replace(&mut g.now, to);
        g.begins();
        if back { g.redo.push(was) } else { g.undo.push(was) }
        self.want(g);
    }
    fn want(self: &Arc<Self>, mut g: MutexGuard<'_, Inner>) {
        g.wanted = g.started;
        if matches!(g.said, Said::LeftOut(_)) { g.said = Said::Nothing }
        if g.now.changes.is_empty() { self.sings.store(false, Relaxed) }
        self.work(g);
    }

    /// What a project keeps. Nothing for the stock circuit.
    pub fn text(&self) -> String {
        self.lock().now.text()
    }
    /// What a project kept. It is heard after the next `start`, which finds out what of it can be played; until then the sound stays as it was. The way back to before it is gone, unless it is
    /// what there is already.
    pub fn read(self: &Arc<Self>, text: &str) {
        let to = Made::read(text, &self.stock);
        let mut g = self.lock();
        if to == g.now.whole(&self.stock) { return }
        let told = to.left.told();
        (g.now, g.undo, g.redo) = (to, vec![], vec![]);
        g.begins();
        g.said = if told.is_empty() { Said::Nothing } else { Said::LeftOut(told) };
        // one that is at work is thrown away when it comes back
        let old = g.maker.take();
        g.makers += 1;
        (g.started, g.wanted) = (false, false);
        self.work(g);
        drop(old);
    }
}

impl Said {
    /// The part that it is about, if it is a fault.
    pub fn part(&self) -> Option<&str> {
        match self { Self::Refused(f) | Self::FellBack(f) if f.why != Why::NoPart => Some(&f.part), _ => None }
    }
}

#[cfg(test)]
mod orders;
#[cfg(test)]
mod tests;
