//! The suitcase look: a black leathered case with a silver panel in its lid, parted by thin black lines. Black knobs whose coloured caps say
//! what they do, three of them on aluminium dials; a black matrix with coloured pins in the middle, and a joystick beside it. In the case's
//! lower half, blue touch pads and a flat blue keyboard.
use super::fascia::{knob, toggle};
use super::*;

const EDGE: f32 = 24.0;
const TOP: f32 = 26.0;
const FOOT: f32 = 578.0;
/// The strip with the pads, the keys, and the wheels left of them.
const STRIP: f32 = 584.0;
const KEYS: f32 = 654.0;
const BLOCK: f32 = 104.0;
const KNOB: f32 = 15.0;
/// The aluminium dials under the oscillators' frequency knobs.
const VERNIER: f32 = 25.0;
const STICK: f32 = 37.0;
/// How far the mouse goes from one end of the joystick to the other.
pub const THROW: f32 = 58.0;
const LABEL: f32 = 7.2;
const INK: Color32 = Color32::from_rgb(0x14, 0x14, 0x16);
const BLUE: Color32 = Color32::from_rgb(0x3f, 0x92, 0xd6);

/// The matrix's first hole, and from one to the next.
const HOLES: Pos2 = pos2(657.0, 283.0);
const PITCH: f32 = 15.0;
const SIDE: usize = 16;
/// Lines after these rows and columns.
const RULED: [usize; 4] = [2, 7, 9, 14];
const PARTED: [usize; 3] = [4, 8, 12];
const ROWS: [&str; SIDE] = [
    "Output channel 1", "Output channel 2", "Oscillator 1", "Oscillator 2", "Oscillator 3  ~square", "~saw", "Noise", "Keyboard pitch", "Keyboard dynamics",
    "Filter", "Trapezoid", "Envelope signal", "Ring modulator", "Reverberation", "Stick  sideways", "Stick  up (seq)",
];
const COLUMNS: [&str; SIDE] = [
    "Channel 1", "Meter", "Channel 2", "Envelope", "Ring mod. A", "Ring mod. B", "Reverb.", "Filter", "Osc. 1 freq.", "Osc. 2 freq.", "Osc. 3 freq.", "Decay",
    "Reverb. mix", "Filter freq.", "Ch. 1 level", "Ch. 2 level",
];
/// The pins in their store: where the first is, and from one to the next.
const STORE: Pos2 = pos2(700.0, 541.0);
const APART: f32 = 74.0;
pub(super) const PINS: [(Color32, &str); 3] = [
    (Color32::from_rgb(0xf0, 0xee, 0xe6), "white"), (Color32::from_rgb(0xe0, 0x2a, 0x22), "red"), (Color32::from_rgb(0x2c, 0xa8, 0x50), "green"),
];

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(EDGE, TOP), pos2(w - EDGE, FOOT)),
        keys: Rect::from_min_max(pos2(EDGE + BLOCK, KEYS), pos2(w - EDGE - 4.0, h - 12.0)),
        range: (48, 77),
        black_h: 58.0,
        wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(EDGE + 20.0 + 42.0 * i, KEYS + 8.0), vec2(20.0, 66.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(1004.0, 42.0), vec2(208.0, 27.0)),
        effects: Rect::from_min_size(pos2(1056.0, 82.0), vec2(104.0, 25.0)),
        list: Rect::from_min_max(pos2(EDGE + 10.0, 122.0), pos2(w - EDGE - 10.0, FOOT - 6.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(_) => Vec2::splat(2.0 * VERNIER + 6.0),
        Kind::Stick(_) => Vec2::splat(2.0 * STICK + 6.0),
        Kind::Slide(_) => vec2(64.0, 50.0),
        Kind::Choice(names) => vec2(56.0 * names.len() as f32, 30.0),
        Kind::Cap(_) => vec2(30.0, 30.0),
        Kind::Pad(_) => vec2(50.0, 30.0),
        _ => vec2(48.0, 48.0),
    }
}

/// The matrix's holes and the store of pins.
pub(crate) fn hit(at: Pos2) -> Option<Hit> {
    let d = (at - HOLES) / PITCH + Vec2::splat(0.5);
    let side = 0.0..SIDE as f32;
    if side.contains(&d.x) && side.contains(&d.y) { return Some(Hit::Hole(d.y as usize, d.x as usize)) }
    let k = (at.x - STORE.x) / APART + 0.2;
    ((at.y - STORE.y).abs() < 11.0 && (0.0..PINS.len() as f32).contains(&k)).then_some(Hit::Store(k as u8))
}

