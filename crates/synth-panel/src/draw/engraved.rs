//! The look of a studio equalizer of the 1960s, three rack spaces high: a blue-grey enamelled plate with everything engraved in white, five black knobs over dials of 0 to 10, three pointers
//! that turn to a number, and a key. Its lamp is lit while the plug-in runs.
use super::*;

const EAR: f32 = 30.0;
const KNOB: f32 = 25.0;
const SMALL: f32 = 13.0;
const TURNED: f32 = 17.0;
const LAMP: Pos2 = pos2(754.0, 168.0);
const NAME: f32 = 106.0;

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(_) => Vec2::splat(2.0 * KNOB + 10.0),
        Kind::Rotary(_) => vec2(100.0, 84.0),
        Kind::Switch(_) => vec2(44.0, 66.0),
        _ => Vec2::splat(2.0 * SMALL + 14.0),
    }
}
/// A selector's numbers lie round its upper half.
fn turn(v: f32) -> Vec2 {
    let a = (-165.0 + 150.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The middle of a control's own knob: a selector's numbers are above it.
fn middle(c: &Placed) -> Pos2 {
    if matches!(c.kind, Kind::Rotary(_)) { c.rect.center() + vec2(0.0, 18.0) } else { c.rect.center() }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    match c.kind {
        Kind::Switch(_) => Some(if at.y < c.rect.center().y { 0.0 } else { 1.0 }),
        Kind::Rotary(names) => {
            // the number that is nearest to where one points, seen from the knob
            let (way, last) = (at - middle(c), names.len() - 1);
            let near = |i: &usize| (way - turn(*i as f32 / last as f32) * way.length()).length();
            (0..=last).min_by(|a, b| near(a).total_cmp(&near(b))).map(|i| i as f32 / last as f32)
        }
        _ => None,
    }
}

fn knob(p: &Pen, m: Pos2, r: f32, v: f32, ghost: Option<f32>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 0x16 } else { 0 });
    if let Some(v) = ghost { p.line(m + dir(v) * (r + 1.0), m + dir(v) * (r + 9.0), 3.0, Color32::from_rgb(0xff, 0xa0, 0x20)) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 3.0, 9.0, 170);
    p.disc(m, r, g(0x38), g(0x0a));
    let inner = 0.66 * r;
    for i in 0..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.0 + (300.0 * v).to_radians();
        let d = vec2(a.cos(), a.sin());
        p.line(m + d * (inner - 1.0), m + d * (inner + 1.8), 1.6, g(0x16));
    }
    p.disc(m, inner, g(0x4a), g(0x12));
    p.disc(m, inner - 3.0, g(0x2c), g(0x20));
    p.line(m + dir(v) * (0.45 * r), m + dir(v) * (r - 1.5), 2.2, Color32::from_gray(0xf6));
}
/// A knob shaped like an arrow's head.
fn pointer(p: &Pen, m: Pos2, d: Vec2, ghost: Option<Vec2>, hot: bool) {
    if let Some(d) = ghost { p.line(m + d * (TURNED + 2.0), m + d * (TURNED + 8.0), 3.0, Color32::from_rgb(0xff, 0xa0, 0x20)) }
    let side = vec2(d.y, -d.x);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(1.7 * TURNED)), 0.85 * TURNED, 3.0, 8.0, 160);
    p.disc(m, 0.8 * TURNED, g(0x30), g(0x0c));
    let body: Vec<Pos2> = [(TURNED + 2.0, 0.0), (0.3 * TURNED, 0.52 * TURNED), (-0.95 * TURNED, 0.4 * TURNED), (-0.95 * TURNED, -0.4 * TURNED), (0.3 * TURNED, -0.52 * TURNED)].map(|(far, wide)| p.at(m + d * far + side * wide)).to_vec();
    p.p.add(Shape::convex_polygon(body, g(0x1e), Stroke::new(0.8 * p.s, g(0x50))));
    p.line(m - d * (0.5 * TURNED), m + d * TURNED, 2.0, Color32::from_gray(0xf6));
}

