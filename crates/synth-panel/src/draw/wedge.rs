//! The look of a wah on the floor, seen from above: a black cast case and on it a treadle covered in ridged rubber, which rocks. The treadle is a
//! `Fader`, toe down for more; the switch under the toe is a `Button` with a lamp, drawn beside it, where a mouse can reach it. `Knob` is a small knob.
use super::*;

const CASE: Rect = Rect { min: pos2(182.0, 18.0), max: pos2(398.0, 452.0) };
const TREAD: Vec2 = vec2(172.0, 384.0);
pub(super) const SWITCH: f32 = 25.0;
const KNOB: f32 = 21.0;
pub const TRAVEL: f32 = 300.0;

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Fader => TREAD,
        Kind::Button => Vec2::splat(2.0 * SWITCH + 6.0),
        _ => Vec2::splat(2.0 * KNOB + 10.0),
    }
}

/// Paint that dried in wrinkles, on a casting with rounded edges.
fn cast(p: &Pen, r: Rect) {
    let g = Color32::from_gray;
    p.shadow(r, 14.0, 7.0, 16.0, 210);
    p.fill(r, 16.0, g(0x0a));
    p.fill(r.shrink(1.5), 15.0, g(0x3a));
    p.fill(Rect::from_min_max(r.min + vec2(2.5, 3.5), r.max - vec2(2.5, 2.0)), 14.0, g(0x20));
    let mut rnd = synth_noise(95);
    let mut m = Mesh::default();
    for _ in 0..(r.area() * 0.05) as usize {
        let at = r.shrink(7.0).min + vec2(rnd() * (r.width() - 16.0), rnd() * (r.height() - 16.0));
        let c = if rnd() > 0.55 { shine((rnd() * 20.0) as u8) } else { shade((rnd() * 60.0) as u8) };
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.8 + 1.2 * rnd(), 0.8 + 1.2 * rnd()))), c);
    }
    p.p.add(Shape::mesh(m));
}

/// The end that is down is further from the eye, so it looks smaller, and darker as it turns away from the light.
fn tread(p: &Pen, r: Rect, v: f32, hot: bool) {
    let c = r.center();
    let end = |y: f32, wide: f32| (pos2(c.x - r.width() / 2.0 * wide, y), pos2(c.x + r.width() / 2.0 * wide, y));
    let (toe, heel) = (end(r.min.y + 13.0 * v, 1.0 - 0.09 * v), end(r.max.y - 13.0 * (1.0 - v), 0.91 + 0.09 * v));
    let on = |x: f32, y: f32| {
        let (a, b) = (toe.0 + (toe.1 - toe.0) * x, heel.0 + (heel.1 - heel.0) * x);
        a + (b - a) * y
    };
    let lit = |y: f32| 0x34 as f32 + if hot { 8.0 } else { 0.0 } + 22.0 * (0.5 - y) * (1.0 - 2.0 * v);
    let g = |x: f32| Color32::from_gray(x.clamp(0.0, 255.0) as u8);
    // what it throws on the case is longer at the end that is up
    let up = |v: f32| 3.0 + 9.0 * v;
    for i in 0..4 {
        let d = 1.0 + i as f32;
        let (a, b) = (up(1.0 - v) * d / 4.0, up(v) * d / 4.0);
        p.p.add(Shape::convex_polygon([toe.0 + vec2(-a * 0.3, a), toe.1 + vec2(a, a), heel.1 + vec2(b, b), heel.0 + vec2(-b * 0.3, b)].map(|q| p.at(q)).to_vec(), shade(60), Stroke::NONE));
    }
    let mut m = Mesh::default();
    for (q, y) in [(toe.0, 0.0), (toe.1, 0.0), (heel.1, 1.0), (heel.0, 1.0)] { m.colored_vertex(p.at(q), g(lit(y) * 0.72)) }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.p.add(Shape::mesh(m));
    p.p.add(Shape::closed_line([toe.0, toe.1, heel.1, heel.0].map(|q| p.at(q)).to_vec(), Stroke::new(1.6 * p.s, g(0x5c as f32))));
    // the ridges run across, so a shoe doesn't slip; they stop at a smooth band in the middle, where it rocks
    for (from, to) in [(0.035, 0.44), (0.56, 0.965)] {
        const RIDGES: usize = 19;
        for i in 0..RIDGES {
            let y = from + (to - from) * (i as f32 + 0.5) / RIDGES as f32;
            let half = (to - from) / RIDGES as f32 * 0.31;
            let (l, r) = (0.055, 0.945);
            p.p.add(Shape::convex_polygon([on(l, y - half), on(r, y - half), on(r, y + half), on(l, y + half)].map(|q| p.at(q)).to_vec(), g(lit(y)), Stroke::NONE));
            p.line(on(l, y - half), on(r, y - half), 0.9, shine(44));
            p.line(on(l, y + half), on(r, y + half), 1.2, shade(150));
        }
    }
    for x in [0.10, 0.90] { p.disc(on(x, 0.5), 4.2, Color32::from_gray(0xa8), Color32::from_gray(0x3c)) }
}

