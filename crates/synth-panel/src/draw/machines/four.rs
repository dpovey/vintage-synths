//! The silver case.
use super::*;

const PRINT: Color32 = Color32::from_rgb(0x1e, 0x20, 0x24);
const METAL: Color32 = Color32::from_rgb(0xc3, 0xc6, 0xca);
const PLATE: Color32 = Color32::from_rgb(0x22, 0x24, 0x29);
const KEY: Color32 = Color32::from_rgb(0xd6, 0xd8, 0xdb);
const RED: Color32 = Color32::from_rgb(0xd2, 0x2e, 0x26);
/// The plate behind the knobs, and where the two that are no drum's begin.
const KNOBS: Rect = Rect::from_min_max(pos2(56.0, 156.0), pos2(1184.0, 338.0));
const OWN_X: f32 = 826.0;
/// The drums' pairs of buttons: the first pair's middle, from one to the next, and how far each button is from that.
const PAIRS: (Pos2, f32, f32) = (pos2(136.0, 490.0), 161.2, 29.0);
const DRUMS: u8 = 7;
/// The buttons of the sixteen steps stand over the drawer's columns, with a lamp above each.
pub const STEPS_Y: f32 = 626.0;
const LAMPS_Y: f32 = 578.0;

pub fn place(part: Part) -> Option<Rect> {
    let at = |x: f32, y: f32, w: f32, h: f32| Some(Rect::from_center_size(pos2(x, y), vec2(w, h)));
    match part {
        Part::Drum(n) if n < 2 * DRUMS => at(PAIRS.0.x + PAIRS.1 * (n / 2) as f32 + if n % 2 == 0 { -PAIRS.2 } else { PAIRS.2 }, PAIRS.0.y, 54.0, 42.0),
        Part::Step(n) => at(STEP_X.0 + STEP_X.1 * n as f32, STEPS_Y, 47.0, 62.0),
        Part::Drawer => at(1127.0, STEPS_Y, 118.0, 30.0),
        Part::Back => Some(Rect::from_min_size(pos2(850.0, 91.0), vec2(30.0, 40.0))),
        Part::On => Some(Rect::from_min_size(pos2(1146.0, 91.0), vec2(30.0, 40.0))),
        _ => None,
    }
}

pub fn case(p: &Pen, def: &Panel, l: &Layout) {
    let all = Rect::from_min_max(Pos2::ZERO, pos2(W, CASE));
    p.grad(all, &[(0.0, mix(METAL, Color32::WHITE, 0.45)), (0.25, mix(METAL, Color32::WHITE, 0.10)), (0.8, METAL), (1.0, mix(METAL, Color32::BLACK, 0.16))]);
    // brushed from side to side; a white made with its alpha alone comes out far too bright on so light a metal
    let mut rnd = synth_noise(606);
    let mut m = Mesh::default();
    for _ in 0..2600 {
        let (at, long) = (pos2(rnd() * W, rnd() * CASE), 60.0 + 320.0 * rnd());
        let r = Rect::from_min_size(at, vec2(long, 0.7)).intersect(all);
        m.add_colored_rect(p.r(r), if rnd() > 0.5 { { let a = (15.0 * rnd()) as u8; Color32::from_rgba_premultiplied(a, a, a, a) } } else { shade((11.0 * rnd()) as u8) });
    }
    p.p.add(Shape::mesh(m));
    p.bold(pos2(56.0, 104.0), Align2::LEFT_CENTER, def.name, 46.0, PRINT);
    p.bold(pos2(58.0, 62.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 12.0, PRINT);
    for (y, c) in [(141.0, PRINT), (144.5, RED)] { p.fill(Rect::from_min_size(pos2(56.0, y), vec2(W - 112.0, 2.0)), 0.0, c) }

    p.fill(KNOBS.translate(vec2(0.0, 1.2)), 7.0, shine(170));
    p.fill(KNOBS, 7.0, Color32::from_gray(0x0a));
    p.grad(KNOBS.shrink(1.5), &[(0.0, mix(PLATE, Color32::BLACK, 0.35)), (0.1, PLATE), (1.0, mix(PLATE, Color32::WHITE, 0.05))]);
    p.line(pos2(OWN_X, KNOBS.min.y + 16.0), pos2(OWN_X, KNOBS.max.y - 16.0), 1.2, SILVER.print.gamma_multiply(0.5));
    p.bold(pos2(78.0, KNOBS.min.y + 20.0), Align2::LEFT_CENTER, "LEVEL", 10.0, SILVER.print);
    p.line(pos2(122.0, KNOBS.min.y + 20.0), pos2(OWN_X - 22.0, KNOBS.min.y + 20.0), 1.0, SILVER.print.gamma_multiply(0.5));
    // what runs the pattern, the drums, and the steps
    for y in [452.0, 556.0] {
        p.line(pos2(56.0, y), pos2(W - 56.0, y), 1.2, PRINT.gamma_multiply(0.55));
        p.line(pos2(56.0, y + 1.4), pos2(W - 56.0, y + 1.4), 1.0, shine(150));
    }
    window(p, l.display, None);
    p.edge(Rect::from_min_size(pos2(850.0, 91.0), vec2(326.0, 40.0)), 4.0, 1.4, PRINT);
}

/// Turned aluminium with a dark line.
fn knob(p: &Pen, m: Pos2, r: f32, at: f32, ghost: Option<f32>, hot: bool) {
    for i in 0..=10 { let d = turn(i as f32 / 10.0); p.line(m + d * (r + 4.0), m + d * (r + 8.0), 1.2, SILVER.print) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 4.0, 9.0, 210);
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 20 } else { 0 }));
    p.disc(m, r, g(0xd8), g(0x58));
    for i in 0..(r * 2.0) as usize {
        let a = std::f32::consts::TAU * i as f32 / (r * 2.0).floor();
        let d = vec2(a.cos(), a.sin());
        p.line(m + d * (r * 0.86), m + d * (r * 0.99), 1.0, shade(120));
    }
    p.disc(m, r * 0.82, g(0xe6), g(0xa4));
    p.disc(m, r * 0.72, g(0xb8), g(0xd6));
    p.line(m + turn(at) * (r * 0.18), m + turn(at) * (r * 0.95), 3.2, PRINT);
    if let Some(v) = ghost { p.line(m + turn(v) * r, m + turn(v) * (r + 8.0), 2.6, AMBER) }
}

