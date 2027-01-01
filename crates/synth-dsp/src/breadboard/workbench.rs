//! What a plug-in, its project and its window share of a circuit that a player may change, and the thread that makes the circuits meanwhile.
//!
//! The window says what it wants and never waits. The thread makes the latest of what was wanted, and what lies between is never made: so a value can be dragged. What
//! can't be played takes itself back.
use super::{
    Board, Change, Fault, List, Looked, Player, Report, Why,
    build::looks,
    list::{Changes, FORM, VERSION, read_changes, write_changes},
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
    /// Of a project's changes these don't fit the circuit or can't be played: its lines, or the faults.
    LeftOut(Vec<String>),
}

/// What a window shows.
#[derive(Clone, Debug)]
pub struct Shown {
    pub changes: Changes,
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
    fn has(&self) -> Changes;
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
    fn has(&self) -> Changes {
        self.board.changes().to_vec()
    }
}

#[derive(Default)]
struct Inner {
    /// What the project has.
    now: Made,
    /// The last of these that could be played, for when the next one can't.
    good: Made,
    /// What the player has: another than `good` while that has failed.
    plays: Made,
    said: Said,
    undo: Vec<Made>,
    redo: Vec<Made>,
    /// `now` is to be made.
    wanted: bool,
    /// The thread is at it.
    busy: bool,
    maker: Option<Box<dyn Maker>>,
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
        self.sways || !self.plays.changes.is_empty() || !self.good.changes.is_empty()
    }
    fn step(&mut self, to: Made) {
        let was = std::mem::replace(&mut self.now, to);
        self.undo.push(was);
        if self.undo.len() > STEPS { self.undo.remove(0); }
        self.redo.clear();
    }
    /// A step that changed nothing in the end is none.
    fn tidy(&mut self) {
        while self.undo.last() == Some(&self.now) { self.undo.pop(); }
    }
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
    pub fn stock(&self) -> &List {
        &self.stock
    }
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The circuit as it is now, for a new start of the sound; with what the project has, if one was read. Takes some milliseconds and memory. `turns`: as for `Board::new`.
    pub fn start<const N: usize>(self: &Arc<Self>, turns: &[f64], rate: f64, written: Option<Written<N>>) -> Player<N> {
        let made = self.lock().now.clone();
        let (board, mut player, faults) = Board::new(self.stock.clone(), made.changes.clone(), turns, rate, written, made.even).expect("the stock circuit plays");
        player.offline(self.offline.clone());
        let sways = board.sways();
        let plays = Made { changes: board.changes().to_vec(), even: made.even };
        let mut g = self.lock();
        g.maker = Some(Box::new(Making { board, turns: turns.into() }));
        g.makers += 1;
        g.sways = sways;
        if !faults.is_empty() {
            if g.now == made { g.now = plays.clone() }
            g.said = Said::LeftOut(faults.iter().map(|f| f.to_string()).collect());
        }
        g.wanted = g.now != plays;
        (g.good, g.plays) = (plays.clone(), plays);
        self.work(g);
        player
    }
    /// Has the thread see to it, if there is something to see to.
    fn work(self: &Arc<Self>, mut g: MutexGuard<'_, Inner>) {
        self.version.fetch_add(1, Relaxed);
        let needed = g.makers > 0 && !g.stop && (g.wanted || g.watches());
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
        while !g.stop {
            let making = g.wanted && g.maker.is_some();
            if !making {
                if !g.watches() { g = self.woken.wait(g).unwrap_or_else(PoisonError::into_inner); continue }
                let (h, late) = self.woken.wait_timeout(g, LOOK).unwrap_or_else(PoisonError::into_inner);
                g = h;
                if !late.timed_out() { continue }
            }
            let Some(mut maker) = g.maker.take() else { continue };
            let (which, tried) = (g.makers, g.now.clone());
            (g.wanted, g.busy) = (g.wanted && !making, making);
            drop(g);
            let open = self.open.load(Relaxed);
            if !making && open > 0 { self.open.store(open - 1, Relaxed) }
            let (made, looked) = if making { (Some(maker.make(&tried, self.turns())), Looked::default()) } else { (None, maker.look(self.turns())) };
            g = self.lock();
            g.busy = false;
            // a new start of the sound took what was wanted with it
            if g.makers != which { continue }
            let has = maker.has();
            if let Some(fault) = looked.fell {
                g.said = Said::FellBack(fault);
            } else if made.is_none() && g.plays.changes != has && matches!(g.said, Said::FellBack(_)) {
                // a new start has brought it back
                g.said = Said::Nothing;
            }
            if made.is_none() { g.plays.changes = has }
            match made {
                Some(Ok(report)) => {
                    self.sings.store(report.sings.is_some(), Relaxed);
                    (g.good, g.plays, g.said) = (tried.clone(), tried, Said::Plays(report));
                }
                Some(Err(fault)) => {
                    if g.now == tried { g.now = g.good.clone() }
                    g.said = Said::Refused(fault);
                    g.tidy();
                }
                // a knob may have made it louder than the stock circuit
                None => g.wanted |= looked.moved && tried.even && open > 0 && g.plays == g.now,
            }
            g.maker = Some(maker);
            self.version.fetch_add(1, Relaxed);
        }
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
        Shown { changes: g.now.changes.clone(), even: g.now.even, said: g.said.clone(), busy: g.wanted || g.busy, undo: !g.undo.is_empty(), redo: !g.redo.is_empty() }
    }
    /// A window shows the circuit, and says so each time it draws. The loudness follows the knobs only then: in a project it is what it was at its start or at the last change.
    pub fn open(&self) {
        self.open.store(LOOKS, Relaxed);
    }
    /// The circuit isn't the stock one.
    pub fn is_changed(&self) -> bool {
        !self.lock().now.changes.is_empty()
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
        let to = Made { changes, even: g.now.even };
        if to == g.now { return true }
        if step { g.step(to) } else { g.now = to }
        g.tidy();
        self.want(g);
        true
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
        g.step(to);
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
        if back { g.redo.push(was) } else { g.undo.push(was) }
        self.want(g);
    }
    fn want(self: &Arc<Self>, mut g: MutexGuard<'_, Inner>) {
        g.wanted = g.makers > 0;
        if g.now.changes.is_empty() { self.sings.store(false, Relaxed) }
        self.work(g);
    }

    /// What a project keeps. Nothing for the stock circuit.
    pub fn text(&self) -> String {
        let g = self.lock();
        let text = write_changes(&g.now.changes);
        if !g.now.even { return text }
        format!("{FORM} {VERSION} even\n{}", text.split_once('\n').map_or("", |t| t.1))
    }
    /// What a project kept. The way back to before it is gone, unless it is what there is already.
    pub fn read(self: &Arc<Self>, text: &str) {
        let (changes, lost) = read_changes(text, &self.stock);
        let even = text.lines().next().is_some_and(|l| { let mut w = l.split_whitespace(); w.next() == Some(FORM) && w.nth(1) == Some("even") });
        let mut g = self.lock();
        let to = Made { changes, even };
        if g.now == to && lost.is_empty() { return }
        (g.now, g.undo, g.redo) = (to, vec![], vec![]);
        g.said = if lost.is_empty() { Said::Nothing } else { Said::LeftOut(lost) };
        self.want(g);
    }
}

impl Said {
    /// The part that it is about, if it is a fault.
    pub fn part(&self) -> Option<&str> {
        match self { Self::Refused(f) | Self::FellBack(f) if f.why != Why::NoPart => Some(&f.part), _ => None }
    }
}

#[cfg(test)]
mod tests;
