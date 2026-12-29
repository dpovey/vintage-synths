//! The cabinet look: a piece of furniture. A wooden lid and front between curved ends, a black strip with red push buttons and
//! red-capped sliders lying on their sides, and a four-octave keyboard between two black blocks.
use super::banded::{RED, light};
use super::*;

const END: f32 = 46.0;
/// How far the ends step in towards the back.
const STEP_IN: f32 = 22.0;
/// The foot of the lid, of the strip and of the keys.
const LID: f32 = 104.0;
const STRIP: f32 = 236.0;
const FRONT: f32 = 396.0;
/// Where the keys begin and stop.
const KEYS: egui::Rangef = egui::Rangef { min: 302.0, max: 1216.0 };

pub const TRAVEL: f32 = 74.0;
const CAP: Vec2 = vec2(13.0, 27.0);
const BUTTON: Vec2 = vec2(19.0, 22.0);
const KNOB: f32 = 10.0;
const SMALL: f32 = 7.0;
/// Labels under the controls of the strip.
const LABEL: f32 = 214.0;
const CAP_RED: Color32 = Color32::from_rgb(0xea, 0x32, 0x1c);

pub fn script() -> egui::FontFamily {
    egui::FontFamily::Name("script".into())
}
pub const FONT: &[u8] = include_bytes!("../../fonts/PetitFormalScript-Regular.ttf");

pub(crate) fn frame(w: f32, _h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(END, LID), pos2(w - END, STRIP)),
        keys: Rect::from_min_max(pos2(KEYS.min, STRIP + 3.0), pos2(KEYS.max, FRONT - 4.0)),
        range: (36, 84),
        black_h: 97.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(92.0, 286.0), vec2(164.0, 28.0)),
        effects: Rect::from_min_size(pos2(131.0, 344.0), vec2(86.0, 24.0)),
        list: Rect::from_min_max(pos2(END + 10.0, 8.0), pos2(w - END - 10.0, STRIP - 6.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Across => vec2(TRAVEL + 26.0, 36.0),
        Kind::Cap(_) => BUTTON + vec2(10.0, 12.0),
        Kind::Slide(names) => vec2(SLIDE * names.len() as f32 + 4.0, 20.0),
        _ => vec2(40.0, 40.0),
    }
}
/// Between the positions of a slide switch.
const SLIDE: f32 = 16.0;

pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Slide(names) = c.kind else { return None };
    let i = ((at.x - c.x) / SLIDE + names.len() as f32 / 2.0).clamp(0.0, names.len() as f32 - 1.0) as usize;
    Some(names[i].1 as f32 / (names.len() as f32 - 1.0))
}

/// One curved end, seen from above: it is broader where the keys are.
fn end(p: &Pen, w: f32, h: f32, right: bool) {
    let x = |x: f32| if right { w - x } else { x };
    let edge = |y: f32| {
        let t = ((y - LID - 10.0) / (STRIP - LID + 60.0)).clamp(0.0, 1.0);
        STEP_IN * (1.0 - t * t * (3.0 - 2.0 * t))
    };
    let (lit, dark) = (Color32::from_rgb(0x9a, 0x52, 0x26), Color32::from_rgb(0x54, 0x28, 0x11));
    let strip = |from: f32, to: f32, a: Color32, b: Color32| {
        let mut m = Mesh::default();
        const N: u32 = 60;
        for i in 0..=N {
            let y = h * i as f32 / N as f32;
            let (e, col) = (edge(y), mix(a, b, i as f32 / N as f32));
            for s in [from, to] { m.colored_vertex(p.at(pos2(x(e + (END - e) * s), y)), col) }
            if i > 0 {
                let k = 2 * i;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1);
            }
        }
        p.p.add(Shape::mesh(m));
    };
    strip(0.0, 1.0, lit, dark);
    let mut rnd = synth_noise(right as u32 + 41);
    for i in 0..22 {
        let at = (i as f32 + rnd()) / 22.0;
        let c = if rnd() > 0.3 { shade(14 + (rnd() * 44.0) as u8) } else { shine((rnd() * 16.0) as u8) };
        strip(at, at + 0.012 + 0.03 * rnd(), c, c);
    }
    // the rounded outer edge catches the light, the inner one is in shade
    strip(0.0, 0.07, shine(46), shine(26));
    strip(0.07, 0.16, shine(16), shine(10));
    strip(0.93, 1.0, shade(150), shade(150));
}