fn plate(p: &Pen, r: Rect) {
    p.grad(r, &[(0.0, mix(p.style.top, Color32::WHITE, 0.1)), (0.06, p.style.top), (1.0, p.style.bottom)]);
    // baked enamel, a little uneven
    let mut rnd = synth_noise(61);
    let mut m = Mesh::default();
    for _ in 0..3000 {
        let at = pos2(r.min.x + rnd() * r.width(), r.min.y + rnd() * r.height());
        let c = if rnd() > 0.5 { shine((rnd() * 7.0) as u8) } else { shade((rnd() * 12.0) as u8) };
        m.add_colored_rect(p.r(Rect::from_min_size(at, Vec2::splat(1.0 + rnd()))), c);
    }
    p.p.add(Shape::mesh(m));
    p.line(r.left_top() + vec2(0.0, 0.8), r.right_top() + vec2(0.0, 0.8), 1.4, shine(90));
    p.line(r.left_bottom() - vec2(0.0, 0.8), r.right_bottom() - vec2(0.0, 0.8), 1.6, shade(140));
    for (k, x) in [r.min.x + 0.5 * EAR, r.max.x - 0.5 * EAR].into_iter().enumerate() {
        for (i, y) in [r.min.y + 46.0, r.max.y - 46.0].into_iter().enumerate() {
            p.fill(Rect::from_center_size(pos2(x, y), vec2(18.0, 11.0)), 5.5, Color32::from_gray(0x0c));
            p.screw(pos2(x, y), 0.3 + 1.2 * (i + 2 * k) as f32);
        }
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    plate(p, Rect::from_min_size(Pos2::ZERO, l.size));
    let ink = p.ink();
    p.print(pos2(NAME, 74.0), def.name, 21.0, ink);
    p.bold(pos2(NAME, 99.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 9.5, ink);
    p.disc(LAMP, 12.0, Color32::from_gray(0xd8), Color32::from_gray(0x50));
    p.led(LAMP, true, Color32::from_rgb(0xff, 0x3a, 0x22));

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], middle(c));
        let hot = v.hover == Some(Hit::Control(c.index));
        let ghost = sh.ghost(c.index);
        match c.kind {
            Kind::Silver(ends) => {
                for i in 0..=20 {
                    let d = dir(i as f32 / 20.0);
                    p.line(m + d * (KNOB + 3.0), m + d * (KNOB + if i % 2 == 0 { 7.5 } else { 5.5 }), 1.1, ink);
                    if i % 2 == 0 { p.bold(m + d * (KNOB + 14.0), Align2::CENTER_CENTER, &(i / 2).to_string(), 9.0, ink); }
                }
                knob(p, m, KNOB, q.value(), ghost, hot);
                // the one whose ends have names stands in the lower row, with its own name below it
                if ends {
                    for (x, name) in [(-36.0, "SHARP"), (36.0, "BROAD")] { p.bold(m + vec2(x, KNOB + 21.0), Align2::CENTER_CENTER, name, 7.5, ink); }
                    p.bold(m + vec2(0.0, KNOB + 32.0), Align2::CENTER_CENTER, c.label, 10.0, ink);
                } else {
                    p.bold(m - vec2(0.0, KNOB + 27.0), Align2::CENTER_CENTER, c.label, 10.0, ink);
                }
            }
            Kind::Rotary(names) => {
                let last = (names.len() - 1) as f32;
                for (i, name) in names.iter().enumerate() {
                    let d = turn(i as f32 / last);
                    p.line(m + d * (TURNED + 4.0), m + d * (TURNED + 8.0), 1.1, ink);
                    p.bold(m + d * (TURNED + 17.0), Align2::CENTER_CENTER, name, 9.0, ink);
                }
                pointer(p, m, turn(q.value()), ghost.map(turn), hot);
                // what it chooses in is above, as in the original: cycles, or thousands of them
                let unit = match names.len() { 4 => "CPS", 7 => "KCS", _ => "" };
                if unit.is_empty() { p.bold(m - vec2(0.0, TURNED + 33.0), Align2::CENTER_CENTER, c.label, 10.0, ink); } else {
                    p.bold(m - vec2(0.0, TURNED + 31.0), Align2::CENTER_CENTER, unit, 9.0, ink);
                    p.bold(m + vec2(0.0, TURNED + 25.0), Align2::CENTER_CENTER, c.label, 10.0, ink);
                }
            }
            Kind::Switch(names) => {
                fascia::toggle(p, m, vec2(0.0, if q.value() < 0.5 { -1.0 } else { 1.0 }), hot);
                for (name, y) in names.iter().zip([-26.0, 26.0]) { p.bold(m + vec2(0.0, y), Align2::CENTER_CENTER, name, 10.0, ink); }
            }
            _ => {
                for i in 0..=10 { let d = dir(i as f32 / 10.0); p.line(m + d * (SMALL + 2.5), m + d * (SMALL + if i % 5 == 0 { 7.0 } else { 5.0 }), 1.0, ink) }
                knob(p, m, SMALL, q.value(), ghost, hot);
                p.bold(m + vec2(0.0, SMALL + 15.0), Align2::CENTER_CENTER, c.label, 9.0, ink);
                p.bold(m + vec2(0.0, SMALL + 26.0), Align2::CENTER_CENTER, &q.text(q.value()), 8.5, ink.gamma_multiply(0.85));
            }
        }
    }
}
