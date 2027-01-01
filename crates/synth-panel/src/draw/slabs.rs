//! The slabs look: a silver-green plate between wooden cheeks, with flat sliders, one large knob and two rows of rhythms' names over ten white slabs of keys, and a black lid behind it. What the
//! original has under that lid stands in front of it here: a board with its trimmers. Ours too are the strip of the voices' names, which play them, and what is on the lid.
use super::*;
use super::buttoned::{fitted, lever, text};
use crate::grid::Part;
use crate::slabs::Slabs;

const W: f32 = 1200.0;
const CHEEK: f32 = 26.0;
/// Where the lid ends, and the board, and the plate, and its green edge.
const LID: f32 = 54.0;
const BOARD: f32 = 168.0;
const PLATE: f32 = 462.0;
const EDGE: f32 = 480.0;
const FLOOR: f32 = 588.0;
const H: f32 = 640.0;
/// How far a slider's cap goes.
pub const TRAVEL: f32 = 140.0;
/// The middle of the first key, how far they are apart, and the two rows of names.
const KEYS: (f32, f32) = (110.0, 82.0);
const NAMES: [f32; 2] = [404.0, 438.0];

const WOOD: [Color32; 2] = [Color32::from_rgb(0x6c, 0x3c, 0x2a), Color32::from_rgb(0x4a, 0x27, 0x1b)];
const METAL: [Color32; 2] = [Color32::from_rgb(0xc9, 0xd0, 0xae), Color32::from_rgb(0xb7, 0xc0, 0x9b)];
const GREEN: Color32 = Color32::from_rgb(0x35, 0x82, 0x3b);
const INK: Color32 = Color32::from_rgb(0x1c, 0x20, 0x1a);
const GOLD: Color32 = Color32::from_rgb(0x8a, 0x5e, 0x10);
const BLUE: Color32 = Color32::from_rgb(0x3d, 0x7d, 0xc0);
const YELLOW: Color32 = Color32::from_rgb(0xee, 0xcd, 0x1e);
const PRINT: Color32 = Color32::from_rgb(0xe4, 0xe2, 0xd4);
const IVORY: Color32 = Color32::from_rgb(0xe6, 0xe0, 0xb8);
const LAQUER: [Color32; 2] = [Color32::from_rgb(0x4e, 0x38, 0x1f), Color32::from_rgb(0x3b, 0x2a, 0x18)];

/// Laid out for a panel of 1200 by 640. Every control has a place of its own: a `Fader`, whose section's accent is its cap's colour; `BigDial`; a `Tuning` as a trimmer on the board; a `Switch` with two
/// positions as an upright toggle; a `Slide` on the lid; the keys as a `Set` without names, a `Cap` beside them and a `Value` on the plate.
pub(crate) const fn style(b: &'static Slabs) -> Style { Style { top: METAL[0], bottom: METAL[1], ink: INK, look: Look::Slabs(b) } }
/// The caps of the two kinds of slider.
pub const CAPS: [Color32; 2] = [BLUE, YELLOW];

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(CHEEK, LID), pos2(w - CHEEK, PLATE)),
        keys: Rect::from_min_size(pos2(-100.0, -100.0), Vec2::ZERO),
        range: (36, 36),
        black_h: 0.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(834.0, 15.0), vec2(290.0, 26.0)),
        effects: Rect::from_min_size(pos2(700.0, 16.0), vec2(90.0, 24.0)),
        list: Rect::from_min_max(pos2(34.0, LID), pos2(w - 34.0, H - 16.0)),
    }
}
/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Fader => vec2(64.0, TRAVEL + 24.0),
        Kind::BigDial(_) => Vec2::splat(116.0),
        Kind::Tuning => vec2(70.0, 48.0),
        Kind::Switch(_) => vec2(64.0, 62.0),
        Kind::Slide(_) => vec2(110.0, 40.0),
        Kind::Cap(_) => vec2(84.0, 80.0),
        Kind::Set(_) => vec2(KEYS.1 * 10.0, FLOOR - EDGE),
        Kind::Value => vec2(132.0, 22.0),
        _ => vec2(44.0, 44.0),
    }
}
fn key(i: usize) -> Rect { Rect::from_min_max(pos2(KEYS.0 + KEYS.1 * (i as f32 - 0.5) + 1.5, EDGE - 8.0), pos2(KEYS.0 + KEYS.1 * (i as f32 + 0.5) - 1.5, FLOOR - 6.0)) }
/// Where the mouse finds a voice's name.
pub fn place(part: Part) -> Rect {
    match part {
        Part::Name(n) => Rect::from_center_size(pos2(69.0 + 75.9 * n as f32, 612.0), vec2(71.0, 26.0)),
        _ => Rect::NOTHING,
    }
}
/// Where a pointer looks: 0 at the lower left, 1 at the lower right.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    match c.kind {
        Kind::Set(_) if !dragging => (0..10).find(|i| key(*i).contains(at)).map(|i| i as f32 / steps.unwrap_or(1) as f32),
        Kind::Switch(_) => Some(if at.y > c.rect.center().y { 1.0 } else { 0.0 }),
        Kind::Slide(_) => buttoned::pointed(c, now, steps, at, dragging),
        _ => None,
    }
}

