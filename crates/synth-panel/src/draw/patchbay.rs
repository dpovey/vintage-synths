//! The patch-panel look: a black case whose panel leans back behind three octaves of wide keys, fine white print, black knobs with a
//! white pointer, and at the right nickel jacks between the boxes and lines of a printed flow chart, with cables hanging over it all.
use super::moulded::lettering;
use super::*;

const SIDE: f32 = 24.0;
/// The panel, and the keys.
const TOP: f32 = 30.0;
const FOOT: f32 = 522.0;
const KEYS: f32 = 548.0;
const FRONT: f32 = 12.0;
/// The block left of the keys.
const BLOCK: f32 = 176.0;

const KNOB: f32 = 16.5;
const BIG: f32 = 23.0;
const JACK: f32 = 12.5;
const SMALL: f32 = 6.6;
const TITLE: f32 = 7.6;
/// Print inside the boxes of the flow chart.
const BOXED: f32 = 5.0;
const TINY: f32 = 5.6;

const CABLES: [Color32; 7] = [
    Color32::from_rgb(0xd9, 0x3a, 0x2f), Color32::from_rgb(0xe8, 0xb4, 0x22), Color32::from_rgb(0x2f, 0x7f, 0xd0), Color32::from_rgb(0x37, 0xa3, 0x5a),
    Color32::from_rgb(0xe9, 0xe6, 0xdc), Color32::from_rgb(0xe8, 0x74, 0x1f), Color32::from_rgb(0x9a, 0x5c, 0xc6),
];

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(SIDE, TOP), pos2(w - SIDE, FOOT)),
        keys: Rect::from_min_max(pos2(SIDE + BLOCK, KEYS), pos2(w - SIDE - 4.0, h - FRONT)),
        range: (48, 84),
        black_h: 98.0,
        wheels: vec![Rect::from_center_size(pos2(SIDE + 66.0, KEYS + 70.0), vec2(26.0, 84.0))],
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(894.0, 398.0), vec2(250.0, 28.0)),
        effects: Rect::from_min_size(pos2(1196.0, 400.0), vec2(104.0, 25.0)),
        list: Rect::from_min_max(pos2(SIDE + 10.0, TOP + 8.0), pos2(w - SIDE - 10.0, 386.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Rotary(_) => Vec2::splat(2.0 * BIG + 34.0),
        Kind::BigDial(_) => Vec2::splat(2.0 * BIG + 12.0),
        Kind::Rocker(_) => vec2(66.0, 26.0),
        Kind::Pad(_) => vec2(36.0, 36.0),
        _ => Vec2::splat(2.0 * KNOB + 14.0),
    }
}

/// Seven o'clock to five o'clock.
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// Position `i` of `n`: from ten o'clock, 34 degrees apart.
fn turn(i: f32, n: usize) -> Vec2 {
    let a = (270.0 + 34.0 * (i - (n as f32 - 1.0) / 2.0)).to_radians();
    vec2(a.cos(), a.sin())
}

/// The value of the printed position the mouse points at, away from the knob itself.
pub fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Rotary(names) = c.kind else { return None };
    let d = at - c.rect.center();
    if d.length() < BIG + 2.0 || d.y > 0.0 { return None }
    let n = names.len();
    let i = (0..n).max_by(|&a, &b| turn(a as f32, n).dot(d).total_cmp(&turn(b as f32, n).dot(d)))?;
    Some(i as f32 / (n as f32 - 1.0))
}

