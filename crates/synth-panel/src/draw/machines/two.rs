//! The brown machine.
use super::*;

const INK: &Colours = &COLOURS[1];
const KEY: Color32 = Color32::from_rgb(0x26, 0x22, 0x26);
const CASE_COLOUR: Color32 = Color32::from_rgb(0x1f, 0x1a, 0x1f);
/// The drum buttons: the first one's middle, and from one to the next.
const DRUMS: (Pos2, Vec2) = (pos2(97.0, 502.0), vec2(61.0, 84.0));
/// The faders' travel in the mixer, and from one lamp to the next in SHUFFLE and in STEP LENGTH.
pub const VOLUME: f32 = 96.0;
pub const PAN: f32 = 44.0;
pub const LAMPS: [f32; 2] = [47.0, 62.8];

pub fn place(part: Part) -> Option<Rect> {
    let drum = |i: usize| Some(Rect::from_center_size(DRUMS.0 + DRUMS.1 * vec2((i % UPPER) as f32, (i / UPPER) as f32), vec2(48.0, 42.0)));
    match part {
        Part::Drum(n) if (n as usize) < PADS => drum(n as usize),
        Part::Perc => drum(PADS),
        Part::Back => Some(Rect::from_min_size(pos2(850.0, 91.0), vec2(30.0, 40.0))),
        Part::On => Some(Rect::from_min_size(pos2(1146.0, 91.0), vec2(30.0, 40.0))),
        _ => None,
    }
}

fn boxed(p: &Pen, x: f32, y: f32, w: f32, h: f32) {
    p.edge(Rect::from_min_size(pos2(x, y), vec2(w, h)), 6.0, 1.4, INK.print);
}
/// A title in a line across its box.
fn title(p: &Pen, x: f32, y: f32, w: f32, t: &str) {
    let half = text(p, pos2(x + w / 2.0, y), t, 12.0, INK.print) / 2.0 + 9.0;
    p.line(pos2(x + 9.0, y), pos2(x + w / 2.0 - half, y), 1.2, INK.print);
    p.line(pos2(x + w / 2.0 + half, y), pos2(x + w - 9.0, y), 1.2, INK.print);
}

pub fn case(p: &Pen, def: &Panel, l: &Layout) {
    let (left, right) = (42.0, W - 42.0);
    p.grad(Rect::from_min_max(pos2(left, 0.0), pos2(right, CASE)), &[(0.0, mix(CASE_COLOUR, Color32::WHITE, 0.05)), (1.0, CASE_COLOUR)]);
    // the plastic's grain
    let mut rnd = synth_noise(82);
    let mut m = Mesh::default();
    for _ in 0..5000 {
        let at = pos2(left + rnd() * (right - left), rnd() * CASE);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0, 1.0))), if rnd() > 0.5 { shine(5) } else { shade(26) });
    }
    p.p.add(Shape::mesh(m));
    for x in [0.0, right] {
        cheek(p, Rect::from_min_size(pos2(x, 0.0), vec2(left, CASE)), Color32::from_rgb(0xa9, 0x7a, 0x5e), 60);
        p.fill(Rect::from_min_size(pos2(if x == 0.0 { left - 2.0 } else { right }, 0.0), vec2(2.0, CASE)), 0.0, shade(130));
    }
    for y in [80.0, 142.0] {
        p.line(pos2(left + 21.0, y), pos2(right - 21.0, y), 2.0, Color32::from_rgb(0x3b, 0x35, 0x3b));
        p.line(pos2(left + 21.0, y + 1.5), pos2(right - 21.0, y + 1.5), 1.0, shade(160));
    }
    p.bold(pos2(68.0, 111.0), Align2::LEFT_CENTER, def.name, 42.0, INK.print);

    // extra outputs, rhythm, tempo, tuning, volume; the drums, play, and the mixer
    for (x, y, w, h) in [
        (64.6, 168.0, 72.8, 275.2), (142.0, 168.0, 414.4, 275.2), (560.0, 168.0, 72.8, 275.2), (636.9, 168.0, 459.6, 134.2), (1101.2, 168.0, 73.4, 134.2),
        (64.6, 448.7, 491.8, 187.8), (560.0, 448.7, 72.8, 187.8), (636.9, 307.0, 537.7, 329.5),
    ] { boxed(p, x, y, w, h) }
    text(p, pos2(101.0, 184.0), "EXTRA", 12.0, INK.print);
    title(p, 142.0, 184.0, 414.4, "RHYTHM");
    text(p, pos2(596.4, 184.0), "TEMPO", 12.0, INK.print);
    title(p, 636.9, 184.0, 459.6, "TUNING");
    text(p, pos2(1137.6, 184.0), "VOLUME", 12.0, INK.print);
    title(p, 640.0, 622.0, 531.0, "MIXER");
    for (t, y) in [("L", 327.0), ("R", 372.0)] { text(p, pos2(646.5, y), t, 9.0, INK.print); }
    p.line(pos2(596.4, 505.0), pos2(596.4, 526.0), 1.2, INK.print);
    window(p, l.display, None);
    p.edge(Rect::from_min_size(pos2(850.0, 91.0), vec2(326.0, 40.0)), 4.0, 1.4, INK.print);
    let strip = Rect::from_min_max(pos2(left, 644.0), pos2(right, CASE));
    p.grad(strip, &[(0.0, shade(120)), (0.08, INK.ground), (1.0, INK.ground)]);
}

