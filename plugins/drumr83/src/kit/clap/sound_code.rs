//! Made from `clap.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x815b1297e497ec24,
    order: &[(0, 0), (5, 4), (8, 9), (6, 6), (2, 2), (12, 11), (11, 12), (1, 1), (3, 3), (4, 10), (10, 5), (13, 13), (14, 14), (9, 8), (7, 7), (15, 15)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 144] = r.first_chunk_mut().unwrap();
    let x32 = add(r[17], r[18]);
    let x67 = less(x32, r[66], r[63]);
    let x69 = mul(r[68], r[65]);
    let x72 = more(x67, r[71], r[17]);
    let x74 = more(r[21], r[73], x72);
    let x76 = more(r[22], r[75], x74);
    let x80 = mul(r[79], x76);
    let x97 = mul(x72, r[96]);
    let x99 = more(r[17], r[98], x97);
    let x101 = mul(x99, r[100]);
    let x103 = more(r[19], r[102], x97);
    let x105 = mul(x103, r[104]);
    let x107 = mul(r[106], x105);
    let x109 = mul(x107, r[108]);
    let x111 = less(r[20], r[110], r[64]);
    let x113 = mul(x111, r[112]);
    let x115 = mul(r[114], x113);
    let x124 = mul(x101, r[123]);
    let x125 = add(x124, r[17]);
    let x24 = sub(r[126], x125);
    let x127 = add(x101, x97);
    let x129 = mul(x127, r[128]);
    let x130 = add(x129, r[18]);
    let x25 = sub(r[131], x130);
    let x132 = sub(x97, x109);
    let x134 = mul(x132, r[133]);
    let x26 = sub(x134, r[19]);
    let x136 = mul(x113, r[135]);
    let x27 = sub(x136, r[20]);
    let x143 = sub(r[142], x105);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[69] = x69;
    r[74] = x74;
    r[76] = x76;
    r[80] = x80;
    r[97] = x97;
    r[115] = x115;
    r[143] = x143;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 144] = r.first_chunk_mut().unwrap();
    let x39 = mul(r[4], r[38]);
    let x41 = add(r[40], x39);
    let x45 = mul(r[8], r[44]);
    let x46 = sub(r[16], x45);
    let x49 = sub(r[4], r[5]);
    let x51 = add(r[50], r[5]);
    let x53 = sub(r[9], r[8]);
    let x55 = mul(r[5], r[54]);
    let x30 = add(x41, x55);
    let x56 = sub(x49, x55);
    let x57 = add(x51, x55);
    let x59 = mul(r[9], r[58]);
    let x60 = sub(x46, x59);
    let x61 = add(x53, x59);
    let x70 = sub(x60, r[69]);
    let x78 = add(x57, r[77]);
    let x81 = sub(x61, r[80]);
    let x82 = inverse(x30);
    let x83 = mul(x56, x82);
    let x31 = more(x78, x83, x55);
    let x84 = less(x81, x83, x70);
    let x85 = inverse(x31);
    let x86 = mul(x84, x85);
    let x87 = more(x70, x55, x86);
    let x12 = mul(x87, x82);
    let x13 = sub(x12, x86);
    r[12] = x12;
    r[13] = x13;
    r[30] = x30;
    r[31] = x31;
    r[39] = x39;
    r[45] = x45;
    r[86] = x86;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 144] = r.first_chunk_mut().unwrap();
    let x37 = sub(r[8], r[20]);
    let x42 = add(r[4], r[39]);
    let x47 = add(x37, r[45]);
    let x48 = sub(r[5], x42);
    let x52 = sub(x47, r[9]);
    let x89 = less(r[76], r[88], r[86]);
    let x91 = mul(x89, r[90]);
    let x93 = more(r[74], r[92], x91);
    let x95 = mul(x93, r[94]);
    let x116 = sub(x52, r[115]);
    let x117 = less(x116, x48, r[12]);
    let x118 = more(x117, r[5], r[86]);
    let x120 = mul(x118, r[119]);
    let x122 = mul(r[12], r[121]);
    let x23 = sub(x122, r[16]);
    let x137 = add(r[97], x95);
    let x139 = mul(x137, r[138]);
    let x28 = sub(x139, r[21]);
    let x141 = mul(x91, r[140]);
    let x29 = sub(x141, r[22]);
    r[23] = x23;
    r[28] = x28;
    r[29] = x29;
    r[120] = x120;
}

fn moved(_: &mut [[f64; 1]]) {}
