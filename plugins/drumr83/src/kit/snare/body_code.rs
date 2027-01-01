//! Made from `snare.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x844b14bf98e97b5d,
    order: &[(0, 0), (7, 8), (1, 1), (2, 2), (3, 3), (4, 4), (8, 7), (5, 5), (10, 9), (9, 10), (6, 6), (12, 11), (11, 12)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x106 = mul(r[105], r[101]);
    let x109 = mul(r[108], r[102]);
    let x112 = mul(r[111], r[103]);
    let x115 = mul(r[114], r[104]);
    r[106] = x106;
    r[109] = x109;
    r[112] = x112;
    r[115] = x115;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x41 = add(r[40], r[8]);
    let x42 = add(x41, r[9]);
    let x43 = sub(r[16], r[17]);
    let x47 = mul(r[10], r[46]);
    let x49 = add(r[48], x47);
    let x53 = mul(r[18], r[52]);
    let x54 = sub(r[32], x53);
    let x57 = sub(r[10], r[11]);
    let x59 = add(r[58], r[11]);
    let x61 = sub(r[19], r[18]);
    let x63 = mul(r[11], r[62]);
    let x36 = add(x49, x63);
    let x64 = sub(x57, x63);
    let x65 = add(x59, x63);
    let x67 = mul(r[19], r[66]);
    let x68 = sub(x54, x67);
    let x69 = add(x61, x67);
    let x71 = add(r[70], r[12]);
    let x72 = add(x71, r[13]);
    let x73 = sub(r[20], r[21]);
    let x77 = mul(r[14], r[76]);
    let x79 = add(r[78], x77);
    let x83 = mul(r[22], r[82]);
    let x84 = sub(r[33], x83);
    let x87 = sub(r[14], r[15]);
    let x89 = add(r[88], r[15]);
    let x91 = sub(r[23], r[22]);
    let x93 = mul(r[15], r[92]);
    let x38 = add(x79, x93);
    let x94 = sub(x87, x93);
    let x95 = add(x89, x93);
    let x97 = mul(r[23], r[96]);
    let x98 = sub(x84, x97);
    let x99 = add(x91, x97);
    let x107 = sub(x43, r[106]);
    let x110 = sub(x68, r[109]);
    let x113 = sub(x73, r[112]);
    let x116 = sub(x98, r[115]);
    let x117 = inverse(x36);
    let x118 = mul(x64, x117);
    let x119 = more(x65, x118, x63);
    let x120 = less(x69, x118, x110);
    let x122 = mul(x42, r[121]);
    let x37 = less(r[123], x122, x119);
    let x124 = less(x107, x122, x120);
    let x125 = inverse(x37);
    let x126 = inverse(x38);
    let x127 = mul(x94, x126);
    let x128 = more(x95, x127, x93);
    let x129 = less(x99, x127, x116);
    let x131 = mul(x72, r[130]);
    let x39 = less(r[132], x131, x128);
    let x133 = less(x113, x131, x129);
    let x134 = inverse(x39);
    let x135 = mul(x133, x134);
    let x136 = less(x129, x128, x135);
    let x29 = mul(x136, r[137]);
    let x138 = more(x116, x93, x135);
    let x30 = mul(x138, x126);
    let x139 = mul(x124, x125);
    let x140 = less(x120, x119, x139);
    let x25 = mul(x140, r[141]);
    let x142 = more(x110, x63, x139);
    let x26 = mul(x142, x117);
    let x24 = sub(r[149], x25);
    let x27 = sub(x26, x139);
    let x28 = sub(r[150], x29);
    let x31 = sub(x30, x135);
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
    r[47] = x47;
    r[53] = x53;
    r[77] = x77;
    r[83] = x83;
    r[135] = x135;
    r[139] = x139;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x50 = add(r[10], r[47]);
    let x55 = add(r[18], r[53]);
    let x56 = sub(r[11], x50);
    let x60 = sub(x55, r[19]);
    let x75 = add(x60, r[22]);
    let x80 = add(r[14], r[77]);
    let x85 = add(x75, r[83]);
    let x86 = sub(r[15], x80);
    let x90 = sub(x85, r[23]);
    let x143 = less(x90, x56, r[26]);
    let x144 = less(x143, x86, r[30]);
    let x145 = more(x144, r[11], r[139]);
    let x146 = more(x145, r[15], r[135]);
    let x148 = mul(x146, r[147]);
    let x152 = mul(r[26], r[151]);
    let x34 = sub(x152, r[32]);
    let x154 = mul(r[30], r[153]);
    let x35 = sub(x154, r[33]);
    r[34] = x34;
    r[35] = x35;
    r[148] = x148;
}

fn moved(_: &mut [[f64; 1]]) {}
