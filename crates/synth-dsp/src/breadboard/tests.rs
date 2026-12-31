use super::{build::{Built, build}, *};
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
        ("an added diode", vec![does("D1", Change::Move(1, "x".into())), add("X1", "diode", "1N914", "x ground")], false),
        ("a net cut off", vec![does("C7", Change::Move(1, "nowhere".into()))], false),
    ]
}
fn made(changes: &[(String, Change)]) -> Built<2> {
    build(&rat::parts(), changes, &HALF, RATE, Some(rat::WRITTEN), FREE).unwrap_or_else(|f| panic!("{f}"))
}
fn board(even: bool) -> (Board<2>, Player<2>) {
    Board::new(rat::parts(), &HALF, RATE, Some(rat::WRITTEN), even).unwrap()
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
            let (mut board, mut player) = Board::<2>::new(rat::parts(), &turns, RATE, Some(rat::WRITTEN), false).unwrap();
            let changed = heard(hz, loud, |i, x| {
                if i == CHANGE { board.set(changes.clone()).unwrap(); player.begin() }
                player.process(x)[0]
            });
            let (mut old, mut other) = (build::<2>(&rat::parts(), &[], &turns, RATE, Some(rat::WRITTEN), FREE).unwrap(), new());
            let at_once = heard(hz, loud, |i, x| {
                if i < CHANGE { return old.process(x)[0] }
                if i == CHANGE {
                    for (k, (cap, _)) in other.capacitors.clone().into_iter().enumerate() {
                        if let Some(j) = old.capacitors.iter().position(|c| c.0 == cap) { for l in 0..2 { other.steps.charge(k, l, old.steps.charged(j, l)) } }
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
        ("D1", Change::Be(Kind::read("npn", "silicon").unwrap()), Why::Ends),
        ("U1", Change::Bridged, Why::Bridge),
        ("SUPPLY", Change::Out, Why::Supply),
        ("SUPPLY", Change::Bridged, Why::Supply),
        ("U1", Change::Move(3, "out".into()), Why::NoSupply),
        ("R1", Change::Move(5, "out".into()), Why::Ends),
        ("R1", Change::Move(1, "".into()), Why::Ends),
        ("R1", Change::Add(Kind::Wire, vec!["a".into(), "b".into()]), Why::Name),
        ("X1", Change::Add(Kind::Wire, vec!["supply".into(), "ground".into()]), Why::Shorts("supply".into(), "ground".into())),
        ("X1", Change::Add(Kind::Coil(1.0), vec!["supply".into(), "ground".into()]), Why::Shorts("supply".into(), "ground".into())),
        ("X1", Change::Add(Kind::read("diode", "red-LED").unwrap(), vec!["supply".into(), "ground".into()]), Why::Burns(9.0)),
        ("X1", Change::Add(Kind::read("npn", "silicon").unwrap(), vec!["half".into(), "clipped".into(), "ground".into()]), Why::Burns(4.5)),
        // this can be connected, but the solver can't follow it
        ("X1", Change::Add(Kind::read("pnp", "germanium").unwrap(), ["input", "out", "ground"].map(String::from).to_vec()), Why::Unsteady),
        ("X1", Change::Add(Kind::Supply(5.0), vec!["supply".into(), "ground".into()]), Why::Shorts("supply".into(), "X1".into())),
    ];
    for (part, change, why) in refused {
        let fault = board.change(part, change.clone()).expect_err(&format!("{part} {change:?}"));
        println!("{fault}");
        assert!(fault.part == part && fault.why == why && board.changes().is_empty());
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
        if let Some(f) = board.fell_back() { fell += 1; println!("fell back: {f}") }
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
    assert!(board.fell_back().is_none() && board.changes().len() == 2);
    // as if it had begun to miss
    player.spoil();
    let loud = go_on(&mut player, 80_000, 20_000);
    let fault = board.fell_back().unwrap();
    println!("{fault}; at most {loud:.2} V");
    assert!(fault.part == "D1" && board.changes().len() == 1 && board.changes()[0].0 == "C8" && loud < 5.0 && board.fell_back().is_none());
    let mut good = made(board.changes());
    let off = most((0..400_000).map(|i| { if i % 512 == 0 { player.begin() } let x = [string(110.0, 0.2, i); 2]; let y = player.process(x)[0] - good.process(x)[0]; if i < 300_000 { 0.0 } else { y } }));
    assert!(off < 0.02, "{off}");
}

/// A knob goes on turning what is left of its pot, and one that is out or bridged is left alone.
#[test]
fn knobs_turn_what_is_there() {
    let loud = |changes: &[(String, Change)], turned: f64| {
        let (mut board, mut player) = Board::<2>::new(rat::parts(), &[0.15, 1.0], RATE, Some(rat::WRITTEN), false).unwrap();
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
        input: "in".into(), output: "out".into(),
        parts: vec![
            part("B1", Kind::Supply(9.0), "nine ground"), part("C1", Kind::Capacitor(100e-9), "in base"), part("R1", Kind::Resistor(1e6), "base collector"),
            part("Q1", Kind::read("npn", "silicon").unwrap(), "base collector ground"), part("R2", Kind::Resistor(10e3), "nine collector"),
            part("C2", Kind::Capacitor(100e-9), "collector mid"), part("L1", Kind::Coil(0.5), "mid out"), part("R3", Kind::Resistor(47e3), "out ground"),
        ],
    };
    let (mut board, mut player) = Board::<1>::new(list, &[], RATE, None, false).unwrap();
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
    let changes = read_changes("C1 out\nR5 out\nR4 bridged\nC5 = 10n\nX1 + resistor 10k out a\nX2 + resistor 10k a half", &rat::parts()).0;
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
    for text in ["X1 + pnp germanium input out ground\nC8 = 10n", "C8 = 10n\nX1 + pnp germanium input out ground", "D1 out\nX1 + pnp germanium input out ground\nR5 out"] {
        assert_eq!(fault(text), Fault { part: "X1".into(), why: Why::Unsteady }, "{text}");
    }
}
