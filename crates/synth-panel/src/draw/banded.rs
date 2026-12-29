//! The banded look: a black steel panel between two wooden ends, one strip of controls under coloured title bars, short
//! faders on ladder scales, coloured square buttons, and a block of playing controls left of a five-octave keyboard.
use super::moulded::BEND;
use std::sync::atomic::Ordering::Relaxed;
use super::*;
use egui::Rangef;

const END: f32 = 44.0;
/// The strip: its title bar, the panel under it, and the thin bar that closes it.
const BAR: Rangef = Rangef { min: BANDED_TOP, max: 136.0 };
const FOOT: Rangef = Rangef { min: 284.0, max: BANDED_TOP + BANDED_HEIGHT };
/// Top of the keys, and the block left of them.
const KEYS: f32 = 338.0;
const BLOCK: f32 = 235.0;

/// Where the faders' lines move, and the row of buttons and switches, in the strip.
const TRAVEL: Rangef = Rangef { min: 178.0, max: 250.0 };
const ROW: f32 = 216.0;
const LABEL: f32 = 158.0;
const CAP: Vec2 = vec2(17.0, 11.0);
const BUTTON: f32 = 18.4;
const STEP: f32 = 15.0;
const KNOB: f32 = 13.0;

pub(super) const RED: Color32 = Color32::from_rgb(0xff, 0x2a, 0x32);

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    let strip = Rect::from_min_max(pos2(END, BAR.min), pos2(w - END, FOOT.max));
    Frame {
        rows: strip,
        keys: Rect::from_min_max(pos2(BLOCK + 2.0, KEYS), pos2(w - END - 2.0, h - 10.0)),
        range: (36, 96),
        black_h: 132.0,
        wheels: Vec::new(),
        bender: Some(Rect::from_min_max(pos2(112.0, 488.0), pos2(226.0, 526.0))),
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(w - END - 200.0, 176.0), vec2(166.0, 32.0)),
        effects: Rect::from_center_size(pos2(w - END - 117.0, 271.0), vec2(82.0, 20.0)),
        list: Rect::from_min_max(pos2(END + 8.0, 10.0), pos2(w - END - 240.0, 314.0)),
    }
}

fn in_strip(r: Rect) -> bool {
    r.min.y == BAR.min
}
/// The heights between which a fader's line moves.
pub fn travel(r: Rect) -> Rangef {
    if in_strip(r) { TRAVEL } else { Rangef::new(r.min.y + 24.0, r.max.y - 10.0) }
}
fn middle(c: &Placed) -> Pos2 {
    pos2(c.x, if in_strip(c.rect) { ROW } else { c.rect.center().y })
}
fn slide_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + 14.0 * (i as f32 - (n as f32 - 1.0) / 2.0)
}
/// Middle of the `i`th of a row of `n` buttons.
fn button_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + (BUTTON + 1.0) * (i as f32 - (n as f32 - 1.0) / 2.0)
}

/// The `n` buttons of a `Kind::Set` at the value `now`: its value once the `i`th is pushed, and whether that one is on.
pub(super) fn pushed(now: f32, i: usize, n: usize) -> f32 {
    let all = ((1u32 << (n - 1)) - 1) as f32;
    if i == 0 { 0.0 } else { ((now * all).round() as u32 ^ 1 << (i - 1)) as f32 / all }
}
pub(super) fn lit(now: f32, i: usize, n: usize) -> bool {
    let bits = (now * ((1u32 << (n - 1)) - 1) as f32).round() as u32;
    if i == 0 { bits == 0 } else { bits >> (i - 1) & 1 == 1 }
}

/// Whether a height within a control's section is on the control: not on the title bar, nor beside a switch or button.
pub(crate) fn touches(c: &Placed, y: f32) -> bool {
    let half = match c.kind {
        Kind::Switch(names) => STEP * names.len() as f32 / 2.0 + 2.0,
        Kind::Cap(_) | Kind::Set(_) => BUTTON / 2.0 + 2.0,
        _ => return !in_strip(c.rect) || (BAR.max..FOOT.min).contains(&y),
    };
    (y - middle(c).y).abs() < half
}