pub(super) fn fine(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32) {
    p.p.text(p.at(at), a, t, FontId::new(size * p.s, diagram::lettering()), p.ink());
}
/// Lines of print around a middle.
fn lines(p: &Pen, at: Pos2, t: &str, size: f32) {
    let n = t.split('\n').count() as f32;
    for (i, line) in t.split('\n').enumerate() {
        let y = at.y + (i as f32 - (n - 1.0) / 2.0) * size * 1.08;
        if line.starts_with('~') { symbol(p, pos2(at.x, y), line) } else { fine(p, pos2(at.x, y), Align2::CENTER_CENTER, line, size) }
    }
}
fn trace(p: &Pen, c: Pos2, pts: &[(f32, f32)], w: f32) {
    let pts = pts.iter().map(|(x, y)| p.at(c + vec2(*x, *y))).collect();
    p.p.add(Shape::line(pts, Stroke::new(w * p.s, p.ink())));
}
fn symbol(p: &Pen, c: Pos2, name: &str) {
    let pts: &[(f32, f32)] = match name {
        "~tri" => &[(-4.5, 2.6), (0.0, -2.6), (4.5, 2.6)],
        "~saw" => &[(-4.0, 2.6), (3.0, -2.6), (3.0, 2.6)],
        "~fall" => &[(-3.0, 2.6), (-3.0, -2.6), (4.0, 2.6)],
        "~square" => &[(-5.0, 2.6), (-2.5, 2.6), (-2.5, -2.6), (2.5, -2.6), (2.5, 2.6), (5.0, 2.6)],
        "~narrow" => &[(-4.0, 2.6), (-1.2, 2.6), (-1.2, -2.6), (1.2, -2.6), (1.2, 2.6), (4.0, 2.6)],
        "~noise" => &[(-6.0, 0.0), (-4.5, -2.0), (-3.0, 2.4), (-1.6, -2.8), (0.0, 1.6), (1.4, -1.6), (3.0, 2.8), (4.4, -1.8), (6.0, 0.4)],
        // the shapes a generator goes through as its knob is turned
        "~leans" => {
            for (x, n) in [(-11.0, "~fall"), (0.0, "~tri"), (11.0, "~saw")] { symbol(p, c + vec2(x, 0.0), n) }
            return;
        }
        "~widths" => {
            trace(p, c - vec2(11.0, 0.0), &[(-5.0, 2.6), (-4.0, 2.6), (-4.0, -2.6), (2.6, -2.6), (2.6, 2.6), (5.0, 2.6)], 0.9);
            symbol(p, c, "~square");
            return symbol(p, c + vec2(11.0, 0.0), "~narrow");
        }
        "~up" => &[(-9.0, 2.6), (-7.0, 2.6), (-3.0, -2.6), (4.0, -2.6), (8.0, 2.6)],
        "~down" => &[(-9.0, -2.6), (-7.0, -2.6), (-3.0, 2.6), (4.0, 2.6), (8.0, -2.6)],
        "~dip" => &[(-9.0, -2.6), (-5.0, 2.6), (-1.0, 0.0), (4.0, 0.0), (8.0, -2.6)],
        // a contact to ground
        "~gate" => {
            fine(p, c + vec2(3.0, 0.0), Align2::LEFT_CENTER, "GND", TINY);
            &[(-11.0, -2.6), (-5.0, -2.6), (-5.0, 2.6), (1.0, 2.6)]
        }
        "~wheel" => &[(-8.0, 2.4), (-6.0, -0.6), (-2.5, -2.4), (2.5, -2.4), (6.0, -0.6), (8.0, 2.4), (-8.0, 2.4)],
        _ => &[(-4.0, -2.6), (4.0, -2.6), (4.0, -1.0), (1.4, -1.0), (1.4, 2.6), (-1.4, 2.6), (-1.4, -1.0), (-4.0, -1.0), (-4.0, -2.6)],
    };
    trace(p, c, pts, 0.9);
}

/// A black knob with a flat face, a grip towards its edge, and a white line on it.
fn knob(p: &Pen, c: Pos2, r: f32, d: Vec2, hot: bool) {
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * r)), r, 6.0, 11.0, 220);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x12 } else { 0 });
    p.disc(c, r, g(0x46), g(0x05));
    for i in 0..30 {
        let t = std::f32::consts::TAU * i as f32 / 30.0;
        let e = vec2(t.cos(), t.sin());
        p.line(c + e * (r * 0.84), c + e * (r - 0.6), 0.9, shade(150));
    }
    p.disc(c, r * 0.8, g(0x33), g(0x16));
    p.disc(c, r * 0.7, g(0x1c), g(0x24));
    p.line(c + d * (r * 0.12), c + d * (r * 0.94), 2.1, Color32::from_gray(0xf6));
}

