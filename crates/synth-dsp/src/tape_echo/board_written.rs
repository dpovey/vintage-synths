//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x90acf0a74257c61f,
    order: &[(6, 6), (5, 5), (7, 4), (13, 12), (0, 0), (1, 1), (2, 2), (3, 3), (9, 10), (4, 7), (12, 13), (8, 14), (11, 8), (14, 11), (15, 9), (10, 15)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 182] = r.first_chunk_mut().unwrap();
    let x7 = add(r[4], r[6]);
    let x54 = more(r[0], r[53], r[34]);
    let x56 = more(r[1], r[55], r[35]);
    let x58 = more(r[2], r[57], r[36]);
    let x60 = more(r[3], r[59], r[37]);
    let x62 = more(x56, r[61], x7);
    let x68 = more(x62, r[65], x54);
    let x74 = less(r[5], r[71], x60);
    let x81 = more(r[5], r[76], x74);
    let x88 = less(x81, r[83], x58);
    let x93 = more(x68, r[91], x88);
    let x98 = less(x93, r[95], r[6]);
    let x100 = mul(x98, r[99]);
    let x101 = less(r[6], r[33], x100);
    let x103 = mul(x101, r[102]);
    let x104 = more(x88, r[85], x103);
    let x105 = mul(x104, r[89]);
    let x107 = less(x58, r[106], x103);
    let x109 = more(x107, r[108], x105);
    let x111 = mul(x109, r[110]);
    let x112 = more(x74, r[73], x111);
    let x114 = less(x112, r[113], x105);
    let x116 = mul(x114, r[115]);
    let x117 = less(x60, r[51], x111);
    let x118 = mul(x117, r[69]);
    let x119 = less(x54, r[47], x103);
    let x120 = mul(x119, r[63]);
    let x122 = less(x7, r[121], x120);
    let x124 = more(x122, r[123], x103);
    let x126 = less(x124, r[125], x105);
    let x128 = more(x126, r[127], x100);
    let x130 = mul(x128, r[129]);
    let x132 = mul(r[131], x111);
    let x133 = less(x132, r[27], x118);
    let x134 = mul(x133, r[48]);
    let x135 = mul(r[20], x120);
    let x137 = less(x135, r[136], x103);
    let x138 = mul(x137, r[43]);
    let x139 = mul(r[8], x138);
    let x140 = mul(x139, r[40]);
    let x142 = mul(r[141], x140);
    let x144 = mul(x142, r[143]);
    let x145 = sub(r[34], x138);
    let x147 = mul(x145, r[146]);
    let x148 = sub(x147, r[0]);
    let x149 = sub(r[35], x130);
    let x151 = mul(x149, r[150]);
    let x152 = sub(x151, r[1]);
    let x153 = sub(r[36], x105);
    let x155 = mul(x153, r[154]);
    let x156 = sub(x155, r[2]);
    let x157 = add(r[37], x134);
    let x159 = mul(x157, r[158]);
    let x160 = sub(x159, r[3]);
    let x162 = mul(x103, r[161]);
    let x163 = add(x162, r[4]);
    let x165 = sub(r[164], x163);
    let x166 = add(x111, x116);
    let x168 = mul(x166, r[167]);
    let x169 = add(x168, r[5]);
    let x171 = sub(r[170], x169);
    let x172 = sub(x100, x103);
    let x174 = mul(x172, r[173]);
    let x175 = sub(x174, r[6]);
    let x177 = sub(r[176], x111);
    let x179 = sub(r[178], x103);
    let x181 = sub(r[180], x144);
    r[120] = x120;
    r[148] = x148;
    r[152] = x152;
    r[156] = x156;
    r[160] = x160;
    r[165] = x165;
    r[171] = x171;
    r[175] = x175;
    r[177] = x177;
    r[179] = x179;
    r[181] = x181;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 182] = r.first_chunk_mut().unwrap();
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 182] = r.first_chunk_mut().unwrap();
}