pub(crate) fn pointed(c: &Placed, now: f32, at: Pos2) -> Option<f32> {
    let nearest = |n: usize, off: &dyn Fn(usize) -> f32| (0..n).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0);
    match c.kind {
        Kind::Switch(names) => {
            let (n, y) = (names.len(), middle(c).y);
            let i = nearest(n, &|i| (at.y - y - STEP * (i as f32 - (n as f32 - 1.0) / 2.0)).abs());
            Some(i as f32 / (n as f32 - 1.0))
        }
        Kind::Slide(names) => {
            let n = names.len();
            Some(names[nearest(n, &|i| (at.x - slide_x(c, i, n)).abs())].1 as f32 / (n as f32 - 1.0))
        }
        Kind::Set(names) => {
            let n = names.len();
            Some(pushed(now, nearest(n, &|i| (at.x - button_x(c, i, n)).abs()), n))
        }
        _ => None,
    }
}

/// `sides`: how far the ladder reaches, and whether it ends there with numbers. `marks`: the numbers from 0 to full.
fn fader(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool, sides: [(f32, bool); 2], marks: &[&str]) {
    let t = travel(c.rect);
    let y = |v: f32| t.max - v * t.span();
    let few = marks.len() == 4;
    let n = if few { 3 } else { 10 };
    for (side, (reach, end)) in [-1.0, 1.0].into_iter().zip(sides) {
        let x = |d: f32| c.x + side * d;
        for i in 0..=n {
            let yy = y(i as f32 / n as f32);
            let mark = if few { Some(marks[i]) } else if i % 5 == 0 { Some(marks[i / 5]) } else { None };
            let short = end && mark.is_some();
            p.line(pos2(x(3.6), yy), pos2(x(if short { reach - 5.5 } else { reach }), yy), 1.0, p.ink());
            if let (true, Some(m)) = (end, mark) {
                p.bold(pos2(x(reach - 1.8), yy), Align2::CENTER_CENTER, m, 5.4, p.ink());
            }
        }
    }
    let slot = Rect::from_x_y_ranges(Rangef::new(c.x - 2.2, c.x + 2.2), t.expand(5.0));
    p.fill(slot.expand(0.6), 2.0, shine(26));
    p.fill(slot, 2.0, Color32::BLACK);
    if let Some(g) = ghost { p.line(pos2(c.x - 10.0, y(g)), pos2(c.x + 10.0, y(g)), 2.4, AMBER) }

    // the cap overhangs the panel and throws a long shadow
    let r = Rect::from_center_size(pos2(c.x, y(v)), CAP);
    p.shadow(r.translate(vec2(0.0, 2.0)), 2.0, 5.0, 8.0, 230);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.fill(r, 1.6, g(0x0a));
    p.grad(r.shrink(0.8), &[(0.0, g(0x6a)), (0.14, g(0x34)), (0.45, g(0x20)), (0.6, g(0x26)), (1.0, g(0x0e))]);
    p.line(pos2(r.min.x + 0.8, r.center().y), pos2(r.max.x - 0.8, r.center().y), 1.7, Color32::from_rgb(0xf2, 0xea, 0xd8));
}

