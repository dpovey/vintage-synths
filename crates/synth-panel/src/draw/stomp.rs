//! The look of a pedal in a box on the floor, seen from above: folded steel under smooth paint, a row of large black knobs, the name across the middle and a foot
//! switch below. The first section is the box, and its accent the paint. It shares its floor, cables and switch with the wah.
use super::{*, wedge::{SWITCH, cable, switch}};

const KNOB: f32 = 30.0;
/// The part of the box that faces up, between the edges where the steel is folded down.
const FOLD: f32 = 12.0;
/// A slide switch of two, in its slot.
const SLIDE: Vec2 = vec2(44.0, 18.0);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Button => Vec2::splat(2.0 * SWITCH + 6.0),
        Kind::Switch(_) => SLIDE + vec2(8.0, 8.0),
        _ => Vec2::splat(2.0 * KNOB + 8.0),
    }
}
/// A switch goes to the side that is clicked.
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    matches!(c.kind, Kind::Switch(_)).then_some(if at.x < c.rect.center().x { 0.0 } else { 1.0 })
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

fn slide(p: &Pen, m: Pos2, names: &[&str], right: bool, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    let slot = Rect::from_center_size(m, SLIDE);
    p.fill(slot.expand(1.5), 3.0, Color32::from_gray(0x8c));
    p.fill(slot, 2.0, Color32::from_gray(0x0a));
    let cap = Rect::from_center_size(m + vec2(if right { 11.0 } else { -11.0 }, 0.0), vec2(20.0, 15.0));
    p.grad(cap, &[(0.0, g(0x5c)), (0.2, g(0x3c)), (1.0, g(0x1e))]);
    for d in [-4.0, 0.0, 4.0] { p.line(cap.center() + vec2(d, -5.0), cap.center() + vec2(d, 5.0), 1.2, shade(150)) }
    for (name, x, align) in [(names[0], -32.0, Align2::RIGHT_CENTER), (names[1], 32.0, Align2::LEFT_CENTER)] { p.thin(m + vec2(x, 0.0), align, name, 12.0, true) }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let (r, paint) = def.rows.iter().flatten().next().and_then(|s| Some((s.place?, s.accent))).unwrap_or((Rect::from_min_size(pos2(80.0, 20.0), vec2(w - 160.0, h - 40.0)), DARK));
    let jacks = r.min.y + 0.52 * r.height();
    cable(p, jacks, r.max.x - 2.0, w + 8.0);
    cable(p, jacks, r.min.x + 2.0, -8.0);
    p.thin(pos2(0.5 * (r.max.x + w), jacks - 20.0), Align2::CENTER_CENTER, "IN", 11.0, true);
    p.thin(pos2(0.5 * r.min.x, jacks - 20.0), Align2::CENTER_CENTER, "OUT", 11.0, true);
    case(p, r, paint);

    // the name between two rules
    let (x, y) = (r.center().x, jacks);
    for d in [-30.0, 36.0] { p.line(pos2(r.min.x + 40.0, y + d), pos2(r.max.x - 40.0, y + d), 2.0, p.ink()) }
    p.bold(pos2(x, y - 5.0), Align2::CENTER_CENTER, def.name, 34.0, p.ink());
    p.thin(pos2(x, y + 21.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 12.0, true);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Button => {
                switch(p, m, q.value() > 0.5, hot);
                p.thin(m + vec2(0.0, SWITCH + 14.0), Align2::CENTER_CENTER, c.label, 12.0, true);
            }
            Kind::Switch(names) => slide(p, m, names, q.value() > 0.5, hot),
            _ => {
                let marks = if let Kind::Rotary(names) = c.kind { names.len() - 1 } else { 10 };
                knob(p, m, q.value(), marks, hot, p.ink());
                p.thin(m + vec2(0.0, KNOB + 20.0), Align2::CENTER_CENTER, c.label, 13.0, true);
                p.thin(m + vec2(0.0, KNOB + 37.0), Align2::CENTER_CENTER, &q.text(q.value()), 12.0, true);
            }
        }
    }
}
