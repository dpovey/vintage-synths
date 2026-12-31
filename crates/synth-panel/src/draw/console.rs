//! The console look: a leathered black case between wooden ends, a blue-grey plate with a row of boxed sections joined by
//! orange signal lines, sliders with wide caps, silver levers and knobs, a block of playing controls beside a four-octave
//! keyboard, and a rail of coloured push buttons in front of it.
use super::banded::{RED, button, end, lever, light};
use super::moulded::BEND;
use super::*;
use egui::Rangef;
use std::sync::atomic::Ordering::Relaxed;

const END: f32 = 42.0;
/// The plate, the title bars on it, and the row of labels under them.
const PLATE: Rangef = Rangef { min: 80.0, max: 300.0 };
const BAR: Rangef = Rangef { min: 101.0, max: 116.0 };
const LABEL: f32 = 144.0;
/// Top of the keys, and the block left of them.
const KEYS: f32 = 318.0;
const BLOCK: f32 = 268.0;
/// The rail with the buttons.
const RAIL: f32 = 534.0;

pub const TRAVEL: f32 = 66.0;
const CAP: Vec2 = vec2(19.0, 12.5);
const KNOB: f32 = 14.0;
/// Between the positions of a lever, and of a slide.
const THROW: f32 = 11.0;
const STEP: f32 = 11.0;
/// Of the rail: the buttons' size, which is also the room each has in a row.
const BUTTON: Vec2 = vec2(24.0, 14.0);
const BLUE: Color32 = Color32::from_rgb(0x3c, 0x86, 0xd2);
const WHITE: Color32 = Color32::from_rgb(0xee, 0xec, 0xe4);
const SMALL: f32 = 5.6;

pub(crate) fn frame(w: f32, _h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(END, PLATE.min), pos2(w - END, PLATE.max)),
        keys: Rect::from_min_max(pos2(BLOCK + 2.0, KEYS), pos2(w - END - 22.0, RAIL - 12.0)),
        range: (48, 96),
        black_h: 122.0,
        wheels: Vec::new(),
        bender: Some(Rect::from_min_max(pos2(96.0, 474.0), pos2(222.0, 508.0))),
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(676.0, 567.0), vec2(250.0, 28.0)),
        effects: Rect::from_min_size(pos2(1210.0, 569.0), vec2(86.0, 24.0)),
        list: Rect::from_min_max(pos2(END + 10.0, 10.0), pos2(w - END - 10.0, PLATE.max + 6.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Fader | Kind::Slider(..) => vec2(22.0, TRAVEL + 26.0),
        Kind::Switch(names) if names.len() < 4 => vec2(26.0, 44.0),
        Kind::Switch(names) => vec2(28.0, STEP * names.len() as f32 + 6.0),
        Kind::Rotary(_) => vec2(66.0, 66.0),
        Kind::Slide(_) => vec2(40.0, 18.0),
        Kind::Choice(names) => vec2(BUTTON.x * names.len() as f32, BUTTON.y + 8.0),
        Kind::Cap(_) => BUTTON + vec2(4.0, 8.0),
        _ => vec2(48.0, 48.0),
    }
}

fn button_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + BUTTON.x * (i as f32 - (n as f32 - 1.0) / 2.0)
}
/// Between the positions of a switch, from its middle.
fn position(i: f32, n: usize) -> f32 {
    (i - (n as f32 - 1.0) / 2.0) * if n < 4 { THROW } else { STEP }
}
/// A rotary switch's positions, left to right over the top.
fn rotary_dir(i: usize, n: usize) -> Vec2 {
    let a = (-90.0 + 40.0 * (i as f32 - (n as f32 - 1.0) / 2.0)).to_radians();
    vec2(a.cos(), a.sin())
}

pub(crate) fn pointed(c: &Placed, at: Pos2, dragging: bool) -> Option<f32> {
    let nearest = |n: usize, off: &dyn Fn(usize) -> f32| (0..n).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0);
    let share = |i: usize, n: usize| i as f32 / (n as f32 - 1.0);
    let m = c.rect.center();
    match c.kind {
        Kind::Switch(names) => {
            let n = names.len();
            Some(share(nearest(n, &|i| (at.y - m.y - position(i as f32, n)).abs()), n))
        }
        Kind::Slide(names) => {
            let n = names.len();
            Some(share(names[nearest(n, &|i| (at.x - m.x - position(i as f32, n)).abs())].1 as usize, n))
        }
        Kind::Choice(names) => {
            let n = names.len();
            Some(share(names[nearest(n, &|i| (at.x - button_x(c, i, n)).abs())].1 as usize, n))
        }
        // the knob itself is dragged; only its labels are pointed at
        Kind::Rotary(names) => {
            let (d, n) = (at - m, names.len());
            (!dragging && d.length() > KNOB + 2.0 && d.y < 8.0).then(|| share(nearest(n, &|i| -rotary_dir(i, n).dot(d.normalized())), n))
        }
        _ => None,
    }
}

