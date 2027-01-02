//! The pinstripe look: a black textured case between wooden ends, blue lines across the panel that stop at black gaps between the
//! sections, black knobs with a white pointer on their skirt, square black push buttons with a light in them, five octaves of keys,
//! and two levers in a well beside them.
use super::banded::{RED, light};
use super::*;
use egui::Rangef;

const END: f32 = 30.0;
/// The striped panel, and the keys.
const PLATE: Rangef = Rangef { min: 86.0, max: 402.0 };
const KEYS: f32 = 442.0;
/// The striped block left of the keys.
const BLOCK: f32 = 206.0;
const FOOT: f32 = 14.0;
/// Between the lines.
const LINE: f32 = 12.6;
pub(super) const BLUE: Color32 = Color32::from_rgb(0x3a, 0x5c, 0xc4);
pub(crate) const PLASTIC: Color32 = Color32::from_rgb(0x1b, 0x1c, 0x20);
pub(crate) const INK: Color32 = Color32::from_rgb(0xf0, 0xee, 0xe6);

const SKIRT: f32 = 17.0;
const GRIP: f32 = 10.0;
/// Between the buttons of a `Choice` side by side, beside the keys, and on top of each other.
const ACROSS: f32 = 34.0;
const CLOSE: f32 = 27.0;
const DOWN: f32 = 51.0;
const TITLE: f32 = 8.2;
const SMALL: f32 = 5.6;

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(END, PLATE.min), pos2(w - END, PLATE.max)),
        keys: Rect::from_min_max(pos2(BLOCK + 3.0, KEYS), pos2(w - END - 3.0, h - FOOT)),
        range: (36, 96),
        black_h: 108.0,
        // the left lever is the modulation, as on the original
        wheels: [131.0, 105.0].map(|x| Rect::from_center_size(pos2(x, 526.0), vec2(16.0, 58.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(752.0, 298.0), vec2(290.0, 28.0)),
        effects: Rect::from_min_size(pos2(1212.0, 300.0), vec2(86.0, 24.0)),
        list: Rect::from_min_max(pos2(END + 10.0, 8.0), pos2(w - END - 10.0, 264.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Button => vec2(25.0, 30.0),
        Kind::Choice(names) if names.len() == 3 => vec2(30.0, 3.0 * DOWN),
        Kind::Choice(_) => vec2(62.0, 30.0),
        Kind::Value => vec2(48.0, 18.0),
        _ => vec2(44.0, 44.0),
    }
}

/// Where the buttons of a `Choice` are.
fn spot(c: &Placed, i: usize, n: usize) -> Pos2 {
    let k = i as f32 - (n as f32 - 1.0) / 2.0;
    let m = c.rect.center();
    if n == 3 { m + vec2(0.0, DOWN * k) } else { m + vec2(if m.y > KEYS { CLOSE } else { ACROSS } * k, 0.0) }
}

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2) -> Option<f32> {
    let Kind::Choice(names) = c.kind else { return None };
    let n = names.len();
    let top = steps? as f32;
    let i = (0..n).min_by(|a, b| (spot(c, *a, n) - at).length().total_cmp(&(spot(c, *b, n) - at).length()))?;
    let step = names[i].1 as f32;
    // the one that is on goes out only if that means something
    let out = (now * top).round() == step && names.iter().all(|x| x.1 != 0);
    Some(if out { 0.0 } else { step / top })
}

fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
pub(super) fn knob(p: &Pen, m: Pos2, v: f32, ghost: Option<f32>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * SKIRT)), SKIRT, 4.0, 9.0, 220);
    p.disc(m, SKIRT, g(0x66), g(0x2c));
    p.disc(m, SKIRT - 1.6, g(0x4a), g(0x34));
    if let Some(at) = ghost { p.line(m + turn(at) * GRIP, m + turn(at) * (SKIRT + 4.0), 2.4, AMBER) }
    // the fluted grip and its flat top
    p.disc(m + vec2(0.0, 1.5), GRIP + 1.5, shade(120), shade(120));
    p.disc(m, GRIP, g(0x34), g(0x04));
    for i in 0..18 {
        let t = std::f32::consts::TAU * i as f32 / 18.0;
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (GRIP - 2.6), m + d * GRIP, 1.2, shade(200));
    }
    p.disc(m, GRIP - 2.8, g(0x4c), g(0x26));
    // the pointer: a white triangle on the skirt, its tip outwards
    let d = turn(v);
    let side = vec2(-d.y, d.x);
    let tri = [d * (SKIRT - 0.6), d * (GRIP + 1.0) + side * 3.0, d * (GRIP + 1.0) - side * 3.0].map(|q| p.at(m + q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, Color32::from_gray(0xf4), Stroke::NONE));
}

