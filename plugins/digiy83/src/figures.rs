//! The graphs on the panel: envelopes, keyboard scaling and algorithms, drawn from the parameters.

use super::{Ix, Op, op, voice};
use synth_dsp::fm::{ALGORITHMS, Algorithm};
use synth_panel::{Color32, Sketch};

const PAPER: Color32 = Color32::from_rgb(0x10, 0x12, 0x11);
const GRID: Color32 = Color32::from_rgb(0x2c, 0x30, 0x2d);
const TRACE: Color32 = Color32::from_rgb(0x5c, 0xd8, 0xc8);
const DIM: Color32 = Color32::from_rgb(0x4a, 0x50, 0x4c);
const PRINT: Color32 = Color32::from_rgb(0xa8, 0xa0, 0x96);

macro_rules! six { ($f:ident) => { [|s| $f(s, 0), |s| $f(s, 1), |s| $f(s, 2), |s| $f(s, 3), |s| $f(s, 4), |s| $f(s, 5)] }; }
pub const ENVELOPES: [fn(&Sketch); 6] = six!(envelope);
pub const SCALINGS: [fn(&Sketch); 6] = six!(scaling);

fn paper(s: &Sketch) {
    let (w, h) = s.size();
    s.fill(0.0, 0.0, w, h, PAPER);
    for i in 1..4 {
        s.line(&[(0.0, h * i as f32 / 4.0), (w, h * i as f32 / 4.0)], 0.5, GRID);
        s.line(&[(w * i as f32 / 4.0, 0.0), (w * i as f32 / 4.0, h)], 0.5, GRID);
    }
}

/// From the fourth level through the others, held, and back; a slow rate takes more room. Levels are 0..1.
fn trace(s: &Sketch, rates: [f32; 4], levels: [f32; 4], colour: Color32) {
    let (w, h) = s.size();
    let y = |l: f32| h - 5.0 - l * (h - 10.0);
    let from = [levels[3], levels[0], levels[1], levels[2]];
    let time = |i: usize| if (from[i] - levels[i]).abs() < 0.005 { 0.02 } else { 0.04 + (1.0 - rates[i] / 99.0).powi(2) };
    let hold = 0.35;
    let k = (w - 8.0) / ((0..4).map(time).sum::<f32>() + hold).max(1.6);
    let mut x = 4.0;
    let mut points = vec![(x, y(levels[3]))];
    for (i, level) in levels.into_iter().enumerate() {
        if i == 3 {
            x += hold * k;
            points.push((x, y(levels[2])));
            s.line(&[(x, 3.0), (x, h - 3.0)], 0.6, DIM);
        }
        x += time(i) * k;
        points.push((x, y(level)));
    }
    s.line(&points, 1.5, colour);
    points.iter().for_each(|p| s.dot(p.0, p.1, 1.7, colour));
}

fn operator(s: &Sketch, n: usize) -> voice::Operator {
    let v = |i: Op| s.value(op(n, i)) as i32;
    let u = |i: Op| v(i) as u8;
    voice::Operator {
        on: v(Op::on) > 0, rates: [0; 4], levels: [0; 4], breakpoint: u(Op::bp), depths: [u(Op::ld), u(Op::rd)], curves: [u(Op::lc), u(Op::rc)],
        rate_scaling: 0, amp_sens: 0, vel_sens: 0, level: u(Op::level), fixed: v(Op::mode) > 0, coarse: u(Op::coarse), fine: u(Op::fine), detune: 0,
    }
}

fn envelope(s: &Sketch, n: usize) {
    paper(s);
    let four = |i: Op| std::array::from_fn(|k| s.value(op(n, i) + k));
    let o = operator(s, n);
    trace(s, four(Op::r1), four(Op::l1).map(|l: f32| l / 99.0), if o.on { TRACE } else { DIM });
    // what the operator's frequency comes to
    let f = if o.fixed {
        let hz = 10f32.powf((o.coarse & 3) as f32 + o.fine as f32 / 100.0);
        if hz < 100.0 { format!("{hz:.1} Hz") } else { format!("{hz:.0} Hz") }
    } else {
        format!("x {:.2}", (if o.coarse == 0 { 0.5 } else { o.coarse as f32 }) * (1.0 + o.fine as f32 / 100.0))
    };
    s.text(s.size().0 - 24.0, 8.0, 8.0, &f, PRINT);
}

