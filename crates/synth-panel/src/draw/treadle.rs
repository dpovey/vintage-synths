//! The look of an effect of the late 1960s in two parts: a black plate with white print in a case of grey hammered steel, and beside it a pedal for
//! the foot, with two strips of rubber on aluminium. The pedal is a `Fader`, toe down for more, and its heel switch a `Button`.
use super::*;

/// The case, the plate in it, and the pedal.
const CASE: Rect = Rect { min: pos2(12.0, 14.0), max: pos2(566.0, 404.0) };
const PLATE: Rect = Rect { min: pos2(32.0, 28.0), max: pos2(546.0, 344.0) };
const KNOB: f32 = 27.0;
const ROCKER: Vec2 = vec2(52.0, 30.0);
const TREAD: Vec2 = vec2(118.0, 300.0);
pub const TRAVEL: f32 = 240.0;

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Switch(_) => ROCKER,
        Kind::Fader => TREAD,
        Kind::Button => vec2(34.0, 24.0),
        _ => Vec2::splat(2.0 * KNOB + 6.0),
    }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    matches!(c.kind, Kind::Switch(_)).then_some(if at.x < c.rect.center().x { 0.0 } else { 1.0 })
}

fn dir(v: f32) -> Vec2 {
    let a = (135.0 + 270.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}

/// Enamel that dried in drops.
fn hammered(p: &Pen, r: Rect, seed: u32) {
    p.shadow(r, 6.0, 4.0, 10.0, 200);
    p.fill(r, 5.0, Color32::from_rgb(0x55, 0x55, 0x52));
    p.grad(r.shrink(2.0), &[(0.0, Color32::from_rgb(0x74, 0x74, 0x70)), (0.05, Color32::from_rgb(0x5e, 0x5e, 0x5b)), (0.85, Color32::from_rgb(0x4c, 0x4c, 0x49)), (1.0, Color32::from_rgb(0x34, 0x34, 0x32))]);
    let mut rnd = synth_noise(seed);
    let mut m = Mesh::default();
    for _ in 0..(r.area() * 0.035) as usize {
        let at = r.shrink(3.0).min + vec2(rnd() * (r.width() - 9.0), rnd() * (r.height() - 8.0));
        let c = if rnd() > 0.5 { shine((rnd() * 15.0) as u8) } else { shade((rnd() * 34.0) as u8) };
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0 + 2.6 * rnd(), 0.8 + 1.8 * rnd()))), c);
    }
    p.p.add(Shape::mesh(m));
}

fn knob(p: &Pen, c: Pos2, v: f32, hot: bool) {
    // two rings with a spoke at each mark of the scale
    for r in [KNOB - 2.0, KNOB + 3.5] {
        let arc: Vec<Pos2> = (0..=60).map(|i| p.at(c + dir(i as f32 / 60.0) * r)).collect();
        p.p.add(Shape::line(arc, Stroke::new(1.3 * p.s, p.ink())));
    }
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(c + d * (KNOB - 2.0), c + d * (KNOB + 3.5), 1.3, p.ink());
        if i % 2 == 1 { p.thin(c + d * (KNOB + 11.0), Align2::CENTER_CENTER, &i.to_string(), 10.5, true) }
    }
    p.thin(c + vec2(-22.0, KNOB + 8.0), Align2::CENTER_CENTER, "MIN.", 9.5, true);
    p.thin(c + vec2(23.0, KNOB + 8.0), Align2::CENTER_CENTER, "MAX.", 9.5, true);
    // a round skirt and a bar with a white line at its end
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.shadow(Rect::from_center_size(c, Vec2::splat(36.0)), 18.0, 3.0, 8.0, 220);
    p.disc(c, 18.0, g(0x3a), g(0x08));
    let (d, side) = (dir(v), vec2(-dir(v).y, dir(v).x));
    let bar = [c + d * 26.0 + side * 3.6, c + d * 26.0 - side * 3.6, c - d * 20.0 - side * 7.0, c - d * 20.0 + side * 7.0];
    p.p.add(Shape::convex_polygon(bar.map(|q| p.at(q)).to_vec(), g(0x24), Stroke::new(1.0 * p.s, g(0x4c))));
    p.line(c + d * 9.0, c + d * 25.0, 1.8, Color32::from_gray(0xf4));
}

