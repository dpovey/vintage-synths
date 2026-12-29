//! The touring look: a big black leathered case with metal corners. A lid printed with the signal's path lies left of the two rows
//! of sliders with coloured tips; under it are four more rows, too small for anything but a glance. Below them a plate of short levers
//! that go down for more, two rows of square buttons, a ribbon, and a block of playing controls left of a five-octave keyboard.
use super::*;
use super::banded::{RED, end, light};
use egui::Rangef;

const END: f32 = 15.0;
/// Everything lies between these.
const SIDE: Rangef = Rangef { min: 24.0, max: 1416.0 };
const TOP: Rangef = Rangef { min: 48.0, max: 302.0 };
const LID: Rangef = Rangef { min: 24.0, max: 342.0 };
const SLIDERS: f32 = 350.0;
const PLATE: Rangef = Rangef { min: 309.0, max: 408.0 };
const STRIP: Rangef = Rangef { min: 415.0, max: 470.0 };
const RIBBON: Rect = Rect { min: pos2(278.0, 443.0), max: pos2(928.0, 464.0) };
const KEYS: f32 = 480.0;
/// The keys lie between these; the blocks beside them hold the playing controls and what the original lacks.
const KEYBED: Rangef = Rangef { min: 300.0, max: 1332.0 };

/// A slider's travel, a small one's under the lid, and a lever's.
const TRAVEL: f32 = 54.0;
const SMALL_TRAVEL: f32 = 33.0;
pub const THROW: f32 = 38.0;
const TIP: Vec2 = vec2(19.0, 10.0);
pub const TONE: Vec2 = vec2(27.4, 30.0);
const TAB: Vec2 = vec2(25.0, 40.0);
const HALF: Vec2 = vec2(17.0, 15.0);
const KNOB: f32 = 13.0;
const RING: f32 = 21.0;
const SMALL: f32 = 5.4;

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(SIDE.min, TOP.min), pos2(SIDE.max, TOP.max)),
        keys: Rect::from_min_max(pos2(KEYBED.min + 4.0, KEYS + 3.0), pos2(KEYBED.max - 4.0, h - 14.0)),
        range: (36, 96),
        black_h: 132.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(980.0, 10.0), vec2(250.0, 28.0)),
        effects: Rect::from_min_size(pos2(w - 134.0, 12.0), vec2(86.0, 24.0)),
        list: Rect::from_min_max(pos2(SIDE.min, TOP.min), pos2(SIDE.max, PLATE.max)),
    }
}
/// The lid's place, and the ribbon's.
pub(crate) fn hit(at: Pos2) -> Option<Hit> {
    let lid = Rect::from_x_y_ranges(LID, TOP);
    if lid.contains(at) { Some(Hit::Lid) } else { RIBBON.expand(3.0).contains(at).then_some(Hit::Ribbon) }
}
/// How far along the ribbon this is.
pub(crate) fn along(at: Pos2) -> f32 {
    ((at.x - RIBBON.min.x) / RIBBON.width()).clamp(0.0, 1.0)
}

fn small(r: Rect) -> bool { r.height() < 54.0 }
pub fn travel(r: Rect) -> f32 {
    if small(r) { SMALL_TRAVEL } else { TRAVEL }
}
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Slider(_, []) => vec2(32.0, SMALL_TRAVEL + 14.0),
        Kind::Slider(..) => vec2(32.0, TRAVEL + 16.0),
        Kind::Paddle(..) => vec2(27.0, THROW + 16.0),
        Kind::Button => vec2(20.0, 26.0),
        Kind::Rocker(_) => vec2(24.0, 44.0),
        Kind::Choice(names) => vec2(TONE.x * names.len() as f32, TONE.y),
        Kind::Slide(names) => vec2(TAB.x * names.len() as f32, TAB.y),
        Kind::Switch(names) => vec2(HALF.x + 4.0, HALF.y * names.len() as f32),
        Kind::Silver(_) => Vec2::splat(2.0 * RING),
        _ => Vec2::splat(2.0 * KNOB),
    }
}
fn step(v: f32, n: usize) -> usize { (v * (n as f32 - 1.0)).round() as usize }

pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let of = |x: f32, n: usize| ((x * n as f32) as usize).min(n - 1);
    let d = (at - c.rect.min) / c.rect.size();
    match c.kind {
        Kind::Choice(names) | Kind::Slide(names) => Some(names[of(d.x, names.len())].1 as f32 / (names.len() as f32 - 1.0)),
        Kind::Switch(names) => Some(of(d.y, names.len()) as f32 / (names.len() as f32 - 1.0)),
        _ => None,
    }
}

fn gloss(c: Color32, hot: bool) -> Color32 { mix(c, Color32::WHITE, if hot { 0.22 } else { 0.0 }) }

/// The coloured tip of a slider or lever, lit from above.
fn tip(p: &Pen, c: Pos2, size: Vec2, col: Color32, hot: bool) {
    let r = Rect::from_center_size(c, size);
    p.shadow(r, 1.5, 3.0, 6.0, 210);
    let col = gloss(col, hot);
    p.fill(r, 1.6, mix(col, Color32::BLACK, 0.55));
    p.grad(r.shrink(0.7), &[(0.0, mix(col, Color32::WHITE, 0.45)), (0.2, col), (0.72, mix(col, Color32::BLACK, 0.12)), (1.0, mix(col, Color32::BLACK, 0.45))]);
}
fn slit(p: &Pen, c: Pos2, len: f32) {
    let r = Rect::from_center_size(c, vec2(3.4, len + 8.0));
    p.fill(r.expand(0.7), 2.0, shine(30));
    p.fill(r, 1.6, Color32::BLACK);
}
/// Marks either side of a slit, from its middle.
fn ladder(p: &Pen, c: Pos2, len: f32, n: usize, reach: f32) {
    for i in 0..n {
        let y = c.y + len * (i as f32 / (n as f32 - 1.0) - 0.5);
        for s in [-1.0, 1.0] { p.line(pos2(c.x + s * 3.8, y), pos2(c.x + s * reach, y), 0.9, p.ink().gamma_multiply(0.8)) }
    }
}
/// Print of a few lines that starts at this height.
fn under(p: &Pen, x: f32, top: f32, t: &str, size: f32) {
    p.lines(pos2(x, top + t.split('\n').count() as f32 * (size + 1.2) / 2.0), Align2::CENTER_CENTER, t, size);
}

fn slider(p: &Pen, c: &Placed, col: Color32, marks: &[(f32, &str)], v: f32, ghost: Option<f32>, hot: bool) {
    let (m, len) = (c.rect.center(), travel(c.rect));
    let y = |v: f32| m.y + len * (0.5 - v);
    let little = small(c.rect);
    slit(p, m, len);
    ladder(p, m, len, 6, if little { 8.0 } else { 11.0 });
    if let Some(g) = ghost { p.line(pos2(m.x - 11.0, y(g)), pos2(m.x + 11.0, y(g)), 2.4, AMBER) }
    tip(p, pos2(m.x, y(v)), if little { vec2(14.0, 6.5) } else { TIP }, col, hot);
    if little { return }
    for (at, t) in marks {
        if *at > 0.5 { p.lines(pos2(m.x, m.y - len / 2.0 - 11.0), Align2::CENTER_CENTER, t, SMALL) } else { under(p, m.x, m.y + len / 2.0 + 7.0, t, SMALL) }
    }
    under(p, m.x, m.y + len / 2.0 + 14.0, c.label, SMALL);
}

/// A lever that comes out of its slit and is pushed down.
fn paddle(p: &Pen, c: &Placed, col: Color32, stops: usize, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    let y = |v: f32| m.y + THROW * (v - 0.5);
    slit(p, m, THROW);
    if stops > 1 { ladder(p, m, THROW, stops, 13.0) }
    if stops == 0 {
        // its rest
        for s in [-1.0, 1.0] { p.line(pos2(m.x + s * 4.0, m.y), pos2(m.x + s * 12.5, m.y), 1.2, p.ink()) }
    }
    if let Some(g) = ghost { p.line(pos2(m.x - 12.5, y(g)), pos2(m.x + 12.5, y(g)), 2.4, AMBER) }
    tip(p, pos2(m.x, y(v)), vec2(20.0, 9.0), col, hot);
}