/// A chromed bat lever that leans towards its position, in a round hole.
fn toggle(p: &Pen, c: &Placed, names: &[&str], v: f32, hot: bool) {
    let (n, m) = (names.len() as f32, middle(c));
    let y = |i: f32| m.y + STEP * (i - (n - 1.0) / 2.0);
    let side = if c.x - c.rect.min.x > c.rect.max.x - c.x { -1.0 } else { 1.0 };
    for (i, name) in names.iter().enumerate() {
        p.lines(pos2(c.x + side * 8.5, y(i as f32)), if side < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, name, 5.4);
    }
    let hole = Rect::from_center_size(m, vec2(10.0, STEP * n - 2.0));
    p.fill(hole.expand(0.8), 6.0, shine(24));
    p.fill(hole, 5.0, Color32::BLACK);
    lever(p, m, pos2(m.x, y((v * (n - 1.0)).round())), hot);
}
pub(super) fn lever(p: &Pen, from: Pos2, tip: Pos2, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 10 } else { 0 });
    let along = (tip - from).normalized();
    let off = along.rot90() * 1.1;
    p.line(from + vec2(1.0, 3.0), tip + vec2(1.5, 3.5), 7.0, shade(130));
    p.line(from, tip, 5.4, g(0x5c));
    p.line(from - off, tip - off, 2.6, g(0xb4));
    p.disc(tip, 4.4, g(0xf2), g(0x72));
    p.disc(tip - vec2(0.6, 0.8), 1.9, g(0xf5), g(0xc8));
}

/// A square cap of coloured plastic.
pub(super) fn button(p: &Pen, r: Rect, col: Color32, down: bool, ghost: bool, hot: bool) {
    p.fill(r.expand(1.4), 2.0, Color32::BLACK);
    p.shadow(r, 2.0, 3.0, 5.0, 180);
    let lit = |c: Color32, t: f32| mix(c, Color32::WHITE, t + if hot { 0.12 } else { 0.0 });
    p.fill(r, 1.8, mix(col, Color32::BLACK, 0.45));
    // bevelled: lit from the top left, darker on the right and below
    p.fill(Rect::from_min_max(r.min, r.max - vec2(1.6, 1.6)), 1.6, lit(col, 0.4));
    let face = Rect::from_min_max(r.min + vec2(1.4, 1.6), r.max - vec2(2.2, 2.4));
    let col = if down { mix(col, Color32::BLACK, 0.14) } else { col };
    p.grad(face, &[(0.0, lit(col, 0.10)), (0.25, lit(col, 0.0)), (1.0, mix(lit(col, 0.0), Color32::BLACK, 0.10))]);
    if ghost { p.edge(r.expand(2.6), 3.0, 1.4, AMBER) }
}
pub(super) fn light(p: &Pen, c: Pos2, on: bool, col: Color32) {
    if on {
        for (r, a) in [(9.0, 0.10), (6.5, 0.2), (4.6, 0.35)] { p.p.circle_filled(p.at(c), r * p.s, col.gamma_multiply(a)); }
    }
    let core = if on { col } else { mix(col, Color32::BLACK, 0.62) };
    p.disc(c, 2.9, mix(core, Color32::BLACK, 0.35), mix(core, Color32::BLACK, 0.7));
    p.disc(c - vec2(0.3, 0.4), 2.0, mix(core, Color32::WHITE, if on { 0.65 } else { 0.25 }), core);
}

/// `centred`: marked - 0 + instead of 0 to 10.
pub(super) fn knob(p: &Pen, m: Pos2, centred: bool, v: f32, ghost: Option<f32>, hot: bool) {
    let turn = |v: f32| { let a = (120.0 + 300.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(m + d * (KNOB + 2.0), m + d * (KNOB + 5.6), 0.9, p.ink());
        if i % 5 == 0 {
            let mark = if centred { ["-", "0", "+"][i / 5].into() } else { i.to_string() };
            p.bold(m + d * (KNOB + 9.4), Align2::CENTER_CENTER, &mark, 5.8, p.ink());
        }
    }
    if let Some(g) = ghost { p.line(m + turn(g) * KNOB, m + turn(g) * (KNOB + 6.0), 2.4, AMBER) }
    p.shadow(Rect::from_center_size(m, vec2(2.0, 2.0) * KNOB), KNOB, 5.0, 8.0, 230);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.disc(m, KNOB, g(0x6a), g(0x10));
    for i in 0..28 {
        let t = std::f32::consts::TAU * i as f32 / 28.0;
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (KNOB - 2.6), m + d * (KNOB - 0.4), 0.9, shade(150));
    }
    p.disc(m, KNOB - 3.0, g(0x46), g(0x1a));
    p.disc(m, KNOB - 4.2, g(0x30), g(0x26));
    p.line(m + turn(v) * 3.0, m + turn(v) * (KNOB - 1.0), 1.8, RED);
}

