use super::*;
use synth_dsp::bench::code_is_current;

#[test]
fn the_code_is_that_of_the_circuit() {
    code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/rim/rim_code.rs"), "rim.rs", |sr| rim(sr).0.steps);
}
