//! The buttoned look: a pale plastic case. In its lower half a blue-black face with thin cream print, whose upper part leans back: six small knobs
//! there, below them two rows of square black buttons between their rhythms' names in three colours, the three coloured buttons that choose among
//! those, and large knobs over the buttons that start it. What the original lacks is on the case's plain lid above. A drawer has steps of one's own.
use super::*;
use crate::buttons::{Buttons, ROWS};
use crate::grid::{Part, STEPS};

const W: f32 = 1200.0;
const CASE: f32 = 720.0;
/// The face, and where its upper part ends.
const FACE: Rect = Rect::from_min_max(pos2(44.0, 292.0), pos2(1156.0, 692.0));
const BEND: f32 = 404.0;
/// The sixteen buttons: the middle of the first, from one to the next across and down, and their size.
const KEYS: (f32, f32) = (110.0, 506.0);
const KEY: Vec2 = vec2(59.4, 58.0);
const CAP: Vec2 = vec2(50.0, 48.0);
/// The names above and below them: the first line's middle, and from one to the next.
const NAMES: [f32; 2] = [428.0, 611.0];
const LINE: f32 = 21.0;
/// From one of the coloured buttons to the next.
const COLOURED: f32 = 50.0;
/// The lid's columns, and the lines its knobs stand on.
const COLUMNS: (f32, f32) = (150.0, 66.0);
const LID: [(f32, &str); 3] = [(114.0, "TUNE"), (172.0, "DECAY"), (230.0, "LEVEL")];
/// The drawer's steps and rows.
const STEPS_X: (f32, f32) = (243.0, 49.6);
const ROW_Y: f32 = 814.0;
const ROW_H: f32 = 17.0;

const SHELL: [Color32; 3] = [Color32::from_rgb(0xea, 0xe7, 0xdc), Color32::from_rgb(0xdd, 0xd9, 0xcc), Color32::from_rgb(0xb4, 0xb0, 0xa3)];
const SLATE: Color32 = Color32::from_rgb(0x23, 0x28, 0x35);
const PRINT: Color32 = Color32::from_rgb(0xe9, 0xdf, 0xb4);
const GREY: Color32 = Color32::from_rgb(0x5a, 0x59, 0x54);
const ORANGE: Color32 = Color32::from_rgb(0xf5, 0x7a, 0x22);
const CREAM: Color32 = Color32::from_rgb(0xf4, 0xee, 0xd2);
const GREEN: Color32 = Color32::from_rgb(0x4a, 0xb8, 0x3c);
const RED: Color32 = Color32::from_rgb(0xff, 0x30, 0x24);
/// The three lines of names and the buttons that choose among them.
const LINES: [Color32; 3] = [ORANGE, CREAM, GREEN];
/// The first line's print is lighter than its button, and so is the third's.
const INKS: [Color32; 3] = [Color32::from_rgb(0xff, 0xa0, 0x4e), CREAM, Color32::from_rgb(0x8a, 0xd8, 0x6a)];

/// Pale grey with a blue-black face, laid out for a panel of 1200 by 720. Every control has a place of its own. On the face: `Silver(false)` small
/// knobs, `Silver(true)` and `Dial` large ones, a `Set` as the sixteen buttons, a `Switch` of three as the coloured ones, a `Rocker` as an upright
/// slide switch, a `Pad` and a `Cap`. On the lid `Knob` and `Slide`, and in the drawer `Slide`, a `Value` and `Steps`. `Section::light` is the lamp
/// that beats while it runs; the engine's first reading is the bar that plays (the first, the second, the intro, the fill), its second is 1
/// while an intro or a fill is on or to come, its third a beat's steps.
pub(crate) const fn style(b: &'static Buttons) -> Style {
    Style { top: SHELL[0], bottom: SHELL[1], ink: GREY, look: Look::Buttoned(b) }
}

