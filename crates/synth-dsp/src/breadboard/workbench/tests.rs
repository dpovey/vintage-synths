use super::*;
use crate::{breadboard::{Kind, list::{read_changes, write_changes}, tests::bias}, fx::rat};
use std::time::Instant;

const RATE: f64 = 192_000.0;
fn wait(bench: &Workbench) -> Shown {
    let start = Instant::now();
    loop {
        let shown = bench.look();
        if !shown.busy { return shown }
        // only one that hangs takes so long
        assert!(start.elapsed().as_secs() < 120);
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn until(mut is: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is() { assert!(start.elapsed().as_secs() < 120); std::thread::sleep(Duration::from_millis(1)) }
}
fn begun() -> (Arc<Workbench>, Player<2>) {
    let bench = Workbench::new(rat::parts());
    let player = bench.start(&[0.15; 2], RATE, Some(rat::WRITTEN));
    (bench, player)
}
fn farads(x: f64) -> Change {
    Change::Be(Kind::Capacitor(x))
}

/// Nobody hears most of what a slider passes, and one step takes it all back.
#[test]
fn a_dragged_value_ends_where_it_was_left() {
    let (bench, mut player) = begun();
    for i in 1..200 { assert!(bench.change("C8", farads(3.3e-9 + i as f64 * 1e-10), i == 1)); player.begin(); }
    let shown = wait(&bench);
    assert!(shown.undo && matches!(shown.said, Said::Plays(_)));
    assert_eq!(bench.text(), "breadboard 1\nC8 = 23.2n\n");
    bench.change("D1", Change::Out, true);
    bench.undo();
    assert_eq!(bench.text(), "breadboard 1\nC8 = 23.2n\n");
    bench.undo();
    assert_eq!((bench.text().as_str(), bench.is_changed()), ("", false));
    bench.redo();
    bench.redo();
    assert_eq!(bench.text(), "breadboard 1\nC8 = 23.2n\nD1 out\n");
    let shown = wait(&bench);
    assert!(shown.undo && !shown.redo);
    bench.stop();
    // its thread has gone, and holds nothing
    assert_eq!(Arc::strong_count(&bench), 1);
}
/// What can be seen at a look, and what the trial finds. Neither leaves anything to undo, and what sounded stays.
#[test]
fn what_cannot_be_takes_itself_back() {
    let (bench, _player) = begun();
    bench.change("C8", farads(10e-9), true);
    wait(&bench);
    let short = Change::Add(Kind::Wire, vec!["supply".into(), "ground".into()]);
    assert!(!bench.change("X1", short, true));
    assert!(matches!(bench.look().said, Said::Refused(Fault { why: Why::Shorts(..), .. })));
    // twenty more diodes take too many sums
    let many = (1..=40).map(|i| (format!("X{i}"), Change::Add(Kind::read("diode", "1N914").unwrap(), vec!["clipped".into(), "ground".into()])));
    let all = bench.look().changes.into_iter().chain(many).collect();
    assert!(bench.set(all, true));
    let shown = wait(&bench);
    assert!(matches!(shown.said, Said::Refused(Fault { why: Why::TooDear(_), .. })), "{:?}", shown.said);
    assert_eq!(bench.text(), "breadboard 1\nC8 = 10n\n");
    bench.undo();
    assert!(!bench.is_changed() && !bench.look().undo);
    bench.stop();
}
#[test]
fn a_project_begins_with_its_circuit() {
    let text = "breadboard 1 even\nD1 = red-LED\nX1 + capacitor 47n clipped ground\n";
    let bench = Workbench::new(rat::parts());
    bench.read(text);
    assert_eq!(bench.text(), text);
    let mut player = bench.start::<2>(&[0.15; 2], RATE, Some(rat::WRITTEN));
    let shown = bench.look();
    assert!(shown.even && !shown.busy && shown.changes.len() == 2 && !shown.undo);
    let loud = |p: &mut Player<2>| (0..19_200).map(|i| p.process([0.3 * (i as f64 * 0.01).sin(); 2])[0].abs()).fold(0.0, f64::max);
    let before = loud(&mut player);
    // the same again is no news, and keeps the way back; a line that says nothing is alone in that, and is told
    bench.change("C8", farads(10e-9), true);
    bench.read(&bench.text());
    assert!(bench.look().undo);
    bench.read(&format!("{text}R99 = 1k\n"));
    let shown = wait(&bench);
    assert!(!shown.undo && shown.said == Said::LeftOut(vec!["R99 = 1k".into()]));
    // a project from before there was any. It is heard from the next start on
    bench.read("");
    assert_eq!((bench.text().as_str(), wait(&bench).changes.len()), ("", 0));
    let mut player = bench.start::<2>(&[0.15; 2], RATE, Some(rat::WRITTEN));
    println!("{before} V, and as it was sold {}", loud(&mut player));
    bench.stop();
}
/// A host that turns a knob while it stands still, and then starts the sound anew, hears nothing of it, also with the circuit as it was sold.
#[test]
fn after_a_reset_it_begins_where_it_rests_now() {
    for changes in [vec![], vec![("C3".to_string(), farads(1.1e-9))]] {
        let bench = Workbench::new(bias());
        let knob = Arc::new(AtomicU32::new(5));
        let at = knob.clone();
        bench.follow(Some(Box::new(move || vec![at.load(Relaxed) as f64 / 100.0])));
        bench.set(changes, true);
        let mut player = bench.start::<1>(&[0.05], RATE, None);
        let play = |p: &mut Player<1>| (0..9600).map(|i| { if i % 64 == 0 { p.begin(); p.turn(0, 1.0) } p.process([0.0])[0] }).fold(0.0f64, |m, y| m.max(y.abs()));
        let without = play(&mut player);
        knob.store(100, Relaxed);
        // two looks, and time for a busy computer
        let mut with = without;
        for _ in 0..100 {
            std::thread::sleep(LOOK);
            player.renew();
            with = play(&mut player);
            if with < 1e-6 { break }
        }
        println!("{without:.2} V before anybody looked, {with:.1e} after");
        assert!(without > 0.1 && with < 1e-6);
        bench.stop();
    }
}
/// What failed while it played stays in the project, and the window says so. The next change and the next start try it again.
#[test]
fn a_project_keeps_what_failed() {
    let (bench, mut player) = begun();
    let play = |p: &mut Player<2>, n: usize| for i in 0..n { if i % 512 == 0 { p.begin() } p.process([0.2 * (i as f64 * 0.01).sin(); 2]); };
    let said = |is: &dyn Fn(&Said) -> bool| { let start = Instant::now(); while !is(&bench.look().said) { assert!(start.elapsed().as_secs() < 120); std::thread::sleep(Duration::from_millis(5)) } };
    bench.change("C8", farads(10e-9), true);
    wait(&bench);
    play(&mut player, 20_000);
    bench.change("D1", Change::Out, true);
    wait(&bench);
    play(&mut player, 20_000);
    let text = "breadboard 1
C8 = 10n
D1 out
";
    for again in 0..2 {
        player.spoil();
        play(&mut player, 20_000);
        said(&|said| matches!(said, Said::FellBack(f) if f.part == "D1"));
        let shown = bench.look();
        assert!(bench.text() == text && shown.undo && !shown.busy && bench.is_changed(), "{again}");
        // what can't be made leaves the project what it had, and not what sounds
        if again == 1 { break }
        player.renew();
        said(&|said| *said == Said::Nothing);
    }
    let many = (1..=40).map(|i| (format!("X{i}"), Change::Add(Kind::read("diode", "1N914").unwrap(), vec!["clipped".into(), "ground".into()])));
    bench.set(bench.look().changes.into_iter().chain(many).collect(), true);
    assert!(matches!(wait(&bench).said, Said::Refused(_)) && bench.text() == text);
    bench.change("R8", Change::Be(Kind::Resistor(1e3)), true);
    assert!(matches!(wait(&bench).said, Said::Plays(_)) && bench.text() == format!("{text}R8 = 1k
"));
    bench.stop();
}
/// A part that is again what it was isn't a change, and one that was added keeps one line.
#[test]
fn changes_say_no_more_than_they_have_to() {
    let stock = rat::parts();
    let text = |steps: &[(&str, Change)]| write_changes(&steps.iter().fold(vec![], |all, (part, change)| stock.with(&all, part, change.clone())));
    assert_eq!(text(&[("C8", farads(10e-9)), ("C8", farads(3.3e-9))]), "");
    assert_eq!(text(&[("R5", Change::Move(1, "clipped".into())), ("R5", Change::Move(1, "ground".into())), ("R5", Change::Move(1, "high-foot".into()))]), "");
    assert_eq!(text(&[("R5", Change::Out), ("R5", Change::Bridged)]), "breadboard 1\nR5 bridged\n");
    let added = ("X1", Change::Add(Kind::Resistor(1e3), vec!["clipped".into(), "ground".into()]));
    assert_eq!(text(&[added.clone(), ("X1", Change::Be(Kind::Resistor(2e3))), ("X1", Change::Move(0, "gate".into()))]), "breadboard 1\nX1 + resistor 2k gate ground\n");
    assert_eq!(text(&[added.clone(), ("X1", Change::Out)]), "");
    let left = read("X2 + tube 12AX7 clipped ground gate", &stock).2;
    assert_eq!([List::free_name(&[], &Left::default()), List::free_name(&stock.with(&[], added.0, added.1.clone()), &Left::default()), List::free_name(&stock.with(&[], added.0, added.1), &left)], ["X1", "X2", "X3"]);
}

/// As a host does it with a plug-in that plays already: it reads the project, and starts the sound anew. What of it can't be played is told and kept, and takes nothing with it.
#[test]
fn another_project_is_judged_by_the_new_start() {
    for (text, told) in [
        ("breadboard 1\nC8 = 10n\nR99 = 1k\n", "R99 = 1k"), ("breadboard 2\nC8 = 10n\nC9 melted\n", "C9 melted"), ("breadboard 1\nC8 = 10n\nX1 + wire - supply ground\n", "a short circuit"),
        ("breadboard 1\nC8 = 10n\nD1 = red-LED\nX1 + pnp germanium input chip-out ground\n", "X1"),
    ] { for _ in 0..4 {
        let (bench, _player) = begun();
        bench.change("R5", Change::Out, true);
        wait(&bench);
        bench.read(text);
        let _player = bench.start::<2>(&[0.15; 2], RATE, Some(rat::WRITTEN));
        // the thread would have tried it by now
        std::thread::sleep(Duration::from_millis(60));
        let shown = wait(&bench);
        assert_eq!((bench.text().as_str(), shown.undo), (text, false));
        assert!(shown.changes[0] == ("C8".into(), farads(10e-9)) && !shown.left.is_empty(), "{:?}", shown.changes);
        assert!(matches!(&shown.said, Said::LeftOut(all) if all.iter().any(|t| t.contains(told))), "{:?}", shown.said);
        // it is said until the player does something
        bench.change("C8", farads(22e-9), true);
        assert!(matches!(wait(&bench).said, Said::Plays(_)));
        let lines = |t: &str| { let mut all: Vec<String> = t.lines().map(Into::into).collect(); all.sort(); all };
        assert_eq!(lines(&bench.text()), lines(&text.replace("10n", "22n")));
        bench.stop();
    } }
}
/// Plays with DISTORTION low, and takes too long with it high.
const DEAR: &str = "breadboard 1\nX1 + diode 1N914 driven coupled\nX2 + diode 1N34A filtered supply\nX3 + resistor 1k output chip-out\n";
/// A project that was made with a later version, or opens with the knobs at a place where a part is too dear, is saved with all that it had.
#[test]
fn what_cannot_be_played_stays_in_the_project() {
    let begun = |text: &str, turns: [f64; 2]| { let bench = Workbench::new(rat::parts()); bench.read(text); let player = bench.start::<2>(&turns, RATE, Some(rat::WRITTEN)); (bench, player) };
    let text = "breadboard 2 even\nC8 = 10n\nD1 = 1N5817\nX1 + tube 12AX7 clipped ground gate\nX1.2 > filtered\n";
    let (bench, _player) = begun(text, [0.15; 2]);
    assert_eq!(bench.text(), text);
    // opened again by this version it is the same
    let (again, _other) = begun(&bench.text(), [0.15; 2]);
    assert_eq!(again.text(), text);
    again.stop();
    bench.change("R8", Change::Be(Kind::Resistor(1e3)), true);
    assert_eq!(bench.text(), text.replace("C8 = 10n\n", "C8 = 10n\nR8 = 1k\n"), "another part than those that are left out");
    bench.change("D1", Change::Out, true);
    let now = "breadboard 2 even\nC8 = 10n\nR8 = 1k\nD1 out\nX1 + tube 12AX7 clipped ground gate\nX1.2 > filtered\n";
    assert_eq!(bench.text(), now);
    wait(&bench);
    bench.original();
    assert_eq!((bench.text().as_str(), bench.is_changed()), ("breadboard 1 even\n", false));
    bench.undo();
    assert_eq!(bench.text(), now);
    bench.stop();
    // the last of its lines goes, and with it the mark of the later version
    let (bench, _player) = begun("breadboard 2\nC9 melted\n", [0.15; 2]);
    bench.change("C9", Change::Out, true);
    assert_eq!(bench.text(), "breadboard 1\nC9 out\n");
    bench.stop();
    // nothing of it can be played, and the player can still get rid of it
    let (bench, _player) = begun("breadboard 2\nR5 melted\n", [0.15; 2]);
    assert!(bench.is_changed() && bench.look().changes.is_empty());
    bench.original();
    assert_eq!(bench.text(), "");
    bench.stop();

    // too dear at one place of the knobs, and back when it starts at another
    let (bench, _player) = begun(DEAR, [1.0, 0.15]);
    assert!(matches!(&bench.look().said, Said::LeftOut(all) if all.len() == 1 && all[0].contains("as long to work out")), "{:?}", bench.look().said);
    assert!(read_changes(DEAR, bench.stock()).0.iter().all(|c| bench.text().contains(&write_changes(std::slice::from_ref(c))[13..])), "{}", bench.text());
    let _player = bench.start::<2>(&[0.01, 0.15], RATE, Some(rat::WRITTEN));
    let shown = bench.look();
    assert!(shown.left.is_empty() && matches!(shown.said, Said::Plays(_)), "{:?}", shown.said);
    bench.stop();
}
const SINGS: &str = "breadboard 1\nC1 out\nR5 out\nR4 bridged\nC5 = 10n\nX1 + resistor 10k chip-out coupled\nX2 + resistor 10k coupled half-supply\n";
/// One that sings is known to at once, and the next one isn't taken for it.
#[test]
fn it_is_known_whether_it_sings() {
    let text = SINGS;
    let bench = Workbench::new(rat::parts());
    let start = || bench.start::<2>(&[0.15; 2], 384e3, Some(rat::WRITTEN));
    bench.read(text);
    let _one = start();
    assert!(bench.sings() && matches!(bench.look().said, Said::Plays(Report { sings: Some(hz), .. }) if (3e3..3.6e3).contains(&hz)), "{:?}", bench.look().said);
    bench.original();
    assert!(!bench.sings() && wait(&bench).changes.is_empty() && !bench.sings());
    bench.undo();
    wait(&bench);
    assert!(bench.sings());
    bench.read("breadboard 1\nC8 = 10n\n");
    let mut player = start();
    assert!(!bench.sings());
    // nor is the one that comes back when it fails
    bench.set(read_changes(SINGS, bench.stock()).0, true);
    wait(&bench);
    assert!(bench.sings());
    let mut play = |player: &mut Player<2>| for i in 0..20_000 { if i % 512 == 0 { player.begin() } player.process([0.0; 2]); };
    play(&mut player);
    player.spoil();
    play(&mut player);
    until(|| matches!(bench.look().said, Said::FellBack(_)));
    assert!(!bench.sings());
    bench.stop();
}
/// A project that comes while a circuit is being made is what is told about, and not that circuit.
#[test]
fn what_was_being_made_when_a_project_came_is_forgotten() {
    let (bench, _player) = begun();
    let text = "breadboard 1\nC8 = 10n\nR99 = 1k\n";
    // the thread has taken what it makes them with, and is at it for longer than this takes: if it was done already, once more
    let mut met = false;
    for again in 0..20 {
        bench.change("C8", farads((20 + again) as f64 * 1e-9), true);
        until(|| { let g = bench.lock(); g.maker.is_none() || !g.busy && !g.wanted });
        let g = bench.lock();
        if !g.busy { continue }
        drop(g);
        bench.read(text);
        let g = bench.lock();
        // it can't have come back before this lock, or there is a maker now, which is the fault
        met = g.busy || g.maker.is_some();
        drop(g);
        if met { break }
        let _player = bench.start::<2>(&[0.15; 2], RATE, Some(rat::WRITTEN));
    }
    assert!(met);
    let shown = wait(&bench);
    assert!(shown.said == Said::LeftOut(vec!["R99 = 1k".into()]) && bench.lock().maker.is_none(), "{:?}", shown.said);
    bench.stop();
}
/// With EQUAL LOUDNESS a knob has the circuit made anew. What was left out of the project is still said.
#[test]
fn a_knob_leaves_it_said_what_was_left_out() {
    let bench = Workbench::new(rat::parts());
    let knob = Arc::new(AtomicU32::new(15));
    let at = knob.clone();
    bench.follow(Some(Box::new(move || vec![at.load(Relaxed) as f64 / 100.0, 0.15])));
    bench.read("breadboard 1 even\nC8 = 10n\nR99 = 1k\n");
    let mut player = bench.start::<2>(&[0.15; 2], RATE, Some(rat::WRITTEN));
    let left = Said::LeftOut(vec!["R99 = 1k".into()]);
    assert_eq!(bench.look().said, left);
    let was: *const _ = player.steps();
    knob.store(90, Relaxed);
    until(|| { bench.open(); player.begin(); player.process([0.0; 2]); !std::ptr::eq(was, player.steps()) });
    assert_eq!(wait(&bench).said, left);
    bench.stop();
}
/// A drag goes through values that can't be, or is for a moment back at the value that it began with. One step undoes it all the same.
#[test]
fn a_drag_is_one_step_whatever_it_passes() {
    let (bench, _player) = begun();
    let be = |x: f64| Change::Be(Kind::Supply(x));
    bench.set(read_changes("half-supply = 2\nX1 + diode 1N914 half-supply ground", bench.stock()).0, true);
    wait(&bench);
    let text = bench.text();
    // seen at a look: the window tries until one is taken
    assert!(!bench.change("half-supply", be(4.0), true) && bench.change("half-supply", be(1.5), true));
    bench.undo();
    assert_eq!(bench.text(), text);
    // the trial finds it
    let with = |diodes: usize| (2..2 + diodes).map(|i| (format!("X{i}"), Change::Add(Kind::read("diode", "1N914").unwrap(), vec!["clipped".into(), "ground".into()]))).chain(bench.look().changes).collect::<Changes>();
    let (dear, one) = (with(38), with(1));
    assert!(bench.set(dear, true));
    assert!(matches!(wait(&bench).said, Said::Refused(_)) && bench.text() == text);
    bench.set(one.clone(), false);
    wait(&bench);
    bench.undo();
    assert_eq!(bench.text(), text);
    // through where it was
    let was = bench.look().changes;
    bench.set(one.clone(), true);
    bench.set(was, false);
    bench.set(one, false);
    bench.undo();
    assert_eq!(bench.text(), text);
    bench.stop();
}
/// Holds the thread where it asks for the knobs, which it does with what it is to make already in its hand.
struct Gate(std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<()>);
impl Gate {
    /// `making`: at the next circuit that it makes. Otherwise when it next looks, with nothing to make.
    fn new(bench: &Arc<Workbench>, making: bool) -> Self {
        let ((came, comes), (go, goes)) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
        let (at, held) = (Arc::downgrade(bench), std::cell::Cell::new(false));
        bench.follow(Some(Box::new(move || {
            if !held.get() && at.upgrade().is_some_and(|b| b.lock().busy == making) {
                held.set(true);
                came.send(()).unwrap();
                goes.recv().unwrap();
            }
            vec![0.15; 2]
        })));
        Self(comes, go)
    }
    fn held(&self) { self.0.recv_timeout(Duration::from_secs(120)).unwrap() }
    fn open(&self) { self.1.send(()).unwrap() }
}
/// Forty diodes more, which take too many sums.
fn dear(bench: &Arc<Workbench>) {
    let many = (1..=40).map(|i| (format!("X{i}"), Change::Add(Kind::read("diode", "1N914").unwrap(), vec!["clipped".into(), "ground".into()])));
    assert!(bench.set(bench.look().changes.into_iter().chain(many).collect(), true));
}
/// What can't be played goes back to what was there when it came, `text`, and not to what the thread made last. `order` is what the player does after C8 was 10 nF.
fn goes_back(text: &str, order: impl Fn(&Arc<Workbench>)) {
    let base = "breadboard 1\nC8 = 10n\n";
    let (bench, _player) = begun();
    bench.change("C8", farads(10e-9), true);
    wait(&bench);
    order(&bench);
    let shown = wait(&bench);
    assert!(matches!(shown.said, Said::Refused(Fault { why: Why::TooDear(_), .. })), "{:?}", shown.said);
    assert_eq!(bench.text(), text);
    // what is shown is what sounds
    { let g = bench.lock(); assert!(g.plays == g.now && g.maker.as_ref().unwrap().has().0 == g.now.changes); }
    // and the refused one is no step
    bench.undo();
    assert_eq!(bench.text(), if text == base { "" } else { base });
    bench.stop();
}
#[test]
fn a_refused_change_leaves_undone_what_was_undone_while_it_was_made() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        let gate = Gate::new(bench, true);
        bench.change("C8", farads(20e-9), true);
        gate.held();
        bench.undo();
        dear(bench);
        gate.open();
    });
}
#[test]
fn a_refused_change_leaves_undone_what_had_been_made() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        bench.change("C8", farads(20e-9), true);
        wait(bench);
        let gate = Gate::new(bench, false);
        gate.held();
        bench.undo();
        dear(bench);
        gate.open();
    });
}
#[test]
fn a_refused_change_leaves_the_one_before_that_was_not_made_yet() {
    goes_back("breadboard 1\nC8 = 20n\n", |bench| {
        let gate = Gate::new(bench, false);
        gate.held();
        bench.change("C8", farads(20e-9), true);
        dear(bench);
        gate.open();
    });
}
#[test]
fn two_refused_changes_both_go() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        let gate = Gate::new(bench, false);
        gate.held();
        dear(bench);
        dear_too(bench);
        gate.open();
    });
}
/// The diodes of `dear` are still in this one, so it can't be played either.
fn dear_too(bench: &Arc<Workbench>) {
    assert!(bench.look().changes.len() > 40 && bench.change("C8", farads(30e-9), true));
}
#[test]
fn two_refused_changes_leave_the_one_before_that_was_not_made_yet() {
    goes_back("breadboard 1\nC8 = 20n\n", |bench| {
        let gate = Gate::new(bench, false);
        gate.held();
        bench.change("C8", farads(20e-9), true);
        dear(bench);
        dear_too(bench);
        gate.open();
    });
}
#[test]
fn two_refused_changes_leave_undone_what_was_undone() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        let gate = Gate::new(bench, true);
        bench.change("C8", farads(20e-9), true);
        gate.held();
        bench.undo();
        dear(bench);
        dear_too(bench);
        gate.open();
    });
}
/// The first is at work when the second comes, and is no step that an undo could lead to.
#[test]
fn a_refused_change_is_no_step_for_the_one_after_it() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        let gate = Gate::new(bench, true);
        dear(bench);
        gate.held();
        dear_too(bench);
        gate.open();
    });
}
#[test]
fn a_start_of_the_sound_leaves_undone_what_was_undone_meanwhile() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        bench.change("C8", farads(20e-9), true);
        wait(bench);
        bench.start_while::<2>(&[0.15; 2], RATE, Some(rat::WRITTEN), || { bench.undo(); dear(bench) });
    });
}
/// Undone and done again while it is tried, it goes only once, and it is said why.
#[test]
fn a_refusal_is_said_after_undo_and_redo() {
    goes_back("breadboard 1\nC8 = 10n\n", |bench| {
        let gate = Gate::new(bench, true);
        dear(bench);
        gate.held();
        bench.undo();
        bench.redo();
        gate.open();
    });
}
/// A change that comes while what was there before a refusal is made again plays, and then the refusal is over.
#[test]
fn a_change_after_a_refusal_is_said_to_play() {
    let (bench, _player) = begun();
    let gate = Gate::new(&bench, false);
    bench.change("C8", farads(10e-9), true);
    gate.held();
    bench.change("C8", farads(20e-9), true);
    dear(&bench);
    gate.open();
    until(|| matches!(bench.look().said, Said::Refused(_)));
    bench.change("C8", farads(30e-9), true);
    assert!(matches!(wait(&bench).said, Said::Plays(_)));
    assert_eq!(bench.text(), "breadboard 1\nC8 = 30n\n");
    bench.stop();
}
/// A drag that ends where it can't be played stays at its last value that could.
#[test]
fn a_drag_stays_at_what_could_be_played() {
    goes_back("breadboard 1\nC8 = 20n\n", |bench| {
        bench.change("C8", farads(15e-9), true);
        bench.change("C8", farads(20e-9), false);
        wait(bench);
        let many = (1..=40).map(|i| (format!("X{i}"), Change::Add(Kind::read("diode", "1N914").unwrap(), vec!["clipped".into(), "ground".into()])));
        let more: Changes = bench.look().changes.into_iter().chain(many).collect();
        // also when it has been there once already
        for more in [bench.stock().with(&more, "C8", farads(25e-9)), more] { wait(bench); assert!(bench.set(more, false)) }
    });
}
/// Taken back by hand while it is tried: what was there before and after it is one and the same.
#[test]
fn a_refused_change_leaves_no_step_that_does_nothing() {
    let (bench, _player) = begun();
    bench.change("C8", farads(10e-9), true);
    wait(&bench);
    let (was, gate) = (bench.look().changes, Gate::new(&bench, true));
    dear(&bench);
    gate.held();
    bench.set(was, true);
    bench.change("C8", farads(20e-9), true);
    gate.open();
    wait(&bench);
    bench.undo();
    assert_eq!(bench.text(), "breadboard 1\nC8 = 10n\n");
    bench.undo();
    assert_eq!(bench.text(), "");
    bench.stop();
}
/// A project comes in the middle of a drag.
#[test]
fn a_drag_that_goes_on_in_another_project_can_be_undone() {
    let (bench, _player) = begun();
    bench.change("C8", farads(20e-9), true);
    bench.read("breadboard 1\nD1 out\n");
    bench.change("C8", farads(30e-9), false);
    bench.undo();
    assert_eq!(bench.text(), "breadboard 1\nD1 out\n");
    bench.stop();
}
/// A text that no window wrote opens at once, and says so.
#[test]
fn a_text_without_end_is_cut() {
    for text in ["C8 = 10n\n".repeat(7_000_000), "x ".repeat(30_000_000)] {
        let start = Instant::now();
        let (changes, lost) = read_changes(&text, &rat::parts());
        println!("{} read, {} told, {:?}", changes.len(), lost.len(), start.elapsed());
        assert!(start.elapsed().as_secs_f64() < 0.5 && lost.last().unwrap() == "…");
    }
}
