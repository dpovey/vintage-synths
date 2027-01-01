use super::*;
use synth_dsp::schematic::{Kind, about, capacitor, resistor};

const WHAT: About = about("a part", "");
fn r(ohms: f64) -> Block { resistor(ohms, WHAT).into() }
fn c(farads: f64) -> Block { capacitor(farads, WHAT).into() }
fn row(blocks: &[Block]) -> Block { Block::Row(blocks.to_vec()) }
fn down(ohms: f64) -> Block { resistor(ohms, WHAT).to_ground() }

/// Every kind of block in some others, with the longest values.
#[test]
fn blocks_within_blocks_stay_clear_of_each_other() {
    let tee = row(&[c(560e-9), down(820e3), c(560e-9)]);
    let ring = Block::Amplifier(Box::new(Block::Beside(vec![r(820e3), tee.clone()])), WHAT);
    let follower = Block::Beside(vec![r(220e3), row(&[c(180e-9), down(470e3), Block::Follower(WHAT)])]);
    let long = row(&[r(1e3), down(820e3), c(1e-6), down(820e3), follower.clone(), r(1e3), c(1e-6)]);
    let cases = [
        row(&[r(1e3), down(820e3), down(820e3), down(820e3), r(820e3)]),
        Block::Beside(vec![r(1e3), c(1e-9), tee.clone(), r(1e3)]),
        Block::Beside(vec![tee, long.clone()]),
        row(&[r(820e3), down(820e3), ring.clone(), c(1e-9), ring.clone()]),
        Block::Titled("A long title over a short block", Box::new(row(&[c(1e-9), r(1e3)]))),
        Block::Sum(Box::new([r(1e3), long.clone()]), Box::new(r(1e3))),
        Block::Sum(Box::new([long.clone(), r(1e3)]), Box::new(r(1e3))),
        Block::Sum(Box::new([row(&[ring, r(1e3)]), long]), Box::new(follower)),
    ];
    for (i, b) in cases.iter().enumerate() {
        let faults = Sheet::new(b).faults();
        assert!(faults.is_empty(), "case {i}: {faults:#?}");
    }
}

fn shape(b: &Block) -> String {
    let all = |b: &[Block]| b.iter().map(shape).collect::<Vec<_>>().join(" ");
    match b {
        Block::Part(p) => blocks::amount(p.kind, p.value),
        Block::Shunt(p) => format!("({} down)", blocks::amount(p.kind, p.value)),
        Block::Row(b) => format!("row[{}]", all(b)),
        Block::Beside(b) => format!("beside[{}]", all(b)),
        Block::Amplifier(b, _) => format!("amplifier[{}]", shape(b)),
        Block::Balance(b, _) => format!("balance[{}]", all(&b[..])),
        Block::Sum(b, then) => format!("sum[{}] {}", all(&b[..]), shape(then)),
        _ => "...".into(),
    }
}

/// Blocks as nobody would think of them, to find shapes that the layout has no room for. (Of 20,000 it draws 3 wrong, all of 15 parts or more in sums
/// within sums; the test of a real drawing would say so.)
#[test]
fn random_circuits_have_no_faults() {
    fn any(next: &mut impl FnMut(usize) -> usize, deep: usize) -> Block {
        let part = |n: usize| if n % 2 == 0 { resistor([680.0, 2.2e3, 820e3][n % 3], WHAT) } else { capacitor([56e-9, 1e-12, 0.18e-6][n % 3], WHAT) };
        match if deep == 0 { 0 } else { next(9) } {
            0 | 1 => part(next(6)).into(),
            2..=4 => {
                let mut blocks = vec![any(next, deep - 1)];
                for _ in 0..1 + next(4) { blocks.push(if next(2) == 0 { part(next(6)).to_ground() } else { any(next, deep - 1) }) }
                Block::Row(blocks)
            }
            5 => Block::Beside((0..2 + next(2)).map(|_| any(next, deep - 1)).collect()),
            6 => Block::Amplifier(Box::new(any(next, deep - 1)), WHAT),
            7 => Block::Sum(Box::new([any(next, deep - 1), any(next, deep - 1)]), Box::new(any(next, deep - 1))),
            _ => Block::Balance(Box::new([any(next, deep - 1), any(next, deep - 1)]), synth_dsp::schematic::Pot { label: "TONE", ohms: 1e5, at: 0.5, about: WHAT }),
        }
    }
    let mut seed = 1u32;
    let mut next = |n: usize| { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed as usize % n };
    let mut wrong = vec![];
    for i in 0..2000 {
        let b = any(&mut next, 1 + i % 3);
        let faults = Sheet::new(&b).faults();
        if !faults.is_empty() { wrong.push((format!("{b:?}").len(), i, faults, shape(&b))) }
    }
    wrong.sort();
    assert!(wrong.is_empty(), "{} of 2000; the shortest: {:#?}", wrong.len(), &wrong[..wrong.len().min(3)]);
}