/// Seven o'clock to five o'clock.
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}

pub(crate) fn pointed(c: &Placed, now: f32, at: Pos2, dragging: bool) -> Option<f32> {
    let m = at - c.rect.center();
    match c.kind {
        Kind::Slide(_) => Some(if m.y < 0.0 { 0.0 } else { 1.0 }),
        Kind::Choice(names) if !dragging => {
            let i = ((at.x - c.rect.min.x) / c.rect.width() * names.len() as f32).clamp(0.0, names.len() as f32 - 1.0) as usize;
            let to = names[i].1 as f32 / names.len() as f32;
            Some(if (now - to).abs() < 0.1 { 0.0 } else { to })
        }
        _ => None,
    }
}

pub(super) fn fine(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) {
    p.p.text(p.at(at), a, t, FontId::new(size * p.s, diagram::lettering()), c);
}
/// Print with a symbol at its end, or only the symbol.
pub(super) fn print(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32) {
    let Some((words, sign)) = t.split_once('~') else { return fine(p, at, a, t, size, INK) };
    let wide = |t: &str| p.p.layout_no_wrap(t.into(), FontId::new(size * p.s, diagram::lettering()), INK).size().x / p.s;
    let (w, s) = (wide(words), 13.0);
    let x = match a.x() { egui::Align::Min => at.x, egui::Align::Center => at.x - (w + s) / 2.0, egui::Align::Max => at.x - w - s };
    fine(p, pos2(x, at.y), Align2::LEFT_CENTER, words, size, INK);
    let sine: Vec<(f32, f32)> = (0..=16).map(|i| (-6.0 + 0.75 * i as f32, -3.0 * (std::f32::consts::TAU * i as f32 / 16.0).sin())).collect();
    let pts: &[(f32, f32)] = match sign {
        "sine" => &sine,
        "square" => &[(-6.0, 3.0), (-6.0, -3.0), (0.0, -3.0), (0.0, 3.0), (6.0, 3.0), (6.0, -3.0)],
        "tri" => &[(-6.0, 3.0), (0.0, -3.0), (6.0, 3.0)],
        _ => &[(-6.0, 3.0), (5.0, -3.0), (5.0, 3.0)],
    };
    p.path(pos2(x + w + s / 2.0 + 1.0, at.y), pts, 0.9);
}
/// Print that runs upwards from its foot.
pub(super) fn upright(p: &Pen, foot: Pos2, t: &str, size: f32) {
    let g = p.p.layout_no_wrap(t.into(), FontId::new(size * p.s, diagram::lettering()), INK);
    let at = p.at(foot) - vec2(g.size().y / 2.0, 0.0);
    p.p.add(egui::epaint::TextShape::new(at, g, INK).with_angle(-std::f32::consts::FRAC_PI_2));
}

/// 0 to 10 round a knob.
fn scale(p: &Pen, m: Pos2, r: f32, ghost: Option<f32>) {
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(m + d * (r + 1.5), m + d * (r + 3.6), 0.8, INK);
        if i % 5 == 0 || r <= KNOB { fine(p, m + d * (r + 8.6), Align2::CENTER_CENTER, &i.to_string(), 6.2, INK) }
    }
    if let Some(g) = ghost { p.line(m + dir(g) * (r + 0.5), m + dir(g) * (r + 7.0), 2.4, Color32::from_rgb(0xe8, 0x80, 0x00)) }
}
/// A knob on an aluminium dial with a scale of its own, which turns with it under a mark at the top.
pub(super) fn vernier(p: &Pen, m: Pos2, v: f32, cap: Color32, ghost: Option<f32>, hot: bool) {
    let g = Color32::from_gray;
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * VERNIER)), VERNIER, 2.5, 6.0, 110);
    p.disc(m, VERNIER, g(0xf2), g(0x8c));
    p.disc(m, VERNIER - 2.0, g(0xe2), g(0xb4));
    let at = |t: f32| { let a = (-90.0 + 300.0 * (t - v)).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=50 {
        let d = at(i as f32 / 50.0);
        p.line(m + d * (VERNIER - 0.8), m + d * (VERNIER - if i % 5 == 0 { 3.6 } else { 2.4 }), 0.6, INK);
        if i % 5 == 0 { fine(p, m + d * (VERNIER - 6.6), Align2::CENTER_CENTER, &(i / 5).to_string(), 4.8, INK) }
    }
    if let Some(g) = ghost { let d = at(g); p.line(m + d * (VERNIER - 8.0), m + d * (VERNIER + 3.0), 2.4, AMBER) }
    knob(p, m, KNOB - 0.5, at(v), cap, hot);
    // the mark, and what stands under it
    p.line(m - vec2(0.0, VERNIER + 3.5), m - vec2(0.0, VERNIER - 3.0), 1.6, Color32::from_rgb(0xc0, 0x18, 0x14));
}

