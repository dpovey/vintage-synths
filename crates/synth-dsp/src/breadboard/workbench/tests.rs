use super::*;
use crate::{breadboard::{Kind, tests::bias}, fx::rat};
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
    // the same again is no news, and keeps the way back; a line that says nothing goes alone, and is told
    bench.change("C8", farads(10e-9), true);
    bench.read(&bench.text());
    assert!(bench.look().undo);
    bench.read(&format!("{text}R99 = 1k\n"));
    let shown = wait(&bench);
    assert_eq!((bench.text().as_str(), shown.undo), (text, false));
    // a project from before there was any
    bench.read("");
    assert_eq!((bench.text().as_str(), wait(&bench).changes.len()), ("", 0));
    player.begin();
    loud(&mut player);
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
    assert_eq!((List::free_name(&[]), List::free_name(&stock.with(&[], added.0, added.1))), ("X1".into(), "X2".into()));
}
