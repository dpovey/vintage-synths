//! The gridded look: a black steel box. Twelve narrow columns of small knobs between grey lines, one for each instrument with its name on a cream
//! plate at the foot, the pattern's switches and a large tempo dial at their left, and below them sixteen buttons in four colours under a
//! chart of what a step counts. A drawer has the whole pattern.
use super::*;
use crate::grid::{Grid, Part, ROWS, STEPS};

const W: f32 = 1200.0;
/// Where the grey lines are that part the head, the columns and the buttons, and where the case ends.
const HEAD: f32 = 58.0;
const FOOT: f32 = 446.0;
const CASE: f32 = 692.0;
const LEFT: f32 = 40.0;
const RIGHT: f32 = 1162.0;
/// The columns: the left edge of the first, their width, and how far down their lines go.
const COLUMNS: (f32, f32) = (276.0, 73.8);
const PLATE_Y: f32 = 331.0;
const UPPER_Y: f32 = 259.0;
/// The knob that chooses an instrument.
const CHOOSER: Pos2 = pos2(214.0, 130.0);
/// The buttons: the middle of the first, from one to the next, and their size.
const STEPS_X: (f32, f32) = (293.0, 49.6);
const STEPS_Y: f32 = 592.0;
const STEP: Vec2 = vec2(38.0, 66.0);
/// The chart above them: its first bar's top, and from one to the next.
const CHART: (f32, f32) = (459.0, 21.6);
/// The drawer's rows.
const ROW_Y: f32 = 746.0;
const ROW_H: f32 = 18.0;

const GREY: Color32 = Color32::from_rgb(0x86, 0x8b, 0x8e);
const PLATE: Color32 = Color32::from_rgb(0x8d, 0x92, 0x95);
const PALE: Color32 = Color32::from_rgb(0xc9, 0xcb, 0xcc);
const CREAM: Color32 = Color32::from_rgb(0xf3, 0xef, 0xb6);
const ORANGE: Color32 = Color32::from_rgb(0xf4, 0x57, 0x26);
const BLACK: Color32 = Color32::from_rgb(0x15, 0x15, 0x19);
const RED: Color32 = Color32::from_rgb(0xff, 0x2c, 0x20);
/// The buttons, four of each.
const COLOURS: [Color32; 4] = [Color32::from_rgb(0xdc, 0x2c, 0x1a), Color32::from_rgb(0xf0, 0x74, 0x1c), Color32::from_rgb(0xe6, 0xd6, 0x22), Color32::from_rgb(0xec, 0xea, 0xdc)];

/// Black with grey, cream and orange print, laid out for a panel of 1200 by 692. Every control has a place of its own: `Knob`s with an orange
/// cap if their label is Level and a white one otherwise, a `Silver` for the tempo (`false`) and the volume (`true`), `Rotary`, `Switch`, `Slide`,
/// an upright `Rocker` between two cream plates, a `Cap` and a `Pad` as cream buttons, a `Value`, and in the drawer `Steps`. The buttons that
/// write are not parameters; what they do is in the `Grid`. `Section::light` is lit while the pattern runs; the engine's first
/// reading is the pattern that plays, from 0.
pub(crate) const fn style(g: &'static Grid) -> Style {
    Style { top: Color32::from_rgb(0x26, 0x26, 0x2c), bottom: Color32::from_rgb(0x1c, 0x1c, 0x21), ink: PALE, look: Look::Gridded(g) }
}

