//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xc19468682150f23c,
    order: &[(1, 1), (2, 2), (8, 8), (0, 0), (5, 5), (9, 9), (7, 7), (4, 4), (3, 3), (6, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 137, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 29 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x29 = add(r[17], r[18]);
    let x65 = mul(r[64], r[62]);
    let x68 = more(r[18], r[67], r[63]);
    let x71 = mul(r[70], x68);
    let x74 = mul(r[73], r[61]);
    let x77 = mul(r[76], r[61]);
    let x82 = mul(r[81], r[16]);
    let x87 = mul(r[86], r[16]);
    r[29] = x29;
    r[65] = x65;
    r[68] = x68;
    r[71] = x71;
    r[74] = x74;
    r[77] = x77;
    r[82] = x82;
    r[87] = x87;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x34 = mul(r[4], r[33]);
    let x38 = mul(r[8], r[37]);
    let x43 = mul(r[5], r[42]);
    let x39 = sub(r[4], r[5]);
    let x45 = sub(x39, x43);
    let x48 = mul(r[9], r[47]);
    let x24 = add(r[58], r[7]);
    let x60 = sub(r[11], r[19]);
    let x66 = sub(x60, r[65]);
    let x53 = add(r[52], r[6]);
    let x25 = add(r[69], x53);
    let x55 = add(r[29], r[10]);
    let x72 = add(r[71], x55);
    let x89 = inverse(x24);
    let x90 = mul(r[7], x89);
    let x57 = add(r[56], r[7]);
    let x80 = add(r[79], x57);
    let x26 = less(x80, x90, r[7]);
    let x59 = sub(r[16], r[11]);
    let x83 = add(r[82], x59);
    let x91 = more(x83, x90, x66);
    let x92 = inverse(x25);
    let x93 = mul(r[6], x92);
    let x40 = add(r[32], r[5]);
    let x46 = add(r[6], x43);
    let x51 = add(x40, x46);
    let x27 = less(x51, x93, r[6]);
    let x41 = sub(r[9], r[8]);
    let x50 = add(r[10], r[74]);
    let x54 = add(x48, x41);
    let x75 = sub(x54, x50);
    let x94 = more(x75, x93, x72);
    let x95 = inverse(x26);
    let x97 = mul(r[96], x95);
    let x101 = inverse(x27);
    let x102 = mul(x43, x101);
    let x36 = add(r[35], r[84]);
    let x44 = add(x34, x43);
    let x85 = add(x36, x44);
    let x99 = less(x85, x97, r[98]);
    let x28 = more(x99, x102, x45);
    let x49 = sub(r[87], r[77]);
    let x78 = add(x38, x48);
    let x88 = sub(x49, x78);
    let x100 = less(x88, x97, x91);
    let x103 = more(x100, x102, x94);
    let x104 = inverse(x28);
    let x12 = mul(x103, x104);
    let x105 = less(x94, x45, x12);
    let x106 = mul(x105, x101);
    let x108 = less(x91, r[107], x12);
    let x109 = mul(x108, x95);
    let x110 = more(x72, r[6], x106);
    let x111 = mul(x110, x92);
    let x112 = more(x66, r[7], x109);
    let x113 = mul(x112, x89);
    let x13 = sub(x12, x106);
    let x14 = sub(x106, x111);
    let x15 = sub(x109, x113);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[109] = x109;
    r[111] = x111;
    r[113] = x113;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x115 = more(r[16], r[114], r[109]);
    let x117 = more(x115, r[116], r[12]);
    let x119 = mul(x117, r[118]);
    let x121 = more(r[68], r[120], r[111]);
    let x123 = mul(x121, r[122]);
    let x124 = add(r[109], x119);
    let x126 = mul(x124, r[125]);
    let x20 = sub(x126, r[16]);
    let x128 = mul(r[111], r[127]);
    let x21 = sub(x128, r[17]);
    let x129 = add(r[111], x123);
    let x131 = mul(x129, r[130]);
    let x22 = sub(x131, r[18]);
    let x132 = sub(r[62], r[113]);
    let x134 = mul(x132, r[133]);
    let x23 = sub(x134, r[19]);
    let x136 = sub(r[135], x123);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[136] = x136;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x32 = add(r[31], r[30]);
    r[32] = x32;
}
