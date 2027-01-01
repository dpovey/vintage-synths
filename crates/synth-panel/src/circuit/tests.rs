use super::*;
use synth_dsp::{breadboard::{DIODES, write_changes}, fx::rat};

fn diode() -> Is { Is::Diode(&DIODES[0]) }

#[test]
fn a_part_in_line_comes_and_goes_with_its_wire() {
    let stock = rat::parts();
    let (name, two) = in_line(&stock, &vec![], &Left::default(), "D1", diode()).unwrap();
    assert_eq!(write_changes(&two), "breadboard 1\nD1.1 > D1-a\nX1 + diode 1N914 clipped D1-a\n");
    assert_eq!(on(&stock, &two, "D1-a"), ["D1", "X1"]);
    let (_, three) = in_line(&stock, &two, &Left::default(), "D1", diode()).unwrap();
    assert_eq!(on(&stock, &three, "D1-b"), ["D1", "X2"], "a third goes between the two");
    assert_eq!(tidy(&stock, three.clone()), three, "nothing of it is left over");
    // either of the two goes: the diode is back at its own wire
    assert_eq!(tidy(&stock, stock.with(&two, &name, Change::Out)), []);
    assert_eq!(tidy(&stock, two.iter().filter(|c| c.0 != "D1").cloned().collect()), []);
}

static RAT: Wiring = Wiring { parts: rat::parts, drawing: &[], knobs: &[], about: &[], ready: &[red("D1 = red-LED\nD2 = red-LED"), red("D1 = red-LED")], places: [(0.0, 0.0); 2], live: rat::live, turns: rat::turns };
const fn red(text: &'static str) -> Ready { Ready { name: "", does: "", why: "", source: "", text } }

#[test]
fn a_ready_change_goes_in_beside_others_and_out_again() {
    let stock = rat::parts();
    let own: Changes = stock.with(&stock.with(&vec![], "R5", Change::Out), "D2", Change::Out);
    let with = RAT.put(0, &stock, &own);
    let has = |now: &Changes| [0, 1].map(|i| RAT.has(i, &stock, now));
    assert_eq!((has(&own), has(&with)), ([false; 2], [true, false]), "the second is only a piece of the first");
    assert_eq!(write_changes(&with), "breadboard 1\nR5 out\nD1 = red-LED\nD2 = red-LED\n");
    assert_eq!(write_changes(&RAT.ready[0].take(&stock, &with)), "breadboard 1\nR5 out\n");
    assert_eq!(has(&stock.with(&with, "D2", Change::Out)), [false, true], "one of its parts is otherwise now");
    // from one to the other, and not both
    let other = RAT.put(1, &stock, &with);
    assert_eq!((write_changes(&other).as_str(), has(&other)), ("breadboard 1\nR5 out\nD1 = red-LED\n", [false, true]));
    assert_eq!(write_changes(&RAT.put(0, &stock, &other)), write_changes(&with));
}

#[test]
fn the_thread_goes_with_the_plug_in() {
    let c = Circuit::new(&RAT);
    let mut sound = (RAT.live)(&c.bench, 48000.0, &[0.5; 3]);
    assert!(c.bench.change("R5", Change::Out, true));
    sound.run(&[0.5; 3], &mut [0.1; 64], &mut [0.1; 64]);
    let bench = Arc::downgrade(&c.bench);
    drop(c);
    assert!(bench.upgrade().is_none(), "its thread still holds the workbench");
}

#[test]
fn a_project_keeps_the_panels_size_while_the_circuit_is_shown() {
    let (c, window, large) = (Circuit::new(&RAT), EguiState::from_size(840, 750), EguiState::from_size(SIZE.0, SIZE.1));
    assert_eq!((c.panel_size(&window), c.waits((560, 500))), ((840, 750), false));
    c.show(&window, (560, 500));
    assert_eq!(c.panel_size(&large), (840, 750));
    // another project comes meanwhile
    assert!(c.waits((700, 625)));
    assert_eq!(c.panel_size(&large), (700, 625));
    c.close(&large, (560, 500));
    assert!(!c.waits((560, 500)));
}
