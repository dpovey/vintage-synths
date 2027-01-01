//! Made from `touch_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x86c996de27abb5bd,
    order: &[(6, 6), (4, 4), (5, 5), (1, 3), (0, 0), (9, 9), (12, 12), (2, 2), (3, 1), (8, 7), (11, 11), (13, 13), (7, 8), (10, 10)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 204] = r.first_chunk_mut().unwrap();
    let x91 = mul(r[89], r[85]);
    let x98 = more(r[1], r[93], r[2]);
    let x105 = more(r[4], r[100], r[5]);
    r[91] = x91;
    r[98] = x98;
    r[105] = x105;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 204] = r.first_chunk_mut().unwrap();
    let x17 = add(r[0], r[16]);
    let x22 = add(r[21], r[19]);
    let x23 = sub(x17, r[20]);
    let x27 = add(x22, r[25]);
    let x28 = add(x23, r[26]);
    let x45 = add(r[3], r[44]);
    let x50 = add(r[49], r[47]);
    let x51 = sub(x45, r[48]);
    let x55 = add(x50, r[53]);
    let x56 = add(x51, r[54]);
    let x73 = add(r[6], r[72]);
    let x78 = add(r[77], r[75]);
    let x79 = sub(x73, r[76]);
    let x83 = add(x78, r[81]);
    let x84 = add(x79, r[82]);
    let x107 = mul(r[15], r[106]);
    let x109 = less(x27, x107, r[108]);
    let x111 = mul(x107, r[110]);
    let x113 = mul(r[15], r[112]);
    let x115 = mul(x113, r[114]);
    let x116 = more(x28, x113, r[91]);
    let x118 = mul(x109, r[117]);
    let x119 = mul(x118, r[94]);
    let x120 = more(x115, x118, r[97]);
    let x121 = less(x116, x118, r[98]);
    let x123 = mul(r[71], r[122]);
    let x124 = mul(x123, r[63]);
    let x125 = less(x83, x123, r[104]);
    let x126 = less(x84, x123, r[105]);
    let x127 = inverse(x125);
    let x128 = mul(x111, x127);
    let x129 = more(x120, x128, x124);
    let x130 = more(x121, x128, x126);
    let x131 = inverse(x119);
    let x132 = mul(r[43], x131);
    let x133 = less(x55, x132, x129);
    let x134 = more(x56, x132, x130);
    let x135 = inverse(x133);
    let x136 = mul(x134, x135);
    let x137 = more(x130, x129, x136);
    let x138 = mul(x137, x131);
    let x139 = more(x126, x124, x136);
    let x140 = mul(x139, x127);
    let x141 = less(r[105], r[63], x136);
    let x142 = less(x141, r[104], x140);
    let x143 = mul(x142, r[122]);
    let x144 = more(r[98], r[94], x138);
    let x145 = less(x144, r[97], x136);
    let x146 = mul(x145, r[117]);
    let x148 = more(r[91], r[147], x136);
    let x149 = mul(x148, r[112]);
    let x151 = mul(r[150], x146);
    let x153 = more(x151, r[152], x140);
    let x155 = mul(x153, r[154]);
    let x168 = add(x149, x155);
    let x170 = sub(r[169], x146);
    let x172 = sub(r[171], x136);
    let x174 = sub(r[173], x143);
    let x176 = sub(r[175], x140);
    r[119] = x119;
    r[125] = x125;
    r[133] = x133;
    r[136] = x136;
    r[138] = x138;
    r[140] = x140;
    r[143] = x143;
    r[146] = x146;
    r[168] = x168;
    r[170] = x170;
    r[172] = x172;
    r[174] = x174;
    r[176] = x176;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 204] = r.first_chunk_mut().unwrap();
    let x156 = more(r[5], r[66], r[143]);
    let x158 = less(x156, r[157], r[140]);
    let x159 = mul(x158, r[99]);
    let x160 = less(r[2], r[38], r[138]);
    let x162 = less(x160, r[161], r[136]);
    let x163 = mul(x162, r[92]);
    let x178 = mul(r[146], r[177]);
    let x179 = sub(x178, r[0]);
    let x180 = add(r[138], r[136]);
    let x182 = mul(x180, r[181]);
    let x183 = add(x182, r[1]);
    let x185 = sub(r[184], x183);
    let x186 = sub(x163, r[136]);
    let x188 = mul(x186, r[187]);
    let x189 = sub(x188, r[2]);
    let x191 = mul(r[136], r[190]);
    let x192 = sub(x191, r[3]);
    let x193 = sub(r[143], r[140]);
    let x195 = mul(x193, r[194]);
    let x196 = sub(x195, r[4]);
    let x197 = sub(x159, r[140]);
    let x199 = mul(x197, r[198]);
    let x200 = sub(x199, r[5]);
    let x202 = mul(r[140], r[201]);
    let x203 = sub(x202, r[6]);
    r[179] = x179;
    r[185] = x185;
    r[189] = x189;
    r[192] = x192;
    r[196] = x196;
    r[200] = x200;
    r[203] = x203;
}