pub(crate) fn frame(w: f32) -> Frame {
    let nowhere = Rect::from_min_size(pos2(-100.0, -100.0), Vec2::ZERO);
    Frame {
        rows: Rect::from_min_max(pos2(FACE.min.x, 58.0), pos2(w - FACE.min.x, FACE.max.y)),
        keys: nowhere,
        range: (36, 36),
        black_h: 0.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(838.0, 18.0), vec2(290.0, 26.0)),
        effects: Rect::from_min_size(pos2(690.0, 19.0), vec2(90.0, 24.0)),
        list: Rect::from_min_max(pos2(16.0, 54.0), pos2(w - 16.0, FACE.max.y)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(large) => if large { Vec2::splat(76.0) } else { Vec2::splat(48.0) },
        Kind::Dial(_) => Vec2::splat(76.0),
        Kind::Set(_) => vec2(KEY.x * 8.0, KEY.y * 2.0),
        Kind::Switch(_) => vec2(46.0, 3.0 * COLOURED),
        Kind::Rocker(_) => vec2(40.0, 62.0),
        Kind::Pad(_) | Kind::Cap(_) => Vec2::splat(66.0),
        Kind::Slide(_) => vec2(100.0, 46.0),
        Kind::Value => vec2(48.0, 28.0),
        Kind::Steps => vec2(STEPS_X.1 * STEPS as f32, ROW_H),
        _ => vec2(40.0, 42.0),
    }
}

/// Where the mouse finds a button that is no parameter's.
pub fn place(part: Part) -> Rect {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_center_size(pos2(x, y), vec2(w, h));
    match part {
        Part::Clear => at(270.0, 760.0, 58.0, 26.0),
        Part::Drawer => at(620.0, 31.0, 90.0, 24.0),
        Part::Name(n) => at(COLUMNS.0 + COLUMNS.1 * (n as f32 - 1.0), 76.0, 62.0, 24.0),
        Part::Row(n) => at(152.0, ROW_Y + ROW_H * (n as f32 + 0.5), 116.0, ROW_H - 2.0),
        _ => Rect::NOTHING,
    }
}

/// Which way a pointer looks, clockwise from the lower left.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// Where the lever of a `Slide` of so many positions stands, from its middle.
fn stand(i: usize, n: usize) -> f32 {
    let wide = if n > 3 { 78.0 } else if n > 2 { 64.0 } else { 40.0 };
    ((i as f32 / (n as f32 - 1.0)) - 0.5) * wide
}

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    let top = steps? as f32;
    let share = |a: f32, from: f32, long: f32, n: usize| (((a - from) / long * n as f32) as usize).min(n - 1);
    match c.kind {
        Kind::Slide(names) => {
            let n = names.len();
            let x = at.x - c.rect.center().x;
            let i = (0..n).min_by(|a, b| (stand(*a, n) - x).abs().total_cmp(&(stand(*b, n) - x).abs()))?;
            Some(names[i].1 as f32 / top)
        }
        Kind::Switch(names) => Some(share(at.y, c.rect.min.y, c.rect.height(), names.len()) as f32 / top),
        Kind::Set(_) if !dragging => Some((share(at.x, c.rect.min.x, c.rect.width(), 8) + 8 * share(at.y, c.rect.min.y, c.rect.height(), 2)) as f32 / top),
        Kind::Steps if !dragging => Some(crate::grid::flipped(now, share(at.x, c.rect.min.x, c.rect.width(), STEPS))),
        _ => None,
    }
}

