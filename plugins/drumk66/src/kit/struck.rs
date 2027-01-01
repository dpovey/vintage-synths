//! The voices that ring by themselves when a stroke pulls a charge into a coil: bass drum, conga, the two bongos, claves, rim shot and cow bell.

use super::{code, drawn::*};
use synth_dsp::{board::Board, parts::Parts, solver::In, steps::Written};

/// A voice with the row of the matrix that strikes it. `place`: what it does with parts of its own, and gives what makes amperes of each of its outputs' volts.
fn struck(list: Parts, code: Written<1>, sr: f64, out: &[&'static str], coils: &[(&str, &str)], left_out: &[synth_dsp::parts::LeftOut], ends: impl FnOnce(&Parts, &mut Board)) -> Drawn<0> {
    let list = list.with(listed("trigger"));
    let mut b = list.board();
    let pin = In::Volts(b.source(list.edge("FF")));
    for (name, beside) in coils { coil(&list, &mut b, name, beside, sr) }
    ends(&list, &mut b);
    list.place(&mut b, left_out);
    Drawn::new(b, code, &[(pin, RESTS)], out, [], sr)
}
pub(super) fn bass(sr: f64) -> Drawn<0> {
    struck(listed("bass"), code::bass::WRITTEN, sr, &["through"], &[("LBD1", "CBD3")], &[], |l, b| { sends(l, b, "RBD7", "bass-end") })
}
pub(super) fn conga(sr: f64) -> Drawn<0> {
    struck(listed("conga"), code::conga::WRITTEN, sr, &["through"], &[("LCO1", "CCO4")], &[], |l, b| { sends(l, b, "RCO6", "bus") })
}
pub(super) fn small_bongo(sr: f64) -> Drawn<0> {
    struck(listed("small-bongo"), code::small_bongo::WRITTEN, sr, &["through"], &[("LSB1", "CSB4")], &[], |l, b| { sends(l, b, "RSB4", "bus") })
}
pub(super) fn large_bongo(sr: f64) -> Drawn<0> {
    struck(listed("large-bongo"), code::large_bongo::WRITTEN, sr, &["through"], &[("LLB1", "CLB4")], &[], |l, b| { sends(l, b, "RLB5", "bus") })
}
pub(super) fn claves(sr: f64) -> Drawn<0> {
    struck(listed("claves"), code::claves::WRITTEN, sr, &["through"], &[("LCL1", "CCL4")], &[], |l, b| { sends(l, b, "RCL4", "bus") })
}
pub(super) fn rim(sr: f64) -> Drawn<0> {
    struck(listed("rim"), code::rim::WRITTEN, sr, &["through"], &[("LRS1", "CRS1 CRS2")], &[], |l, b| { sends(l, b, "RRS5", "bus") })
}
pub(super) fn cow_bell(sr: f64) -> Drawn<0> {
    struck(listed("cow-bell"), code::cow_bell::WRITTEN, sr, &["through", "high-through"], &[("LCB1", "CCB4"), ("LCB2", "CCB9")], &[], |l, b| {
        sends(l, b, "RCB6", "bus");
        sends(l, b, "RCB7", "bus");
    })
}

/// One of them, and what turns its volts into the current that it sends to the bus, or the bass drum to BT.
#[derive(Clone)]
pub struct Struck(Drawn<0>, [f64; 2]);
impl Struck {
    pub fn new(circuit: fn(f64) -> Drawn<0>, by: &[f64], sr: f64) -> Self { Self(circuit(sr), std::array::from_fn(|i| by.get(i).map_or(0.0, |ohms| 1.0 / ohms))) }
    /// `pin`: volts of its flip-flop.
    #[inline]
    pub fn next(&mut self, pin: f64) -> f64 {
        if self.1[1] == 0.0 {
            let [y] = self.0.next([pin]);
            return y * self.1[0];
        }
        let [y, z] = self.0.next([pin]);
        y * self.1[0] + z * self.1[1]
    }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.steps.missed }
}
