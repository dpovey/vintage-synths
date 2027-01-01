//! The upright look: a walnut case with a black panel standing up behind the keys, white lines between its sections and
//! their titles in large thin capitals along the foot, knobs with turned metal tops, pointer knobs for ranges and
//! waveforms, coloured rocker switches, and two tall wheels on a plate left of the keys.
use super::*;

pub const FONTS: [(&str, &[u8]); 2] =
    [("jost", include_bytes!("../../fonts/Jost-Book.ttf")), ("jost medium", include_bytes!("../../fonts/Jost-Medium.ttf"))];

const SIDE: f32 = 26.0;
/// The panel, from the rail along its top to the ledge it stands on.
const TOP: f32 = 40.0;
/// From the ledge down to the window's foot.
const UNDER: f32 = 228.0;
const LEDGE: f32 = 22.0;
/// The plate with the wheels, and the bottom of the case.
const PLATE: f32 = 162.0;
const FRONT: f32 = 10.0;
/// Radius of the knobs' skirts.
const KNOB: f32 = 21.0;
const BIG: f32 = 25.0;
const POINTER: f32 = 19.0;
const ROCKER: Vec2 = vec2(46.0, 17.0);
/// Between a slide switch's positions.
const STEP: f32 = 19.0;

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    let foot = h - UNDER;
    let y = foot + LEDGE;
    Frame {
        rows: Rect::from_min_max(pos2(SIDE, TOP), pos2(w - SIDE, foot)),
        keys: Rect::from_min_max(pos2(SIDE + PLATE + 4.0, y + 4.0), pos2(w - SIDE - 2.0, h - FRONT - 2.0)),
        range: (29, 72),
        black_h: 112.0,
        bender: None,
        pads: Vec::new(),
        wheels: [45.0, 117.0].map(|x| Rect::from_min_size(pos2(SIDE + x - 9.0, y + 64.0), vec2(18.0, 106.0))).to_vec(),
        display: Rect::from_min_size(pos2(w - 340.0, 7.0), vec2(230.0, 25.0)),
        effects: Rect::from_min_size(pos2(w - 470.0, 8.0), vec2(84.0, 23.0)),
        list: Rect::from_min_max(pos2(SIDE + 8.0, TOP + 8.0), pos2(w - SIDE - 8.0, foot - 8.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::BigDial(_) => Vec2::splat(2.0 * BIG + 14.0),
        Kind::Rotary(_) => Vec2::splat(2.0 * POINTER + 40.0),
        Kind::Rocker(r) => if r.upright { vec2(ROCKER.y + 14.0, ROCKER.x + 12.0) } else { vec2(ROCKER.x + 8.0, ROCKER.y + 14.0) },
        Kind::Slide(names) => vec2(STEP * names.len() as f32 + 8.0, 27.0),
        _ => Vec2::splat(2.0 * KNOB + 14.0),
    }
}

/// Seven o'clock to five o'clock.
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// Position `i` of `n` on a pointer knob: the original's spacing, from nine o'clock to three.
fn turn(i: f32, n: usize) -> Vec2 {
    let a = (195.0 + 150.0 * i / (n as f32 - 1.0)).to_radians();
    vec2(a.cos(), a.sin())
}

/// The middle of a slide switch's position.
fn slide_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.rect.center().x + STEP * (i as f32 - (n as f32 - 1.0) / 2.0)
}

/// The value of the printed position the mouse points at, away from the knob itself.
pub fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    if let Kind::Slide(names) = c.kind {
        let i = (0..names.len()).min_by(|a, b| (at.x - slide_x(c, *a, names.len())).abs().total_cmp(&(at.x - slide_x(c, *b, names.len())).abs()))?;
        return Some(names[i].1 as f32 / (names.len() as f32 - 1.0));
    }
    let Kind::Rotary(names) = c.kind else { return None };
    let d = at - c.rect.center();
    if d.length() < POINTER || d.y > 14.0 { return None }
    let n = names.len();
    let i = (0..n).max_by(|&a, &b| turn(a as f32, n).dot(d).total_cmp(&turn(b as f32, n).dot(d)))?;
    Some(i as f32 / (n as f32 - 1.0))
}