pub(super) fn cable(p: &Pen, y: f32, from: f32, to: f32) {
    let points: Vec<Pos2> = (0..=24).map(|i| { let t = i as f32 / 24.0; p.at(pos2(from + (to - from) * t, y + 16.0 * t * t)) }).collect();
    for (wide, c) in [(9.0, 0x06), (6.5, 0x24), (2.0, 0x48)] { p.p.add(Shape::line(points.clone(), Stroke::new(wide * p.s, Color32::from_gray(c)))); }
    let plug = Rect::from_two_pos(pos2(from, y - 7.0), pos2(from + (to - from).signum() * 30.0, y + 7.0));
    p.grad(plug, &[(0.0, Color32::from_gray(0x8c)), (0.3, Color32::from_gray(0xe0)), (1.0, Color32::from_gray(0x50))]);
}

/// A foot switch in its nut, with a lamp above it.
pub(super) fn switch(p: &Pen, m: Pos2, on: bool, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * SWITCH)), SWITCH, 3.0, 8.0, 200);
    let nut: Vec<Pos2> = (0..6).map(|i| { let a = i as f32 * std::f32::consts::FRAC_PI_3; p.at(m + vec2(a.cos(), a.sin()) * SWITCH) }).collect();
    p.p.add(Shape::convex_polygon(nut, g(0x8e), Stroke::new(1.0 * p.s, g(0x40))));
    p.disc(m, SWITCH - 6.0, g(0xc8), g(0x60));
    p.disc(m, SWITCH - 9.0, g(0xe6), g(0x90));
    let lamp = m - vec2(0.0, 48.0);
    let red = if on { Color32::from_rgb(0xf0, 0x2c, 0x34) } else { Color32::from_rgb(0x46, 0x0c, 0x10) };
    if on { for (r, a) in [(16.0, 0.10), (11.0, 0.18)] { p.p.circle_filled(p.at(lamp), r * p.s, red.gamma_multiply(a)); } }
    p.disc(lamp, 7.0, Color32::from_gray(0xc0), Color32::from_gray(0x50));
    p.disc(lamp, 4.8, mix(red, Color32::WHITE, 0.3), mix(red, Color32::BLACK, 0.35));
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    cable(p, 206.0, CASE.max.x - 2.0, w + 8.0);
    cable(p, 206.0, CASE.min.x + 2.0, -8.0);
    p.thin(pos2(CASE.max.x + 60.0, 186.0), Align2::CENTER_CENTER, "IN", 11.0, true);
    p.thin(pos2(CASE.min.x - 60.0, 186.0), Align2::CENTER_CENTER, "OUT", 11.0, true);
    cast(p, CASE);
    p.bold(pos2(24.0, 40.0), Align2::LEFT_CENTER, def.name, 24.0, p.ink());
    p.thin(pos2(24.0, 64.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 12.0, true);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Fader => {
                tread(p, c.rect, q.value(), hot);
                let x = CASE.max.x + 22.0;
                p.thin(pos2(x, 388.0), Align2::LEFT_CENTER, c.label, 12.0, true);
                p.bold(pos2(x, 410.0), Align2::LEFT_CENTER, &q.text(q.value()), 18.0, p.ink());
            }
            Kind::Button => {
                switch(p, m, q.value() > 0.5, hot);
                p.thin(m + vec2(0.0, SWITCH + 14.0), Align2::CENTER_CENTER, c.label, 12.0, true);
            }
            _ => {
                let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
                let dir = |v: f32| { let a = (135.0 + 270.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
                for i in 0..=10 { let d = dir(i as f32 / 10.0); p.line(m + d * (KNOB + 3.0), m + d * (KNOB + 7.0), 1.2, p.ink()) }
                p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 3.0, 8.0, 200);
                p.disc(m, KNOB, g(0x50), g(0x10));
                p.disc(m, KNOB - 5.0, g(0x3c), g(0x22));
                let d = dir(q.value());
                p.line(m + d * 6.0, m + d * (KNOB - 1.0), 2.2, Color32::from_gray(0xf2));
                p.thin(m + vec2(0.0, KNOB + 19.0), Align2::CENTER_CENTER, c.label, 12.0, true);
                p.thin(m + vec2(0.0, KNOB + 35.0), Align2::CENTER_CENTER, &q.text(q.value()), 12.0, true);
            }
        }
    }
}
