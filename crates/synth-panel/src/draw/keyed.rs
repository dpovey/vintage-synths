//! The keyed look: saturated blue enamel under a dark sloping lid, printed in heavy white with thick rounded frames that their titles
//! break; small black ribbed knobs, a green display of two long lines, and a well of off-white keys. A drawer below the keys shows
//! the waves and every number the display can.
use super::*;
use crate::keypad::{Keypad, Legend, Part};

const W: f32 = 1440.0;
/// The lid ends, the blue panel ends, and the case ends.
const LID: f32 = 48.0;
const PANEL: f32 = 334.0;
const CASE: f32 = 520.0;
const SIDE: f32 = 14.0;
/// The two halves of the panel meet here.
const HALVES: f32 = 734.0;
const LCD: Rect = Rect { min: pos2(922.0, 80.0), max: pos2(1268.0, 126.0) };
const WELL: Rect = Rect { min: pos2(922.0, 148.0), max: pos2(1028.0, 318.0) };
const PLATE: Rect = Rect { min: pos2(1050.0, 278.0), max: pos2(1268.0, 318.0) };
const KNOB: f32 = 13.0;

/// The panel at its top and at its foot.
pub const BLUE: (Color32, Color32) = (Color32::from_rgb(0x30, 0x62, 0xc6), Color32::from_rgb(0x28, 0x52, 0xb0));
pub const PALE: Color32 = Color32::from_rgb(0xf2, 0xf4, 0xf6);
const CAP: Color32 = Color32::from_rgb(0xe6, 0xe2, 0xd2);
const GLASS: Color32 = Color32::from_rgb(0xa6, 0xb8, 0x4c);
const NIGHT: Color32 = Color32::from_rgb(0x14, 0x17, 0x20);
const RED: Color32 = Color32::from_rgb(0xff, 0x30, 0x22);

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(SIDE, LID), pos2(w - SIDE, PANEL)),
        keys: Rect::from_min_max(pos2(142.0, PANEL + 12.0), pos2(w - 30.0, CASE - 8.0)),
        range: (36, 96),
        black_h: 104.0,
        wheels: [48.0, 92.0].map(|x| Rect::from_min_size(pos2(x, 372.0), vec2(13.0, 104.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(1046.0, 11.0), vec2(230.0, 26.0)),
        effects: Rect::from_min_size(pos2(1326.0, 13.0), vec2(90.0, 22.0)),
        list: Rect::from_min_max(pos2(SIDE + 8.0, LID + 4.0), pos2(w - SIDE - 8.0, PANEL - 4.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Value => vec2(42.0, 30.0),
        _ => vec2(50.0, 60.0),
    }
}
pub fn place(part: Part) -> Rect {
    let digit = |column: f32, row: f32| Rect::from_min_size(WELL.min + vec2(6.0 + 32.0 * column, 7.0 + 40.0 * row), vec2(30.0, 36.0));
    let key = |column: u8, row: f32| Rect::from_center_size(pos2(1072.0 + 43.5 * column as f32, 180.0 + 58.0 * row), vec2(40.0, 30.0));
    match part {
        Part::Digit(0) => digit(1.0, 3.0),
        Part::Digit(n) => digit(((n - 1) % 3) as f32, 2.0 - ((n - 1) / 3) as f32),
        Part::Left => digit(0.0, 3.0),
        Part::Right => digit(2.0, 3.0),
        Part::Page(n) => key(n, 0.0),
        Part::Group => key(0, 1.0),
        Part::Transfer => key(1, 1.0),
        Part::Keyboard => key(2, 1.0),
        Part::Drawer => key(3, 1.0),
        Part::Run => key(4, 1.0),
    }
}

/// Where a knob points, clockwise from the lower left.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The waveforms' places around their knob.
fn stop(i: usize, n: usize) -> f32 {
    0.2 + 0.6 * i as f32 / (n as f32 - 1.0).max(1.0)
}
pub(crate) fn pointed(c: &Placed, at: Pos2, dragging: bool) -> Option<f32> {
    let Kind::Rotary(names) = c.kind else { return None };
    let d = at - middle(c);
    if dragging || d.length() < KNOB + 2.0 { return None }
    let n = names.len();
    let i = (0..n).max_by(|a, b| turn(stop(*a, n)).dot(d).total_cmp(&turn(stop(*b, n)).dot(d)))?;
    (turn(stop(i, n)).dot(d.normalized()) > 0.85).then(|| i as f32 / (n as f32 - 1.0))
}
/// The label is under the knob.
fn middle(c: &Placed) -> Pos2 {
    c.rect.center() - vec2(0.0, 6.0)
}

fn text(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) -> f32 {
    p.bold(at, a, t, size, c)
}
/// Printed no wider than this.
fn fitted(p: &Pen, at: Pos2, t: &str, size: f32, room: f32, c: Color32) {
    let wide = p.p.layout_no_wrap(t.into(), FontId::new(size * p.s, moulded::lettering()), c).size().x / p.s;
    text(p, at, Align2::CENTER_CENTER, t, size.min(size * room / wide.max(1.0)), c);
}

fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = middle(c);
    let rotary = if let Kind::Rotary(names) = c.kind { Some(names) } else { None };
    if let Some(names) = rotary {
        let n = names.len();
        for (i, name) in names.iter().enumerate() {
            let at = m + turn(stop(i, n)) * 21.0;
            let pts: &[(f32, f32)] = match *name {
                "~saw" => &[(-5.0, 3.0), (4.0, -3.0), (4.0, 3.0)],
                "~fall" => &[(-4.0, 3.0), (-4.0, -3.0), (5.0, 3.0)],
                "~square" => &[(-5.0, 3.0), (-5.0, -3.0), (0.0, -3.0), (0.0, 3.0), (5.0, 3.0)],
                _ => &[(-5.0, 3.0), (0.0, -3.0), (5.0, 3.0)],
            };
            p.p.add(Shape::line(pts.iter().map(|(x, y)| p.at(at + vec2(*x, *y))).collect(), Stroke::new(1.3 * p.s, p.ink())));
        }
    } else {
        for i in 0..=10 {
            let d = turn(i as f32 / 10.0);
            p.line(m + d * (KNOB + 1.5), m + d * (KNOB + 4.0), 0.9, p.ink());
            text(p, m + d * (KNOB + 8.0), Align2::CENTER_CENTER, &i.to_string(), 5.2, p.ink());
        }
    }
    let to = |v: f32| turn(rotary.map_or(v, |n| 0.2 + 0.6 * v * (n.len() > 1) as u8 as f32));
    if let Some(g) = ghost { p.line(m + to(g) * (KNOB - 1.0), m + to(g) * (KNOB + 6.0), 2.4, AMBER) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 4.0, 8.0, 150);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.disc(m, KNOB, g(0x46), g(0x08));
    for i in 0..24 {
        let t = std::f32::consts::TAU * i as f32 / 24.0;
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (KNOB - 3.0), m + d * (KNOB - 0.3), 1.0, shade(170));
    }
    p.disc(m, KNOB - 3.4, g(0x3a), g(0x16));
    p.line(m + to(v) * 4.0, m + to(v) * (KNOB - 0.5), 1.9, PALE);
}