fn lamp(p: &Pen, at: Pos2, on: bool, c: Color32) {
    if on { for (k, a) in [(2.2, 0.16), (1.5, 0.3)] { p.p.circle_filled(p.at(at), 11.0 * k * p.s, c.gamma_multiply(a)); } }
    p.disc(at, 14.0, Color32::from_gray(0x30), Color32::from_gray(0x06));
    let c = if on { c } else { mix(c, Color32::BLACK, 0.72) };
    p.disc(at, 10.5, mix(c, Color32::WHITE, if on { 0.5 } else { 0.1 }), c);
}
fn controls(p: &Pen, b: &Slabs, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(Rect::from_center_size(m, c.rect.size().min(vec2(110.0, 180.0))), 6.0, AMBER.gamma_multiply(0.6)) }
        let step = (at * q.steps().unwrap_or(1) as f32).round() as usize;
        match c.kind {
            Kind::Fader => {
                let y = |v: f32| m.y + TRAVEL * (0.5 - v);
                for i in 0..=10 { p.line(pos2(m.x - 36.0, y(i as f32 / 10.0)), pos2(m.x + 36.0, y(i as f32 / 10.0)), 0.8, INK.gamma_multiply(0.45)) }
                for i in [0, 5, 10] { text(p, pos2(m.x + 44.0, y(i as f32 / 10.0)), &i.to_string(), 8.0, INK); }
                p.fill(Rect::from_center_size(m, vec2(10.0, TRAVEL + 16.0)), 4.0, Color32::from_gray(0x0a));
                if let Some(g) = ghost { p.line(pos2(m.x - 30.0, y(g)), pos2(m.x + 30.0, y(g)), 3.0, AMBER) }
                let cap = Rect::from_center_size(pos2(m.x, y(at)), vec2(50.0, 27.0));
                p.shadow(cap, 10.0, 3.0, 6.0, 120);
                p.fill(cap, 10.0, Color32::from_gray(0x80));
                p.fill(cap.shrink(1.5), 9.0, Color32::from_gray(if hot { 0xff } else { 0xe0 }));
                p.fill(cap.shrink2(vec2(5.5, 5.0)), 7.0, mix(c.accent, Color32::WHITE, if hot { 0.2 } else { 0.0 }));
                text(p, pos2(m.x, m.y + TRAVEL / 2.0 + 26.0), &c.label.to_uppercase(), 10.0, INK);
            }
            Kind::BigDial(_) => {
                for i in 0..=10 { p.disc(m + turn(i as f32 / 10.0) * 60.0, 2.2, INK, INK) }
                if let Some(g) = ghost { p.disc(m + turn(g) * 60.0, 4.5, AMBER, AMBER) }
                p.shadow(Rect::from_center_size(m, Vec2::splat(100.0)), 50.0, 6.0, 12.0, 120);
                p.disc(m, 50.0, Color32::from_gray(0xf0), Color32::from_gray(0xa8));
                let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
                p.disc(m, 35.0, g(0x3a), g(0x10));
                for i in 0..48 { let d = Vec2::angled(i as f32 * std::f32::consts::TAU / 48.0); p.line(m + d * 30.0, m + d * 35.0, 1.4, shade(170)) }
                p.disc(m, 27.0, g(0x2c), g(0x1c));
                p.line(m + turn(at) * 14.0, m + turn(at) * 49.0, 3.2, Color32::WHITE);
                p.line(m + turn(at) * 36.0, m + turn(at) * 49.0, 3.2, Color32::from_gray(0x18));
                for (x, t) in [(-46.0, "SLOW"), (46.0, "FAST")] { text(p, m + vec2(x, 66.0), t, 8.0, INK); }
                text(p, m + vec2(0.0, 80.0), &c.label.to_uppercase(), 10.0, INK);
                text(p, m + vec2(0.0, 65.0), &q.text(at), 10.0, INK);
            }
            Kind::Tuning => {
                let r = 13.0;
                p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 2.0, 5.0, 150);
                p.disc(m, r + 2.5, Color32::from_gray(0xb8), Color32::from_gray(0x60));
                p.disc(m, r, mix(BLUE, Color32::WHITE, if hot { 0.45 } else { 0.25 }), mix(BLUE, Color32::BLACK, 0.25));
                if let Some(g) = ghost { p.line(m + turn(g) * (r + 2.0), m + turn(g) * (r + 8.0), 2.6, AMBER) }
                p.line(m - turn(at) * (r * 0.7), m + turn(at) * (r * 0.9), 2.6, Color32::from_gray(0x12));
                p.disc(m + turn(at) * (r * 0.72), 2.4, Color32::WHITE, Color32::WHITE);
                for i in [0.0, 0.5, 1.0] { p.line(m + turn(i) * (r + 4.0), m + turn(i) * (r + 7.0), 1.2, PRINT) }
                fitted(p, m + vec2(0.0, 27.0), &c.label.to_uppercase(), 8.6, 84.0, PRINT);
            }
            Kind::Switch(names) => {
                p.fill(Rect::from_center_size(m, vec2(28.0, 54.0)), 14.0, Color32::from_gray(0x0c));
                let y = m.y + if step == 0 { -14.0 } else { 14.0 };
                p.grad(Rect::from_min_max(pos2(m.x - 6.0, m.y.min(y)), pos2(m.x + 6.0, m.y.max(y))), &[(0.0, Color32::from_gray(0xc8)), (1.0, Color32::from_gray(0x80))]);
                p.disc(pos2(m.x, y), if hot { 11.0 } else { 10.0 }, Color32::WHITE, Color32::from_gray(0x8a));
                for (i, t) in names.iter().enumerate() { if !t.is_empty() { text(p, m + vec2(0.0, if i == 0 { -36.0 } else { 36.0 }), &t.to_uppercase(), 8.2, if i == step { Color32::from_rgb(0xa0, 0x30, 0x10) } else { INK }); } }
                if !c.label.is_empty() { text(p, m + vec2(0.0, 49.0), &c.label.to_uppercase(), 10.0, INK); }
            }
            Kind::Slide(names) => lever(p, c, names.iter().position(|x| x.1 as usize == step).unwrap_or(0), names, PRINT, hot),
            Kind::Value => {
                text(p, m - vec2(0.0, 19.0), &c.label.to_uppercase(), 8.6, INK);
                p.fill(c.rect, 3.0, Color32::from_gray(if hot { 0x30 } else { 0x12 }));
                p.edge(c.rect, 3.0, 1.0, INK);
                // the switch says which of a key's two names counts
                let lower = ps[b.lower].value() > 0.5;
                let name = match step { 0 => "OFF".to_string(), i => b.names[(i - 1).min(9) + if lower { 10 } else { 0 }].to_uppercase() };
                fitted(p, m, &name, 10.0, c.rect.width() - 10.0, AMBER);
                if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 2.0), vec2(3.0, 6.0)), 0.0, AMBER) }
            }
            Kind::Cap(_) => {
                let down = at > 0.5;
                let r = Rect::from_center_size(m + vec2(0.0, if down { 5.0 } else { 0.0 }), vec2(78.0, 62.0));
                text(p, pos2(m.x, EDGE - 9.0), &c.label.to_uppercase(), 9.6, Color32::WHITE);
                slab(p, r, IVORY, down, hot);
            }
            Kind::Set(_) => {
                let also = ps[b.and].plain() as usize;
                for i in 0..10 {
                    let down = i == step || i + 1 == also;
                    let r = key(i).translate(vec2(0.0, if down { 5.0 } else { 0.0 }));
                    slab(p, r, Color32::from_rgb(0xf4, 0xf4, 0xee), down, hot && !down);
                    if down { p.disc(pos2(r.center().x, r.max.y - 24.0), 4.2, if i == step { AMBER } else { BLUE }, if i == step { AMBER } else { BLUE }) }
                }
            }
            _ => {}
        }
    }
}
/// A key like a flat block: its top, and its front below an edge.
fn slab(p: &Pen, r: Rect, c: Color32, down: bool, hot: bool) {
    p.shadow(r, 4.0, if down { 1.0 } else { 5.0 }, 7.0, 160);
    let c = if hot { mix(c, Color32::WHITE, 0.5) } else { c };
    p.fill(r, 4.0, mix(c, Color32::BLACK, 0.3));
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.max.y - 16.0)), &[(0.0, mix(c, Color32::BLACK, 0.16)), (0.12, c), (1.0, mix(c, Color32::BLACK, if down { 0.1 } else { 0.03 }))]);
    p.grad(Rect::from_min_max(pos2(r.min.x, r.max.y - 15.0), r.max - vec2(0.0, 1.0)), &[(0.0, mix(c, Color32::BLACK, 0.1)), (1.0, mix(c, Color32::BLACK, 0.24))]);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, b: &Slabs, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let mut rnd = synth_noise(66);
    p.fill(Rect::from_min_max(pos2(0.0, 0.0), pos2(W, H)), 0.0, Color32::from_gray(0x16));
    // the lid, and the board in front of it
    p.grad(Rect::from_min_max(pos2(CHEEK, 0.0), pos2(W - CHEEK, LID)), &[(0.0, Color32::from_gray(0x2c)), (1.0, Color32::from_gray(0x1c))]);
    let board = Rect::from_min_max(pos2(CHEEK, LID), pos2(W - CHEEK, BOARD));
    p.grad(board, &[(0.0, LAQUER[0]), (1.0, LAQUER[1])]);
    for i in 0..11 {
        let y = LID + 8.0 + 9.6 * i as f32;
        let (x, w) = (40.0 + rnd() * 500.0, 200.0 + rnd() * 500.0);
        p.line(pos2(x, y), pos2(x + w, y), 2.2, Color32::from_rgb(0x6a, 0x50, 0x2c).gamma_multiply(0.6));
    }
    p.grad(Rect::from_min_size(board.min, vec2(board.width(), 8.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    for (x, w, t) in [(377.0, 640.0, "LEVELS"), (867.0, 272.0, "QUIJADA AND GUIRO"), (1081.0, 88.0, "GAIN")] {
        p.line(pos2(x - w / 2.0, 72.0), pos2(x + w / 2.0, 72.0), 1.0, PRINT.gamma_multiply(0.6));
        p.fill(Rect::from_center_size(pos2(x, 72.0), vec2(8.0 * t.len() as f32 + 6.0, 12.0)), 0.0, LAQUER[0]);
        text(p, pos2(x, 72.0), t, 8.8, PRINT);
    }
    // the plate, its green edge and the dark under the keys
    let plate = Rect::from_min_max(pos2(CHEEK, BOARD), pos2(W - CHEEK, PLATE));
    p.shadow(plate, 2.0, 3.0, 10.0, 200);
    p.grad(plate, &[(0.0, mix(METAL[0], Color32::WHITE, 0.25)), (0.04, METAL[0]), (1.0, METAL[1])]);
    for _ in 0..240 {
        let (x, y) = (CHEEK + rnd() * (W - 2.0 * CHEEK - 120.0), BOARD + rnd() * (PLATE - BOARD));
        p.line(pos2(x, y), pos2(x + 120.0, y), 0.6, if rnd() > 0.5 { shine(7) } else { shade(5) });
    }
    p.grad(Rect::from_min_max(pos2(CHEEK, PLATE), pos2(W - CHEEK, EDGE + 26.0)), &[(0.0, mix(GREEN, Color32::WHITE, 0.15)), (1.0, mix(GREEN, Color32::BLACK, 0.35))]);
    for x in [0.0, W - CHEEK] { p.grad(Rect::from_min_size(pos2(x, 0.0), vec2(CHEEK, H)), &[(0.0, WOOD[0]), (1.0, WOOD[1])]) }
    for _ in 0..50 {
        let (x, y) = (rnd() * (CHEEK - 2.0), rnd() * (H - 180.0));
        for left in [0.0, W - CHEEK] { p.line(pos2(left + x, y), pos2(left + x + 1.5, y + 180.0), 0.8, if rnd() > 0.5 { shine(12) } else { shade(50) }) }
    }

    p.p.text(p.at(pos2(46.0, 28.0)), Align2::LEFT_CENTER, def.name, FontId::new(23.0 * p.s, lettering()), PRINT);
    p.bold(pos2(214.0, 30.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 9.4, Color32::from_gray(0x9a));
    // the small white plate at the left, with our name
    let name = Rect::from_center_size(pos2(118.0, 236.0), vec2(136.0, 58.0));
    p.fill(name.expand(1.5), 4.0, Color32::from_gray(0x70));
    p.fill(name, 3.0, Color32::from_gray(0xf2));
    p.p.text(p.at(name.center()), Align2::CENTER_CENTER, def.name, FontId::new(16.5 * p.s, lettering()), INK);

    let (lower, chosen, also) = (ps[b.lower].value() > 0.5, ps[b.key].plain() as usize, ps[b.and].plain() as usize);
    for i in 0..20 {
        let (row, k) = (i / 10, i % 10);
        let on = (row == 1) == lower && (k == chosen || k + 1 == also);
        let at = pos2(KEYS.0 + KEYS.1 * k as f32, NAMES[row]);
        if on { p.fill(Rect::from_center_size(at, vec2(KEYS.1 - 4.0, 17.0)), 3.0, Color32::from_rgb(0xf6, 0xf3, 0xc4)) }
        fitted(p, at, &b.names[i].to_uppercase(), 9.8, KEYS.1 - 8.0, if row == 0 { INK } else { GOLD });
    }
    for k in 0..10 {
        let at = pos2(KEYS.0 + KEYS.1 * k as f32, PLATE - 5.0);
        let tri = [at + vec2(0.0, -4.0), at + vec2(-3.0, 3.0), at + vec2(3.0, 3.0)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, INK, Stroke::NONE));
    }
    // the lamps that say which row counts; the one that does beats while the rhythm runs
    let dark = sh.light.load(Relaxed) && sh.step.load(Relaxed) % 12 >= 6;
    for (row, c) in [(0, Color32::from_rgb(0x38, 0xc8, 0x58)), (1, Color32::from_rgb(0xe8, 0x38, 0x2c))] { lamp(p, pos2(980.0, NAMES[row] + if row == 0 { -8.0 } else { 6.0 }), (row == 1) == lower && !dark, c) }

    let sounding = sh.sounding();
    for (i, (t, key)) in b.pads.iter().enumerate() {
        let r = place(Part::Name(i as u8));
        let (lit, hot) = (sounding >> key & 1 == 1, v.hover == Some(Hit::Grid(Part::Name(i as u8))));
        p.fill(r, 4.0, if lit { AMBER } else { Color32::from_gray(if hot { 0x48 } else { 0x2c }) });
        p.edge(r, 4.0, 1.0, Color32::from_gray(0x58));
        fitted(p, r.center(), &t.to_uppercase(), 8.8, r.width() - 6.0, if lit { Color32::BLACK } else { PRINT });
    }
    controls(p, b, l, ps, sh, v);
    display(p, l, ps, sh, v, preset, 0x4c);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_keys_and_names_do_not_overlap() {
        let all: Vec<Rect> = (0..10).map(key).chain((0..15).map(|i| place(Part::Name(i)))).collect();
        for (i, a) in all.iter().enumerate() { for b in &all[..i] { assert!(!a.intersects(*b), "{a:?} {b:?}") } }
        assert!(all.iter().all(|r| r.min.x > CHEEK && r.max.x < W - CHEEK && r.max.y < H));
    }
}
