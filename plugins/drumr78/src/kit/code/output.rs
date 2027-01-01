//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x54ced7261bbee5fd,
    order: &[(0, 0), (1, 1), (2, 2), (6, 6), (3, 3), (4, 4), (5, 5)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x60 = mul(r[59], r[57]);
    let x63 = more(r[16], r[62], r[58]);
    let x66 = mul(r[65], x63);
    let x74 = mul(r[70], r[17]);
    r[60] = x60;
    r[63] = x63;
    r[66] = x66;
    r[74] = x74;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x24 = add(r[23], r[4]);
    let x26 = sub(r[25], r[4]);
    let x28 = add(r[27], r[4]);
    let x29 = sub(r[17], r[8]);
    let x31 = mul(r[4], r[30]);
    let x33 = add(r[32], x31);
    let x34 = add(r[4], x31);
    let x35 = add(x28, x31);
    let x37 = mul(r[8], r[36]);
    let x38 = add(r[8], x37);
    let x39 = sub(r[5], x34);
    let x41 = sub(r[40], r[5]);
    let x42 = sub(x24, r[5]);
    let x44 = add(r[43], r[5]);
    let x45 = sub(x38, r[9]);
    let x46 = add(x29, r[9]);
    let x47 = add(x33, r[5]);
    let x49 = sub(r[48], r[5]);
    let x50 = sub(x42, r[5]);
    let x51 = add(x44, r[5]);
    let x52 = add(x37, r[9]);
    let x53 = add(x46, r[9]);
    let x61 = sub(x53, r[60]);
    let x20 = add(x47, r[64]);
    let x67 = sub(r[66], x52);
    let x73 = sub(x51, r[72]);
    let x75 = add(x61, r[74]);
    let x76 = inverse(x20);
    let x77 = mul(x50, x76);
    let x21 = less(x73, x77, x49);
    let x78 = more(x26, x77, x31);
    let x79 = less(x75, x77, x67);
    let x80 = mul(x39, x76);
    let x81 = less(x41, x80, x49);
    let x82 = more(x35, x80, x31);
    let x83 = less(x45, x80, x67);
    let x84 = inverse(x21);
    let x85 = mul(x81, x84);
    let x22 = less(x82, x85, x78);
    let x86 = less(x83, x85, x79);
    let x87 = inverse(x22);
    let x88 = mul(x86, x87);
    let x89 = less(x79, x78, x88);
    let x90 = mul(x89, x84);
    let x91 = less(x67, x49, x90);
    let x92 = more(x91, x31, x88);
    let x93 = mul(x92, x76);
    let x12 = sub(x93, x88);
    let x13 = sub(x93, x90);
    r[12] = x12;
    r[13] = x13;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[90] = x90;
    r[93] = x93;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x95 = more(r[17], r[94], r[90]);
    let x96 = mul(x95, r[68]);
    let x98 = more(r[63], r[97], r[93]);
    let x100 = mul(x98, r[99]);
    let x101 = add(r[58], x100);
    let x103 = mul(x101, r[102]);
    let x18 = sub(x103, r[16]);
    let x104 = add(r[90], x96);
    let x106 = mul(x104, r[105]);
    let x19 = sub(x106, r[17]);
    let x108 = sub(r[107], x96);
    r[18] = x18;
    r[19] = x19;
    r[108] = x108;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 109] = r.first_chunk_mut().unwrap();
    let x56 = add(r[55], r[54]);
    let x68 = inverse(x56);
    let x70 = mul(r[69], x68);
    let x72 = mul(x70, r[71]);
    r[68] = x68;
    r[70] = x70;
    r[72] = x72;
}
