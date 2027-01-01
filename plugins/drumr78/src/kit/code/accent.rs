//! Made from `../swell.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x94282f96d1e173bd,
    order: &[(0, 0), (8, 8), (9, 9), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (10, 10), (11, 11)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x92 = mul(r[91], r[66]);
    let x95 = less(r[16], r[94], r[67]);
    let x101 = mul(r[98], x95);
    r[92] = x92;
    r[95] = x95;
    r[101] = x101;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[4]);
    let x32 = add(r[31], r[4]);
    let x33 = add(r[16], r[8]);
    let x34 = add(r[17], r[8]);
    let x36 = add(r[35], r[5]);
    let x38 = mul(r[5], r[37]);
    let x40 = add(r[39], x38);
    let x41 = add(r[5], x38);
    let x42 = add(x36, x38);
    let x44 = mul(r[9], r[43]);
    let x45 = add(r[9], x44);
    let x54 = add(r[53], r[6]);
    let x57 = mul(r[6], r[56]);
    let x59 = add(r[58], x57);
    let x60 = add(r[6], x57);
    let x61 = add(x54, x57);
    let x63 = mul(r[10], r[62]);
    let x64 = add(r[10], x63);
    let x73 = sub(x42, r[72]);
    let x82 = sub(x73, r[81]);
    let x90 = sub(x59, r[89]);
    let x93 = sub(x64, r[92]);
    let x20 = sub(x30, r[100]);
    let x102 = add(x33, r[101]);
    let x103 = inverse(x20);
    let x104 = mul(r[4], x103);
    let x21 = less(x32, x104, r[4]);
    let x105 = less(x34, x104, x102);
    let x106 = inverse(x21);
    let x108 = mul(r[107], x106);
    let x22 = less(x40, x108, r[109]);
    let x110 = more(x44, x108, x105);
    let x111 = inverse(x22);
    let x112 = mul(x41, x111);
    let x23 = less(x82, x112, x38);
    let x113 = less(x45, x112, x110);
    let x114 = inverse(x23);
    let x115 = mul(r[87], x114);
    let x24 = less(x90, x115, r[84]);
    let x116 = less(x63, x115, x113);
    let x117 = inverse(x24);
    let x118 = mul(x60, x117);
    let x25 = less(x61, x118, x57);
    let x119 = less(x93, x118, x116);
    let x120 = inverse(x25);
    let x121 = mul(x119, x120);
    let x122 = less(x116, x57, x121);
    let x123 = mul(x122, x117);
    let x124 = less(x113, r[84], x123);
    let x125 = mul(x124, x114);
    let x126 = less(x110, x38, x125);
    let x127 = mul(x126, x111);
    let x129 = more(x105, r[128], x127);
    let x130 = mul(x129, x106);
    let x131 = less(x102, r[4], x130);
    let x132 = mul(x131, x103);
    let x144 = add(x132, x130);
    let x12 = sub(r[145], x144);
    let x146 = add(x127, x125);
    let x13 = sub(r[147], x146);
    let x148 = add(x123, x121);
    let x14 = sub(r[149], x148);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[121] = x121;
    r[130] = x130;
    r[132] = x132;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x134 = more(r[95], r[133], r[132]);
    let x135 = mul(x134, r[96]);
    let x150 = add(x135, r[132]);
    let x152 = mul(x150, r[151]);
    let x18 = sub(x152, r[16]);
    let x154 = mul(r[130], r[153]);
    let x19 = sub(x154, r[17]);
    r[18] = x18;
    r[19] = x19;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x28 = add(r[27], r[26]);
    let x48 = add(r[47], r[46]);
    let x50 = add(r[49], r[46]);
    let x52 = add(x50, r[51]);
    let x68 = inverse(x48);
    let x70 = mul(r[69], x68);
    let x72 = mul(x70, r[71]);
    let x74 = mul(x70, r[46]);
    let x75 = mul(r[46], x68);
    let x77 = mul(x75, r[76]);
    let x78 = less(x52, x75, r[46]);
    let x79 = inverse(x78);
    let x80 = mul(x74, x79);
    let x81 = mul(x80, x77);
    let x84 = mul(x80, r[83]);
    let x86 = mul(r[85], x79);
    let x87 = mul(x86, x77);
    let x89 = mul(x86, r[88]);
    let x96 = inverse(x28);
    let x98 = mul(r[97], x96);
    let x100 = mul(x98, r[99]);
    r[72] = x72;
    r[81] = x81;
    r[84] = x84;
    r[87] = x87;
    r[89] = x89;
    r[96] = x96;
    r[98] = x98;
    r[100] = x100;
}
