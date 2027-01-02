//! The look of a pedal in a box on the floor, seen from above: folded steel under smooth paint, a row of large black knobs, the name across the middle and a foot
//! switch below. The first section is the box, and its accent the paint. It shares its floor, cables and switch with the wah.
use super::{*, wedge::{SWITCH, cable, switch}};

const KNOB: f32 = 30.0;
/// The part of the box that faces up, between the edges where the steel is folded down.
const FOLD: f32 = 12.0;
/// The slot that a small switch slides in.
const SLOT: Vec2 = vec2(38.0, 14.0);
/// What is printed on a light plate.
const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
/// Push buttons in a row, of which one stays down: a button, and from one to the next.
const CAP: Vec2 = vec2(46.0, 30.0);
const APART: f32 = 72.0;

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Button => Vec2::splat(2.0 * SWITCH + 6.0),
        Kind::Switch(_) => SLOT + vec2(12.0, 10.0),
        Kind::Choice(names) => vec2(APART * names.len() as f32, CAP.y + 40.0),
        _ => Vec2::splat(2.0 * KNOB + 8.0),
    }
}

/// The side of a small switch that was pushed, or which of the buttons in a row.
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    match c.kind {
        Kind::Switch(_) => Some(if at.x < c.rect.center().x { 0.0 } else { 1.0 }),
        Kind::Choice(names) => {
            let last = (names.len() - 1).max(1) as f32;
            Some(((at.x - c.rect.min.x) / APART).floor().clamp(0.0, last) / last)
        }
        _ => None,
    }
}

fn case(p: &Pen, r: Rect, paint: Color32) {
    p.shadow(r, 7.0, 8.0, 18.0, 220);
    p.fill(r, 6.0, mix(paint, Color32::BLACK, 0.7));
    // the sides fall away to the left and right, and the top is one flat sheet
    let top = Rect::from_min_max(r.min + vec2(FOLD, 1.5), r.max - vec2(FOLD, 3.0));
    for (side, x) in [(-1.0, r.min.x + 1.5), (1.0, r.max.x - FOLD)] {
        let c = mix(paint, if side < 0.0 { Color32::WHITE } else { Color32::BLACK }, if side < 0.0 { 0.16 } else { 0.35 });
        p.fill(Rect::from_min_size(pos2(x, r.min.y + 1.5), vec2(FOLD - 1.5, r.height() - 4.5)), 3.0, c);
    }
    p.grad(top, &[(0.0, mix(paint, Color32::WHITE, 0.13)), (0.12, mix(paint, Color32::WHITE, 0.06)), (1.0, mix(paint, Color32::BLACK, 0.18))]);
    p.line(top.left_top(), top.left_bottom(), 1.0, shine(46));
    p.line(top.right_top(), top.right_bottom(), 1.0, shade(150));
    p.line(top.left_top(), top.right_top(), 1.0, shine(60));
    for x in [top.min.x + 14.0, top.max.x - 14.0] {
        for y in [top.min.y + 14.0, top.max.y - 14.0] {
            p.disc(pos2(x, y), 5.0, Color32::from_gray(0x9a), Color32::from_gray(0x34));
            p.line(pos2(x - 3.0, y - 2.0), pos2(x + 3.0, y + 2.0), 1.4, Color32::from_gray(0x16));
        }
    }
}

