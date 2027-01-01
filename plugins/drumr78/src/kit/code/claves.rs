//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x38164286114b3cb9,
    order: &[(5, 5), (0, 0), (4, 6), (7, 8), (6, 7), (3, 4), (8, 3), (1, 1), (2, 2)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 113] = r.first_chunk_mut().unwrap();
    let x8 = add(r[1], r[2]);
    let x9 = sub(r[4], r[2]);
    let x10 = add(x9, r[5]);
    let x11 = sub(r[6], r[5]);
    let x12 = add(x11, r[7]);
    let x23 = mul(r[22], r[21]);
    let x26 = less(r[3], r[25], x10);
    let x28 = more(r[7], r[27], x12);
    let x30 = more(x28, r[29], x26);
    let x32 = more(x30, r[31], x8);
    let x36 = mul(r[35], x32);
    r[8] = x8;
    r[10] = x10;
    r[12] = x12;
    r[23] = x23;
    r[26] = x26;
    r[32] = x32;
    r[36] = x36;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 113] = r.first_chunk_mut().unwrap();
    let x17 = add(r[16], r[14]);
    let x19 = add(r[18], r[14]);
    let x20 = sub(r[15], r[0]);
    let x24 = sub(x20, r[23]);
    let x34 = add(x17, r[33]);
    let x37 = sub(r[36], r[15]);
    let x38 = inverse(x19);
    let x39 = mul(r[14], x38);
    let x40 = less(x34, x39, r[14]);
    let x41 = more(x37, x39, x24);
    let x42 = inverse(x40);
    let x43 = mul(x41, x42);
    let x44 = more(x24, r[14], x43);
    let x45 = mul(x44, x38);
    let x80 = sub(x43, x45);
    r[19] = x19;
    r[40] = x40;
    r[43] = x43;
    r[45] = x45;
    r[80] = x80;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 113] = r.first_chunk_mut().unwrap();
    let x47 = more(r[32], r[46], r[43]);
    let x49 = mul(x47, r[48]);
    let x51 = less(r[8], r[50], r[43]);
    let x53 = more(x51, r[52], x49);
    let x55 = mul(x53, r[54]);
    let x57 = more(r[26], r[56], x49);
    let x59 = less(x57, r[58], x55);
    let x61 = mul(x59, r[60]);
    let x63 = less(r[12], r[62], x55);
    let x65 = less(x63, r[64], x61);
    let x67 = mul(x65, r[66]);
    let x69 = more(r[10], r[68], x49);
    let x71 = less(x69, r[70], x55);
    let x73 = less(x71, r[72], x61);
    let x75 = mul(x73, r[74]);
    let x81 = sub(r[21], r[45]);
    let x83 = mul(x81, r[82]);
    let x84 = sub(x83, r[0]);
    let x86 = mul(x49, r[85]);
    let x87 = add(x86, r[1]);
    let x89 = sub(r[88], x87);
    let x90 = add(x49, x55);
    let x92 = mul(x90, r[91]);
    let x93 = add(x92, r[2]);
    let x95 = sub(r[94], x93);
    let x97 = mul(x75, r[96]);
    let x98 = sub(x97, r[3]);
    let x100 = mul(x55, r[99]);
    let x101 = sub(x100, r[4]);
    let x102 = sub(x55, x61);
    let x104 = mul(x102, r[103]);
    let x105 = sub(x104, r[5]);
    let x107 = mul(x61, r[106]);
    let x108 = sub(x107, r[6]);
    let x109 = sub(x61, x67);
    let x111 = mul(x109, r[110]);
    let x112 = sub(x111, r[7]);
    r[67] = x67;
    r[84] = x84;
    r[89] = x89;
    r[95] = x95;
    r[98] = x98;
    r[101] = x101;
    r[105] = x105;
    r[108] = x108;
    r[112] = x112;
}
