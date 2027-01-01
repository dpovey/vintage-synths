//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xcb89ce637b4fc89,
    order: &[(4, 4), (11, 1), (2, 2), (5, 3), (0, 0), (9, 9), (1, 11), (10, 10), (3, 5), (8, 7), (7, 6), (6, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 150, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 26 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 150] = r.first_chunk_mut().unwrap();
    let x26 = add(r[16], r[17]);
    let x27 = add(r[17], r[19]);
    let x60 = more(r[51], r[56], r[50]);
    let x68 = less(x60, r[62], r[16]);
    let x70 = less(r[18], r[69], r[48]);
    let x72 = mul(r[71], x70);
    let x75 = more(r[19], r[74], r[49]);
    let x77 = mul(r[76], x75);
    let x84 = mul(r[81], x68);
    r[26] = x26;
    r[27] = x27;
    r[68] = x68;
    r[70] = x70;
    r[72] = x72;
    r[75] = x75;
    r[77] = x77;
    r[84] = x84;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 150] = r.first_chunk_mut().unwrap();
    let x39 = mul(r[4], r[38]);
    let x42 = add(r[4], x39);
    let x36 = add(r[35], r[4]);
    let x43 = add(x39, x36);
    let x45 = mul(r[8], r[44]);
    let x47 = add(r[8], x45);
    let x41 = add(r[40], r[82]);
    let x83 = add(x39, x41);
    let x87 = more(x83, r[86], x42);
    let x32 = add(r[31], r[4]);
    let x24 = more(x32, r[92], x42);
    let x34 = sub(r[33], r[4]);
    let x94 = less(x34, r[93], x43);
    let x37 = sub(r[27], r[8]);
    let x73 = sub(r[77], r[72]);
    let x78 = add(x37, x73);
    let x96 = less(x78, r[95], x47);
    let x97 = inverse(x24);
    let x98 = mul(x87, x97);
    let x89 = more(x39, r[88], x43);
    let x25 = more(x89, x98, x94);
    let x46 = add(r[26], r[84]);
    let x85 = add(x45, x46);
    let x91 = more(x85, r[90], x47);
    let x99 = more(x91, x98, x96);
    let x100 = inverse(x25);
    let x101 = mul(x99, x100);
    let x102 = less(x96, x94, x101);
    let x103 = mul(x102, x97);
    let x12 = sub(x103, x101);
    r[12] = x12;
    r[24] = x24;
    r[25] = x25;
    r[42] = x42;
    r[43] = x43;
    r[47] = x47;
    r[101] = x101;
    r[103] = x103;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 150] = r.first_chunk_mut().unwrap();
    let x104 = more(r[47], r[42], r[103]);
    let x105 = less(x104, r[43], r[101]);
    let x107 = mul(x105, r[106]);
    let x108 = more(r[68], r[67], r[103]);
    let x109 = mul(x108, r[79]);
    let x111 = more(r[75], r[110], x107);
    let x113 = mul(x111, r[112]);
    let x115 = more(r[49], r[114], x113);
    let x117 = mul(x115, r[116]);
    let x119 = less(r[70], r[118], x107);
    let x121 = mul(x119, r[120]);
    let x139 = sub(x109, r[103]);
    let x141 = mul(x139, r[140]);
    let x20 = sub(x141, r[16]);
    let x142 = sub(x107, r[103]);
    let x144 = mul(x142, r[143]);
    let x21 = sub(x144, r[17]);
    let x146 = mul(x121, r[145]);
    let x22 = sub(x146, r[18]);
    let x147 = add(x107, x113);
    let x149 = mul(x147, r[148]);
    let x23 = sub(x149, r[19]);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[117] = x117;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 150] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[28]);
    let x52 = inverse(x30);
    let x54 = mul(r[53], x52);
    let x56 = mul(x54, r[55]);
    let x59 = less(r[57], x54, r[58]);
    let x62 = mul(x59, r[61]);
    let x65 = less(r[63], x62, r[64]);
    let x67 = mul(x62, r[66]);
    let x79 = inverse(x65);
    let x81 = mul(r[80], x79);
    let x82 = mul(x81, x67);
    r[56] = x56;
    r[62] = x62;
    r[67] = x67;
    r[79] = x79;
    r[81] = x81;
    r[82] = x82;
}
