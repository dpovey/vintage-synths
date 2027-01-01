//! Made from `snare.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x57bdce320c03b836,
    order: &[(6, 12), (0, 0), (1, 1), (7, 7), (2, 2), (8, 8), (12, 6), (9, 9), (3, 3), (11, 11), (10, 10), (5, 5), (4, 4)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 157, bunches: 2, kinds: [2, 2, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 34, divisors: 36, end: 42 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x106 = mul(r[105], r[101]);
    let x109 = mul(r[108], r[103]);
    let x112 = mul(r[111], r[102]);
    let x115 = mul(r[114], r[104]);
    r[106] = x106;
    r[109] = x109;
    r[112] = x112;
    r[115] = x115;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x43 = add(r[42], r[8]);
    let x37 = add(r[9], x43);
    let x48 = mul(r[10], r[47]);
    let x54 = mul(r[18], r[53]);
    let x64 = mul(r[11], r[63]);
    let x50 = add(r[49], x48);
    let x40 = add(x64, x50);
    let x58 = sub(r[10], r[11]);
    let x65 = sub(x58, x64);
    let x68 = mul(r[19], r[67]);
    let x72 = add(r[71], r[12]);
    let x36 = add(r[13], x72);
    let x77 = mul(r[14], r[76]);
    let x83 = mul(r[22], r[82]);
    let x93 = mul(r[15], r[92]);
    let x79 = add(r[78], x77);
    let x38 = add(x93, x79);
    let x87 = sub(r[14], r[15]);
    let x94 = sub(x87, x93);
    let x97 = mul(r[23], r[96]);
    let x44 = sub(r[16], r[17]);
    let x107 = sub(x44, r[106]);
    let x73 = sub(r[20], r[21]);
    let x110 = sub(x73, r[109]);
    let x55 = sub(r[32], r[112]);
    let x69 = add(x54, x68);
    let x113 = sub(x55, x69);
    let x84 = sub(r[33], r[115]);
    let x98 = add(x83, x97);
    let x116 = sub(x84, x98);
    let x117 = inverse(x36);
    let x119 = mul(r[118], x117);
    let x123 = inverse(x37);
    let x125 = mul(r[124], x123);
    let x129 = inverse(x38);
    let x130 = mul(x94, x129);
    let x89 = add(r[88], r[15]);
    let x95 = add(x93, x89);
    let x121 = less(x95, x119, r[120]);
    let x39 = more(x121, x130, x93);
    let x91 = sub(r[23], r[22]);
    let x99 = add(x97, x91);
    let x122 = less(x99, x119, x110);
    let x131 = less(x122, x130, x116);
    let x132 = inverse(x39);
    let x133 = inverse(x40);
    let x134 = mul(x65, x133);
    let x60 = add(r[59], r[11]);
    let x66 = add(x64, x60);
    let x127 = less(x66, x125, r[126]);
    let x41 = more(x127, x134, x64);
    let x62 = sub(r[19], r[18]);
    let x70 = add(x68, x62);
    let x128 = less(x70, x125, x107);
    let x135 = less(x128, x134, x113);
    let x136 = inverse(x41);
    let x137 = mul(x135, x136);
    let x138 = more(x113, x64, x137);
    let x26 = mul(x138, x133);
    let x139 = mul(x131, x132);
    let x140 = more(x116, x93, x139);
    let x30 = mul(x140, x129);
    let x142 = less(x107, r[141], x137);
    let x25 = mul(x142, x123);
    let x144 = less(x110, r[143], x139);
    let x29 = mul(x144, x117);
    let x24 = sub(r[151], x25);
    let x27 = sub(x26, x137);
    let x28 = sub(r[152], x29);
    let x31 = sub(x30, x139);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[36] = x36;
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[48] = x48;
    r[54] = x54;
    r[77] = x77;
    r[83] = x83;
    r[137] = x137;
    r[139] = x139;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x51 = add(r[10], r[48]);
    let x56 = add(r[18], r[54]);
    let x57 = sub(r[11], x51);
    let x61 = sub(x56, r[19]);
    let x75 = add(x61, r[22]);
    let x80 = add(r[14], r[77]);
    let x85 = add(x75, r[83]);
    let x86 = sub(r[15], x80);
    let x90 = sub(x85, r[23]);
    let x145 = more(x90, r[11], r[137]);
    let x146 = less(x145, x57, r[26]);
    let x147 = more(x146, r[15], r[139]);
    let x148 = less(x147, x86, r[30]);
    let x150 = mul(x148, r[149]);
    let x154 = mul(r[26], r[153]);
    let x34 = sub(x154, r[32]);
    let x156 = mul(r[30], r[155]);
    let x35 = sub(x156, r[33]);
    r[34] = x34;
    r[35] = x35;
    r[150] = x150;
}

fn moved(_: &mut [[f64; 1]]) {}
