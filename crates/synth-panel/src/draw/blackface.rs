//! The look of a studio limiter of about 1970, two rack spaces high: a black plate with white print, two large knobs at the left, two small ones above each other, and a
//! column of push buttons either side of a lit VU meter. The reading is where the needle is: 1 at 0 VU.
use super::*;

const EAR: f32 = 34.0;
const LARGE: f32 = 40.0;
const SMALL: f32 = 17.0;
const BUTTON: Vec2 = vec2(30.0, 20.0);
/// From one push button to the next.
const PITCH: f32 = 30.0;
const METER: Rect = Rect { min: pos2(548.0, 36.0), max: pos2(754.0, 162.0) };
const INK: Color32 = Color32::from_rgb(0xea, 0xe8, 0xe2);
const RED: Color32 = Color32::from_rgb(0xa8, 0x1c, 0x14);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::BigDial(_) => Vec2::splat(2.0 * LARGE + 8.0),
        Kind::Dial(_) => Vec2::splat(2.0 * SMALL + 10.0),
        Kind::Choice(names) => vec2(44.0, PITCH * names.len() as f32),
        Kind::Switch(_) => vec2(44.0, 56.0),
        _ => vec2(44.0, PITCH),
    }
}
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
pub(crate) fn pointed(c: &Placed, steps: Option<usize>, at: Pos2) -> Option<f32> {
    let row = |n: usize| (((at.y - c.rect.min.y) / c.rect.height() * n as f32).floor().max(0.0) as usize).min(n - 1);
    match c.kind {
        Kind::Choice(names) => Some(names[row(names.len())].1 as f32 / steps? as f32),
        Kind::Switch(names) => Some(row(names.len()) as f32 / (names.len() as f32 - 1.0)),
        _ => None,
    }
}

/// A black knob with a skirt and a metal top. Its scale is printed round it.
fn knob(p: &Pen, m: Pos2, r: f32, v: f32, scale: &[(f32, &str)], ghost: Option<f32>, hot: bool) {
    let big = r > 30.0;
    let (gap, size) = if big { (16.0, 10.0) } else { (12.5, 8.5) };
    for &(at, name) in scale {
        let d = dir(at);
        p.line(m + d * (r + 3.0), m + d * (r + 7.0), 1.2, INK);
        // a word is wider than a figure, and stands further out
        p.bold(m + d * (r + gap + if name.chars().count() > 2 { 5.0 } else { 0.0 }), Align2::CENTER_CENTER, name, size, INK);
    }
    if let Some(v) = ghost { p.line(m + dir(v) * (r + 1.0), m + dir(v) * (r + 9.0), 3.0, Color32::from_rgb(0xff, 0xb0, 0x40)) }
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 4.0, 10.0, 210);
    p.disc(m, r, g(0x44), g(0x12));
    p.disc(m, r - 1.2, g(0x30), g(0x0e));
    p.line(m + dir(v) * (0.74 * r), m + dir(v) * (r - 1.5), if big { 2.8 } else { 2.0 }, Color32::from_gray(0xf4));
    let inner = 0.7 * r;
    for i in 0..if big { 36 } else { 20 } {
        let a = i as f32 * std::f32::consts::TAU / if big { 36.0 } else { 20.0 } + (300.0 * v).to_radians();
        let d = vec2(a.cos(), a.sin());
        p.line(m + d * (inner - 1.0), m + d * (inner + 0.04 * r), 1.6, g(0x1c));
    }
    p.disc(m, inner, g(0x3a), g(0x14));
    p.disc(m, 0.52 * r, g(0xd4), g(0x84));
    p.disc(m, 0.47 * r, g(0xb4), g(0xa0));
}

/// A push button, in or out.
fn button(p: &Pen, m: Pos2, pressed: bool, color: Color32, hot: bool) {
    let r = Rect::from_center_size(m, BUTTON);
    p.fill(r.expand(2.5), 2.5, Color32::from_gray(0x05));
    p.edge(r.expand(2.5), 2.5, 0.8, shine(40));
    let cap = if pressed { r.shrink(2.0) } else { r };
    if !pressed { p.shadow(r, 1.5, 2.5, 4.0, 190) }
    let lift = if hot { 0.14 } else { 0.0 } + if pressed { 0.0 } else { 0.22 };
    p.grad(cap, &[(0.0, mix(color, Color32::WHITE, lift + 0.1)), (0.5, mix(color, Color32::WHITE, lift)), (1.0, mix(color, Color32::BLACK, if pressed { 0.45 } else { 0.1 }))]);
    if pressed {
        p.grad(Rect::from_min_size(cap.min, vec2(cap.width(), 5.0)), &[(0.0, shade(170)), (1.0, shade(0))]);
    } else {
        p.line(cap.left_top() + vec2(1.0, 0.8), cap.right_top() + vec2(-1.0, 0.8), 1.1, shine(110));
    }
}

