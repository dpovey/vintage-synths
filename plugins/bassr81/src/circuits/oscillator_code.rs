//! Made from `oscillator.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x4a540824db58a84e,
    order: &[(4, 4), (1, 1), (7, 7), (9, 9), (6, 6), (0, 0), (2, 2), (3, 3), (10, 10), (8, 8), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 201, bunches: 2, kinds: [1, 1, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 35, divisors: 38, end: 42 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x108 = mul(r[107], r[85]);
    let x113 = more(r[32], r[112], r[32]);
    let x117 = mul(r[116], r[33]);
    let x122 = mul(r[121], r[33]);
    let x128 = mul(r[125], x113);
    let x134 = mul(r[130], x113);
    let x138 = mul(r[137], r[84]);
    let x29 = sub(r[86], r[84]);
    r[29] = x29;
    r[108] = x108;
    r[113] = x113;
    r[117] = x117;
    r[122] = x122;
    r[128] = x128;
    r[134] = x134;
    r[138] = x138;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x53 = sub(r[13], r[12]);
    let x63 = mul(r[8], r[62]);
    let x60 = add(r[59], r[8]);
    let x39 = add(x63, x60);
    let x68 = mul(r[16], r[67]);
    let x64 = sub(r[9], r[8]);
    let x72 = sub(x64, x63);
    let x76 = mul(r[9], r[75]);
    let x81 = mul(r[17], r[80]);
    let x51 = add(r[44], r[12]);
    let x90 = sub(r[114], r[89]);
    let x115 = sub(x51, r[126]);
    let x38 = add(x90, x115);
    let x61 = sub(r[34], r[16]);
    let x69 = sub(r[17], r[138]);
    let x74 = sub(x61, x68);
    let x139 = add(x69, x74);
    let x52 = add(r[33], r[20]);
    let x57 = sub(r[117], r[21]);
    let x118 = less(r[128], r[13], r[84]);
    let x129 = less(x52, x53, r[86]);
    let x136 = sub(x57, x118);
    let x140 = add(x129, x136);
    let x141 = inverse(x38);
    let x142 = mul(r[131], x141);
    let x148 = mul(r[147], x141);
    let x153 = inverse(x39);
    let x154 = mul(r[8], x153);
    let x71 = sub(r[8], r[9]);
    let x78 = sub(x71, x76);
    let x145 = more(x78, x154, x72);
    let x156 = more(x145, x142, r[144]);
    let x158 = mul(x63, x153);
    let x149 = more(x76, x158, r[9]);
    let x159 = less(x149, x148, r[127]);
    let x66 = add(r[65], r[119]);
    let x79 = add(x63, x76);
    let x120 = add(x66, x79);
    let x151 = more(x120, x158, x72);
    let x40 = less(x151, x148, r[150]);
    let x83 = add(r[122], x68);
    let x123 = add(x81, x83);
    let x152 = more(x123, x158, x139);
    let x160 = less(x152, x148, x140);
    let x161 = inverse(x40);
    let x162 = mul(x156, x161);
    let x70 = add(r[49], r[9]);
    let x77 = add(r[96], r[132]);
    let x97 = add(x76, x70);
    let x133 = sub(x97, x77);
    let x143 = less(x133, x154, r[9]);
    let x155 = less(x143, x142, r[127]);
    let x41 = more(x155, x162, x159);
    let x73 = sub(r[16], r[17]);
    let x82 = add(r[108], r[134]);
    let x109 = sub(x73, x81);
    let x135 = sub(x109, x82);
    let x146 = more(x135, x154, x139);
    let x157 = more(x146, x142, x140);
    let x163 = less(x157, x162, x160);
    let x164 = inverse(x41);
    let x165 = mul(x163, x164);
    let x166 = more(x160, x159, x165);
    let x167 = mul(x166, x161);
    let x168 = more(x139, r[9], x165);
    let x169 = less(x168, x72, x167);
    let x170 = mul(x169, x153);
    let x171 = more(x140, r[127], x165);
    let x173 = less(x171, r[172], x167);
    let x174 = mul(x173, x141);
    let x28 = sub(r[86], x174);
    let x24 = sub(x170, x167);
    let x25 = sub(x165, x167);
    r[24] = x24;
    r[25] = x25;
    r[28] = x28;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[165] = x165;
    r[167] = x167;
    r[170] = x170;
    r[174] = x174;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x175 = less(r[113], r[102], r[174]);
    let x176 = less(x175, r[103], r[165]);
    let x177 = mul(x176, r[124]);
    let x179 = more(r[33], r[178], r[174]);
    let x181 = more(x179, r[180], r[167]);
    let x183 = mul(x181, r[182]);
    let x185 = more(r[32], r[184], x177);
    let x187 = mul(x185, r[186]);
    let x188 = mul(r[42], r[174]);
    let x189 = more(x188, r[47], r[165]);
    let x191 = less(x189, r[190], x177);
    let x192 = mul(x191, r[87]);
    let x193 = add(x177, x187);
    let x195 = mul(x193, r[194]);
    let x35 = sub(x195, r[32]);
    let x196 = add(r[174], x183);
    let x198 = mul(x196, r[197]);
    let x36 = sub(x198, r[33]);
    let x200 = mul(r[170], r[199]);
    let x37 = sub(x200, r[34]);
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[192] = x192;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x44 = add(r[43], r[42]);
    let x46 = add(r[45], r[42]);
    let x49 = add(r[48], r[47]);
    let x50 = add(x46, r[47]);
    let x87 = inverse(x50);
    let x88 = mul(r[42], x87);
    let x89 = mul(x88, r[42]);
    let x91 = mul(x88, r[47]);
    let x93 = mul(x88, r[92]);
    let x94 = mul(r[47], x87);
    let x95 = mul(x94, r[42]);
    let x96 = mul(x94, r[47]);
    let x99 = mul(x94, r[98]);
    let x101 = mul(r[100], x87);
    let x102 = mul(x101, r[42]);
    let x103 = mul(x101, r[47]);
    let x106 = less(r[104], x101, r[105]);
    let x111 = add(x106, r[110]);
    let x124 = inverse(x111);
    let x125 = mul(x93, x124);
    let x126 = mul(x125, x102);
    let x127 = more(x91, x125, x103);
    let x130 = mul(x99, x124);
    let x131 = more(x95, x130, x102);
    let x132 = mul(x130, x103);
    r[44] = x44;
    r[49] = x49;
    r[87] = x87;
    r[89] = x89;
    r[96] = x96;
    r[102] = x102;
    r[103] = x103;
    r[124] = x124;
    r[125] = x125;
    r[126] = x126;
    r[127] = x127;
    r[130] = x130;
    r[131] = x131;
    r[132] = x132;
}