pub(crate) fn frame(w: f32) -> Frame {
    let nowhere = Rect::from_min_size(pos2(-100.0, -100.0), Vec2::ZERO);
    Frame {
        rows: Rect::from_min_max(pos2(LEFT, HEAD), pos2(w - LEFT, FOOT)),
        keys: nowhere,
        range: (36, 36),
        black_h: 0.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(842.0, 18.0), vec2(290.0, 26.0)),
        effects: Rect::from_min_size(pos2(590.0, 19.0), vec2(90.0, 24.0)),
        list: Rect::from_min_max(pos2(16.0, HEAD + 4.0), pos2(w - 16.0, FOOT - 2.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(volume) => Vec2::splat(if volume { 66.0 } else { 118.0 }),
        Kind::Rotary(_) => vec2(112.0, 92.0),
        Kind::Switch(_) => vec2(44.0, 78.0),
        Kind::Slide(_) => vec2(84.0, 46.0),
        Kind::Rocker(_) => vec2(68.0, 94.0),
        Kind::Cap(_) => vec2(94.0, 58.0),
        Kind::Pad(_) => vec2(56.0, 58.0),
        Kind::Value => vec2(48.0, 30.0),
        Kind::Steps => vec2(STEPS_X.1 * STEPS as f32, ROW_H),
        _ => vec2(66.0, 58.0),
    }
}

/// A switch between two sounds ends where its instrument's name begins, which is a button of its own.
pub(super) fn touches(c: &Placed, at: Pos2) -> bool {
    !matches!(c.kind, Kind::Rocker(_)) || at.y < PLATE_Y - 13.0
}

/// Where the mouse finds a button that writes.
pub fn place(part: Part) -> Rect {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_center_size(pos2(x, y), vec2(w, h));
    match part {
        Part::Clear => at(98.0, 212.0, 40.0, 26.0),
        Part::Drawer => at(500.0, 31.0, 90.0, 24.0),
        Part::Back => at(CHOOSER.x - 11.5, CHOOSER.y, 23.0, 46.0),
        Part::On => at(CHOOSER.x + 11.5, CHOOSER.y, 23.0, 46.0),
        Part::Step(n) => Rect::from_center_size(pos2(STEPS_X.0 + STEPS_X.1 * n as f32, STEPS_Y), STEP),
        Part::Label(n) => Rect::from_center_size(label(n as usize), vec2(25.0, 13.0)),
        Part::Name(n) => at(COLUMNS.0 + COLUMNS.1 * (n as f32 + 0.5), PLATE_Y, 67.0, 25.0),
        Part::Row(n) => at(210.0, ROW_Y + ROW_H * (n as f32 + 0.5), 104.0, ROW_H - 2.0),
    }
}

/// Which way the chooser points for a row: round from the lower left, as the original's.
fn towards(row: usize) -> Vec2 {
    let a = (108.0 + 324.0 * row as f32 / (ROWS as f32 - 1.0)).to_radians();
    vec2(a.cos(), a.sin())
}
/// The labels around it stand in two columns, with a pair above and a pair below.
fn label(row: usize) -> Pos2 {
    let (x, y) = [(-15.0, 53.0), (-38.0, 35.0), (-46.0, 17.0), (-46.0, -1.0), (-38.0, -19.0), (-15.0, -37.0)][if row < 6 { row } else { 11 - row }];
    CHOOSER + vec2(if row < 6 { x } else { -x }, y)
}
/// Which way a pointer looks, clockwise from the lower left.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The same for a switch of three, over the top, or of more, from the left round to the right.
fn stop(i: usize, n: usize) -> Vec2 {
    let (from, over) = if n <= 3 { (205.0, 130.0) } else { (170.0, 200.0) };
    let a = (from + over * i as f32 / (n as f32 - 1.0)).to_radians();
    vec2(a.cos(), a.sin())
}

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    let top = steps? as f32;
    let share = |a: f32, from: f32, long: f32, n: usize| (((a - from) / long * n as f32) as usize).min(n - 1);
    match c.kind {
        Kind::Slide(names) => Some(names[share(at.x, c.rect.min.x, c.rect.width(), names.len())].1 as f32 / top),
        Kind::Switch(names) => {
            let r = c.rect.shrink2(vec2(0.0, 6.0));
            Some(share(at.y, r.min.y, r.height(), names.len()) as f32 / top)
        }
        Kind::Rotary(names) if !dragging => {
            let d = at - c.rect.center();
            if d.length() < 24.0 { return None }
            let i = (0..names.len()).max_by(|a, b| stop(*a, names.len()).dot(d).total_cmp(&stop(*b, names.len()).dot(d)))?;
            (stop(i, names.len()).dot(d.normalized()) > 0.85).then_some(i as f32 / top)
        }
        Kind::Steps if !dragging => Some(crate::grid::flipped(now, share(at.x, c.rect.min.x, c.rect.width(), STEPS))),
        _ => None,
    }
}

