//! The pale grey case.
use super::*;

const CASE_COLOUR: Color32 = Color32::from_rgb(0xcf, 0xce, 0xc8);
const PRINT: Color32 = Color32::from_rgb(0x24, 0x25, 0x27);
const KEY: Color32 = Color32::from_rgb(0xe6, 0xe3, 0xd8);
const ORANGE: Color32 = Color32::from_rgb(0xe8, 0x64, 0x1c);
/// The sections of the drums' knobs: where the first begins, how wide a column of knobs is, and how many columns each has.
const LEFT: f32 = 56.0;
const COLUMN: f32 = 75.2;
const SECTIONS: [(&str, usize); 8] = [("BASS DRUM", 2), ("SNARE DRUM", 2), ("LOW TOM", 2), ("MID TOM", 2), ("HI TOM", 2), ("RIM SHOT", 1), ("HI-HAT", 2), ("CYMBALS", 2)];
const DRUMS: usize = 11;
/// From one drum's pair of buttons to the next, and their height.
const PAIR: f32 = 15.0 * COLUMN / DRUMS as f32;
const BUTTONS_Y: f32 = 568.0;

pub fn place(part: Part) -> Option<Rect> {
    match part {
        Part::Drum(n) if (n as usize) < 2 * DRUMS => {
            let x = LEFT + PAIR * ((n / 2) as f32 + 0.5) + if n % 2 == 0 { -23.0 } else { 23.0 };
            Some(Rect::from_center_size(pos2(x, BUTTONS_Y), vec2(42.0, 44.0)))
        }
        Part::Back => Some(Rect::from_min_size(pos2(850.0, 91.0), vec2(30.0, 40.0))),
        Part::On => Some(Rect::from_min_size(pos2(1146.0, 91.0), vec2(30.0, 40.0))),
        _ => None,
    }
}

pub fn case(p: &Pen, def: &Panel, l: &Layout) {
    p.grad(Rect::from_min_max(Pos2::ZERO, pos2(W, CASE)), &[(0.0, mix(CASE_COLOUR, Color32::WHITE, 0.25)), (1.0, CASE_COLOUR)]);
    let mut rnd = synth_noise(83);
    let mut m = Mesh::default();
    for _ in 0..5000 {
        let at = pos2(rnd() * W, rnd() * CASE);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0, 1.0))), if rnd() > 0.5 { shine(40) } else { shade(12) });
    }
    p.p.add(Shape::mesh(m));
    // dark at the top, where the name is, and along the front
    let top = Rect::from_min_max(Pos2::ZERO, pos2(W, 142.0));
    p.grad(top, &[(0.0, mix(GREY.ground, Color32::WHITE, 0.08)), (1.0, GREY.ground)]);
    p.fill(Rect::from_min_size(pos2(0.0, 142.0), vec2(W, 3.0)), 0.0, ORANGE);
    p.bold(pos2(56.0, 111.0), Align2::LEFT_CENTER, def.name, 42.0, GREY.print);
    let mut x = LEFT;
    for (name, columns) in SECTIONS {
        let r = Rect::from_min_size(pos2(x + 2.0, 154.0), vec2(COLUMN * columns as f32 - 4.0, 240.0));
        section(p, r, name);
        if columns == 1 {
            p.fill(Rect::from_min_size(pos2(r.min.x, 268.0), vec2(r.width(), 20.0)), 0.0, PRINT);
            text(p, pos2(r.center().x, 278.0), "CLAP", 9.6, GREY.print);
        }
        x += COLUMN * columns as f32;
    }
    let wide = 15.0 * COLUMN - 4.0;
    section(p, Rect::from_min_size(pos2(LEFT + 2.0, 400.0), vec2(wide, 118.0)), "");
    section(p, Rect::from_min_size(pos2(LEFT + 2.0, 524.0), vec2(wide, 108.0)), "");
    window(p, l.display, None);
    p.edge(Rect::from_min_size(pos2(850.0, 91.0), vec2(326.0, 40.0)), 4.0, 1.4, GREY.print);
    let strip = Rect::from_min_max(pos2(0.0, 644.0), pos2(W, CASE));
    p.grad(strip, &[(0.0, shade(120)), (0.08, GREY.ground), (1.0, GREY.ground)]);
}
/// A field a little darker than the case, with its name in a dark bar at its top.
fn section(p: &Pen, r: Rect, name: &str) {
    p.fill(r.translate(vec2(0.0, 1.0)), 3.0, shine(120));
    p.fill(r, 3.0, mix(CASE_COLOUR, Color32::BLACK, 0.10));
    p.edge(r, 3.0, 1.0, PRINT.gamma_multiply(0.5));
    if name.is_empty() { return }
    p.fill(Rect::from_min_size(r.min, vec2(r.width(), 20.0)), 3.0, PRINT);
    text(p, pos2(r.center().x, r.min.y + 10.0), name, 9.6, GREY.print);
}

