//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x250606afc5bc50a,
    order: &[(9, 9), (5, 5), (7, 7), (1, 1), (12, 12), (10, 10), (11, 6), (6, 11), (2, 2), (0, 0), (8, 4), (3, 3), (4, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 170, bunches: 2, kinds: [1, 1, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 38, divisors: 44, end: 46 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 170] = r.first_chunk_mut().unwrap();
    let x46 = sub(r[35], r[34]);
    let x70 = less(r[33], r[69], r[66]);
    let x72 = more(r[36], r[71], r[35]);
    let x74 = more(x46, r[73], r[35]);
    let x77 = mul(r[76], x70);
    let x80 = less(x72, r[79], x74);
    let x82 = mul(r[81], x74);
    let x87 = mul(r[86], x80);
    let x92 = mul(r[91], x80);
    let x95 = mul(r[94], r[67]);
    let x98 = mul(r[97], r[67]);
    r[70] = x70;
    r[74] = x74;
    r[77] = x77;
    r[80] = x80;
    r[82] = x82;
    r[87] = x87;
    r[92] = x92;
    r[95] = x95;
    r[98] = x98;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 170] = r.first_chunk_mut().unwrap();
    let x52 = mul(r[8], r[51]);
    let x55 = add(r[8], x52);
    let x58 = mul(r[16], r[57]);
    let x54 = add(r[53], r[75]);
    let x44 = add(x52, x54);
    let x49 = add(r[48], r[8]);
    let x56 = add(r[84], x52);
    let x85 = add(x49, x56);
    let x62 = add(r[61], r[12]);
    let x64 = add(r[13], r[89]);
    let x90 = add(x62, x64);
    let x63 = sub(r[32], r[20]);
    let x65 = sub(r[21], r[82]);
    let x83 = add(r[92], r[98]);
    let x93 = more(x63, r[13], r[68]);
    let x99 = sub(x65, x83);
    let x100 = add(x99, x93);
    let x102 = mul(x52, r[101]);
    let x103 = mul(x102, x90);
    let x59 = add(r[33], r[77]);
    let x78 = add(r[95], x58);
    let x96 = add(x59, x78);
    let x104 = less(x96, x102, x100);
    let x106 = mul(x85, r[105]);
    let x110 = inverse(x44);
    let x111 = mul(x55, x110);
    let x108 = less(r[107], x106, x90);
    let x45 = more(x108, x111, x103);
    let x50 = add(r[34], r[16]);
    let x60 = sub(x58, r[87]);
    let x88 = add(x50, x60);
    let x109 = less(x88, x106, x100);
    let x112 = less(x109, x111, x104);
    let x113 = inverse(x45);
    let x28 = mul(x112, x113);
    let x114 = more(x104, x103, x28);
    let x115 = mul(x114, x110);
    let x116 = less(x100, x90, x28);
    let x118 = mul(x116, r[117]);
    let x149 = sub(r[150], x115);
    let x24 = sub(x149, x118);
    let x29 = sub(r[68], x28);
    r[24] = x24;
    r[28] = x28;
    r[29] = x29;
    r[44] = x44;
    r[45] = x45;
    r[115] = x115;
    r[118] = x118;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 170] = r.first_chunk_mut().unwrap();
    let x120 = less(r[80], r[119], r[118]);
    let x122 = less(x120, r[121], r[28]);
    let x124 = mul(x122, r[123]);
    let x126 = less(r[74], r[125], r[118]);
    let x128 = less(x126, r[127], x124);
    let x130 = mul(x128, r[129]);
    let x132 = more(r[70], r[131], r[115]);
    let x134 = mul(x132, r[133]);
    let x136 = more(r[35], r[135], x130);
    let x138 = more(x136, r[137], x124);
    let x140 = mul(x138, r[139]);
    let x146 = more(r[37], r[145], r[28]);
    let x148 = mul(x146, r[147]);
    let x152 = mul(r[28], r[151]);
    let x38 = sub(x152, r[32]);
    let x153 = add(x134, r[115]);
    let x155 = mul(x153, r[154]);
    let x39 = sub(x155, r[33]);
    let x156 = sub(r[118], x124);
    let x158 = mul(x156, r[157]);
    let x40 = sub(x158, r[34]);
    let x159 = add(x124, x140);
    let x161 = mul(x159, r[160]);
    let x41 = sub(x161, r[35]);
    let x162 = sub(x130, r[28]);
    let x164 = mul(x162, r[163]);
    let x42 = sub(x164, r[36]);
    let x165 = add(r[28], x148);
    let x167 = mul(x165, r[166]);
    let x43 = sub(x167, r[37]);
    let x169 = sub(r[168], x148);
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[169] = x169;
}

fn moved(_: &mut [[f64; 1]]) {}