/// The octave switch, a lever lying on its side, with its positions bracketed below.
fn slide(p: &Pen, c: &Placed, names: &[(&str, u8)], v: f32, hot: bool) {
    let (n, m) = (names.len(), middle(c));
    let hole = Rect::from_center_size(m, vec2(14.0 * n as f32 - 2.0, 10.0));
    p.fill(hole.expand(0.8), 6.0, shine(24));
    p.fill(hole, 5.0, Color32::BLACK);
    for (i, (name, step)) in names.iter().enumerate() {
        let x = slide_x(c, i, n);
        // the middle name hangs higher, so that the three fit
        let drop = if i == 1 { 3.0 } else { 11.0 };
        p.path(pos2(x, m.y + 8.0), &[(0.0, 0.0), (0.0, drop)], 0.9);
        p.bold(pos2(x + 6.0 * (i as f32 - 1.0), m.y + 11.5 + drop), Align2::CENTER_CENTER, name, 5.4, p.ink());
        if (v * (n as f32 - 1.0)).round() as u8 == *step { lever(p, m, pos2(x, m.y), hot) }
    }
}

fn key(p: &Pen, r: Rect, black: bool, down: bool) {
    let g = Color32::from_gray;
    if black {
        p.shadow(r.translate(vec2(2.0, 0.0)), 2.0, 3.0, 6.0, if down { 90 } else { 180 });
        p.fill(r, 2.0, g(0x06));
        let front = if down { 6.0 } else { 11.0 };
        let top = Rect::from_min_max(r.min + vec2(2.4, 0.0), r.max - vec2(2.4, front));
        p.grad(top, &[(0.0, g(0x12)), (0.8, g(0x26)), (1.0, g(0x3a))]);
        p.line(top.left_top(), top.left_bottom(), 0.9, g(0x50));
        p.grad(Rect::from_min_max(top.left_bottom(), r.max - vec2(2.4, 1.6)), &[(0.0, g(0xa8)), (0.16, g(0x52)), (1.0, g(0x1c))]);
    } else {
        let r = r.shrink2(vec2(0.6, 0.0));
        p.fill(r, 2.0, g(0x72));
        let (a, b) = if down { (0xbc, 0xd2) } else { (0xe2, 0xf6) };
        let face = Rect::from_min_max(r.min, r.max - vec2(0.6, if down { 1.0 } else { 4.0 }));
        p.grad(face, &[(0.0, g(a - 60)), (0.05, g(a)), (1.0, Color32::from_rgb(b, b, b - 5))]);
    }
}

/// One end of the case, in reddish veneer with its front edge rounded off.
pub(super) fn end(p: &Pen, r: Rect, right: bool) {
    wood(p, r);
    p.fill(r, 0.0, Color32::from_rgba_unmultiplied(0x6c, 0x1c, 0x08, 0x58));
    p.fill(r, 0.0, shade(56));
    let (inner, outer) = if right { (r.min.x, r.max.x) } else { (r.max.x, r.min.x) };
    let to = if right { 1.0 } else { -1.0 };
    for i in 0..7 { p.line(pos2(outer - to * i as f32, r.min.y), pos2(outer - to * i as f32, r.max.y), 1.2, shade(110 - 15 * i as u8)) }
    p.line(pos2(inner, r.min.y), pos2(inner, r.max.y), 2.4, shade(200));
    p.line(pos2(inner + to * 2.4, r.min.y), pos2(inner + to * 2.4, r.max.y), 1.4, Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x80, 0x38));
}