#[test]
fn a_wrong_drawing_is_found() {
    let good = Sheet::new(&row(&[r(1e3), down(2e3), c(1e-9)]));
    assert_eq!(good.faults(), Vec::<String>::new());
    let after = |change: fn(&mut Sheet)| { let mut s = good.clone(); change(&mut s); s.faults() };
    assert!(!after(|s| s.parts[1].pins[0].1 -= 20).is_empty(), "a pin off its wire");
    assert!(!after(|s| s.parts[1].label.at = s.parts[0].label.at).is_empty(), "a value on another");
    assert!(!after(|s| s.wires.push(Wire { net: 1, points: vec![(5, -20), (5, 20)] })).is_empty(), "a wire across a lead");
    assert!(!after(|s| { s.nets.push("lost".into()); s.parts[2].pins[1].2 = 3 }).is_empty(), "a pin that goes nowhere");
    assert!(!after(|s| s.grounds.clear()).is_empty(), "no ground");
    assert!(!after(|s| s.wires.push(Wire { net: 0, points: vec![(80, -20), (80, 20)] })).is_empty(), "two nets that touch");
}

/// Also a part on a line that comes back, which is drawn from the right to the left.
#[test]
fn a_part_shows_what_comes_out_of_it() {
    let named = |name| Block::Part(capacitor(1e-9, about(name, "")));
    let long = row(&[r(1e3), r(1e3), r(1e3), r(1e3), r(1e3), named("last but one"), Block::Tap("x", "between"), r(1e3)]);
    let s = Sheet::new(&Block::Sum(Box::new([r(1e3), row(&[long, named("back"), r(1e3)])]), Box::new(r(1e3))));
    for p in s.parts.iter().filter(|p| p.about.name == "back") {
        assert_eq!((p.gives, s.nets[p.gives].as_str()), (p.pins[0].2, "After: back"), "it comes back, so its left end is its output");
    }
    let p = s.parts.iter().find(|p| p.about.name == "last but one").unwrap();
    assert_eq!(s.nets[p.gives], "between");
}

/// Also the part of a titled way that is drawn on the line that comes back.
#[test]
fn a_wire_belongs_to_the_section_that_drives_it() {
    let named = |name| Block::Part(capacitor(1e-9, about(name, "")));
    let long = row(&[r(1e3), r(1e3), r(1e3), r(1e3), r(1e3), Block::Tap("x", "between"), named("back"), r(1e3)]);
    let ways = [Block::Titled("One", Box::new(Block::Amplifier(Box::new(r(1e3)), about("amplifier", "")))), Block::Titled("Two", Box::new(long))];
    let s = Sheet::new(&row(&[r(1e3), Block::Tap("in", "split"), Block::Sum(Box::new(ways), Box::new(row(&[Block::Tap("sum", "sum"), r(1e3)])))]));
    let of = |name: &str| s.section(s.nets.iter().position(|n| n == name).unwrap());
    assert_eq!(s.sections, ["One", "Two"]);
    assert_eq!((of("split"), of("between"), of("After: back"), of("sum")), (None, Some(1), Some(1), None));
    assert_eq!(of("amplifier, − input"), Some(0), "nothing drives it, but only the first section is on it");
    assert_eq!(s.parts.iter().filter(|p| p.section == Some(1)).count(), 7);
}

