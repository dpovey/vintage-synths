//! The look of a studio unit of the 1970s, two rack spaces high: a near-black plate with thin print, small knobs with coloured caps on black skirts whose orange tips point
//! at a dial, a bracket round the knobs of each side chain in its colour, a row of small switches between them, and at the right a meter that runs leftwards from
//! 0. The first reading is the needle, from 0 at rest to 1 at 20 dB; the next two are the lamps.
use super::*;

const EAR: f32 = 30.0;
const SKIRT: f32 = 17.0;
const CAP: f32 = 10.5;
const TURNED: f32 = 13.0;
const METER: Rect = Rect { min: pos2(588.0, 44.0), max: pos2(806.0, 176.0) };
const LAMPS: [(Pos2, &str, Color32); 2] = [(pos2(852.0, 76.0), "LIMIT", Color32::from_rgb(0xff, 0x3a, 0x22)), (pos2(852.0, 132.0), "EXP", Color32::from_rgb(0x4c, 0xe0, 0x5a))];
const NAME: Pos2 = pos2(664.0, 232.0);
const INK: Color32 = Color32::from_rgb(0xe4, 0xe2, 0xda);
const GREEN: Color32 = Color32::from_rgb(0x86, 0xb0, 0x4c);
const ORANGE: Color32 = Color32::from_rgb(0xe8, 0x62, 0x2c);
/// Round the expander's knobs above and the compressor's below: where its line runs, and how far it reaches towards the switches.
const BRACKETS: [(&str, f32, f32, Color32); 2] = [("EXPANDER", 20.0, 62.0, GREEN), ("COMPRESSOR", 292.0, 250.0, ORANGE)];
const BRACKET_X: [f32; 2] = [160.0, 540.0];

fn cap(label: &str) -> Color32 {
    match label {
        "RELEASE" => Color32::from_rgb(0x6e, 0x84, 0x38),
        "THRESHOLD" => Color32::from_rgb(0xe6, 0xc2, 0x2c),
        "RANGE" => Color32::from_rgb(0xc4, 0x2e, 0x26),
        "RATIO" => Color32::from_rgb(0x2e, 0x62, 0xa8),
        _ => Color32::from_gray(0x30),
    }
}
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Dial(_) => Vec2::splat(2.0 * SKIRT + 10.0),
        Kind::Rotary(_) => vec2(96.0, 56.0),
        Kind::Switch(_) => vec2(64.0, 52.0),
        _ => vec2(40.0, 40.0),
    }
}
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The rotary switch's names lie round its upper half.
fn turn(v: f32) -> Vec2 {
    let a = (-160.0 + 140.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let m = at - c.rect.center();
    match c.kind {
        Kind::Switch(names) => Some(((at.y - c.rect.min.y) / c.rect.height() * names.len() as f32).floor().clamp(0.0, names.len() as f32 - 1.0) / (names.len() as f32 - 1.0)),
        Kind::Rotary(names) => {
            let last = names.len() as f32 - 1.0;
            let a = (m.y.min(0.0).atan2(m.x).to_degrees() + 160.0) / 140.0;
            Some((a * last).round().clamp(0.0, last) / last)
        }
        _ => None,
    }
}

/// By how much it turns down: 0 at the right, 20 dB at the left, each mark where the maker printed it.
fn meter(p: &Pen, r: Rect, v: f32, lit: bool) {
    let g = Color32::from_gray;
    p.shadow(r.expand(7.0), 4.0, 2.0, 6.0, 150);
    p.fill(r.expand(7.0), 4.0, g(0x08));
    p.edge(r.expand(7.0), 4.0, 1.0, shine(50));
    let paper = |c: Color32| mix(c, Color32::BLACK, if lit { 0.0 } else { 0.42 });
    p.grad(r, &[(0.0, paper(Color32::from_rgb(0xf2, 0xec, 0xd6))), (1.0, paper(Color32::from_rgb(0xe6, 0xd8, 0xb0)))]);
    let ink = Color32::from_gray(0x1a);
    let foot = pos2(r.center().x, r.max.y + 20.0);
    let to = |v: f32| { let a = (-90.0 + 84.0 * (0.5 - v)).to_radians(); vec2(a.cos(), a.sin()) };
    let far = r.height() - 22.0;
    let pts = (0..=30).map(|i| p.at(foot + to(i as f32 / 30.0) * far)).collect();
    p.p.add(Shape::line(pts, Stroke::new(1.2 * p.s, ink)));
    for (db, at) in [(0, 0.0), (4, 0.262), (8, 0.460), (12, 0.653), (16, 0.822), (20, 1.0)] {
        p.line(foot + to(at) * far, foot + to(at) * (far + 7.0), 1.3, ink);
        p.bold(foot + to(at) * (far + 15.0), Align2::CENTER_CENTER, &db.to_string(), 10.0, ink);
    }
    p.bold(pos2(r.center().x, r.max.y - 34.0), Align2::CENTER_CENTER, "dB", 12.0, ink);
    p.bold(pos2(r.center().x, r.max.y - 20.0), Align2::CENTER_CENTER, "GAIN REDUCTION", 7.5, ink);
    let clip = p.p.with_clip_rect(p.r(r));
    let v = v.clamp(-0.03, 1.05);
    let needle = [foot + to(v) * 14.0, foot + to(v) * (far + 6.0)].map(|q| p.at(q));
    clip.line_segment(needle.map(|q| q + vec2(2.0, 2.4) * p.s), Stroke::new(1.6 * p.s, shade(50)));
    clip.line_segment(needle, Stroke::new(1.5 * p.s, Color32::from_rgb(0x20, 0x12, 0x10)));
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 30.0)), &[(0.0, shine(70)), (1.0, shine(0))]);
    p.edge(r, 0.0, 1.2, shade(150));
}