impl Pen {
    /// Panel print in thin geometric capitals, twice a pixel apart so it is as heavy as silk screen.
    pub(super) fn thin(&self, at: Pos2, a: Align2, t: &str, size: f32, medium: bool) {
        self.thin_in(at, a, t, size, medium, self.ink());
    }
    /// The same in another colour. Gives its width.
    pub(super) fn thin_in(&self, at: Pos2, a: Align2, t: &str, size: f32, medium: bool, c: Color32) -> f32 {
        let font = FontId::new(size * self.s, egui::FontFamily::Name(FONTS[medium as usize].0.into()));
        let half = vec2(0.5 / self.p.ctx().pixels_per_point(), 0.0);
        [-half, half].map(|d| self.p.text(self.at(at) + d, a, t, font.clone(), c).width())[0] / self.s
    }
    /// Lines of print whose last one is centred at `foot`.
    pub(super) fn heading(&self, foot: Pos2, t: &str, size: f32) {
        let n = t.split('\n').count();
        for (i, line) in t.split('\n').enumerate() {
            self.thin(foot - vec2(0.0, (n - 1 - i) as f32 * size * 1.05), Align2::CENTER_CENTER, line, size, true);
        }
    }
}

/// Walnut with the grain along it.
pub(super) fn walnut(p: &Pen, r: Rect, lit: f32) {
    let k = |c: Color32| mix(c, Color32::WHITE, lit);
    let (a, b) = (k(Color32::from_rgb(0x6f, 0x46, 0x2a)), k(Color32::from_rgb(0x4b, 0x2c, 0x19)));
    let along = r.width() > r.height();
    if along { p.grad(r, &[(0.0, mix(a, Color32::WHITE, 0.14)), (0.08, a), (0.9, b), (1.0, mix(b, Color32::BLACK, 0.45))]) }
    else { p.grad(r, &[(0.0, a), (0.5, mix(a, b, 0.5)), (1.0, b)]) }
    let mut rnd = synth_noise((r.min.x * 3.0 + r.min.y * 7.0) as u32 + 11);
    let (long, across) = if along { (r.width(), r.height()) } else { (r.height(), r.width()) };
    let grain = Pen { p: p.p.with_clip_rect(Rect::from_min_max(p.at(r.min), p.at(r.max))), ..*p };
    for i in 0..(across * 1.1) as usize {
        let at = i as f32 / 1.1;
        let (amp, ph, len) = (0.3 + 1.7 * rnd(), 6.0 * rnd(), 2.0 + 4.0 * rnd());
        let c = if rnd() > 0.28 { shade(12 + (rnd() * 50.0) as u8) } else { shine(3 + (rnd() * 10.0) as u8) };
        let pts: Vec<Pos2> = (0..=60).map(|k| {
            let t = k as f32 / 60.0;
            let d = at + amp * (ph + t * len).sin() + 0.4 * (ph + t * 19.0).sin();
            p.at(if along { r.min + vec2(long * t, d) } else { r.min + vec2(d, long * t) })
        }).collect();
        grain.p.add(Shape::line(pts, Stroke::new((0.6 + 0.6 * rnd()) * p.s, c)));
    }
}

pub(super) fn metal(p: &Pen, c: Pos2, r: f32, k: u8) {
    p.disc(c, r, Color32::from_gray(0xee - k / 2), Color32::from_gray(0x8c + k));
    // turned metal: light catches it in two opposite wedges
    for i in 0..72 {
        let t = std::f32::consts::TAU * i as f32 / 72.0;
        let lit = (2.0 * t + 1.2).cos();
        let col = if lit > 0.0 { shine((lit * 90.0) as u8) } else { shade((-lit * 44.0) as u8) };
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * 1.2, c + d * (r - 0.8), r * 0.085, col);
    }
}

pub(super) fn dial(p: &Pen, c: Pos2, r: f32, marks: &[(f32, &str)], v: f32, ghost: Option<f32>, hot: bool) {
    for (at, text) in marks {
        let d = dir(*at);
        p.line(c + d * (r + 3.0), c + d * (r + 7.5), 1.1, p.ink());
        // print sits outside its tick: wide figures need more room at the sides
        let room = vec2(4.6 + 1.9 * text.chars().count() as f32, 5.6);
        p.thin(c + d * (r + 8.0) + d * room, Align2::CENTER_CENTER, text, 8.0, true);
    }
    if let Some(g) = ghost { p.line(c + dir(g) * (r + 1.0), c + dir(g) * (r + 8.5), 2.6, AMBER) }
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * r)), r, 6.0, 11.0, 210);
    let k = if hot { 0x14 } else { 0 };
    let g = |x: u8| Color32::from_gray(x + k);
    p.disc(c, r, g(0x52), g(0x06));
    // a scalloped grip
    for i in 0..18 {
        let t = std::f32::consts::TAU * i as f32 / 18.0;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * (r * 0.74), c + d * (r - 0.8), 1.7, shade(170));
        let d = vec2((t + 0.17).cos(), (t + 0.17).sin());
        p.line(c + d * (r * 0.76), c + d * (r - 1.0), 1.1, shine(22));
    }
    p.disc(c, r * 0.74, g(0x30), g(0x12));
    metal(p, c, r * 0.64, k);
    p.line(c + dir(v) * (r * 0.66), c + dir(v) * (r - 0.3), 2.2, Color32::from_gray(0xfa));
    p.line(c + dir(v) * (r * 0.2), c + dir(v) * (r * 0.62), 1.3, Color32::from_gray(0x20));
}

