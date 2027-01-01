//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xdc54bc244b66bb62,
    order: &[(8, 8), (0, 0), (2, 2), (10, 9), (1, 1), (7, 7), (9, 10), (11, 11), (3, 3), (5, 6), (6, 5), (4, 4)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 184, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 22, divisors: 28, end: 32 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 184] = r.first_chunk_mut().unwrap();
    let x32 = sub(r[21], r[19]);
    let x64 = less(r[16], r[63], r[61]);
    let x66 = less(x64, r[65], r[17]);
    let x68 = less(x66, r[67], r[60]);
    let x72 = mul(r[71], r[21]);
    let x78 = mul(r[77], x68);
    let x85 = mul(r[84], x68);
    let x90 = mul(r[89], r[19]);
    let x96 = mul(r[95], r[19]);
    let x103 = mul(r[102], r[19]);
    r[32] = x32;
    r[68] = x68;
    r[72] = x72;
    r[78] = x78;
    r[85] = x85;
    r[90] = x90;
    r[96] = x96;
    r[103] = x103;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 184] = r.first_chunk_mut().unwrap();
    let x37 = mul(r[4], r[36]);
    let x43 = mul(r[8], r[42]);
    let x51 = mul(r[5], r[50]);
    let x57 = mul(r[9], r[56]);
    let x39 = add(r[38], r[74]);
    let x28 = add(x37, x39);
    let x76 = sub(r[75], x37);
    let x44 = sub(r[18], r[78]);
    let x79 = sub(x44, x43);
    let x40 = sub(r[80], r[4]);
    let x81 = sub(x40, x37);
    let x53 = add(r[52], r[92]);
    let x93 = add(x51, x53);
    let x29 = sub(r[94], x51);
    let x58 = sub(r[20], r[96]);
    let x97 = sub(x58, x57);
    let x47 = add(r[46], r[5]);
    let x55 = add(r[69], r[100]);
    let x70 = add(x51, x47);
    let x101 = add(x55, x70);
    let x105 = inverse(x28);
    let x106 = mul(x81, x105);
    let x109 = inverse(x29);
    let x111 = mul(r[110], x109);
    let x115 = less(r[114], x111, x93);
    let x117 = mul(x101, x109);
    let x120 = less(r[118], x117, r[119]);
    let x54 = sub(r[98], r[5]);
    let x99 = sub(x54, x51);
    let x30 = less(x99, x117, x93);
    let x49 = add(r[32], r[9]);
    let x59 = sub(r[72], r[103]);
    let x73 = add(x57, x49);
    let x104 = add(x59, x73);
    let x121 = less(x104, x117, x97);
    let x122 = inverse(x30);
    let x123 = mul(x115, x122);
    let x34 = add(r[33], r[4]);
    let x41 = add(r[82], r[87]);
    let x83 = add(x37, x34);
    let x88 = add(x41, x83);
    let x107 = less(x88, x106, x76);
    let x113 = less(x107, x111, r[112]);
    let x31 = less(x113, x123, x120);
    let x35 = sub(r[8], r[17]);
    let x45 = add(r[85], r[90]);
    let x86 = add(x43, x35);
    let x91 = sub(x86, x45);
    let x108 = less(x91, x106, x79);
    let x116 = less(x108, x111, x97);
    let x124 = less(x116, x123, x121);
    let x125 = inverse(x31);
    let x126 = mul(x124, x125);
    let x127 = less(x121, x120, x126);
    let x128 = mul(x127, x122);
    let x130 = less(x97, r[129], x126);
    let x131 = less(x130, x93, x128);
    let x132 = mul(x131, x109);
    let x133 = less(x79, x76, x126);
    let x134 = mul(x133, x105);
    let x12 = sub(x134, x126);
    let x13 = sub(x128, x132);
    r[12] = x12;
    r[13] = x13;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[126] = x126;
    r[128] = x128;
    r[132] = x132;
    r[134] = x134;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 184] = r.first_chunk_mut().unwrap();
    let x136 = less(r[19], r[135], r[126]);
    let x138 = less(x136, r[137], r[128]);
    let x140 = less(x138, r[139], r[132]);
    let x142 = mul(x140, r[141]);
    let x144 = less(r[68], r[143], r[134]);
    let x146 = less(x144, r[145], r[126]);
    let x148 = mul(x146, r[147]);
    let x150 = more(r[21], r[149], r[132]);
    let x152 = mul(x150, r[151]);
    let x154 = less(r[17], r[153], r[134]);
    let x156 = less(x154, r[155], r[126]);
    let x158 = less(x156, r[157], x148);
    let x160 = mul(x158, r[159]);
    let x170 = mul(x160, r[169]);
    let x22 = sub(x170, r[16]);
    let x171 = sub(x148, r[126]);
    let x173 = mul(x171, r[172]);
    let x23 = sub(x173, r[17]);
    let x175 = mul(r[134], r[174]);
    let x24 = sub(x175, r[18]);
    let x176 = sub(x142, r[132]);
    let x178 = mul(x176, r[177]);
    let x25 = sub(x178, r[19]);
    let x180 = mul(r[128], r[179]);
    let x26 = sub(x180, r[20]);
    let x181 = add(r[132], x152);
    let x183 = mul(x181, r[182]);
    let x27 = sub(x183, r[21]);
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
}

fn moved(_: &mut [[f64; 1]]) {}