fn slot(c: &Placed) -> Rect {
    Rect::from_center_size(c.rect.center(), vec2(TRAVEL + 10.0, 2.6))
}
fn slider(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    let x = |v: f32| m.x + (v - 0.5) * TRAVEL;
    for i in 0..=10 {
        let tall = if i % 5 == 0 { 5.0 } else { 3.0 };
        p.line(pos2(x(i as f32 / 10.0), m.y + 17.0), pos2(x(i as f32 / 10.0), m.y + 17.0 + tall), 0.8, p.ink().gamma_multiply(0.7));
    }
    p.fill(slot(c).expand(0.8), 2.0, shine(30));
    p.fill(slot(c), 1.3, Color32::BLACK);
    if let Some(g) = ghost { p.line(pos2(x(g), m.y - 17.0), pos2(x(g), m.y + 16.0), 2.4, AMBER) }
    cap(p, Rect::from_center_size(pos2(x(v), m.y), CAP), 0.0, hot);
}
/// Red plastic standing out from the strip: a lit top edge and a face.
fn cap(p: &Pen, r: Rect, pushed: f32, hot: bool) {
    let c = |t: f32| {
        let k = mix(CAP_RED, Color32::WHITE, if hot { 0.14 } else { 0.0 });
        if t > 0.0 { mix(k, Color32::WHITE, t) } else { mix(k, Color32::BLACK, -t) }
    };
    p.shadow(r.translate(vec2(1.0, 0.0)), 1.0, 5.0 - 3.0 * pushed, 7.0, 210);
    p.fill(r, 1.5, c(-0.55));
    let top = r.min.y + 1.0 + 5.0 * (1.0 - 0.6 * pushed);
    p.grad(Rect::from_min_max(r.min + vec2(0.8, 0.8), pos2(r.max.x - 0.8, top)), &[(0.0, c(0.42)), (1.0, c(0.24))]);
    p.grad(Rect::from_min_max(pos2(r.min.x + 0.8, top), r.max - vec2(0.8, 1.0)), &[(0.0, c(0.04 - 0.2 * pushed)), (1.0, c(-0.24 - 0.16 * pushed))]);
}
/// Pushed in, it sits lower and its lamp is on. The original's buttons have none; this shows from afar which are in.
fn button(p: &Pen, m: Pos2, on: bool, ghost: bool, hot: bool) {
    let well = Rect::from_center_size(m, BUTTON + vec2(3.0, 3.0));
    p.fill(well.expand(0.8), 1.5, shine(24));
    p.fill(well, 1.0, Color32::BLACK);
    let pushed = on as u8 as f32;
    cap(p, Rect::from_center_size(m + vec2(0.0, 1.6 * pushed), BUTTON - vec2(pushed, pushed)), pushed, hot);
    light(p, m - vec2(0.0, 21.0), on, RED);
    if ghost { p.edge(well.expand(2.5), 2.0, 1.6, AMBER) }
}

fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    let dir = |v: f32| { let a = (120.0 + 300.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for (at, sign) in [(0.0, "-"), (0.5, ""), (1.0, "+")] {
        p.line(m + dir(at) * (KNOB + 2.0), m + dir(at) * (KNOB + 4.6), 0.9, p.ink());
        p.bold(m + dir(at) * (KNOB + 9.0), Align2::CENTER_CENTER, sign, 7.0, p.ink());
    }
    if let Some(g) = ghost { p.line(m + dir(g) * KNOB, m + dir(g) * (KNOB + 6.0), 2.2, AMBER) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 3.0, 6.0, 200);
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 20 } else { 0 }));
    p.disc(m, KNOB, g(0x74), g(0x1a));
    p.disc(m, KNOB - 2.4, g(0xd0), g(0x7a));
    p.line(m - dir(v) * (KNOB - 3.4), m + dir(v) * (KNOB - 2.8), 2.0, Color32::from_gray(0x18));
}