fn wave(p: &Pen, c: Pos2, name: &str) {
    let pts: &[(f32, f32)] = match name {
        "~tri" => &[(-4.5, 3.0), (0.0, -3.0), (4.5, 3.0)],
        "~shark" => &[(-4.5, 3.0), (-1.0, 0.5), (1.6, -3.4), (2.4, 3.0), (4.5, 3.0)],
        "~saw" => &[(-4.0, 3.0), (3.0, -3.0), (3.0, 3.0)],
        "~fall" => &[(-3.0, 3.0), (-3.0, -3.0), (4.0, 3.0)],
        "~square" => &[(-5.0, 3.0), (-2.5, 3.0), (-2.5, -3.0), (2.5, -3.0), (2.5, 3.0), (5.0, 3.0)],
        "~wide" => &[(-5.0, 3.0), (-3.0, 3.0), (-3.0, -3.0), (0.6, -3.0), (0.6, 3.0), (5.0, 3.0)],
        _ => &[(-5.0, 3.0), (-3.0, 3.0), (-3.0, -3.0), (-1.2, -3.0), (-1.2, 3.0), (5.0, 3.0)],
    };
    let pts = pts.iter().map(|(x, y)| p.at(c + vec2(*x, *y))).collect();
    p.p.add(Shape::line(pts, Stroke::new(1.1 * p.s, p.ink())));
}

fn rotary(p: &Pen, c: Pos2, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let n = names.len();
    let r = POINTER;
    for (i, name) in names.iter().enumerate() {
        let d = turn(i as f32, n);
        p.line(c + d * (r + 4.0), c + d * (r + 8.0), 1.1, p.ink());
        let at = c + d * (r + 8.0) + d * vec2(9.0, 7.0);
        if name.starts_with('~') { wave(p, at, name) } else { p.thin(at, Align2::CENTER_CENTER, name, 8.4, true) }
    }
    let last = n as f32 - 1.0;
    if let Some(g) = ghost { let d = turn(g * last, n); p.line(c + d * (r + 2.0), c + d * (r + 9.0), 2.6, AMBER) }
    let d = turn((v * last).round(), n);
    let side = vec2(-d.y, d.x);
    let k = if hot { 0x14 } else { 0 };
    let g = |x: u8| Color32::from_gray(x + k);
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * r - 4.0)), r, 6.0, 11.0, 210);
    p.disc(c, r - 2.0, g(0x4a), g(0x08));
    // the pointer: a tapered bar across the knob, lit along its upper flank
    let bar = |grow: f32| [(r + 1.0, 2.6), (r + 1.0, -2.6), (-r + 1.0, -7.5), (-r + 1.0, 7.5)]
        .map(|(a, b): (f32, f32)| p.at(c + d * (a + grow * a.signum()) + side * (b + grow * b.signum()))).to_vec();
    p.p.add(Shape::convex_polygon(bar(1.0), Color32::from_gray(0x04), Stroke::NONE));
    p.p.add(Shape::convex_polygon(bar(0.0), g(0x24), Stroke::NONE));
    let up = if side.y < 0.0 { 1.0 } else { -1.0 };
    p.line(c + d * (r + 0.5) + side * 2.6 * up, c + d * (1.0 - r) + side * 7.5 * up, 1.0, shine(80));
    metal(p, c, r * 0.44, k);
    p.line(c + d * (r * 0.52), c + d * (r + 0.6), 1.9, Color32::from_gray(0xfa));
}

