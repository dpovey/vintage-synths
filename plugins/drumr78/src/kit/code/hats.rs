//! Made from `../tones.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x26acc594d6299385,
    order: &[(7, 6), (1, 1), (2, 2), (3, 4), (4, 3), (10, 10), (9, 9), (0, 0), (8, 7), (6, 8), (5, 5)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x6 = sub(r[1], r[3]);
    let x7 = add(x6, r[4]);
    let x8 = sub(r[5], r[4]);
    let x29 = more(r[0], r[28], r[26]);
    let x31 = less(r[0], r[30], r[27]);
    let x33 = more(x31, r[32], x29);
    let x37 = mul(r[36], x33);
    let x42 = more(x8, r[41], r[5]);
    let x52 = mul(r[45], x42);
    let x55 = mul(r[54], r[25]);
    let x58 = less(r[2], r[57], r[25]);
    let x60 = mul(r[59], x58);
    let x66 = mul(r[63], x58);
    r[7] = x7;
    r[29] = x29;
    r[33] = x33;
    r[37] = x37;
    r[42] = x42;
    r[52] = x52;
    r[55] = x55;
    r[58] = x58;
    r[60] = x60;
    r[66] = x66;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x13 = add(r[12], r[10]);
    let x14 = sub(r[7], r[11]);
    let x16 = mul(r[10], r[15]);
    let x18 = add(r[17], x16);
    let x20 = mul(r[11], r[19]);
    let x21 = add(r[1], x20);
    let x35 = add(x18, r[34]);
    let x38 = add(x21, r[37]);
    let x53 = sub(x14, r[52]);
    let x56 = sub(x53, r[55]);
    let x61 = add(x38, r[60]);
    let x67 = sub(x56, r[66]);
    let x71 = less(x35, r[70], x13);
    let x72 = more(x61, r[70], x67);
    let x73 = inverse(x71);
    let x74 = mul(x72, x73);
    let x107 = sub(r[106], x74);
    r[13] = x13;
    r[67] = x67;
    r[71] = x71;
    r[74] = x74;
    r[107] = x107;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 137] = r.first_chunk_mut().unwrap();
    let x75 = more(r[67], r[13], r[74]);
    let x76 = mul(x75, r[68]);
    let x78 = less(r[58], r[77], x76);
    let x80 = mul(x78, r[79]);
    let x82 = less(r[42], r[81], x80);
    let x84 = less(x82, r[83], x76);
    let x85 = mul(x84, r[43]);
    let x87 = more(r[5], r[86], x85);
    let x89 = mul(x87, r[88]);
    let x91 = more(r[33], r[90], r[74]);
    let x93 = mul(x91, r[92]);
    let x95 = more(r[29], r[94], x93);
    let x97 = less(x95, r[96], r[74]);
    let x99 = mul(x97, r[98]);
    let x101 = mul(r[100], x80);
    let x103 = more(x101, r[102], x76);
    let x105 = mul(x103, r[104]);
    let x108 = add(x99, x93);
    let x110 = mul(x108, r[109]);
    let x111 = add(x110, r[0]);
    let x113 = sub(r[112], x111);
    let x114 = sub(r[74], x105);
    let x116 = mul(x114, r[115]);
    let x117 = sub(x116, r[1]);
    let x119 = mul(x76, r[118]);
    let x120 = sub(x119, r[2]);
    let x121 = add(r[25], x105);
    let x123 = mul(x121, r[122]);
    let x124 = sub(x123, r[3]);
    let x125 = add(x105, x85);
    let x127 = mul(x125, r[126]);
    let x128 = add(x127, r[4]);
    let x130 = sub(r[129], x128);
    let x131 = add(x85, x89);
    let x133 = mul(x131, r[132]);
    let x134 = sub(x133, r[5]);
    let x136 = sub(r[135], x89);
    r[93] = x93;
    r[113] = x113;
    r[117] = x117;
    r[120] = x120;
    r[124] = x124;
    r[130] = x130;
    r[134] = x134;
    r[136] = x136;
}
