use super::{build::{Built, build}, list::is_name, *};
use crate::{Noise, bench, fx::rat, oversample::Decimate};
use std::f64::consts::TAU;

/// What Drive-Pc79 runs its circuit at, from a host at 48 kHz.
const RATE: f64 = 384_000.0;
/// DISTORTION and FILTER in the middle.
const HALF: [f64; 2] = [0.15, 0.15];
const FREE: f64 = f64::INFINITY;

fn be(part: &str, value: &str) -> (String, Change) {
    let stock = rat::parts();
    (part.into(), Change::Be(stock.parts.iter().find(|p| p.name == part).unwrap().kind.with(value).unwrap()))
}
fn does(part: &str, change: Change) -> (String, Change) {
    (part.into(), change)
}
fn add(name: &str, word: &str, value: &str, ends: &str) -> (String, Change) {
    (name.into(), Change::Add(Kind::read(word, value).unwrap(), ends.split(' ').map(Into::into).collect()))
}
/// One of each sort of change, and whether the code written for the stock circuit still fits.
fn every_sort() -> Vec<(&'static str, Vec<(String, Change)>, bool)> {
    vec![
        ("another value", vec![be("C8", "10n")], true),
        ("red LEDs", vec![be("D1", "red-LED"), be("D2", "red-LED")], true),
        ("germanium diodes", vec![be("D1", "1N34A"), be("D2", "1N34A")], true),
        ("another chip", vec![be("U1", "OP07")], true),
        ("another transistor", vec![be("J1", "J201")], true),
        ("a diode out", vec![does("D1", Change::Out)], true),
        ("both diodes out", vec![does("D1", Change::Out), does("D2", Change::Out)], true),
        ("a resistor out", vec![does("R5", Change::Out)], true),
        ("a capacitor out", vec![does("C3", Change::Out)], true),
        ("a capacitor bridged", vec![does("C5", Change::Bridged)], true),
        ("a resistor bridged", vec![does("R8", Change::Bridged)], true),
        ("a pot bridged", vec![does("FILTER", Change::Bridged)], true),
        ("an added capacitor", vec![add("X1", "capacitor", "47n", "clipped ground")], false),
        ("an added diode", vec![does("D1", Change::Move(1, "x".into())), add("X2", "diode", "1N914", "x ground")], false),
        ("a net cut off", vec![does("C7", Change::Move(1, "nowhere".into()))], false),
    ]
}
fn made(changes: &[(String, Change)]) -> Built<2> {
    build(&rat::parts(), changes, &HALF, RATE, Some(rat::WRITTEN), FREE).unwrap_or_else(|f| panic!("{f}"))
}
fn board(even: bool) -> (Board<2>, Player<2>) {
    let (board, player, _) = Board::new(rat::parts(), vec![], &HALF, RATE, Some(rat::WRITTEN), even).unwrap();
    (board, player)
}
/// A guitar's string, near enough: harmonics that die away, the high ones sooner. `loud`: volts at its peak.
fn string(hz: f64, loud: f64, i: usize) -> f64 {
    let t = i as f64 / RATE;
    loud / 1.7 * (1..9).map(|n| { let n = n as f64; (-t * (0.7 + 0.5 * n)).exp() / n * (TAU * n * hz * t + n * n).sin() }).sum::<f64>()
}
fn most(x: impl IntoIterator<Item = f64>) -> f64 {
    x.into_iter().fold(0.0, |m, x| if x.abs() <= m { m } else { x.abs() })
}

#[test]
fn changes_are_kept_as_text() {
    let changes: Vec<_> = every_sort().into_iter().flat_map(|s| s.1).collect();
    let text = write_changes(&changes);
    println!("{text}");
    assert_eq!(read_changes(&text, &rat::parts()), (changes, vec![]));
    let (some, lost) = read_changes("C8 = 10n\nC8 = lots\nR99 = 1k\nD1 = 1N9999\n\nwhat is this\nR4.0 > x\nX1 + diode 1N914 clipped ground\nX1 = red-LED", &rat::parts());
    assert_eq!((some.len(), lost), (3, ["C8 = lots", "R99 = 1k", "D1 = 1N9999", "what is this", "R4.0 > x"].map(String::from).to_vec()));
    // every value of the list, and odd ones, to the last bit
    let mut noise = Noise::new(3);
    let odd = (0..2000).map(|_| 10f64.powf(-12.0 + 9.5 * (1.0 + noise.next() as f64)));
    let values = rat::parts().parts.into_iter().map(|p| p.kind).chain(odd.map(Kind::Resistor)).chain([Kind::Capacitor(47e-9), Kind::Resistor(999.9999999), Kind::Resistor(0.0)]);
    for kind in values { assert_eq!(kind.with(&kind.value()), Some(kind), "{}", kind.value()) }
    assert_eq!([4.7e-6, 22e-9, 560.0, 1e6, 1.5e3].map(|x| Kind::Resistor(x).value()), ["4.7u", "22n", "560", "1M", "1.5k"]);
}

/// What is out or bridged keeps its place in the sums. The answer has to be that of the circuit in which it really isn't there.
#[test]
fn a_changed_circuit_is_the_one_that_is_built_that_way() {
    let list = |change: &dyn Fn(&mut Vec<Part>)| { let mut l = rat::parts(); change(&mut l.parts); l };
    let drop = |names: &'static [&'static str]| move |p: &mut Vec<Part>| p.retain(|p| !names.contains(&p.name.as_str()));
    // both ends of it are one net
    let join = |name: &'static str| move |parts: &mut Vec<Part>| {
        let at = parts.iter().position(|p| p.name == name).unwrap();
        let ends = parts.remove(at).ends;
        let (from, to) = if ends[1] == "ground" { (&ends[0], &ends[1]) } else { (&ends[1], &ends[0]) };
        for e in parts.iter_mut().flat_map(|p| &mut p.ends) { if e == from { *e = to.clone() } }
    };
    for (what, changes, by_hand) in [
        ("a diode out", vec![does("D1", Change::Out)], list(&drop(&["D1"]))),
        ("both diodes out", vec![does("D1", Change::Out), does("D2", Change::Out)], list(&drop(&["D1", "D2"]))),
        ("47 ohms out", vec![does("R5", Change::Out)], list(&drop(&["R5", "C6"]))),
        ("C3 out", vec![does("C3", Change::Out)], list(&drop(&["C3"]))),
        ("C5 bridged", vec![does("C5", Change::Bridged)], list(&join("C5"))),
        ("R8 bridged", vec![does("R8", Change::Bridged)], list(&join("R8"))),
        ("a diode more", vec![does("D1", Change::Move(1, "x".into())), add("X1", "diode", "1N914", "x ground")], list(&|p| {
            p.iter_mut().find(|p| p.name == "D1").unwrap().ends[1] = "x".into();
            p.push(part("X1", Kind::read("diode", "1N914").unwrap(), "x ground"));
        })),
    ] {
        let mut ours = made(&changes);
        let mut theirs = build::<2>(&by_hand, &[], &HALF, RATE, None, FREE).unwrap();
        let (mut off, mut loud) = (0.0f64, 0.0f64);
        for i in 0..96_000 {
            let x = string(147.0, 0.3, i);
            let (a, b) = (ours.process([x; 2])[0], theirs.process([x; 2])[0]);
            (off, loud) = (off.max((a - b).abs()), loud.max(b.abs()));
        }
        println!("{what}: off by {off:.1e} V of {loud:.2}; by written code {}", ours.report.written);
        assert!(off < 2e-3 * loud);
    }
}

/// The stock circuit's code goes on fitting as long as nothing is added or moved.
#[test]
fn only_what_is_added_needs_the_slow_lists() {
    for (what, changes, written) in every_sort() {
        let it = made(&changes);
        println!("{what}: {:?}", it.report);
        assert_eq!(it.report.written, written, "{what}");
        assert!(it.report.sings.is_none());
    }
}

/// So much moves within a sample of the host, more than a line would: what a click is made of.
fn bend(y: &[f64]) -> f64 {
    most(y.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]))
}
/// A string is struck, and this is done to the circuit 0.15 s later. Gives what is heard from 5 ms before to 60 ms after, at the host's rate.
fn heard(hz: f64, loud: f64, mut player: impl FnMut(usize, [f64; 2]) -> f64) -> Vec<f64> {
    let mut down = Decimate::new(8);
    let y: Vec<f64> = (0..CHANGE + 23_040).map(|i| { down.push(player(i, [string(hz, loud, i); 2]) as f32); if i % 8 == 7 { down.value() as f64 } else { f64::NAN } }).collect();
    y.into_iter().skip(CHANGE - 1920).filter(|y| !y.is_nan()).collect()
}
const CHANGE: usize = 57_600;