fn text(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) -> f32 {
    p.bold(at, Align2::CENTER_CENTER, t, size, c)
}
/// Capitals large and the rest as small ones, centred.
fn caps(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) {
    let runs: Vec<(String, f32)> = t.chars().fold(Vec::new(), |mut runs: Vec<(String, f32)>, ch| {
        let s = if ch.is_uppercase() { size } else { size * 0.70 };
        match runs.last_mut() {
            Some(r) if r.1 == s => r.0.extend(ch.to_uppercase()),
            _ => runs.push((ch.to_uppercase().collect(), s)),
        }
        runs
    });
    let wide = |(t, s): &(String, f32)| p.p.layout_no_wrap(t.clone(), FontId::new(s * p.s, moulded::lettering()), c).size().x / p.s;
    let mut x = at.x - runs.iter().map(wide).sum::<f32>() / 2.0;
    for r in &runs {
        // on one base line
        p.bold(pos2(x, at.y + size * 0.48), Align2::LEFT_BOTTOM, &r.0, r.1, c);
        x += wide(r);
    }
}
fn plate(p: &Pen, r: Rect, hot: bool) {
    p.fill(r, 2.0, if hot { mix(CREAM, Color32::WHITE, 0.5) } else { CREAM });
}
/// A small lamp under red plastic.
fn lamp(p: &Pen, at: Pos2, on: bool) {
    if on { for (r, a) in [(10.0, 0.12), (7.5, 0.25)] { p.p.circle_filled(p.at(at), r * p.s, RED.gamma_multiply(a)); } }
    p.disc(at, 4.6, Color32::from_gray(0x0c), Color32::from_gray(0x60));
    let core = if on { RED } else { Color32::from_rgb(0x50, 0x10, 0x10) };
    p.disc(at, 3.6, mix(core, Color32::WHITE, if on { 0.55 } else { 0.18 }), core);
}
/// A black knob; `cap` is the colour of its top, if it has one, and `line` that of its pointer.
fn knob(p: &Pen, m: Pos2, r: f32, v: Vec2, ghost: Option<Vec2>, hot: bool, cap: Option<Color32>, line: Color32) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 16 } else { 0 }));
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, r * 0.25, r * 0.5, 200);
    p.disc(m, r, g(0x46), g(0x08));
    for i in 0..(r * 2.2) as usize {
        let t = std::f32::consts::TAU * i as f32 / (r * 2.2).floor();
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (r * 0.82), m + d * (r * 0.98), 0.8, shade(150));
    }
    p.disc(m, r * 0.78, g(0x3c), g(0x1c));
    if let Some(d) = ghost { p.line(m + d * r, m + d * (r + 6.0), 2.4, AMBER) }
    match cap {
        Some(c) => {
            let c = if hot { mix(c, Color32::WHITE, 0.25) } else { c };
            p.disc(m, r * 0.66, mix(c, Color32::WHITE, 0.25), mix(c, Color32::BLACK, 0.12));
            p.line(m + v * (r * 0.22), m + v * (r * 0.98), 2.0, line);
        }
        None => p.line(m + v * (r * 0.45), m + v * (r * 0.95), 2.4, line),
    }
}
fn ticks(p: &Pen, m: Pos2, r: f32, c: Color32) {
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(m + d * (r + 3.5), m + d * (r + 7.0), 1.1, c);
    }
}
/// A tall button of coloured plastic with a lamp at its top.
fn step(p: &Pen, r: Rect, c: Color32, on: bool, hot: bool, dim: bool) {
    let c = if dim { mix(c, BLACK, 0.55) } else if hot { mix(c, Color32::WHITE, 0.18) } else { c };
    p.fill(r.expand(1.8), 2.0, Color32::from_gray(0x08));
    p.shadow(r, 1.0, 2.0, 4.0, 140);
    p.grad(r, &[(0.0, mix(c, Color32::BLACK, 0.08)), (0.28, mix(c, Color32::BLACK, 0.12)), (0.30, mix(c, Color32::WHITE, 0.32)), (0.36, c), (0.93, mix(c, Color32::BLACK, 0.10)), (1.0, mix(c, Color32::BLACK, 0.4))]);
    lamp(p, pos2(r.center().x, r.min.y + 9.5), on);
}
/// A button of cream plastic, seen a little from the front.
fn cream(p: &Pen, r: Rect, down: bool, hot: bool) {
    let c = if hot { mix(CREAM, Color32::WHITE, 0.35) } else { CREAM };
    p.fill(r.expand(2.0), 3.0, Color32::from_gray(0x10));
    p.fill(r, 2.0, mix(c, Color32::BLACK, 0.45));
    let face = Rect::from_min_max(r.min + vec2(2.0, 1.0), r.max - vec2(2.0, if down { 6.0 } else { 11.0 }));
    p.grad(face, &[(0.0, mix(c, Color32::WHITE, 0.4)), (0.12, c), (1.0, mix(c, Color32::from_rgb(0xd8, 0xb8, 0x40), 0.35))]);
}
/// A chromed lever in a slot; `at` 0..1 from left to right.
fn lever(p: &Pen, m: Pos2, at: f32, hot: bool) {
    let slot = Rect::from_center_size(m, vec2(46.0, 14.0));
    p.fill(slot, 7.0, Color32::from_gray(0x0c));
    p.edge(slot, 7.0, 0.8, Color32::from_gray(0x50));
    let x = slot.min.x + 10.0 + 26.0 * at;
    p.line(pos2(x, m.y), pos2(x, m.y - 10.0), 7.0, Color32::from_gray(0x50));
    p.line(pos2(x - 0.8, m.y), pos2(x - 0.8, m.y - 10.0), 4.0, Color32::from_gray(if hot { 0xff } else { 0xd8 }));
    p.disc(pos2(x, m.y - 10.0), 4.2, Color32::WHITE, Color32::from_gray(0x90));
}
/// A black sliding switch standing on end; `at` 0..1 from the top down.
fn slider(p: &Pen, m: Pos2, h: f32, cap: f32, at: f32, hot: bool) {
    let slot = Rect::from_center_size(m, vec2(12.0, h));
    p.fill(slot.expand(1.0), 1.0, Color32::from_gray(0x48));
    p.fill(slot, 1.0, Color32::from_gray(0x05));
    let r = Rect::from_min_size(pos2(slot.min.x + 1.0, slot.min.y + 1.0 + (h - cap - 2.0) * at), vec2(10.0, cap));
    let g = |x: u8| Color32::from_gray(x + if hot { 24 } else { 0 });
    p.grad(r, &[(0.0, g(0x80)), (0.12, g(0x46)), (0.9, g(0x30)), (1.0, g(0x18))]);
    for i in 1..4 {
        let y = r.min.y + r.height() * i as f32 / 4.0;
        p.line(pos2(r.min.x + 1.0, y), pos2(r.max.x - 1.0, y), 0.8, shade(150));
    }
}
/// A note: an eighth, or a quarter without its flag.
fn note(p: &Pen, at: Pos2, flag: bool) {
    let m = at + vec2(-1.5, 4.0);
    p.p.add(Shape::ellipse_filled(p.at(m), vec2(2.8, 2.1) * p.s, BLACK));
    let x = m.x + 2.4;
    p.line(pos2(x, m.y), pos2(x, m.y - 10.0), 1.1, BLACK);
    if flag { p.line(pos2(x, m.y - 10.0), pos2(x + 3.6, m.y - 5.5), 1.3, BLACK) }
}

fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in l.controls.iter().filter(|c| c.rect.min.y < CASE) {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(Rect::from_center_size(m, c.rect.size().min(Vec2::splat(72.0))), 6.0, AMBER.gamma_multiply(0.6)) }
        let title = c.label.to_uppercase();
        match c.kind {
            Kind::Silver(true) => {
                ticks(p, m, 25.0, PALE);
                for (x, t) in [(-27.0, "MIN"), (27.0, "MAX")] { text(p, m + vec2(x, 32.0), t, 6.8, PALE); }
                text(p, m + vec2(0.0, 43.0), &title, 8.0, PALE);
                knob(p, m, 24.0, turn(at), ghost.map(turn), hot, None, ORANGE);
            }
            Kind::Silver(false) => {
                text(p, m - vec2(0.0, 72.0), &title, 8.6, PALE);
                p.disc(m, 63.0, mix(PLATE, Color32::WHITE, 0.08), PLATE);
                for i in 0..=10 { text(p, m + turn(i as f32 / 10.0) * 55.5, &i.to_string(), 8.4, BLACK); }
                for i in 0..=50 { p.p.circle_filled(p.at(m + turn(i as f32 / 50.0) * 47.5), 0.9 * p.s, BLACK); }
                knob(p, m, 42.0, turn(at), ghost.map(turn), hot, None, ORANGE);
            }
            Kind::Rotary(names) => {
                let n = names.len();
                let to = |v: f32| stop((v * (n as f32 - 1.0)).round() as usize, n);
                for (i, t) in names.iter().enumerate() {
                    let d = stop(i, n);
                    p.p.circle_filled(p.at(m + d * 28.0), 1.5 * p.s, PALE);
                    let side = if d.x < -0.5 { Align2::RIGHT_CENTER } else if d.x > 0.5 { Align2::LEFT_CENTER } else { Align2::CENTER_CENTER };
                    let far = if side == Align2::CENTER_CENTER { 38.0 } else { 33.0 };
                    p.bold(m + d * far, side, &t.to_uppercase(), 8.0, if n <= 3 { CREAM } else { PALE });
                }
                knob(p, m, 22.0, to(at), ghost.map(to), hot, None, ORANGE);
                for (i, t) in title.split('\n').enumerate() { text(p, m + vec2(0.0, 36.0 + 9.0 * i as f32), t, 8.0, PALE); }
            }
            Kind::Switch(names) => {
                let n = names.len() as f32;
                text(p, m - vec2(6.0, 46.5), &title, 8.0, PALE);
                slider(p, m, 62.0, 62.0 / n, at, hot);
            }
            Kind::Slide(names) => {
                let n = names.len() as f32;
                let now = names.iter().position(|x| x.1 as usize == (at * q.steps().unwrap_or(1) as f32).round() as usize).unwrap_or(0) as f32;
                // black print on the grey plates, light print on the black
                let ink = if m.y > FOOT { BLACK } else { PALE };
                text(p, m - vec2(0.0, 27.0), &title, 8.0, ink);
                lever(p, m, now / (n - 1.0), hot);
                for (i, t) in names.iter().enumerate() { text(p, m + vec2(((i as f32 + 0.5) / n - 0.5) * if n > 2.0 { 62.0 } else { 72.0 }, 17.0), &t.0.to_uppercase(), 7.4, ink); }
            }
            Kind::Rocker(r) => {
                let up = (at > 0.5) == r.first_is_on;
                let top = Rect::from_center_size(pos2(m.x, UPPER_Y), vec2(67.0, 25.0));
                plate(p, top, hot);
                caps(p, top.center(), r.ends[0], 10.0, BLACK);
                slider(p, pos2(m.x, (UPPER_Y + PLATE_Y) / 2.0), 34.0, 17.0, if up { 0.0 } else { 1.0 }, hot);
            }
            Kind::Cap(_) => {
                cream(p, Rect::from_center_size(m, vec2(86.0, 50.0)), at > 0.5, hot);
                text(p, m - vec2(0.0, 12.0), "START", 8.6, BLACK);
                p.line(m + vec2(-32.0, -4.5), m + vec2(32.0, -4.5), 0.8, BLACK);
                text(p, m + vec2(0.0, 4.0), "STOP", 8.6, BLACK);
            }
            Kind::Pad(_) => {
                let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
                for (i, t) in ["FILL IN", "TRIGGER"].iter().enumerate() { text(p, m + vec2(0.0, -45.0 + 9.5 * i as f32), t, 8.0, BLACK); }
                cream(p, Rect::from_center_size(m, vec2(44.0, 50.0)), down, hot);
                text(p, m - vec2(0.0, 5.0), &title, 8.6, BLACK);
            }
            Kind::Value => {
                text(p, m - vec2(0.0, 23.0), &title, 7.6, PALE);
                p.fill(c.rect.shrink(2.0), 3.0, Color32::from_gray(if hot { 0x20 } else { 0x08 }));
                p.edge(c.rect.shrink(2.0), 3.0, 1.0, GREY);
                text(p, m, &q.text(at), 15.0, ORANGE);
                if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 2.0), vec2(3.0, 6.0)), 0.0, AMBER) }
            }
            _ => {
                let level = c.label == "Level";
                text(p, m - vec2(0.0, 27.0), &title, 7.8, PALE);
                ticks(p, m, 14.0, PALE);
                p.p.circle_filled(p.at(m + vec2(24.0, -3.0)), if level { 1.6 } else { 0.0 } * p.s, ORANGE);
                knob(p, m, 14.0, turn(at), ghost.map(turn), hot, Some(if level { ORANGE } else { Color32::from_rgb(0xf4, 0xf4, 0xf0) }), BLACK);
            }
        }
    }
}