pub(super) fn text(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) -> f32 {
    p.bold(at, Align2::CENTER_CENTER, t, size, c)
}
/// Printed so small that it fits.
pub(super) fn fitted(p: &Pen, at: Pos2, t: &str, size: f32, wide: f32, c: Color32) {
    let is = p.p.layout_no_wrap(t.into(), FontId::new(size * p.s, moulded::lettering()), c).size().x / p.s;
    text(p, at, t, size.min(size * wide / is), c);
}
pub(super) fn lamp(p: &Pen, at: Pos2, on: bool, r: f32) {
    if on { for (k, a) in [(2.4, 0.12), (1.7, 0.25)] { p.p.circle_filled(p.at(at), r * k * p.s, RED.gamma_multiply(a)); } }
    p.disc(at, r + 1.0, Color32::from_gray(0x08), Color32::from_gray(0x50));
    let core = if on { RED } else { Color32::from_rgb(0x58, 0x12, 0x12) };
    p.disc(at, r, mix(core, Color32::WHITE, if on { 0.5 } else { 0.15 }), core);
}
/// A black knob with a cream line across its top.
fn knob(p: &Pen, m: Pos2, r: f32, v: Vec2, ghost: Option<Vec2>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 18 } else { 0 }));
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, r * 0.25, r * 0.5, 190);
    p.disc(m, r, g(0x3c), g(0x06));
    let n = (r * 1.5) as usize;
    for i in 0..n {
        let t = std::f32::consts::TAU * i as f32 / n as f32;
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (r * 0.80), m + d * (r * 0.98), 1.1, shade(170));
    }
    p.disc(m, r * 0.76, g(0x48), g(0x18));
    p.disc(m, r * 0.66, g(0x22), g(0x30));
    if let Some(d) = ghost { p.line(m + d * r, m + d * (r + 6.0), 2.4, AMBER) }
    p.line(m + v * (r * 0.12), m + v * (r * 0.94), (r * 0.12).max(1.7), CREAM);
}
fn ticks(p: &Pen, m: Pos2, r: f32, c: Color32) {
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(m + d * (r + 3.0), m + d * (r + 6.5), 1.0, c);
    }
}
/// A square button with a hollow in its top, in a black frame.
fn square(p: &Pen, r: Rect, c: Color32, down: bool, hot: bool) {
    let c = if hot { mix(c, Color32::WHITE, 0.16) } else { c };
    p.fill(r.expand(2.5), 2.0, Color32::from_gray(0x04));
    let r = if down { r.shrink(1.5).translate(vec2(0.0, 1.0)) } else { r };
    p.grad(r, &[(0.0, mix(c, Color32::WHITE, 0.30)), (0.10, mix(c, Color32::WHITE, 0.10)), (0.90, mix(c, Color32::BLACK, 0.16)), (1.0, mix(c, Color32::BLACK, 0.45))]);
    let top = r.shrink(5.0);
    p.grad(top, &[(0.0, mix(c, Color32::BLACK, if down { 0.32 } else { 0.18 })), (1.0, mix(c, Color32::WHITE, if down { 0.02 } else { 0.12 }))]);
}
/// A chromed lever in a slot, for the lid and the drawer.
pub(super) fn lever(p: &Pen, c: &Placed, now: usize, names: &[(&str, u8)], ink: Color32, hot: bool) {
    let (m, n) = (c.rect.center(), names.len());
    text(p, m - vec2(0.0, 22.0), &c.label.to_uppercase(), 8.2, ink);
    let half = stand(n - 1, n) + 8.0;
    let slot = Rect::from_center_size(m - vec2(0.0, 3.0), vec2(2.0 * half, 10.0));
    p.fill(slot.expand(1.0).translate(vec2(0.0, 0.8)), 5.0, shine(90));
    p.fill(slot, 5.0, Color32::from_gray(0x18));
    let cap = Rect::from_center_size(slot.center() + vec2(stand(now, n), 0.0), vec2(13.0, 15.0));
    p.shadow(cap, 2.0, 2.0, 4.0, 150);
    let g = |x: u8| Color32::from_gray(x + if hot { 24 } else { 0 });
    p.grad(cap, &[(0.0, g(0x78)), (0.15, g(0x46)), (0.9, g(0x2a)), (1.0, g(0x12))]);
    p.line(pos2(cap.center().x, cap.min.y + 2.0), pos2(cap.center().x, cap.max.y - 2.0), 1.6, CREAM);
    for (i, t) in names.iter().enumerate() {
        text(p, m + vec2(stand(i, n) * if n == 3 { 1.12 } else { 1.0 }, 13.5), &t.0.to_uppercase(), 7.4, if i == now { ink } else { ink.gamma_multiply(0.75) });
    }
}