/// A change while a note sounds, against the same note without one and against the new circuit from the start: the sound bends nowhere more quickly than one of those two does by itself.
/// Beside it what a plain exchange does, with the capacitors' volts kept as they are.
#[test]
fn a_change_makes_no_click() {
    println!("{:22} {:>9} {:>9} {:>9} | {:>9} {:>9}", "", "before", "after", "changed", "at once", "ends off");
    let mut worst = [0.0f64; 2];
    for (name, hz, loud, distortion) in [("silence", 110.0, 0.0, 0.15), ("clean", 196.0, 0.02, 0.01), ("distorted", 110.0, 0.2, 0.3)] {
        for (what, changes, _) in every_sort() {
            let turns = [distortion, 0.15];
            let new = || build::<2>(&rat::parts(), &changes, &turns, RATE, Some(rat::WRITTEN), FREE).unwrap();
            let (mut stock, mut always) = (build::<2>(&rat::parts(), &[], &turns, RATE, Some(rat::WRITTEN), FREE).unwrap(), new());
            let before = heard(hz, loud, |_, x| stock.process(x)[0]);
            let after = heard(hz, loud, |_, x| always.process(x)[0]);
            let (mut board, mut player, _) = Board::<2>::new(rat::parts(), vec![], &turns, RATE, Some(rat::WRITTEN), false).unwrap();
            let changed = heard(hz, loud, |i, x| {
                if i == CHANGE { board.set(changes.clone()).unwrap(); player.begin() }
                player.process(x)[0]
            });
            let (mut old, mut other) = (build::<2>(&rat::parts(), &[], &turns, RATE, Some(rat::WRITTEN), FREE).unwrap(), new());
            let at_once = heard(hz, loud, |i, x| {
                if i < CHANGE { return old.process(x)[0] }
                if i == CHANGE {
                    for (k, cap) in other.names().into_iter().enumerate() {
                        if let Some(j) = old.names().iter().position(|c| *c == cap) { for l in 0..2 { other.steps.charge(k, l, old.steps.charged(j, l)) } }
                    }
                }
                other.process(x)[0]
            });
            // where it has got to by the end, against the circuit that was there all the time
            let off = most(changed.iter().zip(&after).skip(2400).map(|(a, b)| a - b));
            let [a, b, c, d] = [&before, &after, &changed, &at_once].map(|y| bend(y));
            println!("{name:9} {what:22} {a:9.1e} {b:9.1e} {c:9.1e} | {d:9.1e} {off:9.1e}");
            if loud == 0.0 { worst[0] = worst[0].max(most(changed.iter().copied())); assert!(most(changed.iter().copied()) < 1e-4, "{what}: {:.1e} V in silence", most(changed.iter().copied())) }
            else { worst[1] = worst[1].max(c / a.max(b)); assert!(c < 1.1 * a.max(b), "{name}, {what}: {c:.1e} for {a:.1e} and {b:.1e}") }
        }
    }
    println!("at most {:.1e} V in silence; bends at most {:.3} times as quick as without a change", worst[0], worst[1]);
}

/// What can't be played is refused, with the part's name, and what sounded goes on to the bit.
#[test]
fn nonsense_is_refused_and_the_sound_goes_on() {
    let (mut board, mut player) = board(false);
    let mut alone = made(&[]);
    let mut i = 0;
    let mut go_on = |player: &mut Player<2>| for _ in 0..4000 {
        if i % 512 == 0 { player.begin() }
        let x = [string(110.0, 0.2, i), string(165.0, 0.1, i)];
        assert_eq!(player.process(x), alone.process(x), "at {i}");
        i += 1;
    };
    go_on(&mut player);
    let refused: Vec<(&str, Change, Why)> = vec![
        ("R99", Change::Out, Why::NoPart),
        ("R1", Change::Be(Kind::Resistor(0.0)), Why::Value),
        ("R1", Change::Be(Kind::Resistor(f64::NAN)), Why::Value),
        ("C1", Change::Be(Kind::Capacitor(-1e-9)), Why::Value),
        ("D1", Change::Be(Kind::read("npn", "silicon").unwrap()), Why::Kind),
        ("U1", Change::Bridged, Why::Bridge),
        ("supply", Change::Out, Why::Supply),
        ("supply", Change::Bridged, Why::Supply),
        ("U1", Change::Move(3, "chip-out".into()), Why::NoSupply),
        ("R1", Change::Move(5, "chip-out".into()), Why::Ends),
        ("R1", Change::Move(1, "".into()), Why::Ends),
        ("R1", Change::Add(Kind::Wire, vec!["coupled".into(), "driven".into()]), Why::Name),
        ("R99", Change::Add(Kind::Wire, vec!["coupled".into(), "driven".into()]), Why::Name),
        ("X1", Change::Add(Kind::Wire, vec!["supply".into(), "ground".into()]), Why::Shorts("supply".into(), "ground".into())),
        ("X1", Change::Add(Kind::Coil(1.0), vec!["supply".into(), "ground".into()]), Why::Shorts("supply".into(), "ground".into())),
        ("X1", Change::Add(Kind::read("diode", "red-LED").unwrap(), vec!["supply".into(), "ground".into()]), Why::Burns(9.0)),
        ("X1", Change::Add(Kind::read("npn", "silicon").unwrap(), vec!["half-supply".into(), "clipped".into(), "ground".into()]), Why::Burns(4.5)),
        // this can be connected, but the solver can't follow it, and takes too long over trying
        ("X1", Change::Add(Kind::read("pnp", "germanium").unwrap(), ["input", "chip-out", "ground"].map(String::from).to_vec()), Why::TooDear(1.0)),
        ("X1", Change::Add(Kind::Supply(5.0), vec!["supply".into(), "ground".into()]), Why::Shorts("supply".into(), "X1".into())),
    ];
    for (part, change, why) in refused {
        let fault = board.change(part, change.clone()).expect_err(&format!("{part} {change:?}"));
        println!("{fault}");
        let same = fault.why == why || matches!((&fault.why, &why), (Why::TooDear(_), Why::TooDear(_)));
        assert!(fault.part == part && same && board.changes().is_empty());
        go_on(&mut player);
    }
}

/// Changes by chance, up to five at once: each is refused by name or plays, and nothing that comes out is no number or louder than its supply allows.
#[test]
fn whatever_is_done_to_it_no_bang_and_no_silence_for_ever() {
    let stock = rat::parts();
    let nets = stock.nets();
    let (mut board, mut player) = board(false);
    let mut noise = Noise::new(77);
    let mut chance = |n: usize| (((0.5 + 0.4999 * noise.next() as f64) * n as f64) as usize).min(n - 1);
    let (mut played, mut refused, mut fell, mut loudest, mut at) = (0, [0usize; 2], 0, 0.0f64, 0usize);
    for round in 0..if cfg!(debug_assertions) { 240 } else { 1000 } {
        if chance(5) == 0 { board.set(vec![]).unwrap(); }
        for _ in 0..1 + chance(2) {
            let p = &stock.parts[2 + chance(stock.parts.len() - 2)];
            let change = match chance(6) {
                0 => Change::Out,
                1 if p.ends.len() == 2 => Change::Bridged,
                2 => Change::Move(chance(p.ends.len()), if chance(4) == 0 { "loose".into() } else { nets[chance(nets.len())].into() }),
                3 | 4 => {
                    let ends = (0..2).map(|_| nets[chance(nets.len())].to_string()).collect();
                    let kind = [Kind::Wire, Kind::Resistor(1e3), Kind::Resistor(100e3), Kind::Capacitor(47e-9), Kind::Capacitor(10e-6), Kind::read("diode", "1N34A").unwrap()][chance(6)];
                    Change::Add(kind, ends)
                }
                _ => match p.kind {
                    Kind::Resistor(x) => Change::Be(Kind::Resistor(x * [0.1, 0.5, 3.0, 20.0][chance(4)])),
                    Kind::Capacitor(x) => Change::Be(Kind::Capacitor(x * [0.1, 0.5, 3.0, 20.0][chance(4)])),
                    Kind::Diode(_) => Change::Be(Kind::Diode(&DIODES[chance(3)])),
                    Kind::Chip(_) => Change::Be(Kind::Chip(&CHIPS[chance(3)])),
                    k => Change::Be(k),
                },
            };
            let name = if matches!(change, Change::Add(..)) { format!("X{round}") } else { p.name.clone() };
            let kept = board.changes().to_vec();
            match board.change(&name, change) {
                Ok(_) => played += 1,
                Err(f) => {
                    refused[matches!(f.why, Why::NoAnswer | Why::Unsteady | Why::TooDear(_)) as usize] += 1;
                    assert!(!f.part.is_empty() && board.changes() == kept);
                }
            }
        }
        for _ in 0..12_000 {
            if at % 512 == 0 { player.begin() }
            let y = player.process([string(110.0, 0.3, at % 200_000), string(147.0, 1.0, at % 150_000)]);
            loudest = loudest.max(most(y));
            assert!(y.iter().all(|y| y.is_finite()));
            at += 1;
        }
        if let Some(f) = board.look(&HALF).fell { fell += 1; println!("fell back: {f}") }
    }
    println!("{played} played, {} refused by looking and {} by trying, {fell} fell back later; at most {loudest:.1} V", refused[0], refused[1]);
    // and it is the pedal again
    board.set(vec![]).unwrap();
    let mut alone = made(&[]);
    let mut off = 0.0f64;
    for i in 0..400_000 {
        if i % 512 == 0 { player.begin() }
        let x = [string(110.0, 0.2, i % 96_000); 2];
        let (a, b) = (player.process(x)[0], alone.process(x)[0]);
        if i > 300_000 { off = off.max((a - b).abs()) }
    }
    println!("afterwards off by {off:.1e} V");
    assert!(played > 100 && loudest < 10.0 && off < 0.05);
}