/// A plate with its corners cut out, a silver line round it and script lettering.
fn plate(p: &Pen, r: Rect, name: &str, size: f32) {
    let outline = |r: Rect, cut: f32| -> Vec<Pos2> {
        let mut pts = Vec::new();
        for (c, from) in [(r.left_top(), 90.0f32), (r.right_top(), 180.0), (r.right_bottom(), 270.0), (r.left_bottom(), 0.0)] {
            // each corner is a quarter circle bitten out of the plate
            for i in 0..=6 {
                let a = (from - 15.0 * i as f32).to_radians();
                pts.push(p.at(c + vec2(a.cos(), a.sin()) * cut));
            }
        }
        pts
    };
    for cut in [vec2(6.0, 1.0), vec2(1.0, 6.0)] { p.fill(r.shrink2(cut), 0.0, Color32::from_rgb(0x1c, 0x20, 0x2e)) }
    let silver = Color32::from_rgb(0xd4, 0xd2, 0xc8);
    p.p.add(Shape::closed_line(outline(r.shrink(1.0), 6.0), Stroke::new(1.6 * p.s, silver)));
    let font = FontId::new(size * p.s, script());
    let pixel = 1.0 / p.p.ctx().pixels_per_point();
    for dx in [0.0, pixel] {
        p.p.text(p.at(r.center()) + vec2(dx, 0.0), Align2::CENTER_CENTER, name, font.clone(), Color32::from_rgb(0xec, 0xea, 0xe2));
    }
}

fn key(p: &Pen, r: Rect, black: bool, down: bool) {
    let g = Color32::from_gray;
    if black {
        p.shadow(r.translate(vec2(2.0, 0.0)), 1.5, 3.0, 6.0, if down { 80 } else { 170 });
        p.fill(r, 1.5, g(0x05));
        // rounded across: a bright line along the middle, and the front falling away
        let front = if down { 6.0 } else { 12.0 };
        let top = Rect::from_min_max(r.min + vec2(2.2, 0.0), r.max - vec2(2.2, front));
        p.grad(top, &[(0.0, g(0x10)), (0.7, g(0x24)), (1.0, g(0x3c))]);
        p.fill(Rect::from_center_size(top.center() - vec2(2.0, 0.0), vec2(3.0, top.height())), 1.0, shine(9));
        p.grad(Rect::from_min_max(top.left_bottom(), r.max - vec2(2.2, 1.4)), &[(0.0, g(0x78)), (0.18, g(0x34)), (1.0, g(0x12))]);
    } else {
        let r = r.shrink2(vec2(0.6, 0.0));
        p.fill(r, 1.5, g(0x68));
        let white = |x: u8| Color32::from_rgb(x, x, x - 5);
        let (a, b) = if down { (0xc4, 0xd4) } else { (0xe6, 0xf6) };
        let face = Rect::from_min_max(r.min, r.max - vec2(0.5, if down { 1.0 } else { 5.0 }));
        p.grad(face, &[(0.0, white(a - 70)), (0.05, white(a)), (1.0, white(b))]);
    }
}

fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        let on_strip = m.y < STRIP;
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand2(vec2(0.0, 4.0)), 4.0, AMBER.gamma_multiply(0.45)) }
        match c.kind {
            Kind::Across => slider(p, c, at, ghost, hot),
            Kind::Cap(_) => button(p, m, at > 0.5, ghost.is_some(), hot),
            Kind::Slide(names) => {
                let n = names.len();
                let r = Rect::from_center_size(m, vec2(SLIDE * n as f32, 11.0));
                p.fill(r.expand(1.0), 1.6, shine(30));
                p.fill(r, 1.0, Color32::BLACK);
                if ghost.is_some() { p.edge(r.expand(2.4), 2.0, 1.6, AMBER) }
                for (i, (name, step)) in names.iter().enumerate() {
                    let x = r.min.x + SLIDE * (i as f32 + 0.5);
                    p.bold(pos2(x + if i == 0 { -4.0 } else { 4.0 }, m.y + 14.0), Align2::CENTER_CENTER, &name.to_uppercase(), 5.4, p.ink());
                    if (at * (n as f32 - 1.0)).round() as u8 == *step { cap(p, Rect::from_center_size(pos2(x, m.y), vec2(SLIDE - 2.0, 10.0)), 0.6, hot) }
                }
            }
            _ => knob(p, c, at, ghost, hot),
        }
        let y = if on_strip { LABEL } else { m.y + if matches!(c.kind, Kind::Slide(_)) { -14.0 } else { 24.0 } };
        p.lines(pos2(c.x, y), Align2::CENTER_CENTER, c.label, SMALL);
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    let part = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));

    // the lid, with the slot for a music stand, and its rounded front edge
    board(p, part(END, 0.0, w - END, LID));
    p.fill(part(END, 0.0, w - END, LID), 0.0, Color32::from_rgba_unmultiplied(0x4a, 0x30, 0x14, 0x70));
    let stand = part(330.0, 52.0, 1030.0, 55.0);
    p.fill(stand.translate(vec2(0.0, 1.0)), 1.5, shine(50));
    p.fill(stand, 1.5, Color32::from_rgb(0x12, 0x0a, 0x05));
    let lip = part(END, LID - 13.0, w - END, LID);
    p.line(lip.left_top(), lip.right_top(), 1.2, shine(60));
    p.grad(lip, &[(0.0, shine(26)), (0.3, shade(30)), (1.0, shade(120))]);

    // the strip and the two blocks beside the keys
    let strip = part(END, LID, w - END, STRIP);
    p.grad(strip, &[(0.0, g(0x04)), (0.16, def.style.top), (1.0, def.style.bottom)]);
    p.fill(part(END, STRIP, w - END, FRONT), 0.0, g(0x05));
    for (x0, x1) in [(END, KEYS.min - 5.0), (KEYS.max + 5.0, w - END)] {
        let r = part(x0, STRIP + 3.0, x1, FRONT - 3.0);
        p.grad(r, &[(0.0, g(0x2c)), (0.05, g(0x1c)), (0.92, g(0x23)), (0.94, g(0x48)), (1.0, g(0x10))]);
    }
    p.line(strip.left_bottom(), strip.right_bottom(), 2.0, Color32::BLACK);

    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(part(KEYS.min, STRIP + 1.0, KEYS.max, STRIP + 14.0), &[(0.0, shade(200)), (1.0, shade(0))]);

    // the front
    board(p, part(END, FRONT, w - END, h));
    p.fill(part(END, FRONT, w - END, h), 0.0, shade(70));
    p.grad(part(END, FRONT, w - END, FRONT + 9.0), &[(0.0, shade(190)), (1.0, shade(0))]);

    for [x0, y0, x1, y1] in &l.rules { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 0.9, p.ink().gamma_multiply(0.8)) }
    for (x, y, text) in &l.prints { p.bold(pos2(*x, *y), Align2::CENTER_CENTER, &text.to_uppercase(), SMALL, p.ink()); }
    controls(p, l, ps, sh, v);

    // the lamp of the original's power switch lights here while a key sounds
    let lamp = pos2(96.0, 164.0);
    p.disc(lamp, 10.0, g(0xe2), g(0x5a));
    p.disc(lamp, 7.6, g(0x20), g(0x08));
    let col = if sounding != 0 { Color32::from_rgb(0xff, 0x3a, 0x22) } else { Color32::from_rgb(0x6a, 0x10, 0x0c) };
    if sounding != 0 { p.p.circle_filled(p.at(lamp), 13.0 * p.s, col.gamma_multiply(0.22)); }
    p.disc(lamp, 6.4, mix(col, Color32::WHITE, 0.4), col);
    p.bold(pos2(lamp.x, LABEL), Align2::CENTER_CENTER, "KEYS", SMALL, p.ink());

    plate(p, Rect::from_center_size(pos2(228.0, 164.0), vec2(190.0, 46.0)), def.name, 21.0);
    plate(p, Rect::from_center_size(pos2(1240.0, 164.0), vec2(124.0, 46.0)), def.tagline, 12.5);

    let d = l.display;
    p.bold(pos2(d.center().x, d.min.y - 11.0), Align2::CENTER_CENTER, "PATCH", SMALL, p.ink());
    display(p, l, ps, sh, v, preset, 0x34);
    if sh.learning().is_some() { light(p, pos2(d.center().x + 60.0, d.min.y - 11.0), true, AMBER) }

    end(p, w, h, false);
    end(p, w, h, true);
}