/// The names over and under the buttons, between cream lines; the one that is chosen is lit.
fn names(p: &Pen, b: &Buttons, ps: &[P1], group: usize, variation: usize) {
    let plays = ps[b.plays].value() < 0.5;
    let (left, right) = (KEYS.0 - KEY.x / 2.0, KEYS.0 + 7.5 * KEY.x);
    for half in 0..2 {
        for line in 0..=3 {
            let y = NAMES[half] + LINE * (line as f32 - 0.5);
            p.line(pos2(left, y), pos2(right, y), 1.0, PRINT);
            for i in 0..=8 { let x = left + KEY.x * i as f32; p.line(pos2(x, y - 2.5), pos2(x, y + 2.5), 1.0, PRINT) }
        }
        for line in 0..3 {
            let y = NAMES[half] + LINE * line as f32;
            text(p, pos2(left - 14.0, y), ["A", "B", "C"][line], 9.0, INKS[line]);
            for i in 0..8 {
                let at = pos2(KEYS.0 + KEY.x * i as f32, y);
                let on = (8 * half + i, line) == (group, variation);
                if on { p.fill(Rect::from_center_size(at, vec2(KEY.x - 3.0, LINE - 4.0)), 2.0, if plays { INKS[line] } else { INKS[line].gamma_multiply(0.45) }) }
                let words: Vec<&str> = (b.names)(8 * half + i, line).split(' ').collect();
                let c = if on { SLATE } else { INKS[line] };
                // two lines if there are two words
                let middle = words.len().div_ceil(2);
                if words.len() < 2 { fitted(p, at, &words[0].to_uppercase(), 7.4, KEY.x - 6.0, c) } else {
                    fitted(p, at - vec2(0.0, 3.9), &words[..middle].join(" ").to_uppercase(), 6.8, KEY.x - 6.0, c);
                    fitted(p, at + vec2(0.0, 3.9), &words[middle..].join(" ").to_uppercase(), 6.8, KEY.x - 6.0, c);
                }
            }
        }
    }
}

