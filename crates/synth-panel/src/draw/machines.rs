//! The machines look: two drum machines in cases of one size, of which the panel shows the one that is chosen. `one` is a black case with blue lines
//! between dark wooden ends, with a fader and two trimmers for each voice card over columns of buttons; `two` is a brown one between pale ends, with
//! its buttons at the left and a mixer at the right, all in salmon print. Both have the pattern's sixteen lamps along the front and the drawer below.
use super::*;
use crate::grid::STEPS;
use crate::machines::{Machines, PADS, Part, UPPER};

mod one;
mod two;

const W: f32 = 1240.0;
/// Where the case ends and the drawer begins.
const CASE: f32 = 690.0;
/// The lamps along the front, over the drawer's columns: the first, from one to the next, and their height.
const STEP_X: (f32, f32) = (178.0, 55.0);
const LAMP_Y: f32 = 668.0;
const ROW_Y: f32 = 738.0;
const ROW_H: f32 = 17.0;
/// What is right of the drawer's rows.
const ASIDE: f32 = 1042.0;
/// The switch between the machines, and its button beside it; at the same place on both.
const SWITCH: Vec2 = vec2(92.0, 28.0);

/// What the two print and light with.
struct Colours {
    print: Color32,
    /// A box or button's ground, and an unlit cell of the drawer.
    box_: Color32,
    cell: Color32,
    /// The drawer, and the strip along the front.
    ground: Color32,
    stroke: [Color32; 2],
}
const LAMP: Color32 = Color32::from_rgb(0xff, 0x33, 0x22);
const COLOURS: [Colours; 2] = [
    Colours {
        print: Color32::from_rgb(0xe9, 0xe6, 0xdc), box_: Color32::from_rgb(0x1d, 0x20, 0x1d), cell: Color32::from_rgb(0x33, 0x38, 0x34), ground: Color32::from_rgb(0x14, 0x16, 0x14),
        stroke: [Color32::from_rgb(0x2f, 0xa6, 0xe0), Color32::from_rgb(0xe9, 0xe6, 0xdc)],
    },
    Colours {
        print: Color32::from_rgb(0xf2, 0x83, 0x67), box_: Color32::from_rgb(0x0a, 0x09, 0x0a), cell: Color32::from_rgb(0x38, 0x31, 0x38), ground: Color32::from_rgb(0x14, 0x11, 0x14),
        stroke: [Color32::from_rgb(0xf2, 0x83, 0x67), Color32::from_rgb(0xf6, 0xc9, 0x9a)],
    },
];

/// Laid out for a panel of 1240 by 690. Every control has a place of its own, in a section for each machine (`Section::when`): on the first `Fader`s,
/// `Tuning` for its trimmers, `Value`s as buttons with the value on them; on the second `Slider`s for volumes, `Centred` ones for pans, `Knob`s,
/// `Silver` for tempo and volume, `Choice`s as rows of lamps. On both a `Slide` as the switch between them, a `Cap` that starts and stops, a `Pad`,
/// and in the drawer `Steps`. The buttons that play and write are not parameters; what they do is in the `Machines`. `Section::light` is lit while the
/// pattern runs, and the engine's first reading is the pattern that plays, from 0.
pub(crate) const fn style(m: &'static Machines) -> Style {
    Style { top: Color32::from_rgb(0x2a, 0x2d, 0x29), bottom: Color32::from_rgb(0x22, 0x25, 0x21), ink: COLOURS[0].print, look: Look::Machines(m) }
}