/// A box around a title, as the pattern's switches have.
fn boxed(p: &Pen, at: Pos2, t: &str) {
    let wide = p.p.layout_no_wrap(t.into(), FontId::new(7.6 * p.s, moulded::lettering()), CREAM).size().x / p.s;
    let r = Rect::from_center_size(at, vec2(wide + 10.0, 13.0));
    p.fill(r, 0.0, BLACK);
    p.edge(r, 0.0, 1.0, CREAM);
    text(p, at, t, 7.6, CREAM);
}

/// The pattern's switches: which one is written, for which instrument, and what empties it.
fn writing(p: &Pen, g: &Grid, v: &View) {
    let desk = &v.chosen;
    let line = |pts: &[(f32, f32)]| for w in pts.windows(2) { p.line(pos2(w[0].0, w[0].1), pos2(w[1].0, w[1].1), 1.0, CREAM) };
    line(&[(52.0, 212.0), (44.0, 212.0), (44.0, 70.0), (160.0, 70.0)]);
    boxed(p, pos2(98.0, 70.0), "PATTERN WRITE");
    text(p, pos2(CHOOSER.x, 70.0), "INSTRUMENT SELECT", 7.6, CREAM);
    line(&[(98.0, 188.0), (98.0, 198.0)]);
    boxed(p, pos2(98.0, 187.0), "PATTERN CLEAR");
    let r = place(Part::Clear);
    let hot = v.hover == Some(Hit::Grid(Part::Clear));
    if desk.sure { text(p, pos2(r.center().x, r.max.y + 5.0), "AGAIN TO CLEAR", 7.0, ORANGE); }
    let m = r.center();
    p.shadow(Rect::from_center_size(m, vec2(16.0, 20.0)), 8.0, 3.0, 6.0, 200);
    p.fill(Rect::from_center_size(m, vec2(17.0, 22.0)), 8.5, Color32::from_rgb(0x58, 0x0a, 0x0a));
    p.fill(Rect::from_center_size(m - vec2(0.0, if hot && v.drag.is_some() { 0.0 } else { 1.5 }), vec2(14.0, 18.0)), 7.0, if hot || desk.sure { Color32::from_rgb(0xf0, 0x30, 0x28) } else { Color32::from_rgb(0xc4, 0x18, 0x18) });

    for row in 0..ROWS {
        let r = place(Part::Label(row as u8));
        let on = row == desk.row;
        p.fill(r.shrink(0.5), 2.0, if on { ORANGE } else if v.hover == Some(Hit::Grid(Part::Label(row as u8))) { Color32::WHITE } else { CREAM });
        text(p, r.center(), g.names[row].0, 8.2, BLACK);
    }
    let hot = matches!(v.hover, Some(Hit::Grid(Part::Back | Part::On)));
    knob(p, CHOOSER, 20.0, towards(desk.row), None, hot, None, ORANGE);
}

