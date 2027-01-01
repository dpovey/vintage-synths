//! Every order of what a player and the thread can do, up to a number of events. What is played is a made-up circuit, so that one takes no time; the thread's work is its own, in the two
//! halves between which the lock is free.
use super::*;
use crate::{breadboard::Kind, fx::rat};
use std::collections::HashMap;

const REPORT: Report = Report { written: false, sums: 0.0, rounds: 0.0, loudest: 0.0, loud: 0.0, rests: 0.0, sings: None };
/// What has a part X is too dear.
fn dear(m: &Made) -> bool {
    m.changes.iter().any(|c| c.0 == "X")
}
/// It is about the circuit that it was found in, by its part C.
fn fault(m: &Made) -> Fault {
    Fault { part: format!("{:?}", m.changes[0].1), why: Why::TooDear(9.0) }
}
fn circuit(number: usize, too_dear: bool) -> Changes {
    let part = |name: &str| (name.to_string(), Change::Be(Kind::Resistor(number as f64)));
    if too_dear { vec![part("C"), part("X")] } else { vec![part("C")] }
}
struct Fake(Changes);
impl Maker for Fake {
    fn make(&mut self, wanted: &Made, _: Option<Vec<f64>>) -> Result<Report, Fault> {
        if dear(wanted) { return Err(fault(wanted)) }
        self.0 = wanted.changes.clone();
        Ok(REPORT)
    }
    fn look(&mut self, _: Option<Vec<f64>>) -> Looked { Looked::default() }
    fn has(&self) -> (Changes, Report) { (self.0.clone(), REPORT) }
}
/// What the player did, as the rules see it: each circuit that `edit` makes has a number of its own, which is the value of its part C.
struct World {
    bench: Arc<Workbench>,
    job: Option<Job>,
    starting: Option<(Made, usize, usize)>,
    count: usize,
    /// Of each circuit, what was there before its step, and the step.
    from: HashMap<String, (Made, usize)>,
    steps: usize,
    /// What the player saw after the last thing that they did.
    want: Made,
    /// The last that could be played of the step that the player is at.
    held: Option<Made>,
    /// What was tried and can't be played.
    refused: Vec<Made>,
    /// A start of the sound says something else than what came of the last change.
    started: bool,
}
impl World {
    fn new(bench: &Arc<Workbench>) -> Self {
        let mut g = bench.lock();
        // a thread that does nothing, so that none is begun
        let worker = g.worker.take().unwrap_or_else(|| std::thread::spawn(|| ()));
        *g = Inner { maker: Some(Box::new(Fake(vec![]))), started: true, makers: 1, worker: Some(worker), ..Inner::default() };
        drop(g);
        Self { bench: bench.clone(), job: None, starting: None, count: 0, from: HashMap::new(), steps: 0, want: Made::default(), held: None, refused: vec![], started: false }
    }
    fn edit(&mut self, too_dear: bool, new: bool) {
        self.count += 1;
        let g = self.bench.lock();
        let to = Made { changes: circuit(self.count, too_dear), ..Made::default() };
        if new { self.steps += 1; self.held = None }
        let before = if new { g.now.clone() } else { g.before.clone() };
        self.from.insert(to.text(), (before, self.steps));
        self.bench.put(g, to.changes.clone(), new);
        self.want = to;
    }
    /// False if it can't be done now.
    fn act(&mut self, event: char) -> bool {
        match event {
            // a change that can be played and one that can't, each as a step or as more of the same drag
            'N' => self.edit(false, true),
            'D' => self.edit(true, true),
            'n' => self.edit(false, false),
            'd' => self.edit(true, false),
            // to the stock circuit, to one and the same that can be played and to one that can't, as a step or as more of the same drag
            '0' | 'o' | '1' | 'i' | 'X' | 'x' => {
                let to = match event { '0' | 'o' => vec![], '1' | 'i' => circuit(1, false), _ => circuit(1, true) };
                self.bench.put(self.bench.lock(), to, "01X".contains(event));
            }
            'U' | 'R' => {
                let g = self.bench.lock();
                if if event == 'U' { &g.undo } else { &g.redo }.is_empty() { return false }
                drop(g);
                if event == 'U' { self.bench.undo() } else { self.bench.redo() }
                self.want = self.bench.lock().now.clone();
                // what a drag goes on with after this is a step of its own
                self.steps += 1;
                self.held = None;
            }
            // the thread takes what is wanted, and comes back with it
            'T' => {
                let mut g = self.bench.lock();
                if self.job.is_some() || !g.wanted { return false }
                self.job = g.take(true, false);
                return self.job.is_some();
            }
            'F' => {
                let Some(mut job) = self.job.take() else { return false };
                let made = job.maker.make(&job.tried, None);
                // a start throws away what was at work before it
                if job.which == self.bench.lock().makers {
                    if made.is_err() { self.refused.push(job.tried.clone()) } else if self.step(&job.tried) == Some(self.steps) { self.held = Some(job.tried.clone()) }
                }
                let mut g = self.bench.lock();
                let gone = made.is_err() && job.which == g.makers && g.now == job.tried;
                if self.bench.give(&mut g, job, Some(made), Looked::default(), false) { self.job = g.take(true, true) }
                // the whole step went, and not only the last value of a drag
                if gone && self.held.is_none() { self.steps += 1 }
            }
            // a start of the sound begins, and ends
            'S' => {
                if self.starting.is_some() { return false }
                let g = self.bench.lock();
                self.starting = Some((g.now.clone(), g.steps, self.steps));
            }
            's' => {
                let Some((made, step, mine)) = self.starting.take() else { return false };
                let mut plays = made.clone();
                plays.changes.retain(|c| c.0 != "X");
                self.started = true;
                // what was refused meanwhile is gone already
                if plays != made && !self.refused.contains(&made) {
                    if let Some(from) = self.from.get(&made.text()).cloned() { self.from.insert(plays.text(), from); }
                    for (before, _) in self.from.values_mut() { if *before == made { *before = plays.clone() } }
                    if self.want == made { self.want = plays.clone() }
                }
                // what the thread had made of a drag meanwhile is gone with the old sound
                self.held = (mine == self.steps && (plays == made || self.want == plays)).then(|| plays.clone());
                let mut g = self.bench.lock();
                g.begin(Box::new(Fake(plays.changes.clone())), &(made, step), plays, Said::Nothing);
                self.bench.work(g);
            }
            _ => unreachable!(),
        }
        true
    }
    fn step(&self, m: &Made) -> Option<usize> {
        self.from.get(&m.text()).map(|f| f.1)
    }
    /// What was there before this one's step, and so on back to the stock circuit, without what can't be played; the newest first.
    fn back(&self, m: &Made) -> Vec<Made> {
        let (mut all, mut m) = (vec![], m);
        while let Some((before, _)) = self.from.get(&m.text()) {
            if !dear(before) { all.push(before.clone()) }
            m = before;
        }
        all
    }
    /// Lets all come to its end, and says what is wrong then. `known`: each circuit came once, so that it is known what was there before it.
    fn judge(&mut self, known: bool) -> Vec<&'static str> {
        self.act('s');
        let mut turns = 0;
        loop {
            self.act('F');
            if self.job.is_none() && !self.act('T') { break }
            turns += 1;
            if turns > 20 { return vec!["it never ends"] }
        }
        let g = self.bench.lock();
        let mut wrong = vec![];
        if g.wanted || g.busy || g.maker.is_none() { wrong.push("it isn't at rest") }
        if g.now != g.good || g.now != g.plays || g.maker.as_ref().unwrap().has().0 != g.now.changes { wrong.push("what is shown isn't what sounds") }
        if g.undo.last() == Some(&g.now) { wrong.push("an undo does nothing") }
        if g.redo.last() == Some(&g.now) { wrong.push("a redo does nothing") }
        if g.before != g.now && g.undo.last() != Some(&g.before) { wrong.push("what was there before the step isn't where undo leads") }
        if !known { return wrong }
        // what the player saw last, or if that can't be played the last of its drag that could be, or else the newest before it
        if g.now != self.want {
            if !dear(&self.want) { wrong.push("a change that can be played is lost") }
            else if Some(&g.now) != self.held.as_ref().or(self.back(&self.want).first()) { wrong.push("it went back to another than the one before") }
        }
        // one that nobody tried, as the next came too soon, is still there, and goes when it is tried
        if !g.undo.iter().rev().filter(|m| !dear(m)).eq(&self.back(&g.now)) || g.undo.iter().any(|m| self.refused.contains(m)) { wrong.push("undo doesn't lead through what was before") }
        if !self.started && match &g.said { Said::Refused(f) => g.now == self.want || *f != fault(&self.want), _ => g.now != self.want } { wrong.push("the refusal isn't said, or is said of what plays") }
        wrong
    }
}
fn all(events: &str, most: usize, known: bool) {
    let bench = Workbench::new(rat::parts());
    let (mut count, mut wrong) = (0, std::collections::BTreeMap::<&str, (usize, String)>::new());
    let mut orders = vec![String::new()];
    for _ in 0..most {
        let mut longer = vec![];
        for order in &orders { for event in events.chars() {
            let mut world = World::new(&bench);
            for event in order.chars() { world.act(event); }
            if !world.act(event) { continue }
            let order = format!("{order}{event}");
            for what in world.judge(known) { wrong.entry(what).or_insert((0, order.clone())).0 += 1 }
            longer.push(order);
            count += 1;
        } }
        orders = longer;
    }
    println!("{count} orders");
    assert!(wrong.is_empty(), "how many, and the shortest: {wrong:#?}");
}
/// However changes, undos and the thread's work follow each other: it ends, what is shown is what sounds, nothing that was undone comes back, and nothing that can be played is lost.
#[test]
fn every_order_ends_well() {
    all("NDndURTF", DEPTH, true);
}
/// The same with a start of the sound somewhere in it.
#[test]
fn every_order_with_a_start_ends_well() {
    all("NDndURTFSs", DEPTH - 1, true);
}
/// The player comes back to what was there already, as with a switch. Then it can't be known from a circuit alone what was there before it, and the rules are fewer.
#[test]
fn every_order_of_a_few_circuits_ends_well() {
    all("01oiXxURTF", DEPTH - 1, false);
}
const DEPTH: usize = 7;
/// A drag goes back to what it began with, which nobody had tried yet, and that is refused. Undo doesn't lead there when the drag goes on.
#[test]
fn what_a_drag_began_with_is_refused_in_it() {
    let bench = Workbench::new(rat::parts());
    let mut world = World::new(&bench);
    for event in "X1TxFTF".chars() { assert!(world.act(event), "{event}") }
    assert!(matches!(bench.look().said, Said::Refused(_)) && bench.look().changes == circuit(1, false));
    bench.put(bench.lock(), circuit(2, false), false);
    bench.undo();
    assert!(!bench.is_changed());
}
/// A knob has made it dearer since it was made. It goes on sounding, so it stays where it is, and so does the way back.
#[test]
fn what_sounds_stays_when_it_is_refused() {
    let bench = Workbench::new(rat::parts());
    let mut world = World::new(&bench);
    for event in "NNTFUR".chars() { assert!(world.act(event)) }
    let mut g = bench.lock();
    let (now, job) = (g.now.clone(), g.take(true, false).unwrap());
    let refused = Err(fault(&now));
    assert!(!bench.give(&mut g, job, Some(refused), Looked::default(), false));
    assert!(g.now == now && g.undo.len() == 2 && !g.wanted && matches!(g.said, Said::Refused(_)));
}
