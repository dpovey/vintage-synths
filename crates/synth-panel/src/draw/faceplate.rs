//! The look of a studio unit of the 1960s, three rack spaces high: a satin metal plate with dark print, a large black knob either side of a lit VU meter, and small
//! switches out at the ends. The reading is where the needle is: 1 at 0 VU.
use super::*;

const EAR: f32 = 34.0;
const KNOB: f32 = 42.0;
const TURNED: f32 = 19.0;
const SCREW: f32 = 10.0;
const METER: Rect = Rect { min: pos2(367.0, 34.0), max: pos2(573.0, 160.0) };
/// Where the lamp is: over the power switch, which is the one `Button`.
const LAMP: f32 = 46.0;
const INK: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1c);
const RED: Color32 = Color32::from_rgb(0xc8, 0x1c, 0x14);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(_) => Vec2::splat(2.0 * KNOB + 8.0),
        Kind::Tuning => Vec2::splat(2.0 * SCREW + 14.0),
        Kind::Rotary(_) => vec2(104.0, 74.0),
        Kind::Switch(_) => vec2(70.0, 62.0),
        _ => vec2(44.0, 44.0),
    }
}
/// The rotary switch's names lie round its upper half.
fn turn(v: f32) -> Vec2 {
    let a = (-145.0 + 110.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let m = at - c.rect.center();
    match c.kind {
        Kind::Switch(names) => Some(((at.y - c.rect.min.y) / c.rect.height() * names.len() as f32).floor().clamp(0.0, names.len() as f32 - 1.0) / (names.len() as f32 - 1.0)),
        Kind::Rotary(_) => Some(if m.x < -14.0 { 0.0 } else if m.x > 14.0 { 1.0 } else { 0.5 }),
        _ => None,
    }
}

/// A lit VU meter, its needle at 0 VU where `v` is 1.
pub(super) fn meter(p: &Pen, r: Rect, v: f32, lit: bool) {
    let g = Color32::from_gray;
    p.shadow(r.expand(9.0), 5.0, 2.0, 7.0, 130);
    p.fill(r.expand(9.0), 5.0, g(0x12));
    p.edge(r.expand(9.0), 5.0, 1.0, shine(50));
    let dim = if lit { 0.0 } else { 0.42 };
    let paper = |c: Color32| mix(c, Color32::BLACK, dim);
    p.grad(r, &[(0.0, paper(Color32::from_rgb(0xf6, 0xe6, 0xb4))), (0.55, paper(Color32::from_rgb(0xf8, 0xea, 0xc0))), (1.0, paper(Color32::from_rgb(0xe8, 0xc8, 0x82)))]);
    let foot = pos2(r.center().x, r.max.y + 16.0);
    // 0 VU sits at 0.71 of the scale, +3 at its end; the needle goes by volts, not by dB
    let to = |v: f32| { let a = (-90.0 + 88.0 * (v - 0.5)).to_radians(); vec2(a.cos(), a.sin()) };
    let far = r.height() - 26.0;
    let arc = |a: f32, b: f32, far: f32, w: f32, c: Color32| {
        let pts = (0..=30).map(|i| p.at(foot + to(a + (b - a) * i as f32 / 30.0) * far)).collect();
        p.p.add(Shape::line(pts, Stroke::new(w * p.s, c)));
    };
    const ZERO: f32 = 0.708;
    arc(0.0, ZERO, far, 1.1, INK);
    arc(ZERO, 1.0, far + 2.0, 5.0, RED);
    for db in [-20.0, -10.0, -7.0, -5.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0] {
        let v = (ZERO * 10f32.powf(db / 20.0)).min(1.0);
        let c = if db > 0.0 { RED } else { INK };
        p.line(foot + to(v) * far, foot + to(v) * (far + 6.0), 1.2, c);
        p.bold(foot + to(v) * (far + 13.0), Align2::CENTER_CENTER, &format!("{:.0}", f32::abs(db)), if matches!(db as i32, -2 | -1) { 7.0 } else { 9.0 }, c);
    }
    // the lower scale: percent
    arc(0.0, ZERO, far - 7.0, 0.8, INK);
    for i in 0..=5 {
        let v = ZERO * 0.2 * i as f32;
        p.line(foot + to(v) * (far - 7.0), foot + to(v) * (far - 11.0), 0.9, INK);
        p.bold(foot + to(v) * (far - 17.0), Align2::CENTER_CENTER, &(20 * i).to_string(), 6.4, INK);
    }
    p.bold(pos2(r.center().x, r.max.y - 26.0), Align2::CENTER_CENTER, "VU", 15.0, INK);
    let clip = p.p.with_clip_rect(p.r(r));
    let v = (v * ZERO).clamp(-0.02, 1.04);
    let needle = [foot + to(v) * 14.0, foot + to(v) * (far + 7.0)].map(|q| p.at(q));
    clip.line_segment(needle.map(|q| q + vec2(2.0, 2.4) * p.s), Stroke::new(1.6 * p.s, shade(50)));
    clip.line_segment(needle, Stroke::new(1.5 * p.s, Color32::from_rgb(0x20, 0x12, 0x10)));
    p.grad(Rect::from_min_max(pos2(r.min.x, r.max.y - 9.0), r.max), &[(0.0, g(0x24)), (1.0, g(0x10))]);
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 34.0)), &[(0.0, shine(80)), (1.0, shine(0))]);
    p.edge(r, 0.0, 1.2, shade(150));
}

