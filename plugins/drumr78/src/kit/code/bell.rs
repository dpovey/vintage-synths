//! Made from `../bells.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x14e108f08b25662b,
    order: &[(4, 4), (0, 0), (3, 3), (2, 2), (1, 1)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 100, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 19, divisors: 22, end: 24 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 100] = r.first_chunk_mut().unwrap();
    let x24 = sub(r[17], r[16]);
    let x25 = sub(r[18], r[17]);
    let x53 = mul(r[52], x25);
    let x56 = less(x24, r[55], x25);
    let x58 = mul(r[57], r[47]);
    let x65 = mul(r[64], x56);
    let x71 = mul(r[70], x56);
    r[25] = x25;
    r[53] = x53;
    r[56] = x56;
    r[58] = x58;
    r[65] = x65;
    r[71] = x71;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 100] = r.first_chunk_mut().unwrap();
    let x30 = mul(r[4], r[29]);
    let x34 = mul(r[8], r[33]);
    let x42 = sub(r[41], r[5]);
    let x63 = add(r[62], x42);
    let x27 = add(r[26], r[4]);
    let x36 = add(r[5], r[5]);
    let x43 = add(r[67], x27);
    let x68 = sub(x43, x36);
    let x38 = add(r[37], r[5]);
    let x44 = add(r[5], r[69]);
    let x22 = add(x38, x44);
    let x28 = sub(r[16], r[8]);
    let x39 = add(r[9], r[9]);
    let x46 = add(r[58], r[71]);
    let x59 = add(x28, x39);
    let x72 = sub(x59, x46);
    let x73 = inverse(x22);
    let x74 = mul(x63, x73);
    let x32 = add(r[31], r[5]);
    let x40 = add(r[50], r[60]);
    let x51 = add(x30, x32);
    let x61 = add(x40, x51);
    let x23 = less(x61, x74, x68);
    let x35 = sub(r[48], r[18]);
    let x45 = add(r[9], r[53]);
    let x49 = add(r[65], x34);
    let x54 = sub(x35, x45);
    let x66 = sub(x54, x49);
    let x75 = less(x66, x74, x72);
    let x76 = inverse(x23);
    let x12 = mul(x75, x76);
    let x77 = less(x72, x68, x12);
    let x78 = mul(x77, x73);
    let x13 = sub(x12, x78);
    r[12] = x12;
    r[13] = x13;
    r[22] = x22;
    r[23] = x23;
    r[78] = x78;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 100] = r.first_chunk_mut().unwrap();
    let x80 = less(r[56], r[79], r[12]);
    let x82 = less(x80, r[81], r[78]);
    let x84 = mul(x82, r[83]);
    let x86 = less(r[25], r[85], r[12]);
    let x88 = less(x86, r[87], x84);
    let x90 = mul(x88, r[89]);
    let x91 = sub(r[78], x84);
    let x93 = mul(x91, r[92]);
    let x19 = sub(x93, r[16]);
    let x94 = sub(x84, x90);
    let x96 = mul(x94, r[95]);
    let x20 = sub(x96, r[17]);
    let x97 = sub(x90, r[12]);
    let x99 = mul(x97, r[98]);
    let x21 = sub(x99, r[18]);
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
}

fn moved(_: &mut [[f64; 1]]) {}