fn controls(p: &Pen, b: &Buttons, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in l.controls.iter().filter(|c| c.rect.min.y < CASE || !matches!(c.kind, Kind::Steps)) {
        let _own = p.own(c);
        // the drawer is another plate
        if c.rect.min.y >= CASE && l.size.y <= CASE { continue }
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(Rect::from_center_size(m, c.rect.size().min(Vec2::splat(76.0))), 6.0, AMBER.gamma_multiply(0.6)) }
        let step = (at * q.steps().unwrap_or(1) as f32).round() as usize;
        let title = c.label.to_uppercase();
        match c.kind {
            Kind::Silver(false) => {
                ticks(p, m, 15.0, PRINT);
                for (x, t) in [(-14.0, "0"), (15.0, "MAX")] { text(p, m + vec2(x, 20.5), t, 6.0, PRINT); }
                knob(p, m, 15.0, turn(at), ghost.map(turn), hot);
                for (i, t) in title.split('\n').enumerate() { text(p, m + vec2(0.0, 30.0 + 8.0 * i as f32), t, 7.4, PRINT); }
            }
            Kind::Silver(true) | Kind::Dial(_) => {
                ticks(p, m, 26.0, PRINT);
                if let Kind::Dial(scale) = c.kind { for (x, t) in scale { text(p, m + turn(*x) * 39.0, t, 7.6, PRINT); } }
                knob(p, m, 25.0, turn(at), ghost.map(turn), hot);
            }
            Kind::Set(_) => for i in 0..16 {
                let r = Rect::from_center_size(pos2(KEYS.0 + KEY.x * (i % 8) as f32, KEYS.1 + KEY.y * (i / 8) as f32), CAP);
                square(p, r, Color32::from_rgb(0x1b, 0x1c, 0x21), i == step, false);
                if i == step { lamp(p, r.center(), ps[b.plays].value() < 0.5, 3.4) }
            },
            Kind::Switch(names) => for (i, t) in names.iter().enumerate() {
                let r = Rect::from_center_size(m + vec2(0.0, COLOURED * (i as f32 - 1.0)), Vec2::splat(42.0));
                let on = i == step;
                // lit from inside
                if on { p.fill(r.expand(7.0), 6.0, LINES[i].gamma_multiply(0.30)) }
                square(p, r, if on { mix(LINES[i], Color32::WHITE, 0.25) } else { mix(LINES[i], SLATE, 0.35) }, on, false);
                text(p, pos2(r.min.x - 14.0, r.center().y), t, 9.6, INKS[i]);
            },
            Kind::Rocker(r) => {
                text(p, m - vec2(0.0, 36.0), &r.ends[0].to_uppercase(), 7.6, PRINT);
                text(p, m + vec2(0.0, 36.0), &r.ends[1].to_uppercase(), 7.6, PRINT);
                let slot = Rect::from_center_size(m, vec2(20.0, 50.0));
                p.fill(slot, 9.0, Color32::from_gray(0x05));
                p.edge(slot, 9.0, 0.8, Color32::from_gray(0x4a));
                let knob = m + vec2(0.0, if (at > 0.5) == r.first_is_on { -13.0 } else { 13.0 });
                p.shadow(Rect::from_center_size(knob, Vec2::splat(16.0)), 8.0, 2.0, 5.0, 200);
                p.disc(knob, 8.5, Color32::from_gray(if hot { 0xb0 } else { 0x88 }), Color32::from_gray(0x28));
                p.disc(knob, 4.5, Color32::from_gray(0xe8), Color32::from_gray(0x90));
            }
            Kind::Pad(_) => {
                let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
                square(p, Rect::from_center_size(m, Vec2::splat(56.0)), Color32::from_rgb(0x1b, 0x1c, 0x21), down, hot);
                lamp(p, m, sh.readings()[1] > 0.5, 3.4);
            }
            Kind::Cap(_) => square(p, Rect::from_center_size(m, Vec2::splat(56.0)), CREAM, at > 0.5, hot),
            Kind::Slide(names) => {
                let now = names.iter().position(|x| x.1 as usize == step).unwrap_or(0);
                lever(p, c, now, names, if m.y > CASE { PRINT } else { GREY }, hot);
            }
            Kind::Value => {
                text(p, m - vec2(0.0, 24.0), &title, 8.2, PRINT);
                p.fill(c.rect.shrink(2.0), 3.0, Color32::from_gray(if hot { 0x20 } else { 0x08 }));
                p.edge(c.rect.shrink(2.0), 3.0, 1.0, GREY);
                text(p, m, &q.text(at), 14.0, ORANGE);
                if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 2.0), vec2(3.0, 6.0)), 0.0, AMBER) }
            }
            _ => {
                if !title.is_empty() { text(p, m - vec2(0.0, 22.0), &title, 8.2, GREY); }
                ticks(p, m, 11.5, GREY);
                knob(p, m, 11.5, turn(at), ghost.map(turn), hot);
            }
        }
    }
}