/// The controls of the strip, or the playing controls.
fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View, strip: bool) {
    let ink = p.ink();
    for c in l.controls.iter().filter(|c| in_strip(c.rect) == strip) {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) {
            let r = if strip { Rect::from_x_y_ranges(c.rect.x_range(), Rangef::new(BAR.max + 1.0, FOOT.min - 1.0)) } else { c.rect };
            p.fill(r, 3.0, AMBER.gamma_multiply(0.45));
        }
        let mut label = pos2(c.x, if strip { LABEL } else { c.rect.min.y + 6.0 });
        match c.kind {
            Kind::Fader | Kind::Centred | Kind::Slider(..) => {
                let side = |s: f32| {
                    let near = l.controls.iter().filter(|o| matches!(o.kind, Kind::Fader | Kind::Centred) && o.rect.min.y == c.rect.min.y)
                        .map(|o| (o.x - c.x) * s).filter(|d| *d > 0.0 && *d < 25.0).fold(f32::NAN, f32::min);
                    if near.is_nan() { (15.0, true) } else { (near / 2.0, false) }
                };
                let marks: &[&str] = match (c.kind, q.steps()) {
                    (Kind::Centred, _) => &["-5", "0", "+5"],
                    (_, Some(3)) => &["0", "1", "2", "3"],
                    _ => &["0", "5", "10"],
                };
                fader(p, c, at, ghost, hot, [side(-1.0), side(1.0)], marks);
            }
            Kind::Switch(names) => toggle(p, c, names, at, hot),
            Kind::Slide(names) => slide(p, c, names, at, hot),
            Kind::Set(names) => {
                let n = names.len();
                for (i, name) in names.iter().enumerate() {
                    let m = pos2(button_x(c, i, n), ROW);
                    let on = lit(at, i, n);
                    button(p, Rect::from_center_size(m, vec2(BUTTON, BUTTON)), SHADES[i.min(2)], on && i > 0, ghost.is_some(), hot);
                    if i > 0 { light(p, m - vec2(0.0, 22.0), on, RED) }
                    p.bold(pos2(m.x, LABEL + 14.0), Align2::CENTER_CENTER, name, 6.8, ink);
                }
                continue;
            }
            Kind::Cap(col) => {
                button(p, Rect::from_center_size(pos2(c.x, ROW), vec2(BUTTON, BUTTON)), col, at > 0.5, ghost.is_some(), hot);
                light(p, pos2(c.x, ROW - 22.0), at > 0.5, RED);
                label.y = LABEL + 14.0 - 6.0 * c.label.starts_with('~') as u8 as f32;
            }
            Kind::Pad(col) => button(p, Rect::from_min_max(c.rect.min + vec2(0.0, 14.0), c.rect.max), col, at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index, ghost.is_some(), hot),
            _ => knob(p, middle(c) + vec2(0.0, 2.0), c.kind == Kind::Tuning, at, ghost, hot),
        }
        let more = c.label.matches('\n').count() as f32;
        p.lines(label - vec2(0.0, more * 4.0), Align2::CENTER_CENTER, c.label, 6.8);
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let g = Color32::from_gray;

    p.grad(Rect::from_min_max(pos2(END, 0.0), pos2(w - END, KEYS)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(17);
    let mut m = Mesh::default();
    for _ in 0..1800 {
        let at = pos2(END + rnd() * (w - 2.0 * END), rnd() * KEYS);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.8, 0.8) * (0.7 + rnd()))), if rnd() > 0.5 { shine(2) } else { shade(36) });
    }
    p.p.add(Shape::mesh(m));
    // air slots along the back
    p.line(pos2(END, 3.0), pos2(w - END, 3.0), 1.2, shine(56));
    let slots = ((w - 2.0 * END - 100.0) / 7.6) as usize;
    for i in 0..slots {
        let r = Rect::from_min_size(pos2(END + 50.0 + 7.6 * i as f32, 18.0), vec2(4.2, 17.0));
        p.fill(r, 0.8, Color32::BLACK);
        p.line(r.right_top(), r.right_bottom(), 0.9, shine(34));
    }

    // the strip
    let strip: Vec<_> = l.sections.iter().filter(|s| in_strip(s.0)).collect();
    for (r, title, col) in &strip {
        let across = Rangef::new(r.min.x + 0.5, r.max.x - 0.5);
        p.fill(Rect::from_x_y_ranges(across, BAR), 0.0, *col);
        p.fill(Rect::from_x_y_ranges(across, FOOT), 0.0, *col);
        if r.min.x > END + 1.0 { p.line(pos2(r.min.x, BAR.max), pos2(r.min.x, FOOT.min), 1.1, ink) }
        // dark print on a pale bar
        let pale = col.r() as u32 + col.g() as u32 + col.b() as u32 > 420;
        p.bold(pos2(r.center().x, BAR.center() + 0.5), Align2::CENTER_CENTER, title, if pale { 8.0 } else { 12.5 }, if pale { g(0x18) } else { ink });
    }

    controls(p, l, ps, sh, v, true);
    // lines over the labels join the controls that belong together
    for (r, _) in &l.groups {
        let y = BAR.max + 10.0;
        p.line(pos2(r.min.x, y), pos2(r.max.x, y), 0.9, ink);
        for c in l.controls.iter().filter(|c| in_strip(c.rect) && (r.min.x - 0.1..=r.max.x + 0.1).contains(&c.x)) {
            match c.kind {
                Kind::Switch(names) => p.line(pos2(c.x, y), pos2(c.x, ROW - STEP * names.len() as f32 / 2.0 - 3.0), 0.9, ink),
                _ if c.x == r.min.x || c.x == r.max.x => p.line(pos2(c.x, y), pos2(c.x, match c.kind {
                    // down to the top of the label, which is higher when it has two lines
                    Kind::Cap(_) => LABEL + 3.0 - 8.0 * c.label.contains('\n') as u8 as f32,
                    _ => LABEL - 5.0,
                }), 0.9, ink),
                _ => {}
            }
        }
    }

    // the memory section: a red display, and lamps
    let d = l.display;
    p.bold(pos2(d.center().x, d.min.y - 14.0), Align2::CENTER_CENTER, "PATCH", 6.8, ink);
    for s in [-1.0, 1.0] {
        let y = d.min.y - 14.0;
        p.path(pos2(d.center().x, y), &[(s * 16.0, 0.0), (s * 82.0, 0.0), (s * 82.0, 5.0)], 0.9);
    }
    p.fill(d.expand(2.0), 2.0, Color32::from_rgb(0x34, 0x10, 0x12));
    p.grad(d, &[(0.0, Color32::from_rgb(0x1c, 0x04, 0x06)), (1.0, Color32::from_rgb(0x2a, 0x06, 0x08))]);
    let text = shown(ps, sh, preset);
    let wide = p.p.layout_no_wrap(text.clone(), FontId::proportional(14.0 * p.s), RED).size().x / p.s;
    p.text(d.center(), Align2::CENTER_CENTER, &text, 14.0f32.min(14.0 * (d.width() - 10.0) / wide), Color32::from_rgb(0xff, 0x50, 0x4a));
    for (x, to, id) in [(d.min.x - 15.0, -1.0, -1), (d.max.x + 15.0, 1.0, 1)] {
        let c = pos2(x, d.center().y);
        button(p, Rect::from_center_size(c, vec2(BUTTON, BUTTON)), SHADES[0], false, false, v.hover == Some(Hit::Preset(id)));
        let tri = [vec2(3.6 * to, 0.0), vec2(-2.6 * to, -4.2), vec2(-2.6 * to, 4.2)].map(|q| p.at(c - vec2(0.4, 0.4) + q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, g(0x2a), Stroke::NONE));
    }
    let sounding = sh.sounding();
    for (x, name, on, col) in [(-28.0, "GATE", sounding != 0, RED), (28.0, "LEARN", sh.learning().is_some(), AMBER)] {
        let c = pos2(d.center().x + x, 238.0);
        light(p, c, on, col);
        p.bold(c + vec2(0.0, 13.0), Align2::CENTER_CENTER, name, 6.8, ink);
    }

    // the lettering face has one weight; printing it all round itself makes it as heavy as a nameplate
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.0;
        p.print(pos2(w - END - 160.0, 78.0) + vec2(a.cos(), a.sin()) * 1.5, &def.name.to_uppercase(), 38.0, ink);
    }
    p.bold(pos2(w - END - 40.0, 309.0), Align2::RIGHT_CENTER, &def.tagline.to_uppercase(), 12.0, ink);
    // the panel's front edge
    p.grad(Rect::from_min_max(pos2(END, KEYS - 14.0), pos2(w - END, KEYS - 4.0)), &[(0.0, g(0x20)), (0.3, g(0x3c)), (1.0, g(0x14))]);

    // the block left of the keys, and the keys in their well
    p.fill(Rect::from_min_max(pos2(END, KEYS - 4.0), pos2(w - END, h)), 0.0, g(0x08));
    p.grad(Rect::from_min_max(pos2(END, KEYS), pos2(BLOCK, h - 10.0)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.line(pos2(END, h - 10.0), pos2(BLOCK, h - 10.0), 1.0, shine(50));
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_max(pos2(END, KEYS - 4.0), pos2(w - END, KEYS + 9.0)), &[(0.0, shade(220)), (1.0, shade(0))]);
    controls(p, l, ps, sh, v, false);
    if let Some(r) = l.bender {
        // lines from the bender's two faders to the lever, as a reminder of what it moves
        for (i, c) in l.controls.iter().filter(|c| c.kind == Kind::Fader && !in_strip(c.rect)).enumerate() {
            let y = r.center().y + 4.0 - 7.0 * i as f32;
            p.path(pos2(0.0, 0.0), &[(c.x, travel(c.rect).max + 10.0), (c.x, y), (r.min.x + 4.0, y)], 0.9);
        }
        bender(p, r, sh.wheel(0), sh.wheel(1), v.hover == Some(Hit::Bender));
    }
    end(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(END, h)), false);
    end(p, Rect::from_min_max(pos2(w - END, 0.0), pos2(w, h)), true);
}