/// Lines of print that end at this height.
pub(super) fn label(p: &Pen, x: f32, foot: f32, t: &str) {
    p.lines(pos2(x, foot - (t.split('\n').count() as f32 - 1.0) * (SMALL + 1.2) / 2.0), Align2::CENTER_CENTER, t, SMALL);
}

/// `sides`: how far the ladder reaches each way. `marks`: what is printed where, on the freer side or, for a plain slider, both
/// where nothing else is near.
pub(super) fn slider(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool, near: [f32; 2]) {
    let m = c.rect.center();
    let y = |v: f32| m.y + TRAVEL / 2.0 - v * TRAVEL;
    let (marks, only): (&[(f32, &str)], _) = match c.kind {
        Kind::Slider(_, marks) => (marks, Some(near[1] >= near[0])),
        _ => (&[(1.0, "10"), (0.5, "5"), (0.0, "0")], None),
    };
    for (right, gap) in [(false, near[0]), (true, near[1])] {
        let to = if right { 1.0 } else { -1.0 };
        let ends = gap > 27.0 && only.is_none_or(|o| o == right);
        let reach = if gap > 27.0 { 10.5 } else { gap / 2.0 };
        for i in 0..=10 {
            let yy = y(i as f32 / 10.0);
            let long = i % 5 == 0;
            p.line(pos2(m.x + to * 3.2, yy), pos2(m.x + to * reach, yy), if long { 1.3 } else { 0.7 }, p.ink().gamma_multiply(if long { 1.0 } else { 0.7 }));
        }
        for (at, text) in marks.iter().filter(|_| ends) {
            p.bold(pos2(m.x + to * (reach + 2.0), y(*at)), if right { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }, text, 5.2, p.ink());
        }
    }
    let slit = Rect::from_center_size(m, vec2(5.0, TRAVEL + 12.0));
    p.fill(slit.expand(0.8), 3.0, shine(34));
    p.fill(slit, 2.5, Color32::BLACK);
    if let Some(g) = ghost { p.line(pos2(m.x - 11.0, y(g)), pos2(m.x + 11.0, y(g)), 2.4, AMBER) }
    // the cap: a wide bar that narrows into its stem, with a white line across
    let r = Rect::from_center_size(pos2(m.x, y(v)), CAP);
    p.shadow(r.translate(vec2(0.0, 2.0)), 2.0, 5.0, 8.0, 220);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.fill(Rect::from_center_size(r.center() + vec2(0.0, 5.0), vec2(11.0, 10.0)), 2.0, g(0x08));
    p.fill(r, 2.0, g(0x07));
    p.grad(r.shrink(0.9), &[(0.0, g(0x58)), (0.16, g(0x2c)), (0.5, g(0x18)), (1.0, g(0x0b))]);
    let line = r.center().y - 1.2;
    p.line(pos2(r.min.x + 0.7, line), pos2(r.max.x - 0.7, line), 1.9, Color32::from_gray(0xf4));
}

/// A silver lever in an oval slot.
pub(super) fn toggle(p: &Pen, c: &Placed, names: &[&str], v: f32, ghost: bool, hot: bool) {
    let (m, n) = (c.rect.center(), names.len());
    let hole = Rect::from_center_size(m, vec2(11.0, 25.0));
    p.fill(hole.expand(0.9), 6.4, shine(34));
    p.fill(hole, 5.5, Color32::from_gray(0x05));
    if ghost { p.edge(hole.expand(2.0), 7.5, 1.4, AMBER) }
    lever(p, m, m + vec2(0.0, position((v * (n as f32 - 1.0)).round(), n)), hot);
    if n == 2 {
        p.lines(m - vec2(0.0, 20.0), Align2::CENTER_CENTER, names[0], 5.2);
        p.lines(m + vec2(0.0, 20.0 + 3.0 * names[1].matches('\n').count() as f32), Align2::CENTER_CENTER, names[1], 5.2);
    }
}