/// A square cap whose upper part leans back, with the light in it.
fn button(p: &Pen, m: Pos2, on: bool, ghost: bool, hot: bool) {
    let size = if m.y > KEYS { vec2(16.0, 23.0) } else { vec2(24.0, 24.0) };
    let r = Rect::from_center_size(m, size);
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.shadow(r, 1.0, 3.0, 5.0, 200);
    p.fill(r.expand(1.0), 1.5, Color32::from_gray(0x03));
    let split = r.min.y + r.height() * if on { 0.46 } else { 0.42 };
    let (top, low) = if on { (0x1a, 0x2c) } else { (0x30, 0x22) };
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, split)), &[(0.0, g(top + 0x18)), (0.14, g(top)), (1.0, g(top - 6))]);
    p.grad(Rect::from_min_max(pos2(r.min.x, split), r.max), &[(0.0, g(low + 0x26)), (0.10, g(low)), (0.9, g(low - 0x0c)), (1.0, g(0x08))]);
    let at = pos2(m.x, r.min.y + 6.0);
    if on { for (r, a) in [(9.0, 0.10), (6.5, 0.20), (4.5, 0.35)] { p.p.circle_filled(p.at(at), r * p.s, RED.gamma_multiply(a)); } }
    p.disc(at, 2.9, Color32::from_gray(0x08), Color32::from_gray(0x50));
    let core = if on { RED } else { mix(RED, Color32::BLACK, 0.68) };
    p.disc(at, 2.2, mix(core, Color32::WHITE, if on { 0.55 } else { 0.12 }), core);
    if ghost { p.edge(r.expand(3.0), 2.0, 1.4, AMBER) }
}

/// Print on a piece of the panel without lines.
pub(super) fn caption(p: &Pen, at: Pos2, t: &str, size: f32) {
    let wide = p.print_width(t, size);
    p.fill(Rect::from_center_size(at, vec2(wide + 5.0, size + 3.4)), 0.0, PLASTIC);
    p.print(at, t, size, p.ink());
}
const NAMES: [&str; 2] = ["LOWER", "UPPER"];
/// A section's title, with the half it is for on a plate behind it, or below it if there is no `room`.
fn title(p: &Pen, at: Pos2, t: &str, half: usize, room: f32) {
    let (wide, tag) = (p.print_width(t, TITLE), p.print_width(NAMES[half], SMALL) + 7.0);
    let below = wide + 5.0 + tag > room - 12.0;
    let all = if below { wide } else { wide + 5.0 + tag };
    p.fill(Rect::from_center_size(at, vec2(all + 5.0, TITLE + 3.4)), 0.0, PLASTIC);
    p.print(at + vec2(0.5 * (wide - all), 0.0), t, TITLE, HALVES[half]);
    let plate = Rect::from_center_size(at + if below { vec2(0.0, 13.0) } else { vec2(0.5 * (all - tag), 0.0) }, vec2(tag, SMALL + 4.4));
    p.fill(plate, 1.5, HALVES[half]);
    p.print(plate.center(), NAMES[half], SMALL, Color32::BLACK);
}

