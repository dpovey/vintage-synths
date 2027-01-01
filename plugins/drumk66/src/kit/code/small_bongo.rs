//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xa5ab6b5a8e999b5a,
    order: &[(2, 2), (4, 4), (3, 3), (1, 1), (0, 0), (7, 7), (8, 8), (6, 5), (5, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 114, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 23, divisors: 30, end: 33 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 114] = r.first_chunk_mut().unwrap();
    let x33 = add(r[18], r[19]);
    let x34 = sub(r[20], r[19]);
    let x35 = add(x34, r[21]);
    let x48 = more(x35, r[47], r[21]);
    let x50 = less(x48, r[49], r[16]);
    let x53 = mul(r[52], x50);
    let x56 = mul(r[55], r[46]);
    r[33] = x33;
    r[50] = x50;
    r[53] = x53;
    r[56] = x56;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 114] = r.first_chunk_mut().unwrap();
    let x31 = add(r[43], r[5]);
    let x37 = add(r[36], r[4]);
    let x30 = add(r[51], x37);
    let x40 = sub(r[33], r[8]);
    let x54 = sub(x40, r[53]);
    let x45 = sub(r[9], r[22]);
    let x57 = sub(x45, r[56]);
    let x58 = inverse(x30);
    let x59 = mul(r[4], x58);
    let x39 = add(r[38], r[4]);
    let x60 = less(x39, x59, r[4]);
    let x61 = more(r[8], x59, x54);
    let x62 = inverse(x31);
    let x63 = mul(r[5], x62);
    let x42 = add(r[41], r[5]);
    let x64 = less(x42, x63, r[5]);
    let x67 = mul(x64, r[66]);
    let x32 = less(r[68], x67, x60);
    let x44 = sub(r[17], r[9]);
    let x65 = more(x44, x63, x57);
    let x69 = less(x65, x67, x61);
    let x70 = inverse(x32);
    let x71 = mul(x69, x70);
    let x72 = less(x61, x60, x71);
    let x74 = mul(x72, r[73]);
    let x75 = more(x57, r[5], x74);
    let x76 = mul(x75, x62);
    let x77 = more(x54, r[4], x71);
    let x78 = mul(x77, x58);
    let x12 = sub(x78, x71);
    let x13 = sub(x74, x76);
    r[12] = x12;
    r[13] = x13;
    r[30] = x30;
    r[31] = x31;
    r[32] = x32;
    r[74] = x74;
    r[76] = x76;
    r[78] = x78;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 114] = r.first_chunk_mut().unwrap();
    let x80 = less(r[50], r[79], r[78]);
    let x82 = mul(x80, r[81]);
    let x84 = less(r[16], r[83], x82);
    let x86 = mul(x84, r[85]);
    let x88 = more(r[21], r[87], x82);
    let x90 = mul(x88, r[89]);
    let x96 = mul(x86, r[95]);
    let x23 = sub(x96, r[16]);
    let x98 = mul(r[74], r[97]);
    let x24 = sub(x98, r[17]);
    let x100 = mul(r[78], r[99]);
    let x25 = sub(x100, r[18]);
    let x101 = sub(r[78], x82);
    let x103 = mul(x101, r[102]);
    let x26 = sub(x103, r[19]);
    let x105 = mul(x82, r[104]);
    let x27 = sub(x105, r[20]);
    let x106 = add(x82, x90);
    let x108 = mul(x106, r[107]);
    let x28 = sub(x108, r[21]);
    let x109 = sub(r[46], r[76]);
    let x111 = mul(x109, r[110]);
    let x29 = sub(x111, r[22]);
    let x113 = sub(r[112], x90);
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[113] = x113;
}

fn moved(_: &mut [[f64; 1]]) {}