pub(crate) fn frame(side: usize) -> Frame {
    let nowhere = Rect::from_min_size(pos2(-100.0, -100.0), Vec2::ZERO);
    Frame {
        rows: Rect::from_min_max(pos2(42.0, 112.0), pos2(W - 42.0, 640.0)),
        keys: nowhere,
        range: (36, 36),
        black_h: 0.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: if side == 0 { Rect::from_min_size(pos2(842.0, 136.0), vec2(348.0, 44.0)) } else { Rect::from_min_size(pos2(880.0, 91.0), vec2(266.0, 40.0)) },
        effects: Rect::from_min_size(pos2(850.0, 38.0), vec2(92.0, 28.0)),
        list: Rect::from_min_max(pos2(46.0, if side == 0 { 198.0 } else { 150.0 }), pos2(W - 46.0, 640.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Fader => vec2(58.0, 200.0),
        Kind::Slider(..) => vec2(30.0, 126.0),
        Kind::Centred => vec2(30.0, 70.0),
        Kind::Tuning => vec2(32.0, 32.0),
        Kind::Silver(_) => Vec2::splat(56.0),
        Kind::Slide(_) => SWITCH,
        Kind::Choice(n) => vec2(two::LAMPS[(n.len() == 4) as usize] * n.len() as f32, 40.0),
        Kind::Cap(_) => vec2(78.0, 78.0),
        Kind::Value | Kind::Pad(_) => vec2(46.0, 42.0),
        Kind::Steps => vec2(STEP_X.1 * STEPS as f32, ROW_H),
        _ => vec2(44.0, 44.0),
    }
}
/// How far a fader goes from end to end, by the room it has.
pub fn travel(r: Rect) -> f32 {
    if r.height() > 150.0 { one::TRAVEL } else if r.height() > 100.0 { two::VOLUME } else { two::PAN }
}

/// Where a button is that isn't a parameter, if this machine has it.
pub fn place(part: Part, side: usize) -> Option<Rect> {
    let at = |x: f32, y: f32, w: f32, h: f32| Some(Rect::from_center_size(pos2(x, y), vec2(w, h)));
    match part {
        Part::Clear => at(1122.0, 1036.0, 92.0, 26.0),
        Part::Drawer => at(1127.0, LAMP_Y, 118.0, 28.0),
        Part::Step(n) => at(STEP_X.0 + STEP_X.1 * n as f32, LAMP_Y, 34.0, 28.0),
        Part::Row(n) => at(86.0, ROW_Y + ROW_H * (n as f32 + 0.5), 122.0, ROW_H - 2.0),
        _ if side == 0 => one::place(part),
        _ => two::place(part),
    }
}

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    let n = steps?.max(1);
    let share = |n: usize| (((at.x - c.rect.min.x) / c.rect.width() * n as f32) as usize).min(n - 1);
    match c.kind {
        Kind::Slide(names) => Some(names[share(names.len())].1 as f32 / n as f32),
        Kind::Choice(names) if !dragging => Some(names[share(names.len())].1 as f32 / n as f32),
        // a click goes on to the next, and from the last to the first
        Kind::Value if !dragging && n < 8 => Some(((now * n as f32).round() as usize + 1) as f32 % (n + 1) as f32 / n as f32),
        Kind::Steps if !dragging => Some(crate::grid::flipped(now, share(STEPS))),
        _ => None,
    }
}

fn text(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) -> f32 {
    p.bold(at, Align2::CENTER_CENTER, t, size, c)
}
/// Print of one or two lines below a control, the first of them centred here.
fn below(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) {
    for (i, t) in t.split('\n').enumerate() { text(p, at + vec2(0.0, (size + 1.5) * i as f32), &t.to_uppercase(), size, c); }
}
/// Red letters in a dark window, smaller if they would not fit.
fn digits(p: &Pen, r: Rect, a: Align2, t: &str, size: f32) {
    let font = |size: f32| FontId::monospace(size * p.s);
    let wide = p.p.layout_no_wrap(t.into(), font(size), LAMP).size().x / p.s;
    let at = match a.x() { egui::Align::Min => pos2(r.min.x + 10.0, r.center().y), _ => r.center() };
    p.p.text(p.at(at), a, t, font(size * ((r.width() - 16.0) / wide).min(1.0)), LAMP);
}
fn window(p: &Pen, r: Rect, edge: Option<Color32>) {
    p.fill(r.expand(1.0), 4.0, Color32::from_gray(0x04));
    p.grad(r, &[(0.0, Color32::from_rgb(0x12, 0x03, 0x02)), (1.0, Color32::from_rgb(0x22, 0x07, 0x05))]);
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + r.height() * 0.45)), &[(0.0, shine(20)), (1.0, shine(5))]);
    if let Some(c) = edge { p.edge(r.expand(1.5), 4.0, 1.4, c) }
}
/// The display: the patch with its number, or what a button waits for.
#[allow(clippy::too_many_arguments)]
fn says(p: &Pen, m: &Machines, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) {
    let asks = m.status(&v.drums, ps).filter(|_| sh.learning().is_none());
    let t = asks.unwrap_or_else(|| {
        let numbered = library.all().iter().position(|x| x.name == preset || preset.is_empty() && x.name == "Init").map(|n| format!("{n:02} {}", if preset.is_empty() { "Init" } else { preset }));
        shown(ps, sh, numbered.as_deref().unwrap_or(preset))
    });
    digits(p, l.display, Align2::LEFT_CENTER, &t.to_uppercase(), if l.side == 0 { 22.0 } else { 18.0 });
}
/// A square push button: a dark plastic cap in a black well.
fn cap(p: &Pen, r: Rect, c: Color32, hot: bool, down: bool) -> Rect {
    p.fill(r, 4.0, Color32::from_gray(0x06));
    let face = Rect::from_min_max(r.min + vec2(4.0, if down { 5.0 } else { 3.0 }), r.max - vec2(4.0, if down { 4.0 } else { 7.0 }));
    let c = if hot { mix(c, Color32::WHITE, 0.14) } else { c };
    p.fill(face.translate(vec2(0.0, if down { 1.0 } else { 3.5 })), 3.0, mix(c, Color32::BLACK, 0.6));
    p.fill(face, 3.0, mix(c, Color32::WHITE, 0.22));
    p.grad(face.shrink(1.0), &[(0.0, mix(c, Color32::WHITE, 0.14)), (0.2, c), (1.0, mix(c, Color32::BLACK, 0.22))]);
    face
}
/// The same with a value on it.
fn valued(p: &Pen, r: Rect, c: Color32, hot: bool, value: &str, ink: Color32) {
    let face = cap(p, r, c, hot, false);
    let size = (10.5f32).min(10.5 * (face.width() - 3.0) / (p.p.layout_no_wrap(value.into(), FontId::new(10.5 * p.s, moulded::lettering()), ink).size().x / p.s));
    text(p, face.center(), value, size, ink);
}
/// What a button with a value says: as short as it can be.
fn short(p: &P1, v: f32) -> String {
    p.text(v).trim_end_matches(" BPM").to_uppercase()
}
fn lamp(p: &Pen, at: Pos2, on: bool) {
    if on { for (r, a) in [(11.0, 0.12), (8.0, 0.25)] { p.p.circle_filled(p.at(at), r * p.s, LAMP.gamma_multiply(a)); } }
    p.disc(at, 5.2, Color32::from_gray(0x0a), Color32::from_gray(0x48));
    let core = if on { LAMP } else { Color32::from_rgb(0x46, 0x12, 0x10) };
    p.disc(at, 4.2, mix(core, Color32::WHITE, if on { 0.5 } else { 0.16 }), core);
}
/// Which way a pointer looks, clockwise from the lower left.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// A small round thing with a slot for a screwdriver.
fn trimmer(p: &Pen, m: Pos2, r: f32, v: f32, ghost: Option<f32>, hot: bool) {
    p.disc(m, r, Color32::from_gray(0x10), Color32::from_gray(0x50));
    let c = Color32::from_rgb(0xd9, 0xd4, 0xc2);
    p.disc(m, r * 0.76, mix(c, Color32::WHITE, if hot { 0.7 } else { 0.35 }), mix(c, Color32::BLACK, 0.18));
    let d = turn(v);
    p.line(m - d * (r * 0.55), m + d * (r * 0.66), r * 0.2, Color32::from_gray(0x20));
    p.p.circle_filled(p.at(m + d * (r * 0.62)), r * 0.13 * p.s, LAMP);
    if let Some(g) = ghost { p.line(m + turn(g) * r, m + turn(g) * (r + 5.0), 2.4, AMBER) }
}
/// A fader's slot and its black cap with a white line; `x` is its middle and `y` where the ends of its travel are, top first.
fn slider(p: &Pen, x: f32, y: (f32, f32), size: Vec2, v: f32, ghost: Option<f32>, hot: bool) {
    let slot = Rect::from_min_max(pos2(x - 2.8, y.0 - size.y / 2.0), pos2(x + 2.8, y.1 + size.y / 2.0));
    p.fill(slot.expand(1.0).translate(vec2(0.0, 0.8)), 3.0, shine(26));
    p.fill(slot, 2.5, Color32::from_gray(0x03));
    let at = |v: f32| y.1 + (y.0 - y.1) * v;
    if let Some(g) = ghost { p.line(pos2(x - size.x * 0.7, at(g)), pos2(x + size.x * 0.7, at(g)), 2.0, AMBER) }
    let r = Rect::from_center_size(pos2(x, at(v)), size);
    p.shadow(r, 3.0, 3.0, 6.0, 170);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.fill(r, 2.5, g(0x0a));
    p.grad(r.shrink(1.0), &[(0.0, g(0x52)), (0.12, g(0x30)), (0.46, g(0x16)), (0.54, g(0x16)), (0.88, g(0x2c)), (1.0, g(0x10))]);
    p.line(pos2(r.min.x + 0.5, r.center().y), pos2(r.max.x - 0.5, r.center().y), (size.y * 0.09).max(1.7), Color32::from_rgb(0xf4, 0xf1, 0xe6));
}
/// A board standing on end, with its grain.
fn cheek(p: &Pen, r: Rect, c: Color32, dark: u8) {
    p.grad(r, &[(0.0, mix(c, Color32::WHITE, 0.10)), (0.03, c), (0.97, mix(c, Color32::BLACK, 0.14)), (1.0, mix(c, Color32::BLACK, 0.5))]);
    let mut rnd = synth_noise(r.min.x as u32 + 5);
    let n = r.width() as usize;
    for i in 0..n {
        let x = r.min.x + r.width() * (i as f32 + rnd()) / n as f32;
        let (wide, at) = (0.6 + 2.2 * rnd(), 6.0 * rnd());
        let c = if rnd() > 0.3 { shade((dark as f32 * rnd()) as u8) } else { shine((24.0 * rnd()) as u8) };
        let pts: Vec<Pos2> = (0..=24).map(|k| {
            let t = k as f32 / 24.0;
            p.at(pos2((x + wide * (at + 4.0 * t).sin()).clamp(r.min.x, r.max.x), r.min.y + r.height() * t))
        }).collect();
        p.p.add(Shape::line(pts, Stroke::new((0.4 + 0.9 * rnd()) * p.s, c)));
    }
}
/// The switch between the machines: two numbers, and a light plate behind the one that is there.
fn switch(p: &Pen, c: &Placed, v: f32, ghost: bool, hot: bool, ink: &Colours) {
    let r = Rect::from_center_size(c.rect.center(), SWITCH);
    text(p, pos2(r.center().x, r.min.y - 10.0), "MACHINE", 9.0, ink.print);
    p.fill(r, 4.0, Color32::from_gray(if hot { 0x20 } else { 0x0a }));
    p.edge(r, 4.0, 1.2, if ghost { AMBER } else { ink.print });
    let half = |i: usize| Rect::from_min_size(r.min + vec2(4.0 + 42.0 * i as f32, 4.0), vec2(42.0, 20.0));
    let on = (v > 0.5) as usize;
    p.fill(half(on), 3.0, ink.print);
    for i in 0..2 { text(p, half(i).center(), ["1", "2"][i], 13.0, if i == on { Color32::from_gray(0x12) } else { ink.print }); }
}
fn frame_button(p: &Pen, r: Rect, t: &str, ink: &Colours, hot: bool) {
    p.fill(r, 4.0, if hot { mix(ink.box_, Color32::WHITE, 0.16) } else { ink.box_ });
    p.edge(r, 4.0, 1.2, ink.print);
    text(p, r.center(), t, 9.6, ink.print);
}

