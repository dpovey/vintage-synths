//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x96c693c15150c054,
    order: &[(2, 2), (1, 1), (4, 4), (0, 0), (7, 7), (6, 6), (8, 8), (5, 3), (3, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 118, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 19, divisors: 22, end: 26 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 118] = r.first_chunk_mut().unwrap();
    let x58 = mul(r[57], r[56]);
    let x61 = mul(r[60], r[55]);
    let x66 = mul(r[65], r[16]);
    let x71 = mul(r[70], r[16]);
    let x74 = mul(r[73], r[54]);
    let x77 = mul(r[76], r[54]);
    r[58] = x58;
    r[61] = x61;
    r[66] = x66;
    r[71] = x71;
    r[74] = x74;
    r[77] = x77;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 118] = r.first_chunk_mut().unwrap();
    let x27 = mul(r[4], r[26]);
    let x31 = mul(r[8], r[30]);
    let x37 = mul(r[5], r[36]);
    let x32 = sub(r[4], r[5]);
    let x39 = sub(x32, x37);
    let x42 = mul(r[9], r[41]);
    let x22 = add(r[46], r[6]);
    let x24 = add(r[51], r[7]);
    let x48 = add(r[17], r[10]);
    let x59 = sub(x48, r[58]);
    let x53 = sub(r[11], r[18]);
    let x62 = sub(x53, r[61]);
    let x79 = inverse(x22);
    let x80 = mul(r[6], x79);
    let x34 = add(r[33], r[5]);
    let x40 = add(r[6], x37);
    let x45 = add(x34, x40);
    let x23 = less(x45, x80, r[6]);
    let x35 = sub(r[9], r[8]);
    let x44 = add(r[10], r[77]);
    let x47 = add(x42, x35);
    let x78 = sub(x47, x44);
    let x81 = more(x78, x80, x59);
    let x82 = inverse(x23);
    let x83 = mul(x37, x82);
    let x29 = add(r[28], r[68]);
    let x38 = add(x27, x37);
    let x69 = add(x29, x38);
    let x84 = more(x69, x83, x39);
    let x43 = sub(r[71], r[74]);
    let x72 = add(x31, x42);
    let x75 = sub(x43, x72);
    let x85 = more(x75, x83, x81);
    let x86 = inverse(x24);
    let x87 = mul(r[7], x86);
    let x50 = add(r[49], r[7]);
    let x64 = add(r[63], x50);
    let x88 = less(x64, x87, r[7]);
    let x91 = mul(x88, r[90]);
    let x25 = less(r[92], x91, x84);
    let x52 = sub(r[16], r[11]);
    let x67 = add(r[66], x52);
    let x89 = more(x67, x87, x62);
    let x93 = less(x89, x91, x85);
    let x94 = inverse(x25);
    let x12 = mul(x93, x94);
    let x95 = less(x85, x84, x12);
    let x97 = mul(x95, r[96]);
    let x98 = more(x62, r[7], x97);
    let x99 = mul(x98, x86);
    let x100 = less(x81, x39, x12);
    let x101 = mul(x100, x82);
    let x102 = more(x59, r[6], x101);
    let x103 = mul(x102, x79);
    let x13 = sub(x12, x101);
    let x14 = sub(x101, x103);
    let x15 = sub(x97, x99);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[97] = x97;
    r[99] = x99;
    r[103] = x103;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 118] = r.first_chunk_mut().unwrap();
    let x105 = more(r[16], r[104], r[97]);
    let x107 = more(x105, r[106], r[12]);
    let x109 = mul(x107, r[108]);
    let x110 = add(r[97], x109);
    let x112 = mul(x110, r[111]);
    let x19 = sub(x112, r[16]);
    let x114 = mul(r[103], r[113]);
    let x20 = sub(x114, r[17]);
    let x115 = sub(r[55], r[99]);
    let x117 = mul(x115, r[116]);
    let x21 = sub(x117, r[18]);
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
}

fn moved(_: &mut [[f64; 1]]) {}
