//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written};

pub const WRITTEN: Written<2> = Written { mark: 0, order: &[], lists: [|_| (); 4], shape: NONE, play: |s| s.play(NONE, |_| (), |_| (), |_| ()) };
const NONE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 5], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };
