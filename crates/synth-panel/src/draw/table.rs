//! The table look: a wooden table with six octaves of keys, a ring on a wire over a strip that shows where the notes are, and a drawer of
//! ivory at the left for the other hand, with one large key in it. At the back stand four loudspeakers, each as what it is: a box, one with
//! springs, a gong, and a leaf with strings.
use super::fascia::{knob, toggle};
use super::*;

const INK: Color32 = Color32::from_rgb(0x2a, 0x1c, 0x12);
const IVORY: Color32 = Color32::from_rgb(0xee, 0xe6, 0xd0);
const BRASS: Color32 = Color32::from_rgb(0xc8, 0x9a, 0x44);
/// The drawer, and the plate for what the original lacks.
const DRAWER: Rect = Rect { min: pos2(18.0, 50.0), max: pos2(330.0, 688.0) };
const PLATE: Rect = Rect { min: pos2(1034.0, 50.0), max: pos2(1342.0, 330.0) };
/// The back of the room, where the speakers stand.
const ROOM: Rect = Rect { min: pos2(342.0, 44.0), max: pos2(1024.0, 334.0) };
/// The strip under the wire lies as wide as the keys.
const STRIP: Rect = Rect { min: pos2(346.0, 352.0), max: pos2(1340.0, 474.0) };
const KEYS: f32 = 486.0;
const RANGE: (u8, u8) = (24, 95);
const KNOB: f32 = 13.0;
const TAB: Vec2 = vec2(32.0, 34.0);
const CELL: Vec2 = vec2(34.0, 17.0);
/// The intensity key, and how far the mouse moves for all its way.
const KEY: Vec2 = vec2(74.0, 176.0);
pub const TRAVEL: f32 = 150.0;
const SPEAKER: Vec2 = vec2(60.0, 24.0);

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(18.0, 50.0), pos2(w - 18.0, h - 12.0)),
        keys: Rect::from_min_max(pos2(STRIP.min.x, KEYS), pos2(STRIP.max.x, h - 14.0)),
        range: RANGE,
        black_h: 122.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(900.0, 8.0), vec2(250.0, 27.0)),
        effects: Rect::from_min_size(pos2(w - 142.0, 9.0), vec2(96.0, 25.0)),
        list: Rect::from_min_max(ROOM.min + vec2(-4.0, 4.0), pos2(PLATE.max.x, STRIP.max.y)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Ring(_) => STRIP.size(),
        Kind::Fader => KEY,
        Kind::Button => TAB,
        Kind::Cap(_) => SPEAKER,
        Kind::Slide(names) => vec2(CELL.x * names.len() as f32, CELL.y + 6.0),
        _ => Vec2::splat(38.0),
    }
}

/// Where on the strip a note has its place, 0..1 of the ring's way, and back. A semitone is as wide everywhere, as on the wire.
fn cell() -> f32 { STRIP.width() / (RANGE.1 - RANGE.0 + 1) as f32 }
fn place(v: f32) -> f32 { STRIP.min.x + cell() * (0.5 + v * (RANGE.1 - RANGE.0) as f32) }
/// The ring's place for the mouse here, and how high it is on the strip: the volume.
pub(crate) fn finger(at: Pos2) -> (f32, f32) {
    let v = ((at.x - STRIP.min.x) / cell() - 0.5) / (RANGE.1 - RANGE.0) as f32;
    (v.clamp(0.0, 1.0), ((STRIP.max.y - 10.0 - at.y) / (STRIP.height() - 22.0)).clamp(0.02, 1.0))
}

pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Slide(names) = c.kind else { return None };
    let i = ((at.x - c.rect.min.x) / CELL.x).clamp(0.0, names.len() as f32 - 1.0) as usize;
    Some(names[i].1 as f32 / (names.len() as f32 - 1.0))
}

fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn label(p: &Pen, x: f32, y: f32, t: &str) {
    for (i, t) in t.split('\n').enumerate() { p.bold(pos2(x, y + 8.4 * i as f32), Align2::CENTER_CENTER, t, 7.2, INK); }
}

fn control(p: &Pen, c: &Placed, ps: &[P1], sh: &Shared, v: &View) {
    let _own = (!matches!(c.kind, Kind::Ring(_))).then(|| p.own(c));
    let q = &ps[c.index];
    let (at, ghost, hot, m) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)), c.rect.center());
    let learning = sh.learning() == Some(c.index);
    if learning { p.fill(if matches!(c.kind, Kind::Ring(_)) { c.rect } else { c.rect.expand(3.0) }, 5.0, AMBER.gamma_multiply(0.5)) }
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 14 } else { 0 }));
    match c.kind {
        Kind::Fader => intensity(p, c, at, sh.readings()[1], ghost, hot),
        Kind::Ring(_) => {}
        Kind::Button => {
            // a small wooden key that stays down
            let on = at > 0.5;
            let r = Rect::from_center_size(m, vec2(25.0, 30.0));
            p.fill(r.expand(1.6), 2.5, Color32::BLACK);
            let face = if on { Rect::from_min_max(r.min + vec2(0.0, 2.0), r.max) } else { Rect::from_min_max(r.min, r.max - vec2(0.0, 3.0)) };
            let c0 = if on { Color32::from_rgb(0xf4, 0xb4, 0x4e) } else { Color32::from_rgb(0xfa, 0xf6, 0xe8) };
            let c0 = mix(c0, Color32::WHITE, if hot { 0.3 } else { 0.0 });
            p.grad(face, &[(0.0, mix(c0, Color32::WHITE, 0.3)), (0.2, c0), (1.0, mix(c0, Color32::BLACK, 0.16))]);
            if ghost.is_some() { p.edge(r.expand(2.0), 3.0, 1.6, AMBER) }
            let (sign, name) = c.label.split_once('\n').unwrap_or((c.label, ""));
            p.bold(face.center(), Align2::CENTER_CENTER, sign, if sign.len() > 2 { 8.4 } else { 12.0 }, INK);
            label(p, m.x, r.max.y + 8.0, name);
        }
        Kind::Cap(_) => {
            let on = at > 0.5;
            toggle(p, m - vec2(17.0, 0.0), vec2(0.0, if on { -1.0 } else { 1.0 }), hot);
            if ghost.is_some() { p.edge(c.rect, 3.0, 1.4, AMBER) }
            p.bold(m + vec2(-6.0, 0.0), Align2::LEFT_CENTER, c.label, 8.0, if on { AMBER } else { IVORY.gamma_multiply(0.6) });
        }
        Kind::Slide(names) => {
            let r = Rect::from_center_size(m, vec2(CELL.x * names.len() as f32, CELL.y));
            p.fill(r.expand(1.4), 3.0, Color32::BLACK);
            p.grad(r, &[(0.0, g(0x20)), (1.0, g(0x34))]);
            for (i, (name, s)) in names.iter().enumerate() {
                let cell = Rect::from_min_size(r.min + vec2(CELL.x * i as f32, 0.0), CELL).shrink(1.0);
                let on = (at * (names.len() as f32 - 1.0)).round() as u8 == *s;
                if on { p.grad(cell, &[(0.0, Color32::from_rgb(0xfa, 0xf6, 0xe8)), (1.0, Color32::from_rgb(0xd2, 0xc6, 0xa8))]) }
                p.bold(cell.center(), Align2::CENTER_CENTER, name, 6.8, if on { INK } else { Color32::from_gray(0xb0) });
            }
            if ghost.is_some() { p.edge(r.expand(2.0), 3.0, 1.6, AMBER) }
            label(p, m.x, r.max.y + 8.6, c.label);
        }
        _ => {
            let steps = q.steps().filter(|n| *n < 10);
            for i in 0..=steps.unwrap_or(10) {
                let d = dir(i as f32 / steps.unwrap_or(10) as f32);
                p.line(m + d * (KNOB + 1.8), m + d * (KNOB + 4.2), 0.9, INK);
            }
            if let Some(g) = ghost { p.line(m + dir(g) * (KNOB + 0.5), m + dir(g) * (KNOB + 7.0), 2.4, Color32::from_rgb(0xe8, 0x80, 0x00)) }
            knob(p, m, KNOB, dir(at), c.accent, hot);
            label(p, m.x, m.y + 24.0, c.label);
        }
    }
}

/// The one key of the left hand, seen from above: a long black lever on a felt pad that goes down with what is played.
fn intensity(p: &Pen, c: &Placed, at: f32, heard: f32, ghost: Option<f32>, hot: bool) {
    let r = c.rect;
    p.fill(r.expand(3.0), 6.0, Color32::from_rgb(0x3a, 0x10, 0x10));
    p.grad(r, &[(0.0, Color32::from_rgb(0x4e, 0x12, 0x14)), (1.0, Color32::from_rgb(0x74, 0x20, 0x20))]);
    // what is heard, in the gap beside it
    let gauge = Rect::from_min_max(pos2(r.max.x - 11.0, r.min.y + 8.0), pos2(r.max.x - 5.0, r.max.y - 8.0));
    p.fill(gauge.expand(1.0), 2.0, Color32::BLACK);
    p.fill(Rect::from_min_max(pos2(gauge.min.x, gauge.max.y - gauge.height() * heard), gauge.max), 1.5, AMBER);
    if let Some(g) = ghost { p.line(pos2(gauge.min.x - 4.0, gauge.max.y - gauge.height() * g), pos2(gauge.max.x + 4.0, gauge.max.y - gauge.height() * g), 2.2, AMBER) }
    let down = at.max(heard);
    let top = Rect::from_min_max(r.min + vec2(9.0, 8.0 + 5.0 * down), pos2(r.max.x - 18.0, r.max.y - 12.0 + 5.0 * down));
    p.shadow(top, 5.0, 7.0 - 5.0 * down, 8.0, 200);
    p.fill(top, 5.0, Color32::BLACK);
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.grad(top.shrink(1.5), &[(0.0, g(0x50)), (0.03, g(0x30)), (0.8, g(0x1c)), (0.97, g(0x3a)), (1.0, g(0x14))]);
    // where the finger lies: hollowed by use
    let pit = Rect::from_center_size(pos2(top.center().x, top.max.y - 34.0), vec2(28.0, 40.0));
    p.shadow(pit, 13.0, 0.0, 8.0, 150);
    p.edge(pit, 13.0, 0.8, shine(40));
    label(p, r.center().x, r.max.y + 11.0, c.label);
}

fn cabinet(p: &Pen, r: Rect) {
    p.shadow(r, 3.0, 5.0, 12.0, 170);
    super::board(p, r);
    p.edge(r, 2.0, 1.2, shade(140));
}
/// Cloth stretched over an opening.
fn cloth(p: &Pen, r: Rect, lit: f32) {
    p.fill(r.expand(1.6), 3.0, Color32::from_rgb(0x20, 0x12, 0x0a));
    let c = mix(Color32::from_rgb(0x9a, 0x86, 0x5c), Color32::from_rgb(0xf0, 0xc0, 0x70), 0.5 * lit);
    p.grad(r, &[(0.0, mix(c, Color32::BLACK, 0.2)), (1.0, mix(c, Color32::BLACK, 0.42))]);
    for i in 1..(r.width() / 3.0) as usize { let x = r.min.x + 3.0 * i as f32; p.line(pos2(x, r.min.y), pos2(x, r.max.y), 0.6, shade(46)) }
    for i in 1..(r.height() / 3.0) as usize { let y = r.min.y + 3.0 * i as f32; p.line(pos2(r.min.x, y), pos2(r.max.x, y), 0.6, shade(38)) }
}

/// The four speakers over their switches; `on` and `lit`: switched on, and how much it sounds.
fn speaker(p: &Pen, i: usize, x: f32, on: bool, lit: f32) {
    let floor = 302.0;
    let lit = if on { lit } else { 0.0 };
    match i {
        0 => {
            let r = Rect::from_min_max(pos2(x - 58.0, 82.0), pos2(x + 58.0, floor));
            cabinet(p, r);
            cloth(p, r.shrink2(vec2(11.0, 12.0)), lit);
            let c = pos2(x, 186.0);
            p.disc(c, 40.0, shade(40), shade(90));
            p.disc(c, 14.0, shade(70), shade(40));
        }
        1 => {
            let r = Rect::from_min_max(pos2(x - 62.0, 82.0), pos2(x + 62.0, floor));
            cabinet(p, r);
            let hole = r.shrink2(vec2(10.0, 11.0));
            p.fill(hole, 2.0, Color32::from_rgb(0x14, 0x0e, 0x0a));
            p.disc(pos2(x, 192.0), 46.0, Color32::from_rgb(0x5c, 0x4c, 0x36), Color32::from_rgb(0x26, 0x1e, 0x16));
            p.disc(pos2(x, 192.0), 15.0, Color32::from_rgb(0x22, 0x1a, 0x12), Color32::from_rgb(0x54, 0x44, 0x30));
            for y in [hole.min.y + 12.0, hole.max.y - 12.0] { p.line(pos2(hole.min.x + 4.0, y), pos2(hole.max.x - 4.0, y), 3.4, Color32::from_gray(0x9a)) }
            for k in 0..6 {
                let (x, top, bottom) = (x - 40.0 + 16.0 * k as f32, hole.min.y + 14.0, hole.max.y - 14.0);
                let coils = 34 + 3 * (k % 3);
                let pts: Vec<Pos2> = (0..=coils).map(|j| p.at(pos2(x + if j % 2 == 0 { -4.6 } else { 4.6 }, top + (bottom - top) * j as f32 / coils as f32))).collect();
                p.p.add(Shape::line(pts.iter().map(|q| *q + vec2(1.2, 0.8) * p.s).collect(), Stroke::new(1.6 * p.s, shade(170))));
                p.p.add(Shape::line(pts, Stroke::new(1.3 * p.s, mix(Color32::from_gray(0xb4), AMBER, lit))));
            }
        }
        2 => {
            // on its stand
            let wood = Color32::from_rgb(0x3c, 0x22, 0x12);
            for s in [-1.0, 1.0] {
                p.line(pos2(x + s * 70.0, 88.0), pos2(x + s * 70.0, floor), 6.0, wood);
                p.line(pos2(x + s * 52.0, floor - 2.0), pos2(x + s * 84.0, floor - 2.0), 6.0, wood);
                p.line(pos2(x + s * 38.0, 92.0), pos2(x + s * 32.0, 140.0), 1.4, Color32::from_gray(0x90));
            }
            p.line(pos2(x - 78.0, 89.0), pos2(x + 78.0, 89.0), 7.0, wood);
            let c = pos2(x, 196.0);
            p.shadow(Rect::from_center_size(c, Vec2::splat(124.0)), 62.0, 6.0, 12.0, 160);
            let hue = mix(Color32::from_rgb(0xb0, 0x78, 0x30), Color32::from_rgb(0xff, 0xd8, 0x80), 0.6 * lit);
            p.disc(c, 62.0, mix(hue, Color32::WHITE, 0.25), mix(hue, Color32::BLACK, 0.6));
            p.disc(c, 54.0, mix(hue, Color32::BLACK, 0.12), mix(hue, Color32::BLACK, 0.42));
            for k in 0..9 { p.p.circle_stroke(p.at(c), (50.0 - 3.6 * k as f32) * p.s, Stroke::new(0.8 * p.s, if k % 2 == 0 { shade(60) } else { shine(26) })); }
            p.disc(c, 15.0, mix(hue, Color32::WHITE, 0.35), mix(hue, Color32::BLACK, 0.3));
        }
        _ => {
            // a leaf: round at its foot, pointed at its head
            let c = pos2(x, 214.0);
            let edge = |k: f32| -> Vec<Pos2> {
                (0..=64).map(|i| {
                    let t = std::f32::consts::TAU * i as f32 / 64.0;
                    // up is towards the point
                    let up = -t.cos();
                    let y = if up > 0.0 { -132.0 * up } else { -74.0 * up };
                    let wide = if up > 0.0 { 58.0 * t.sin() * (1.0 - 0.35 * up * up) } else { 58.0 * t.sin() };
                    c + vec2(wide, y) * k
                }).collect()
            };
            p.fill(Rect::from_center_size(pos2(x, floor - 4.0), vec2(66.0, 9.0)), 3.0, Color32::from_rgb(0x30, 0x1a, 0x0e));
            let shape = |k: f32, col: Color32| {
                let mut m = Mesh::default();
                m.colored_vertex(p.at(c), col);
                for q in edge(k) { m.colored_vertex(p.at(q), mix(col, Color32::BLACK, 0.34 + 0.2 * (q.x - c.x) / 58.0)) }
                for i in 0..64 { m.add_triangle(0, 1 + i, 2 + i) }
                p.p.add(Shape::mesh(m));
            };
            shape(1.0, Color32::from_rgb(0x5a, 0x30, 0x16));
            shape(0.93, mix(Color32::from_rgb(0xc4, 0x80, 0x3c), Color32::from_rgb(0xff, 0xd0, 0x80), 0.4 * lit));
            p.disc(pos2(x, 236.0), 17.0, Color32::from_rgb(0x24, 0x12, 0x08), Color32::from_rgb(0x3a, 0x20, 0x10));
            for y in [122.0, 268.0] {
                let half = if y < 200.0 { 18.0 } else { 34.0 };
                p.line(pos2(x - half, y), pos2(x + half, y), 3.0, Color32::from_rgb(0x2a, 0x16, 0x0a));
            }
            for k in 0..12 {
                let t = k as f32 / 11.0 - 0.5;
                p.line(pos2(x + 32.0 * t, 122.0), pos2(x + 62.0 * t, 268.0), 0.9, mix(Color32::from_gray(0xe0), Color32::from_rgb(0xff, 0xe0, 0x90), lit));
            }
        }
    }
}

/// The strip with a hollow for each white note and a stud for each black one, the wire, and the ring on it.
fn strip(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let r = STRIP;
    p.fill(r.expand(3.0), 3.0, Color32::from_rgb(0x1c, 0x0e, 0x08));
    p.grad(r, &[(0.0, Color32::from_rgb(0x22, 0x1c, 0x18)), (1.0, Color32::from_rgb(0x36, 0x2c, 0x24))]);
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let foot = r.max.y - 10.0;
    // how high for how loud
    for i in 0..=4 {
        let y = foot - (r.height() - 22.0) * i as f32 / 4.0;
        p.line(pos2(r.min.x, y), pos2(r.max.x, y), 0.7, shine(if i % 4 == 0 { 34 } else { 16 }));
    }
    for n in RANGE.0..=RANGE.1 {
        let x = place((n - RANGE.0) as f32 / (RANGE.1 - RANGE.0) as f32);
        if n % 12 == 0 { p.line(pos2(x, r.min.y + 3.0), pos2(x, foot + 6.0), 0.9, shine(56)) }
        let c = pos2(x, foot);
        if black(n) { p.disc(c, 3.0, Color32::from_gray(0xf0), Color32::from_gray(0x70)) } else { p.disc(c, 4.4, Color32::from_gray(0x06), IVORY.gamma_multiply(0.6)) }
        if n % 12 == 0 { p.bold(pos2(x + 4.0, r.min.y + 8.0), Align2::LEFT_CENTER, &format!("C{}", n / 12 - 1), 7.0, IVORY.gamma_multiply(0.75)); }
    }
    let y = r.min.y + 30.0;
    p.line(pos2(r.min.x, y + 2.0), pos2(r.max.x, y + 2.0), 1.6, shade(150));
    p.line(pos2(r.min.x, y), pos2(r.max.x, y), 1.4, Color32::from_gray(0xd0));
    for x in [r.min.x + 3.0, r.max.x - 3.0] { p.disc(pos2(x, y), 5.0, BRASS, mix(BRASS, Color32::BLACK, 0.5)) }
    let Some(c) = l.controls.iter().find(|c| matches!(c.kind, Kind::Ring(_))) else { return };
    let _own = p.owns(Hit::Control(c.index), IVORY);
    let [at, level, ..] = sh.readings();
    let m = pos2(place(at), y);
    if let Some(g) = sh.ghost(c.index) { p.line(pos2(place(g), y - 14.0), pos2(place(g), y + 14.0), 2.4, AMBER) }
    let hot = v.hover == Some(Hit::Control(c.index));
    // where the automation has it, if that is somewhere else
    let kept = place(ps[c.index].value());
    if (kept - m.x).abs() > 3.0 { p.p.circle_stroke(p.at(pos2(kept, y)), 5.0 * p.s, Stroke::new(1.0 * p.s, shine(60))); }
    for (big, a) in [(30.0, 0.10), (21.0, 0.16)] { p.p.circle_filled(p.at(m), big * p.s, AMBER.gamma_multiply(a * (0.3 + 2.4 * level).min(1.5))); }
    p.line(pos2(m.x, y + 10.0), pos2(m.x, foot - 6.0), 0.9, AMBER.gamma_multiply(0.35 + 0.65 * level));
    let gold = mix(BRASS, Color32::WHITE, if hot { 0.35 } else { 0.12 });
    p.p.circle_stroke(p.at(m + vec2(0.8, 1.8)), 10.0 * p.s, Stroke::new(4.4 * p.s, shade(140)));
    p.p.circle_stroke(p.at(m), 10.0 * p.s, Stroke::new(4.4 * p.s, mix(gold, Color32::BLACK, 0.35)));
    p.p.circle_stroke(p.at(m - vec2(0.4, 0.6)), 10.0 * p.s, Stroke::new(2.4 * p.s, gold));
}