fn bender(p: &Pen, r: Rect, pitch: f32, modulation: f32, hot: bool) {
    let c = r.center();
    let well = Rect::from_center_size(c, vec2(104.0, 13.0));
    for x in [well.min.x + 6.0, well.max.x - 6.0] { p.screw(pos2(x, well.min.y - 11.0), 0.7 + x) }
    p.bold(pos2(c.x, well.min.y - 11.0), Align2::CENTER_CENTER, "BENDER", 6.8, p.ink());
    p.fill(well.expand(1.4), 3.0, shine(30));
    p.grad(well, &[(0.0, Color32::BLACK), (0.6, Color32::from_gray(0x1a)), (1.0, Color32::from_gray(0x0a))]);
    let g = |x: u8| Color32::from_gray(x + if hot { 22 } else { 0 });
    let lever = Rect::from_center_size(c + vec2(pitch * BEND, 1.0 - 5.0 * modulation), vec2(24.0, 18.0));
    p.shadow(lever, 4.0, 4.0, 7.0, 220);
    p.fill(lever, 3.5, g(0x0c));
    p.grad(lever.shrink2(vec2(1.6, 1.6)), &[(0.0, g(0x72)), (0.2, g(0x3c)), (0.7, g(0x26)), (1.0, g(0x14))]);
    p.line(lever.center_top() + vec2(0.0, 3.0), lever.center_bottom() - vec2(0.0, 3.0), 1.2, g(0x9a));
}