/// A thick frame, broken by its title at the top or, for a lower one, at the foot.
fn frame_box(p: &Pen, r: Rect, title: &str, blue: Color32) {
    p.edge(r, 6.0, 2.2, p.ink());
    if title.is_empty() { return }
    let y = if r.min.y < 150.0 { r.min.y + 1.1 } else { r.max.y - 1.1 };
    let wide = p.p.layout_no_wrap(title.into(), FontId::new(8.6 * p.s, moulded::lettering()), blue).size().x / p.s;
    p.fill(Rect::from_center_size(pos2(r.center().x, y), vec2(wide + 10.0, 5.0)), 0.0, blue);
    text(p, pos2(r.center().x, y), Align2::CENTER_CENTER, title, 8.6, p.ink());
}

/// A dished key.
fn button(p: &Pen, r: Rect, hot: bool, down: bool) {
    p.fill(r.translate(vec2(0.0, 2.0)), 3.0, shade(220));
    let c = mix(CAP, Color32::BLACK, if down { 0.28 } else if hot { 0.0 } else { 0.07 });
    p.fill(r, 3.0, mix(c, Color32::BLACK, 0.3));
    let top = Rect::from_min_max(r.min + vec2(2.5, 1.5), r.max - vec2(2.5, 5.0));
    p.grad(top, &[(0.0, mix(c, Color32::BLACK, 0.16)), (0.35, c), (1.0, mix(c, Color32::WHITE, 0.35))]);
}

