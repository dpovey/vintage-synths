//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x320dd9075f4a0c29,
    order: &[(5, 5), (0, 0), (4, 6), (7, 8), (6, 7), (3, 4), (8, 3), (1, 1), (2, 2)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 125] = r.first_chunk_mut().unwrap();
    let x34 = add(r[17], r[18]);
    let x35 = sub(r[20], r[18]);
    let x36 = add(x35, r[21]);
    let x37 = sub(r[22], r[21]);
    let x38 = add(x37, r[23]);
    let x45 = mul(r[44], r[43]);
    let x48 = less(r[19], r[47], x36);
    let x50 = more(r[23], r[49], x38);
    let x52 = more(x50, r[51], x48);
    let x54 = more(x52, r[53], x34);
    let x58 = mul(r[57], x54);
    r[34] = x34;
    r[36] = x36;
    r[38] = x38;
    r[45] = x45;
    r[48] = x48;
    r[54] = x54;
    r[58] = x58;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 125] = r.first_chunk_mut().unwrap();
    let x40 = add(r[39], r[4]);
    let x32 = add(r[41], r[4]);
    let x42 = sub(r[8], r[16]);
    let x46 = sub(x42, r[45]);
    let x56 = add(x40, r[55]);
    let x59 = sub(r[58], r[8]);
    let x60 = inverse(x32);
    let x61 = mul(r[4], x60);
    let x33 = less(x56, x61, r[4]);
    let x62 = more(x59, x61, x46);
    let x63 = inverse(x33);
    let x64 = mul(x62, x63);
    let x65 = more(x46, r[4], x64);
    let x66 = mul(x65, x60);
    let x12 = sub(x64, x66);
    r[12] = x12;
    r[32] = x32;
    r[33] = x33;
    r[64] = x64;
    r[66] = x66;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 125] = r.first_chunk_mut().unwrap();
    let x68 = more(r[54], r[67], r[64]);
    let x70 = mul(x68, r[69]);
    let x72 = less(r[34], r[71], r[64]);
    let x74 = more(x72, r[73], x70);
    let x76 = mul(x74, r[75]);
    let x78 = more(r[48], r[77], x70);
    let x80 = less(x78, r[79], x76);
    let x82 = mul(x80, r[81]);
    let x84 = less(r[38], r[83], x76);
    let x86 = less(x84, r[85], x82);
    let x88 = mul(x86, r[87]);
    let x90 = more(r[36], r[89], x70);
    let x92 = less(x90, r[91], x76);
    let x94 = less(x92, r[93], x82);
    let x96 = mul(x94, r[95]);
    let x101 = sub(r[43], r[66]);
    let x103 = mul(x101, r[102]);
    let x24 = sub(x103, r[16]);
    let x105 = mul(x70, r[104]);
    let x106 = add(x105, r[17]);
    let x25 = sub(r[107], x106);
    let x108 = add(x70, x76);
    let x110 = mul(x108, r[109]);
    let x111 = add(x110, r[18]);
    let x26 = sub(r[112], x111);
    let x114 = mul(x96, r[113]);
    let x27 = sub(x114, r[19]);
    let x116 = mul(x76, r[115]);
    let x28 = sub(x116, r[20]);
    let x117 = sub(x76, x82);
    let x119 = mul(x117, r[118]);
    let x29 = sub(x119, r[21]);
    let x121 = mul(x82, r[120]);
    let x30 = sub(x121, r[22]);
    let x122 = sub(x82, x88);
    let x124 = mul(x122, r[123]);
    let x31 = sub(x124, r[23]);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[88] = x88;
}

fn moved(_: &mut [[f64; 1]]) {}