fn knob(p: &Pen, m: Pos2, r: f32, at: f32, ghost: Option<f32>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    for i in 0..=10 { let d = turn(i as f32 / 10.0); p.line(m + d * (r + 3.0), m + d * (r + 6.0), 1.1, PRINT) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 3.0, 7.0, 110);
    p.disc(m, r, g(0x58), g(0x20));
    p.disc(m, r * 0.76, g(0x46), g(0x2c));
    p.line(m + turn(at) * (r * 0.25), m + turn(at) * (r * 0.96), 2.6, Color32::WHITE);
    if let Some(v) = ghost { p.line(m + turn(v) * r, m + turn(v) * (r + 6.0), 2.4, AMBER) }
}

pub fn control(p: &Pen, c: &Placed, q: &P1, at: f32, ghost: Option<f32>, hot: bool, sh: &Shared) {
    let m = c.rect.center();
    let push = Rect::from_center_size(m, vec2(46.0, 40.0));
    match c.kind {
        Kind::Silver(volume) => {
            knob(p, m, 21.0, at, ghost, hot);
            if volume { return below(p, m + vec2(0.0, 40.0), c.label, 8.8, PRINT) }
            let r = Rect::from_center_size(m + vec2(0.0, 42.0), vec2(56.0, 24.0));
            window(p, r, Some(PRINT));
            digits(p, r, Align2::CENTER_CENTER, &short(q, at), 18.0);
            below(p, m + vec2(0.0, 64.0), c.label, 8.8, PRINT);
        }
        Kind::Cap(_) => {
            cap(p, Rect::from_center_size(m, vec2(56.0, 48.0)), ORANGE, hot, at > 0.5);
            below(p, m + vec2(0.0, 33.0), c.label, 8.8, PRINT);
            lamp(p, m - vec2(0.0, 50.0), sh.light.load(Relaxed));
        }
        Kind::Pad(_) => {
            let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
            cap(p, push, KEY, hot, down);
            below(p, m + vec2(0.0, 30.0), c.label, 8.8, PRINT);
        }
        Kind::Value => {
            valued(p, push, KEY, hot, &short(q, at), PRINT);
            below(p, m + vec2(0.0, 30.0), c.label, 8.8, PRINT);
            if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(push.min.x + push.width() * g, push.max.y - 1.0), vec2(3.0, 7.0)), 0.0, AMBER) }
        }
        _ => {
            knob(p, m, 18.0, at, ghost, hot);
            below(p, m + vec2(0.0, 37.0), c.label, 8.8, PRINT);
        }
    }
}

pub fn buttons(p: &Pen, m: &Machine, sh: &Shared, v: &View) {
    let sounds = m.lit(sh);
    let state = |part: Part| (v.hover == Some(Hit::Machines(part)), v.drag.as_ref().is_some_and(|d| d.hit == Hit::Machines(part)));
    for (n, d) in m.drums.iter().enumerate() {
        let part = Part::Drum(n as u8);
        let Some(r) = place(part) else { continue };
        let (hot, down) = state(part);
        let lit = sounds >> n & 1 == 1;
        let face = cap(p, r, if lit { mix(KEY, ORANGE, 0.6) } else { KEY }, hot, down);
        // the second of a pair is the accented one
        if n % 2 == 1 { p.fill(Rect::from_center_size(pos2(face.center().x, face.min.y + 7.0), vec2(16.0, 3.0)), 1.0, ORANGE) }
        if n % 2 == 0 {
            let chosen = d.row as usize == v.drums.row;
            let at = pos2(r.max.x + 2.0, r.max.y + 14.0);
            if chosen { p.fill(Rect::from_center_size(at, vec2(88.0, 16.0)), 3.0, PRINT) }
            text(p, at, &d.name.to_uppercase(), 9.6, if chosen { GREY.print } else { PRINT });
        }
    }
    for (part, dir) in [(Part::Back, -1.0), (Part::On, 1.0)] {
        let Some(r) = place(part) else { continue };
        p.fill(r.shrink(3.0), 3.0, if state(part).0 { mix(GREY.box_, Color32::WHITE, 0.25) } else { GREY.box_ });
        let c = r.center();
        let tri = [c + vec2(4.0 * dir, 0.0), c + vec2(-3.5 * dir, -6.0), c + vec2(-3.5 * dir, 6.0)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, GREY.print, Stroke::NONE));
    }
    // which pattern plays
    if sh.light.load(Relaxed) {
        let part = (sh.readings()[0] as usize).min(2);
        text(p, pos2(1082.0, 414.0), &format!("PLAYS {}", m.part_names[part]).to_uppercase(), 8.0, PRINT);
    }
}
