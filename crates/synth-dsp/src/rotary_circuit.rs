//! The cabinet's amplifier, part by part, from Electro Music's drawing of the 122: two halves of a 12AU7 that both ends of the line drive, and two 6550s. Its parts are in
//! `circuits/rotorle63/amplifier.txt`.
//!
//! The drawing's third half of a 12AU7, V1, is left out with its R4: it switches the relay between the motors. R4, 1 MOhm, hangs on the line before R3, where the organ's or a
//! track's volts are given, so it changes nothing there. V1's cathode joins the 6550s', and what the relay draws goes through their R12 too. The drawing doesn't say how much that
//! is, nor at which speed its 25 V there were read. So ours has one rest for both speeds.
use crate::board::Board;
use crate::parts::Parts;
use crate::solver::{In, Out, Which};
use crate::tangent::Tangent;

/// R2, across the line behind both resistors.
pub const VOLUME: f64 = 100e3;

struct Drawn {
    board: Board,
    inputs: [In; 5],
    given: [f64; 5],
    outputs: [Out; 1],
    volume: Which,
    turns: f64,
}
/// The list's parts in the order in which they were typed here before there was a list, and its nets as they were numbered: so the amplifier is the same to the last bit.
fn parts() -> Drawn {
    let list = Parts::read(include_str!("../../../circuits/rotorle63/amplifier.txt"));
    let (mut b, supplies) = (Board::new(&[]), [2, 1, 0].map(|i| list.supplies()[i]));
    let line = ["UP", "DOWN"].map(|end| list.edge(end));
    let inputs = [line[0], line[1], supplies[0].0, supplies[1].0, supplies[2].0].map(|net| In::Volts(b.source(net)));
    for net in ["a", "b", "grid-a", "grid-b", "cathodes", "cathodes-6550"] { b.at(net); }
    let (volume, ohms) = list.track(&mut b, "R2", "A");
    assert!(ohms == VOLUME);
    list.first(&mut b, "R1 R3 C6 C8 C7 R6 R12 C11");
    // the plates' winding is two halves that share their field, which are three coils, one of them of less than nothing. The loudspeakers are a load from plate to plate
    let t = list.take("T2");
    let [_, _, end_a, centre, end_b] = t.ends[..] else { unreachable!("a transformer has five ends") };
    let [star, tap] = ["star", centre].map(|n| b.at(n));
    let sides = [
        (["plate-a", "driven-a", "back-a", end_a, "inner-a"], "R5 V2a R8 C9 R10 V3 C12 R14 C14"),
        (["plate-b", "driven-b", "back-b", end_b, "inner-b"], "R7 V2b R9 C10 R11 V4 C13 R15 C15"),
    ];
    let ends = sides.map(|(nets, names)| {
        let [.., end, inner] = nets.map(|n| b.at(n));
        list.first(&mut b, names);
        b.c.resistor(end, inner, t.of_type("wire"));
        b.c.inductor(inner, star, t.of_type("half") + t.of_type("half") * t.of_type("shared"));
        inner
    });
    b.c.inductor(star, tap, -(t.of_type("half") * t.of_type("shared")));
    list.first(&mut b, "SUPPLY");
    b.c.resistor(ends[0], ends[1], t.of_type("load"));
    let turns = t.of_type("turns");
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, 0.0, supplies[0].1, supplies[1].1, supplies[2].1], outputs: [Out::Volts(ends[1], ends[0])], volume, turns }
}

/// 13 capacitors and coils, ten currents of its valves, and what comes out.
pub type Solved = Tangent<24, 2, 1>;
/// With its volume, and how many of the plates' volts are one of the loudspeakers'.
pub fn amplifier(rate: f64) -> (Solved, Which, f64) {
    let d = parts();
    (Tangent::new(&d.board.c, &d.inputs, &d.given, [0, 1], d.outputs, rate).expect("every node is held"), d.volume, d.turns)
}
/// The same by the solver, to compare with.
#[cfg(test)]
pub fn whole(rate: f64) -> (crate::steps::Steps<1>, Which, f64) {
    let d = parts();
    (crate::steps::Steps::at_rest(None, &d.board.c, &d.inputs, &d.outputs, rate, &d.given).unwrap(), d.volume, d.turns)
}
#[cfg(test)]
pub fn netlist() -> String {
    let d = parts();
    d.board.c.netlist(&d.inputs, &d.outputs, &d.given)
}