/// The strip along the front: which steps the chosen drum has and which one plays. A lamp is also the button for its step.
fn front(p: &Pen, m: &Machines, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let ink = &COLOURS[l.side];
    let (len, plays) = (m.len(ps), sh.step.load(Relaxed) as usize);
    let right = STEP_X.0 - 26.0;
    p.bold(pos2(right, LAMP_Y - 6.0), Align2::RIGHT_CENTER, &m.part_names[m.part(ps)].to_uppercase(), 9.0, ink.print.gamma_multiply(0.8));
    p.bold(pos2(right, LAMP_Y + 6.0), Align2::RIGHT_CENTER, &m.name(l.side, v.drums.row).0.to_uppercase(), 10.5, ink.print);
    for i in 0..STEPS {
        let at = pos2(STEP_X.0 + STEP_X.1 * i as f32, LAMP_Y);
        if v.hover == Some(Hit::Machines(Part::Step(i as u8))) { p.p.circle_filled(p.at(at), 11.0 * p.s, shine(40)); }
        if i == plays { p.p.circle_stroke(p.at(at), 8.5 * p.s, Stroke::new(1.8 * p.s, ink.print)); }
        lamp(p, at, m.has(ps, v.drums.row, i));
        text(p, at + vec2(17.0, 0.0), &(i + 1).to_string(), if i % 4 == 0 { 9.5 } else { 7.6 }, ink.print.gamma_multiply(if i < len { 1.0 } else { 0.35 }));
    }
    let open = l.size.y > CASE;
    if let Some(r) = place(Part::Drawer, l.side) { frame_button(p, r, if open { "CLOSE PATTERN" } else { "OPEN PATTERN" }, ink, v.hover == Some(Hit::Machines(Part::Drawer))) }
}