pub fn control(p: &Pen, c: &Placed, q: &P1, at: f32, ghost: Option<f32>, hot: bool, sh: &Shared) {
    let m = c.rect.center();
    let push = Rect::from_center_size(m, vec2(50.0, 40.0));
    match c.kind {
        Kind::Silver(volume) => {
            knob(p, m, 26.0, at, ghost, hot);
            below(p, m + vec2(0.0, 47.0), c.label, 10.0, SILVER.print);
            if volume { return }
            let r = Rect::from_center_size(m + vec2(90.0, 0.0), vec2(74.0, 32.0));
            window(p, r, None);
            digits(p, r, Align2::CENTER_CENTER, &short(q, at), 22.0);
        }
        Kind::Cap(_) => {
            cap(p, Rect::from_center_size(m, vec2(74.0, 62.0)), RED, hot, at > 0.5);
            below(p, m + vec2(0.0, 42.0), c.label, 9.4, PRINT);
            lamp(p, pos2(m.x, LAMPS_Y), sh.light.load(Relaxed));
        }
        Kind::Pad(_) => {
            let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
            cap(p, push, KEY, hot, down);
            below(p, m + vec2(0.0, 31.0), c.label, 9.4, PRINT);
        }
        Kind::Value => {
            valued(p, push, KEY, hot, &short(q, at), PRINT);
            below(p, m + vec2(0.0, 31.0), c.label, 9.4, PRINT);
            if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(push.min.x + push.width() * g, push.max.y - 1.0), vec2(3.0, 7.0)), 0.0, AMBER) }
        }
        _ => {
            knob(p, m, 24.0, at, ghost, hot);
            below(p, m + vec2(0.0, 47.0), c.label, 10.0, SILVER.print);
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
        let face = cap(p, r, if sounds >> n & 1 == 1 { mix(KEY, RED, 0.55) } else { KEY }, hot, down);
        // the second of a pair is the accented one
        if n % 2 == 1 { p.fill(Rect::from_center_size(pos2(face.center().x, face.min.y + 7.0), vec2(18.0, 3.0)), 1.0, RED) }
        if n % 2 == 0 {
            let chosen = d.row as usize == v.drums.row;
            let at = pos2(r.center().x + PAIRS.2, r.max.y + 13.0);
            if chosen { p.fill(Rect::from_center_size(at, vec2(112.0, 17.0)), 3.0, PRINT) }
            text(p, at, &d.name.to_uppercase(), 10.0, if chosen { SILVER.print } else { PRINT });
        }
    }
    for (part, dir) in [(Part::Back, -1.0), (Part::On, 1.0)] {
        let Some(r) = place(part) else { continue };
        p.fill(r.shrink(3.0), 3.0, if state(part).0 { mix(SILVER.box_, Color32::WHITE, 0.25) } else { SILVER.box_ });
        let c = r.center();
        let tri = [c + vec2(4.0 * dir, 0.0), c + vec2(-3.5 * dir, -6.0), c + vec2(-3.5 * dir, 6.0)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, SILVER.print, Stroke::NONE));
    }
}

/// The sixteen buttons with the chosen drum's strokes in their lamps, over the line that says whose they are.
pub fn front(p: &Pen, m: &Machine, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let (len, plays) = (m.len(ps), sh.step.load(Relaxed) as usize);
    for i in 0..STEPS {
        let part = Part::Step(i as u8);
        let Some(r) = place(part) else { continue };
        let (hot, down) = (v.hover == Some(Hit::Machines(part)), v.drag.as_ref().is_some_and(|d| d.hit == Hit::Machines(part)));
        let at = pos2(r.center().x, LAMPS_Y);
        if i == plays { p.p.circle_stroke(p.at(at), 9.0 * p.s, Stroke::new(2.0 * p.s, PRINT)); }
        lamp(p, at, m.has(ps, v.drums.row, i));
        // every other four are darker, and what lies beyond the last step fainter
        let c = if i / 4 % 2 == 0 { KEY } else { mix(KEY, Color32::BLACK, 0.30) };
        let face = cap(p, r, if i < len { c } else { mix(c, PRINT, 0.5) }, hot, down);
        text(p, pos2(face.center().x, face.max.y - 11.0), &(i + 1).to_string(), 11.0, PRINT.gamma_multiply(if i < len { 1.0 } else { 0.5 }));
    }
    let mut whose = format!("{} IN {}", m.rows[v.drums.row], m.part_names[m.part(ps)]);
    if sh.light.load(Relaxed) { whose += &format!("   {} PLAYS", m.part_names[(sh.readings()[0] as usize).min(2)]) }
    p.bold(pos2(STEP_X.0 - 22.0, 674.0), Align2::LEFT_CENTER, &whose.to_uppercase(), 10.0, PRINT);
    let open = l.size.y > CASE;
    if let Some(r) = place(Part::Drawer) { frame_button(p, r, if open { "CLOSE PATTERN" } else { "OPEN PATTERN" }, &SILVER, v.hover == Some(Hit::Machines(Part::Drawer))) }
}