/// A black slide switch with its positions printed at the right.
pub(super) fn slide_switch(p: &Pen, c: &Placed, names: &[&str], v: f32, ghost: bool, hot: bool) {
    let (m, n) = (c.rect.center(), names.len());
    let slot = Rect::from_center_size(m, vec2(11.0, STEP * n as f32));
    p.fill(slot.expand(0.9), 1.6, shine(34));
    p.fill(slot, 1.0, Color32::from_gray(0x04));
    if ghost { p.edge(slot.expand(2.0), 2.0, 1.4, AMBER) }
    for (i, name) in names.iter().enumerate() {
        let y = m.y + position(i as f32, n);
        p.line(pos2(slot.max.x + 1.8, y), pos2(slot.max.x + 4.0, y), 0.8, p.ink());
        p.lines(pos2(slot.max.x + 5.6, y), Align2::LEFT_CENTER, name, 5.2);
    }
    thumb(p, Rect::from_center_size(m + vec2(0.0, position((v * (n as f32 - 1.0)).round(), n)), vec2(9.6, STEP + 3.0)), false, hot);
}
fn thumb(p: &Pen, r: Rect, lying: bool, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.fill(r, 1.0, g(0x10));
    p.grad(r.shrink(0.7), &[(0.0, g(0x62)), (0.14, g(0x38)), (0.8, g(0x22)), (1.0, g(0x12))]);
    for k in [-2.4, 0.0, 2.4] {
        let c = r.center();
        let (a, b) = if lying { (vec2(k, -3.0), vec2(k, 3.0)) } else { (vec2(-3.4, k), vec2(3.4, k)) };
        p.line(c + a, c + b, 1.0, g(0x82));
    }
}

fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// A turned silver top on a black fluted grip with a silver skirt.
fn silver(p: &Pen, c: Pos2, dir: Vec2, ghost: Option<Vec2>, hot: bool) {
    if let Some(g) = ghost { p.line(c + g * KNOB, c + g * (KNOB + 6.0), 2.4, AMBER) }
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * KNOB)), KNOB, 5.0, 9.0, 220);
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 14 } else { 0 }));
    p.disc(c, KNOB, g(0xe6), g(0x82));
    p.disc(c, KNOB - 2.6, g(0x30), g(0x06));
    for i in 0..30 {
        let t = std::f32::consts::TAU * i as f32 / 30.0;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * (KNOB - 4.8), c + d * (KNOB - 2.8), 0.8, shade(170));
    }
    let top = KNOB - 5.2;
    p.disc(c, top, g(0xf0), g(0xa0));
    // light catches turned metal in two opposite wedges
    for i in 0..60 {
        let t = std::f32::consts::TAU * i as f32 / 60.0;
        let lit = (2.0 * t + 1.2).cos();
        let col = if lit > 0.0 { shine((lit * 90.0) as u8) } else { shade((-lit * 56.0) as u8) };
        p.line(c + vec2(t.cos(), t.sin()), c + vec2(t.cos(), t.sin()) * (top - 0.6), 1.0, col);
    }
    p.line(c + dir * 2.0, c + dir * (KNOB - 2.8), 1.6, Color32::from_gray(0x10));
}
fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(m + d * (KNOB + 2.4), m + d * (KNOB + 5.6), 0.9, p.ink());
        if i % 5 == 0 {
            let mark = if c.kind == Kind::Tuning { ["-", "0", "+"][i / 5].into() } else { i.to_string() };
            p.bold(m + d * (KNOB + 9.6), Align2::CENTER_CENTER, &mark, 5.6, p.ink());
        }
    }
    silver(p, m, turn(v), ghost.map(turn), hot);
}
fn rotary(p: &Pen, c: &Placed, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let (m, n) = (c.rect.center(), names.len());
    let dir = |v: f32| rotary_dir((v * (n as f32 - 1.0)).round() as usize, n);
    for (i, name) in names.iter().enumerate() {
        let d = rotary_dir(i, n);
        p.line(m + d * (KNOB + 2.0), m + d * (KNOB + 5.0), 0.9, p.ink());
        p.lines(m + d * vec2(KNOB + 13.0, KNOB + 10.0), Align2::CENTER_CENTER, name, 5.6);
    }
    silver(p, m, dir(v), ghost.map(dir), hot);
}