/// One that fails only after a while, as none did in the trial: the circuit before comes back, and the board says so.
#[test]
fn one_that_fails_later_gives_way_to_the_last_good_one() {
    let (mut board, mut player) = board(false);
    board.change("C8", Change::Be(Kind::Capacitor(10e-9))).unwrap();
    let go_on = |player: &mut Player<2>, from: usize, n: usize| most((from..from + n).map(|i| { if i % 512 == 0 { player.begin() } most(player.process([string(110.0, 0.2, i); 2])) }));
    go_on(&mut player, 0, 40_000);
    board.change("D1", Change::Out).unwrap();
    go_on(&mut player, 40_000, 40_000);
    assert!(board.look(&HALF).fell.is_none() && board.changes().len() == 2);
    // as if it had begun to miss
    player.spoil();
    let loud = go_on(&mut player, 80_000, 20_000);
    let fault = board.look(&HALF).fell.unwrap();
    println!("{fault}; at most {loud:.2} V");
    assert!(fault.part == "D1" && board.changes().len() == 1 && board.changes()[0].0 == "C8" && loud < 5.0 && board.look(&HALF).fell.is_none());
    let mut good = made(board.changes());
    let off = most((0..400_000).map(|i| { if i % 512 == 0 { player.begin() } let x = [string(110.0, 0.2, i); 2]; let y = player.process(x)[0] - good.process(x)[0]; if i < 300_000 { 0.0 } else { y } }));
    assert!(off < 0.02, "{off}");
}

/// A knob goes on turning what is left of its pot, and one that is out or bridged is left alone.
#[test]
fn knobs_turn_what_is_there() {
    let loud = |changes: &[(String, Change)], turned: f64| {
        let (mut board, mut player, _) = Board::<2>::new(rat::parts(), vec![], &[0.15, 1.0], RATE, Some(rat::WRITTEN), false).unwrap();
        board.set(changes.to_vec()).unwrap();
        player.begin();
        player.turn(1, turned);
        let [first] = bench::harmonics(RATE, 3000.0, 0.001, 0.1, |x| player.process([x; 2])[0]);
        first
    };
    let bridged = [does("FILTER", Change::Bridged)];
    let larger = [be("FILTER", "500k")];
    let (open, shut) = (loud(&[], 0.0), loud(&[], 1.0));
    println!("open {open:.4}, shut {shut:.4}, bridged {:.4} {:.4}, five times the pot {:.4}", loud(&bridged, 0.0), loud(&bridged, 1.0), loud(&larger, 1.0));
    assert!(shut < 0.3 * open && (loud(&bridged, 1.0) / open - 1.0).abs() < 1e-3 && loud(&larger, 1.0) < 0.3 * shut);
}

/// As loud as before, if the board is told so: LEDs let a clipped note be more than twice as loud otherwise.
#[test]
fn it_can_stay_as_loud() {
    let loud = |even: bool, changes: Vec<(String, Change)>| {
        let (mut board, mut player) = board(even);
        board.set(changes).unwrap();
        player.begin();
        let y: Vec<f64> = (0..60_000).map(|i| player.process([string(110.0, 0.3, i); 2])[0]).skip(20_000).collect();
        20.0 * (y.iter().map(|y| y * y).sum::<f64>() / y.len() as f64).sqrt().log10()
    };
    let stock = loud(false, vec![]);
    for (what, changes) in [("red LEDs", vec![be("D1", "red-LED"), be("D2", "red-LED")]), ("no diodes", vec![does("D1", Change::Out), does("D2", Change::Out)]), ("germanium", vec![be("D1", "1N34A"), be("D2", "1N34A")])] {
        let (as_it_is, even) = (loud(false, changes.clone()) - stock, loud(true, changes) - stock);
        println!("{what}: {as_it_is:+.1} dB, brought to {even:+.1}");
        assert!(even.abs() < 1.5);
    }
}

/// Parts that the Rat hasn't: a fuzz of one transistor with a coil, whose transistor is exchanged.
#[test]
fn transistors_and_coils_can_be_exchanged_too() {
    let list = List {
        input: "in".into(), output: "out".into(), old: &[],
        parts: vec![
            part("B1", Kind::Supply(9.0), "nine ground"), part("C1", Kind::Capacitor(100e-9), "in base"), part("R1", Kind::Resistor(1e6), "base collector"),
            part("Q1", Kind::read("npn", "silicon").unwrap(), "base collector ground"), part("R2", Kind::Resistor(10e3), "nine collector"),
            part("C2", Kind::Capacitor(100e-9), "collector mid"), part("L1", Kind::Coil(0.5), "mid out"), part("R3", Kind::Resistor(47e3), "out ground"),
        ],
    };
    let (mut board, mut player, _) = Board::<1>::new(list, vec![], &[], RATE, None, false).unwrap();
    let level = |player: &mut Player<1>| { player.begin(); bench::harmonics::<1>(RATE, 440.0, 1e-3, 0.1, |x| player.process([x])[0])[0] * 1e3 };
    let first = level(&mut player);
    let mut gains = vec![first];
    for (part, change) in [("Q1", Change::Be(Kind::read("npn", "silicon-high-gain").unwrap())), ("L1", Change::Bridged), ("L1", Change::Out)] {
        println!("{part} {change:?}: {:?}", board.change(part, change.clone()).unwrap());
        gains.push(level(&mut player));
    }
    println!("{gains:.2?} times");
    assert!(gains[0] > 50.0 && gains[1] > 1.02 * gains[0] && gains[3] < 1e-3 * gains[0]);
}