fn dial(p: &Pen, c: Pos2, r: f32, marks: &[(f32, &str)], v: f32, ghost: Option<f32>, hot: bool) {
    for (at, text) in marks {
        let d = dir(*at);
        p.line(c + d * (r + 2.5), c + d * (r + 5.5), 0.9, p.ink());
        lines(p, c + d * (r + 7.0) + d * vec2(3.4 + 1.6 * text.chars().count() as f32, 4.4), text, SMALL);
    }
    if let Some(g) = ghost { p.line(c + dir(g) * (r + 1.0), c + dir(g) * (r + 7.5), 2.6, AMBER) }
    knob(p, c, r, dir(v), hot);
}

/// Its knob without marks, for a plate in `RACK`.
pub(super) fn bare(p: &Pen, c: Pos2, r: f32, v: f32, ghost: Option<f32>, hot: bool) {
    if let Some(g) = ghost { p.line(c + dir(g) * r, c + dir(g) * (r + 6.0), 2.4, AMBER) }
    knob(p, c, r, dir(v), hot);
}

fn rotary(p: &Pen, c: Pos2, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let last = names.len() as f32 - 1.0;
    for (i, name) in names.iter().enumerate() {
        let d = turn(i as f32, names.len());
        p.line(c + d * (BIG + 3.0), c + d * (BIG + 7.0), 1.0, p.ink());
        lines(p, c + d * (BIG + 9.0) + d * vec2(8.0, 6.0), name, 7.2);
    }
    if let Some(g) = ghost { let d = turn(g * last, names.len()); p.line(c + d * (BIG + 1.0), c + d * (BIG + 8.0), 2.6, AMBER) }
    knob(p, c, BIG, turn((v * last).round(), names.len()), hot);
}

fn slide(p: &Pen, c: Pos2, r: &Rocker, on: bool, ghost: Option<f32>, hot: bool) {
    let slot = Rect::from_center_size(c, vec2(26.0, 11.0));
    p.fill(slot.expand(1.5).translate(vec2(0.0, 0.8)), 2.0, p.bevel());
    p.fill(slot.expand(1.2), 2.0, Color32::BLACK);
    let first = on == r.first_is_on;
    let cap = Rect::from_center_size(c + vec2(if first { -6.0 } else { 6.0 }, 0.0), vec2(13.0, 10.0));
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.grad(cap, &[(0.0, g(0xe0)), (0.2, g(0xb4)), (0.85, g(0x84)), (1.0, g(0x50))]);
    for x in [-3.0, 0.0, 3.0] { p.line(cap.center() + vec2(x, -3.6), cap.center() + vec2(x, 3.6), 0.8, shade(120)) }
    if ghost.is_some() { p.edge(slot.expand(4.0), 3.0, 1.4, AMBER) }
    fine(p, c - vec2(19.0, 0.0), Align2::RIGHT_CENTER, r.ends[0], SMALL);
    fine(p, c + vec2(19.0, 0.0), Align2::LEFT_CENTER, r.ends[1], SMALL);
}