fn rocker(p: &Pen, c: Pos2, r: &Rocker, on: bool, ghost: Option<f32>, hot: bool) {
    let size = if r.upright { vec2(ROCKER.y, ROCKER.x) } else { ROCKER };
    let body = Rect::from_center_size(c, size);
    p.fill(body.expand(2.0).translate(vec2(0.0, 0.9)), 2.5, p.bevel());
    p.fill(body.expand(2.0), 2.5, Color32::from_gray(0x04));
    let first = on == r.first_is_on;
    let base = mix(r.colour, Color32::WHITE, if hot { 0.14 } else { 0.0 });
    let (light, dark) = (mix(base, Color32::WHITE, 0.32), mix(base, Color32::BLACK, 0.5));
    // the end that is pressed lies in shadow; the other stands up and catches the light
    for end in [true, false] {
        let half = if r.upright {
            Rect::from_center_size(c + vec2(0.0, if end { -size.y } else { size.y } / 4.0), vec2(size.x, size.y / 2.0))
        } else {
            Rect::from_center_size(c + vec2(if end { -size.x } else { size.x } / 4.0, 0.0), vec2(size.x / 2.0, size.y))
        };
        let down = end == first;
        if down {
            p.grad(half, &[(0.0, mix(dark, Color32::BLACK, 0.35)), (0.25, dark), (1.0, mix(base, Color32::BLACK, 0.3))]);
        } else {
            p.grad(half, &[(0.0, light), (0.18, base), (0.85, mix(base, Color32::BLACK, 0.12)), (1.0, dark)]);
            let tip = match (r.upright, end) {
                (false, true) => Rect::from_min_max(half.min, pos2(half.min.x + 2.5, half.max.y)),
                (false, false) => Rect::from_min_max(pos2(half.max.x - 2.5, half.min.y), half.max),
                (true, true) => Rect::from_min_max(half.min, pos2(half.max.x, half.min.y + 2.5)),
                (true, false) => Rect::from_min_max(pos2(half.min.x, half.max.y - 2.5), half.max),
            };
            p.fill(tip, 0.0, shine(70));
        }
    }
    let (a, b) = if r.upright { (body.left_center(), body.right_center()) } else { (body.center_top(), body.center_bottom()) };
    p.line(a, b, 1.0, shade(120));
    if ghost.is_some() { p.edge(body.expand(4.0), 3.5, 1.4, AMBER) }
    for (text, end) in r.ends.iter().zip([-1.0, 1.0]) {
        let at = if r.upright { c + vec2(0.0, end * (size.y / 2.0 + 9.0)) } else { c + vec2(end * (size.x / 2.0 - 8.0), size.y / 2.0 + 9.0) };
        p.thin(at, Align2::CENTER_CENTER, text, 7.6, true);
    }
}

/// A black slide switch: a ribbed cap over one of its positions.
fn slide(p: &Pen, c: &Placed, names: &[(&str, u8)], v: f32, ghost: Option<f32>, hot: bool) {
    let n = names.len();
    let at = c.rect.center();
    let slot = Rect::from_center_size(at, vec2(STEP * n as f32 + 2.0, 15.0));
    p.fill(slot.expand(1.5).translate(vec2(0.0, 0.9)), 2.0, p.bevel());
    p.fill(slot, 1.5, Color32::from_gray(0x04));
    if ghost.is_some() { p.edge(slot.expand(4.0), 3.5, 1.4, AMBER) }
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    for (i, (name, step)) in names.iter().enumerate() {
        let x = slide_x(c, i, n);
        p.thin(pos2(x + 2.5 * (i as f32 - (n as f32 - 1.0) / 2.0), slot.min.y - 8.0), Align2::CENTER_CENTER, name, 8.0, true);
        if (v * (n as f32 - 1.0)).round() as u8 != *step { continue }
        let cap = Rect::from_center_size(pos2(x, at.y), vec2(STEP, 13.0));
        p.grad(cap, &[(0.0, g(0x5a)), (0.2, g(0x38)), (1.0, g(0x1c))]);
        for k in -2..=2 { p.line(pos2(x + 3.0 * k as f32, cap.min.y + 2.5), pos2(x + 3.0 * k as f32, cap.max.y - 2.5), 1.0, shine(46)) }
    }
}