fn plate(p: &Pen, r: Rect) {
    p.grad(r, &[(0.0, mix(p.style.top, Color32::WHITE, 0.08)), (0.08, p.style.top), (1.0, p.style.bottom)]);
    let mut rnd = synth_noise(76);
    let mut m = Mesh::default();
    for _ in 0..1800 {
        let (x, y, w) = (r.min.x + rnd() * r.width(), r.min.y + rnd() * r.height(), 20.0 + 120.0 * rnd());
        m.add_colored_rect(p.r(Rect::from_min_max(pos2(x, y), pos2((x + w).min(r.max.x), y + 0.6))), if rnd() > 0.5 { shine((rnd() * 3.0) as u8) } else { shade((rnd() * 20.0) as u8) });
    }
    p.p.add(Shape::mesh(m));
    p.line(r.left_top() + vec2(0.0, 0.8), r.right_top() + vec2(0.0, 0.8), 1.2, shine(80));
    p.line(r.left_bottom() - vec2(0.0, 0.8), r.right_bottom() - vec2(0.0, 0.8), 1.6, shade(160));
    for (k, x) in [r.min.x + 0.5 * EAR, r.max.x - 0.5 * EAR].into_iter().enumerate() {
        for (i, y) in [r.min.y + 36.0, r.max.y - 36.0].into_iter().enumerate() {
            p.fill(Rect::from_center_size(pos2(x, y), vec2(18.0, 11.0)), 5.5, Color32::from_gray(0x04));
            p.screw(pos2(x, y), 0.9 + 1.2 * (i + 2 * k) as f32);
        }
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    plate(p, Rect::from_min_size(Pos2::ZERO, l.size));
    let on = l.controls.iter().find(|c| c.kind == Kind::Button).is_none_or(|c| ps[c.index].value() > 0.5);
    faceplate::meter(p, METER, sh.readings()[0], on);
    let x = METER.center().x;
    p.print(pos2(x, 196.0), def.name, 20.0, INK);
    p.bold(pos2(x, 217.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 9.0, INK);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        let ghost = sh.ghost(c.index);
        match c.kind {
            Kind::BigDial(scale) => {
                knob(p, m, LARGE, q.value(), scale, ghost, hot);
                p.bold(m + vec2(0.0, LARGE + 34.0), Align2::CENTER_CENTER, c.label, 13.0, INK);
            }
            Kind::Dial(scale) => {
                knob(p, m, SMALL, q.value(), scale, ghost, hot);
                p.bold(m + vec2(0.0, SMALL + 28.0), Align2::CENTER_CENTER, c.label, 9.5, INK);
            }
            Kind::Choice(names) => {
                let step = (q.value() * q.steps().unwrap_or(1) as f32).round() as u8;
                let all = names.iter().any(|(name, s)| *name == "ALL" && *s == step);
                p.bold(pos2(m.x, c.rect.min.y - 8.0), Align2::CENTER_CENTER, c.label, 9.5, INK);
                for (i, (name, s)) in names.iter().enumerate() {
                    let at = pos2(m.x, c.rect.min.y + PITCH * (i as f32 + 0.5));
                    if *name == "ALL" {
                        // not a button of the original's: a bar that reaches across the four
                        p.fill(Rect::from_center_size(at, vec2(BUTTON.x + 4.0, 14.0)), 7.0, if all { INK } else { Color32::from_gray(if hot { 0x48 } else { 0x34 }) });
                        p.bold(at, Align2::CENTER_CENTER, name, 8.5, if all { Color32::from_gray(0x14) } else { INK });
                    } else {
                        button(p, at, all || *s == step, Color32::from_gray(0x3a), hot);
                        p.bold(at - vec2(BUTTON.x / 2.0 + 8.0, 0.0), Align2::RIGHT_CENTER, name, 10.0, INK);
                    }
                }
            }
            Kind::Switch(names) => {
                fascia::toggle(p, m, vec2(0.0, if q.value() < 0.5 { -1.0 } else { 1.0 }), hot);
                for (name, y) in names.iter().zip([-22.0, 22.0]) { p.bold(m + vec2(0.0, y), Align2::CENTER_CENTER, name, 8.5, INK); }
                p.bold(pos2(m.x, c.rect.min.y - 8.0), Align2::CENTER_CENTER, c.label, 9.5, INK);
            }
            _ => {
                button(p, m, q.value() < 0.5, RED, hot);
                p.bold(m - vec2(BUTTON.x / 2.0 + 8.0, 0.0), Align2::RIGHT_CENTER, c.label, 10.0, INK);
            }
        }
    }
}