/// The numbers are those that `scripts/rat_circuit.py changed` prints: the same changes, made by hand in a netlist that shares nothing with ours. Volts of the first harmonic, and the
/// second to the fifth below it, for a tone of so many hertz and volts.
#[test]
fn changed_circuits_are_those_that_ngspice_has() {
    let mut worst = [0.0f64; 2];
    for (what, hz, volts, theirs) in [
        ("D1 = red-LED, D2 = red-LED", 110.0, 0.3, [1.8592, -17.7, -10.2, -18.1, -16.1]),
        ("D1 = red-LED, D2 = red-LED", 1000.0, 0.1, [1.7649, -18.2, -13.0, -22.0, -22.2]),
        ("D1 = 1N34A, D2 = 1N34A", 110.0, 0.3, [0.5067, -18.0, -10.2, -18.4, -16.0]),
        ("D1 = 1N34A, D2 = 1N34A", 1000.0, 0.1, [0.4846, -19.5, -12.9, -23.0, -21.7]),
        ("D1 = red-LED", 110.0, 0.3, [1.2810, -17.8, -10.2, -18.2, -16.0]),
        ("D1 = red-LED", 1000.0, 0.1, [1.2179, -18.8, -12.9, -22.4, -21.7]),
        ("D1 out", 110.0, 0.3, [2.9969, -15.9, -10.5, -16.7, -17.1]),
        ("D1 out", 1000.0, 0.1, [2.8078, -12.6, -14.0, -17.7, -24.9]),
        ("D1 out, D2 out", 110.0, 0.3, [2.9965, -15.9, -10.5, -16.7, -17.1]),
        ("D1 out, D2 out", 1000.0, 0.1, [2.8073, -12.6, -14.0, -17.7, -24.9]),
        ("C8 = 10n", 110.0, 0.3, [0.6750, -18.1, -10.5, -18.9, -17.0]),
        ("C8 = 10n", 1000.0, 0.1, [0.4779, -22.1, -17.3, -28.2, -27.3]),
        ("R5 out", 110.0, 0.3, [0.6781, -19.7, -10.3, -20.5, -16.3]),
        ("R5 out", 1000.0, 0.1, [0.6173, -47.3, -14.0, -54.1, -23.1]),
        ("C3 out", 110.0, 0.3, [0.6789, -18.0, -10.2, -18.3, -16.0]),
        ("C3 out", 1000.0, 0.1, [0.6473, -19.4, -12.8, -22.8, -21.5]),
        ("R8 bridged", 110.0, 0.3, [0.6800, -18.0, -10.2, -18.3, -15.9]),
        ("R8 bridged", 1000.0, 0.1, [0.6540, -19.2, -12.5, -22.4, -21.0]),
        ("U1 = OP07", 110.0, 0.3, [0.6790, -18.0, -10.2, -18.4, -15.9]),
        ("U1 = OP07", 1000.0, 0.1, [0.6478, -19.4, -12.8, -22.7, -21.3]),
        ("J1 = J201", 110.0, 0.3, [0.6124, -17.9, -10.2, -18.2, -16.0]),
        ("J1 = J201", 1000.0, 0.1, [0.5840, -18.4, -12.9, -22.0, -21.6]),
        ("X1 + capacitor 47n clipped ground", 110.0, 0.3, [0.6786, -18.0, -10.2, -18.3, -16.0]),
        ("X1 + capacitor 47n clipped ground", 1000.0, 0.1, [0.6452, -19.2, -13.0, -22.9, -22.1]),
        ("D1.1 > x, X1 + diode 1N914 clipped x", 110.0, 0.3, [1.0104, -17.8, -10.2, -18.2, -16.1]),
        ("D1.1 > x, X1 + diode 1N914 clipped x", 1000.0, 0.1, [0.9621, -18.7, -13.0, -22.3, -21.8]),
    ] {
        let (changes, lost) = read_changes(&what.replace(", ", "\n"), &rat::parts());
        assert!(lost.is_empty());
        let mut it = made(&changes);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 1.0, |x| it.process([x; 2])[0]);
        let db = |x: f64| 20.0 * x.log10();
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        let off = [db(y[0] / theirs[0]).abs(), most(ours.iter().zip(&theirs[1..]).map(|(a, b)| a - b))];
        println!("{what}, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}", y[0]);
        for (w, off) in worst.iter_mut().zip(off) { *w = w.max(off) }
        assert!(off[0] < 0.05 && off[1] < 0.5, "{off:?}");
    }
    println!("at most {:.3} dB off in level and {:.2} in harmonics", worst[0], worst[1]);
}

/// Two resistors and a small capacitor turn the pedal into an oscillator. That is an answer, not a fault: it plays, and the report says so, with its pitch.
#[test]
fn one_that_sings_is_told() {
    let changes = read_changes("C1 out\nR5 out\nR4 bridged\nC5 = 10n\nX1 + resistor 10k chip-out coupled\nX2 + resistor 10k coupled half-supply", &rat::parts()).0;
    let it = made(&changes);
    // the capacitor goes up and down between a quarter and three quarters of what the chip's output swings, through what is left of DISTORTION
    let hz = 1.0 / (2.0 * HALF[0] * 100e3 * 10e-9 * 3f64.ln());
    println!("{:?}, by the usual formula {hz:.0} Hz", it.report);
    assert!((it.report.sings.unwrap() / hz - 1.0).abs() < 0.15);
}

/// Of two changes the one that can't be followed is named, whichever came last.
#[test]
fn the_part_at_fault_is_found() {
    let fault = |text: &str| build::<1>(&rat::parts(), &read_changes(text, &rat::parts()).0, &HALF, RATE, None, FREE).err().unwrap();
    for text in ["X1 + pnp germanium input chip-out ground\nC8 = 10n", "C8 = 10n\nX1 + pnp germanium input chip-out ground", "D1 out\nX1 + pnp germanium input chip-out ground\nR5 out"] {
        assert_eq!(fault(text), Fault { part: "X1".into(), why: Why::Unsteady }, "{text}");
    }
}