fn stick(p: &Pen, m: Pos2, x: f32, y: f32, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.disc(m, STICK, g(0x3a), g(0x0a));
    p.disc(m, STICK - 3.0, g(0x20), g(0x14));
    for i in 0..4 {
        let a = (45.0 + 90.0 * i as f32).to_radians();
        p.disc(m + vec2(a.cos(), a.sin()) * (STICK - 5.5), 2.0, Color32::from_gray(0xc0), Color32::from_gray(0x50));
    }
    // the boot, the lever and its top
    p.disc(m, 17.0, g(0x34), g(0x08));
    p.disc(m, 12.0, g(0x2a), g(0x10));
    let to = m + vec2(2.0 * x - 1.0, 1.0 - 2.0 * y) * 17.0;
    p.shadow(Rect::from_center_size(to + vec2(2.0, 3.0), Vec2::splat(14.0)), 7.0, 3.0, 7.0, 170);
    for i in 0..=10 { let t = i as f32 / 10.0; p.disc(m + (to - m) * t, 4.2 + 1.2 * t, g(0x3c), g(0x12)) }
    p.disc(to, 8.0, g(0x78), g(0x12));
    p.disc(to, 5.5, g(0x40), g(0x20));
}

/// The needle's instrument: volts either side of nothing, or a level from the left.
fn meter(p: &Pen, r: Rect, v: f32, signal: bool) {
    let g = Color32::from_gray;
    p.fill(r.expand(3.0), 2.0, g(0x24));
    p.grad(r, &[(0.0, g(0xfa)), (1.0, g(0xe2))]);
    let foot = pos2(r.center().x, r.max.y - 4.0);
    let to = |v: f32| { let a = (-90.0 + 92.0 * (v - 0.5)).to_radians(); vec2(a.cos(), a.sin()) };
    let far = r.height() - 20.0;
    let arc = (0..=24).map(|i| p.at(foot + to(i as f32 / 24.0) * far)).collect();
    p.p.add(Shape::line(arc, Stroke::new(0.9 * p.s, INK)));
    for i in 0..=10 {
        let d = to(i as f32 / 10.0);
        p.line(foot + d * far, foot + d * (far + if i % 5 == 0 { 5.0 } else { 3.0 }), 0.8, INK);
        if i % 5 == 0 {
            let t = if signal { ["0", "1", "2"] } else { ["-1", "0", "+1"] }[i / 5];
            fine(p, foot + d * (far + 10.0), Align2::CENTER_CENTER, t, 6.6, INK);
        }
    }
    fine(p, pos2(r.center().x, r.max.y - 19.0), Align2::CENTER_CENTER, "VOLTS", 5.8, INK);
    let clip = p.p.with_clip_rect(p.r(r));
    let needle = [foot, foot + to(v) * (far + 3.0)].map(|q| p.at(q));
    clip.line_segment(needle.map(|q| q + vec2(1.2, 1.4) * p.s), Stroke::new(1.2 * p.s, shade(50)));
    clip.line_segment(needle, Stroke::new(1.2 * p.s, Color32::from_rgb(0x20, 0x12, 0x10)));
    p.grad(Rect::from_min_max(pos2(r.min.x, r.max.y - 12.0), r.max), &[(0.0, g(0x38)), (1.0, g(0x18))]);
    p.edge(r, 0.0, 1.0, shade(120));
}