fn knob(p: &Pen, m: Pos2, r: f32, at: f32, ghost: Option<f32>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    for i in 0..=10 { let d = turn(i as f32 / 10.0); p.line(m + d * (r + 3.0), m + d * (r + 5.5), 1.0, INK.print) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 3.0, 8.0, 200);
    p.disc(m, r, g(0x4a), g(0x06));
    for i in 0..(r * 2.0) as usize {
        let t = std::f32::consts::TAU * i as f32 / (r * 2.0).floor();
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (r * 0.80), m + d * (r * 0.98), 0.8, shade(150));
    }
    p.disc(m, r * 0.74, g(0x38), g(0x18));
    p.line(m + turn(at) * (r * 0.3), m + turn(at) * (r * 0.97), 2.3, Color32::from_rgb(0xf5, 0xec, 0xe6));
    if let Some(v) = ghost { p.line(m + turn(v) * r, m + turn(v) * (r + 6.0), 2.4, AMBER) }
}
/// A dark window with a number in it, and what it is below.
fn number(p: &Pen, x: f32, y: f32, w: f32, t: &str, name: &str) {
    let r = Rect::from_center_size(pos2(x, y), vec2(w, 32.0));
    window(p, r, Some(INK.print));
    digits(p, r, Align2::CENTER_CENTER, t, 21.0);
    text(p, pos2(x, y + 27.0), name, 8.8, INK.print);
}

pub fn control(p: &Pen, c: &Placed, q: &P1, at: f32, ghost: Option<f32>, hot: bool, sh: &Shared) {
    let m = c.rect.center();
    let push = Rect::from_center_size(m, vec2(46.0, 40.0));
    match c.kind {
        Kind::Slider(..) => {
            slider(p, m.x, (m.y - VOLUME / 2.0, m.y + VOLUME / 2.0), vec2(18.0, 16.0), at, ghost, hot);
        }
        Kind::Centred => {
            slider(p, m.x, (m.y - PAN / 2.0, m.y + PAN / 2.0), vec2(18.0, 12.0), 1.0 - at, ghost.map(|g| 1.0 - g), hot);
            // the channel's name, between its two faders
            let up = if c.label.contains('\n') { 45.0 } else { 50.0 };
            below(p, m + vec2(0.0, up), c.label, 8.6, INK.print);
        }
        Kind::Silver(volume) => {
            knob(p, m, if volume { 23.0 } else { 25.0 }, at, ghost, hot);
            if !volume { number(p, m.x, 306.0, 56.0, &short(q, at), "BPM") }
        }
        Kind::Tuning => {
            below(p, m - vec2(0.0, 26.0), "Others", 8.0, INK.print);
            trimmer(p, m, 11.0, at, ghost, hot);
            below(p, m + vec2(0.0, 20.0), c.label, 8.0, INK.print);
        }
        Kind::Choice(names) => {
            let on = (at * q.steps().unwrap_or(1) as f32).round() as u8;
            let each = c.rect.width() / names.len() as f32;
            for (i, (name, step)) in names.iter().enumerate() {
                let x = c.rect.min.x + each * (i as f32 + 0.5);
                text(p, pos2(x, m.y - 10.0), name, 11.5, INK.print);
                lamp(p, pos2(x, m.y + 8.0), *step == on);
            }
            let title = c.label.to_uppercase();
            if hot { p.edge(c.rect, 5.0, 1.0, INK.print.gamma_multiply(0.5)) }
            text(p, pos2(m.x, c.rect.max.y + 7.0), &title, 8.8, INK.print);
            if ghost.is_some() { p.edge(c.rect, 5.0, 1.6, AMBER) }
        }
        Kind::Cap(_) => {
            cap(p, Rect::from_center_size(m, vec2(52.0, 48.0)), KEY, hot, at > 0.5);
            below(p, m + vec2(0.0, 40.0), c.label, 10.0, INK.print);
            lamp(p, m - vec2(0.0, 58.0), sh.light.load(Relaxed));
        }
        Kind::Pad(_) => {
            let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
            cap(p, push, KEY, hot, down);
            below(p, m + vec2(0.0, 30.0), c.label, 8.8, INK.print);
        }
        Kind::Value => {
            valued(p, push, KEY, hot, &short(q, at), INK.print);
            below(p, m + vec2(0.0, 30.0), c.label, 8.8, INK.print);
            if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(push.min.x + push.width() * g, push.max.y - 1.0), vec2(3.0, 7.0)), 0.0, AMBER) }
        }
        _ => {
            knob(p, m, 17.0, at, ghost, hot);
            below(p, m + vec2(0.0, 36.0), c.label, 8.8, INK.print);
        }
    }
}