fn rocker(p: &Pen, c: Pos2, size: Vec2, on: bool, ghost: bool, hot: bool) {
    let r = Rect::from_center_size(c, size);
    p.fill(r.expand(1.6), 2.0, shine(30));
    p.fill(r.expand(1.0), 1.6, Color32::BLACK);
    if ghost { p.edge(r.expand(3.0), 2.6, 1.4, AMBER) }
    let g = |x: u8| Color32::from_gray(x + if hot { 22 } else { 0 });
    let (top, bottom) = r.split_top_bottom_at_fraction(0.5);
    // the end that is pushed in lies in shadow, the other catches the light
    let (up, down) = if on { (top, bottom) } else { (bottom, top) };
    p.grad(up, &[(0.0, g(0x66)), (0.14, g(0x3e)), (1.0, g(0x2a))]);
    p.grad(down, &[(0.0, g(0x10)), (1.0, g(0x1c))]);
    p.line(pos2(r.min.x, c.y), pos2(r.max.x, c.y), 0.8, Color32::BLACK);
    if on { p.line(pos2(c.x - size.x * 0.28, r.max.y - 2.6), pos2(c.x + size.x * 0.28, r.max.y - 2.6), 1.6, p.ink()) }
}

fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn knob(p: &Pen, c: Pos2, r: f32, v: f32, ghost: Option<f32>, hot: bool) {
    if let Some(g) = ghost { p.line(c + turn(g) * r, c + turn(g) * (r + 5.0), 2.4, AMBER) }
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * r)), r, 4.0, 8.0, 220);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.disc(c, r, g(0x62), g(0x0c));
    for i in 0..32 {
        let t = std::f32::consts::TAU * i as f32 / 32.0;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * (r - 2.4), c + d * (r - 0.3), 0.8, shade(150));
    }
    p.disc(c, r - 3.0, g(0x3a), g(0x16));
    p.line(c + turn(v) * r * 0.45, c + turn(v) * (r - 0.8), 1.8, Color32::from_gray(0xf2));
}
fn scale(p: &Pen, c: Pos2, r: f32, ends: [&str; 2]) {
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(c + d * (r + 1.6), c + d * (r + if i % 5 == 0 { 4.6 } else { 3.2 }), 0.8, p.ink());
    }
    for (v, t) in [0.0, 1.0].into_iter().zip(ends) { p.bold(c + turn(v) * (r + 7.5) + vec2(0.0, 1.0), Align2::CENTER_CENTER, t, SMALL, p.ink()); }
}

/// A square push button with its name on it; the one that is in lights up.
fn tone(p: &Pen, r: Rect, name: &str, on: bool, ghost: bool, hot: bool) {
    let r = r.shrink2(vec2(0.8, 1.0));
    let col = match name.split('\n').next().unwrap_or("") {
        "Brass" => Color32::from_rgb(0x6e, 0x5a, 0x4c),
        "Funky" => Color32::from_rgb(0x30, 0x30, 0x33),
        "Flute" | "Organ" | "Memory" | "Panel" => Color32::from_rgb(0xe8, 0xe6, 0xde),
        _ => Color32::from_rgb(0xc6, 0xc4, 0xbc),
    };
    let dark = col.r() < 0x80;
    p.fill(r.expand(0.8), 1.4, Color32::BLACK);
    let col = gloss(col, hot);
    let face = if on { r.translate(vec2(0.0, 0.8)) } else { r };
    p.fill(face, 1.2, mix(col, Color32::BLACK, 0.4));
    p.grad(face.shrink(0.8), &[(0.0, mix(col, Color32::WHITE, 0.4)), (0.1, col), (0.9, mix(col, Color32::BLACK, 0.12)), (1.0, mix(col, Color32::BLACK, 0.3))]);
    if ghost { p.edge(r, 1.4, 1.6, AMBER) }
    let ink = if dark { Color32::from_gray(0xf0) } else { Color32::from_gray(0x12) };
    let lines = name.split('\n').count() as f32;
    for (i, t) in name.split('\n').enumerate() {
        let y = face.min.y + 13.0 + (i as f32 - (lines - 1.0) / 2.0) * 6.4;
        let wide = p.p.layout_no_wrap(t.into(), FontId::new(5.6 * p.s, moulded::lettering()), ink).size().x / p.s;
        p.bold(pos2(face.center().x, y), Align2::CENTER_CENTER, t, 5.6 * ((TONE.x - 3.4) / wide).min(1.0), ink);
    }
    // a lamp along its foot
    let lamp = Rect::from_center_size(pos2(face.center().x, face.max.y - 4.6), vec2(14.0, 3.0));
    if on { for (grow, a) in [(3.0, 0.18), (1.4, 0.4)] { p.fill(lamp.expand(grow), 3.0, RED.gamma_multiply(a)) } }
    p.fill(lamp, 1.2, if on { RED } else { mix(col, Color32::BLACK, 0.5) });
}