/// How loud the operator is over the 88 keys of a piano.
fn scaling(s: &Sketch, n: usize) {
    paper(s);
    let (w, h) = s.size();
    let o = operator(s, n);
    let x = |key: f32| 2.0 + (key - 21.0) / 87.0 * (w - 4.0);
    let y = |level: f32| h - 3.0 - (level / 127.0).clamp(0.0, 1.0) * (h - 6.0);
    // the highest breakpoints are above the graph's last key
    let at = x((o.breakpoint as f32 + 21.0).min(108.0));
    s.line(&[(at, 2.0), (at, h - 2.0)], 0.6, DIM);
    let points: Vec<_> = (21..=108).map(|k| (x(k as f32), y(127.0 - voice::level_at(&o, k) as f32))).collect();
    s.line(&points, 1.5, if o.on { TRACE } else { DIM });
}

pub fn pitch_envelope(s: &Sketch) {
    paper(s);
    let four = |i: Ix| std::array::from_fn(|k| s.value(i as usize + k));
    let (w, h) = s.size();
    s.line(&[(0.0, h / 2.0), (w, h / 2.0)], 0.6, DIM);
    trace(s, four(Ix::pr1), four(Ix::pl1).map(|l: f32| l / 99.0), TRACE);
}

/// Where each operator stands: a column, and how far above the carriers. A modulator stands over what it modulates.
fn places(a: &Algorithm) -> [(f32, usize); 6] {
    fn stand(a: &Algorithm, n: usize, height: usize, next: &mut f32, at: &mut [Option<(f32, usize)>; 6]) -> f32 {
        let above: Vec<f32> = (0..6).filter(|m| a.inputs[n] >> m & 1 == 1).collect::<Vec<_>>().into_iter()
            .filter_map(|m| at[m].is_none().then(|| stand(a, m, height + 1, next, at))).collect();
        let x = if above.is_empty() { *next += 1.0; *next - 1.0 } else { above.iter().sum::<f32>() / above.len() as f32 };
        at[n] = Some((x, height));
        x
    }
    let (mut next, mut at) = (0.0, [None; 6]);
    for n in (0..6).filter(|n| a.carriers >> n & 1 == 1) { stand(a, n, 0, &mut next, &mut at); }
    let mut at = at.map(|p| p.unwrap_or_default());
    for m in 0..6 {
        // one that modulates several stands between them
        let to: Vec<f32> = (0..6).filter(|n| a.inputs[*n] >> m & 1 == 1).map(|n| at[n].0).collect();
        if to.len() > 1 { at[m].0 = to.iter().sum::<f32>() / to.len() as f32 }
    }
    at
}

/// One algorithm with boxes of this size about (`x`, `floor`); `on` colours an operator.
#[allow(clippy::too_many_arguments)]
fn diagram(s: &Sketch, a: &Algorithm, x: f32, floor: f32, (w, h): (f32, f32), (dx, dy): (f32, f32), names: bool, on: &dyn Fn(usize) -> Color32, line: Color32) {
    let at = places(a);
    let last = at.iter().fold(0.0f32, |m, p| m.max(p.0));
    let mid = |n: usize| (x + (at[n].0 - last / 2.0) * dx, floor - h / 2.0 - at[n].1 as f32 * dy);
    let gap = (dy - h) / 2.0;
    let thin = if names { 1.0 } else { 0.6 };
    for n in 0..6 {
        let (cx, cy) = mid(n);
        for m in (0..6).filter(|m| a.inputs[n] >> m & 1 == 1) {
            let (mx, my) = mid(m);
            s.line(&[(mx, my + h / 2.0), (mx, cy - h / 2.0 - gap), (cx, cy - h / 2.0 - gap), (cx, cy - h / 2.0)], thin, line);
        }
        if a.carriers >> n & 1 == 1 { s.line(&[(cx, cy + h / 2.0), (cx, cy + h / 2.0 + gap)], thin, line) }
    }
    let ends: Vec<f32> = (0..6).filter(|n| a.carriers >> n & 1 == 1).map(|n| mid(n).0).collect();
    let (l, r) = ends.iter().fold((f32::MAX, f32::MIN), |(l, r), x| (l.min(*x), r.max(*x)));
    s.line(&[(l, floor + gap), (r, floor + gap)], thin, line);
    // the feedback goes round the right side
    let ((fx, fy), (tx, ty)) = (mid(a.feedback.0), mid(a.feedback.1));
    let side = fx.max(tx) + w / 2.0 + gap.max(1.2) * 0.9;
    s.line(&[(fx, fy + h / 2.0), (fx, fy + h / 2.0 + gap * 0.6), (side, fy + h / 2.0 + gap * 0.6), (side, ty - h / 2.0 - gap * 0.6), (tx, ty - h / 2.0 - gap * 0.6), (tx, ty - h / 2.0)], thin, line);
    for n in 0..6 {
        let (cx, cy) = mid(n);
        s.fill(cx - w / 2.0, cy - h / 2.0, w, h, on(n));
        if names { s.text(cx, cy, 9.0, &(n + 1).to_string(), PAPER) }
    }
}