fn control(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool, held: bool) {
    let at = c.rect.center();
    let below = match c.kind {
        Kind::Dial(marks) => { dial(p, at, KNOB, marks, v, ghost, hot); KNOB + 16.0 }
        Kind::BigDial(marks) => { dial(p, at, BIG, marks, v, ghost, hot); BIG + 16.0 }
        Kind::Rotary(names) => { rotary(p, at, names, v, ghost, hot); BIG + 12.0 }
        Kind::Rocker(r) => { slide(p, at, r, v > 0.5, ghost, hot); 14.0 }
        Kind::Pad(_) => {
            p.disc(at, 13.0, Color32::from_gray(0x60), Color32::from_gray(0x10));
            let down = held || v > 0.5;
            if !down { p.shadow(Rect::from_center_size(at, vec2(18.0, 18.0)), 9.0, 3.0, 5.0, 170) }
            let g = |x: u8| Color32::from_gray(x + if hot { 0x10 } else { 0 });
            p.disc(at, if down { 8.6 } else { 9.6 }, g(if down { 0x90 } else { 0xe4 }), g(0x60));
            if ghost.is_some() { p.edge(Rect::from_center_size(at, vec2(32.0, 32.0)), 16.0, 1.4, AMBER) }
            24.0
        }
        _ => return,
    };
    lines(p, at + vec2(0.0, below), c.label, SMALL);
}

/// A thumb wheel seen through its slot, with a white band at its middle.
fn wheel(p: &Pen, r: Rect, v: f32, hot: bool) {
    p.fill(r.expand(3.0).translate(vec2(0.0, 0.9)), 2.0, p.bevel());
    p.fill(r.expand(3.0), 2.0, Color32::BLACK);
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.grad(r, &[(0.0, g(0x08)), (0.3, g(0x34)), (0.5, g(0x4c)), (0.7, g(0x34)), (1.0, g(0x08))]);
    let at = |a: f32| r.center().y - (a + 0.95 * v).sin() * r.height() * 0.5;
    for i in -13..=13 {
        let a = i as f32 * 0.19;
        if (a + 0.95 * v).abs() < 1.5 { p.line(pos2(r.min.x, at(a)), pos2(r.max.x, at(a)), 2.0, shade(170)) }
    }
    p.grad(Rect::from_min_max(pos2(r.min.x, at(0.07)), pos2(r.max.x, at(-0.07))), &[(0.0, g(0xc0)), (0.4, g(0xf0)), (1.0, g(0x90))]);
}

fn arrow(p: &Pen, from: Pos2, to: Pos2) {
    let d = (to - from).normalized();
    let side = vec2(-d.y, d.x);
    p.p.add(Shape::convex_polygon([to, to - d * 4.6 + side * 2.0, to - d * 4.6 - side * 2.0].map(|q| p.at(q)).to_vec(), p.ink(), Stroke::NONE));
}

/// A nickel-plated socket. `ring`: a loose plug would fit here.
fn jack(p: &Pen, j: &Socket, hot: bool, ring: bool) {
    let c = pos2(j.x, j.y);
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * JACK)), JACK, 2.5, 5.0, 200);
    upright::metal(p, c, JACK, if hot { 0x10 } else { 0 });
    // the nut's six flats
    let hex: Vec<Pos2> = (0..6).map(|i| { let t = (60.0 * i as f32 + 12.0).to_radians(); p.at(c + vec2(t.cos(), t.sin()) * (JACK - 1.2)) }).collect();
    p.p.add(Shape::closed_line(hex, Stroke::new(0.8 * p.s, shade(110))));
    p.p.circle_stroke(p.at(c), 7.9 * p.s, Stroke::new(1.4 * p.s, shine(190)));
    p.disc(c, 6.6, Color32::from_gray(0x04), Color32::from_gray(0x1c));
    if ring { p.p.circle_stroke(p.at(c), (JACK + 2.5) * p.s, Stroke::new(1.8 * p.s, AMBER)); }
    lines(p, c - vec2(0.0, JACK + 6.0 + if j.above.contains('\n') { 3.0 } else { 0.0 }), j.above, TINY + 0.4);
    lines(p, c + vec2(0.0, JACK + 6.0), j.below, TINY);
}

