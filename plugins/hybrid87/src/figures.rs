//! The graphs in the drawer and the diagrams printed on the panel.

use super::values::{Pa, Pt, To, partial, patch, tone};
use super::voice::structure;
use synth_panel::{Color32, Sketch};

const PAPER: Color32 = Color32::from_rgb(0x0c, 0x0e, 0x12);
const GRID: Color32 = Color32::from_rgb(0x24, 0x28, 0x30);
const TRACE: Color32 = Color32::from_rgb(0x7c, 0xa4, 0xff);
const DIM: Color32 = Color32::from_rgb(0x4a, 0x50, 0x5c);
const PRINT: Color32 = Color32::from_rgb(0xc4, 0xc8, 0xd0);
const BLUE: Color32 = Color32::from_rgb(0x6c, 0x96, 0xff);

macro_rules! of { ($f:ident; $($n:literal)*) => { [$(|s| $f(s, $n)),*] }; }
pub const FILTERS: [fn(&Sketch); 4] = of!(filter; 0 1 2 3);
pub const LEVELS: [fn(&Sketch); 4] = of!(level; 0 1 2 3);
pub const PITCHES: [fn(&Sketch); 2] = of!(pitch; 0 1);
pub const JOINS: [fn(&Sketch); 2] = of!(join; 0 1);

fn paper(s: &Sketch) {
    let (w, h) = s.size();
    s.fill(0.0, 0.0, w, h, PAPER);
    for i in 1..4 {
        s.line(&[(0.0, h * i as f32 / 4.0), (w, h * i as f32 / 4.0)], 0.5, GRID);
        s.line(&[(w * i as f32 / 4.0, 0.0), (w * i as f32 / 4.0, h)], 0.5, GRID);
    }
}

/// From the first level through the others, held at the last but one, and on to the last. Times and levels are 0..1.
fn trace(s: &Sketch, times: &[f32], levels: &[f32], colour: Color32) {
    let (w, h) = s.size();
    let y = |l: f32| h - 5.0 - l * (h - 10.0);
    let hold = 0.5;
    let k = (w - 8.0) / (times.iter().sum::<f32>() + hold).max(1.6);
    let (mut x, mut points) = (4.0, vec![(4.0, y(levels[0]))]);
    for (i, (t, l)) in times.iter().zip(&levels[1..]).enumerate() {
        if i + 1 == times.len() {
            x += hold * k;
            points.push((x, y(levels[i])));
            s.line(&[(x, 3.0), (x, h - 3.0)], 0.6, DIM);
        }
        x += t * k;
        points.push((x, y(*l)));
    }
    s.line(&points, 1.5, colour);
    points.iter().for_each(|p| s.dot(p.0, p.1, 1.7, colour));
}

/// Whether a partial plays a sound rather than a wave.
fn sampled(s: &Sketch, n: usize) -> bool {
    structure(s.value(tone(n / 2, To::structure))).0[n % 2]
}
fn on(s: &Sketch, n: usize) -> bool {
    s.value(partial(n, Pa::on)) > 0.5
}
fn stages(s: &Sketch, n: usize, t: Pa, l: Pa, end: Pa, colour: Color32) {
    let v = |i: Pa, k: usize| s.value(partial(n, i) + k) / 100.0;
    let levels = [0.0, v(l, 0), v(l, 1), v(l, 2), v(l, 3), s.value(partial(n, end))];
    trace(s, &std::array::from_fn::<f32, 5, _>(|k| v(t, k)), &levels, colour);
}
fn filter(s: &Sketch, n: usize) {
    paper(s);
    if sampled(s, n) {
        let (w, h) = s.size();
        s.text(w / 2.0, h / 2.0 - 6.0, 8.0, "A SAMPLED SOUND", PRINT);
        s.text(w / 2.0, h / 2.0 + 6.0, 8.0, "HAS NO FILTER", PRINT);
    } else { stages(s, n, Pa::ft1, Pa::fl1, Pa::fend, if on(s, n) { TRACE } else { DIM }) }
}
fn level(s: &Sketch, n: usize) {
    paper(s);
    stages(s, n, Pa::at1, Pa::al1, Pa::aend, if on(s, n) { TRACE } else { DIM });
}
fn pitch(s: &Sketch, n: usize) {
    paper(s);
    let (w, h) = s.size();
    s.line(&[(0.0, h / 2.0), (w, h / 2.0)], 0.6, DIM);
    let v = |i: To, k: usize| s.value(tone(n, i) + k);
    trace(s, &std::array::from_fn::<f32, 4, _>(|k| v(To::pt1, k) / 50.0), &std::array::from_fn::<f32, 5, _>(|k| v(To::pl0, k) / 100.0 + 0.5), TRACE);
}