/// Where the upper half begins on these keys, which may all be on one side of it.
fn divide(keys: &[(u8, Rect, bool)], split: f32) -> f32 {
    keys.iter().filter(|k| k.0 as f32 >= split).map(|k| k.1.min.x).min_by(f32::total_cmp).unwrap_or_else(|| keys.iter().fold(f32::MIN, |x, k| x.max(k.1.max.x)))
}
/// Bars over the keys that each half plays, the one that the panel shows brighter.
pub(super) fn bars(p: &Pen, l: &Layout, mode: usize, split: f32, edit: usize, high: Rangef) {
    let across = l.keys.iter().fold(Rect::NOTHING, |r, k| r.union(k.1));
    let at = divide(&l.keys, split);
    let (top, foot) = (high.min, high.max);
    for half in 0..2 {
        let r = match (mode, half) {
            (1, 0) => Rect::from_min_max(pos2(across.min.x, top + 4.0), pos2(at - 1.5, foot - 4.0)),
            (1, _) => Rect::from_min_max(pos2(at + 1.5, top + 4.0), pos2(across.max.x, foot - 4.0)),
            (_, 0) => Rect::from_min_max(pos2(across.min.x, 0.5 * (top + foot) + 0.75), pos2(across.max.x, foot)),
            _ => Rect::from_min_max(pos2(across.min.x, top), pos2(across.max.x, 0.5 * (top + foot) - 0.75)),
        };
        if r.width() < 1.0 { continue }
        let on = half == edit;
        p.fill(r, 1.5, if on { HALVES[half] } else { mix(HALVES[half], Color32::BLACK, 0.62) });
        if r.width() > 40.0 { p.print(r.center(), NAMES[half], 7.0, if on { Color32::BLACK } else { INK }); }
    }
    if mode == 1 { p.line(pos2(at, top), pos2(at, foot + 18.0), 2.0, INK) }
}

/// Lines across a plate, cut by gaps: x, and from where to where.
fn stripes(p: &Pen, r: Rect, gaps: &[[f32; 3]]) {
    p.fill(r, 0.0, PLASTIC);
    let n = (r.height() / LINE) as usize;
    let first = r.center().y - LINE * (n as f32 - 1.0) / 2.0;
    for i in 0..n {
        let y = first + LINE * i as f32;
        let mut cuts: Vec<f32> = gaps.iter().filter(|g| (g[1]..=g[2]).contains(&y)).map(|g| g[0]).collect();
        cuts.sort_by(f32::total_cmp);
        let mut from = r.min.x;
        for x in cuts.into_iter().chain([r.max.x + 3.5]) {
            p.line(pos2(from, y), pos2(x - 3.5, y), 1.15, BLUE);
            from = x + 3.5;
        }
    }
}

/// Textured black paint, in one mesh.
fn paint(p: &Pen, r: Rect, stops: &[(f32, Color32)]) {
    p.grad(r, stops);
    let mut rnd = synth_noise(r.min.y as u32 + 41);
    let mut m = Mesh::default();
    for _ in 0..(r.area() / 9.0) as usize {
        let at = r.min + vec2(rnd() * (r.width() - 2.0), rnd() * (r.height() - 2.0));
        let c = if rnd() > 0.5 { shine((2.0 + rnd() * 7.0) as u8) } else { shade(34) };
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.7 + 0.6 * rnd(), 0.6 + 0.5 * rnd()))), c);
    }
    p.p.add(Shape::mesh(m));
}

fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand(2.0), 4.0, AMBER.gamma_multiply(0.45)) }
        let m = c.rect.center();
        let beside_keys = m.y > KEYS;
        // buttons have their names above, those in front of the levers below
        let name = |b: Pos2, t: &str| caption(p, b + vec2(0.0, if beside_keys && b.y > 540.0 { 18.0 } else { -19.0 }), t, if beside_keys { 4.5 } else { SMALL });
        match c.kind {
            Kind::Button => {
                button(p, m, at > 0.5, ghost.is_some(), hot);
                name(m, c.label);
            }
            Kind::Choice(names) => {
                let step = (at * q.steps().unwrap_or(1) as f32).round() as u8;
                for (i, (t, s)) in names.iter().enumerate() {
                    let b = spot(c, i, names.len());
                    button(p, b, step == *s, ghost.is_some(), hot);
                    name(b, t);
                }
            }
            Kind::Value => {
                caption(p, m - vec2(0.0, 19.0), c.label, SMALL);
                p.fill(c.rect.expand(1.0), 2.5, Color32::from_gray(if hot { 0x60 } else { 0x3c }));
                p.fill(c.rect, 2.0, Color32::from_gray(0x06));
                p.print(m, &q.text(at), 8.5, AMBER);
                if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 1.5), vec2(2.0, 5.0)), 0.0, AMBER) }
            }
            k => {
                knob(p, m, at, ghost, hot);
                caption(p, m + vec2(0.0, if beside_keys { 24.0 } else { -28.0 }), c.label, SMALL);
                // only this one says when it is off its middle
                if matches!(k, Kind::Centred) { light(p, m - vec2(0.0, 39.0), (at - 0.5).abs() > 1e-3, RED) }
            }
        }
    }
}