pub fn buttons(p: &Pen, m: &Machines, ps: &[P1], sh: &Shared, v: &View) {
    // the two windows beside START BY: where the pattern is
    let step = sh.step.load(Relaxed) as usize;
    let runs = sh.light.load(Relaxed);
    number(p, 183.0, 309.0, 62.0, &if runs && step < STEPS { format!("{:02}", step + 1) } else { "--".into() }, "STEP");
    let part = if runs { sh.readings()[0] as usize } else { m.part(ps) };
    number(p, 183.0, 378.0, 62.0, ["A", "B", "FI"][part.min(2)], "PATTERN");

    let sounding = sh.sounding();
    let state = |part: Part| (v.hover == Some(Hit::Machines(part)), v.drag.as_ref().is_some_and(|d| d.hit == Hit::Machines(part)));
    for n in 0..PADS {
        let part = Part::Drum(n as u8);
        let (Some(r), Some(d)) = (place(part), m.drum(1, n, &v.drums)) else { continue };
        let (hot, down) = state(part);
        cap(p, r, if sounding >> d.key & 1 == 1 { mix(KEY, INK.print, 0.45) } else { KEY }, hot, down);
        // printed below it, and above it what it plays with PERC
        let print = |d: &Drum, y: f32, on: bool| { text(p, pos2(r.center().x, y), &d.name.to_uppercase(), 8.6, if d.row as usize == v.drums.row && on { LAMP } else { INK.print.gamma_multiply(if on { 1.0 } else { 0.55 }) }); };
        print(&m.drums[1][n], r.max.y + 10.0, n >= UPPER || !v.drums.perc);
        if n < UPPER && let Some(d) = m.drums[1].get(PADS + n) { print(d, r.min.y - 9.0, v.drums.perc) }
    }
    if let Some(r) = place(Part::Perc) {
        let (hot, down) = state(Part::Perc);
        cap(p, r, KEY, hot, down || v.drums.perc);
        text(p, pos2(r.center().x, r.max.y + 10.0), "PERC", 8.6, INK.print);
        lamp(p, pos2(r.center().x, r.min.y - 9.0), v.drums.perc);
    }
    for (part, dir) in [(Part::Back, -1.0), (Part::On, 1.0)] {
        let Some(r) = place(part) else { continue };
        p.fill(r.shrink(3.0), 3.0, if state(part).0 { mix(KEY, Color32::WHITE, 0.25) } else { KEY });
        let c = r.center();
        let tri = [c + vec2(4.0 * dir, 0.0), c + vec2(-3.5 * dir, -6.0), c + vec2(-3.5 * dir, 6.0)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, INK.print, Stroke::NONE));
    }
}
