//! The spectrum look: a dark plate between brushed metal ends with one long row of sliders and switches under orange titles, a rail of push buttons that
//! go from red through yellow, white and green to blue, five octaves of keys, and a block with a bender beside them.
use super::banded::{RED, button, light};
use super::console::{bender, label, slide_switch, slider, toggle};
use super::pinstripe::bars;
use super::*;
use egui::Rangef;

const END: f32 = 20.0;
const PLATE: Rangef = Rangef { min: 70.0, max: 304.0 };
const BAR: Rangef = Rangef { min: 84.0, max: 98.0 };
const LABEL: f32 = 138.0;
const RAIL: Rangef = Rangef { min: 308.0, max: 390.0 };
const KEYS: f32 = 416.0;
/// The block left of the keys.
const BLOCK: f32 = 262.0;
const FOOT: f32 = 10.0;
/// Between the buttons of a `Choice`.
const APART: f32 = 30.0;
const BUTTON: Vec2 = vec2(26.0, 15.0);
const KNOB: f32 = 13.0;
const ORANGE: Color32 = Color32::from_rgb(0xee, 0x7a, 0x24);

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(END, PLATE.min), pos2(w - END, PLATE.max)),
        keys: Rect::from_min_max(pos2(BLOCK + 3.0, KEYS), pos2(w - END - 6.0, h - FOOT)),
        range: (36, 96),
        black_h: 142.0,
        wheels: Vec::new(),
        bender: Some(Rect::from_min_max(pos2(82.0, 604.0), pos2(208.0, 638.0))),
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(916.0, 350.0), vec2(236.0, 28.0)),
        effects: Rect::from_min_size(pos2(w - END - 92.0, 352.0), vec2(80.0, 24.0)),
        list: Rect::from_min_max(pos2(END + 10.0, 8.0), pos2(w - END - 10.0, PLATE.max)),
    }
}

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Switch(names) if names.len() > 2 => vec2(24.0, 11.0 * names.len() as f32 + 6.0),
        Kind::Switch(_) => vec2(24.0, 48.0),
        Kind::Rotary(_) => vec2(60.0, 60.0),
        Kind::Choice(names) => vec2(APART * names.len() as f32, BUTTON.y + 10.0),
        Kind::Cap(_) => BUTTON + vec2(2.0, 10.0),
        Kind::Value => vec2(48.0, 18.0),
        Kind::Knob | Kind::Tuning | Kind::Dial(_) => vec2(42.0, 42.0),
        _ => super::console::reach(k),
    }
}

fn button_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + APART * (i as f32 - (n as f32 - 1.0) / 2.0)
}
/// A rotary switch's positions, left to right over the top.
fn dir(i: usize, n: usize) -> Vec2 {
    let a = (-90.0 + 44.0 * (i as f32 - (n as f32 - 1.0) / 2.0)).to_radians();
    vec2(a.cos(), a.sin())
}

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    let nearest = |n: usize, off: &dyn Fn(usize) -> f32| (0..n).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0);
    let m = c.rect.center();
    match c.kind {
        Kind::Switch(names) => {
            let n = names.len();
            Some(nearest(n, &|i| (at.y - m.y - 11.0 * (i as f32 - (n as f32 - 1.0) / 2.0)).abs()) as f32 / (n as f32 - 1.0))
        }
        Kind::Choice(names) => {
            if dragging { return None }
            let top = steps? as f32;
            let step = names[nearest(names.len(), &|i| (at.x - button_x(c, i, names.len())).abs())].1 as f32;
            // the one that is on goes out only if that means something
            Some(if (now * top).round() == step && names.iter().all(|x| x.1 != 0) { 0.0 } else { step / top })
        }
        Kind::Rotary(names) => {
            let (d, n) = (at - m, names.len());
            (!dragging && d.length() > KNOB + 2.0 && d.y < 8.0).then(|| nearest(n, &|i| -dir(i, n).dot(d.normalized())) as f32 / (n as f32 - 1.0))
        }
        _ => None,
    }
}

fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// A black knob with a white line over its edge.
fn cap(p: &Pen, c: Pos2, to: Vec2, ghost: Option<Vec2>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    if let Some(d) = ghost { p.line(c + d * KNOB, c + d * (KNOB + 6.0), 2.4, AMBER) }
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * KNOB)), KNOB, 4.0, 8.0, 220);
    p.disc(c, KNOB, g(0x4a), g(0x08));
    for i in 0..24 {
        let t = std::f32::consts::TAU * i as f32 / 24.0;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * (KNOB - 2.4), c + d * (KNOB - 0.3), 1.0, shade(190));
    }
    p.disc(c, KNOB - 3.4, g(0x46), g(0x1e));
    p.line(c + to * 3.0, c + to * (KNOB - 0.4), 2.0, Color32::from_gray(0xf2));
}
fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    if let Kind::Dial(marks) = c.kind {
        for (at, text) in marks {
            let d = turn(*at);
            p.line(m + d * (KNOB + 2.2), m + d * (KNOB + 5.4), 0.9, p.ink());
            p.bold(m + d * (KNOB + 10.4), Align2::CENTER_CENTER, text, 5.4, p.ink());
        }
        return cap(p, m, turn(v), ghost.map(turn), hot);
    }
    let marks = match c.kind { Kind::Tuning => ["-", "0", "+"], _ => ["0", "5", "10"] };
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(m + d * (KNOB + 2.2), m + d * (KNOB + if i % 5 == 0 { 5.4 } else { 4.2 }), 0.9, p.ink());
        if i % 5 == 0 { p.bold(m + d * (KNOB + 9.4), Align2::CENTER_CENTER, marks[i / 5], 5.4, p.ink()); }
    }
    cap(p, m, turn(v), ghost.map(turn), hot);
}
fn rotary(p: &Pen, c: &Placed, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let (m, n) = (c.rect.center(), names.len());
    let to = |v: f32| dir((v * (n as f32 - 1.0)).round() as usize, n);
    for (i, name) in names.iter().enumerate() {
        let d = dir(i, n);
        p.line(m + d * (KNOB + 2.0), m + d * (KNOB + 5.0), 0.9, p.ink());
        p.lines(m + d * vec2(KNOB + 11.5, KNOB + 10.5), Align2::CENTER_CENTER, name, 5.4);
    }
    cap(p, m, to(v), ghost.map(to), hot);
}

fn push(p: &Pen, c: Pos2, col: Color32, name: &str, on: bool, ghost: bool, hot: bool) {
    let r = Rect::from_center_size(c + vec2(0.0, if on { 1.2 } else { 0.0 }), BUTTON);
    button(p, r, col, on, ghost, hot);
    light(p, c - vec2(0.0, 14.5), on, RED);
    label(p, c.x, c.y - 21.0, name);
}

/// Brushed metal, the grain along it.
fn metal(p: &Pen, r: Rect, light: u8, dark: u8) {
    let g = Color32::from_gray;
    p.grad(r, &[(0.0, g(light)), (0.35, g(dark + (light - dark) / 2)), (1.0, g(dark))]);
    let mut rnd = synth_noise(r.min.x as u32 + r.min.y as u32 + 5);
    let mut m = Mesh::default();
    for _ in 0..(r.area() / 30.0) as usize {
        let long = 20.0 + 60.0 * rnd();
        let at = r.min + vec2(rnd() * r.width(), rnd() * (r.height() - long).max(0.0));
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.6, long.min(r.height()))).intersect(r)), if rnd() > 0.5 { shine(3) } else { shade(7) });
    }
    p.p.add(Shape::mesh(m));
}

fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand2(vec2(0.0, 3.0)), 4.0, AMBER.gamma_multiply(0.45)) }
        let m = c.rect.center();
        // how far it is to the next control in the row
        let near = [-1.0, 1.0].map(|s: f32| {
            l.controls.iter().filter(|o| (o.rect.center().y - m.y).abs() < 30.0).map(|o| (o.x - c.x) * s).filter(|d| *d > 0.0).fold(60.0, f32::min)
        });
        match c.kind {
            // the numbers on one side only, where there is room
            Kind::Fader | Kind::Slider(..) => slider(p, c, at, ghost, hot, if near[0] > 27.0 { [near[0], near[1].min(26.0)] } else { near.map(|n| n.min(26.0)) }),
            Kind::Switch(names) if names.len() == 2 => toggle(p, c, names, at, ghost.is_some(), hot),
            Kind::Switch(names) => slide_switch(p, c, names, at, ghost.is_some(), hot),
            Kind::Choice(names) => {
                let step = (at * q.steps().unwrap_or(1) as f32).round() as u8;
                for (i, (name, s)) in names.iter().enumerate() { push(p, pos2(button_x(c, i, names.len()), m.y), c.accent, name, step == *s, ghost.is_some(), hot) }
            }
            Kind::Cap(col) => push(p, m, col, "", at > 0.5, ghost.is_some(), hot),
            Kind::Value => {
                p.fill(c.rect.expand(1.0), 2.5, Color32::from_gray(if hot { 0x68 } else { 0x44 }));
                p.fill(c.rect, 2.0, Color32::from_gray(0x06));
                p.print(m, &q.text(at), 7.6, AMBER);
                if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 1.5), vec2(2.0, 5.0)), 0.0, AMBER) }
            }
            Kind::Rotary(names) => rotary(p, c, names, at, ghost, hot),
            _ => knob(p, c, at, ghost, hot),
        }
        // on the plate all labels stand in one row
        let foot = match c.kind {
            _ if PLATE.contains(m.y) => LABEL,
            Kind::Cap(_) => m.y - 21.0,
            Kind::Value => m.y - 14.0,
            Kind::Fader | Kind::Slider(..) => m.y - 44.0,
            Kind::Switch(names) => m.y - 5.5 * names.len() as f32 - 7.0,
            _ => m.y - KNOB - 19.0,
        };
        label(p, c.x, foot, c.label);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, halves: &Halves, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let g = Color32::from_gray;
    let across = |y0: f32, y1: f32| Rect::from_min_max(pos2(END, y0), pos2(w - END, y1));

    // the lid, the plate and the rail
    metal(p, across(0.0, PLATE.min), 0x34, 0x22);
    p.line(pos2(END, 1.0), pos2(w - END, 1.0), 1.6, shine(60));
    p.grad(across(PLATE.min, PLATE.max), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.line(pos2(END, PLATE.min), pos2(w - END, PLATE.min), 2.4, ORANGE);
    p.grad(across(PLATE.max, RAIL.max), &[(0.0, g(0x0c)), (0.05, g(0x26)), (0.95, g(0x1c)), (1.0, g(0x0a))]);
    p.line(pos2(END, RAIL.min), pos2(w - END, RAIL.min), 1.0, shine(26));

    let step = |i: usize| (ps[i].value() * ps[i].steps().unwrap_or(1) as f32).round() as usize;
    let (mode, edit) = (step(halves.mode), step(halves.edit));
    // one patch, the lower one, is what it looks like when nobody has touched any of this
    let two = mode > 0 || edit > 0;
    for (r, title, accent) in &l.sections {
        if title.is_empty() || !PLATE.contains(r.center().y) { continue }
        let col = if two && HALVES.contains(accent) { *accent } else { ORANGE };
        let bar = Rect::from_x_y_ranges(r.x_range(), BAR);
        p.fill(bar, 1.0, col);
        p.bold(bar.center(), Align2::CENTER_CENTER, title, 8.2, g(0x10));
        p.edge(Rect::from_min_max(pos2(r.min.x, BAR.max), r.max), 0.0, 0.8, col.gamma_multiply(0.55));
    }
    if two {
        // whose sliders these are
        let r = Rect::from_center_size(pos2(w / 2.0, 48.0), vec2(170.0, 16.0));
        p.fill(r, 2.0, HALVES[edit.min(1)]);
        p.bold(r.center(), Align2::CENTER_CENTER, ["PANEL: LOWER", "PANEL: UPPER"][edit.min(1)], 8.2, g(0x10));
    }
    for [x0, y0, x1, y1] in &l.rules { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 0.9, if RAIL.contains(*y0) { shine(90) } else { ORANGE }) }
    for (x, y, text) in &l.prints { p.bold(pos2(*x, *y), Align2::CENTER_CENTER, &text.to_uppercase(), if RAIL.contains(*y) { 6.0 } else { 5.4 }, ink); }

    // the keys in their well, and the block beside them
    p.fill(across(RAIL.max, h), 0.0, g(0x07));
    metal(p, Rect::from_min_max(pos2(END, RAIL.max + 2.0), pos2(BLOCK - 4.0, h - FOOT + 4.0)), 0x30, 0x20);
    p.grad(across(h - FOOT + 4.0, h), &[(0.0, g(0x58)), (1.0, g(0x18))]);
    if mode > 0 { bars(p, l, mode, ps[halves.split].plain(), edit, Rangef::new(394.0, 412.0)) }
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { super::key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_max(pos2(BLOCK, KEYS - 2.0), pos2(w - END, KEYS + 9.0)), &[(0.0, shade(220)), (1.0, shade(0))]);

    display(p, l, ps, sh, v, preset, 0x30);
    let y = l.display.center().y;
    for (x, name, on, col) in [(1192.0, "GATE", sounding != 0, RED), (1226.0, "LEARN", sh.learning().is_some(), AMBER)] {
        light(p, pos2(x, y), on, col);
        label(p, x, y - 16.0, name);
    }
    controls(p, l, ps, sh, v);
    if let Some(at) = l.light { light(p, at, sh.light.load(std::sync::atomic::Ordering::Relaxed), RED) }
    if let Some(r) = l.bender { bender(p, r, sh.wheel(0), sh.wheel(1), v.hover == Some(Hit::Bender)) }

    let name = def.name.to_uppercase();
    p.print(pos2(END + 150.0, 38.0), &name, 30.0, g(0xee));
    p.print(pos2(w - END - 170.0, 40.0), &def.tagline.to_uppercase(), 9.0, ink);

    for (x, inner) in [(0.0, END), (w - END, w - END)] {
        metal(p, Rect::from_min_size(pos2(x, 0.0), vec2(END, h)), 0xb4, 0x7c);
        p.line(pos2(inner, 0.0), pos2(inner, h), 2.0, shade(190));
        for y in [26.0, h - 26.0] { p.screw(pos2(x + END / 2.0, y), 0.7 + x) }
    }
}