fn lcd(p: &Pen, lines: &[String; 2], cursor: (usize, usize, usize)) {
    let bezel = LCD.expand2(vec2(9.0, 7.0));
    p.shadow(bezel, 3.0, 2.0, 5.0, 130);
    p.fill(bezel, 3.0, Color32::from_gray(0x70));
    p.grad(bezel.shrink(1.0), &[(0.0, Color32::from_gray(0xe0)), (0.5, Color32::from_gray(0xb8)), (1.0, Color32::from_gray(0x94))]);
    p.fill(LCD.expand(1.5), 1.0, Color32::from_gray(0x20));
    p.grad(LCD, &[(0.0, mix(GLASS, Color32::BLACK, 0.2)), (0.25, GLASS), (1.0, mix(GLASS, Color32::WHITE, 0.14))]);
    let cell = (LCD.width() - 8.0) / 40.0;
    let ink = Color32::from_rgb(0x1a, 0x22, 0x10);
    for (row, line) in lines.iter().enumerate() {
        let y = LCD.min.y + LCD.height() * (0.29 + 0.43 * row as f32);
        for (i, c) in line.chars().enumerate() {
            let x = LCD.min.x + 4.0 + (i as f32 + 0.5) * cell;
            p.fill(Rect::from_center_size(pos2(x, y), vec2(cell - 1.0, 16.0)), 0.0, shade(9));
            p.p.text(p.at(pos2(x, y)), Align2::CENTER_CENTER, c, FontId::monospace(13.0 * p.s), ink);
        }
        if row == cursor.0 {
            let x = LCD.min.x + 4.0 + cursor.1 as f32 * cell;
            p.fill(Rect::from_min_size(pos2(x, y + 8.0), vec2(cursor.2 as f32 * cell - 1.0, 1.8)), 0.0, ink);
        }
    }
    p.grad(Rect::from_min_size(LCD.min, vec2(LCD.width(), 5.0)), &[(0.0, shade(70)), (1.0, shade(0))]);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, k: &Keypad, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) {
    let ink = p.ink();
    let (top, bottom) = (def.style.top, def.style.bottom);
    let blue = |y: f32| mix(top, bottom, ((y - LID) / (PANEL - LID)).clamp(0.0, 1.0));
    let open = l.size.y > CASE;

    // the case, and its lid leaning back over the panel
    p.fill(Rect::from_min_max(Pos2::ZERO, pos2(W, CASE)), 0.0, NIGHT);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(W, LID)), &[(0.0, Color32::from_rgb(0x34, 0x39, 0x46)), (0.1, Color32::from_rgb(0x22, 0x26, 0x31)), (1.0, Color32::from_rgb(0x12, 0x14, 0x1b))]);
    text(p, pos2(30.0, 24.0), Align2::LEFT_CENTER, def.tagline, 11.0, Color32::from_gray(0xa8));
    super::display(p, l, ps, sh, v, preset, 0x46);

    let face = Rect::from_min_max(pos2(SIDE, LID), pos2(W - SIDE, PANEL));
    p.grad(face, &[(0.0, top), (1.0, bottom)]);
    p.grad(Rect::from_min_size(face.min, vec2(face.width(), 9.0)), &[(0.0, shade(150)), (1.0, shade(0))]);
    p.line(face.left_bottom(), face.right_bottom(), 1.5, shade(140));
    p.line(pos2(HALVES, LID + 14.0), pos2(HALVES, PANEL - 10.0), 2.2, ink);
    for (x, t) in [((SIDE + HALVES) / 2.0, "MULTIPLE FUNCTION ANALOG CONTROL PANEL"), ((HALVES + W - SIDE) / 2.0, "MULTIPLE FUNCTION DIGITAL CONTROL PANEL")] {
        text(p, pos2(x, LID + 13.0), Align2::CENTER_CENTER, t, 9.6, ink);
    }

    for (r, title, accent) in l.sections.iter().filter(|s| s.0.width() > 2.0) {
        if r.min.y < PANEL { frame_box(p, *r, title, blue(if r.min.y < 150.0 { r.min.y } else { r.max.y })) } else { drawer_box(p, *r, title, *accent) }
    }
    for [x0, y0, x1, y1] in &l.rules { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 1.4, ink) }
    for (x, y, t) in &l.prints {
        for (i, line) in t.split('\n').enumerate() { text(p, pos2(*x, y + 9.0 * i as f32), Align2::CENTER_CENTER, line, 7.0, ink); }
    }

    // which group the knobs belong to, and whether the drawer is out
    let group = k.shown_group(ps);
    for (i, (t, on)) in [("GROUP A", group == 0), ("GROUP B", group == 1), ("SECOND\nPANEL", open)].into_iter().enumerate() {
        let y = 222.0 + 32.0 * i as f32;
        p.led(pos2(505.0, y), on, RED);
        let n = t.split('\n').count() as f32;
        for (j, line) in t.split('\n').enumerate() { text(p, pos2(515.0, y + 8.0 * (j as f32 - (n - 1.0) / 2.0)), Align2::LEFT_CENTER, line, 7.0, ink); }
    }

    for Legend(x, y, title, lines) in k.legends {
        text(p, pos2(*x, *y), Align2::LEFT_CENTER, title, 7.8, ink);
        p.line(pos2(*x, y + 6.0), pos2(*x + 132.0, y + 6.0), 1.2, ink);
        for (i, line) in lines.iter().enumerate() { text(p, pos2(*x, y + 14.0 + 9.4 * i as f32), Align2::LEFT_CENTER, line, 7.0, ink); }
    }
    let (lines, cursor) = k.display(&v.pad, ps, library, preset);
    lcd(p, &lines, cursor);

    // the keys in their well, and the two rows that choose what is shown
    let hot = |part: Part| v.hover == Some(Hit::Keypad(part));
    let down = |part: Part| v.drag.as_ref().is_some_and(|d| d.hit == Hit::Keypad(part));
    p.fill(WELL.translate(vec2(0.0, 1.0)), 4.0, shine(50));
    p.fill(WELL, 4.0, Color32::from_gray(0x0c));
    let keys = Rect::from_min_max(place(Part::Page(0)).min - vec2(5.0, 5.0), place(Part::Page(4)).max + vec2(5.0, 6.0));
    for r in [keys, keys.translate(vec2(0.0, 58.0))] {
        p.fill(r.translate(vec2(0.0, 1.0)), 4.0, shine(50));
        p.fill(r, 4.0, Color32::from_gray(0x0c));
    }
    for part in Part::all() {
        let r = place(part);
        button(p, r, hot(part), down(part));
        let dark = Color32::from_gray(0x18);
        let m = r.center() - vec2(0.0, 2.0);
        let above = |t: &str| fitted(p, pos2(r.center().x, r.min.y - 10.5), t, 6.6, 42.0, ink);
        match part {
            Part::Digit(n) => { text(p, m, Align2::CENTER_CENTER, &n.to_string(), 14.0, dark); }
            Part::Left | Part::Right => {
                let d = if part == Part::Left { -1.0 } else { 1.0 };
                p.line(m - vec2(6.0 * d, 0.0), m + vec2(4.0 * d, 0.0), 1.8, dark);
                p.p.add(Shape::convex_polygon([vec2(7.0 * d, 0.0), vec2(1.0 * d, -4.0), vec2(1.0 * d, 4.0)].map(|q| p.at(m + q)).to_vec(), dark, Stroke::NONE));
            }
            Part::Page(n) => {
                if v.pad.page == n as usize { p.fill(Rect::from_center_size(m, vec2(12.0, 3.0)), 1.0, dark) }
                above(["PROGRAM", "DIGITAL", "TUNING", "ANALOG", "SEQUENCE"][n as usize]);
            }
            Part::Group => above("GROUP"),
            Part::Transfer => above("DATAT."),
            Part::Keyboard => above("KEYB."),
            Part::Drawer => above("PANEL"),
            Part::Run => {
                above("RUN/STOP");
                if ps[k.run].value() > 0.5 { p.fill(Rect::from_center_size(m, vec2(12.0, 3.0)), 1.0, RED) }
            }
        }
    }
    text(p, pos2(1159.0, 141.0), Align2::CENTER_CENTER, "DISPLAY-SELECT", 7.8, ink);

    // our own nameplate
    p.fill(PLATE.translate(vec2(0.0, 1.0)), 4.0, shade(90));
    p.fill(PLATE, 4.0, ink);
    p.fill(PLATE.shrink(2.4), 3.0, blue(300.0));
    p.print(PLATE.center(), &def.name.to_uppercase(), 19.0, ink);

    if open { drawer(p, l, ps, sh, ink) }
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect, 4.0, AMBER.gamma_multiply(0.5)) }
        if c.kind == Kind::Value {
            digital::value(p, c, &q.text(q.value()), q.value(), sh.ghost(c.index), hot);
        } else {
            knob(p, c, q.value(), sh.ghost(c.index), hot);
            let n = c.label.split('\n').count() as f32;
            for (i, line) in c.label.split('\n').enumerate() {
                fitted(p, pos2(c.x, middle(c).y + 31.0 + 8.0 * i as f32 - 2.0 * (n - 1.0)), line, 7.2, 52.0, ink);
            }
        }
    }

    // the wheels' block and the keys
    let bed = Rect::from_min_max(pos2(SIDE, PANEL + 4.0), pos2(W - SIDE, CASE));
    p.fill(bed, 0.0, Color32::from_gray(0x08));
    let block = Rect::from_min_max(bed.min, pos2(l.keys[0].1.min.x - 4.0, CASE));
    p.grad(block, &[(0.0, Color32::from_gray(0x2a)), (0.05, Color32::from_gray(0x1c)), (1.0, Color32::from_gray(0x12))]);
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, b) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, *b, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(l.keys[0].1.min.x, PANEL + 4.0), vec2(W - SIDE - l.keys[0].1.min.x, 15.0)), &[(0.0, shade(230)), (1.0, shade(0))]);
    for (i, (r, name)) in l.wheels.iter().zip(["BEND", "MOD"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        text(p, pos2(r.center().x, r.max.y + 14.0), Align2::CENTER_CENTER, name, 7.0, Color32::from_gray(0xb0));
    }
    for x in [0.0, W - SIDE] {
        p.grad(Rect::from_min_max(pos2(x, 0.0), pos2(x + SIDE, CASE)), &[(0.0, Color32::from_rgb(0x30, 0x35, 0x42)), (1.0, Color32::from_rgb(0x12, 0x14, 0x1b))]);
    }
    for x in [SIDE, W - SIDE] { p.line(pos2(x, LID), pos2(x, CASE), 1.4, shade(180)) }
}

fn drawer_box(p: &Pen, r: Rect, title: &str, accent: Color32) {
    p.fill(r.translate(vec2(0.0, 1.0)), 4.0, shine(20));
    p.fill(r, 4.0, Color32::from_rgb(0x12, 0x1c, 0x38));
    p.edge(r, 4.0, 1.2, accent.gamma_multiply(0.75));
    text(p, r.min + vec2(9.0, 11.0), Align2::LEFT_CENTER, title, 8.6, PALE);
}
fn drawer(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, ink: Color32) {
    let r = Rect::from_min_max(pos2(0.0, CASE), pos2(W, l.size.y));
    p.grad(r, &[(0.0, Color32::from_rgb(0x22, 0x38, 0x72)), (1.0, Color32::from_rgb(0x1a, 0x2c, 0x5c))]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 10.0)), &[(0.0, shade(230)), (1.0, shade(0))]);
    for (r, title, accent) in l.sections.iter().filter(|s| s.0.min.y > CASE) { drawer_box(p, *r, title, *accent) }
    let _ = ink;
    for (rect, draw) in &l.figures { draw(&figure::Sketch { pen: p, ps, rect: *rect, readings: sh.readings() }) }
}