/// Leather cloth, only where it stays in sight.
fn leather(p: &Pen, r: Rect) {
    p.grad(r, &[(0.0, Color32::from_gray(0x1e)), (1.0, Color32::from_gray(0x14))]);
    let mut rnd = synth_noise(r.min.y as u32 + 41);
    let mut m = Mesh::default();
    for _ in 0..(r.area() / 38.0) as usize {
        let at = r.min + vec2(rnd() * (r.width() - 2.0), rnd() * (r.height() - 1.5));
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0 + rnd(), 0.8 + 0.5 * rnd()))), if rnd() > 0.55 { shine(9) } else { shade(75) });
    }
    p.p.add(Shape::mesh(m));
}
fn plate(p: &Pen, r: Rect) {
    p.fill(r.expand(2.0), 3.0, Color32::BLACK);
    p.grad(r, &[(0.0, p.style.top), (1.0, p.style.bottom)]);
    p.edge(r.shrink(3.0), 4.0, 1.3, p.ink());
}

/// The lid's print: how the sound goes, with what moves it below.
fn diagram(p: &Pen) {
    let ink = p.ink();
    let boxed = |x: f32, y: f32, name: &str| {
        let r = Rect::from_center_size(pos2(x, y), vec2(34.0, 22.0));
        p.edge(r, 1.0, 1.1, ink);
        p.lines(r.center(), Align2::CENTER_CENTER, name, 5.6);
    };
    let arrow = |a: Pos2, b: Pos2| {
        p.line(a, b, 1.0, ink);
        let d = (b - a).normalized();
        for s in [-1.0, 1.0] { p.line(b, b - d * 4.0 + d.rot90() * 2.2 * s, 1.0, ink) }
    };
    const Y: f32 = 110.0;
    for (x, name) in [(52.0, "VCO"), (104.0, "Wave\nshape"), (164.0, "HPF"), (212.0, "LPF"), (266.0, "VCA"), (314.0, "Level")] { boxed(x, Y, name) }
    for x in [69.0, 121.0, 181.0, 229.0, 283.0] { arrow(pos2(x, Y), pos2(x + if x == 121.0 { 26.0 } else if x == 229.0 { 20.0 } else { if x == 69.0 { 18.0 } else { 14.0 } }, Y)) }
    // the sine goes round the filters
    p.path(pos2(104.0, Y - 11.0), &[(0.0, 0.0), (0.0, -11.0), (134.0, -11.0), (134.0, 11.0)], 1.0);
    p.lines(pos2(170.0, Y - 28.0), Align2::CENTER_CENTER, "~sine", 5.6);
    for (x, y, name) in [(104.0, 172.0, "PWM\nosc"), (188.0, 172.0, "~env"), (266.0, 172.0, "~env")] { boxed(x, y, name) }
    arrow(pos2(104.0, 161.0), pos2(104.0, 121.0));
    arrow(pos2(266.0, 161.0), pos2(266.0, 121.0));
    p.path(pos2(188.0, 161.0), &[(0.0, 0.0), (0.0, -14.0), (-24.0, -14.0), (-24.0, -22.0)], 1.0);
    arrow(pos2(164.0, 141.0), pos2(164.0, 121.0));
    p.line(pos2(188.0, 147.0), pos2(212.0, 147.0), 1.0, ink);
    arrow(pos2(212.0, 147.0), pos2(212.0, 121.0));
    for (x, y, t) in [(52.0, 131.0, "Feet"), (188.0, 191.0, "Filter\nenvelope"), (266.0, 191.0, "Amplifier\nenvelope")] { under(p, x, y, t, SMALL) }
    p.line(pos2(180.0, 218.0), pos2(334.0, 218.0), 1.0, ink);
    for x in [224.0, 314.0] { arrow(pos2(x, 218.0), pos2(x, 121.0)) }
    under(p, 257.0, 222.0, "Initial touch   After touch", SMALL);
}