/// A pin seen from above and a little from below, so that its colour shows.
fn pin(p: &Pen, at: Pos2, col: Color32) {
    p.shadow(Rect::from_center_size(at + vec2(1.5, 2.0), Vec2::splat(10.0)), 5.0, 1.5, 5.0, 220);
    p.disc(at + vec2(0.0, 1.6), 5.0, mix(col, Color32::BLACK, 0.35), mix(col, Color32::BLACK, 0.6));
    p.disc(at - vec2(0.0, 0.6), 5.0, mix(col, Color32::WHITE, 0.35), mix(col, Color32::BLACK, 0.25));
    p.disc(at - vec2(0.0, 0.6), 3.0, mix(col, Color32::WHITE, 0.1), mix(col, Color32::WHITE, 0.25));
}

fn matrix(p: &Pen, v: &View, board: &Board) {
    let hole = |r: usize, c: usize| HOLES + vec2(c as f32, r as f32) * PITCH;
    let half = PITCH / 2.0;
    let field = Rect::from_min_max(hole(0, 0) - Vec2::splat(half), hole(SIDE - 1, SIDE - 1) + Vec2::splat(half));
    let over = match v.hover { Some(Hit::Hole(r, c)) => Some((r, c)), _ => None };
    if let Some((r, c)) = over {
        p.fill(Rect::from_min_max(pos2(field.min.x - 122.0, hole(r, 0).y - half), pos2(field.min.x - 8.0, hole(r, 0).y + half)), 1.0, AMBER.gamma_multiply(0.8));
        p.fill(Rect::from_min_max(pos2(hole(0, c).x - half, field.min.y - 60.0), pos2(hole(0, c).x + half, field.min.y - 8.0)), 1.0, AMBER.gamma_multiply(0.8));
    }
    for i in 0..SIDE {
        let (y, x) = (hole(i, 0).y, hole(0, i).x);
        print(p, pos2(field.min.x - 12.0, y), Align2::RIGHT_CENTER, ROWS[i], LABEL);
        upright(p, pos2(x, field.min.y - 12.0), COLUMNS[i], LABEL);
        for tri in [[vec2(-9.0, -3.0), vec2(-9.0, 3.0), vec2(-4.0, 0.0)].map(|d| pos2(field.min.x, y) + d), [vec2(-3.0, -9.0), vec2(3.0, -9.0), vec2(0.0, -4.0)].map(|d| pos2(x, field.min.y) + d)] {
            p.p.add(Shape::convex_polygon(tri.map(|q| p.at(q)).to_vec(), INK, Stroke::NONE));
        }
        fine(p, pos2(field.max.x + 8.0, y), Align2::LEFT_CENTER, &(i + 1).to_string(), 6.4, INK);
        fine(p, pos2(x, field.max.y + 7.0), Align2::CENTER_CENTER, &((b'A' + i as u8) as char).to_string(), 6.4, INK);
    }
    for (i, edge) in [0].iter().chain(&RULED).chain(&[SIDE]).enumerate() {
        let y = field.min.y + *edge as f32 * PITCH;
        p.line(pos2(field.min.x - 124.0, y), pos2(field.min.x - 11.0, y), if i == 0 || i == 5 { 0.9 } else { 0.6 }, INK);
    }
    for edge in [0].iter().chain(&PARTED).chain(&[SIDE]) {
        let x = field.min.x + *edge as f32 * PITCH;
        p.line(pos2(x, field.min.y - 61.0), pos2(x, field.min.y - 11.0), 0.6, INK);
    }

    p.fill(field.expand(2.5), 1.0, Color32::from_gray(0x08));
    p.grad(field, &[(0.0, Color32::from_gray(0x26)), (1.0, Color32::from_gray(0x16))]);
    if let Some((r, c)) = over {
        p.fill(Rect::from_min_max(pos2(field.min.x, hole(r, 0).y - half), pos2(field.max.x, hole(r, 0).y + half)), 0.0, shine(18));
        p.fill(Rect::from_min_max(pos2(hole(0, c).x - half, field.min.y), pos2(hole(0, c).x + half, field.max.y)), 0.0, shine(18));
    }
    let white = Color32::from_gray(0xd4);
    for r in RULED { let y = field.min.y + r as f32 * PITCH; p.line(pos2(field.min.x, y), pos2(field.max.x, y), 0.9, white) }
    for c in PARTED { let x = field.min.x + c as f32 * PITCH; p.line(pos2(x, field.min.y), pos2(x, field.max.y), 0.9, white) }
    for r in 0..SIDE {
        for c in 0..SIDE {
            let at = p.at(hole(r, c));
            p.p.circle_filled(at, 3.0 * p.s, Color32::from_gray(0x58));
            p.p.circle_filled(at, 2.1 * p.s, Color32::BLACK);
        }
    }
    for r in 0..SIDE { for c in 0..SIDE { if let Some(k) = board.hole(r, c).and_then(|(o, i)| board.pin(o, i)) { pin(p, hole(r, c), PINS[k as usize % PINS.len()].0) } } }
    if let Some((r, c)) = over { p.p.circle_stroke(p.at(hole(r, c)), 6.6 * p.s, Stroke::new(1.3 * p.s, AMBER)); }

    // the store: the colour that is taken next
    let box_ = Rect::from_min_max(STORE - vec2(22.0, 10.0), STORE + vec2(2.0 * APART + 48.0, 10.0));
    p.fill(box_, 2.0, Color32::from_gray(0x12));
    for (i, (col, name)) in PINS.iter().enumerate() {
        let at = STORE + vec2(i as f32 * APART, 0.0);
        let mine = v.pin as usize == i;
        if mine { p.edge(Rect::from_min_max(at - vec2(10.0, 8.5), at + vec2(44.0, 8.5)), 2.0, 1.1, AMBER) }
        pin(p, at, *col);
        fine(p, at + vec2(11.0, 0.0), Align2::LEFT_CENTER, name, LABEL, Color32::from_gray(if mine || v.hover == Some(Hit::Store(i as u8)) { 0xff } else { 0xb0 }));
    }
    fine(p, pos2(box_.min.x - 8.0, STORE.y), Align2::RIGHT_CENTER, "Pins", LABEL, INK);
}