/// The face's cream lines and what is printed between them.
fn print(p: &Pen, def: &Panel) {
    let line = |pts: &[(f32, f32)]| for w in pts.windows(2) { p.line(pos2(w[0].0, w[0].1), pos2(w[1].0, w[1].1), 1.2, PRINT) };
    let bar = |x: [f32; 2], y: f32, t: &str| {
        for dy in [-6.0, 6.0] { p.line(pos2(x[0], y + dy), pos2(x[1], y + dy), 1.0, PRINT) }
        text(p, pos2((x[0] + x[1]) / 2.0, y), t, 7.8, PRINT);
    };
    // under the six knobs
    line(&[(74.0, 306.0), (74.0, 394.0), (610.0, 394.0), (610.0, 306.0)]);
    text(p, pos2(174.0, 387.0), "INSTRUMENTS VOLUME", 7.4, PRINT);
    p.p.text(p.at(pos2(884.0, 342.0)), Align2::CENTER_CENTER, def.name, FontId::new(31.0 * p.s, lettering()), CREAM);
    text(p, pos2(884.0, 371.0), &def.tagline.to_uppercase(), 9.4, PRINT);
    // around the swing, the tempo and the volume
    for (x, from, to) in [(664.0, 420.0, 680.0), (796.0, 420.0, 680.0), (962.0, 420.0, 680.0), (1126.0, 420.0, 680.0)] { line(&[(x, from), (x, to)]) }
    bar([664.0, 796.0], 670.0, "SWING BEAT");
    for (m, wide) in [(-24.0, 0.0f32), (24.0, 5.0)] {
        // two notes under a beam: evenly, and the first one longer
        let at = pos2(728.0 + m, 538.0);
        for x in [-4.0, 4.0 + wide * 0.4] {
            p.p.add(Shape::ellipse_filled(p.at(at + vec2(x - 1.4, 5.0)), vec2(2.4, 1.8) * p.s, PRINT));
            p.line(at + vec2(x + 0.7, 5.0), at + vec2(x + 0.7, -4.0), 1.0, PRINT);
        }
        p.line(at + vec2(-3.3, -4.0), at + vec2(4.7 + wide * 0.4, -4.0), 1.8, PRINT);
        if wide > 0.0 { p.p.circle_filled(p.at(at + vec2(0.4, 5.0)), 0.9 * p.s, PRINT); }
    }
    bar([796.0, 962.0], 554.0, "TEMPO");
    bar([962.0, 1126.0], 554.0, "VOLUME");
    bar([796.0, 962.0], 572.0, "INTRO/FILL IN");
    bar([962.0, 1126.0], 572.0, "START/STOP");
    for (x, t) in [(842.0, "SLOW"), (922.0, "FAST"), (1008.0, "MIN"), (1080.0, "MAX")] { text(p, pos2(x, 538.0), t, 7.6, PRINT); }
}