pub(super) fn control(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let at = c.rect.center();
    let above = match c.kind {
        Kind::Dial(marks) => { dial(p, at, KNOB, marks, v, ghost, hot); KNOB + 26.0 }
        Kind::BigDial(marks) => { dial(p, at, BIG, marks, v, ghost, hot); BIG + 26.0 }
        Kind::Rotary(names) => { rotary(p, at, names, v, ghost, hot); POINTER + 28.0 }
        Kind::Rocker(r) => {
            rocker(p, at, r, v > 0.5, ghost, hot);
            if !r.upright { ROCKER.y / 2.0 + 9.0 } else if r.ends[0].is_empty() { ROCKER.x / 2.0 + 9.0 } else { ROCKER.x / 2.0 + 19.0 }
        }
        Kind::Slide(names) => { slide(p, c, names, v, ghost, hot); 32.0 }
        _ => return,
    };
    p.heading(at - vec2(0.0, above), c.label, 8.2);
}

/// A wheel seen edge on in its slot; `v` 0..1 from bottom to top.
fn wheel(p: &Pen, r: Rect, v: f32, hot: bool) {
    p.fill(r.expand(3.0).translate(vec2(0.0, 0.9)), 3.0, p.bevel());
    p.fill(r.expand(3.0), 3.0, Color32::BLACK);
    // clear plastic over the dark wheel
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.grad(r, &[(0.0, g(0x10)), (0.25, g(0x58)), (0.5, g(0x8c)), (0.75, g(0x58)), (1.0, g(0x10))]);
    let turn = (v - 0.5) * 1.9;
    for i in -30..=30 {
        let a = i as f32 * 0.082 + turn;
        if a.abs() < 1.5 {
            let y = r.center().y - a.sin() * r.height() * 0.5;
            p.line(pos2(r.min.x, y), pos2(r.max.x, y), 0.9, shade(150));
        }
    }
    let y = r.center().y - turn.sin() * r.height() * 0.5;
    let mark = Rect::from_center_size(pos2(r.center().x, y), vec2(r.width(), 5.0));
    p.grad(mark, &[(0.0, Color32::BLACK), (0.3, Color32::from_gray(0xf4)), (0.8, Color32::from_gray(0xe0)), (1.0, Color32::BLACK)]);
}