/// A lever that stands out of its well, seen from above: it moves towards you and away. `v`: -1..1, up the screen.
fn paddle(p: &Pen, r: Rect, v: f32, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 20 } else { 0 });
    let y = r.center().y - 0.5 * v * (r.height() - 14.0);
    let foot = Rect::from_min_max(pos2(r.center().x - 4.0, r.center().y.min(y)), pos2(r.center().x + 4.0, r.center().y.max(y)));
    p.fill(foot, 1.0, g(0x14));
    let cap = Rect::from_center_size(pos2(r.center().x, y), vec2(21.0, 13.0));
    p.shadow(cap, 2.0, 5.0, 7.0, 230);
    p.grad(cap, &[(0.0, g(0x74)), (0.2, g(0x4a)), (0.75, g(0x2e)), (0.8, g(0x16)), (1.0, g(0x0c))]);
    for k in [-5.0, -2.5, 0.0, 2.5] { p.line(pos2(cap.min.x + 3.0, y + k), pos2(cap.max.x - 3.0, y + k), 0.8, shade(110)) }
}

fn key(p: &Pen, r: Rect, black: bool, down: bool) {
    if black { return super::key(p, r, true, down) }
    let r = r.shrink2(vec2(0.7, 0.0));
    p.fill(r, 2.0, Color32::from_rgb(0x7c, 0x76, 0x66));
    let cream = |x: u8| Color32::from_rgb(x, x - 5, x - 20);
    let (a, b) = if down { (0xc2, 0xd4) } else { (0xe6, 0xf4) };
    p.grad(Rect::from_min_max(r.min, r.max - vec2(0.7, if down { 1.0 } else { 6.0 })), &[(0.0, cream(a - 60)), (0.05, cream(a)), (1.0, cream(b))]);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, halves: &Halves, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    let across = |y0: f32, y1: f32| Rect::from_min_max(pos2(END, y0), pos2(w - END, y1));

    // the lid leans back into the light, the edge over the keys leans forward
    paint(p, across(0.0, PLATE.min), &[(0.0, g(0x20)), (0.2, g(0x2a)), (0.9, g(0x3c)), (1.0, g(0x24))]);
    for i in 0..3 { p.line(pos2(END, 8.0 + 5.0 * i as f32), pos2(w - END, 8.0 + 5.0 * i as f32), 1.0, BLUE) }
    let gaps: Vec<[f32; 3]> = l.rules.iter().filter(|r| r[0] == r[2]).map(|r| [r[0], r[1], r[3]]).collect();
    stripes(p, across(PLATE.min, PLATE.max), &gaps);
    p.grad(across(PLATE.min, PLATE.min + 3.0), &[(0.0, shade(160)), (1.0, shade(0))]);
    paint(p, across(PLATE.max, KEYS - 6.0), &[(0.0, g(0x1a)), (0.72, g(0x22)), (0.76, g(0x50)), (0.82, g(0x16)), (1.0, g(0x06))]);

    let step = |i: usize| (ps[i].value() * ps[i].steps().unwrap_or(1) as f32).round() as usize;
    let (mode, edit) = (step(halves.mode), step(halves.edit));
    // one patch, the lower one, is what it looks like when nobody has touched any of this
    let two = mode > 0 || edit > 0;
    for (r, name, accent) in &l.sections {
        let at = pos2(r.center().x, r.min.y + 14.0);
        match HALVES.iter().position(|c| c == accent).filter(|_| two) {
            _ if name.is_empty() => {}
            Some(half) => title(p, at, name, half, r.width()),
            None => caption(p, at, name, TITLE),
        }
    }
    if mode > 0 { bars(p, l, mode, ps[halves.split].plain(), edit, Rangef::new(406.0, 428.0)) }

    // the block with the levers, and the keys
    p.fill(across(KEYS - 6.0, h), 0.0, g(0x05));
    let block = Rect::from_min_max(pos2(END, KEYS - 6.0), pos2(BLOCK - 1.0, h - FOOT));
    stripes(p, block, &[]);
    p.grad(across(h - FOOT + 2.0, h), &[(0.0, g(0x3a)), (0.2, g(0x16)), (1.0, g(0x08))]);
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(across(KEYS - 6.0, KEYS + 9.0), &[(0.0, shade(220)), (1.0, shade(0))]);
    if let [pitch, modulation] = l.wheels[..] {
        let well = pitch.union(modulation).expand2(vec2(9.0, 5.0));
        p.fill(well.expand(3.0), 2.0, g(0x2e));
        p.grad(well, &[(0.0, Color32::BLACK), (1.0, g(0x12))]);
        paddle(p, pitch, sh.wheel(0), v.hover == Some(Hit::Wheel(0)));
        paddle(p, modulation, 2.0 * sh.wheel(1) - 1.0, v.hover == Some(Hit::Wheel(1)));
    }

    for (x, y, text) in &l.prints { caption(p, pos2(*x, *y), text, if *y > KEYS { 4.5 } else { SMALL }) }
    for [x0, y0, x1, y1] in l.rules.iter().filter(|r| r[0] != r[2]) { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 0.9, p.ink()) }
    controls(p, l, ps, sh, v);

    p.fill(l.display.expand2(vec2(30.0, 5.0)), 3.0, PLASTIC);
    display(p, l, ps, sh, v, preset, 0x30);
    p.fill(l.effects.expand(4.0), 3.0, PLASTIC);
    for (x, name, on, col) in [(1106.0, "GATE", sounding != 0, RED), (1162.0, "LEARN", sh.learning().is_some(), AMBER)] {
        light(p, pos2(x, l.display.center().y), on, col);
        caption(p, pos2(x, l.display.center().y - 18.0), name, SMALL);
    }

    // the nameplate: outlined letters on the lid
    let at = pos2(END + 196.0, 52.0);
    let name = def.name.to_uppercase();
    for (grow, col) in [(2.6, Color32::from_rgb(0xe8, 0xe2, 0xc8)), (1.3, g(0x30))] {
        for i in 0..16 {
            let a = std::f32::consts::TAU * i as f32 / 16.0;
            p.print(at + vec2(a.cos(), a.sin()) * grow, &name, 40.0, col);
        }
    }
    p.print(pos2(w - END - 190.0, 62.0), &def.tagline.to_uppercase(), 9.0, p.ink());

    for x in [0.0, w - END] { wood(p, Rect::from_min_size(pos2(x, 0.0), vec2(END, h))) }
    p.line(pos2(END, 0.0), pos2(END, h), 1.6, shade(170));
    p.line(pos2(w - END, 0.0), pos2(w - END, h), 1.6, shade(170));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_halves_meet_at_the_split_wherever_the_keys_stand() {
        // C, C#, D
        let keys = |first: u8| [(0.0, 10.0, false), (7.0, 13.0, true), (10.0, 20.0, false)].into_iter().zip(first..).map(|((a, b, black), n)| (n, Rect::from_min_max(pos2(a, 0.0), pos2(b, 9.0)), black)).collect::<Vec<_>>();
        for (split, at) in [(60.0, 0.0), (61.0, 7.0), (62.0, 10.0), (48.0, 0.0), (72.0, 20.0)] { assert_eq!(divide(&keys(60), split), at, "{split}") }
    }
}