fn rms(y: &[f64]) -> f64 {
    let mean = y.iter().sum::<f64>() / y.len() as f64;
    (y.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt()
}
fn rat_with(text: &str) -> Vec<(String, Change)> {
    let (changes, lost) = read_changes(&text.replace(", ", "\n"), &rat::parts());
    assert!(lost.is_empty(), "{lost:?}");
    changes
}

/// One transistor whose bias a pot sets, so that its capacitors rest elsewhere for each turn of it.
pub(super) fn bias() -> List {
    List::read("B + supply 9 nine ground\nC1 + capacitor 1u in base\nBIAS + pot 1M base mid\nR1 + resistor 47k mid collector\nQ1 + npn silicon base collector ground\nR2 + resistor 4.7k nine collector
        R0 + resistor 100k base ground\nC2 + capacitor 10u collector out\nR3 + resistor 100k out ground\nC3 + capacitor 1n out ground", "in", "out").unwrap()
}
/// A knob moves the resting point, and later something else is changed, all in silence. The circuit goes on from where the old one rests with the knob as it is now, and not from where it rested
/// when it was built. So does the last one when it has to come back.
#[test]
fn a_knob_that_moves_the_rest_makes_no_later_change_bang() {
    const RATE: f64 = 48e3;
    let quiet = |player: &mut Player<1>, seconds: f64| most((0..(seconds * RATE) as usize).map(|i| { if i % 64 == 0 { player.begin() } player.process([0.0])[0] }));
    for (from, to) in [(0.05, 1.0), (1.0, 0.05)] {
        let (mut board, mut player, _) = Board::<1>::new(bias(), vec![], &[from], RATE, None, false).unwrap();
        for i in 0..4800 { player.turn(0, from + (to - from) * (i + 1) as f64 / 4800.0); player.process([0.0]); }
        quiet(&mut player, 25.0);
        board.turned(&[to]);
        board.change("C3", Change::Be(Kind::Capacitor(1.1e-9))).unwrap();
        let first = quiet(&mut player, 0.5);
        // and once more, when both have been turned
        player.turn(0, from);
        quiet(&mut player, 25.0);
        player.spoil();
        let back = quiet(&mut player, 0.5);
        assert!(board.look(&[from]).fell.is_some());
        println!("from {from} to {to}: {first:.1e} V when C3 is changed, {back:.1e} when the last circuit comes back");
        assert!(first < 1e-3 && back < 1e-3);
    }
}

/// A capacitor that was out, or next to nothing, takes no volts with it that it can't have had. Noise stops, and at once it is put back: what is heard then is no louder than the end of the
/// noise in the circuit with it or without it.
#[test]
fn a_capacitor_is_put_back_without_a_thump() {
    for (gone, loud) in [("C10 out, D1 out, D2 out", 0.3), ("C10 out, R6 bridged, D1 out, D2 out, C7 bridged", 0.3), ("C10 = 1p", 1.0), ("C7 out, C10 out, R6 bridged", 10.0), ("C5 bridged", 0.3), ("C9 out", 1.0), ("C3 out", 1.0)] {
        let new = |changes| Board::<1>::new(rat::parts(), changes, &[1.0, 0.0], RATE, None, false).unwrap();
        let ((mut board, mut player, _), (_b, mut without, _), (_c, mut with, _)) = (new(rat_with(gone)), new(rat_with(gone)), new(vec![]));
        let mut hiss = Noise::new(2);
        for _ in 0..100_000 {
            let x = [loud * hiss.next() as f64];
            for p in [&mut player, &mut without, &mut with] { p.process(x); }
        }
        board.set(vec![]).unwrap();
        player.begin();
        let mut ends = |p: &mut Player<1>| { let y: Vec<f64> = (0..96_000).map(|_| p.process([0.0])[0]).collect(); [most(y.iter().copied()), most(y[19_200..].iter().copied())] };
        let [y, a, b] = [&mut player, &mut without, &mut with].map(&mut ends);
        println!("{gone}, after {loud} V of noise: {:.3} V at most, {:.3} after 50 ms; without it {a:.3?}, with it {b:.3?}", y[0], y[1]);
        assert!(y[0] < 1.1 * a[0].max(b[0]) + 0.02);
    }
}

/// As loud as the stock circuit with the knobs where they are now, not where they were when the board was made.
#[test]
fn it_stays_as_loud_after_a_knob_was_turned() {
    let (mut board, mut player, _) = Board::<2>::new(rat::parts(), vec![], &[0.0005, 0.15], RATE, Some(rat::WRITTEN), true).unwrap();
    let mut loud = |board: &mut Board<2>, text: &str| {
        board.set(rat_with(text)).unwrap();
        player.begin();
        player.turn(0, 1.0);
        board.turned(&[1.0, 0.15]);
        20.0 * rms(&(0..76_800).map(|i| player.process([string(110.0, 0.1, i); 2])[0]).skip(20_000).collect::<Vec<_>>()).log10()
    };
    let stock = loud(&mut board, "");
    let [again, leds] = ["", "D1 = red-LED, D2 = red-LED"].map(|t| loud(&mut board, t) - stock);
    println!("the stock circuit {stock:.1} dB, built again {again:+.2}, with LEDs {leds:+.2}");
    assert!(stock > -10.0 && again.abs() < 0.01 && leds.abs() < 1.5);
}

/// What takes too long is refused without being told a limit first, before it is tried if its sums alone are too many, and a text can't add parts without end.
#[test]
fn what_would_take_too_long_is_refused() {
    let (mut board, _player) = board(false);
    let chips = "X1 + chip TL071 clipped p p supply, X2 + chip TL071 p q q supply, X3 + chip TL071 q r r supply, X4 + chip TL071 r s s supply, X5 + diode 1N914 s ground, X6 + diode 1N914 r ground, X7 + diode 1N914 q ground";
    let fault = board.set(rat_with(chips)).unwrap_err();
    println!("{fault}");
    assert!(matches!(fault.why, Why::TooDear(x) if x > 1.0 && x < 3.0) && !fault.part.is_empty());
    let chain: String = (0..150).map(|i| format!("X{i} + resistor 10k {} n{i}\n", if i == 0 { "chip-out".into() } else { format!("n{}", i - 1) })).collect();
    let (changes, lost) = read_changes(&chain, &rat::parts());
    assert_eq!((changes.len(), lost.len()), (list::MOST, 150 - list::MOST));
    let start = std::time::Instant::now();
    println!("{} resistors in a chain: {:?} in {:.2} s", changes.len(), board.set(changes).map(|r| r.sums), start.elapsed().as_secs_f64());
    // a way back there always is
    board.dearest(1.0);
    assert!(board.set(vec![]).is_ok());
    let fault = board.change("C8", Change::Be(Kind::Capacitor(1e-8))).unwrap_err();
    println!("with one sum allowed: {fault:?}");
    // some 150 sums before it is tried, and those of written code count for a third
    assert!(matches!(fault.why, Why::TooDear(x) if x > 35.0 && x < 80.0));
}

/// One that the trial allows, and that loud noise then makes too dear, gives way, though not one sample is without an answer.
#[test]
fn one_that_takes_too_long_later_gives_way() {
    for (dearest, gives_way) in [(150.0, true), (450.0, false)] {
        let (mut board, mut player) = board(false);
        board.dearest(dearest);
        let report = board.set(rat_with("C8 = 10n")).unwrap();
        let mut hiss = Noise::new(3);
        for i in 0..60_000 { if i % 512 == 0 { player.begin() } player.process([10.0 * hiss.next() as f64, 10.0 * hiss.next() as f64]); }
        let fault = board.look(&HALF).fell;
        println!("{} sums in the trial, {dearest} allowed: {:?}", report.sums, fault.as_ref().map(|f| f.to_string()));
        assert_eq!(fault.is_some(), gives_way);
    }
}

/// A line that says nothing here goes by itself, and the others stay: names, ends, values, a second part of one name.
#[test]
fn one_line_that_is_lost_takes_no_other_with_it() {
    for bad in ["C99 out", "C99 bridged", "Q7.1 > ground", "D1.9 > ground", "U1 bridged", "C5 = 47", "X1 + resistor 1k coupled", "supply out", "X1 = 5k", "R99 + resistor 1k coupled ground", "C8 = 10n\nX2 + resistor 1k coupled ground\nX2 + resistor 2k coupled ground"] {
        let (good, last) = bad.rsplit_once('\n').unwrap_or(("C8 = 10n", bad));
        let (changes, lost) = read_changes(&format!("breadboard 1\n{good}\n{last}\nD1 out"), &rat::parts());
        assert_eq!((changes.len(), lost), (good.lines().count() + 1, vec![last.to_string()]), "{bad}");
        assert!(rat::parts().wired(&changes).is_ok());
    }
}

/// As values stand on parts and in drawings.
#[test]
fn values_are_read_as_people_write_them() {
    let read = |text| match Kind::read("capacitor", text) { Some(Kind::Capacitor(x)) => Some(x), _ => None };
    for (text, value) in [("4k7", 4.7e3), ("100K", 1e5), ("4.7\u{b5}", 4.7e-6), ("4.7\u{3bc}F", 4.7e-6), ("2n2", 2.2e-9), ("4R7", 4.7), ("470R", 470.0), ("1M5", 1.5e6), ("1e-9", 1e-9), ("47nF", 47e-9), ("10k\u{3a9}", 1e4)] { assert_eq!(read(text), Some(value), "{text}") }
    for text in ["", "k", "4k7k", "4.7k7", "inf", "NaN", "1e999", "nn", "4,7k", "F"] { assert_eq!(read(text), None, "{text}") }
}

/// A part stays the kind that it is: a knob belongs to a pot, and the text keeps only the value.
#[test]
fn no_part_becomes_another_kind() {
    let (mut board, _player) = board(false);
    for (part, kind) in [("FILTER", Kind::Resistor(1e5)), ("R1", Kind::Pot(1e6)), ("R5", Kind::Capacitor(47e-9)), ("D1", Kind::Wire)] {
        assert_eq!(board.change(part, Change::Be(kind)), Err(Fault { part: part.into(), why: Why::Kind }));
    }
}

/// C10 keeps the follower's volts from the output. Bridged, it lets them through: the report has them, and they aren't heard, neither when the change comes nor later.
#[test]
fn steady_volts_are_told_and_held_back() {
    let (mut board, mut player) = board(false);
    let report = board.set(rat_with("C10 bridged")).unwrap();
    let mut go_on = |loud: f64| (0..200_000).map(|i| { if i % 512 == 0 { player.begin() } player.process([string(110.0, loud, i); 2])[0] }).collect::<Vec<f64>>();
    let silence = most(go_on(0.0));
    let note = go_on(0.3);
    let turns = (RATE / 110.0) as usize;
    let mean = most(note[100_000..].chunks_exact(turns).map(|y| y.iter().sum::<f64>() / turns as f64));
    println!("rests at {:.2} V; {silence:.1e} V at most in silence, and {mean:.3} on average in a note of {:.2}", report.rests, rms(&note));
    assert!((report.rests - 1.58).abs() < 0.05 && silence < 1e-4 && mean < 0.05 && board.set(vec![]).unwrap().rests.abs() < 1e-6);
}

/// The host stands still while a slider is dragged, so that many circuits are never taken. When the last one fails, the board still knows what sounded before.
#[test]
fn the_board_remembers_what_sounds() {
    let (mut board, mut player) = board(false);
    let go_on = |player: &mut Player<2>| for i in 0..12_000 { if i % 512 == 0 { player.begin() } player.process([0.0; 2]); };
    board.set(rat_with("D1 = red-LED")).unwrap();
    go_on(&mut player);
    for i in 0..40 { board.set(rat_with(&format!("D1 = red-LED, C8 = {}n", 5 + i))).unwrap(); }
    go_on(&mut player);
    player.spoil();
    go_on(&mut player);
    assert!(board.look(&HALF).fell == Some(Fault { part: "C8".into(), why: Why::Unsteady }) && board.changes() == rat_with("D1 = red-LED"));
}

/// A project's changes are there from the first sample, without a fade, and are the same circuit as one that was built with them. What can't be played is left out, and the rest stays.
#[test]
fn it_can_begin_with_changes() {
    let changes = rat_with("C8 = 10n, X1 + wire - supply ground, D1 = red-LED");
    let (board, mut player, faults) = Board::<2>::new(rat::parts(), changes, &HALF, RATE, Some(rat::WRITTEN), false).unwrap();
    assert!(faults == [Fault { part: "X1".into(), why: Why::Shorts("supply".into(), "ground".into()) }] && board.changes() == rat_with("C8 = 10n, D1 = red-LED"));
    let mut alone = made(board.changes());
    for i in 0..40_000 { let x = [string(110.0, 0.2, i); 2]; assert_eq!(player.process(x), alone.sound(x), "at {i}") }
}

/// Saved projects have these names, so a change here breaks them: a part or net that is called something else from now on needs its old name in `List::old`.
#[test]
fn names_are_a_file_format() {
    let stock = rat::parts();
    let names: Vec<&str> = stock.parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names.join(" "), "supply half-supply R17 C1 R1 R2 C2 U1 DISTORTION C3 R4 C5 R5 C6 R6 C7 D1 D2 FILTER R8 C8 C9 R9 J1 R10 C10 R11");
    assert_eq!(stock.nets().join(" "), "supply ground half-supply input coupled chip-plus chip-minus chip-out low-foot high-foot driven clipped filter-pot filtered gate source output");
    assert!(names.iter().all(|n| !n.starts_with('X') && is_name(n)) && stock.nets().iter().all(|n| is_name(n)));
    let renamed = List { old: &[("CLIP", "D1"), ("tone", "filtered")], ..stock };
    let (changes, lost) = read_changes("breadboard 1\nCLIP = red-LED\nCLIP.1 > tone\nX1 + resistor 1k tone ground", &renamed);
    assert_eq!((write_changes(&changes).as_str(), lost), ("breadboard 1\nD1 = red-LED\nD1.1 > filtered\nX1 + resistor 1k filtered ground\n", vec![]));
    assert_eq!(write_changes(&[]), "");
}

/// Two resistors and a capacitor make it swing, from once in a quarter of a second to faster than anybody hears. The report says how fast.
#[test]
fn slow_songs_are_told_too() {
    for (farads, hz) in [("10u", 4.1), ("500n", 82.0), ("160n", 242.0), ("10n", 3360.0)] {
        let it = made(&rat_with(&format!("C1 out, R5 out, R4 bridged, C5 = {farads}, X1 + resistor 10k chip-out coupled, X2 + resistor 10k coupled half-supply")));
        println!("{farads}: {:?}", it.report.sings);
        assert!((it.report.sings.unwrap() / hz - 1.0).abs() < 0.1);
    }
}

/// What a change adds to a note: what is heard less a perfect fade between the two circuits as each is by itself, below 60 Hz, where a thump is and `bend` sees little. And nothing is louder
/// than both. One diode taken out of a loud note is another matter: C7 has to charge until both ways conduct alike again, which thumps in a real pedal too.
#[test]
fn a_change_adds_no_thump() {
    const AT: usize = 57_600;
    let mut worst = [0.0f64; 2];
    for (loud, distortion) in [(0.02, 0.01), (0.5, 1.0)] {
        for text in ["C8 = 10n", "J1 = J201", "D1 out", "C5 bridged", "C7 bridged", "C10 bridged", "R1 out", "C5 = 100u", "C10 = 100u", "R10 = 1k", "C7 = 1n", "C7 out", "R9 out"] {
            for back in [false, true] {
                let (first, then) = if back { (rat_with(text), vec![]) } else { (vec![], rat_with(text)) };
                let new = |c: &[(String, Change)]| Board::<1>::new(rat::parts(), c.to_vec(), &[distortion, 0.15], RATE, None, false).unwrap();
                let ((mut board, mut player, _), (_a, mut before, _), (_b, mut after, _)) = (new(&first), new(&first), new(&then));
                let (mut low, mut z, mut note, mut peak) = (0.0f64, [0.0f64; 2], 0.0f64, 0.0f64);
                for i in 0..AT + 48_000 {
                    if i == AT { board.set(then.clone()).unwrap(); player.begin() }
                    let x = [string(82.4, loud, i)];
                    let [p, q, y] = [&mut before, &mut after, &mut player].map(|c| c.process(x)[0]);
                    if i < AT { continue }
                    let far = ((i + 1 - AT).saturating_sub(1920) as f64 / 7680.0).min(1.0);
                    let share = 0.5 - 0.5 * (std::f64::consts::PI * far).cos();
                    z[0] += TAU * 60.0 / RATE * (y - share * q - (1.0 - share) * p - z[0]);
                    z[1] += TAU * 60.0 / RATE * (z[0] - z[1]);
                    (low, note, peak) = (low.max(z[1].abs()), note.max(p.abs()).max(q.abs()), peak.max(y.abs()));
                }
                println!("{loud} V, {text}{}: {low:.4} V added below 60 Hz, {peak:.3} V at most, {note:.3} without a change", if back { " put back" } else { "" });
                if text == "D1 out" && loud > 0.1 { assert!(low < 1.5 && peak < 4.5) } else { worst = [worst[0].max(low / note), worst[1].max(peak / note)] }
            }
        }
    }
    println!("at most {:.3} of the note, and {:.3} times as loud", worst[0], worst[1]);
    assert!(worst[0] < 0.25 && worst[1] < 1.1);
}

/// Silence or noise of so many volts for so many seconds, with what the board hears of it.
fn hear(board: &mut Board<2>, player: &mut Player<2>, loud: f64, seconds: f64) -> Vec<Fault> {
    let (mut hiss, mut told) = (Noise::new(8), vec![]);
    for i in 0..(seconds * RATE) as usize {
        // a block of 1024 samples
        if i % 8192 == 0 { player.begin(); told.extend(board.look(&HALF).fell) }
        player.process([loud * hiss.next() as f64, loud * hiss.next() as f64]);
    }
    player.begin();
    told.extend(board.look(&HALF).fell);
    told
}
/// The trial lets this one through, and noise at full scale in both channels then makes it too dear. However it came to sound, the stock circuit comes back: after one more change in silence, built
/// twice, or opened as a project. A part of it is named, and not the one that only came later.
#[test]
fn what_is_too_dear_never_stays() {
    let dear = "X1 + npn silicon-high-gain low-foot chip-minus gate, X2 + n-channel 2N3819 clipped clipped ground, C1 = 66n";
    let then = format!("{dear}, C8 = 10n");
    for (what, project, sets) in [("one change", "", vec![dear]), ("another one after it", "", vec![dear, &then]), ("built twice", "", vec![dear, dear]), ("a project", dear, vec![]), ("a project and a change", dear, vec![&then])] {
        let (mut board, mut player, faults) = Board::<2>::new(rat::parts(), rat_with(project), &HALF, RATE, Some(rat::WRITTEN), false).unwrap();
        assert!(faults.is_empty());
        for changes in sets { board.set(rat_with(changes)).unwrap(); assert!(hear(&mut board, &mut player, 0.0, 0.1).is_empty()) }
        let told = hear(&mut board, &mut player, 1.0, 0.3);
        println!("{what}: {told:?}");
        assert!(!told.is_empty() && told.iter().all(|f| matches!(f.why, Why::TooDear(_)) && ["X1", "X2"].contains(&f.part.as_str())) && board.changes().is_empty(), "{what}");
        assert!(hear(&mut board, &mut player, 1.0, 0.1).is_empty());
        // and it goes on from there
        board.set(rat_with("C8 = 10n")).unwrap();
        assert!(hear(&mut board, &mut player, 1.0, 0.1).is_empty() && board.changes().len() == 1);
    }
}
/// One that stood up to loud sound is what comes back, not the later ones that nobody has played loudly, nor a copy of the one that fails; and the stock circuit after it.
#[test]
fn the_one_that_proved_itself_comes_back() {
    let (mut board, mut player) = board(false);
    board.set(rat_with("C8 = 10n")).unwrap();
    hear(&mut board, &mut player, 1.0, 0.4);
    for text in ["C8 = 10n, D1 = red-LED", "C8 = 10n, D1 = red-LED, R8 = 1k", "C8 = 10n, D1 = red-LED, R8 = 1k"] { board.set(rat_with(text)).unwrap(); hear(&mut board, &mut player, 0.0, 0.1); }
    player.spoil();
    let told = hear(&mut board, &mut player, 0.0, 0.1);
    println!("{told:?}");
    assert!(told.len() == 1 && ["D1", "R8"].contains(&told[0].part.as_str()) && board.changes() == rat_with("C8 = 10n"));
    player.spoil();
    assert!(hear(&mut board, &mut player, 0.0, 0.1) == [Fault { part: "C8".into(), why: Why::Unsteady }] && board.changes().is_empty());
    // the stock circuit stays whatever happens
    player.spoil();
    assert!(hear(&mut board, &mut player, 0.0, 0.1).is_empty());
    let mut alone = made(&[]);
    let off = most((0..800_000).map(|i| { let x = [string(110.0, 0.2, i); 2]; let y = player.process(x)[0] - alone.process(x)[0]; if i < 700_000 { 0.0 } else { y } }));
    assert!(off < 1e-6, "{off}");
}

/// A line that can't be played takes no other with it when a project opens, wherever it stands and whichever part it harms.
#[test]
fn a_project_loses_only_the_line_at_fault() {
    let good = "C8 = 10n, D1 = red-LED, X9 + capacitor 1n output ground";
    for (bad, part) in [("X1 + wire - clipped supply", "X1"), ("supply.1 > loose", "supply"), ("X1 + coil 1 half-supply ground", "X1"), ("half-supply.1 > ground", "half-supply"), ("supply = 0", "supply"), ("X1 + pnp germanium input chip-out ground", "X1"), ("J1.1 > supply, X1 + wire - source ground", "X1")] {
        for text in [format!("{good}, {bad}"), format!("{bad}, {good}")] {
            let (board, _player, faults) = Board::<2>::new(rat::parts(), rat_with(&text), &HALF, RATE, Some(rat::WRITTEN), false).unwrap();
            println!("{bad}: {}", faults.iter().map(|f| f.to_string()).collect::<Vec<_>>().join("; "));
            assert!(faults.len() == 1 && faults[0].part == part && rat_with(good).iter().all(|c| board.changes().contains(c)), "{text}: {faults:?}");
        }
    }
    // and two of them
    let (board, _player, faults) = Board::<2>::new(rat::parts(), rat_with(&format!("X1 + wire - clipped supply, {good}, supply.1 > loose")), &HALF, RATE, Some(rat::WRITTEN), false).unwrap();
    println!("{faults:?}");
    assert!(faults.len() == 2 && board.changes() == rat_with(good));
}

/// Whatever a text says, it is read and opened at once. `supply = 0` is found out only by trying.
#[test]
fn any_text_opens_soon() {
    // this thread's own time, which a busy Mac doesn't stretch much
    let clock = || {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }, 0);
        t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9
    };
    let many = |n: usize, line: &dyn Fn(usize) -> String| (0..n).map(line).collect::<String>();
    let after = |i: usize, first: &str| if i == 0 { first.to_string() } else { format!("n{}", i - 1) };
    let mut slowest = 0.0f64;
    for (what, text) in [
        ("good lines", many(16_000, &|i| format!("C8 = {}n\n", 1 + i % 90))), ("lines that say nothing", "rubbish\n".repeat(100_000)), ("one line", "x".repeat(3_000_000)),
        ("chips", many(60, &|i| format!("X{i} + chip TL071 driven n{i} n{i} supply\n"))), ("transistors", many(60, &|i| format!("X{i} + npn silicon n{i} supply n{}\n", i + 1))),
        ("diodes", many(60, &|i| format!("X{i} + diode 1N914 output {}\n", after(i, "ground")))), ("coils", many(60, &|i| format!("X{i} + coil 1m {} n{i}\n", after(i, "chip-out")))),
        ("capacitors", many(60, &|i| format!("X{i} + capacitor 10n {} n{i}\n", after(i, "chip-out")))), ("rings", many(30, &|i| format!("X{i} + coil 1u r{i} ground\nX{i}c + capacitor 1p r{i} chip-out\n"))),
        ("moves", many(300, &|i| format!("R{}.{} > n{i}\n", [1, 2, 4, 5, 6, 8][i % 6], 1 + i % 2))),
    ] { for text in [text.clone(), format!("{text}supply = 0"), format!("supply = 0\n{text}")] {
        let start = clock();
        let (changes, lost) = read_changes(&text, &rat::parts());
        assert!(changes.len() <= list::LINES && lost.len() <= list::LINES + 1);
        let all = changes.len();
        let (board, _player, faults) = Board::<2>::new(rat::parts(), changes, &HALF, RATE, Some(rat::WRITTEN), false).unwrap();
        let took = clock() - start;
        println!("{what}: {all} read, {} play, {} told, {took:.2} s", board.changes().len(), faults.len());
        assert!(all == board.changes().len() || !faults.is_empty());
        slowest = slowest.max(took);
    } }
    println!("at most {slowest:.2} s");
    assert!(slowest < 1.5);
}