/// A push button of the rail; a lamp above it says when it is in.
fn push(p: &Pen, c: Pos2, col: Color32, name: &str, on: bool, ghost: bool, hot: bool) {
    let r = Rect::from_center_size(c + vec2(0.0, if on { 1.4 } else { 0.0 }), BUTTON - vec2(1.4, 0.0));
    button(p, r, col, on, ghost, hot);
    light(p, c - vec2(0.0, 14.0), on, RED);
    label(p, c.x, c.y - 22.0, name);
}

fn key(p: &Pen, r: Rect, black: bool, down: bool) {
    let g = Color32::from_gray;
    if black {
        p.shadow(r.translate(vec2(2.0, 0.0)), 2.0, 3.0, 6.0, if down { 90 } else { 180 });
        p.fill(r, 2.0, g(0x06));
        let front = if down { 7.0 } else { 13.0 };
        let top = Rect::from_min_max(r.min + vec2(2.6, 0.0), r.max - vec2(2.6, front));
        p.grad(top, &[(0.0, g(0x12)), (0.75, g(0x2a)), (1.0, g(0x44))]);
        p.line(top.left_top(), top.left_bottom(), 0.9, g(0x5a));
        p.grad(Rect::from_min_max(top.left_bottom(), r.max - vec2(2.6, 1.6)), &[(0.0, g(0x8c)), (0.16, g(0x40)), (1.0, g(0x16))]);
    } else {
        let r = r.shrink2(vec2(0.7, 0.0));
        p.fill(r, 2.0, Color32::from_rgb(0x74, 0x6e, 0x5c));
        let cream = |x: u8| Color32::from_rgb(x, x - 6, x - 26);
        let (a, b) = if down { (0xc0, 0xd2) } else { (0xe4, 0xf2) };
        let face = Rect::from_min_max(r.min, r.max - vec2(0.7, if down { 1.0 } else { 5.0 }));
        p.grad(face, &[(0.0, cream(a - 60)), (0.05, cream(a)), (1.0, cream(b))]);
    }
}