fn drawer(p: &Pen, m: &Machines, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let ink = &COLOURS[l.side];
    let r = Rect::from_min_max(pos2(0.0, CASE), l.size.to_pos2());
    p.grad(r, &[(0.0, mix(ink.ground, Color32::BLACK, 0.3)), (1.0, mix(ink.ground, Color32::WHITE, 0.05))]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 9.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    let (len, plays) = (m.len(ps), sh.step.load(Relaxed) as usize);
    let x = |i: usize| STEP_X.0 + STEP_X.1 * i as f32;
    p.bold(pos2(26.0, ROW_Y - 20.0), Align2::LEFT_CENTER, &m.part_names[m.part(ps)].to_uppercase(), 13.0, ink.print);
    for i in 0..STEPS {
        if i == plays { p.fill(Rect::from_center_size(pos2(x(i), ROW_Y - 14.0), vec2(24.0, 14.0)), 2.0, LAMP) }
        text(p, pos2(x(i), ROW_Y - 14.0), &(i + 1).to_string(), 9.4, if i == plays { Color32::WHITE } else { ink.print.gamma_multiply(if i < len { 1.0 } else { 0.35 }) });
    }
    for (row, c) in l.controls.iter().filter(|c| c.kind == Kind::Steps).enumerate() {
        let _own = p.own(c);
        if sh.learning() == Some(c.index) { p.fill(c.rect, 2.0, AMBER.gamma_multiply(0.7)) }
        let hot = v.hover == Some(Hit::Control(c.index));
        let (name, has) = m.name(l.side, row);
        let chosen = row == v.drums.row;
        if let Some(r) = place(Part::Row(row as u8), l.side) {
            let over = v.hover == Some(Hit::Machines(Part::Row(row as u8)));
            p.fill(r, 2.0, if chosen { ink.print } else { mix(ink.box_, Color32::WHITE, if over { 0.25 } else { 0.10 }) });
            p.bold(pos2(r.min.x + 7.0, r.center().y), Align2::LEFT_CENTER, &name.to_uppercase(), 9.6, if chosen { Color32::from_gray(0x12) } else { ink.print.gamma_multiply(if has { 1.0 } else { 0.4 }) });
        }
        for i in 0..STEPS {
            let cell = Rect::from_center_size(pos2(x(i), c.rect.center().y), vec2(STEP_X.1 - 3.0, ROW_H - 2.5));
            let on = m.has(ps, row, i);
            let colour = if on { ink.stroke[(row == 0) as usize] } else { mix(ink.cell, Color32::WHITE, if hot { 0.10 } else if i / 4 % 2 == 0 { 0.06 } else { 0.0 }) };
            // beyond the last step, or a drum this machine doesn't have
            let faint = if i >= len { 0.65 } else if !has { 0.45 } else { 0.0 };
            p.fill(cell, 2.0, mix(colour, ink.ground, faint));
            if i == plays { p.edge(cell, 2.0, 1.2, Color32::from_white_alpha(if on { 255 } else { 90 })) }
        }
    }
    let foot = m.rows[l.side].iter().position(|n| n.is_empty()).map(|_| ["", "The dim rows are drums that", "only the other machine has."]);
    for (i, t) in ["Click a cell to put a stroke in", "or take it out. A name plays", "the drum and chooses it for the", "lamps along the front.", "", "Strokes under an accent", "are louder."].into_iter().chain(foot.into_iter().flatten()).enumerate() {
        p.bold(pos2(ASIDE, ROW_Y + 12.0 + 14.0 * i as f32), Align2::LEFT_CENTER, t, 9.6, ink.print.gamma_multiply(0.85));
    }
    if let Some(r) = place(Part::Clear, l.side) {
        text(p, r.center() - vec2(0.0, 23.0), if v.drums.sure { "ONCE MORE TO EMPTY IT" } else { "EMPTIES THE PATTERN" }, 8.6, if v.drums.sure { LAMP } else { ink.print.gamma_multiply(0.7) });
        frame_button(p, r, "CLEAR", ink, v.hover == Some(Hit::Machines(Part::Clear)));
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, m: &Machines, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) {
    if l.side == 0 { one::case(p, def, l) } else { two::case(p, def, l) }
    for c in l.controls.iter().filter(|c| c.rect.min.y < CASE) {
        let _own = p.own(c);
        let r = c.rect.shrink(1.0);
        if sh.learning() == Some(c.index) { p.fill(r, 6.0, AMBER.gamma_multiply(0.6)) }
        let (at, ghost, hot) = (ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        match c.kind {
            Kind::Slide(_) => switch(p, c, at, ghost.is_some(), hot, &COLOURS[l.side]),
            _ if l.side == 0 => one::control(p, c, &ps[c.index], at, ghost, hot, sh),
            _ => two::control(p, c, &ps[c.index], at, ghost, hot, sh),
        }
    }
    if l.side == 0 { one::buttons(p, m, sh, v) } else { two::buttons(p, m, ps, sh, v) }
    says(p, m, l, ps, sh, v, preset, library);
    front(p, m, l, ps, sh, v);
    if l.size.y > CASE { drawer(p, m, l, ps, sh, v) }
}