/// It leans to the side that is pushed: red for the first name, white for the second.
fn rocker(p: &Pen, r: Rect, names: &[&str], right: bool, hot: bool) {
    let c = r.center();
    for x in [r.min.x - 13.0, r.max.x + 13.0] {
        p.disc(pos2(x, c.y), 5.0, Color32::from_gray(0xd0), Color32::from_gray(0x60));
        p.line(pos2(x - 3.0, c.y - 1.5), pos2(x + 3.0, c.y + 1.5), 1.2, Color32::from_gray(0x2c));
    }
    p.fill(r.expand(2.5), 2.0, Color32::from_gray(0x2e));
    p.fill(r.expand(1.0), 1.0, Color32::BLACK);
    let k = if hot { 0.12 } else { 0.0 };
    for (is_right, colour) in [(false, Color32::from_rgb(0xb8, 0x1c, 0x2a)), (true, Color32::from_rgb(0xe8, 0xe6, 0xde))] {
        let half = if is_right { Rect::from_min_max(pos2(c.x, r.min.y), r.max) } else { Rect::from_min_max(r.min, pos2(c.x, r.max.y)) };
        let down = is_right == right;
        let half = if down { half.shrink2(vec2(0.0, 1.5)) } else { half };
        let base = mix(mix(colour, Color32::WHITE, k), Color32::BLACK, if down { 0.38 } else { 0.0 });
        p.grad(half, &[(0.0, mix(base, Color32::WHITE, 0.25)), (0.15, base), (0.85, base), (1.0, mix(base, Color32::BLACK, 0.35))]);
        // a line from each half to its name
        let (x, to) = if is_right { (c.x + 9.0, c.x + 20.0) } else { (c.x - 9.0, c.x - 20.0) };
        let y = c.y + 47.0;
        p.line(pos2(x, r.max.y + 5.0), pos2(x, y), 1.4, p.ink());
        p.line(pos2(x, y), pos2(to, y), 1.4, p.ink());
        let (a, name) = if is_right { (Align2::LEFT_CENTER, names[1]) } else { (Align2::RIGHT_CENTER, names[0]) };
        p.thin(pos2(to + if is_right { 3.0 } else { -3.0 }, y), a, name, 12.0, true);
    }
    p.line(pos2(c.x, r.min.y), pos2(c.x, r.max.y), 1.4, shade(130));
}

fn jack(p: &Pen, c: Pos2) {
    let g = Color32::from_gray;
    p.p.circle_stroke(p.at(c), 18.0 * p.s, Stroke::new(1.4 * p.s, p.ink()));
    let nut: Vec<Pos2> = (0..6).map(|i| { let a = i as f32 * std::f32::consts::FRAC_PI_3 + 0.3; p.at(c + vec2(a.cos(), a.sin()) * 14.5) }).collect();
    p.p.add(Shape::convex_polygon(nut, g(0x9c), Stroke::new(0.8 * p.s, g(0x50))));
    p.disc(c, 10.5, g(0xe4), g(0x74));
    p.disc(c, 6.0, g(0x06), g(0x1c));
}
fn socket(p: &Pen, c: Pos2) {
    let g = Color32::from_gray;
    let ears: Vec<Pos2> = (0..40).map(|i| { let a = std::f32::consts::TAU * i as f32 / 40.0; p.at(c + vec2(a.cos() * 27.0, a.sin() * 17.0 * (1.0 - 0.45 * a.cos().powi(4)))) }).collect();
    p.p.add(Shape::convex_polygon(ears, g(0xb8), Stroke::new(0.8 * p.s, g(0x58))));
    for x in [-20.0, 20.0] { p.disc(c + vec2(x, 0.0), 3.4, g(0xe8), g(0x60)) }
    p.disc(c, 13.0, g(0x50), g(0x14));
    p.disc(c, 11.0, g(0x16), g(0x24));
    for i in 0..5 {
        let a = (45.0 * i as f32).to_radians();
        p.p.circle_filled(p.at(c + vec2(a.cos(), a.sin()) * 6.8), 1.5 * p.s, g(0x02));
    }
}