/// Leather cloth: a dark ground with a fine grain, in one mesh, only in the parts of it that stay in sight.
fn leather(p: &Pen, r: Rect, seen: &[Rect]) {
    p.grad(r, &[(0.0, Color32::from_gray(0x20)), (0.4, Color32::from_gray(0x17)), (1.0, Color32::from_gray(0x13))]);
    let mut rnd = synth_noise(r.min.y as u32 + 23);
    let mut m = Mesh::default();
    for s in seen {
        for _ in 0..(s.area() / 34.0) as usize {
            let at = s.min + vec2(rnd() * (s.width() - 2.0), rnd() * (s.height() - 2.0));
            let c = if rnd() > 0.55 { shine(9) } else { shade(70) };
            m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0 + rnd(), 0.8 + 0.5 * rnd()))), c);
        }
    }
    p.p.add(Shape::mesh(m));
}
fn plate(p: &Pen, r: Rect, top: Color32, bottom: Color32) {
    p.shadow(r, 2.0, 2.0, 6.0, 180);
    p.fill(r, 2.0, mix(top, Color32::WHITE, 0.16));
    p.fill(Rect::from_min_max(r.min + vec2(0.0, 1.2), r.max), 2.0, mix(bottom, Color32::BLACK, 0.5));
    p.grad(r.shrink2(vec2(1.0, 1.4)), &[(0.0, top), (1.0, bottom)]);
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
            Kind::Fader | Kind::Slider(..) | Kind::Centred => slider(p, c, at, ghost, hot, near),
            Kind::Switch(names) if names.len() < 4 => {
                if names.len() == 3 {
                    // three in a row share their names, printed at both ends and joined by lines
                    for (i, name) in names.iter().enumerate() {
                        let y = m.y + position(i as f32, 3);
                        for (gap, to, a) in [(near[0], -1.0, Align2::RIGHT_CENTER), (near[1], 1.0, Align2::LEFT_CENTER)] {
                            let last = gap > 40.0;
                            let x = c.x + to * if last { 11.0 } else { gap / 2.0 };
                            p.line(pos2(c.x + to * 6.4, y), pos2(x, y), 0.8, p.ink());
                            if last { p.lines(pos2(x + to * 1.6, y), a, name, 5.0) }
                        }
                    }
                }
                toggle(p, c, names, at, ghost.is_some(), hot);
            }
            Kind::Switch(names) => slide_switch(p, c, names, at, ghost.is_some(), hot),
            Kind::Slide(names) => {
                let n = names.len();
                let slot = Rect::from_center_size(m, vec2(STEP * n as f32, 10.0));
                p.fill(slot.expand(0.9), 1.6, shine(34));
                p.fill(slot, 1.0, Color32::from_gray(0x04));
                if ghost.is_some() { p.edge(slot.expand(2.0), 2.0, 1.4, AMBER) }
                for (i, (name, step)) in names.iter().enumerate() {
                    let to = if i == 0 { -1.0 } else { 1.0 };
                    p.bold(pos2(m.x + to * (slot.width() / 2.0 + 3.0), m.y), if i == 0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, name, 5.2, p.ink());
                    if (at * (n as f32 - 1.0)).round() as u8 == *step {
                        thumb(p, Rect::from_center_size(m + vec2(position(i as f32, n), 0.0), vec2(STEP + 3.0, 8.6)), true, hot);
                    }
                }
            }
            Kind::Choice(names) => {
                let n = names.len();
                for (i, (name, step)) in names.iter().enumerate() {
                    let on = (at * (n as f32 - 1.0)).round() as u8 == *step;
                    push(p, pos2(button_x(c, i, n), m.y), if 2 * i < n { WHITE } else { BLUE }, name, on, ghost.is_some(), hot);
                }
            }
            Kind::Cap(col) => push(p, m, col, "", at > 0.5, ghost.is_some(), hot),
            Kind::Rotary(names) => rotary(p, c, names, at, ghost, hot),
            _ => knob(p, c, at, ghost, hot),
        }
        // on the plate all labels stand in one row; elsewhere knobs and levers have theirs below
        let below = !PLATE.contains(m.y) && m.y < RAIL;
        match c.kind {
            Kind::Slide(_) => label(p, c.x, m.y - 9.0, c.label),
            Kind::Cap(_) => label(p, c.x, m.y - 22.0, c.label),
            Kind::Tuning => label(p, c.x, m.y - KNOB - 19.0, c.label),
            _ if below => {
                let two = c.label.contains('\n') as u8 as f32;
                label(p, c.x, m.y + if matches!(c.kind, Kind::Switch(_)) { 21.0 } else { 30.0 } + 6.8 * two, c.label);
            }
            _ => label(p, c.x, LABEL, c.label),
        }
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let g = Color32::from_gray;
    let (top, bottom) = (def.style.top, def.style.bottom);

    let part = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
    leather(p, part(END, 0.0, w - END, h), &[part(END, 0.0, w - END, PLATE.min), part(END, PLATE.max, w - END, KEYS - 6.0), part(END, KEYS - 6.0, BLOCK - 4.0, RAIL)]);
    p.line(pos2(END, 1.0), pos2(w - END, 1.0), 1.6, shine(40));
    plate(p, Rect::from_x_y_ranges(Rangef::new(END + 6.0, w - END - 6.0), PLATE), top, bottom);
    for x in [END + 14.0, 440.0, 795.0, 1145.0, w - END - 14.0] {
        for y in [PLATE.min + 6.0, PLATE.max - 5.0] { p.screw(pos2(x, y), 0.4 + x) }
    }

    // the sections: a bar with the title, and a box
    for (r, title, col) in &l.sections {
        p.edge(*r, 2.0, 0.9, ink);
        if title.is_empty() { continue }
        let bar = Rect::from_x_y_ranges(r.x_range(), BAR);
        if *col == SIGNAL {
            p.fill(bar, 1.0, ink);
            let wide = p.p.layout_no_wrap((*title).into(), FontId::new(9.0 * p.s, moulded::lettering()), ink).size().x / p.s;
            p.fill(Rect::from_center_size(bar.center(), vec2(wide + 12.0, bar.height() - 2.4)), 1.0, SIGNAL);
            p.bold(bar.center(), Align2::CENTER_CENTER, title, 9.0, ink);
        } else {
            p.edge(bar, 1.5, 0.9, ink);
            p.bold(bar.center(), Align2::CENTER_CENTER, title, 9.0, ink);
        }
    }

    // the rail
    let rail = Rect::from_min_max(pos2(END, RAIL), pos2(w - END, h));
    p.grad(rail, &[(0.0, g(0x2e)), (0.03, g(0x12)), (1.0, g(0x18))]);
    p.line(pos2(END, h - 12.0), pos2(w - END, h - 12.0), 2.2, ink);

    // on the plate: brackets above the boxes, signal lines in them; long upright lines part the groups
    let line = |[x0, y0, x1, y1]: [f32; 4]| {
        let part = x0 == x1 && (y1 - y0).abs() > 100.0;
        let bracket = !part && (y0 < CONSOLE_TOP || y0 > RAIL);
        p.line(pos2(x0, y0), pos2(x1, y1), if part { 2.0 } else { 1.0 }, if bracket { ink } else { SIGNAL });
    };
    l.rules.iter().for_each(|r| line(*r));
    for (r, name) in &l.blocks {
        p.fill(*r, r.height() / 2.0, ink);
        p.bold(r.center(), Align2::CENTER_CENTER, name, 6.2, g(0x20));
    }
    for (x, y, text) in &l.prints {
        let heading = *y < BAR.min;
        p.bold(pos2(*x, *y), Align2::CENTER_CENTER, &text.to_uppercase(), if heading { 7.4 } else { SMALL }, if heading { SIGNAL } else { ink });
    }

    // the block left of the keys, and the keys in their well
    p.fill(Rect::from_min_max(pos2(BLOCK - 4.0, KEYS - 6.0), pos2(w - END - 18.0, RAIL - 6.0)), 0.0, g(0x06));
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_max(pos2(BLOCK - 4.0, KEYS - 6.0), pos2(w - END - 18.0, KEYS + 9.0)), &[(0.0, shade(220)), (1.0, shade(0))]);

    let d = l.display;
    let y = d.min.y - 12.0;
    p.bold(pos2(d.center().x, y), Align2::CENTER_CENTER, "PATCH", SMALL, ink);
    for s in [-1.0, 1.0] { p.path(pos2(d.center().x, y), &[(s * 14.0, 0.0), (s * 124.0, 0.0), (s * 124.0, 5.0)], 0.9) }
    display(p, l, ps, sh, v, preset, 0xc0);
    for (x, name, on, col) in [(1010.0, "GATE", sounding != 0, RED), (1060.0, "LEARN", sh.learning().is_some(), AMBER)] {
        light(p, pos2(x, d.center().y), on, col);
        p.bold(pos2(x, y), Align2::CENTER_CENTER, name, SMALL, ink);
    }

    controls(p, l, ps, sh, v);
    if let Some(at) = l.light { light(p, at, sh.light.load(Relaxed), RED) }
    if let Some(r) = l.bender {
        p.edge(Rect::from_min_max(pos2(56.0, r.min.y - 10.0), pos2(BLOCK - 10.0, r.max.y + 8.0)), 1.0, 3.4, p.ink());
        bender(p, r, sh.wheel(0), sh.wheel(1), v.hover == Some(Hit::Bender));
    }

    // the lettering face has one weight; printing it all round itself makes it as heavy as a nameplate
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.0;
        p.print(pos2(w - END - 170.0, 32.0) + vec2(a.cos(), a.sin()) * 1.6, &def.name.to_uppercase(), 34.0, ink);
    }
    p.print(pos2(w - END - 170.0, 62.0), &def.tagline.to_uppercase(), 9.0, ink);

    end(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(END, h)), false);
    end(p, Rect::from_min_max(pos2(w - END, 0.0), pos2(w, h)), true);
}

pub(super) fn bender(p: &Pen, r: Rect, pitch: f32, modulation: f32, hot: bool) {
    let c = r.center();
    let well = Rect::from_center_size(c - vec2(0.0, 3.0), vec2(108.0, 19.0));
    p.fill(well.expand(1.2), 2.0, shine(30));
    p.grad(well, &[(0.0, Color32::BLACK), (0.6, g3(0x16)), (1.0, g3(0x08))]);
    p.bold(pos2(c.x, r.max.y - 1.0), Align2::CENTER_CENTER, "BEND/MOD", SMALL, p.ink());
    let g = |x: u8| Color32::from_gray(x + if hot { 22 } else { 0 });
    let at = Rect::from_center_size(well.center() + vec2(pitch * BEND, 1.0 - 6.0 * modulation), vec2(18.0, 24.0));
    p.shadow(at, 5.0, 4.0, 7.0, 220);
    p.fill(at, 5.0, g(0x0a));
    p.grad(at.shrink2(vec2(2.2, 2.6)), &[(0.0, g(0x7c)), (0.2, g(0x38)), (0.7, g(0x1e)), (1.0, g(0x10))]);
}
fn g3(x: u8) -> Color32 {
    Color32::from_gray(x)
}
