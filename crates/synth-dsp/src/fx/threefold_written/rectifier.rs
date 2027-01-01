//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xc4b42d2e61b80071,
    order: &[(0, 0), (1, 1), (2, 2), (4, 4), (6, 5), (5, 6), (7, 3), (3, 7)],
    lists: [sample, round, end, moved],
};

fn sample(_: &mut [[f64; 2]]) {}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 144] = r.first_chunk_mut().unwrap();
    let x31 = add(r[30], r[6]);
    let x33 = mul(r[6], r[32]);
    let x34 = add(r[6], x33);
    let x35 = add(x31, x33);
    let x37 = mul(r[12], r[36]);
    let x38 = add(r[12], x37);
    let x39 = add(r[6], r[7]);
    let x40 = add(x35, r[7]);
    let x41 = add(r[12], r[13]);
    let x42 = add(x38, r[13]);
    let x44 = mul(r[7], r[43]);
    let x45 = add(r[7], x44);
    let x46 = add(x40, x44);
    let x48 = mul(r[13], r[47]);
    let x49 = add(x42, x48);
    let x54 = add(r[24], r[14]);
    let x56 = mul(r[8], r[55]);
    let x60 = sub(r[59], x56);
    let x62 = add(r[61], x56);
    let x64 = mul(r[14], r[63]);
    let x66 = sub(x64, x41);
    let x68 = add(r[67], r[9]);
    let x69 = sub(r[8], r[9]);
    let x71 = sub(x54, r[15]);
    let x74 = mul(r[9], r[73]);
    let x75 = add(x68, x74);
    let x76 = sub(x69, x74);
    let x26 = add(x62, x74);
    let x78 = mul(r[15], r[77]);
    let x79 = sub(x71, x78);
    let x80 = add(x66, x78);
    let x82 = add(r[81], r[10]);
    let x85 = mul(r[10], r[84]);
    let x87 = add(r[86], x85);
    let x88 = add(r[10], x85);
    let x89 = add(x82, x85);
    let x91 = mul(r[16], r[90]);
    let x92 = add(r[16], x91);
    let x94 = add(x89, r[93]);
    let x95 = add(x46, r[93]);
    let x99 = more(x49, x34, r[96]);
    let x100 = less(x80, r[6], r[96]);
    let x101 = more(x99, x45, r[97]);
    let x102 = less(x100, r[7], r[97]);
    let x103 = less(x102, x60, r[98]);
    let x104 = more(x79, r[8], r[98]);
    let x105 = inverse(x26);
    let x106 = mul(x76, x105);
    let x107 = mul(x106, x39);
    let x108 = more(x75, x106, x74);
    let x109 = less(x104, x106, x103);
    let x111 = mul(x108, r[110]);
    let x27 = less(r[112], x111, x87);
    let x113 = mul(x111, x85);
    let x114 = more(x109, x111, x91);
    let x115 = inverse(x27);
    let x116 = mul(x88, x115);
    let x28 = less(r[93], x116, x107);
    let x117 = more(x94, x116, x113);
    let x118 = more(x92, x116, x114);
    let x119 = inverse(x28);
    let x120 = mul(x95, x119);
    let x29 = less(r[93], x120, x117);
    let x121 = more(x101, x120, x118);
    let x122 = inverse(x29);
    let x123 = mul(x121, x122);
    let x124 = more(x118, x117, x123);
    let x125 = mul(x124, x119);
    let x126 = more(x114, x107, x125);
    let x127 = more(x126, x113, x123);
    let x128 = mul(x127, x115);
    let x129 = more(x91, x87, x128);
    let x130 = more(x129, x85, x123);
    let x132 = mul(x130, r[131]);
    let x133 = less(x103, x39, x125);
    let x134 = less(x133, x74, x132);
    let x135 = mul(x134, x105);
    let x18 = add(r[96], x125);
    let x19 = add(r[97], x125);
    let x20 = sub(r[98], x135);
    let x136 = add(x132, x135);
    let x21 = sub(r[137], x136);
    let x22 = add(x128, x123);
    r[18] = x18;
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[123] = x123;
    r[132] = x132;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 144] = r.first_chunk_mut().unwrap();
    let x139 = mul(r[132], r[138]);
    let x140 = add(x139, r[24]);
    let x25 = sub(r[141], x140);
    let x143 = sub(r[142], r[123]);
    r[25] = x25;
    r[143] = x143;
}

fn moved(_: &mut [[f64; 2]]) {}