/// A large black knob with a skirt, over a dial of 0 to 100.
fn knob(p: &Pen, m: Pos2, v: f32, ghost: Option<f32>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    for i in 0..=20 {
        let d = dir(i as f32 / 20.0);
        p.line(m + d * (KNOB + 3.0), m + d * (KNOB + if i % 2 == 0 { 9.0 } else { 6.5 }), 1.2, INK);
        if i % 2 == 0 { p.bold(m + d * (KNOB + 18.0), Align2::CENTER_CENTER, &(5 * i).to_string(), 9.0, INK); }
    }
    if let Some(v) = ghost { p.line(m + dir(v) * (KNOB + 1.0), m + dir(v) * (KNOB + 11.0), 3.0, Color32::from_rgb(0xe8, 0x80, 0x00)) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 4.0, 11.0, 170);
    p.disc(m, KNOB, g(0x3a), g(0x0a));
    p.line(m + dir(v) * (KNOB - 13.0), m + dir(v) * (KNOB - 1.5), 2.6, Color32::from_gray(0xf4));
    let inner = KNOB - 14.0;
    for i in 0..30 {
        let a = i as f32 * std::f32::consts::TAU / 30.0 + (300.0 * v).to_radians();
        let d = vec2(a.cos(), a.sin());
        p.line(m + d * (inner - 1.0), m + d * (inner + 2.4), 2.0, g(0x18));
    }
    p.disc(m, inner, g(0x4c), g(0x12));
    p.disc(m, inner - 4.0, g(0x2c), g(0x22));
}