/// The grey plates, the chart, and the sixteen buttons.
fn buttons(p: &Pen, g: &Grid, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let desk = &v.chosen;
    let (runs, plays) = (sh.light.load(Relaxed), sh.step.load(Relaxed) as usize);
    for (a, b) in [(LEFT, 192.0), (1070.0, RIGHT)] { p.fill(Rect::from_min_max(pos2(a, 456.0), pos2(b, 668.0)), 3.0, PLATE) }
    p.fill(Rect::from_min_max(pos2(LEFT, 638.0), pos2(RIGHT, 668.0)), 3.0, PLATE);
    p.line(pos2(LEFT + 6.0, 545.0), pos2(186.0, 545.0), 1.0, BLACK);
    p.line(pos2(1076.0, 545.0), pos2(RIGHT - 6.0, 545.0), 1.0, BLACK);

    // which of A and B plays: with both, the one that does now
    let vary = ps[g.vary].plain() as usize;
    let part = sh.readings()[0] as usize;
    p.fill(Rect::from_center_size(pos2(116.0, 527.0), vec2(56.0, 14.0)), 2.0, BLACK);
    for (i, x) in [(0, 96.0), (1, 136.0)] {
        lamp(p, pos2(x, 527.0), if runs { part == i } else { vary == 1 || vary == 2 * i });
    }
    lamp(p, pos2(1148.0, 581.0), runs && part == 2);

    // the chart: a line for each of the four scales, with a bar for each beat
    let scale = ps[g.scale].plain() as usize;
    let len = g.len(ps);
    let edge = |i: usize| STEPS_X.0 + STEPS_X.1 * (i as f32 - 0.5);
    for (row, (beat, notes)) in [(3, 1), (6, 2), (4, 4), (8, 8)].into_iter().enumerate() {
        let y = CHART.0 + CHART.1 * row as f32;
        let on = row == scale;
        let mid = y + 9.5;
        p.line(pos2(246.0, 489.0 + 15.5 * (row as f32 - 1.5)), pos2(256.0, mid), 1.0, if on { ORANGE } else { GREY });
        p.line(pos2(256.0, mid), pos2(268.0, mid), 1.0, if on { ORANGE } else { GREY });
        text(p, pos2(240.0, 489.0 + 15.5 * (row as f32 - 1.5)), &(row + 1).to_string(), 7.4, if on { ORANGE } else { PALE });
        for from in (0..STEPS).step_by(beat) {
            let to = (from + beat).min(STEPS);
            let r = Rect::from_min_max(pos2(edge(from) + 2.0, y), pos2(edge(to) - 2.0, y + 19.0));
            p.fill(r, 2.0, if on { mix(PLATE, Color32::WHITE, 0.35) } else { mix(PLATE, BLACK, 0.18) });
            let at = |i: usize| pos2(STEPS_X.0 + STEPS_X.1 * i as f32, mid);
            for i in (from..to).step_by(notes) { note(p, at(i), notes < 4) }
            // the three of a triplet belong together
            if notes < 4 && from + 2 * notes < to { p.line(at(from) + vec2(8.0, -5.5), at(from + 2 * notes) + vec2(-6.0, -5.5), 0.8, BLACK) }
        }
    }

    p.fill(Rect::from_center_size(pos2(230.0, 552.0), vec2(56.0, 13.0)), 1.0, GREY);
    text(p, pos2(230.0, 552.0), "STEP NO", 8.0, BLACK);
    let tip = [vec2(258.0, 546.0), vec2(266.0, 552.0), vec2(258.0, 558.0)].map(|q| p.at(q.to_pos2())).to_vec();
    p.p.add(Shape::convex_polygon(tip, GREY, Stroke::NONE));
    for i in 0..STEPS {
        let r = place(Part::Step(i as u8));
        let x = r.center().x;
        if i == plays { p.fill(Rect::from_center_size(pos2(x, 550.0), vec2(20.0, 13.0)), 2.0, RED) }
        text(p, pos2(x, 550.0), &(i + 1).to_string(), 8.8, if i == plays { Color32::WHITE } else if i < len { CREAM } else { Color32::from_gray(0x6c) });
        step(p, r, COLOURS[i / 4], g.has(ps, desk.row, i), v.hover == Some(Hit::Grid(Part::Step(i as u8))), i >= len);
    }
    // what the buttons write
    let now = g.part(ps);
    let name = g.names[desk.row].1;
    p.bold(pos2(edge(0) + 2.0, 653.0), Align2::LEFT_CENTER, &format!("BUTTONS WRITE:  {}  INTO  {}", spaced(name).to_uppercase(), g.part_names[now].to_uppercase()), 10.0, BLACK);
    p.bold(pos2(edge(STEPS) - 2.0, 653.0), Align2::RIGHT_CENTER, &format!("{len} STEPS A BAR"), 10.0, BLACK);
    lamp(p, l.light.unwrap_or_default(), runs);
}
/// A name as it is printed, with a space where a second word starts.
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && out.chars().last().is_some_and(|l| l.is_lowercase()) && !out.is_empty() { out.push(' ') }
        out.push(c);
    }
    out
}

