//! Made from `../tones.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x2e93fe3f29122cc4,
    order: &[(8, 9), (1, 1), (2, 2), (4, 5), (5, 4), (9, 8), (0, 0), (10, 10), (7, 7), (6, 6), (3, 3)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x5 = sub(r[1], r[2]);
    let x6 = add(x5, r[4]);
    let x34 = more(r[0], r[33], r[30]);
    let x36 = less(r[0], r[35], r[31]);
    let x38 = more(x36, r[37], x34);
    let x42 = mul(r[41], x38);
    let x45 = mul(r[44], r[3]);
    let x48 = mul(r[47], r[29]);
    let x51 = mul(r[50], r[4]);
    let x71 = less(r[3], r[70], r[29]);
    r[6] = x6;
    r[34] = x34;
    r[38] = x38;
    r[42] = x42;
    r[45] = x45;
    r[48] = x48;
    r[51] = x51;
    r[71] = x71;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x11 = add(r[10], r[8]);
    let x16 = sub(r[6], r[9]);
    let x18 = mul(r[8], r[17]);
    let x20 = add(r[19], x18);
    let x22 = sub(r[21], x18);
    let x26 = mul(r[9], r[25]);
    let x27 = add(r[1], x26);
    let x40 = add(x20, r[39]);
    let x43 = add(x27, r[42]);
    let x46 = sub(x16, r[45]);
    let x49 = sub(x46, r[48]);
    let x52 = add(x49, r[51]);
    let x54 = more(x22, r[53], r[8]);
    let x56 = less(x40, r[55], x11);
    let x58 = more(x43, r[57], x52);
    let x59 = inverse(x56);
    let x60 = more(x58, x54, r[32]);
    let x61 = mul(x60, x59);
    let x92 = add(x61, r[32]);
    let x94 = sub(r[93], x92);
    r[11] = x11;
    r[52] = x52;
    r[56] = x56;
    r[61] = x61;
    r[94] = x94;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x62 = more(r[52], r[8], r[32]);
    let x63 = more(x62, r[11], r[61]);
    let x65 = mul(x63, r[64]);
    let x67 = more(r[4], r[66], x65);
    let x69 = mul(x67, r[68]);
    let x73 = less(r[71], r[72], x65);
    let x75 = mul(x73, r[74]);
    let x77 = more(r[38], r[76], r[61]);
    let x79 = mul(x77, r[78]);
    let x81 = more(r[34], r[80], x79);
    let x83 = less(x81, r[82], r[61]);
    let x85 = mul(x83, r[84]);
    let x87 = mul(r[86], x65);
    let x89 = more(x87, r[88], x75);
    let x91 = mul(x89, r[90]);
    let x95 = add(x85, x79);
    let x97 = mul(x95, r[96]);
    let x98 = add(x97, r[0]);
    let x100 = sub(r[99], x98);
    let x101 = add(x65, r[61]);
    let x103 = mul(x101, r[102]);
    let x104 = sub(x103, r[1]);
    let x105 = sub(r[29], x65);
    let x107 = mul(x105, r[106]);
    let x108 = sub(x107, r[2]);
    let x110 = mul(x91, r[109]);
    let x111 = add(x110, r[3]);
    let x113 = sub(r[112], x111);
    let x114 = add(x65, x69);
    let x116 = mul(x114, r[115]);
    let x117 = sub(x116, r[4]);
    let x119 = sub(r[118], x69);
    r[79] = x79;
    r[100] = x100;
    r[104] = x104;
    r[108] = x108;
    r[113] = x113;
    r[117] = x117;
    r[119] = x119;
}