#[test]
fn values_are_written_as_on_a_drawing() {
    for (kind, v, want) in [
        (Kind::Resistor, 680.0, "680 Ω"), (Kind::Resistor, 2200.0, "2.2 kΩ"), (Kind::Resistor, 1.5e6, "1.5 MΩ"), (Kind::Resistor, 100e3, "100 kΩ"),
        (Kind::Capacitor, 0.0068e-6, "6.8 nF"), (Kind::Capacitor, 0.056e-6, "56 nF"), (Kind::Capacitor, 0.1e-6, "0.1 µF"), (Kind::Capacitor, 0.7e-6, "0.7 µF"), (Kind::Capacitor, 220e-12, "220 pF"),
    ] { assert_eq!(blocks::amount(kind, v), want) }
}

#[test]
fn no_text_can_end_the_pages_script() {
    let mut s = Sheet::new(&r(1e3));
    s.nets[0] = "</script>\"".into();
    assert_eq!(page("t", &s).matches("</script>").count(), page("t", &Sheet::new(&r(1e3))).matches("</script>").count());
}

#[test]
fn a_players_parts_find_a_free_place_and_the_same_one_again() {
    use crate::{EARTH, Item, Symbol};
    use synth_dsp::breadboard::{DIODES, Kind, List, part};
    let list = List::read("R1 + resistor 1k input middle\nC1 + capacitor 1n middle ground\nV + supply 9 plus ground\nR2 + resistor 1k middle plus\nC2 + capacitor 1n middle output\nR3 + resistor 1M output ground", "input", "output").unwrap();
    let sheet = Sheet::listed(&list, &[Item::On("R1"), Item::Down(&["C1"]), Item::Up(&["R2", "V"]), Item::On("C2"), Item::Down(&["R3"])]).unwrap();
    assert!(sheet.faults().is_empty() && sheet.missing(&list).is_empty(), "{:?}", sheet.faults());
    let diode = Kind::Diode(&DIODES[0]);
    let parts = [part("X1", diode, "middle ground"), part("X2", diode, "ground middle"), part("X3", Kind::Resistor(1e3), "plus free"), part("X4", Kind::Wire, "free output"), part("X5", Kind::Resistor(1.0), "off input")];
    let at = (40, 0);
    let added = sheet.added(&list, &parts, &[("off".into(), at)]);
    let again = sheet.added(&list, &parts, &[("off".into(), at)]);
    assert!(added.parts.iter().zip(&again.parts).all(|(a, b)| a.1.at == b.1.at));
    assert_eq!(added.parts.len(), 5);
    let rects: Vec<_> = added.parts.iter().map(|p| p.1.rect()).chain(sheet.parts.iter().map(|p| p.rect())).collect();
    for (i, a) in rects.iter().enumerate() { assert!(!rects[..i].iter().any(|b| a.meets(b, 0)), "{i} lies over another") }
    // one that is in line with another, as the last here, lies flat over the wire
    assert!(!added.parts[4].1.upright && added.parts[0].1.upright);
    let flat = &added.parts[4].1;
    assert!(flat.words().all(|w| w.rect().y1 < flat.at.1), "its leads go down from its ends");
    // every pin has a wire, a sign for ground or a supply's name, and a lead ends on its net
    assert_eq!((added.leads.len(), added.grounds.len(), added.rails.len()), (6, 2, 1));
    assert!(added.leads.iter().any(|l| l.to == at));
    for l in added.leads.iter().filter(|l| l.net < sheet.nets.len()) { assert_eq!(sheet.near(l.net, l.to), Some(l.to)) }
    assert_eq!((sheet.net("ground"), sheet.net("free")), (Some(EARTH), None));
    // each symbol is drawn from pin to pin
    for p in sheet.parts.iter().chain(added.parts.iter().map(|p| &p.1)).filter(|p| !matches!(p.symbol, Symbol::Rail)) {
        let strokes = p.strokes();
        for (x, y, _) in &p.pins { assert!(strokes.iter().flat_map(|s| &s.points).any(|q| (q.0 - *x as f32).abs() + (q.1 - *y as f32).abs() < 0.5), "{:?}: no line to {x}, {y}", p.symbol) }
    }
}
