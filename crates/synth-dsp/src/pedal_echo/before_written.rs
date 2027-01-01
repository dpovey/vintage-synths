//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x69f72f9d9a985c9d,
    order: &[(0, 0), (1, 1), (5, 5), (7, 7), (4, 4), (6, 6), (2, 2), (3, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 109, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 21, divisors: 26, end: 28 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x28 = sub(r[19], r[17]);
    let x45 = less(r[20], r[44], r[43]);
    let x47 = less(r[16], r[46], r[42]);
    let x49 = less(r[17], r[48], x47);
    let x51 = more(r[19], r[50], x45);
    let x55 = mul(r[54], x51);
    let x61 = mul(r[60], x49);
    let x68 = mul(r[67], x49);
    r[28] = x28;
    r[45] = x45;
    r[47] = x47;
    r[49] = x49;
    r[51] = x51;
    r[55] = x55;
    r[61] = x61;
    r[68] = x68;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x33 = mul(r[4], r[32]);
    let x39 = mul(r[8], r[38]);
    let x35 = add(r[34], r[57]);
    let x26 = add(x33, x35);
    let x59 = sub(r[58], x33);
    let x40 = sub(r[18], r[61]);
    let x62 = sub(x40, x39);
    let x36 = sub(r[63], r[4]);
    let x64 = sub(x36, x33);
    let x70 = inverse(x26);
    let x71 = mul(x64, x70);
    let x30 = add(r[29], r[4]);
    let x37 = add(r[52], r[65]);
    let x53 = add(x33, x30);
    let x66 = add(x37, x53);
    let x27 = less(x66, x71, x59);
    let x31 = add(r[28], r[8]);
    let x41 = sub(r[55], r[68]);
    let x56 = add(x39, x31);
    let x69 = add(x41, x56);
    let x72 = less(x69, x71, x62);
    let x73 = inverse(x27);
    let x74 = mul(x72, x73);
    let x75 = less(x62, x59, x74);
    let x76 = mul(x75, x70);
    let x12 = sub(x76, x74);
    r[12] = x12;
    r[26] = x26;
    r[27] = x27;
    r[74] = x74;
    r[76] = x76;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x78 = less(r[49], r[77], r[76]);
    let x80 = less(x78, r[79], r[74]);
    let x82 = mul(x80, r[81]);
    let x84 = more(r[51], r[83], r[74]);
    let x86 = mul(x84, r[85]);
    let x88 = more(r[45], r[87], x86);
    let x90 = mul(x88, r[89]);
    let x92 = less(r[47], r[91], x82);
    let x94 = mul(x92, r[93]);
    let x96 = mul(x94, r[95]);
    let x21 = sub(x96, r[16]);
    let x97 = sub(x82, r[74]);
    let x99 = mul(x97, r[98]);
    let x22 = sub(x99, r[17]);
    let x101 = mul(r[76], r[100]);
    let x23 = sub(x101, r[18]);
    let x102 = add(r[74], x86);
    let x104 = mul(x102, r[103]);
    let x24 = sub(x104, r[19]);
    let x106 = mul(x90, r[105]);
    let x25 = sub(x106, r[20]);
    let x108 = sub(r[107], x86);
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[108] = x108;
}

fn moved(_: &mut [[f64; 1]]) {}
