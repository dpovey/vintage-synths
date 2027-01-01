//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x5056a067ed2619bc,
    order: &[(11, 1), (4, 3), (0, 0), (9, 9), (1, 11), (10, 10), (3, 4), (2, 2), (5, 5), (6, 7), (7, 6), (8, 8)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 139] = r.first_chunk_mut().unwrap();
    let x4 = add(r[0], r[1]);
    let x5 = add(r[1], r[3]);
    let x39 = less(r[2], r[38], r[29]);
    let x41 = mul(r[40], x39);
    let x44 = more(r[3], r[43], r[30]);
    let x46 = mul(r[45], x44);
    let x56 = more(r[0], r[49], r[32]);
    let x57 = less(x56, r[52], r[31]);
    let x64 = mul(r[60], x57);
    r[4] = x4;
    r[5] = x5;
    r[39] = x39;
    r[41] = x41;
    r[44] = x44;
    r[46] = x46;
    r[57] = x57;
    r[64] = x64;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 139] = r.first_chunk_mut().unwrap();
    let x13 = add(r[12], r[10]);
    let x15 = sub(r[14], r[10]);
    let x17 = add(r[16], r[10]);
    let x18 = sub(r[5], r[11]);
    let x20 = mul(r[10], r[19]);
    let x22 = add(r[21], x20);
    let x23 = add(r[10], x20);
    let x24 = add(x17, x20);
    let x26 = mul(r[11], r[25]);
    let x27 = add(r[4], x26);
    let x28 = add(r[11], x26);
    let x42 = sub(x18, r[41]);
    let x47 = add(x42, r[46]);
    let x63 = sub(x22, r[62]);
    let x65 = add(x27, r[64]);
    let x67 = less(x13, r[66], x63);
    let x69 = more(x15, r[68], x20);
    let x71 = more(x47, r[70], x65);
    let x73 = more(x23, r[72], x63);
    let x75 = more(x24, r[74], x20);
    let x77 = more(x28, r[76], x65);
    let x78 = inverse(x67);
    let x79 = mul(x73, x78);
    let x80 = more(x75, x79, x69);
    let x81 = more(x77, x79, x71);
    let x82 = inverse(x80);
    let x83 = mul(x81, x82);
    let x84 = less(x71, x69, x83);
    let x85 = mul(x84, x78);
    let x121 = sub(x85, x83);
    r[20] = x20;
    r[63] = x63;
    r[65] = x65;
    r[67] = x67;
    r[80] = x80;
    r[83] = x83;
    r[85] = x85;
    r[121] = x121;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 139] = r.first_chunk_mut().unwrap();
    let x86 = more(r[65], r[63], r[85]);
    let x87 = less(x86, r[20], r[83]);
    let x89 = mul(x87, r[88]);
    let x91 = less(r[57], r[90], r[85]);
    let x92 = mul(x91, r[58]);
    let x99 = less(r[44], r[98], x89);
    let x101 = mul(x99, r[100]);
    let x103 = more(r[30], r[102], x101);
    let x105 = mul(x103, r[104]);
    let x107 = more(r[39], r[106], x89);
    let x109 = mul(x107, r[108]);
    let x122 = sub(x92, r[85]);
    let x124 = mul(x122, r[123]);
    let x125 = sub(x124, r[0]);
    let x126 = add(x89, r[85]);
    let x128 = mul(x126, r[127]);
    let x129 = add(x128, r[1]);
    let x131 = sub(r[130], x129);
    let x133 = mul(x109, r[132]);
    let x134 = sub(x133, r[2]);
    let x135 = sub(x101, x89);
    let x137 = mul(x135, r[136]);
    let x138 = sub(x137, r[3]);
    r[105] = x105;
    r[125] = x125;
    r[131] = x131;
    r[134] = x134;
    r[138] = x138;
}
