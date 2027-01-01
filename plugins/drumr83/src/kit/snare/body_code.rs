//! Made from `snare.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xd8c8e811273a914c,
    order: &[(0, 0), (6, 12), (1, 1), (2, 2), (7, 7), (8, 8), (3, 3), (12, 6), (4, 4), (5, 5), (9, 9), (10, 10), (11, 11)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 3], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x108 = mul(r[107], r[103]);
    let x111 = mul(r[110], r[104]);
    let x114 = mul(r[113], r[105]);
    let x117 = mul(r[116], r[106]);
    r[108] = x108;
    r[111] = x111;
    r[114] = x114;
    r[117] = x117;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x43 = add(r[42], r[8]);
    let x36 = add(x43, r[9]);
    let x44 = sub(r[16], r[17]);
    let x48 = mul(r[10], r[47]);
    let x50 = add(r[49], x48);
    let x54 = mul(r[18], r[53]);
    let x55 = sub(r[32], x54);
    let x58 = sub(r[10], r[11]);
    let x60 = add(r[59], r[11]);
    let x62 = sub(r[19], r[18]);
    let x64 = mul(r[11], r[63]);
    let x65 = add(x50, x64);
    let x66 = sub(x58, x64);
    let x67 = add(x60, x64);
    let x69 = mul(r[19], r[68]);
    let x70 = sub(x55, x69);
    let x71 = add(x62, x69);
    let x73 = add(r[72], r[12]);
    let x39 = add(x73, r[13]);
    let x74 = sub(r[20], r[21]);
    let x78 = mul(r[14], r[77]);
    let x80 = add(r[79], x78);
    let x84 = mul(r[22], r[83]);
    let x85 = sub(r[33], x84);
    let x88 = sub(r[14], r[15]);
    let x90 = add(r[89], r[15]);
    let x92 = sub(r[23], r[22]);
    let x94 = mul(r[15], r[93]);
    let x95 = add(x80, x94);
    let x96 = sub(x88, x94);
    let x97 = add(x90, x94);
    let x99 = mul(r[23], r[98]);
    let x100 = sub(x85, x99);
    let x101 = add(x92, x99);
    let x109 = sub(x44, r[108]);
    let x112 = sub(x70, r[111]);
    let x115 = sub(x74, r[114]);
    let x118 = sub(x100, r[117]);
    let x119 = inverse(x36);
    let x121 = mul(r[120], x119);
    let x37 = less(x67, x121, r[122]);
    let x123 = less(x71, x121, x109);
    let x124 = inverse(x37);
    let x125 = mul(x64, x124);
    let x38 = more(x65, x125, x66);
    let x126 = more(x112, x125, x123);
    let x127 = inverse(x38);
    let x128 = inverse(x39);
    let x130 = mul(r[129], x128);
    let x40 = less(x97, x130, r[131]);
    let x132 = less(x101, x130, x115);
    let x133 = inverse(x40);
    let x134 = mul(x94, x133);
    let x41 = more(x95, x134, x96);
    let x135 = more(x118, x134, x132);
    let x136 = inverse(x41);
    let x30 = mul(x135, x136);
    let x137 = less(x132, x96, x30);
    let x138 = mul(x137, x133);
    let x140 = less(x115, r[139], x138);
    let x29 = mul(x140, x128);
    let x26 = mul(x126, x127);
    let x141 = less(x123, x66, x26);
    let x142 = mul(x141, x124);
    let x144 = less(x109, r[143], x142);
    let x25 = mul(x144, x119);
    let x24 = sub(r[151], x25);
    let x27 = sub(x26, x142);
    let x28 = sub(r[152], x29);
    let x31 = sub(x30, x138);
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
    r[78] = x78;
    r[84] = x84;
    r[138] = x138;
    r[142] = x142;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x51 = add(r[10], r[48]);
    let x56 = add(r[18], r[54]);
    let x57 = sub(r[11], x51);
    let x61 = sub(x56, r[19]);
    let x76 = add(x61, r[22]);
    let x81 = add(r[14], r[78]);
    let x86 = add(x76, r[84]);
    let x87 = sub(r[15], x81);
    let x91 = sub(x86, r[23]);
    let x145 = more(x91, r[11], r[142]);
    let x146 = less(x145, x57, r[26]);
    let x147 = more(x146, r[15], r[138]);
    let x148 = less(x147, x87, r[30]);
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