pub fn algorithm(s: &Sketch) {
    let (w, h) = s.size();
    s.fill(0.0, 0.0, w, h, PAPER);
    let a = &ALGORITHMS[(s.value(Ix::algorithm as usize) as usize).clamp(1, 32) - 1];
    let carrier = Color32::from_rgb(0xe8, 0xb8, 0x58);
    let on = |n: usize| if s.value(op(n, Op::on)) < 0.5 { DIM } else if a.carriers >> n & 1 == 1 { carrier } else { TRACE };
    diagram(s, a, w / 2.0 - 2.0, h - 7.0, (15.0, 13.0), (23.0, 23.0), true, &on, PRINT);
}

/// The print at the top right of the case: every algorithm, an envelope and the scaling curves.
pub fn chart(s: &Sketch) {
    let (w, h) = s.size();
    let wide = w - 172.0;
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32| s.line(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)], 0.6, PRINT);
    s.text(20.0, 2.0, 5.6, "ALGORITHM", PRINT);
    frame(0.0, 7.0, wide, h);
    s.line(&[(0.0, (h + 7.0) / 2.0), (wide, (h + 7.0) / 2.0)], 0.6, PRINT);
    let (cell, row) = (wide / 16.0, (h - 7.0) / 2.0);
    for (i, a) in ALGORITHMS.iter().enumerate() {
        let (x, y) = ((i % 16) as f32 * cell + cell / 2.0, 7.0 + (i / 16 + 1) as f32 * row);
        diagram(s, a, x - 0.8, y - 12.0, (3.6, 4.4), (5.1, 7.4), false, &|_| PRINT, PRINT.gamma_multiply(0.75));
        s.text(x, y - 4.6, 5.6, &(i + 1).to_string(), PRINT);
    }
    // an envelope with its rates and levels
    let x = wide + 10.0;
    s.text(x + 9.0, 2.0, 5.6, "EG", PRINT);
    frame(x, 7.0, x + 74.0, h);
    let y = |l: f32| h - 14.0 - l * (h - 32.0);
    let p = [(x + 5.0, y(0.0)), (x + 18.0, y(1.0)), (x + 32.0, y(0.62)), (x + 45.0, y(0.36)), (x + 55.0, y(0.36)), (x + 65.0, y(0.0))];
    s.line(&p, 1.0, PRINT);
    for (k, (a, b)) in [(0, 1), (1, 2), (2, 3), (4, 5)].into_iter().enumerate() {
        s.text((p[a].0 + p[b].0) / 2.0 + if k == 0 { -5.0 } else { 6.0 }, (p[a].1 + p[b].1) / 2.0 - 4.0, 5.2, &format!("R{}", k + 1), PRINT);
        s.text(p[b].0, if k > 1 { p[b].1 + 7.0 } else if k == 1 { p[b].1 + 8.0 } else { p[b].1 - 6.0 }, 5.2, &format!("L{}", k + 1), PRINT);
    }
    // four curves about the breakpoint
    let x = wide + 94.0;
    s.text(x + 39.0, 2.0, 5.6, "KEYBOARD LEVEL SCALING", PRINT);
    frame(x, 7.0, x + 78.0, h);
    let (mx, my) = (x + 39.0, (h + 7.0) / 2.0);
    let (rx, ry) = (33.0, (h - 7.0) / 2.0 - 11.0);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        s.line(&[(mx, my), (mx + sx * rx, my + sy * ry)], 0.8, PRINT);
        let bow: Vec<_> = (0..=12).map(|i| { let t = i as f32 / 12.0; (mx + sx * rx * t, my + sy * ry * t.powi(4)) }).collect();
        s.line(&bow, 0.8, PRINT);
    }
    s.line(&[(mx, 10.0), (mx, h - 9.0)], 0.5, PRINT.gamma_multiply(0.6));
    for (t, dx, y) in [("+LIN", -25.0, 12.5), ("+LIN", 25.0, 12.5), ("-LIN", -25.0, h - 5.0), ("-LIN", 25.0, h - 5.0), ("BREAK", 0.0, h - 5.0)] { s.text(mx + dx, y, 4.8, t, PRINT) }
    for (dy, t) in [(-7.0, "+EXP"), (7.0, "-EXP")] { for sx in [-1.0, 1.0] { s.text(mx + sx * 29.0, my + dy, 4.4, t, PRINT) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_operators_of_an_algorithm_stand_in_the_same_place() {
        for (i, a) in ALGORITHMS.iter().enumerate() {
            let at = places(a);
            for n in 0..6 {
                assert_eq!(at[n].1 == 0, a.carriers >> n & 1 == 1, "{}: {at:?}", i + 1);
                for m in 0..n { assert!(at[n].1 != at[m].1 || (at[n].0 - at[m].0).abs() > 0.99, "{}: {at:?}", i + 1) }
            }
        }
    }
}