/// A text from a later version says so, and what can be read of it is read.
#[test]
fn another_version_is_told() {
    for (text, lost) in [("breadboard 1\nC8 out", vec![]), ("\u{feff}breadboard 1\nC8 out", vec![]), ("C8 out", vec![]), ("breadboard 2\nC8 out\nC9 melted", vec!["breadboard 2", "C9 melted"]), ("breadboard\nC8 out", vec!["breadboard"])] {
        assert_eq!(read_changes(text, &rat::parts()), (rat_with("C8 out"), lost.into_iter().map(String::from).collect()), "{text}");
    }
}

/// When a knob that moves the balance has come to rest, the board works out where the circuits rest now. Then a reset by the host leaves silence, and so does a circuit that comes back.
#[test]
fn it_begins_where_it_rests_now() {
    const RATE: f64 = 48e3;
    for (from, to) in [(0.05, 1.0), (1.0, 0.05)] { for told in [false, true] { for fails in [false, true] {
        let (mut board, mut player, _) = Board::<1>::new(bias(), read_changes("R1 = 100k", &bias()).0, &[from], RATE, None, false).unwrap();
        let quiet = |player: &mut Player<1>, seconds: f64| most((0..(seconds * RATE) as usize).map(|i| { if i % 64 == 0 { player.begin() } player.process([0.0])[0] }));
        quiet(&mut player, 0.1);
        for i in 0..4800 { player.turn(0, from + (to - from) * (i + 1) as f64 / 4800.0); player.process([0.0]); }
        quiet(&mut player, 25.0);
        // it takes them when they have stood still
        if told { assert!(!board.look(&[to]).moved && board.look(&[to]).moved && !board.look(&[to]).moved) }
        quiet(&mut player, 0.1);
        if fails { player.spoil() } else { player.clear() }
        let loud = quiet(&mut player, 1.0);
        println!("from {from} to {to}, {}: {loud:.1e} V {}", if fails { "the stock circuit comes back" } else { "reset" }, if told { "when it was told" } else { "when it wasn't" });
        assert!(if told { loud < 1e-3 } else { loud > 0.1 });
        assert_eq!(board.look(&[to]).fell.is_some(), fails);
    } } }
}

