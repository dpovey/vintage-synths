//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xc6211f4d2003a1df,
    order: &[(0, 0), (4, 3), (5, 6), (2, 2), (9, 10), (10, 9), (1, 1), (3, 4), (6, 5), (7, 7), (8, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 133, bunches: 1, kinds: [1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 11, divisors: 14, end: 16 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x64 = more(r[8], r[63], r[41]);
    let x66 = more(r[10], r[65], r[10]);
    let x70 = mul(r[69], x66);
    let x72 = more(r[9], r[50], r[43]);
    let x73 = mul(r[58], r[43]);
    let x78 = more(x72, r[76], x64);
    let x81 = mul(r[79], x64);
    let x87 = mul(r[84], x78);
    let x111 = mul(r[24], r[43]);
    r[64] = x64;
    r[66] = x66;
    r[70] = x70;
    r[73] = x73;
    r[78] = x78;
    r[81] = x81;
    r[87] = x87;
    r[111] = x111;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[2]);
    let x32 = mul(r[2], r[31]);
    let x34 = add(r[33], x32);
    let x35 = add(r[2], x32);
    let x36 = add(x30, x32);
    let x38 = mul(r[4], r[37]);
    let x39 = add(r[9], x38);
    let x40 = add(r[4], x38);
    let x68 = add(x36, r[67]);
    let x71 = add(x40, r[70]);
    let x74 = add(x39, r[73]);
    let x82 = sub(r[81], x74);
    let x14 = add(x34, r[86]);
    let x88 = add(x82, r[87]);
    let x89 = inverse(x14);
    let x90 = mul(x35, x89);
    let x15 = less(x68, x90, x32);
    let x91 = more(x71, x90, x88);
    let x92 = inverse(x15);
    let x93 = mul(x91, x92);
    let x94 = more(x88, x32, x93);
    let x95 = mul(x94, x89);
    let x6 = sub(x95, x93);
    r[6] = x6;
    r[14] = x14;
    r[15] = x15;
    r[93] = x93;
    r[95] = x95;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x97 = less(r[78], r[96], r[95]);
    let x98 = mul(x97, r[83]);
    let x99 = more(r[64], r[48], x98);
    let x100 = mul(x99, r[75]);
    let x102 = more(r[66], r[101], r[93]);
    let x104 = mul(x102, r[103]);
    let x106 = less(r[10], r[105], r[93]);
    let x108 = more(x106, r[107], x104);
    let x110 = mul(x108, r[109]);
    let x112 = more(r[111], r[16], x100);
    let x113 = more(x112, r[22], x98);
    let x115 = mul(x113, r[114]);
    let x116 = mul(r[18], x100);
    let x117 = more(x116, r[16], x98);
    let x119 = mul(x117, r[118]);
    let x120 = sub(r[41], x119);
    let x122 = mul(x120, r[121]);
    let x11 = sub(x122, r[8]);
    let x123 = add(x115, r[95]);
    let x125 = mul(x123, r[124]);
    let x126 = add(x125, r[9]);
    let x12 = sub(r[127], x126);
    let x128 = add(x104, x110);
    let x130 = mul(x128, r[129]);
    let x131 = add(x130, r[10]);
    let x13 = sub(r[132], x131);
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[98] = x98;
    r[110] = x110;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x18 = add(r[17], r[16]);
    let x20 = add(r[19], r[16]);
    let x22 = add(x20, r[21]);
    let x24 = sub(r[23], r[21]);
    let x46 = less(r[44], r[45], x18);
    let x48 = mul(r[47], r[16]);
    let x50 = mul(r[49], x24);
    let x52 = mul(r[51], r[16]);
    let x55 = less(r[53], r[54], x22);
    let x58 = less(r[56], r[57], x24);
    let x60 = mul(r[59], r[16]);
    let x62 = mul(r[61], x22);
    let x75 = inverse(x46);
    let x76 = mul(x52, x75);
    let x77 = less(x55, x76, x48);
    let x79 = mul(x60, x75);
    let x80 = more(x62, x79, x48);
    let x83 = inverse(x77);
    let x84 = mul(x80, x83);
    let x86 = mul(x84, r[85]);
    r[18] = x18;
    r[22] = x22;
    r[24] = x24;
    r[48] = x48;
    r[50] = x50;
    r[58] = x58;
    r[75] = x75;
    r[76] = x76;
    r[79] = x79;
    r[83] = x83;
    r[84] = x84;
    r[86] = x86;
}
