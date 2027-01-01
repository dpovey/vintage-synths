//! Made from `../tones.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x8fb9ccf28d5e1686,
    order: &[(8, 9), (10, 10), (2, 2), (9, 8), (1, 1), (0, 0), (5, 5), (4, 4), (3, 3), (7, 7), (6, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 126, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 21, divisors: 26, end: 27 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 126] = r.first_chunk_mut().unwrap();
    let x27 = sub(r[17], r[18]);
    let x28 = add(x27, r[20]);
    let x53 = mul(r[52], r[20]);
    let x56 = less(r[16], r[55], r[50]);
    let x58 = mul(r[57], r[19]);
    let x61 = more(r[16], r[60], r[49]);
    let x63 = mul(r[62], r[48]);
    let x66 = more(x61, r[65], x56);
    let x70 = mul(r[69], x66);
    let x91 = less(r[19], r[90], r[48]);
    r[28] = x28;
    r[53] = x53;
    r[56] = x56;
    r[58] = x58;
    r[63] = x63;
    r[66] = x66;
    r[70] = x70;
    r[91] = x91;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 126] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[4]);
    let x37 = mul(r[4], r[36]);
    let x41 = sub(r[40], x37);
    let x45 = mul(r[8], r[44]);
    let x35 = sub(r[28], r[8]);
    let x54 = sub(r[53], r[58]);
    let x59 = less(r[63], r[4], r[51]);
    let x64 = add(x35, x54);
    let x73 = sub(x64, x59);
    let x39 = add(r[38], r[67]);
    let x68 = less(x37, r[74], x30);
    let x26 = add(x39, x68);
    let x46 = sub(r[70], r[17]);
    let x71 = sub(x46, x45);
    let x72 = less(x71, x41, r[51]);
    let x76 = less(x72, r[75], x73);
    let x77 = inverse(x26);
    let x78 = mul(x76, x77);
    let x12 = sub(x78, r[51]);
    r[12] = x12;
    r[26] = x26;
    r[30] = x30;
    r[73] = x73;
    r[78] = x78;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 126] = r.first_chunk_mut().unwrap();
    let x79 = less(r[73], r[30], r[78]);
    let x81 = mul(x79, r[80]);
    let x83 = more(r[66], r[82], r[78]);
    let x85 = mul(x83, r[84]);
    let x87 = more(r[56], r[86], x85);
    let x89 = mul(x87, r[88]);
    let x93 = less(r[91], r[92], x81);
    let x95 = mul(x93, r[94]);
    let x97 = more(r[20], r[96], x81);
    let x99 = mul(x97, r[98]);
    let x101 = mul(r[100], x81);
    let x103 = more(x101, r[102], x95);
    let x105 = mul(x103, r[104]);
    let x106 = add(x89, x85);
    let x108 = mul(x106, r[107]);
    let x21 = sub(x108, r[16]);
    let x109 = sub(x81, r[78]);
    let x111 = mul(x109, r[110]);
    let x22 = sub(x111, r[17]);
    let x112 = sub(r[48], x81);
    let x114 = mul(x112, r[113]);
    let x23 = sub(x114, r[18]);
    let x116 = mul(x105, r[115]);
    let x117 = add(x116, r[19]);
    let x24 = sub(r[118], x117);
    let x119 = add(x81, x99);
    let x121 = mul(x119, r[120]);
    let x25 = sub(x121, r[20]);
    let x123 = sub(r[122], x99);
    let x125 = sub(r[124], x85);
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[123] = x123;
    r[125] = x125;
}

fn moved(_: &mut [[f64; 1]]) {}