/// What is held back from the output goes on from where it was when something else is changed, and a larger capacitor keeps its volts.
#[test]
fn what_is_held_back_goes_on() {
    for (before, after) in [("C10 bridged, D1 out", "C10 bridged, D1 out, C8 = 10n"), ("D1 out", "D1 out, C7 = 47u"), ("D1 out, C7 = 47u", "D1 out")] {
        let new = |text: &str| Board::<1>::new(rat::parts(), rat_with(text), &[1.0, 0.15], RATE, None, false).unwrap();
        let ((mut board, mut player, _), (_a, mut old, _), (_b, mut alone, _)) = (new(before), new(before), new(after));
        let (mut low, mut z) = (0.0f64, [0.0f64; 2]);
        for i in 0..288_000 {
            if i == 192_000 { board.set(rat_with(after)).unwrap(); player.begin() }
            let [y, p, q] = [&mut player, &mut old, &mut alone].map(|c| c.process([string(110.0, 0.5, i)])[0]);
            if i < 192_000 { continue }
            let far = ((i + 1 - 192_000usize).saturating_sub(1920) as f64 / 7680.0).min(1.0);
            let share = 0.5 - 0.5 * (std::f64::consts::PI * far).cos();
            z[0] += TAU * 60.0 / RATE * (y - share * q - (1.0 - share) * p - z[0]);
            z[1] += TAU * 60.0 / RATE * (z[0] - z[1]);
            low = low.max(z[1].abs());
        }
        println!("{before} to {after}: {low:.3} V added below 60 Hz");
        assert!(low < 0.06);
    }
}