/// The pedal from above: the further its toe is down, the smaller that end looks.
fn tread(p: &Pen, r: Rect, v: f32, hot: bool) {
    let c = r.center();
    let end = |y: f32, narrow: f32| (pos2(c.x - r.width() / 2.0 * narrow, y), pos2(c.x + r.width() / 2.0 * narrow, y));
    let (toe, heel) = (end(r.min.y + 3.0 + 9.0 * v, 0.99 - 0.10 * v), end(r.max.y, 0.90 + 0.10 * v));
    let k = if hot { 10 } else { 0 };
    let light = |x: u8| Color32::from_rgb(x + k, x + k, x - 4 + k);
    let mut m = Mesh::default();
    // toe down, that end turns away from the light
    for (q, shade) in [(toe.0, 0xe2 - (64.0 * v) as u8), (toe.1, 0xd2 - (64.0 * v) as u8), (heel.1, 0xa8 + (50.0 * v) as u8), (heel.0, 0xb8 + (50.0 * v) as u8)] { m.colored_vertex(p.at(q), light(shade)) }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.shadow(Rect::from_min_max(pos2(r.min.x + 4.0, toe.0.y), r.max), 4.0, 5.0, 10.0, 190);
    p.p.add(Shape::mesh(m));
    p.p.add(Shape::closed_line([toe.0, toe.1, heel.1, heel.0].map(|q| p.at(q)).to_vec(), Stroke::new(1.2 * p.s, Color32::from_gray(0x5a))));
    let on = |x: f32, y: f32| {
        let (a, b) = (toe.0 + (toe.1 - toe.0) * x, heel.0 + (heel.1 - heel.0) * x);
        a + (b - a) * y
    };
    for x in [0.30, 0.70] {
        let half = 0.145;
        let mut strip = Vec::new();
        for i in 0..=12 { let a = std::f32::consts::PI * (1.0 + i as f32 / 12.0); strip.push(p.at(on(x + half * a.cos(), 0.12 + 0.055 * a.sin()))) }
        for i in 0..=12 { let a = std::f32::consts::PI * i as f32 / 12.0; strip.push(p.at(on(x + half * a.cos(), 0.88 + 0.055 * a.sin()))) }
        p.p.add(Shape::convex_polygon(strip, Color32::from_gray(0x1c), Stroke::new(1.0 * p.s, Color32::from_gray(0x3c))));
        for i in 0..46 {
            let y = 0.115 + 0.77 * i as f32 / 45.0;
            p.line(on(x - half * 0.86, y), on(x + half * 0.86, y), 0.8, shine(12));
        }
    }
    for (x, y) in [(0.07, 0.03), (0.93, 0.03), (0.07, 0.97), (0.93, 0.97)] { p.disc(on(x, y), 3.6, Color32::from_gray(0xf0), Color32::from_gray(0x70)) }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, Color32::from_rgb(0x2b, 0x27, 0x24)), (1.0, Color32::from_rgb(0x1b, 0x18, 0x16))]);
    // the cable between the two, under both
    let bend = |t: f32| pos2(540.0 + 90.0 * t, 60.0 - 44.0 * (t * std::f32::consts::PI).sin());
    let cable: Vec<Pos2> = (0..=30).map(|i| p.at(bend(i as f32 / 30.0))).collect();
    for (wide, c) in [(8.0, Color32::from_gray(0x48)), (5.5, Color32::from_gray(0x74)), (2.0, Color32::from_gray(0x96))] { p.p.add(Shape::line(cable.clone(), Stroke::new(wide * p.s, c))); }

    hammered(p, CASE, 68);
    // the front of the case slopes away
    p.grad(Rect::from_min_max(pos2(CASE.min.x + 2.0, 360.0), CASE.max - vec2(2.0, 2.0)), &[(0.0, shine(24)), (0.08, shade(20)), (1.0, shade(110))]);
    p.fill(PLATE, 1.0, Color32::from_rgb(0x12, 0x12, 0x15));
    p.grad(Rect::from_min_max(PLATE.min, pos2(PLATE.max.x, 86.0)), &[(0.0, Color32::from_rgb(0x24, 0x24, 0x2a)), (1.0, Color32::from_rgb(0x1b, 0x1b, 0x20))]);
    // a white line round it that steps in at each corner, for the screws
    let r = PLATE.shrink(5.0);
    let mut line = Vec::new();
    for (c, from) in [(r.left_top(), 90.0f32), (r.right_top(), 180.0), (r.right_bottom(), 270.0), (r.left_bottom(), 0.0)] {
        for i in 0..=8 {
            let a = (from - 90.0 * i as f32 / 8.0).to_radians();
            line.push(p.at(c + vec2(a.cos(), a.sin()) * 13.0));
        }
        p.screw(c + vec2(if c.x < r.center().x { 3.0 } else { -3.0 }, if c.y < r.center().y { 3.0 } else { -3.0 }), 0.5 + c.x * 0.01);
    }
    p.p.add(Shape::closed_line(line, Stroke::new(1.6 * p.s, p.ink())));
    let font = FontId::new(35.0 * p.s, cabinet::script());
    let pixel = 1.0 / p.p.ctx().pixels_per_point();
    for dx in [0.0, pixel, 2.0 * pixel] { p.p.text(p.at(pos2(289.0, 58.0)) + vec2(dx, 0.0), Align2::CENTER_CENTER, def.name, font.clone(), p.ink()); }

    for (x, n) in [(86.0, "1"), (150.0, "2")] {
        jack(p, pos2(x, 254.0));
        p.thin(pos2(x, 281.0), Align2::CENTER_CENTER, n, 11.0, true);
    }
    p.thin(pos2(118.0, 294.0), Align2::CENTER_CENTER, "INSTRUMENTS", 12.0, true);
    jack(p, pos2(256.0, 254.0));
    p.thin(pos2(256.0, 288.0), Align2::CENTER_CENTER, "OUTPUT", 12.0, true);
    socket(p, pos2(360.0, 254.0));
    p.thin(pos2(360.0, 281.0), Align2::CENTER_CENTER, "FOOT", 12.0, true);
    p.thin(pos2(360.0, 294.0), Align2::CENTER_CENTER, "CONTROL", 12.0, true);
    p.thin(pos2(478.0, 288.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 12.0, true);

    // the pedal's case; its lamp is out while the pedal's heel holds the phasing off
    let pedal = l.controls.iter().find(|c| c.kind == Kind::Fader).map_or(CASE, |c| c.rect);
    hammered(p, Rect::from_min_max(pedal.min - vec2(9.0, 8.0), pedal.max + vec2(9.0, 8.0)), 7);
    let off = l.controls.iter().find(|c| c.kind == Kind::Button).is_some_and(|c| ps[c.index].value() > 0.5);
    let jewel = pos2(478.0, 146.0);
    let red = if off { Color32::from_rgb(0x4a, 0x0c, 0x12) } else { Color32::from_rgb(0xe0, 0x20, 0x30) };
    if !off { for (r, a) in [(30.0, 0.08), (23.0, 0.14)] { p.p.circle_filled(p.at(jewel), r * p.s, red.gamma_multiply(a)); } }
    p.disc(jewel, 17.0, Color32::from_gray(0xf0), Color32::from_gray(0x78));
    p.disc(jewel, 11.5, mix(red, Color32::WHITE, 0.25), mix(red, Color32::BLACK, 0.45));
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::FRAC_PI_3 + 0.2;
        p.line(jewel, jewel + vec2(a.cos(), a.sin()) * 10.5, 0.8, mix(red, Color32::BLACK, 0.4));
    }

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Switch(names) => rocker(p, c.rect, names, q.value() > 0.5, hot),
            Kind::Fader => {
                tread(p, c.rect, q.value(), hot);
                p.thin(pos2(c.rect.min.x - 4.0, c.rect.min.y - 17.0), Align2::LEFT_CENTER, c.label, 12.0, true);
                p.thin(pos2(c.rect.max.x + 4.0, c.rect.min.y - 17.0), Align2::RIGHT_CENTER, &q.text(q.value()), 12.0, true);
            }
            Kind::Button => {
                let on = q.value() > 0.5;
                p.fill(c.rect.shrink(1.0), 4.0, Color32::from_gray(0x08));
                let cap = c.rect.shrink(3.0).translate(vec2(0.0, if on { 1.0 } else { 0.0 }));
                let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
                p.grad(cap, &[(0.0, g(if on { 0x60 } else { 0xd8 })), (0.5, g(if on { 0x78 } else { 0xb0 })), (1.0, g(if on { 0x90 } else { 0x70 }))]);
                p.thin(pos2(c.rect.min.x - 6.0, m.y), Align2::RIGHT_CENTER, c.label, 11.0, true);
            }
            _ => {
                knob(p, m, q.value(), hot);
                p.thin(m + vec2(0.0, KNOB + 21.0), Align2::CENTER_CENTER, c.label, 12.0, true);
            }
        }
    }
}
