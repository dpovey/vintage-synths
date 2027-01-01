//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xe4e21fffe9b87064,
    order: &[(0, 0), (6, 6), (7, 7), (2, 2), (1, 1), (3, 3), (4, 4), (5, 5)],
    lists: [sample, round, end, sample],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x44 = less(r[0], r[43], r[41]);
    let x48 = mul(r[47], r[1]);
    let x53 = mul(r[52], r[2]);
    let x61 = mul(r[57], x44);
    let x64 = mul(r[63], r[42]);
    let x67 = mul(r[66], r[42]);
    r[44] = x44;
    r[48] = x48;
    r[53] = x53;
    r[61] = x61;
    r[64] = x64;
    r[67] = x67;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x10 = add(r[9], r[7]);
    let x11 = sub(r[1], r[8]);
    let x12 = add(r[2], r[8]);
    let x14 = mul(r[7], r[13]);
    let x16 = add(r[15], x14);
    let x17 = add(r[7], x14);
    let x18 = add(x10, x14);
    let x20 = mul(r[8], r[19]);
    let x21 = add(r[0], x20);
    let x22 = add(x12, x20);
    let x26 = sub(r[24], x17);
    let x27 = sub(r[7], r[24]);
    let x29 = add(r[28], r[24]);
    let x30 = sub(x22, r[25]);
    let x31 = add(x11, r[25]);
    let x33 = mul(r[24], r[32]);
    let x34 = add(x16, x33);
    let x35 = sub(x27, x33);
    let x36 = add(x29, x33);
    let x38 = mul(r[25], r[37]);
    let x39 = add(x21, x38);
    let x40 = add(x31, x38);
    let x46 = add(x36, r[45]);
    let x49 = add(x40, r[48]);
    let x51 = add(x18, r[50]);
    let x54 = add(x30, r[53]);
    let x60 = sub(x34, r[59]);
    let x62 = add(x39, r[61]);
    let x65 = add(x62, r[64]);
    let x68 = sub(x49, r[67]);
    let x69 = inverse(x60);
    let x70 = mul(x35, x69);
    let x71 = more(x46, x70, x33);
    let x72 = less(r[7], x70, x14);
    let x73 = more(x68, x70, x65);
    let x74 = mul(x26, x69);
    let x75 = less(r[24], x74, x33);
    let x76 = more(x51, x74, x14);
    let x77 = more(x54, x74, x65);
    let x78 = inverse(x71);
    let x79 = mul(x75, x78);
    let x80 = less(x76, x79, x72);
    let x81 = more(x77, x79, x73);
    let x82 = inverse(x80);
    let x83 = mul(x81, x82);
    let x84 = more(x73, x72, x83);
    let x85 = mul(x84, x78);
    let x86 = less(x65, x33, x85);
    let x87 = less(x86, x14, x83);
    let x88 = mul(x87, x69);
    let x100 = add(x88, x83);
    let x102 = sub(r[101], x100);
    let x103 = add(x88, x85);
    let x105 = sub(r[104], x103);
    r[60] = x60;
    r[71] = x71;
    r[80] = x80;
    r[83] = x83;
    r[85] = x85;
    r[88] = x88;
    r[102] = x102;
    r[105] = x105;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x90 = more(r[44], r[89], r[88]);
    let x91 = mul(x90, r[55]);
    let x93 = more(r[2], r[92], r[83]);
    let x95 = mul(x93, r[94]);
    let x97 = more(r[1], r[96], r[85]);
    let x99 = mul(x97, r[98]);
    let x106 = add(x91, r[88]);
    let x108 = mul(x106, r[107]);
    let x109 = sub(x108, r[0]);
    let x110 = add(r[85], x99);
    let x112 = mul(x110, r[111]);
    let x113 = sub(x112, r[1]);
    let x114 = add(r[83], x95);
    let x116 = mul(x114, r[115]);
    let x117 = sub(x116, r[2]);
    r[109] = x109;
    r[113] = x113;
    r[117] = x117;
}
