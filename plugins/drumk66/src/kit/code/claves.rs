//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x5704fb32bf8207e3,
    order: &[(2, 2), (4, 4), (3, 3), (1, 1), (0, 0), (7, 7), (8, 8), (6, 5), (5, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 117, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 24, divisors: 32, end: 35 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 117] = r.first_chunk_mut().unwrap();
    let x35 = add(r[18], r[19]);
    let x36 = sub(r[20], r[19]);
    let x37 = add(x36, r[21]);
    let x38 = sub(r[22], r[21]);
    let x51 = less(x37, r[50], x38);
    let x53 = less(x51, r[52], r[16]);
    let x56 = mul(r[55], x53);
    let x59 = mul(r[58], r[49]);
    r[35] = x35;
    r[38] = x38;
    r[53] = x53;
    r[56] = x56;
    r[59] = x59;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 117] = r.first_chunk_mut().unwrap();
    let x33 = add(r[46], r[5]);
    let x40 = add(r[39], r[4]);
    let x32 = add(r[54], x40);
    let x43 = sub(r[35], r[8]);
    let x57 = sub(x43, r[56]);
    let x48 = sub(r[9], r[23]);
    let x60 = sub(x48, r[59]);
    let x61 = inverse(x32);
    let x62 = mul(r[4], x61);
    let x42 = add(r[41], r[4]);
    let x63 = less(x42, x62, r[4]);
    let x64 = more(r[8], x62, x57);
    let x65 = inverse(x33);
    let x66 = mul(r[5], x65);
    let x45 = add(r[44], r[5]);
    let x67 = less(x45, x66, r[5]);
    let x70 = mul(x67, r[69]);
    let x34 = less(r[71], x70, x63);
    let x47 = sub(r[17], r[9]);
    let x68 = more(x47, x66, x60);
    let x72 = less(x68, x70, x64);
    let x73 = inverse(x34);
    let x74 = mul(x72, x73);
    let x75 = less(x64, x63, x74);
    let x77 = mul(x75, r[76]);
    let x78 = more(x60, r[5], x77);
    let x79 = mul(x78, x65);
    let x80 = more(x57, r[4], x74);
    let x81 = mul(x80, x61);
    let x12 = sub(x81, x74);
    let x13 = sub(x77, x79);
    r[12] = x12;
    r[13] = x13;
    r[32] = x32;
    r[33] = x33;
    r[34] = x34;
    r[77] = x77;
    r[79] = x79;
    r[81] = x81;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 117] = r.first_chunk_mut().unwrap();
    let x83 = less(r[53], r[82], r[81]);
    let x85 = mul(x83, r[84]);
    let x87 = less(r[16], r[86], x85);
    let x89 = mul(x87, r[88]);
    let x91 = less(r[38], r[90], x85);
    let x93 = mul(x91, r[92]);
    let x99 = mul(x89, r[98]);
    let x24 = sub(x99, r[16]);
    let x101 = mul(r[77], r[100]);
    let x25 = sub(x101, r[17]);
    let x103 = mul(r[81], r[102]);
    let x26 = sub(x103, r[18]);
    let x104 = sub(r[81], x85);
    let x106 = mul(x104, r[105]);
    let x27 = sub(x106, r[19]);
    let x108 = mul(x85, r[107]);
    let x28 = sub(x108, r[20]);
    let x109 = sub(x85, x93);
    let x111 = mul(x109, r[110]);
    let x29 = sub(x111, r[21]);
    let x113 = mul(x93, r[112]);
    let x30 = sub(x113, r[22]);
    let x114 = sub(r[49], r[79]);
    let x116 = mul(x114, r[115]);
    let x31 = sub(x116, r[23]);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[93] = x93;
}

fn moved(_: &mut [[f64; 1]]) {}
