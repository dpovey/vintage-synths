//! Made by `the_code_is_that_of_the_circuits` in `tests.rs`: change `oscillator.rs` instead.
use synth_dsp::steps::{Shape, Side, Written};

pub const WRITTEN: Written<1> = Written { mark: 0, order: &[], lists: [|_| (); 4], shape: NONE, play: |s| s.play(NONE, |_| (), |_| (), |_| ()) };
const NONE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 5], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };
