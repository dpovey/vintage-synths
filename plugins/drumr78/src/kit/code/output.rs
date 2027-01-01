//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x615af0c9c118e2b0,
    order: &[(0, 0), (1, 1), (2, 2), (6, 6), (3, 3), (4, 4), (5, 5)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 101] = r.first_chunk_mut().unwrap();
    let x45 = mul(r[44], r[42]);
    let x48 = more(r[0], r[47], r[43]);
    let x52 = mul(r[51], x48);
    let x60 = mul(r[56], r[1]);
    r[45] = x45;
    r[48] = x48;
    r[52] = x52;
    r[60] = x60;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 101] = r.first_chunk_mut().unwrap();
    let x6 = add(r[5], r[3]);
    let x8 = sub(r[7], r[3]);
    let x10 = add(r[9], r[3]);
    let x11 = sub(r[1], r[4]);
    let x13 = mul(r[3], r[12]);
    let x15 = add(r[14], x13);
    let x16 = add(r[3], x13);
    let x17 = add(x10, x13);
    let x19 = mul(r[4], r[18]);
    let x20 = add(r[4], x19);
    let x24 = sub(r[22], x16);
    let x26 = sub(r[25], r[22]);
    let x27 = sub(x6, r[22]);
    let x29 = add(r[28], r[22]);
    let x30 = sub(x20, r[23]);
    let x31 = add(x11, r[23]);
    let x32 = add(x15, r[22]);
    let x34 = sub(r[33], r[22]);
    let x35 = sub(x27, r[22]);
    let x36 = add(x29, r[22]);
    let x37 = add(x19, r[23]);
    let x38 = add(x31, r[23]);
    let x46 = sub(x38, r[45]);
    let x50 = add(x32, r[49]);
    let x53 = sub(r[52], x37);
    let x59 = sub(x36, r[58]);
    let x61 = add(x46, r[60]);
    let x62 = inverse(x50);
    let x63 = mul(x35, x62);
    let x64 = less(x59, x63, x34);
    let x65 = more(x8, x63, x13);
    let x66 = less(x61, x63, x53);
    let x67 = mul(x24, x62);
    let x68 = less(x26, x67, x34);
    let x69 = more(x17, x67, x13);
    let x70 = less(x30, x67, x53);
    let x71 = inverse(x64);
    let x72 = mul(x68, x71);
    let x73 = less(x69, x72, x65);
    let x74 = less(x70, x72, x66);
    let x75 = inverse(x73);
    let x76 = mul(x74, x75);
    let x77 = less(x66, x65, x76);
    let x78 = mul(x77, x71);
    let x79 = less(x53, x34, x78);
    let x80 = more(x79, x13, x76);
    let x81 = mul(x80, x62);
    let x89 = sub(x81, x76);
    let x90 = sub(x81, x78);
    r[50] = x50;
    r[64] = x64;
    r[73] = x73;
    r[78] = x78;
    r[81] = x81;
    r[89] = x89;
    r[90] = x90;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 101] = r.first_chunk_mut().unwrap();
    let x83 = more(r[1], r[82], r[78]);
    let x84 = mul(x83, r[54]);
    let x86 = more(r[48], r[85], r[81]);
    let x88 = mul(x86, r[87]);
    let x91 = add(r[43], x88);
    let x93 = mul(x91, r[92]);
    let x94 = sub(x93, r[0]);
    let x95 = add(r[78], x84);
    let x97 = mul(x95, r[96]);
    let x98 = sub(x97, r[1]);
    let x100 = sub(r[99], x84);
    r[94] = x94;
    r[98] = x98;
    r[100] = x100;
}