/// How two partials are joined, about (`x`, `y`), in boxes of `b` that stand twice `wide` boxes apart: S is synthesized, P a sampled sound, R the ring modulator.
fn joined(s: &Sketch, number: f32, (x, y): (f32, f32), b: f32, wide: f32, on: [bool; 2]) {
    let (kinds, ring) = structure(number);
    let thin = b / 12.0;
    let (dx, dy) = (b * wide, b * 1.55);
    let boxed = |cx: f32, cy: f32, t: &str, lit: bool| {
        let (r, c) = (b / 2.0, if lit { PRINT } else { DIM });
        s.line(&[(cx - r, cy - r), (cx + r, cy - r), (cx + r, cy + r), (cx - r, cy + r), (cx - r, cy - r)], thin, c);
        s.text(cx, cy, b * 0.8, t, c);
    };
    for k in 0..2 { boxed(x + if k == 0 { -dx } else { dx }, y - dy / 2.0, if kinds[k] { "P" } else { "S" }, on[k]) }
    let (top, foot) = (y - dy / 2.0 + b / 2.0, y + dy / 2.0 + b * 0.95);
    if ring {
        let ry = y + dy / 2.0;
        // partial 1 goes to the ring modulator and past it
        s.line(&[(x - dx, top), (x - dx, foot), (x + dx, foot)], thin, PRINT);
        s.line(&[(x - dx, ry), (x + dx - b / 2.0, ry)], thin, PRINT);
        s.line(&[(x + dx, top), (x + dx, ry - b / 2.0)], thin, PRINT);
        s.line(&[(x + dx, ry + b / 2.0), (x + dx, foot)], thin, PRINT);
        boxed(x + dx, ry, "R", on[0] && on[1]);
    } else {
        s.line(&[(x - dx, top), (x - dx, foot), (x + dx, foot), (x + dx, top)], thin, PRINT);
    }
    s.line(&[(x, foot), (x, foot + b * 0.4)], thin, PRINT);
}
fn join(s: &Sketch, n: usize) {
    let (w, h) = s.size();
    s.fill(0.0, 0.0, w, h, PAPER);
    joined(s, s.value(tone(n, To::structure)), (w / 2.0, h / 2.0 - 3.0), 16.0, 1.05, [on(s, 2 * n), on(s, 2 * n + 1)]);
}

/// The print at the right of the panel: the seven structures, the four outputs and an envelope.
pub fn chart(s: &Sketch) {
    let (w, h) = s.size();
    let heading = |x0: f32, x1: f32, y: f32, t: &str| {
        s.text((x0 + x1) / 2.0, y, 6.4, t, BLUE);
        let half = t.len() as f32 * 2.3 + 4.0;
        s.line(&[(x0, y), ((x0 + x1) / 2.0 - half, y)], 0.8, BLUE);
        s.line(&[((x0 + x1) / 2.0 + half, y), (x1, y)], 0.8, BLUE);
    };
    heading(0.0, w, 5.0, "STRUCTURE");
    let cell = w / 7.0;
    for n in 0..7 {
        let x = (n as f32 + 0.5) * cell;
        s.text(x, 17.0, 6.4, &(n + 1).to_string(), PRINT);
        joined(s, n as f32 + 1.0, (x, 37.0), 9.0, 0.78, [true; 2]);
    }
    let y = 70.0;
    let mid = w * 0.44;
    heading(0.0, mid - 6.0, y, "OUTPUT MODE");
    let mode = s.value(patch(Pt::out_mode)) as usize;
    for (k, t) in ["1  Reverb on both", "2  U left, L right", "3  same, reverb U", "4  same, reverb L"].iter().enumerate() {
        s.text((mid - 6.0) / 2.0, y + 14.0 + 13.0 * k as f32, 6.8, t, if k == mode { BLUE } else { PRINT });
    }
    heading(mid + 6.0, w, y, "TVF / TVA ENV");
    let (x0, x1, top, foot) = (mid + 8.0, w - 2.0, y + 14.0, h - 8.0);
    let at = |x: f32, l: f32| (x0 + x * (x1 - x0), foot - l * (foot - top));
    let p = [at(0.0, 0.0), at(0.12, 1.0), at(0.32, 0.55), at(0.46, 0.8), at(0.62, 0.45), at(0.8, 0.45), at(0.98, 0.0)];
    s.line(&[at(0.0, 0.0), at(1.0, 0.0)], 0.6, PRINT.gamma_multiply(0.6));
    s.line(&p, 1.0, PRINT);
    s.line(&[at(0.8, 0.45), at(0.8, 0.0)], 0.6, PRINT.gamma_multiply(0.6));
    for (t, x, l) in [("L1", 0.2, 1.0), ("L2", 0.32, 0.36), ("L3", 0.52, 0.94), ("SUS", 0.71, 0.62), ("END", 0.93, 0.36)] {
        let (x, y) = at(x, l);
        s.text(x, y, 6.0, t, PRINT);
    }
    for (t, a, b) in [("T1", 0.0, 0.12), ("T2", 0.12, 0.32), ("T3", 0.32, 0.46), ("T4", 0.46, 0.62), ("T5", 0.8, 0.98)] { s.text(at((a + b) / 2.0, 0.0).0, foot + 5.0, 6.0, t, PRINT) }
}
