//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xebc3ca8cab50e4cf,
    order: &[(5, 4), (4, 3), (0, 0), (2, 2), (1, 1), (3, 5), (6, 6), (10, 10), (9, 9), (7, 7), (8, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 133, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 11, divisors: 14, end: 16 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x63 = more(r[8], r[62], r[41]);
    let x64 = more(x63, r[57], r[43]);
    let x66 = mul(r[65], r[43]);
    let x73 = more(r[9], r[70], x64);
    let x79 = mul(r[76], x73);
    let x82 = more(r[10], r[81], r[10]);
    let x86 = mul(r[85], x82);
    let x108 = mul(r[52], r[43]);
    r[64] = x64;
    r[66] = x66;
    r[73] = x73;
    r[79] = x79;
    r[82] = x82;
    r[86] = x86;
    r[108] = x108;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x32 = mul(r[2], r[31]);
    let x35 = add(r[2], x32);
    let x38 = mul(r[4], r[37]);
    let x34 = sub(r[33], r[78]);
    let x14 = add(x32, x34);
    let x39 = add(r[9], r[66]);
    let x67 = add(r[79], x38);
    let x80 = add(x39, x67);
    let x88 = inverse(x14);
    let x89 = mul(x35, x88);
    let x30 = add(r[29], r[2]);
    let x36 = add(r[83], x32);
    let x84 = add(x30, x36);
    let x15 = less(x84, x89, x32);
    let x40 = sub(r[4], r[86]);
    let x87 = add(x38, x40);
    let x90 = less(x87, x89, x80);
    let x91 = inverse(x15);
    let x92 = mul(x90, x91);
    let x93 = less(x80, x32, x92);
    let x94 = mul(x93, x88);
    let x118 = sub(r[119], x92);
    let x6 = sub(x118, x94);
    r[6] = x6;
    r[14] = x14;
    r[15] = x15;
    r[92] = x92;
    r[94] = x94;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x96 = less(r[82], r[95], r[92]);
    let x98 = mul(x96, r[97]);
    let x100 = more(r[10], r[99], x98);
    let x102 = mul(x100, r[101]);
    let x104 = more(r[73], r[103], r[94]);
    let x105 = mul(x104, r[74]);
    let x106 = more(r[64], r[61], x105);
    let x107 = mul(x106, r[68]);
    let x109 = more(r[108], r[53], x107);
    let x110 = more(x109, r[55], x105);
    let x112 = mul(x110, r[111]);
    let x120 = add(r[41], x112);
    let x122 = mul(x120, r[121]);
    let x11 = sub(x122, r[8]);
    let x123 = add(x105, r[94]);
    let x125 = mul(x123, r[124]);
    let x12 = sub(x125, r[9]);
    let x126 = add(x98, x102);
    let x128 = mul(x126, r[127]);
    let x13 = sub(x128, r[10]);
    let x130 = sub(r[129], x102);
    let x132 = sub(r[131], x107);
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[130] = x130;
    r[132] = x132;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 133] = r.first_chunk_mut().unwrap();
    let x18 = add(r[17], r[16]);
    let x20 = add(r[19], r[16]);
    let x22 = add(x20, r[21]);
    let x24 = sub(r[23], r[21]);
    let x44 = inverse(r[16]);
    let x46 = mul(r[45], x44);
    let x47 = mul(x46, x24);
    let x48 = mul(x46, x22);
    let x50 = mul(x46, r[49]);
    let x51 = mul(x18, x44);
    let x52 = mul(x51, x24);
    let x53 = less(r[16], x51, x22);
    let x55 = mul(x51, r[54]);
    let x57 = less(x47, r[56], x52);
    let x59 = more(x48, r[58], x53);
    let x61 = less(x50, r[60], x55);
    let x68 = inverse(x59);
    let x70 = mul(r[69], x68);
    let x72 = less(r[71], x70, x61);
    let x74 = inverse(x72);
    let x76 = mul(r[75], x74);
    let x78 = mul(x76, r[77]);
    r[52] = x52;
    r[53] = x53;
    r[55] = x55;
    r[57] = x57;
    r[61] = x61;
    r[68] = x68;
    r[70] = x70;
    r[74] = x74;
    r[76] = x76;
    r[78] = x78;
}