fn drawer(p: &Pen, b: &Buttons, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let r = Rect::from_min_max(pos2(0.0, CASE), l.size.to_pos2());
    p.grad(r, &[(0.0, mix(SLATE, Color32::BLACK, 0.35)), (1.0, SLATE)]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 9.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    let clear = place(Part::Clear);
    square(p, clear.shrink(2.0), if v.chosen.sure { RED } else { Color32::from_rgb(0x8a, 0x22, 0x1c) }, false, v.hover == Some(Hit::Grid(Part::Clear)));
    text(p, clear.center(), if v.chosen.sure { "SURE?" } else { "CLEAR" }, 8.0, CREAM);
    let own = ps[b.plays].value() > 0.5;
    let (len, plays) = (b.len(ps), sh.step.load(Relaxed) as usize);
    let part = b.part(ps);
    // the steps follow what is heard only while they are what is heard
    let runs = own && sh.light.load(Relaxed);
    let x = |i: usize| STEPS_X.0 + STEPS_X.1 * (i as f32 + 0.5);
    p.bold(pos2(94.0, ROW_Y - 13.0), Align2::LEFT_CENTER, &b.part_names[part].to_uppercase(), 11.0, INKS[part]);
    for i in 0..STEPS {
        if runs && i == plays { p.fill(Rect::from_center_size(pos2(x(i), ROW_Y - 12.0), vec2(22.0, 14.0)), 2.0, RED) }
        text(p, pos2(x(i), ROW_Y - 12.0), &(i + 1).to_string(), 9.0, if i < len { CREAM } else { Color32::from_gray(0x6c) });
    }
    for (row, c) in l.controls.iter().filter(|c| matches!(c.kind, Kind::Steps)).enumerate() {
        let _own = p.own(c);
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand2(vec2(2.0, 0.0)), 2.0, AMBER.gamma_multiply(0.7)) }
        let name = place(Part::Row(row as u8));
        p.bold(pos2(name.max.x - 6.0, name.center().y), Align2::RIGHT_CENTER, &row_name(b, ps, row), 8.8, if v.hover == Some(Hit::Grid(Part::Row(row as u8))) { Color32::WHITE } else { PRINT });
        let bits = b.row(ps, row).plain() as u32;
        for i in 0..STEPS {
            let cell = Rect::from_center_size(pos2(x(i), c.rect.center().y), vec2(STEPS_X.1 - 4.0, ROW_H - 3.0));
            let on = bits >> i & 1 == 1;
            let off = Color32::from_gray(if hot { 0x46 } else if i / 4 % 2 == 0 { 0x38 } else { 0x2a });
            let colour = if on { INKS[part] } else { off };
            p.fill(cell, 2.0, if i < len { colour } else { mix(colour, SLATE, 0.7) });
            if runs && i == plays { p.edge(cell, 2.0, 1.2, Color32::from_white_alpha(if on { 255 } else { 90 })) }
        }
    }
    for (i, t) in ["Click a cell to put", "a stroke in or take", "it out. A name plays", "its drum.", "", "PLAYS on the lid", "chooses between", "these steps and", "the rhythms."].iter().enumerate() {
        p.bold(pos2(1050.0, ROW_Y + 10.0 + 13.0 * i as f32), Align2::LEFT_CENTER, t, 9.0, PRINT);
    }
    if !own { p.bold(pos2(790.0, 762.0), Align2::LEFT_CENTER, "A RHYTHM PLAYS NOW, NOT THESE", 9.0, INKS[0]); }
}
fn row_name(b: &Buttons, ps: &[P1], row: usize) -> String {
    let name = b.rows[row].to_uppercase();
    if b.congas(ps) { name.replace("TOM", "CONGA") } else { name }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, b: &Buttons, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let case = Rect::from_min_max(pos2(0.0, 0.0), pos2(W, CASE));
    p.grad(case, &[(0.0, SHELL[0]), (0.4, SHELL[1]), (0.97, SHELL[1]), (1.0, SHELL[2])]);
    // the plastic's grain
    let mut rnd = synth_noise(79);
    let mut m = Mesh::default();
    for _ in 0..7000 {
        let at = pos2(rnd() * W, rnd() * CASE);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0, 1.0))), if rnd() > 0.5 { shine(20) } else { shade(9) });
    }
    p.p.add(Shape::mesh(m));
    for (x, a) in [(0.0, 60), (W - 5.0, 34)] { p.fill(Rect::from_min_size(pos2(x, 0.0), vec2(5.0, CASE)), 0.0, shade(a / 2)) }

    // the face lies a little deeper than the case
    p.fill(FACE.expand(9.0), 12.0, mix(SHELL[1], Color32::BLACK, 0.10));
    p.edge(FACE.expand(9.0), 12.0, 1.4, shine(150));
    p.fill(FACE.expand(3.0), 5.0, mix(SHELL[2], Color32::BLACK, 0.45));
    let (up, low) = (Rect::from_min_max(FACE.min, pos2(FACE.max.x, BEND)), Rect::from_min_max(pos2(FACE.min.x, BEND), FACE.max));
    p.grad(up, &[(0.0, mix(SLATE, Color32::BLACK, 0.45)), (0.12, mix(SLATE, Color32::BLACK, 0.12)), (1.0, mix(SLATE, Color32::WHITE, 0.10))]);
    p.grad(low, &[(0.0, mix(SLATE, Color32::WHITE, 0.03)), (1.0, mix(SLATE, Color32::BLACK, 0.18))]);
    p.line(pos2(FACE.min.x, BEND), pos2(FACE.max.x, BEND), 1.2, shine(38));

    // the lid
    text(p, pos2(96.0, 31.0), "NOT ON THE", 7.4, GREY);
    text(p, pos2(96.0, 41.0), "ORIGINAL", 7.4, GREY);
    p.line(pos2(134.0, 36.0), pos2(560.0, 36.0), 0.9, GREY);
    let sounding = sh.sounding();
    for row in 1..ROWS {
        let r = place(Part::Name(row as u8));
        let keys = b.keys[row - 1];
        let lit = sounding >> keys.0 & 1 == 1 || sounding >> keys.1 & 1 == 1;
        let hot = v.hover == Some(Hit::Grid(Part::Name(row as u8)));
        p.fill(r, 3.0, if lit { ORANGE } else if hot { Color32::WHITE } else { mix(SHELL[1], Color32::BLACK, 0.09) });
        let name = row_name(b, ps, row);
        let c = if lit { Color32::WHITE } else { Color32::from_gray(0x38) };
        let (first, second) = name.split_once(' ').unwrap_or((&name, ""));
        if second.is_empty() { text(p, r.center(), first, 7.6, c); } else {
            text(p, r.center() - vec2(0.0, 4.4), first, 7.6, c);
            text(p, r.center() + vec2(0.0, 4.4), second, 7.6, c);
        }
    }
    for (y, t) in LID { p.bold(pos2(108.0, y), Align2::RIGHT_CENTER, t, 8.2, GREY); }
    // the hi-hats are cut from the cymbal's tones
    let x = |i: f32| COLUMNS.0 + COLUMNS.1 * i;
    p.line(pos2(x(7.0) + 21.0, LID[0].0), pos2(x(9.0) + 14.0, LID[0].0), 0.9, GREY);
    for i in [8.0, 9.0] { p.p.circle_filled(p.at(pos2(x(i), LID[0].0)), 2.2 * p.s, GREY); }
    p.line(pos2(790.0, 74.0), pos2(790.0, 252.0), 0.9, GREY);

    print(p, def);
    names(p, b, ps, ps[b.rhythm].plain() as usize, ps[b.variation].plain() as usize);
    // on for the first half of every beat
    let steps = (sh.readings()[2].round() as usize).max(1);
    let beat = sh.light.load(Relaxed) && 2 * (sh.step.load(Relaxed) as usize % steps) < steps;
    lamp(p, l.light.unwrap_or_default(), beat, 4.0);
    if l.size.y > CASE { drawer(p, b, l, ps, sh, v) }
    controls(p, b, l, ps, sh, v);

    let asks = b.status(&v.chosen, ps);
    display(p, l, ps, sh, v, asks.as_deref().unwrap_or(preset), 0x4c);

    // the drawer's button, like the one for the effects
    let r = place(Part::Drawer);
    let open = l.size.y > CASE;
    let grey = |x: u8| Color32::from_gray(x + if v.hover == Some(Hit::Grid(Part::Drawer)) { 0x14 } else { 0 });
    p.fill(r.translate(vec2(0.0, 1.2)), 4.0, shade(120));
    p.grad(r.shrink2(vec2(2.0, 0.0)), &[(0.0, grey(if open { 0x20 } else { 0x44 })), (1.0, grey(if open { 0x30 } else { 0x1c }))]);
    p.edge(r, 4.0, 2.0, grey(0x12));
    p.text(r.center() + vec2(8.0, 0.0), Align2::CENTER_CENTER, "STEPS", 9.5, CREAM);
    let c = pos2(r.min.x + 16.0, r.center().y);
    let up = if open { -1.0 } else { 1.0 };
    let tri = [c + vec2(0.0, 3.0 * up), c + vec2(-4.5, -3.0 * up), c + vec2(4.5, -3.0 * up)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, CREAM, Stroke::NONE));
}