/// A dashed outline with round corners.
fn dashes(p: &Pen, r: Rect) {
    const ROUND: f32 = 9.0;
    let mut round = Vec::new();
    for (i, c) in [r.shrink(ROUND).right_bottom(), r.shrink(ROUND).left_bottom(), r.shrink(ROUND).left_top(), r.shrink(ROUND).right_top()].into_iter().enumerate() {
        for k in 0..=6 {
            let a = (i as f32 + k as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            round.push(p.at(c + ROUND * vec2(a.cos(), a.sin())));
        }
    }
    round.push(round[0]);
    p.p.extend(Shape::dashed_line(&round, Stroke::new(1.3 * p.s, p.ink()), 6.0 * p.s, 3.6 * p.s));
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let sounding = sh.sounding();
    let foot = h - UNDER;
    let boxed = def.style.look == Look::Boxed;

    // the panel leans back: its top is further from the light
    let plate = Rect::from_min_max(pos2(SIDE, TOP), pos2(w - SIDE, foot));
    p.grad(plate, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(41);
    for i in 0..120 {
        let y = plate.min.y + plate.height() * (i as f32 + rnd()) / 121.0;
        let c = if rnd() > 0.5 { shine((rnd() * 1.6) as u8) } else { shade((rnd() * 9.0) as u8) };
        p.line(pos2(plate.min.x, y), pos2(plate.max.x, y), 0.8, c);
    }
    for (i, (r, title, _)) in l.sections.iter().enumerate() {
        if title.is_empty() { continue }
        if boxed {
            dashes(p, r.shrink(4.0));
            p.thin(pos2(r.center().x, r.min.y + 17.0), Align2::CENTER_CENTER, title, 15.0, true);
            continue;
        }
        if i > 0 {
            // a switch on the line interrupts it, with its print
            let mut y = plate.min.y + 7.0;
            for c in l.controls.iter().filter(|c| (c.rect.center().x - r.min.x).abs() < 1.0) {
                let print = 6.0 + 8.6 * c.label.split('\n').count() as f32;
                p.line(pos2(r.min.x, y), pos2(r.min.x, c.rect.center().y - ROCKER.y / 2.0 - print), 1.2, p.ink());
                y = c.rect.center().y + ROCKER.y / 2.0 + 4.0;
            }
            p.line(pos2(r.min.x, y), pos2(r.min.x, plate.max.y - 7.0), 1.2, p.ink());
        }
        p.thin(pos2(r.center().x, plate.max.y - 24.0), Align2::CENTER_CENTER, title, 22.0, false);
    }
    if !boxed { p.edge(plate.shrink(6.5), 0.0, 1.2, p.ink()) }
    for [a, b, c, d] in &l.rules { p.line(pos2(*a, *b), pos2(*c, *d), 1.2, p.ink()) }

    // the plate with the wheels
    let keys_top = foot + LEDGE;
    let left = Rect::from_min_max(pos2(SIDE, keys_top), pos2(SIDE + PLATE, h - FRONT));
    p.fill(Rect::from_min_max(pos2(SIDE, keys_top), pos2(w - SIDE, h - FRONT)), 0.0, Color32::from_gray(0x08));
    p.grad(left, &[(0.0, def.style.bottom), (1.0, def.style.top)]);
    p.edge(left.shrink(5.0), 0.0, 1.1, p.ink());
    for (i, (r, name)) in l.wheels.iter().zip(["PITCH", "MOD."]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        p.thin(pos2(r.center().x, r.max.y + 11.0), Align2::CENTER_CENTER, name, 8.4, true);
    }

    for (x, y, t) in &l.prints { p.heading(pos2(*x, *y), t, 9.4) }
    for c in &l.controls {
        let _own = p.own(c);
        if sh.learning() == Some(c.index) { p.fill(c.rect, 5.0, AMBER.gamma_multiply(0.45)) }
        control(p, c, ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
    }

    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }

    // the case: the back edge above the panel, the ledge the panel stands on, the sides, and the front
    let rail = Rect::from_min_max(pos2(0.0, 0.0), pos2(w, TOP));
    walnut(p, rail, 0.02);
    p.grad(Rect::from_min_size(rail.left_bottom(), vec2(w, 9.0)), &[(0.0, shade(200)), (1.0, shade(0))]);
    let ledge = Rect::from_min_max(pos2(0.0, foot), pos2(w, keys_top));
    walnut(p, ledge, 0.08);
    // the panel's shadow falls on the ledge, and the ledge's on the keys
    p.grad(Rect::from_min_max(ledge.min, pos2(w, foot + 9.0)), &[(0.0, shade(215)), (1.0, shade(0))]);
    p.line(pos2(SIDE, foot), pos2(w - SIDE, foot), 1.6, Color32::BLACK);
    p.grad(Rect::from_min_size(ledge.left_bottom(), vec2(w, 10.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    walnut(p, Rect::from_min_max(pos2(0.0, h - FRONT), pos2(w, h)), 0.05);
    for x in [0.0, w - SIDE] {
        walnut(p, Rect::from_min_max(pos2(x, 0.0), pos2(x + SIDE, foot + 6.0)), 0.0);
        walnut(p, Rect::from_min_max(pos2(x, foot + 6.0), pos2(x + SIDE, h)), 0.06);
        p.line(pos2(x, foot + 6.0), pos2(x + SIDE, foot + 6.0), 1.4, shade(190));
        p.line(pos2(x, foot + 7.4), pos2(x + SIDE, foot + 7.4), 1.0, shine(50));
    }
    p.line(pos2(SIDE, 0.0), pos2(SIDE, h), 1.6, shade(170));
    p.line(pos2(w - SIDE, 0.0), pos2(w - SIDE, h), 1.6, shade(170));

    // name, lamps and display on the back edge
    let badge = Rect::from_min_size(pos2(SIDE + 8.0, 7.0), vec2(128.0, 26.0));
    p.shadow(badge, 2.0, 1.5, 4.0, 190);
    p.fill(badge, 2.0, Color32::from_gray(0x0c));
    // light on it, whatever the panel's print is
    let light = Pen { p: p.p.clone(), style: crate::UPRIGHT, ..*p };
    light.edge(badge.shrink(1.5), 1.0, 0.9, light.ink().gamma_multiply(0.8));
    light.thin(badge.center(), Align2::CENTER_CENTER, def.name, 17.0, true);
    let soft = Color32::from_rgb(0xd8, 0xc4, 0xa8);
    p.text(pos2(badge.max.x + 14.0, badge.center().y), Align2::LEFT_CENTER, def.tagline, 11.0, soft);
    for (x, on, colour, name) in [(520.0, sounding != 0, LED, "GATE"), (590.0, sh.learning().is_some(), AMBER, "LEARN")] {
        p.led(pos2(x, badge.center().y), on, colour);
        p.text(pos2(x + 11.0, badge.center().y), Align2::LEFT_CENTER, name, 9.5, soft);
    }
    display(p, l, ps, sh, v, preset, 0x40);
}
