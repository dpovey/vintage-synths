//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x181f9f83304aa1fb,
    order: &[(3, 3), (6, 6), (8, 8), (0, 0), (1, 1), (2, 2), (5, 5), (7, 7), (4, 4), (9, 9)],
    lists: [sample, round, end, sample],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
    let x4 = add(r[3], r[1]);
    let x6 = mul(r[1], r[5]);
    let x7 = add(r[1], x6);
    let x8 = add(x4, x6);
    let x10 = mul(r[2], r[9]);
    let x11 = add(r[2], x10);
    let x15 = add(x8, r[13]);
    let x17 = add(r[16], r[13]);
    let x18 = sub(x11, r[14]);
    let x23 = add(r[22], r[20]);
    let x26 = mul(r[20], r[25]);
    let x27 = add(r[20], x26);
    let x28 = add(x23, x26);
    let x30 = mul(r[21], r[29]);
    let x31 = add(r[21], x30);
    let x35 = add(x28, r[33]);
    let x36 = add(x17, r[33]);
    let x37 = sub(x31, r[34]);
    let x38 = add(r[14], r[34]);
    let x43 = add(r[42], r[40]);
    let x46 = mul(r[40], r[45]);
    let x47 = add(r[40], x46);
    let x48 = add(x43, x46);
    let x50 = mul(r[41], r[49]);
    let x51 = add(r[41], x50);
    let x55 = add(x48, r[53]);
    let x56 = add(x36, r[53]);
    let x57 = sub(x51, r[54]);
    let x58 = add(x38, r[54]);
    let x64 = add(x56, r[63]);
    let x66 = sub(r[65], r[13]);
    let x68 = sub(r[67], r[13]);
    let x70 = add(x15, r[69]);
    let x72 = add(x35, r[71]);
    let x73 = more(x18, x7, r[59]);
    let x74 = more(x37, x27, r[60]);
    let x75 = more(x57, x47, r[61]);
    let x76 = inverse(x70);
    let x77 = mul(x66, x76);
    let x78 = less(x64, x77, x68);
    let x79 = less(x58, x77, x73);
    let x80 = inverse(x72);
    let x81 = mul(r[33], x80);
    let x82 = less(x78, x81, r[33]);
    let x83 = more(x79, x81, x74);
    let x84 = inverse(x82);
    let x85 = mul(r[53], x84);
    let x86 = less(x55, x85, r[53]);
    let x87 = more(x75, x85, x83);
    let x88 = inverse(x86);
    let x89 = mul(x87, x88);
    let x90 = more(x83, r[53], x89);
    let x91 = mul(x90, x84);
    let x92 = more(x74, r[33], x91);
    let x93 = mul(x92, x80);
    let x94 = less(x73, x68, x91);
    let x95 = mul(x94, x76);
    let x106 = sub(r[59], x95);
    let x107 = sub(x95, x91);
    let x108 = sub(r[60], x93);
    let x109 = sub(x93, x91);
    let x110 = sub(r[61], x89);
    let x111 = sub(x89, x91);
    r[70] = x70;
    r[72] = x72;
    r[82] = x82;
    r[86] = x86;
    r[89] = x89;
    r[91] = x91;
    r[93] = x93;
    r[95] = x95;
    r[106] = x106;
    r[107] = x107;
    r[108] = x108;
    r[109] = x109;
    r[110] = x110;
    r[111] = x111;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
    let x97 = mul(r[96], r[93]);
    let x99 = mul(x97, r[98]);
    let x101 = mul(r[100], r[91]);
    let x103 = more(x101, r[102], r[95]);
    let x105 = mul(x103, r[104]);
    let x113 = sub(r[112], x105);
    let x115 = sub(r[114], x99);
    r[113] = x113;
    r[115] = x115;
}