/// A plug in a jack, seen end on.
fn plug(p: &Pen, c: Pos2, col: Color32) {
    p.shadow(Rect::from_center_size(c, Vec2::splat(15.0)), 7.5, 3.0, 6.0, 190);
    p.disc(c, 7.8, mix(col, Color32::WHITE, 0.35), mix(col, Color32::BLACK, 0.55));
    p.disc(c, 4.6, mix(col, Color32::BLACK, 0.15), mix(col, Color32::BLACK, 0.45));
}
fn cable(p: &Pen, a: Pos2, b: Pos2, col: Color32) {
    let far = a.distance(b);
    // it hangs: the ends leave downwards, and a long one sinks further
    let sag = 16.0 + 0.32 * far;
    let pts: Vec<Pos2> = (0..=40).map(|i| {
        let t = i as f32 / 40.0;
        a + (b - a) * t + vec2(0.0, sag * 4.0 * t * (1.0 - t) * (1.0 - 0.25 * (2.0 * t - 1.0).powi(2)))
    }).collect();
    let draw = |off: Vec2, w: f32, c: Color32| {
        p.p.add(Shape::line(pts.iter().map(|q| p.at(*q + off)).collect(), Stroke::new(w * p.s, c)));
    };
    draw(vec2(2.0, 5.0), 6.0, shade(80));
    draw(Vec2::ZERO, 5.0, mix(col, Color32::BLACK, 0.5));
    draw(vec2(-0.3, -0.4), 3.7, col);
    draw(vec2(-0.6, -1.1), 1.0, mix(col, Color32::WHITE, 0.45));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, cables: &Board) {
    let (w, h) = (l.size.x, l.size.y);
    let sounding = sh.sounding();
    let grain = |r: Rect, seed: u32, n: usize| {
        let mut rnd = synth_noise(seed);
        for _ in 0..n {
            let at = pos2(r.min.x + r.width() * rnd(), r.min.y + r.height() * rnd());
            let c = if rnd() > 0.5 { shine(10) } else { shade(60) };
            p.fill(Rect::from_center_size(at, vec2(1.0, 1.0)), 0.0, c);
        }
    };
    let plate = Rect::from_min_max(pos2(SIDE, TOP), pos2(w - SIDE, FOOT));
    p.grad(plate, &[(0.0, def.style.top), (1.0, def.style.bottom)]);

    // printing
    for [a, b, c, d] in &l.rules { p.line(pos2(*a, *b), pos2(*c, *d), 1.7, p.ink()) }
    for (r, title, _) in &l.sections {
        for (i, line) in title.split('\n').enumerate() { fine(p, r.min + vec2(7.0, 8.0 + 9.6 * i as f32), Align2::LEFT_CENTER, line, TITLE) }
    }
    for (points, tip) in &l.paths {
        p.p.add(Shape::line(points.iter().map(|q| p.at(*q)).collect(), Stroke::new(0.9 * p.s, p.ink())));
        if let ([.., a, b], true) = (points.as_slice(), tip) { arrow(p, *a, *b) }
    }
    for (r, name) in &l.blocks {
        p.edge(*r, 0.0, 1.1, p.ink());
        let n = name.split('\n').count() as f32;
        for (i, line) in name.split('\n').enumerate() {
            fine(p, pos2(r.min.x + 3.0, r.center().y + (i as f32 - (n - 1.0) / 2.0) * 6.2), Align2::LEFT_CENTER, line, BOXED);
        }
    }
    for (x, y, t) in &l.prints { lines(p, pos2(*x, *y), t, SMALL) }
    for (at, on) in l.lights.iter().zip(sh.readings()) { p.led(*at, on > 0.5, LED) }

    for c in &l.controls {
        if c.rect.center().y > FOOT { continue }
        if sh.learning() == Some(c.index) { p.fill(c.rect, 5.0, AMBER.gamma_multiply(0.45)) }
        control(p, c, ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)), false);
    }

    // the name, where the original's is
    p.p.text(p.at(pos2(1312.0, 470.0)), Align2::RIGHT_CENTER, def.name, FontId::new(31.0 * p.s, lettering()), p.ink());
    fine(p, pos2(1311.0, 494.0), Align2::RIGHT_CENTER, def.tagline, 14.0);
    for (x, on, colour, name) in [(900.0, sounding != 0, LED, "GATE"), (960.0, sh.learning().is_some(), AMBER, "LEARN")] {
        p.led(pos2(x, 446.0), on, colour);
        fine(p, pos2(x + 9.0, 446.0), Align2::LEFT_CENTER, name, SMALL);
    }
    display(p, l, ps, sh, v, preset, 0x30);

    // the ledge, the block left of the keys, and the keys
    p.grad(Rect::from_min_max(pos2(SIDE, FOOT), pos2(w - SIDE, KEYS)), &[(0.0, Color32::from_gray(0x2c)), (0.12, Color32::from_gray(0x14)), (1.0, Color32::from_gray(0x08))]);
    let block = Rect::from_min_max(pos2(SIDE, KEYS), pos2(SIDE + BLOCK, h - FRONT));
    p.fill(Rect::from_min_max(pos2(SIDE, KEYS), pos2(w - SIDE, h - FRONT)), 0.0, Color32::from_gray(0x04));
    p.grad(block, &[(0.0, Color32::from_gray(0x16)), (1.0, Color32::from_gray(0x22))]);
    grain(block, 5, 500);
    for (i, r) in l.wheels.iter().enumerate() { wheel(p, *r, sh.wheel(i), v.hover == Some(Hit::Wheel(i))) }
    for c in l.controls.iter().filter(|c| c.rect.center().y > FOOT) {
        if sh.learning() == Some(c.index) { p.fill(c.rect, 5.0, AMBER.gamma_multiply(0.45)) }
        control(p, c, ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)), sh.panel_pad.load(Relaxed) as usize == c.index);
    }
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(SIDE, KEYS), vec2(w - 2.0 * SIDE, 9.0)), &[(0.0, shade(200)), (1.0, shade(0))]);

    // the case: its top, sides and front
    let case = |r: Rect, a: u8, b: u8, seed: u32| {
        p.grad(r, &[(0.0, Color32::from_gray(a)), (1.0, Color32::from_gray(b))]);
        grain(r, seed, (r.area() / 24.0) as usize);
    };
    case(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, TOP)), 0x40, 0x2c, 1);
    p.line(pos2(SIDE, TOP), pos2(w - SIDE, TOP), 1.2, shade(220));
    case(Rect::from_min_max(pos2(0.0, h - FRONT), pos2(w, h)), 0x26, 0x10, 2);
    for (x, seed) in [(0.0, 3), (w - SIDE, 4)] {
        case(Rect::from_min_max(pos2(x, 0.0), pos2(x + SIDE, h)), 0x2e, 0x18, seed);
        p.line(pos2(x + 0.6, 0.0), pos2(x + 0.6, h), 1.0, shine(26));
    }
    p.line(pos2(SIDE, 0.0), pos2(SIDE, h), 1.6, shade(210));
    p.line(pos2(w - SIDE, 0.0), pos2(w - SIDE, h), 1.6, shade(210));

    // jacks, then the cables over everything
    let place = |i: usize| l.jacks.iter().find(|j| j.index == i).map(|j| pos2(j.x, j.y));
    let loose = v.loose.filter(|c| c.out);
    for j in &l.jacks { jack(p, j, v.hover == Some(Hit::Jack(j.index)), loose.is_some_and(|c| cables.pair(c.fixed, j.index).is_some())) }
    let mut hanging: Vec<(Pos2, Pos2, usize)> = cables.cables().into_iter().filter_map(|(o, i, _)| Some((place(o)?, place(i)?, o))).collect();
    if let Some(c) = loose && let Some(at) = place(c.fixed) { hanging.push((at, c.at, c.fixed)) }
    for (a, b, o) in &hanging { cable(p, *a, *b, CABLES[o % CABLES.len()]) }
    for (a, b, o) in &hanging { for c in [a, b] { plug(p, *c, CABLES[o % CABLES.len()]) } }
}