/// A host may reset before the next block, or turn a knob while nothing plays. Where the circuit rests with the knobs as they are is where it begins all the same.
#[test]
fn a_reset_finds_the_knobs_where_they_are() {
    const RATE: f64 = 48e3;
    let whistle = read_changes("X1 + resistor 100k chip-minus ground
D1 out
D2 out", &rat::parts()).0;
    for (list, changes, turns) in [(rat::parts(), whistle, vec![0.05, 0.15]), (bias(), read_changes("R1 = 100k", &bias()).0, vec![0.05]), (bias(), vec![], vec![0.05])] {
        let to: Vec<f64> = [1.0].into_iter().chain(turns[1..].iter().copied()).collect();
        for plays in [true, false] {
            let (mut board, mut player, _) = Board::<1>::new(list.clone(), changes.clone(), &turns, RATE, None, false).unwrap();
            let quiet = |player: &mut Player<1>, seconds: f64| most((0..(seconds * RATE) as usize).map(|i| { if i % 64 == 0 { player.begin(); player.turn(0, 1.0) } player.process([0.0])[0] }));
            // it turns while it plays, or the player hears of it only with the first block after the reset
            if plays { quiet(&mut player, 25.0); }
            for _ in 0..2 { board.look(&to); }
            player.renew();
            let loud = quiet(&mut player, 1.0);
            println!("{} changes, {}: {loud:.1e} V", changes.len(), if plays { "turned while it plays" } else { "turned while nothing plays" });
            assert!(loud < 1e-3);
        }
    }
}
/// Only then does a plug-in with the stock circuit need somebody who looks after it.
#[test]
fn it_is_known_whether_a_knob_moves_the_balance() {
    for (list, turns, sways) in [(rat::parts(), &HALF[..], false), (bias(), &[0.05], true)] { assert_eq!(Board::<1>::new(list, vec![], turns, 48e3, None, false).unwrap().0.sways(), sways) }
}
/// After a host's reset it sounds as one that was just opened with the project, from the first sample: with a circuit that nobody has taken yet, in the middle of a fade, and after a fall back.
#[test]
fn a_reset_begins_with_what_the_project_has() {
    let go_on = |player: &mut Player<2>, n: usize| for i in 0..n { if i % 512 == 0 { player.begin() } player.process([string(110.0, 0.2, i); 2]); };
    for what in ["it waits", "in a fade", "on the way back", "it fell back", "both fell back"] {
        let (mut board, mut player) = board(false);
        board.set(rat_with("C8 = 10n")).unwrap();
        go_on(&mut player, 40_000);
        board.set(rat_with("C8 = 33n, D1 = red-LED")).unwrap();
        match what {
            "it waits" => {}
            "in a fade" => go_on(&mut player, 4000),
            _ => {
                go_on(&mut player, 40_000);
                player.spoil();
                go_on(&mut player, if what == "on the way back" { 4300 } else { 40_000 });
                if what == "both fell back" { player.spoil(); go_on(&mut player, 40_000); assert!(board.look(&HALF).fell.is_some() && board.changes().is_empty()) }
                // whether the board has heard of it or not
                if what == "it fell back" { assert!(board.look(&HALF).fell.is_some() && board.changes() == rat_with("C8 = 10n")) }
            }
        }
        for again in 0..2 {
            player.renew();
            let mut alone = made(&rat_with("C8 = 33n, D1 = red-LED"));
            for i in 0..40_000 { if i % 512 == 0 { player.begin() } let x = [string(110.0, 0.2, i); 2]; assert_eq!(player.process(x), alone.sound(x), "{what}, {again}, at {i}") }
            assert!(board.look(&HALF).fell.is_none() && board.changes() == rat_with("C8 = 33n, D1 = red-LED"), "{what}");
        }
        // what was good before is still what comes back
        player.spoil();
        go_on(&mut player, 40_000);
        assert!(board.look(&HALF).fell.is_some() && board.changes() == rat_with("C8 = 10n"), "{what}: {:?}", board.changes());
    }
}
/// After a reset the knobs go to where they are in 0.2 s. One that is turned meanwhile doesn't jump there, and a new circuit waits for the end of it; before the first sound it needn't.
#[test]
fn while_the_knobs_are_on_their_way_nothing_cuts_it_short() {
    const RATE: f64 = 48e3;
    let begun = || { let (board, mut player, _) = Board::<1>::new(bias(), vec![], &[0.05], RATE, None, false).unwrap(); player.clear(); player.turn(0, 1.0); (board, player) };
    let way = (0.2 * RATE) as usize;
    let ((_one, mut still), (mut board, mut player)) = (begun(), begun());
    let mut now: *const _ = player.steps();
    for i in 0..way {
        // for some steps, between the ones at which the knobs go on
        if i % 8 == 3 { player.turn(0, 0.05) }
        if i % 8 == 6 { player.turn(0, 1.0) }
        if i == 100 { board.turned(&[1.0]); board.set(vec![("C3".into(), Change::Be(Kind::Capacitor(1.1e-9)))]).unwrap(); }
        player.begin();
        assert_eq!(player.process([0.0]), still.process([0.0]), "at {i}");
        assert!(std::ptr::eq(now, player.steps()), "at {i}");
    }
    for _ in 0..8 { player.process([0.0]); player.begin(); }
    assert!(!std::ptr::eq(now, player.steps()));
    for _ in 0..4800 { player.process([0.0]); }
    player.clear();
    now = player.steps();
    board.set(vec![]).unwrap();
    player.begin();
    assert!(!std::ptr::eq(now, player.steps()));
}
/// A song with a place that is too loud for the circuit, rendered twice: the same both times. Nobody waits for a file, so there it never falls back either.
#[test]
fn a_song_sounds_the_same_twice() {
    let dear = "X1 + npn silicon-high-gain low-foot chip-minus gate, X2 + n-channel 2N3819 clipped clipped ground, C1 = 66n";
    for offline in [false, true] {
        let (mut board, mut player, _) = Board::<2>::new(rat::parts(), rat_with(dear), &HALF, RATE, Some(rat::WRITTEN), false).unwrap();
        player.offline(std::sync::Arc::new(offline.into()));
        let mut render = || {
            player.renew();
            let mut hiss = Noise::new(3);
            (0..160_000).map(|i| { if i % 512 == 0 { player.begin() } player.process(if (40_000..100_000).contains(&i) { [hiss.next() as f64, hiss.next() as f64] } else { [string(110.0, 0.2, i); 2] }) }).collect::<Vec<_>>()
        };
        assert!(render() == render());
        assert_eq!(board.look(&HALF).fell.is_some(), !offline);
    }
}
/// Whoever listens to the player can tell that something is broken, and a reset mends it.
#[test]
fn what_is_no_number_gets_out() {
    let (_board, mut player) = board(false);
    player.broken();
    assert!(player.process([0.1; 2])[0].is_nan());
    player.renew();
    let mut alone = made(&[]);
    for i in 0..4000 { let x = [string(110.0, 0.2, i); 2]; assert_eq!(player.process(x), alone.sound(x)) }
}

/// What circuits/types.txt has of a type is what the plug-in plays, and so what an article draws.
#[test]
fn types_have_the_numbers_that_the_lists_have() {
    let text = include_str!("../../../../circuits/types.txt");
    let mut same = 0;
    for w in text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split_whitespace().collect::<Vec<_>>()).filter(|w| w.len() > 2) {
        let of = |what: &str| w[2..].iter().filter_map(|x| x.split_once('=')).find(|x| x.0 == what).map(|x| x.1.parse::<f64>().unwrap());
        let pairs: Vec<(&str, Option<f64>)> = match Kind::read(w[0], w[1]) {
            Some(Kind::Diode(t)) => vec![("is", Some(t.amperes)), ("slope", Some(t.volts / crate::board::VT))],
            Some(Kind::Npn(t) | Kind::Pnp(t)) => vec![("is", Some(t.amperes)), ("gain", Some(t.gain)), ("reverse", Some(t.reverse))],
            Some(Kind::NChannel(t)) => vec![("amperes", Some(t.amperes)), ("shut", Some(t.shut))],
            Some(Kind::Chip(t)) => vec![
                ("hertz", Some(t.hertz)), ("rising", Some(t.slew[0])), ("falling", Some(t.slew[1])), ("bottom", Some(t.stops[0])), ("top", Some(t.stops[1])), ("output", Some(t.output)), ("most", Some(t.most)),
                ("input", Some(t.input)), ("gain", Some(t.gain)), ("guard", t.guard),
            ],
            _ => continue,
        };
        for (what, is) in pairs { assert!(match (of(what), is) { (Some(a), Some(b)) => (a / b - 1.0).abs() < 1e-12, (a, b) => a == b }, "{} {}: {what} is {:?} in the list and {is:?} here", w[0], w[1], of(what)) }
        same += 1;
    }
    assert!(same >= 3);
}

/// A list with a part that the breadboard hasn't got stops, and says which: nothing plays as another circuit without a word.
#[test]
fn a_list_that_cant_be_played_names_the_part() {
    let of = |line: &str| {
        let text: &'static str = format!("input a IN\noutput b OUT\nsupply supply 9\nR1 resistor 1k a b\n{line}").leak();
        std::panic::catch_unwind(|| List::of(&crate::parts::Parts::read(text), "IN", "OUT")).map_err(|e| *e.downcast::<String>().unwrap())
    };
    assert_eq!(of("TONE pot 100kB a b").unwrap().parts.len(), 3);
    for (line, why) in [
        ("TONE pot 100kB a b ground", "TONE: a pot with 3 ends"), ("TR1 pot 10k a b at 0.5", "TR1: a trimmer"), ("A1 op-amp 1M a b b", "A1: there is no op-amp"),
        ("S1 switch 100 a b c", "S1: there is no switch"), ("D1 diode nothing a b", "D1: there is no diode nothing"),
    ] {
        let said = of(line).unwrap_err();
        assert!(said.starts_with(why), "{line}: {said}");
    }
}
