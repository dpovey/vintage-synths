//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x5bee60ac17a5190f,
    order: &[(0, 0), (4, 3), (5, 6), (2, 2), (9, 10), (10, 9), (1, 1), (3, 4), (6, 5), (7, 7), (8, 8)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 129] = r.first_chunk_mut().unwrap();
    let x54 = more(r[0], r[53], r[31]);
    let x56 = more(r[2], r[55], r[2]);
    let x60 = mul(r[59], x56);
    let x62 = more(r[1], r[40], r[33]);
    let x63 = mul(r[48], r[33]);
    let x68 = more(x62, r[66], x54);
    let x71 = mul(r[69], x54);
    let x78 = mul(r[74], x68);
    let x103 = mul(r[11], r[33]);
    r[54] = x54;
    r[56] = x56;
    r[60] = x60;
    r[63] = x63;
    r[68] = x68;
    r[71] = x71;
    r[78] = x78;
    r[103] = x103;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 129] = r.first_chunk_mut().unwrap();
    let x20 = add(r[19], r[17]);
    let x22 = mul(r[17], r[21]);
    let x24 = add(r[23], x22);
    let x25 = add(r[17], x22);
    let x26 = add(x20, x22);
    let x28 = mul(r[18], r[27]);
    let x29 = add(r[1], x28);
    let x30 = add(r[18], x28);
    let x58 = add(x26, r[57]);
    let x61 = add(x30, r[60]);
    let x64 = add(x29, r[63]);
    let x72 = sub(r[71], x64);
    let x77 = add(x24, r[76]);
    let x79 = add(x72, r[78]);
    let x80 = inverse(x77);
    let x81 = mul(x25, x80);
    let x82 = less(x58, x81, x22);
    let x83 = more(x61, x81, x79);
    let x84 = inverse(x82);
    let x85 = mul(x83, x84);
    let x86 = more(x79, x22, x85);
    let x87 = mul(x86, x80);
    let x112 = sub(x87, x85);
    r[77] = x77;
    r[82] = x82;
    r[85] = x85;
    r[87] = x87;
    r[112] = x112;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 129] = r.first_chunk_mut().unwrap();
    let x89 = less(r[68], r[88], r[87]);
    let x90 = mul(x89, r[73]);
    let x91 = more(r[54], r[38], x90);
    let x92 = mul(x91, r[65]);
    let x94 = more(r[56], r[93], r[85]);
    let x96 = mul(x94, r[95]);
    let x98 = less(r[2], r[97], r[85]);
    let x100 = more(x98, r[99], x96);
    let x102 = mul(x100, r[101]);
    let x104 = more(r[103], r[3], x92);
    let x105 = more(x104, r[9], x90);
    let x107 = mul(x105, r[106]);
    let x108 = mul(r[5], x92);
    let x109 = more(x108, r[3], x90);
    let x111 = mul(x109, r[110]);
    let x113 = sub(r[31], x111);
    let x115 = mul(x113, r[114]);
    let x116 = sub(x115, r[0]);
    let x117 = add(x107, r[87]);
    let x119 = mul(x117, r[118]);
    let x120 = add(x119, r[1]);
    let x122 = sub(r[121], x120);
    let x123 = add(x96, x102);
    let x125 = mul(x123, r[124]);
    let x126 = add(x125, r[2]);
    let x128 = sub(r[127], x126);
    r[90] = x90;
    r[102] = x102;
    r[116] = x116;
    r[122] = x122;
    r[128] = x128;
}
