//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x1544af1072719cea,
    order: &[(4, 4), (5, 5), (3, 6), (0, 0), (6, 3), (1, 1), (2, 2)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 83, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 26 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 83] = r.first_chunk_mut().unwrap();
    let x26 = add(r[18], r[19]);
    let x33 = less(x26, r[32], r[17]);
    let x35 = more(r[19], r[34], x33);
    let x37 = mul(r[36], r[31]);
    let x42 = mul(r[41], x35);
    r[33] = x33;
    r[35] = x35;
    r[37] = x37;
    r[42] = x42;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 83] = r.first_chunk_mut().unwrap();
    let x24 = add(r[29], r[4]);
    let x30 = sub(r[8], r[16]);
    let x38 = sub(x30, r[37]);
    let x44 = inverse(x24);
    let x45 = mul(r[4], x44);
    let x28 = add(r[27], r[4]);
    let x40 = add(r[39], x28);
    let x25 = less(x40, x45, r[4]);
    let x43 = sub(r[42], r[8]);
    let x46 = more(x43, x45, x38);
    let x47 = inverse(x25);
    let x48 = mul(x46, x47);
    let x49 = more(x38, r[4], x48);
    let x50 = mul(x49, x44);
    let x12 = sub(x48, x50);
    r[12] = x12;
    r[24] = x24;
    r[25] = x25;
    r[48] = x48;
    r[50] = x50;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 83] = r.first_chunk_mut().unwrap();
    let x52 = more(r[35], r[51], r[48]);
    let x54 = mul(x52, r[53]);
    let x56 = less(r[33], r[55], r[48]);
    let x58 = more(x56, r[57], x54);
    let x60 = mul(x58, r[59]);
    let x62 = more(r[17], r[61], x54);
    let x64 = mul(x62, r[63]);
    let x69 = sub(r[31], r[50]);
    let x71 = mul(x69, r[70]);
    let x20 = sub(x71, r[16]);
    let x73 = mul(x64, r[72]);
    let x21 = sub(x73, r[17]);
    let x75 = mul(x54, r[74]);
    let x76 = add(x75, r[18]);
    let x22 = sub(r[77], x76);
    let x78 = add(x54, x60);
    let x80 = mul(x78, r[79]);
    let x81 = add(x80, r[19]);
    let x23 = sub(r[82], x81);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[60] = x60;
}

fn moved(_: &mut [[f64; 1]]) {}
