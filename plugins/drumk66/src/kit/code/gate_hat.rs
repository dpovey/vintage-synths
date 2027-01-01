//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xce7b73a4c7fd67d5,
    order: &[(1, 1), (2, 2), (8, 8), (0, 0), (5, 5), (9, 9), (7, 7), (4, 4), (3, 3), (6, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 133, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 29 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 133] = r.first_chunk_mut().unwrap();
    let x64 = mul(r[63], r[61]);
    let x67 = less(r[18], r[66], r[62]);
    let x70 = mul(r[69], x67);
    let x73 = mul(r[72], r[60]);
    let x76 = mul(r[75], r[60]);
    let x81 = mul(r[80], r[16]);
    let x86 = mul(r[85], r[16]);
    r[64] = x64;
    r[67] = x67;
    r[70] = x70;
    r[73] = x73;
    r[76] = x76;
    r[81] = x81;
    r[86] = x86;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 133] = r.first_chunk_mut().unwrap();
    let x33 = mul(r[4], r[32]);
    let x37 = mul(r[8], r[36]);
    let x42 = mul(r[5], r[41]);
    let x38 = sub(r[4], r[5]);
    let x44 = sub(x38, x42);
    let x47 = mul(r[9], r[46]);
    let x24 = add(r[57], r[7]);
    let x59 = sub(r[11], r[19]);
    let x65 = sub(x59, r[64]);
    let x52 = add(r[51], r[6]);
    let x25 = add(r[68], x52);
    let x54 = add(r[17], r[10]);
    let x71 = sub(x54, r[70]);
    let x88 = inverse(x24);
    let x89 = mul(r[7], x88);
    let x56 = add(r[55], r[7]);
    let x79 = add(r[78], x56);
    let x26 = less(x79, x89, r[7]);
    let x58 = sub(r[16], r[11]);
    let x82 = add(r[81], x58);
    let x90 = more(x82, x89, x65);
    let x91 = inverse(x25);
    let x92 = mul(r[6], x91);
    let x39 = add(r[31], r[5]);
    let x45 = add(r[6], x42);
    let x50 = add(x39, x45);
    let x27 = less(x50, x92, r[6]);
    let x40 = sub(r[9], r[8]);
    let x49 = add(r[10], r[73]);
    let x53 = add(x47, x40);
    let x74 = sub(x53, x49);
    let x93 = more(x74, x92, x71);
    let x94 = inverse(x26);
    let x96 = mul(r[95], x94);
    let x100 = inverse(x27);
    let x101 = mul(x42, x100);
    let x35 = add(r[34], r[83]);
    let x43 = add(x33, x42);
    let x84 = add(x35, x43);
    let x98 = less(x84, x96, r[97]);
    let x28 = more(x98, x101, x44);
    let x48 = sub(r[86], r[76]);
    let x77 = add(x37, x47);
    let x87 = sub(x48, x77);
    let x99 = less(x87, x96, x90);
    let x102 = more(x99, x101, x93);
    let x103 = inverse(x28);
    let x12 = mul(x102, x103);
    let x104 = less(x93, x44, x12);
    let x105 = mul(x104, x100);
    let x107 = less(x90, r[106], x12);
    let x108 = mul(x107, x94);
    let x109 = more(x71, r[6], x105);
    let x110 = mul(x109, x91);
    let x111 = more(x65, r[7], x108);
    let x112 = mul(x111, x88);
    let x13 = sub(x12, x105);
    let x14 = sub(x105, x110);
    let x15 = sub(x108, x112);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[108] = x108;
    r[110] = x110;
    r[112] = x112;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 133] = r.first_chunk_mut().unwrap();
    let x114 = more(r[16], r[113], r[108]);
    let x116 = more(x114, r[115], r[12]);
    let x118 = mul(x116, r[117]);
    let x120 = less(r[67], r[119], r[110]);
    let x122 = mul(x120, r[121]);
    let x123 = add(r[108], x118);
    let x125 = mul(x123, r[124]);
    let x20 = sub(x125, r[16]);
    let x127 = mul(r[110], r[126]);
    let x21 = sub(x127, r[17]);
    let x129 = mul(x122, r[128]);
    let x22 = sub(x129, r[18]);
    let x130 = sub(r[61], r[112]);
    let x132 = mul(x130, r[131]);
    let x23 = sub(x132, r[19]);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[122] = x122;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 133] = r.first_chunk_mut().unwrap();
    let x31 = add(r[30], r[29]);
    r[31] = x31;
}
