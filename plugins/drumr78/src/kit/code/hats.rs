//! Made from `../tones.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x9402c73ff72f55da,
    order: &[(7, 7), (10, 10), (2, 2), (8, 8), (9, 9), (0, 0), (4, 4), (1, 1), (3, 3), (6, 6), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 132, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 22, divisors: 28, end: 29 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x29 = sub(r[17], r[19]);
    let x30 = add(x29, r[20]);
    let x31 = sub(r[21], r[20]);
    let x51 = more(x31, r[50], r[21]);
    let x53 = less(r[16], r[52], r[47]);
    let x55 = mul(r[54], r[18]);
    let x63 = mul(r[59], x51);
    let x66 = mul(r[65], r[45]);
    let x69 = more(r[16], r[68], x53);
    let x71 = more(x69, r[70], r[46]);
    let x75 = mul(r[74], x71);
    let x96 = less(r[18], r[95], r[45]);
    r[30] = x30;
    r[51] = x51;
    r[53] = x53;
    r[55] = x55;
    r[63] = x63;
    r[66] = x66;
    r[71] = x71;
    r[75] = x75;
    r[96] = x96;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x33 = add(r[32], r[4]);
    let x36 = mul(r[4], r[35]);
    let x40 = mul(r[8], r[39]);
    let x34 = sub(r[30], r[8]);
    let x56 = add(r[55], r[63]);
    let x64 = sub(x34, r[66]);
    let x67 = sub(x64, x56);
    let x38 = add(r[37], r[72]);
    let x73 = less(x36, r[79], x33);
    let x28 = add(x38, x73);
    let x41 = sub(r[75], r[17]);
    let x76 = sub(x41, x40);
    let x80 = less(x76, r[79], x67);
    let x81 = inverse(x28);
    let x12 = mul(x80, x81);
    r[12] = x12;
    r[28] = x28;
    r[33] = x33;
    r[67] = x67;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x82 = less(r[67], r[33], r[12]);
    let x83 = mul(x82, r[77]);
    let x85 = more(r[71], r[84], r[12]);
    let x87 = mul(x85, r[86]);
    let x89 = more(r[53], r[88], x87);
    let x91 = mul(x89, r[90]);
    let x93 = less(r[51], r[92], x83);
    let x94 = mul(x93, r[57]);
    let x98 = less(r[96], r[97], x83);
    let x100 = mul(x98, r[99]);
    let x102 = more(r[21], r[101], x94);
    let x104 = mul(x102, r[103]);
    let x111 = add(x91, x87);
    let x113 = mul(x111, r[112]);
    let x22 = sub(x113, r[16]);
    let x114 = sub(x83, r[12]);
    let x116 = mul(x114, r[115]);
    let x23 = sub(x116, r[17]);
    let x118 = mul(x100, r[117]);
    let x24 = sub(x118, r[18]);
    let x119 = sub(r[45], x83);
    let x121 = mul(x119, r[120]);
    let x25 = sub(x121, r[19]);
    let x122 = sub(x83, x94);
    let x124 = mul(x122, r[123]);
    let x26 = sub(x124, r[20]);
    let x125 = add(x94, x104);
    let x127 = mul(x125, r[126]);
    let x27 = sub(x127, r[21]);
    let x129 = sub(r[128], x104);
    let x131 = sub(r[130], x87);
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[129] = x129;
    r[131] = x131;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x44 = add(r[43], r[42]);
    let x49 = add(x44, r[48]);
    let x57 = inverse(x49);
    let x59 = mul(r[58], x57);
    let x62 = less(r[60], x59, r[61]);
    let x77 = inverse(x62);
    let x79 = mul(r[78], x77);
    r[57] = x57;
    r[59] = x59;
    r[77] = x77;
    r[79] = x79;
}