fn pad(p: &Pen, r: Rect, name: &str, down: bool, hot: bool) {
    p.fill(r.expand(1.2), 4.0, Color32::from_gray(0x02));
    let c = mix(BLUE, Color32::WHITE, if down { 0.5 } else if hot { 0.18 } else { 0.0 });
    p.grad(r.shrink(0.4), &[(0.0, mix(c, Color32::WHITE, 0.12)), (1.0, mix(c, Color32::BLACK, 0.12))]);
    p.edge(r, 3.0, 1.6, Color32::from_gray(0x0a));
    fine(p, r.center(), Align2::CENTER_CENTER, name, 6.8, INK);
}

fn control(p: &Pen, c: &Placed, ps: &[P1], sh: &Shared, v: &View) {
    let _own = p.own(c);
    let (at, ghost, hot) = (ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
    let m = c.rect.center();
    let learning = sh.learning();
    if learning == Some(c.index) || matches!(c.kind, Kind::Stick(y) if learning == Some(y)) { p.fill(c.rect, 5.0, AMBER.gamma_multiply(0.7)) }
    let down = sh.panel_pad.load(Relaxed) as usize == c.index || at > 0.5;
    match c.kind {
        Kind::Silver(_) => vernier(p, m, at, c.accent, ghost, hot),
        Kind::Stick(y) => {
            stick(p, m, at, ps[y].value(), hot);
            for (g, d) in [(ghost, vec2(1.0, 0.0)), (sh.ghost(y), vec2(0.0, -1.0))] {
                if let Some(g) = g { p.p.circle_filled(p.at(m + d * (2.0 * g - 1.0) * 17.0), 2.4 * p.s, AMBER); }
            }
        }
        Kind::Slide(names) => {
            for (i, (name, _)) in names.iter().enumerate() {
                for (k, word) in name.split('\n').enumerate() {
                    let y = if i == 0 { -19.0 - 7.4 * (name.split('\n').count() - 1 - k) as f32 } else { 15.0 + 7.4 * k as f32 };
                    let ink = if m.y > STRIP { Color32::from_gray(0xe4) } else { INK };
                    fine(p, m + vec2(0.0, y), Align2::CENTER_CENTER, word, 6.4, ink);
                }
            }
            toggle(p, m, vec2(0.0, if at < 0.5 { -1.0 } else { 1.0 }), hot);
            if ghost.is_some() { p.p.circle_stroke(p.at(m), 9.0 * p.s, Stroke::new(1.6 * p.s, AMBER)); }
        }
        Kind::Choice(names) => {
            let state = sh.readings()[2];
            let w = c.rect.width() / names.len() as f32;
            for (i, (name, step)) in names.iter().enumerate() {
                let r = Rect::from_min_size(c.rect.min + vec2(i as f32 * w + 4.0, 3.0), vec2(w - 8.0, 24.0));
                let on = (at * names.len() as f32 - *step as f32).abs() < 0.1;
                pad(p, r, name, on, hot);
                // armed, and recording; playing
                let (lit, colour) = if i == 0 { (state == 2.0 || state == 1.0, if state == 1.0 { AMBER } else { LED }) } else { (state == 3.0, Color32::from_rgb(0x4c, 0xe0, 0x5a)) };
                p.led(pos2(r.center().x, r.min.y - 10.0), lit, colour);
            }
        }
        Kind::Pad(_) if m.y < STRIP => {
            p.disc(m, 11.0, Color32::from_gray(0xe8), Color32::from_gray(0x70));
            let col = mix(c.accent, Color32::WHITE, if down { 0.45 } else if hot { 0.15 } else { 0.0 });
            p.disc(m, 8.4, mix(col, Color32::WHITE, if down { 0.0 } else { 0.3 }), mix(col, Color32::BLACK, 0.3));
            fine(p, m + vec2(0.0, 18.0), Align2::CENTER_CENTER, c.label, LABEL, INK);
        }
        Kind::Pad(_) => pad(p, c.rect.shrink2(vec2(2.0, 3.0)), c.label, down, hot),
        _ => {
            let low = m.y > STRIP;
            if low {
                // on the black board: an own plate for its scale
                p.fill(Rect::from_center_size(m - vec2(0.0, 4.0), vec2(58.0, 65.0)), 3.0, Color32::from_rgb(0xc9, 0xca, 0xca));
            }
            print(p, m - vec2(0.0, if low { 31.0 } else { 32.0 }), Align2::CENTER_CENTER, c.label, LABEL);
            scale(p, m, if low { KNOB - 2.0 } else { KNOB }, ghost);
            knob(p, m, if low { KNOB - 2.0 } else { KNOB }, dir(at), c.accent, hot);
        }
    }
}

pub(super) fn leather(p: &Pen, r: Rect, seed: u32) {
    p.grad(r, &[(0.0, Color32::from_gray(0x2c)), (1.0, Color32::from_gray(0x1c))]);
    let mut rnd = synth_noise(seed);
    for _ in 0..(r.area() / 30.0) as usize {
        let at = pos2(r.min.x + r.width() * rnd(), r.min.y + r.height() * rnd());
        p.line(at, at + vec2(rnd() * 3.0, rnd() * 2.0), 0.7, if rnd() > 0.5 { shine(14) } else { shade(70) });
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, board: &Board) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    leather(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), 5);
    for x in [w * 0.24, w * 0.76] {
        // the latches of the lid, and the hinges between its two halves
        let r = Rect::from_center_size(pos2(x, 9.0), vec2(74.0, 15.0));
        p.shadow(r, 2.0, 2.0, 4.0, 160);
        p.grad(r, &[(0.0, g(0xf0)), (0.5, g(0xb8)), (1.0, g(0x70))]);
        p.fill(Rect::from_center_size(pos2(x, 9.0), vec2(26.0, 7.0)), 2.0, g(0x60));
    }

    // the panel: brushed, with a faint shine from the top
    let plate = Rect::from_min_max(pos2(EDGE, TOP), pos2(w - EDGE, FOOT));
    p.fill(plate.expand(1.5), 2.0, Color32::BLACK);
    p.grad(plate, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(12);
    for _ in 0..900 {
        let (t, x, long) = (rnd(), EDGE + (w - 2.0 * EDGE) * rnd(), 40.0 + 160.0 * rnd());
        let tone = mix(def.style.top, def.style.bottom, t);
        let y = TOP + 1.0 + (FOOT - TOP - 2.0) * t;
        p.line(pos2(x, y), pos2((x + long).min(w - EDGE), y), 0.5, mix(tone, if rnd() > 0.5 { Color32::WHITE } else { Color32::BLACK }, 0.05));
    }
    for [a, b, c, d] in &l.rules { p.line(pos2(*a, *b), pos2(*c, *d), 1.0, INK) }
    for (r, title, _) in &l.sections {
        if !title.is_empty() { p.bold(pos2(r.center().x, r.min.y + 9.0), Align2::CENTER_CENTER, title, 7.4, INK); }
    }
    for (x, y, t) in &l.prints { print(p, pos2(*x, *y), Align2::CENTER_CENTER, t, LABEL) }
    for (i, at) in [(34.0, 36.0), (w - 34.0, 36.0), (34.0, FOOT - 10.0), (w - 34.0, FOOT - 10.0)].into_iter().enumerate() { p.screw(pos2(at.0, at.1), 0.4 + 1.1 * i as f32) }
    // slots of a loudspeaker in the lid's corner
    for i in 0..3 {
        let r = Rect::from_min_size(pos2(48.0, 56.0 + 14.0 * i as f32), vec2(66.0, 5.0));
        p.fill(r.translate(vec2(0.0, 0.8)), 2.5, shine(200));
        p.fill(r, 2.5, g(0x10));
    }

    let [lamp, level, ..] = sh.readings();
    let signal = l.controls.iter().find(|c| matches!(c.kind, Kind::Slide(_)) && c.rect.center().y < STRIP).is_some_and(|c| ps[c.index].value() > 0.5);
    meter(p, Rect::from_min_max(pos2(150.0, 38.0), pos2(250.0, 108.0)), level, signal);
    for at in &l.lights { p.led(*at, lamp > 0.5, LED) }
    for (y, on, colour, name) in [(56.0, sh.sounding() != 0, LED, "key"), (86.0, sh.learning().is_some(), AMBER, "learn")] {
        p.led(pos2(886.0, y), on, colour);
        fine(p, pos2(897.0, y), Align2::LEFT_CENTER, name, LABEL, INK);
    }
    display(p, l, ps, sh, v, preset, 0x4c);
    matrix(p, v, board);
    p.line(pos2(424.0, 556.0), pos2(960.0, 556.0), 1.0, INK);
    p.print(pos2(777.0, 567.0), &def.name.to_uppercase(), 11.0, INK);

    // the lower half
    let deck = Rect::from_min_max(pos2(EDGE, STRIP), pos2(w - EDGE, h - 10.0));
    p.line(pos2(0.0, FOOT + 3.0), pos2(w, FOOT + 3.0), 1.6, Color32::BLACK);
    p.fill(deck.expand(1.5), 3.0, Color32::BLACK);
    leather(p, deck, 9);
    let name = Rect::from_min_max(pos2(752.0, 602.0), pos2(1096.0, 628.0));
    p.fill(name.expand(1.6), 2.0, Color32::BLACK);
    p.grad(name, &[(0.0, mix(BLUE, Color32::WHITE, 0.16)), (1.0, BLUE)]);
    p.print(pos2(name.min.x + 62.0, name.center().y), &def.name.to_uppercase(), 11.0, INK);
    p.line(pos2(name.min.x + 124.0, name.min.y), pos2(name.min.x + 124.0, name.max.y), 1.4, INK);
    p.bold(pos2(name.min.x + 234.0, name.center().y), Align2::CENTER_CENTER, def.tagline, 8.4, INK);

    for c in &l.controls { control(p, c, ps, sh, v) }

    let sounding = sh.sounding();
    let bed = Rect::from_min_max(pos2(EDGE + BLOCK - 4.0, KEYS - 3.0), pos2(w - EDGE - 1.0, h - 10.0));
    p.fill(bed, 4.0, Color32::BLACK);
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) {
            let down = sounding >> *n & 1 == 1;
            // printed on a flat plate: nothing goes down, so a key that sounds lights up
            let c = if black { g(if down { 0x60 } else { 0x16 }) } else { mix(BLUE, Color32::WHITE, if down { 0.45 } else { 0.0 }) };
            let r = if black { *r } else { r.shrink2(vec2(0.8, 0.0)) };
            p.fill(r, if black { 0.0 } else { 1.5 }, c);
            if !black { p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 30.0)), &[(0.0, shine(26)), (1.0, shine(0))]) }
        }
    }
    for (i, (r, name)) in l.wheels.iter().zip(["pitch", "stick up"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        fine(p, pos2(r.center().x, r.max.y + 9.0), Align2::CENTER_CENTER, name, 6.4, g(0xd0));
    }
}