/// `marks`: how many spaces the scale has.
fn knob(p: &Pen, m: Pos2, v: f32, marks: usize, hot: bool, print: Color32) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    let dir = |v: f32| { let a = (135.0 + 270.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=marks { let d = dir(i as f32 / marks as f32); p.line(m + d * (KNOB + 4.0), m + d * (KNOB + if i % 5 == 0 || marks < 10 { 10.0 } else { 7.0 }), 1.4, print) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 4.0, 10.0, 220);
    p.disc(m, KNOB, g(0x46), g(0x0c));
    // grooves for the fingers, on the skirt
    for i in 0..36 { let a = i as f32 * std::f32::consts::TAU / 36.0; let d = vec2(a.cos(), a.sin()); p.line(m + d * (KNOB - 6.0), m + d * (KNOB - 1.0), 1.1, shade(130)) }
    p.disc(m, KNOB - 7.0, g(0x4a), g(0x20));
    let d = dir(v);
    p.line(m + d * 5.0, m + d * (KNOB - 1.0), 3.0, Color32::from_gray(0xf4));
}

/// A slide switch with a name at either end.
fn slide(p: &Pen, m: Pos2, names: &[&str], right: bool, hot: bool) {
    let slot = Rect::from_center_size(m, SLOT);
    p.fill(slot.expand(2.0), 3.0, Color32::from_gray(0x86));
    p.fill(slot, 2.0, Color32::from_gray(0x10));
    let knob = Rect::from_center_size(m + vec2(if right { 9.0 } else { -9.0 }, 0.0), vec2(18.0, 12.0));
    p.fill(knob, 2.0, Color32::from_gray(if hot { 0xf0 } else { 0xd6 }));
    for x in [-4.0, 0.0, 4.0] { p.line(knob.center() + vec2(x, -4.0), knob.center() + vec2(x, 4.0), 1.0, Color32::from_gray(0x70)) }
    let side = 0.5 * SLOT.x + 12.0;
    for (name, x, align, on) in [(names[0], -side, Align2::RIGHT_CENTER, !right), (names[1], side, Align2::LEFT_CENTER, right)] { p.thin(m + vec2(x, 0.0), align, name, 12.0, on) }
}

/// Push buttons in a row, with a name over each and a lamp under the one that is down.
fn buttons(p: &Pen, c: &Placed, names: &[(&str, u8)], down: u8, hot: bool) {
    for (i, (name, step)) in names.iter().enumerate() {
        let (m, on) = (c.rect.center() + vec2(APART * (i as f32 - 0.5 * (names.len() as f32 - 1.0)), 2.0), *step == down);
        let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
        let hole = Rect::from_center_size(m, CAP + Vec2::splat(6.0));
        p.fill(hole, 4.0, Color32::from_gray(0x10));
        let cap = Rect::from_center_size(m + vec2(0.0, if on { 1.5 } else { -1.5 }), CAP);
        if !on { p.shadow(cap, 3.0, 3.0, 5.0, 200) }
        p.grad(cap, &if on { [(0.0, g(0x2c)), (1.0, g(0x3e))] } else { [(0.0, g(0x66)), (1.0, g(0x38))] });
        p.line(cap.left_top(), cap.right_top(), 1.0, if on { shade(120) } else { shine(70) });
        p.bold(m - vec2(0.0, 0.5 * CAP.y + 15.0), Align2::CENTER_CENTER, name, 16.0, p.ink());
        let lamp = m + vec2(0.0, 0.5 * CAP.y + 13.0);
        p.disc(lamp, 3.6, if on { Color32::from_rgb(0xff, 0x7a, 0x5a) } else { Color32::from_rgb(0x5a, 0x18, 0x14) }, if on { Color32::from_rgb(0xf0, 0x20, 0x14) } else { Color32::from_rgb(0x34, 0x0c, 0x0a) });
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let (r, paint) = def.rows.iter().flatten().next().and_then(|s| Some((s.place?, s.accent))).unwrap_or((Rect::from_min_size(pos2(80.0, 20.0), vec2(w - 160.0, h - 40.0)), DARK));
    let jacks = r.min.y + 0.52 * r.height();
    cable(p, jacks, r.max.x - 2.0, w + 8.0);
    cable(p, jacks, r.min.x + 2.0, -8.0);
    p.thin(pos2(0.5 * (r.max.x + w), jacks - 20.0), Align2::CENTER_CENTER, "IN", 11.0, true);
    p.thin(pos2(0.5 * r.min.x, jacks - 20.0), Align2::CENTER_CENTER, "OUT", 11.0, true);
    case(p, r, paint);

    for (r, _) in &l.blocks {
        p.fill(r.expand(1.5), 4.0, shade(170));
        p.grad(*r, &[(0.0, Color32::from_gray(0xee)), (1.0, Color32::from_gray(0xd4))]);
    }

    // the name between two rules
    let (x, y) = (r.center().x, jacks);
    for d in [-30.0, 36.0] { p.line(pos2(r.min.x + 40.0, y + d), pos2(r.max.x - 40.0, y + d), 2.0, p.ink()) }
    p.bold(pos2(x, y - 5.0), Align2::CENTER_CENTER, def.name, 34.0, p.ink());
    p.thin(pos2(x, y + 21.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 12.0, true);

    if let (Some(at), Some((_, title, _))) = (l.light, l.sections.first()) {
        let (glow, red) = (sh.readings()[0].clamp(0.0, 1.0), Color32::from_rgb(0xf0, 0x20, 0x14));
        for (r, a) in [(13.0, 0.12), (9.0, 0.25)] { p.p.circle_filled(p.at(at), r * p.s, red.gamma_multiply(a * glow)); }
        p.disc(at, 5.0, mix(Color32::from_rgb(0x5a, 0x18, 0x14), Color32::from_rgb(0xff, 0x8a, 0x6a), glow), mix(Color32::from_rgb(0x34, 0x0c, 0x0a), red, glow));
        p.thin(at + vec2(0.0, 17.0), Align2::CENTER_CENTER, title, 11.0, true);
    }
    for c in &l.controls {
        let plated = l.blocks.iter().any(|(r, _)| r.contains(c.rect.center()));
        let dark = Pen { p: p.p.clone(), s: p.s, style: Style { ink: INK, ..p.style } };
        let p = if plated { &dark } else { p };
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Button => {
                switch(p, m, q.value() > 0.5, hot);
                p.thin(m + vec2(0.0, SWITCH + 14.0), Align2::CENTER_CENTER, c.label, 12.0, true);
            }
            Kind::Switch(names) => {
                slide(p, m, names, q.value() > 0.5, hot);
                p.thin(m + vec2(0.0, 18.0), Align2::CENTER_CENTER, c.label, 12.0, true);
            }
            Kind::Choice(names) => buttons(p, c, names, (q.value() * q.steps().unwrap_or(1) as f32).round() as u8, hot),
            _ => {
                let marks = if let Kind::Rotary(names) = c.kind { names.len() - 1 } else { 10 };
                knob(p, m, q.value(), marks, hot, p.ink());
                p.thin(m + vec2(0.0, KNOB + 20.0), Align2::CENTER_CENTER, c.label, 13.0, true);
                p.thin(m + vec2(0.0, KNOB + 37.0), Align2::CENTER_CENTER, &q.text(q.value()), 12.0, true);
            }
        }
    }
}