fn plate(p: &Pen, r: Rect, style: Style) {
    p.shadow(r, 4.0, 4.0, 10.0, 160);
    p.fill(r.expand(2.0), 4.0, Color32::from_rgb(0x2a, 0x14, 0x0a));
    p.grad(r, &[(0.0, style.top), (1.0, style.bottom)]);
    p.edge(r.shrink(3.0), 3.0, 0.8, INK.gamma_multiply(0.45));
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    // the room behind the table
    p.grad(Rect::from_min_max(Pos2::ZERO, pos2(w, ROOM.max.y)), &[(0.0, Color32::from_rgb(0x1c, 0x24, 0x26)), (1.0, Color32::from_rgb(0x3a, 0x46, 0x46))]);
    super::board(p, Rect::from_min_max(pos2(0.0, 306.0), pos2(w, h)));
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, 42.0)), &[(0.0, Color32::from_gray(0x0e)), (1.0, Color32::from_rgb(0x1a, 0x20, 0x22))]);
    let name = p.p.text(p.at(pos2(30.0, 22.0)), Align2::LEFT_CENTER, def.name, FontId::new(27.0 * p.s, cabinet::script()), mix(BRASS, Color32::WHITE, 0.35));
    p.text(pos2(name.max.x / p.s + 16.0, 25.0), Align2::LEFT_CENTER, def.tagline, 11.5, IVORY.gamma_multiply(0.7));
    for (x, on, colour, name) in [(740.0, sh.sounding() != 0, LED, "KEY"), (800.0, sh.learning().is_some(), AMBER, "LEARN")] {
        p.led(pos2(x, 22.0), on, colour);
        p.text(pos2(x + 10.0, 22.0), Align2::LEFT_CENTER, name, 9.0, IVORY.gamma_multiply(0.7));
    }
    display(p, l, ps, sh, v, preset, 0x4c);

    let [_, level, shaken, strings] = sh.readings();
    let switches = l.controls.iter().filter(|c| matches!(c.kind, Kind::Cap(_)));
    for (i, c) in switches.enumerate() { speaker(p, i, c.rect.center().x, ps[c.index].value() > 0.5, [level, shaken, shaken, strings][i]) }
    plate(p, PLATE, def.style);
    plate(p, DRAWER, def.style);
    for (r, title, _) in &l.sections {
        if !title.is_empty() { p.bold(pos2(r.min.x, r.min.y), Align2::LEFT_CENTER, title, 8.4, INK.gamma_multiply(0.8)); }
    }
    for [a, b, c, d] in &l.rules { p.line(pos2(*a, *b), pos2(*c, *d), 0.9, INK.gamma_multiply(0.5)) }
    for (x, y, t) in &l.prints { p.bold(pos2(*x, *y), Align2::CENTER_CENTER, t, 7.0, INK.gamma_multiply(0.8)); }
    for c in &l.controls { control(p, c, ps, sh, v) }
    strip(p, l, ps, sh, v);

    let bed = Rect::from_min_max(pos2(STRIP.min.x - 4.0, KEYS - 4.0), pos2(STRIP.max.x + 4.0, h - 10.0));
    p.fill(bed, 2.0, Color32::BLACK);
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(bed.min, vec2(bed.width(), 14.0)), &[(0.0, shade(210)), (1.0, shade(0))]);
}
