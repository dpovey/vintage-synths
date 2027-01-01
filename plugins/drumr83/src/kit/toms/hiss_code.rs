//! Made from `toms.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xc3442ec8670974b6,
    order: &[(0, 0), (7, 6), (10, 15), (1, 1), (3, 3), (4, 4), (5, 5), (6, 7), (8, 8), (2, 2), (15, 10), (9, 9), (11, 11), (13, 13), (12, 12), (14, 14)],
    lists: [sample, round, end, |_| {}],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 179] = r.first_chunk_mut().unwrap();
    let x7 = add(r[0], r[1]);
    let x8 = sub(r[2], r[1]);
    let x79 = less(x7, r[78], r[75]);
    let x81 = mul(r[80], r[77]);
    let x84 = less(x8, r[83], x79);
    let x86 = more(r[2], r[85], x84);
    let x88 = less(r[3], r[87], x86);
    let x92 = mul(r[91], x88);
    let x132 = mul(x86, r[131]);
    let x134 = more(x84, r[133], x132);
    let x136 = mul(x134, r[135]);
    let x138 = less(x79, r[137], x136);
    let x140 = mul(x138, r[139]);
    let x142 = mul(r[141], x132);
    let x156 = mul(x140, r[155]);
    let x157 = sub(x156, r[0]);
    let x158 = sub(x140, x136);
    let x160 = mul(x158, r[159]);
    let x161 = sub(x160, r[1]);
    let x162 = add(x136, x132);
    let x164 = mul(x162, r[163]);
    let x165 = sub(x164, r[2]);
    r[81] = x81;
    r[88] = x88;
    r[92] = x92;
    r[132] = x132;
    r[142] = x142;
    r[157] = x157;
    r[161] = x161;
    r[165] = x165;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 179] = r.first_chunk_mut().unwrap();
    let x13 = add(r[12], r[10]);
    let x14 = add(r[4], r[11]);
    let x18 = sub(r[5], r[17]);
    let x20 = mul(r[16], r[19]);
    let x22 = add(r[21], x20);
    let x24 = mul(r[17], r[23]);
    let x28 = sub(r[16], r[26]);
    let x30 = add(r[29], r[26]);
    let x31 = add(x18, r[27]);
    let x33 = mul(r[26], r[32]);
    let x34 = add(x22, x33);
    let x35 = sub(x28, x33);
    let x36 = add(x30, x33);
    let x38 = mul(r[27], r[37]);
    let x39 = add(x24, x38);
    let x40 = add(x31, x38);
    let x47 = mul(r[42], r[46]);
    let x49 = add(r[48], x47);
    let x53 = mul(r[43], r[52]);
    let x54 = sub(r[6], x53);
    let x60 = sub(r[42], r[57]);
    let x62 = add(r[61], r[57]);
    let x64 = sub(r[58], r[43]);
    let x66 = mul(r[57], r[65]);
    let x67 = add(x49, x66);
    let x68 = sub(x60, x66);
    let x69 = add(x62, x66);
    let x71 = mul(r[58], r[70]);
    let x72 = sub(x54, x71);
    let x73 = add(x64, x71);
    let x82 = add(x39, r[81]);
    let x90 = add(x69, r[89]);
    let x93 = add(x73, r[92]);
    let x94 = more(x14, r[10], r[76]);
    let x95 = inverse(x90);
    let x96 = mul(x66, x95);
    let x97 = more(x67, x96, x68);
    let x98 = more(x72, x96, x93);
    let x99 = inverse(x13);
    let x101 = mul(r[100], x99);
    let x103 = less(x36, x101, r[102]);
    let x104 = less(x40, x101, x94);
    let x105 = inverse(x97);
    let x107 = mul(r[106], x105);
    let x109 = less(x103, x107, r[108]);
    let x110 = less(x104, x107, x98);
    let x111 = inverse(x109);
    let x112 = mul(x33, x111);
    let x113 = more(x34, x112, x35);
    let x114 = less(x82, x112, x110);
    let x115 = inverse(x113);
    let x116 = mul(x114, x115);
    let x117 = more(x110, x35, x116);
    let x118 = mul(x117, x111);
    let x120 = less(x98, r[119], x118);
    let x121 = mul(x120, x105);
    let x123 = less(x94, r[122], x118);
    let x124 = mul(x123, x99);
    let x125 = less(x93, x68, x121);
    let x126 = mul(x125, x95);
    let x148 = sub(r[76], x124);
    let x150 = sub(r[149], x116);
    let x151 = add(x116, x118);
    let x153 = sub(r[152], x151);
    let x154 = sub(x121, x126);
    r[13] = x13;
    r[47] = x47;
    r[53] = x53;
    r[90] = x90;
    r[97] = x97;
    r[109] = x109;
    r[113] = x113;
    r[118] = x118;
    r[121] = x121;
    r[124] = x124;
    r[126] = x126;
    r[148] = x148;
    r[150] = x150;
    r[153] = x153;
    r[154] = x154;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 179] = r.first_chunk_mut().unwrap();
    let x50 = add(r[42], r[47]);
    let x55 = add(r[43], r[53]);
    let x59 = sub(r[57], x50);
    let x63 = sub(x55, r[58]);
    let x128 = more(r[88], r[127], r[126]);
    let x130 = mul(x128, r[129]);
    let x143 = add(x63, r[142]);
    let x144 = more(x143, r[57], r[126]);
    let x145 = less(x144, x59, r[121]);
    let x147 = mul(x145, r[146]);
    let x166 = sub(x130, r[132]);
    let x168 = mul(x166, r[167]);
    let x169 = sub(x168, r[3]);
    let x171 = mul(r[124], r[170]);
    let x172 = sub(x171, r[4]);
    let x174 = mul(r[118], r[173]);
    let x175 = sub(x174, r[5]);
    let x177 = mul(r[121], r[176]);
    let x178 = sub(x177, r[6]);
    r[147] = x147;
    r[169] = x169;
    r[172] = x172;
    r[175] = x175;
    r[178] = x178;
}
