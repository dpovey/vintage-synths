//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xe0cb2f3e0f12092b,
    order: &[(1, 1), (0, 0), (2, 2), (6, 6), (4, 5), (5, 4), (3, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 109, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 18, divisors: 20, end: 23 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x59 = more(r[16], r[58], r[57]);
    let x61 = mul(r[60], r[56]);
    let x66 = mul(r[65], x59);
    let x74 = mul(r[70], r[17]);
    r[59] = x59;
    r[61] = x61;
    r[66] = x66;
    r[74] = x74;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x20 = sub(r[25], r[4]);
    let x30 = mul(r[4], r[29]);
    let x27 = add(r[26], r[4]);
    let x34 = add(x30, x27);
    let x36 = mul(r[8], r[35]);
    let x24 = add(r[23], r[4]);
    let x41 = add(r[5], r[5]);
    let x49 = sub(x24, x41);
    let x43 = add(r[42], r[5]);
    let x50 = sub(r[5], r[72]);
    let x73 = add(x43, x50);
    let x28 = sub(r[17], r[8]);
    let x45 = add(r[9], r[9]);
    let x52 = sub(r[74], r[61]);
    let x62 = add(x28, x45);
    let x75 = add(x52, x62);
    let x76 = inverse(x20);
    let x77 = mul(x30, x76);
    let x48 = sub(r[47], r[5]);
    let x79 = more(x48, x77, x73);
    let x81 = mul(x34, x76);
    let x33 = sub(r[5], r[4]);
    let x38 = sub(x33, x30);
    let x82 = less(x38, x81, x49);
    let x40 = sub(r[39], r[5]);
    let x21 = less(x40, x81, x73);
    let x37 = sub(r[8], r[9]);
    let x44 = add(x36, x37);
    let x83 = less(x44, x81, x75);
    let x84 = inverse(x21);
    let x85 = mul(x79, x84);
    let x32 = add(r[31], r[5]);
    let x46 = add(r[63], x30);
    let x64 = add(x32, x46);
    let x78 = more(x64, x77, x49);
    let x22 = less(x78, x85, x82);
    let x51 = sub(r[66], r[9]);
    let x67 = sub(x51, x36);
    let x80 = more(x67, x77, x75);
    let x86 = less(x80, x85, x83);
    let x87 = inverse(x22);
    let x88 = mul(x86, x87);
    let x89 = less(x83, x82, x88);
    let x90 = mul(x89, x84);
    let x91 = less(x75, x49, x88);
    let x92 = less(x91, x73, x90);
    let x93 = mul(x92, x76);
    let x12 = sub(x88, x93);
    let x13 = sub(x88, x90);
    r[12] = x12;
    r[13] = x13;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[88] = x88;
    r[90] = x90;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x95 = more(r[17], r[94], r[90]);
    let x96 = mul(x95, r[68]);
    let x98 = more(r[59], r[97], r[88]);
    let x100 = mul(x98, r[99]);
    let x101 = add(r[57], x100);
    let x103 = mul(x101, r[102]);
    let x18 = sub(x103, r[16]);
    let x104 = add(r[90], x96);
    let x106 = mul(x104, r[105]);
    let x19 = sub(x106, r[17]);
    let x108 = sub(r[107], x96);
    r[18] = x18;
    r[19] = x19;
    r[108] = x108;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x55 = add(r[54], r[53]);
    let x68 = inverse(x55);
    let x70 = mul(r[69], x68);
    let x72 = mul(x70, r[71]);
    r[68] = x68;
    r[70] = x70;
    r[72] = x72;
}