fn drawer(p: &Pen, g: &Grid, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let r = Rect::from_min_max(pos2(0.0, CASE), l.size.to_pos2());
    p.grad(r, &[(0.0, Color32::from_gray(0x14)), (1.0, Color32::from_gray(0x22))]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 9.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    let (len, plays) = (g.len(ps), sh.step.load(Relaxed) as usize);
    let part = g.part(ps);
    let x = |i: usize| STEPS_X.0 + STEPS_X.1 * i as f32;
    p.bold(pos2(LEFT + 4.0, ROW_Y - 18.0), Align2::LEFT_CENTER, &g.part_names[part].to_uppercase(), 13.0, ORANGE);
    for i in 0..STEPS {
        if i == plays { p.fill(Rect::from_center_size(pos2(x(i), ROW_Y - 14.0), vec2(22.0, 14.0)), 2.0, RED) }
        text(p, pos2(x(i), ROW_Y - 14.0), &(i + 1).to_string(), 9.0, if i == plays { Color32::WHITE } else if i < len { CREAM } else { Color32::from_gray(0x6c) });
    }
    for (row, c) in l.controls.iter().filter(|c| c.rect.min.y >= CASE).enumerate() {
        let _own = p.own(c);
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand2(vec2(2.0, 0.0)), 2.0, AMBER.gamma_multiply(0.7)) }
        let name = place(Part::Row(row as u8));
        plate(p, name, v.hover == Some(Hit::Grid(Part::Row(row as u8))) || row == v.chosen.row);
        caps(p, name.center(), g.names[row].1, 10.0, if row == v.chosen.row { Color32::from_rgb(0xc8, 0x38, 0x10) } else { BLACK });
        for i in 0..STEPS {
            let cell = Rect::from_center_size(pos2(x(i), c.rect.center().y), vec2(STEPS_X.1 - 4.0, ROW_H - 3.0));
            let on = g.has(ps, row, i);
            let colour = if on { COLOURS[i / 4] } else { mix(Color32::from_gray(if hot { 0x48 } else { 0x3a }), COLOURS[i / 4], 0.10) };
            p.fill(cell, 2.0, if i < len { colour } else { mix(colour, Color32::from_gray(0x1c), 0.65) });
            if i == plays && runs(sh) { p.edge(cell, 2.0, 1.2, Color32::from_white_alpha(if on { 255 } else { 90 })) }
        }
    }
    for (i, t) in ["Click a cell to", "put a stroke in", "or take it out.", "", "A name chooses", "the instrument", "and plays it.", "", "Strokes under an", "accent are louder."].iter().enumerate() {
        p.bold(pos2(1082.0, ROW_Y + 10.0 + 12.0 * i as f32), Align2::LEFT_CENTER, t, 8.6, PALE);
    }
}
fn runs(sh: &Shared) -> bool {
    sh.light.load(Relaxed)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, g: &Grid, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let case = Rect::from_min_max(pos2(0.0, 0.0), pos2(W, CASE));
    p.grad(case, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    // powder coating
    let mut rnd = synth_noise(80);
    let mut m = Mesh::default();
    for _ in 0..9000 {
        let at = pos2(rnd() * W, rnd() * CASE);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.9, 0.9))), if rnd() > 0.5 { shine(4) } else { shade(26) });
    }
    p.p.add(Shape::mesh(m));
    // the case's ends stand up beside the plate
    for x in [0.0, W - 14.0] {
        p.grad(Rect::from_min_size(pos2(x, 0.0), vec2(14.0, CASE)), &[(0.0, Color32::from_gray(0x2c)), (0.04, Color32::from_gray(0x18)), (1.0, Color32::from_gray(0x0c))]);
    }
    for x in [14.6, W - 14.6] { p.line(pos2(x, 0.0), pos2(x, CASE), 1.4, shade(190)) }
    for (i, (x, y)) in [(27.0, 14.0), (W - 27.0, 14.0), (27.0, 256.0), (W - 27.0, 256.0), (27.0, 679.0), (W - 27.0, 679.0)].into_iter().enumerate() {
        p.disc(pos2(x, y), 4.6, Color32::from_gray(0x50), Color32::from_gray(0x10));
        let t = 0.4 + 1.3 * i as f32;
        for t in [t, t + 1.57] { let d = vec2(t.cos(), t.sin()) * 2.6; p.line(pos2(x, y) - d, pos2(x, y) + d, 1.1, Color32::from_gray(0x04)) }
    }

    let line = |a: (f32, f32), b: (f32, f32), w: f32| p.line(pos2(a.0, a.1), pos2(b.0, b.1), w, GREY);
    line((LEFT, HEAD), (RIGHT, HEAD), 3.0);
    line((LEFT, FOOT), (RIGHT, FOOT), 3.0);
    for i in 0..=ROWS {
        let x = COLUMNS.0 + COLUMNS.1 * i as f32;
        line((x, HEAD), (x, if i == 0 || i == ROWS { FOOT } else { PLATE_Y + 13.0 }), 1.0);
    }
    line((LEFT, 246.0), (141.0, 246.0), 1.0);
    line((141.0, 246.0), (141.0, 194.0), 1.0);
    line((141.0, 194.0), (COLUMNS.0, 194.0), 1.0);

    let sounding = sh.sounding();
    for (row, (_, name)) in g.names.iter().enumerate() {
        let r = place(Part::Name(row as u8));
        let lit = row > 0 && { let (k, other) = g.keys[row - 1]; sounding >> k & 1 == 1 || other.is_some_and(|o| sounding >> o.1 & 1 == 1) };
        plate(p, r, v.hover == Some(Hit::Grid(Part::Name(row as u8))));
        if lit { p.fill(r, 2.0, ORANGE.gamma_multiply(0.75)) }
        if row == v.chosen.row { p.line(pos2(r.min.x, r.max.y + 3.5), pos2(r.max.x, r.max.y + 3.5), 2.4, ORANGE) }
        caps(p, r.center(), name, 10.0, BLACK);
    }

    // the name over a line, and what it is under it
    p.p.text(p.at(pos2(1046.0, 387.0)), Align2::RIGHT_CENTER, def.name, FontId::new(29.0 * p.s, lettering()), ORANGE);
    p.line(pos2(COLUMNS.0 + 6.0, 408.0), pos2(1070.0, 408.0), 1.8, ORANGE);
    p.p.text(p.at(pos2(1046.0, 422.0)), Align2::RIGHT_CENTER, def.tagline, FontId::new(10.0 * p.s, lettering()), PALE);

    writing(p, g, v);
    buttons(p, g, l, ps, sh, v);
    controls(p, l, ps, sh, v);
    if l.size.y > CASE { drawer(p, g, l, ps, sh, v) }

    let asks = g.status(&v.chosen, ps);
    display(p, l, ps, sh, v, asks.as_deref().unwrap_or(preset), 0x4c);

    // the drawer's button, like the one for the effects
    let r = place(Part::Drawer);
    let open = l.size.y > CASE;
    let grey = |x: u8| Color32::from_gray(x + if v.hover == Some(Hit::Grid(Part::Drawer)) { 0x14 } else { 0 });
    p.fill(r.translate(vec2(0.0, 1.2)), 4.0, shade(200));
    p.grad(r.shrink2(vec2(2.0, 0.0)), &[(0.0, grey(if open { 0x20 } else { 0x44 })), (1.0, grey(if open { 0x30 } else { 0x1c }))]);
    p.edge(r, 4.0, 2.0, grey(0x12));
    p.text(r.center() + vec2(8.0, 0.0), Align2::CENTER_CENTER, "PATTERN", 9.5, PALE);
    let c = pos2(r.min.x + 14.0, r.center().y);
    let up = if open { -1.0 } else { 1.0 };
    let tri = [c + vec2(0.0, 3.0 * up), c + vec2(-4.5, -3.0 * up), c + vec2(4.5, -3.0 * up)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, PALE, Stroke::NONE));
}