/// A black skirt with an orange tip, and a coloured cap on it.
fn knob(p: &Pen, m: Pos2, v: f32, scale: &[(f32, &str)], color: Color32, ghost: Option<f32>, hot: bool) {
    for &(at, name) in scale {
        let d = dir(at);
        p.line(m + d * (SKIRT + 2.5), m + d * (SKIRT + 5.5), 1.0, INK);
        p.bold(m + d * (SKIRT + 13.0), Align2::CENTER_CENTER, name, 7.5, INK);
    }
    if let Some(v) = ghost { p.line(m + dir(v) * (SKIRT + 1.0), m + dir(v) * (SKIRT + 7.0), 3.0, Color32::from_rgb(0xff, 0xb0, 0x40)) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * SKIRT)), SKIRT, 3.0, 7.0, 200);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.disc(m, SKIRT, g(0x34), g(0x10));
    let (d, side) = (dir(v), dir(v).rot90());
    p.p.add(Shape::convex_polygon([m + d * (SKIRT - 0.5), m + d * (CAP + 1.0) + side * 3.6, m + d * (CAP + 1.0) - side * 3.6].map(|q| p.at(q)).to_vec(), ORANGE, Stroke::NONE));
    p.disc(m, CAP, mix(color, Color32::WHITE, if hot { 0.4 } else { 0.22 }), mix(color, Color32::BLACK, 0.3));
    p.line(m + d * 2.0, m + d * (CAP - 1.0), 1.6, mix(color, Color32::WHITE, 0.85));
}