fn plate(p: &Pen, r: Rect) {
    p.grad(r, &[(0.0, mix(p.style.top, Color32::WHITE, 0.14)), (0.1, p.style.top), (1.0, p.style.bottom)]);
    let mut rnd = synth_noise(65);
    let mut m = Mesh::default();
    for _ in 0..2600 {
        let (x, y, w) = (r.min.x + rnd() * r.width(), r.min.y + rnd() * r.height(), 20.0 + 120.0 * rnd());
        let c = if rnd() > 0.5 { shine((rnd() * 4.0) as u8) } else { shade((rnd() * 9.0) as u8) };
        m.add_colored_rect(p.r(Rect::from_min_max(pos2(x, y), pos2((x + w).min(r.max.x), y + 0.6))), c);
    }
    p.p.add(Shape::mesh(m));
    p.line(r.left_top() + vec2(0.0, 0.8), r.right_top() + vec2(0.0, 0.8), 1.4, shine(150));
    p.line(r.left_bottom() - vec2(0.0, 0.8), r.right_bottom() - vec2(0.0, 0.8), 1.6, shade(120));
    for (k, x) in [r.min.x + 0.5 * EAR, r.max.x - 0.5 * EAR].into_iter().enumerate() {
        for (i, y) in [r.min.y + 34.0, r.max.y - 34.0].into_iter().enumerate() {
            p.fill(Rect::from_center_size(pos2(x, y), vec2(18.0, 11.0)), 5.5, Color32::from_gray(0x10));
            p.screw(pos2(x, y), 0.4 + 1.3 * (i + 2 * k) as f32);
        }
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    plate(p, Rect::from_min_size(Pos2::ZERO, l.size));
    let on = l.controls.iter().find(|c| c.kind == Kind::Button).is_none_or(|c| ps[c.index].value() > 0.5);
    meter(p, METER, sh.readings()[0], on);
    let x = METER.center().x;
    p.print(pos2(x, 201.0), def.name, 21.0, INK);
    p.bold(pos2(x, 226.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 11.0, INK);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        let ghost = sh.ghost(c.index);
        match c.kind {
            Kind::Silver(_) => {
                knob(p, m, q.value(), ghost, hot);
                p.bold(m + vec2(0.0, KNOB + 36.0), Align2::CENTER_CENTER, c.label, 13.0, INK);
            }
            Kind::Tuning => {
                // a trimmer that is turned with a screwdriver, sunk into the plate
                p.disc(m, SCREW + 1.5, shade(120), shade(60));
                p.disc(m, SCREW, Color32::from_gray(if hot { 0xea } else { 0xd8 }), Color32::from_gray(0x86));
                let d = dir(q.value());
                p.line(m - d * (SCREW - 1.5), m + d * (SCREW - 1.5), 2.6, Color32::from_gray(0x24));
                for i in [0.0, 1.0] { p.line(m + dir(i) * (SCREW + 3.0), m + dir(i) * (SCREW + 7.0), 1.1, INK) }
                p.bold(m - vec2(0.0, SCREW + 12.0), Align2::CENTER_CENTER, c.label, 9.5, INK);
            }
            Kind::Rotary(names) => {
                let last = (names.len() - 1).max(1) as f32;
                for (i, name) in names.iter().enumerate() {
                    let d = turn(i as f32 / last);
                    p.line(m + d * (TURNED + 2.0), m + d * (TURNED + 6.0), 1.2, INK);
                    let at = m + d * (TURNED + 10.0);
                    let (a, up) = match i { 0 => (Align2::RIGHT_CENTER, 0.0), 1 => (Align2::CENTER_BOTTOM, 2.0), _ => (Align2::LEFT_CENTER, 0.0) };
                    p.bold(at - vec2(0.0, up), a, name, 9.5, INK);
                }
                p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * TURNED)), TURNED, 3.0, 7.0, 150);
                p.disc(m, TURNED, Color32::from_gray(if hot { 0x52 } else { 0x3c }), Color32::from_gray(0x0c));
                p.line(m + turn(q.value()) * 5.0, m + turn(q.value()) * (TURNED - 1.0), 2.6, Color32::from_gray(0xf4));
                p.bold(m + vec2(0.0, TURNED + 13.0), Align2::CENTER_CENTER, c.label, 9.5, INK);
            }
            Kind::Switch(names) => {
                let up = q.value() < 0.5;
                fascia::toggle(p, m, vec2(0.0, if up { -1.0 } else { 1.0 }), hot);
                for (name, y) in names.iter().zip([-24.0, 24.0]) { p.bold(m + vec2(0.0, y), Align2::CENTER_CENTER, name, 9.5, INK); }
            }
            _ => {
                let on = q.value() > 0.5;
                p.disc(m - vec2(0.0, LAMP), 9.5, Color32::from_gray(0xe0), Color32::from_gray(0x5c));
                p.led(m - vec2(0.0, LAMP), on, Color32::from_rgb(0xff, 0x3a, 0x22));
                fascia::toggle(p, m, vec2(0.0, if on { -1.0 } else { 1.0 }), hot);
                p.bold(m - vec2(0.0, 23.0), Align2::CENTER_CENTER, c.label, 9.5, INK);
                p.bold(m + vec2(0.0, 23.0), Align2::CENTER_CENTER, "OFF", 9.5, INK);
            }
        }
    }
}
