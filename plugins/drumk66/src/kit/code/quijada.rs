//! Made from `../scrapes.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xd6825927f49e6e90,
    order: &[(1, 1), (0, 0), (2, 3), (5, 4), (3, 2), (4, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 138, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 18, divisors: 20, end: 22 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
    let x78 = mul(r[77], r[69]);
    let x80 = mul(r[73], r[69]);
    let x83 = mul(r[82], r[69]);
    let x86 = mul(r[85], r[69]);
    r[78] = x78;
    r[80] = x80;
    r[83] = x83;
    r[86] = x86;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
    let x29 = mul(r[4], r[28]);
    let x33 = mul(r[8], r[32]);
    let x40 = mul(r[5], r[39]);
    let x31 = add(r[30], x29);
    let x41 = add(x40, x31);
    let x35 = sub(r[4], r[5]);
    let x42 = sub(x35, x40);
    let x37 = add(r[36], r[5]);
    let x43 = add(x40, x37);
    let x45 = mul(r[9], r[44]);
    let x50 = mul(r[6], r[49]);
    let x54 = mul(r[10], r[53]);
    let x61 = mul(r[7], r[60]);
    let x56 = sub(r[6], r[7]);
    let x63 = sub(x56, x61);
    let x58 = add(r[57], r[7]);
    let x64 = add(x61, x58);
    let x66 = mul(r[11], r[65]);
    let x52 = sub(r[51], r[75]);
    let x62 = add(x50, x61);
    let x76 = add(x52, x62);
    let x27 = sub(r[16], r[8]);
    let x38 = sub(r[9], r[78]);
    let x47 = add(x45, x27);
    let x79 = add(x38, x47);
    let x34 = add(r[17], r[86]);
    let x46 = add(x33, x45);
    let x87 = add(x34, x46);
    let x89 = mul(x76, r[88]);
    let x92 = mul(x89, x42);
    let x95 = mul(x63, r[94]);
    let x96 = mul(x95, x43);
    let x101 = mul(x61, r[100]);
    let x91 = less(r[90], x101, x40);
    let x20 = less(x91, x89, x43);
    let x102 = less(x92, x101, x41);
    let x55 = add(r[16], r[80]);
    let x67 = add(x54, x66);
    let x81 = add(x55, x67);
    let x93 = more(x81, x101, x87);
    let x103 = more(x93, x89, x79);
    let x105 = mul(x64, r[104]);
    let x106 = less(x96, x105, x40);
    let x109 = inverse(x20);
    let x110 = mul(x106, x109);
    let x98 = less(r[97], x95, x42);
    let x107 = less(x98, x105, x41);
    let x21 = less(x107, x110, x102);
    let x48 = sub(r[17], r[10]);
    let x59 = sub(r[11], r[83]);
    let x68 = add(x66, x48);
    let x84 = add(x59, x68);
    let x99 = less(x84, x95, x79);
    let x108 = more(x99, x105, x87);
    let x111 = less(x108, x110, x103);
    let x112 = inverse(x21);
    let x12 = mul(x111, x112);
    let x113 = less(x103, x102, x12);
    let x114 = mul(x113, x109);
    let x115 = more(x87, x41, x12);
    let x116 = more(x115, x40, x114);
    let x118 = mul(x116, r[117]);
    let x119 = less(x79, x42, x12);
    let x120 = more(x119, x43, x114);
    let x14 = mul(x120, r[121]);
    let x13 = add(x12, x114);
    let x15 = add(x14, x118);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[20] = x20;
    r[21] = x21;
    r[114] = x114;
    r[118] = x118;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
    let x126 = add(r[114], r[14]);
    let x128 = mul(x126, r[127]);
    let x129 = add(x128, r[16]);
    let x18 = sub(r[130], x129);
    let x131 = add(r[118], r[12]);
    let x133 = mul(x131, r[132]);
    let x134 = add(x133, r[17]);
    let x19 = sub(r[135], x134);
    let x137 = sub(r[136], r[118]);
    r[18] = x18;
    r[19] = x19;
    r[137] = x137;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
    let x26 = add(r[25], r[22]);
    let x70 = inverse(x26);
    let x72 = mul(r[71], x70);
    let x73 = mul(x72, r[22]);
    let x75 = mul(x72, r[74]);
    r[73] = x73;
    r[75] = x75;
}
