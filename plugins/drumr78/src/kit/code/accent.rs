//! Made from `../swell.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x60e317a29a7c1516,
    order: &[(0, 0), (8, 8), (9, 9), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (10, 10), (11, 11)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x77 = mul(r[76], r[51]);
    let x80 = less(r[0], r[79], r[52]);
    let x87 = mul(r[83], x80);
    r[77] = x77;
    r[80] = x80;
    r[87] = x87;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x9 = add(r[8], r[6]);
    let x11 = add(r[10], r[6]);
    let x12 = add(r[0], r[7]);
    let x13 = add(r[1], r[7]);
    let x18 = add(r[17], r[15]);
    let x20 = mul(r[15], r[19]);
    let x22 = add(r[21], x20);
    let x23 = add(r[15], x20);
    let x24 = add(x18, x20);
    let x26 = mul(r[16], r[25]);
    let x27 = add(r[16], x26);
    let x39 = add(r[38], r[36]);
    let x42 = mul(r[36], r[41]);
    let x44 = add(r[43], x42);
    let x45 = add(r[36], x42);
    let x46 = add(x39, x42);
    let x48 = mul(r[37], r[47]);
    let x49 = add(r[37], x48);
    let x58 = sub(x24, r[57]);
    let x67 = sub(x58, r[66]);
    let x75 = sub(x44, r[74]);
    let x78 = sub(x49, r[77]);
    let x86 = sub(x9, r[85]);
    let x88 = add(x12, r[87]);
    let x89 = inverse(x86);
    let x90 = mul(r[6], x89);
    let x91 = less(x11, x90, r[6]);
    let x92 = less(x13, x90, x88);
    let x93 = inverse(x91);
    let x95 = mul(r[94], x93);
    let x97 = less(x22, x95, r[96]);
    let x98 = more(x26, x95, x92);
    let x99 = inverse(x97);
    let x100 = mul(x23, x99);
    let x101 = less(x67, x100, x20);
    let x102 = less(x27, x100, x98);
    let x103 = inverse(x101);
    let x104 = mul(r[72], x103);
    let x105 = less(x75, x104, r[69]);
    let x106 = less(x48, x104, x102);
    let x107 = inverse(x105);
    let x108 = mul(x45, x107);
    let x109 = less(x46, x108, x42);
    let x110 = less(x78, x108, x106);
    let x111 = inverse(x109);
    let x112 = mul(x110, x111);
    let x113 = less(x106, x42, x112);
    let x114 = mul(x113, x107);
    let x115 = less(x102, r[69], x114);
    let x116 = mul(x115, x103);
    let x117 = less(x98, x20, x116);
    let x118 = mul(x117, x99);
    let x120 = more(x92, r[119], x118);
    let x121 = mul(x120, x93);
    let x122 = less(x88, r[6], x121);
    let x123 = mul(x122, x89);
    let x135 = add(x123, x121);
    let x137 = sub(r[136], x135);
    let x138 = add(x118, x116);
    let x140 = sub(r[139], x138);
    let x141 = add(x114, x112);
    let x143 = sub(r[142], x141);
    r[86] = x86;
    r[91] = x91;
    r[97] = x97;
    r[101] = x101;
    r[105] = x105;
    r[109] = x109;
    r[112] = x112;
    r[121] = x121;
    r[123] = x123;
    r[137] = x137;
    r[140] = x140;
    r[143] = x143;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x125 = more(r[80], r[124], r[123]);
    let x126 = mul(x125, r[81]);
    let x144 = add(x126, r[123]);
    let x146 = mul(x144, r[145]);
    let x147 = sub(x146, r[0]);
    let x149 = mul(r[121], r[148]);
    let x150 = sub(x149, r[1]);
    r[147] = x147;
    r[150] = x150;
}