fn plate(p: &Pen, r: Rect) {
    p.grad(r, &[(0.0, mix(p.style.top, Color32::WHITE, 0.1)), (0.06, p.style.top), (1.0, p.style.bottom)]);
    p.line(r.left_top() + vec2(0.0, 0.8), r.right_top() + vec2(0.0, 0.8), 1.2, shine(70));
    p.line(r.left_bottom() - vec2(0.0, 0.8), r.right_bottom() - vec2(0.0, 0.8), 1.6, shade(160));
    for (k, x) in [r.min.x + 0.5 * EAR, r.max.x - 0.5 * EAR].into_iter().enumerate() {
        for (i, y) in [r.min.y + 40.0, r.max.y - 40.0].into_iter().enumerate() {
            p.fill(Rect::from_center_size(pos2(x, y), vec2(17.0, 10.5)), 5.2, Color32::from_gray(0x04));
            p.screw(pos2(x, y), 0.7 + 1.1 * (i + 2 * k) as f32);
        }
    }
    for (name, y, end, color) in BRACKETS {
        let [a, b] = BRACKET_X;
        for (from, to) in [(pos2(a, y), pos2(b, y)), (pos2(a, y), pos2(a, end)), (pos2(b, y), pos2(b, end))] { p.line(from, to, 1.6, color) }
        let m = pos2(0.5 * (a + b), y);
        p.fill(Rect::from_center_size(m, vec2(90.0, 12.0)), 0.0, if y < 100.0 { p.style.top } else { p.style.bottom });
        p.bold(m, Align2::CENTER_CENTER, name, 9.5, color);
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    plate(p, Rect::from_min_size(Pos2::ZERO, l.size));
    let on = l.controls.iter().find(|c| c.kind == Kind::Button).is_none_or(|c| ps[c.index].value() > 0.5);
    let readings = sh.readings();
    meter(p, METER, readings[0], on);
    for ((at, name, color), level) in LAMPS.into_iter().zip(&readings[1..]) {
        p.disc(at, 8.0, Color32::from_gray(0x70), Color32::from_gray(0x28));
        p.led(at, on && *level > 0.5, color);
        p.bold(at + vec2(0.0, 18.0), Align2::CENTER_CENTER, name, 8.5, INK);
    }
    p.print(NAME, def.name, 21.0, INK);
    p.bold(NAME + vec2(0.0, 22.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 8.0, INK);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Dial(scale) => {
                knob(p, m, q.value(), scale, cap(c.label), sh.ghost(c.index), hot);
                p.bold(m + vec2(0.0, SKIRT + 20.0), Align2::CENTER_CENTER, c.label, 8.5, INK);
            }
            Kind::Rotary(names) => {
                let last = (names.len() - 1).max(1) as f32;
                for (i, name) in names.iter().enumerate() {
                    let d = turn(i as f32 / last);
                    p.line(m + d * (TURNED + 2.0), m + d * (TURNED + 5.0), 1.0, INK);
                    p.bold(m + d * (TURNED + 9.0), if d.x < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, name, 8.0, INK);
                }
                p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * TURNED)), TURNED, 2.0, 6.0, 180);
                p.disc(m, TURNED, Color32::from_gray(if hot { 0x52 } else { 0x3c }), Color32::from_gray(0x14));
                p.line(m + turn(q.value()) * 4.0, m + turn(q.value()) * (TURNED - 1.0), 2.2, ORANGE);
                p.bold(m + vec2(0.0, TURNED + 13.0), Align2::CENTER_CENTER, c.label, 8.5, INK);
            }
            Kind::Switch(names) => {
                let last = names.len() as f32 - 1.0;
                let color = if c.label.starts_with("EXP") { GREEN } else if c.label.starts_with("COMP") { ORANGE } else { INK };
                fascia::toggle(p, m, vec2(0.0, 2.0 * q.value() - 1.0), hot);
                for (i, name) in names.iter().enumerate() { p.bold(m + vec2(13.0, 32.0 * (i as f32 / last - 0.5)), Align2::LEFT_CENTER, name, 8.0, color); }
                p.bold(m + vec2(0.0, 31.0), Align2::CENTER_CENTER, c.label, 8.5, INK);
            }
            _ => {
                let on = q.value() > 0.5;
                fascia::toggle(p, m, vec2(0.0, if on { -1.0 } else { 1.0 }), hot);
                for (name, y) in [("IN", -16.0), ("OUT", 16.0)] { p.bold(m + vec2(13.0, y), Align2::LEFT_CENTER, name, 8.0, INK); }
                p.bold(m + vec2(0.0, 31.0), Align2::CENTER_CENTER, c.label, 8.5, INK);
            }
        }
    }
}