fn lid(p: &Pen, open: bool, hot: bool) {
    let r = Rect::from_x_y_ranges(LID, TOP);
    let ink = p.ink();
    if open {
        // its bare underside, and what the rows beside it are
        p.fill(r, 2.0, Color32::BLACK);
        p.grad(r.shrink(2.0), &[(0.0, Color32::from_gray(0x2c)), (1.0, Color32::from_gray(0x1a))]);
        p.edge(r.shrink(5.0), 2.0, 1.0, ink.gamma_multiply(0.5));
        for i in 0..4 {
            let y = memory_y(i);
            p.bold(pos2(LID.max - 16.0, y - 4.0), Align2::RIGHT_CENTER, ["MEMORY 1", "MEMORY 2", "MEMORY 3", "MEMORY 4"][i], 8.6, ink);
            p.bold(pos2(LID.max - 16.0, y + 7.0), Align2::RIGHT_CENTER, if i % 2 == 0 { "UPPER ROW OF THE TONE SELECTOR" } else { "LOWER ROW OF THE TONE SELECTOR" }, SMALL, ink.gamma_multiply(0.75));
        }
    } else {
        plate(p, r);
        diagram(p);
        p.line(pos2(LID.min + 8.0, 252.0), pos2(LID.max - 8.0, 252.0), 1.2, ink);
    }
    let c = pos2(if open { LID.min + 48.0 } else { r.center().x }, if open { r.center().y } else { 276.0 });
    let grip = Rect::from_center_size(c, vec2(64.0, 15.0));
    p.fill(grip.expand(1.0), 3.0, shine(if hot { 70 } else { 36 }));
    p.grad(grip, &[(0.0, Color32::BLACK), (1.0, Color32::from_gray(if hot { 0x34 } else { 0x20 }))]);
    p.bold(c, Align2::CENTER_CENTER, if open { "CLOSE" } else { "MEMORIES" }, 6.6, ink);
}
/// The middle of a memory's sliders.
fn memory_y(i: usize) -> f32 { MEMORY_TOP + MEMORY_STEP * i as f32 }

fn corner(p: &Pen, at: Pos2, sx: f32, sy: f32) {
    let g = Color32::from_gray;
    let r = Rect::from_two_pos(at, at + vec2(17.0 * sx, 17.0 * sy));
    p.shadow(r, 7.0, 2.0, 4.0, 200);
    p.fill(r, 6.0, g(0x5c));
    p.grad(r.shrink(1.6), &[(0.0, g(0xe4)), (0.4, g(0xb0)), (1.0, g(0x74))]);
    p.disc(r.center(), 2.6, g(0x9a), g(0x3a));
}

fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    // a knob that stands on another comes first, for the mouse, and is painted last
    for c in l.controls.iter().rev() {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand(2.0), 4.0, AMBER.gamma_multiply(0.45)) }
        let m = c.rect.center();
        match c.kind {
            Kind::Slider(col, marks) => slider(p, c, col, marks, at, ghost, hot),
            Kind::Paddle(col, rests) => {
                paddle(p, c, col, if rests { 0 } else { q.steps().map_or(1, |n| n + 1) }, at, ghost, hot);
                p.lines(pos2(m.x, PLATE.min + if c.label.contains('\n') { 24.0 } else { 27.0 }), Align2::CENTER_CENTER, c.label, 5.2);
            }
            Kind::Button => rocker(p, m, vec2(8.0, 20.0), at > 0.5, ghost.is_some(), hot),
            Kind::Rocker(r) => {
                rocker(p, m, vec2(12.0, 28.0), (at > 0.5) != r.first_is_on, ghost.is_some(), hot);
                p.lines(m - vec2(0.0, 22.0), Align2::CENTER_CENTER, r.ends[0], SMALL);
                under(p, m.x, m.y + 18.0, r.ends[1], SMALL);
            }
            Kind::Choice(names) => for (i, (name, s)) in names.iter().enumerate() {
                let r = Rect::from_min_size(c.rect.min + vec2(TONE.x * i as f32, 0.0), TONE);
                tone(p, r, name, step(at, names.len()) == *s as usize, ghost.is_some(), hot);
            },
            Kind::Slide(names) => for (i, (name, s)) in names.iter().enumerate() {
                let r = Rect::from_min_size(c.rect.min + vec2(TAB.x * i as f32, 0.0), TAB);
                let on = step(at, names.len()) == *s as usize;
                p.fill(r, 0.0, Color32::from_gray(0x06));
                let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
                p.grad(r.shrink2(vec2(1.0, 1.5)), &[(0.0, g(if on { 0x12 } else { 0x4c })), (0.1, g(if on { 0x18 } else { 0x2c })), (1.0, g(0x18))]);
                p.bold(pos2(r.center().x, r.center().y + 2.0), Align2::CENTER_CENTER, &name.to_uppercase(), 4.6, p.ink());
                p.fill(Rect::from_center_size(pos2(r.center().x, r.max.y - 6.0), vec2(16.0, 2.6)), 1.0, if on { RED } else { Color32::from_gray(0x3a) });
                if ghost.is_some() { p.edge(r, 1.0, 1.4, AMBER) }
            },
            Kind::Switch(names) => {
                for (i, name) in names.iter().enumerate() {
                    let r = Rect::from_min_size(pos2(m.x - HALF.x / 2.0, c.rect.min.y + HALF.y * i as f32), HALF);
                    let on = step(at, names.len()) == i;
                    p.fill(r.expand(0.8), 1.2, Color32::BLACK);
                    let col = gloss(if on { Color32::from_gray(0xba) } else { Color32::from_gray(0xec) }, hot);
                    p.grad(r.shrink(0.6), &[(0.0, mix(col, Color32::WHITE, 0.5)), (0.2, col), (1.0, mix(col, Color32::BLACK, 0.25))]);
                    if on { p.fill(Rect::from_center_size(r.center(), vec2(8.0, 3.0)), 1.2, RED) }
                    p.lines(pos2(r.max.x + 4.0, r.center().y), Align2::LEFT_CENTER, name, SMALL);
                }
                if ghost.is_some() { p.edge(c.rect, 2.0, 1.4, AMBER) }
                under(p, m.x + 6.0, c.rect.max.y + 5.0, c.label, SMALL);
            }
            Kind::Silver(_) => {
                scale(p, m, RING, ["b", "#"]);
                knob(p, m, RING, at, ghost, hot);
            }
            Kind::Tuning => knob(p, m, KNOB - 1.0, at, ghost, hot),
            k => {
                scale(p, m, KNOB, if let Kind::Dial(ends) = k { [ends[0].1, ends[1].1] } else { ["0", "10"] });
                knob(p, m, KNOB, at, ghost, hot);
                under(p, m.x, m.y + KNOB + 13.0, c.label, SMALL);
            }
        }
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let g = Color32::from_gray;
    p.grad(Rect::from_min_max(pos2(END, 0.0), pos2(w - END, h)), &[(0.0, g(0x16)), (1.0, g(0x12))]);
    for r in [Rangef::new(0.0, TOP.min), Rangef::new(h - 14.0, h)] { leather(p, Rect::from_x_y_ranges(Rangef::new(END, w - END), r)) }

    p.bold(pos2(48.0, 24.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 8.0, ink);
    let sounding = sh.sounding();
    for (x, name, on, col) in [(840.0, "GATE", sounding != 0, RED), (896.0, "LEARN", sh.learning().is_some(), AMBER)] {
        light(p, pos2(x, 24.0), on, col);
        p.bold(pos2(x + 8.0, 24.0), Align2::LEFT_CENTER, name, 6.6, ink);
    }
    display(p, l, ps, sh, v, preset, 0x4c);

    lid(p, v.lid, v.hover == Some(Hit::Lid));
    plate(p, Rect::from_x_y_ranges(Rangef::new(SLIDERS, SIDE.max), TOP));
    plate(p, Rect::from_x_y_ranges(SIDE, PLATE));

    // the ribbon: felt in a shallow groove, under the name
    plate(p, Rect::from_x_y_ranges(SIDE, STRIP));
    p.fill(RIBBON.expand(1.4), 2.0, shine(28));
    p.fill(RIBBON, 1.5, Color32::BLACK);
    p.grad(RIBBON.shrink(1.6), &[(0.0, Color32::from_rgb(0x20, 0x14, 0x12)), (0.5, Color32::from_rgb(0x34, 0x20, 0x1c)), (1.0, Color32::from_rgb(0x24, 0x16, 0x14))]);
    let finger = sh.ribbon();
    if v.hover == Some(Hit::Ribbon) || finger.is_some() { p.edge(RIBBON, 1.5, 1.0, ink.gamma_multiply(0.6)) }
    if let Some(x) = finger {
        let at = pos2(RIBBON.min.x + RIBBON.width() * x, RIBBON.center().y);
        for (r, a) in [(16.0, 0.12), (10.0, 0.25), (6.0, 0.6)] { p.p.circle_filled(p.at(at), r * p.s, AMBER.gamma_multiply(a)); }
    }
    for i in 0..10 {
        let a = std::f32::consts::TAU * i as f32 / 10.0;
        p.print(pos2(720.0, 430.0) + vec2(a.cos(), a.sin()) * 0.7, &def.name.to_uppercase(), 15.0, ink);
    }

    // the blocks beside the keys
    for x in [Rangef::new(SIDE.min, KEYBED.min - 5.0), Rangef::new(KEYBED.max + 5.0, SIDE.max)] {
        let r = Rect::from_x_y_ranges(x, Rangef::new(KEYS - 2.0, h - 14.0));
        p.fill(r.expand(1.5), 3.0, Color32::BLACK);
        p.grad(r, &[(0.0, g(0x2c)), (0.04, p.style.top), (1.0, p.style.bottom)]);
        p.edge(r, 3.0, 0.8, shine(36));
    }
    p.fill(Rect::from_x_y_ranges(KEYBED, Rangef::new(KEYS - 2.0, h - 12.0)), 0.0, g(0x06));
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_x_y_ranges(KEYBED, Rangef::new(KEYS - 2.0, KEYS + 12.0)), &[(0.0, shade(220)), (1.0, shade(0))]);

    for [x0, y0, x1, y1] in &l.rules { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 1.0, ink) }
    for (x, y, t) in &l.prints { p.lines(pos2(*x, *y), Align2::CENTER_CENTER, t, if t.contains('\n') || *y > KEYS { SMALL } else { 6.4 }) }
    controls(p, l, ps, sh, v);

    for (x, right) in [(0.0, false), (w - END, true)] { end(p, Rect::from_min_size(pos2(x, 0.0), vec2(END, h)), right) }
    for (x, sx) in [(END, 1.0), (w - END, -1.0)] {
        for (y, sy) in [(0.0, 1.0), (h, -1.0)] { corner(p, pos2(x, y), sx, sy) }
    }
}
