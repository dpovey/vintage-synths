//! Made from `toms.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x34edb4f881d910d0,
    order: &[(7, 7), (1, 1), (3, 3), (0, 0), (10, 15), (4, 4), (5, 5), (6, 6), (8, 8), (15, 10), (2, 2), (9, 9), (14, 14), (11, 11), (13, 13), (12, 12)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 191, bunches: 2, kinds: [2, 2, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 39, divisors: 46, end: 51 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 191] = r.first_chunk_mut().unwrap();
    let x51 = add(r[32], r[33]);
    let x52 = sub(r[34], r[33]);
    let x106 = less(x51, r[105], r[102]);
    let x108 = mul(r[107], r[104]);
    let x111 = less(x52, r[110], x106);
    let x113 = more(r[34], r[112], x111);
    let x115 = less(r[35], r[114], x113);
    let x118 = mul(r[117], x115);
    let x155 = mul(x113, r[154]);
    let x157 = more(x111, r[156], x155);
    let x159 = mul(x157, r[158]);
    let x161 = less(x106, r[160], x159);
    let x163 = mul(x161, r[162]);
    let x165 = mul(r[164], x155);
    let x175 = mul(x163, r[174]);
    let x39 = sub(x175, r[32]);
    let x176 = sub(x163, x159);
    let x178 = mul(x176, r[177]);
    let x40 = sub(x178, r[33]);
    let x179 = add(x159, x155);
    let x181 = mul(x179, r[180]);
    let x41 = sub(x181, r[34]);
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[108] = x108;
    r[115] = x115;
    r[118] = x118;
    r[155] = x155;
    r[165] = x165;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 191] = r.first_chunk_mut().unwrap();
    let x48 = add(r[53], r[8]);
    let x57 = mul(r[9], r[56]);
    let x61 = mul(r[17], r[60]);
    let x67 = mul(r[10], r[66]);
    let x59 = add(r[58], x57);
    let x47 = add(x67, x59);
    let x62 = sub(r[9], r[10]);
    let x68 = sub(x62, x67);
    let x71 = mul(r[18], r[70]);
    let x77 = mul(r[11], r[76]);
    let x83 = mul(r[19], r[82]);
    let x93 = mul(r[12], r[92]);
    let x87 = sub(r[11], r[12]);
    let x95 = sub(x87, x93);
    let x98 = mul(r[20], r[97]);
    let x72 = add(r[108], x61);
    let x109 = add(x71, x72);
    let x89 = add(r[88], r[12]);
    let x96 = add(r[116], x93);
    let x46 = add(x89, x96);
    let x91 = sub(r[20], r[19]);
    let x100 = add(r[118], x98);
    let x119 = add(x91, x100);
    let x54 = add(r[36], r[16]);
    let x120 = more(x54, r[8], r[103]);
    let x121 = inverse(x46);
    let x122 = mul(x93, x121);
    let x79 = add(r[78], x77);
    let x94 = add(x93, x79);
    let x49 = more(x94, x122, x95);
    let x84 = sub(r[38], x83);
    let x99 = sub(x84, x98);
    let x123 = more(x99, x122, x119);
    let x124 = inverse(x47);
    let x125 = mul(x68, x124);
    let x128 = inverse(x48);
    let x130 = mul(r[129], x128);
    let x134 = inverse(x49);
    let x136 = mul(r[135], x134);
    let x64 = add(r[63], r[10]);
    let x69 = add(x67, x64);
    let x126 = less(x69, x130, r[131]);
    let x132 = more(x126, x125, x67);
    let x50 = less(x132, x136, r[137]);
    let x55 = sub(r[37], r[17]);
    let x65 = add(r[18], x71);
    let x73 = add(x55, x65);
    let x127 = less(x73, x130, x120);
    let x133 = more(x127, x125, x109);
    let x138 = less(x133, x136, x123);
    let x139 = inverse(x50);
    let x140 = mul(x138, x139);
    let x142 = less(x123, r[141], x140);
    let x27 = mul(x142, x134);
    let x144 = less(x120, r[143], x140);
    let x145 = mul(x144, x128);
    let x146 = less(x109, x67, x140);
    let x147 = mul(x146, x124);
    let x148 = less(x119, x95, x27);
    let x149 = mul(x148, x121);
    let x24 = sub(r[103], x145);
    let x25 = sub(r[171], x147);
    let x172 = sub(r[173], x140);
    let x26 = sub(x172, x147);
    let x28 = sub(x27, x149);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[46] = x46;
    r[47] = x47;
    r[48] = x48;
    r[49] = x49;
    r[50] = x50;
    r[77] = x77;
    r[83] = x83;
    r[140] = x140;
    r[145] = x145;
    r[149] = x149;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 191] = r.first_chunk_mut().unwrap();
    let x80 = add(r[11], r[77]);
    let x85 = add(r[19], r[83]);
    let x86 = sub(r[12], x80);
    let x90 = sub(x85, r[20]);
    let x151 = more(r[115], r[150], r[149]);
    let x153 = mul(x151, r[152]);
    let x166 = add(x90, r[165]);
    let x167 = more(x166, r[12], r[149]);
    let x168 = less(x167, x86, r[27]);
    let x170 = mul(x168, r[169]);
    let x182 = sub(x153, r[155]);
    let x184 = mul(x182, r[183]);
    let x42 = sub(x184, r[35]);
    let x186 = mul(r[145], r[185]);
    let x43 = sub(x186, r[36]);
    let x188 = mul(r[140], r[187]);
    let x44 = sub(x188, r[37]);
    let x190 = mul(r[27], r[189]);
    let x45 = sub(x190, r[38]);
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[170] = x170;
}

fn moved(_: &mut [[f64; 1]]) {}
