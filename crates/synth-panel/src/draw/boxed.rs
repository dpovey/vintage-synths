//! The boxed look: a black face with white print in a dark wooden box. Thin lines part it into a column with two knobs and a white button, sliders over four program buttons, two large knobs
//! over four round buttons, and a column that starts it; below lie two rows of coloured buttons with a rhythm's name over each. What the original lacks is a strip of the voices' names under
//! them, which play them, and a drawer with the programs.
use super::*;
use super::buttoned::{fitted, lamp, lever, text};
use crate::boxed::Boxed;
use crate::grid::{Part, STEPS};

const W: f32 = 1200.0;
const CASE: f32 = 640.0;
/// How far a slider's cap goes.
pub const TRAVEL: f32 = 150.0;
/// The rhythms' buttons: eleven in the lower row, and six at the right end of the upper one.
const KEYS: (f32, f32) = (288.0, 67.0);
const ROWS_Y: [f32; 2] = [438.0, 526.0];
const KEY: Vec2 = vec2(60.0, 42.0);
const UPPER: usize = 6;
/// The programs'.
const PROGRAM: f32 = 66.0;

const WOOD: [Color32; 2] = [Color32::from_rgb(0x4a, 0x35, 0x26), Color32::from_rgb(0x2c, 0x1e, 0x15)];
const FACE: Color32 = Color32::from_rgb(0x17, 0x17, 0x19);
const PRINT: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xe2);
const DIM: Color32 = Color32::from_rgb(0x8e, 0x8e, 0x8a);
const IVORY: Color32 = Color32::from_rgb(0xee, 0xea, 0xdc);
/// The buttons' colours, by the kind of rhythm.
const YELLOW: Color32 = Color32::from_rgb(0xe2, 0xb9, 0x3c);
const ORANGE: Color32 = Color32::from_rgb(0xdd, 0x7a, 0x30);
const RED: Color32 = Color32::from_rgb(0xb8, 0x3c, 0x34);
const BLUE: Color32 = Color32::from_rgb(0x55, 0x86, 0xa8);
fn colour(i: usize) -> Color32 {
    match i { 0..=3 => YELLOW, 4 | 5 => ORANGE, 6 => BLUE, 7..=12 => IVORY, _ => RED }
}

/// Black with white print in a wooden box, laid out for a panel of 1200 by 640. Every control has a place of its own: `Fader`, `Rotary` with as many positions as it names, `BigDial`, `Slide`, a `Cap`
/// as a large white button or a small round black one, a `Pad` as a white button that is held, a `Set` without names as the rhythms' buttons and one with names as a row of its own, and a
/// `Value`. In the drawer `Slide`, `Value` and `Steps`. `Section::light` is the lamp that beats; the engine's first reading is 1 while a variation is on or to come.
pub(crate) const fn style(b: &'static Boxed) -> Style { Style { top: FACE, bottom: FACE, ink: PRINT, look: Look::Boxed(b) } }

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(24.0, 60.0), pos2(w - 24.0, 560.0)),
        keys: Rect::from_min_size(pos2(-100.0, -100.0), Vec2::ZERO),
        range: (36, 36),
        black_h: 0.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(846.0, 20.0), vec2(290.0, 26.0)),
        effects: Rect::from_min_size(pos2(706.0, 21.0), vec2(90.0, 24.0)),
        list: Rect::from_min_max(pos2(16.0, 56.0), pos2(w - 16.0, CASE - 16.0)),
    }
}
/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Fader => vec2(44.0, TRAVEL + 26.0),
        Kind::Rotary(_) => vec2(170.0, 132.0),
        Kind::BigDial(_) => Vec2::splat(112.0),
        Kind::Slide(_) => vec2(100.0, 46.0),
        Kind::Cap(c) => if c == Color32::BLACK { Vec2::splat(40.0) } else { Vec2::splat(66.0) },
        Kind::Pad(_) => Vec2::splat(60.0),
        Kind::Set([]) => vec2(10.0 * KEYS.1 + KEY.x, ROWS_Y[1] - ROWS_Y[0] + KEY.y),
        Kind::Set(names) => vec2(PROGRAM * names.len() as f32, 36.0),
        Kind::Value => vec2(124.0, 24.0),
        Kind::Steps => vec2(Boxed::CELLS.1 * STEPS as f32, 24.0),
        _ => vec2(44.0, 44.0),
    }
}
fn key(i: usize) -> Rect {
    let (row, column) = if i < UPPER { (0, 11 - UPPER + i) } else { (1, i - UPPER) };
    Rect::from_center_size(pos2(KEYS.0 + KEYS.1 * column as f32, ROWS_Y[row]), KEY)
}
/// Where the mouse finds a button that is no parameter's.
pub fn place(part: Part) -> Rect {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_center_size(pos2(x, y), vec2(w, h));
    match part {
        Part::Clear => at(260.0, 680.0, 60.0, 26.0),
        Part::Drawer => at(630.0, 33.0, 104.0, 24.0),
        Part::Name(n) => at(70.0 + 81.5 * n as f32, 595.0, 76.0, 26.0),
        _ => Rect::NOTHING,
    }
}
/// Where a pointer looks: 0 at the lower left, 1 at the lower right.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The middles of a control's knob and cap within its room.
const ROTARY: f32 = 23.0;

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    let top = steps.unwrap_or(1) as f32;
    let m = c.rect.center();
    match c.kind {
        Kind::Set([]) if !dragging => (0..17).find(|i| key(*i).contains(at)).map(|i| i as f32 / top),
        Kind::Set(names) if !dragging => Some((((at.x - c.rect.min.x) / PROGRAM) as usize).min(names.len() - 1) as f32 / top),
        // on the print round it; on itself it turns
        Kind::Rotary(names) if !dragging && (at - m).length() > ROTARY + 4.0 => {
            let n = names.len() - 1;
            (0..=n).map(|i| i as f32 / n as f32).min_by(|a, b| (turn(*a) * 50.0 - (at - m)).length().total_cmp(&(turn(*b) * 50.0 - (at - m)).length()))
        }
        Kind::Steps if !dragging => Some(crate::grid::flipped(now, (((at.x - c.rect.min.x) / Boxed::CELLS.1) as usize).min(STEPS - 1))),
        Kind::Slide(_) => buttoned::pointed(c, now, steps, at, dragging),
        _ => None,
    }
}

fn knob(p: &Pen, m: Pos2, r: f32, v: f32, ghost: Option<f32>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 18 } else { 0 }));
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, r * 0.2, r * 0.5, 200);
    p.disc(m, r, g(0x34), g(0x0a));
    for i in 0..(r * 1.4) as usize {
        let d = turn(i as f32 / (r * 1.4) * 1.2);
        p.line(m + d * (r * 0.84), m + d * (r * 0.99), 1.2, shade(190));
    }
    p.disc(m, r * 0.72, g(0xc8), g(0x70));
    p.disc(m, r * 0.64, g(0x8a), g(0xb4));
    if let Some(g) = ghost { p.line(m + turn(g) * r, m + turn(g) * (r + 7.0), 2.6, AMBER) }
    p.line(m + turn(v) * (r * 0.3), m + turn(v) * (r * 0.97), (r * 0.11).max(2.0), Color32::WHITE);
}
/// A rocking button with a soft sheen; `down`: pushed in.
fn button(p: &Pen, r: Rect, c: Color32, down: bool, hot: bool) {
    let c = if hot { mix(c, Color32::WHITE, 0.18) } else { c };
    p.fill(r.expand(2.0), 3.0, Color32::from_gray(0x03));
    let r = if down { r.shrink(1.5).translate(vec2(0.0, 1.0)) } else { r };
    p.grad(r, &[(0.0, mix(c, Color32::WHITE, if down { 0.05 } else { 0.35 })), (0.12, c), (0.85, mix(c, Color32::BLACK, if down { 0.05 } else { 0.18 })), (1.0, mix(c, Color32::BLACK, 0.45))]);
}
fn lines(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) {
    let all: Vec<&str> = t.split('\n').collect();
    for (i, t) in all.iter().enumerate() { text(p, at + vec2(0.0, (i as f32 + 1.0 - all.len() as f32) * size * 1.15), &t.to_uppercase(), size, c); }
}

fn controls(p: &Pen, b: &Boxed, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let _own = p.own(c);
        // the drawer is another plate
        if c.rect.min.y >= CASE && l.size.y <= CASE { continue }
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(Rect::from_center_size(m, c.rect.size().min(vec2(110.0, 180.0))), 6.0, AMBER.gamma_multiply(0.6)) }
        let step = (at * q.steps().unwrap_or(1) as f32).round() as usize;
        match c.kind {
            Kind::Fader => {
                lines(p, m - vec2(0.0, TRAVEL / 2.0 + 20.0), c.label, 9.0, PRINT);
                for i in 0..=10 {
                    let y = m.y + TRAVEL * (0.5 - i as f32 / 10.0);
                    let long = if i % 5 == 0 { 15.0 } else { 11.0 };
                    for side in [-1.0, 1.0] { p.line(pos2(m.x + side * 7.0, y), pos2(m.x + side * long, y), 1.0, if i % 5 == 0 { PRINT } else { DIM }) }
                }
                p.fill(Rect::from_center_size(m, vec2(5.0, TRAVEL + 12.0)), 2.5, Color32::BLACK);
                let y = |v: f32| m.y + TRAVEL * (0.5 - v);
                if let Some(g) = ghost { p.line(pos2(m.x - 16.0, y(g)), pos2(m.x + 16.0, y(g)), 2.0, AMBER) }
                let cap = Rect::from_center_size(pos2(m.x, y(at)), vec2(17.0, 26.0));
                p.shadow(cap, 7.0, 2.0, 6.0, 190);
                p.fill(cap, 7.0, mix(IVORY, Color32::BLACK, if hot { 0.0 } else { 0.12 }));
                p.fill(cap.shrink2(vec2(3.0, 4.0)), 5.0, IVORY);
                p.line(pos2(cap.min.x + 3.0, y(at)), pos2(cap.max.x - 3.0, y(at)), 1.4, Color32::from_gray(0x30));
            }
            Kind::Rotary(names) => {
                lines(p, m - vec2(0.0, 74.0), c.label, 10.0, PRINT);
                let n = names.len() - 1;
                for (i, t) in names.iter().enumerate() {
                    let d = turn(i as f32 / n as f32);
                    p.line(m + d * (ROTARY + 4.0), m + d * (ROTARY + 10.0), 1.6, PRINT);
                    let now = i == step;
                    let out = if t.len() > 2 { vec2(50.0 + 4.0 * (t.len() as f32 - 3.0), 46.0) } else { vec2(45.0, 45.0) };
                    text(p, m + vec2(d.x * out.x, d.y * out.y), t, if now { 10.0 } else { 9.0 }, if now { AMBER } else { PRINT });
                }
                knob(p, m, ROTARY, at, ghost, hot);
            }
            Kind::BigDial(_) => {
                lines(p, m - vec2(0.0, 72.0), c.label, 11.0, PRINT);
                for i in 0..=10 {
                    let d = turn(i as f32 / 10.0);
                    p.line(m + d * 41.0, m + d * 48.0, 1.8, PRINT);
                    text(p, m + d * 57.0, &i.to_string(), 9.0, PRINT);
                }
                knob(p, m, 36.0, at, ghost, hot);
                if c.label == "Tempo" { text(p, m + vec2(0.0, 74.0), &q.text(at), 10.0, AMBER); }
            }
            Kind::Slide(names) => lever(p, c, names.iter().position(|x| x.1 as usize == step).unwrap_or(0), names, PRINT, hot),
            Kind::Cap(colour) if colour == Color32::BLACK => {
                lines(p, m - vec2(0.0, 27.0), c.label, 8.4, PRINT);
                p.disc(m, 17.0, Color32::from_gray(0x05), Color32::from_gray(0x44));
                let on = at > 0.5;
                let g = if hot { 0xff } else { 0xe6 };
                p.disc(m + vec2(0.0, if on { 1.0 } else { 0.0 }), 14.0, if on { AMBER } else { Color32::from_gray(g) }, if on { mix(AMBER, Color32::BLACK, 0.35) } else { Color32::from_gray(0x9a) });
            }
            Kind::Cap(_) => {
                lines(p, m - vec2(0.0, 38.0), c.label, 9.4, PRINT);
                button(p, Rect::from_center_size(m, Vec2::splat(54.0)), IVORY, at > 0.5, hot);
            }
            Kind::Pad(_) => {
                lines(p, m - vec2(0.0, 32.0), c.label, 8.6, PRINT);
                let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
                button(p, Rect::from_center_size(m, Vec2::splat(44.0)), IVORY, down, hot);
                lamp(p, m + vec2(0.0, 34.0), sh.readings()[0] > 0.5, 3.0);
            }
            Kind::Set([]) => {
                let (also, program) = (ps[b.and].plain() as usize, ps[b.program].plain() > 0.5);
                let version = ps[b.version].value() > 0.5;
                for i in 0..17 {
                    let (r, on) = (key(i), i == step || i + 1 == also);
                    button(p, r, if on { colour(i) } else { mix(colour(i), Color32::BLACK, 0.28) }, on, false);
                    if on { lamp(p, r.center(), !program, 3.6) }
                    let name = name(i);
                    let over = pos2(r.center().x, r.min.y - 9.0);
                    match name.split_once('/') {
                        Some((a, b)) => for (k, (t, y)) in [(a, -9.0), (b, 0.0)].into_iter().enumerate() {
                            let ink = if on && (k == 1) == version { AMBER } else { PRINT };
                            fitted(p, over + vec2(0.0, y), &format!("{}-{}", ["A", "B"][k], t.to_uppercase()), 7.8, KEYS.1 - 3.0, ink);
                        },
                        None => fitted(p, over, &name.to_uppercase(), 8.4, KEYS.1 - 3.0, if on { AMBER } else { PRINT }),
                    }
                }
            }
            Kind::Set(names) => for (i, t) in names.iter().enumerate() {
                let r = Rect::from_center_size(pos2(c.rect.min.x + PROGRAM * (i as f32 + 0.5), m.y), vec2(58.0, 30.0));
                button(p, r, if i == 0 { Color32::from_gray(0x3a) } else if i == step { BLUE } else { mix(BLUE, Color32::BLACK, 0.35) }, i == step, false);
                text(p, r.center(), &t.to_uppercase(), 10.0, if i == step { Color32::WHITE } else { PRINT });
            },
            Kind::Value => {
                if !c.label.is_empty() { lines(p, m - vec2(0.0, 20.0), c.label, 8.4, PRINT) }
                p.fill(c.rect, 3.0, Color32::from_gray(if hot { 0x2c } else { 0x06 }));
                p.edge(c.rect, 3.0, 1.0, DIM);
                fitted(p, m, &q.text(at).to_uppercase(), 10.0, c.rect.width() - 10.0, AMBER);
                if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 2.0), vec2(3.0, 6.0)), 0.0, AMBER) }
            }
            Kind::Steps => {
                let bits = q.plain() as u32;
                let first = ((c.rect.min.x - Boxed::CELLS.0) / Boxed::CELLS.1).round() as usize;
                let playing = sh.light.load(Relaxed) && ps[b.program].plain() as usize == b.part(ps) + 1;
                let now = sh.step.load(Relaxed) as usize;
                for i in 0..STEPS {
                    let (clock, x) = (first + i, c.rect.min.x + Boxed::CELLS.1 * (i as f32 + 0.5));
                    let cell = Rect::from_center_size(pos2(x, m.y), vec2(Boxed::CELLS.1 - 1.5, 21.0));
                    // quarters in turn, and every third clock, a sixteenth, a little lighter
                    let off = if clock / 12 % 2 == 0 { 0x38 } else { 0x28 } + if clock % 3 == 0 { 0x12 } else { 0 } + if hot { 8 } else { 0 };
                    p.fill(cell, 1.5, if bits >> i & 1 == 1 { YELLOW } else { Color32::from_gray(off) });
                    if playing && clock == now { p.edge(cell, 1.5, 1.4, Color32::WHITE) }
                }
            }
            _ => knob(p, m, 15.0, at, ghost, hot),
        }
    }
}
/// As printed over the buttons.
pub(crate) fn name(i: usize) -> &'static str {
    ["Rock-1", "Rock-2", "Rock-3", "Rock-4", "Disco-1", "Disco-2", "Waltz", "Shuffle", "Slow Rock", "Swing", "Foxtrot/Tango", "Boogie", "Enka", "Bossa Nova", "Samba", "Mambo/Chacha", "Beguine/Rhumba"][i]
}

fn drawer(p: &Pen, b: &Boxed, l: &Layout, ps: &[P1], v: &View) {
    let r = Rect::from_min_max(pos2(0.0, CASE), l.size.to_pos2());
    p.grad(r, &[(0.0, Color32::from_gray(0x0c)), (1.0, Color32::from_gray(0x1c))]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 9.0)), &[(0.0, shade(200)), (1.0, shade(0))]);
    let clear = place(Part::Clear);
    button(p, clear.shrink(2.0), if v.chosen.sure { RED } else { mix(RED, Color32::BLACK, 0.4) }, false, v.hover == Some(Hit::Grid(Part::Clear)));
    text(p, clear.center(), if v.chosen.sure { "SURE?" } else { "CLEAR" }, 8.6, IVORY);
    let x = |clock: f32| Boxed::CELLS.0 + Boxed::CELLS.1 * clock;
    for beat in 0..8 { text(p, pos2(x(12.0 * beat as f32) + 5.0, 714.0), &format!("{}.{}", beat / 4 + 1, beat % 4 + 1), 9.0, if beat % 4 == 0 { PRINT } else { DIM }); }
    for beat in (0..=8).step_by(4) { p.line(pos2(x(12.0 * beat as f32) - 0.75, 722.0), pos2(x(12.0 * beat as f32) - 0.75, 838.0), 1.4, DIM) }
    let plays = ps[b.program].plain() as usize == b.part(ps) + 1;
    let says = if plays { "Click a cell to put a stroke in or take it out: 48 to a measure, the lighter ones are sixteenths." } else { "This program is silent until its button under PROGRAM RHYTHM is pushed." };
    p.bold(pos2(320.0, 680.0), Align2::LEFT_CENTER, says, 9.4, if plays { PRINT } else { AMBER });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, b: &Boxed, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let case = Rect::from_min_max(pos2(0.0, 0.0), pos2(W, CASE));
    p.grad(case, &[(0.0, WOOD[0]), (1.0, WOOD[1])]);
    // the wood's grain
    let mut rnd = synth_noise(78);
    for _ in 0..90 {
        let (y, x) = (rnd() * CASE, rnd() * W);
        p.line(pos2(x - 260.0, y), pos2(x + 260.0, y + 3.0 * rnd()), 0.8, if rnd() > 0.5 { shine(9) } else { shade(40) });
    }
    let face = Rect::from_min_max(pos2(14.0, 10.0), pos2(W - 14.0, CASE - 12.0));
    p.fill(face.expand(2.0), 5.0, Color32::from_gray(0x04));
    p.grad(face, &[(0.0, mix(FACE, Color32::WHITE, 0.05)), (1.0, FACE)]);
    let rule = |a: (f32, f32), b: (f32, f32)| p.line(pos2(a.0, a.1), pos2(b.0, b.1), 2.0, DIM);
    for x in [246.0, 1014.0] { rule((x, 62.0), (x, 560.0)) }
    rule((664.0, 62.0), (664.0, 384.0));
    rule((664.0, 262.0), (1014.0, 262.0));
    for y in [384.0, 566.0] { rule((if y < 500.0 { 246.0 } else { 28.0 }, y), (if y < 500.0 { 1014.0 } else { W - 28.0 }, y)) }
    rule((246.0, 292.0), (664.0, 292.0));
    // over two sliders and over the four round buttons
    let group = |x: [f32; 2], y: f32, t: &str| {
        p.line(pos2(x[0], y), pos2(x[1], y), 1.0, PRINT);
        for x in x { p.line(pos2(x, y), pos2(x, y + 5.0), 1.0, PRINT) }
        let wide = 7.6 * t.len() as f32;
        p.fill(Rect::from_center_size(pos2((x[0] + x[1]) / 2.0, y), vec2(wide, 10.0)), 0.0, FACE);
        text(p, pos2((x[0] + x[1]) / 2.0, y), t, 8.8, PRINT);
    };
    group([452.0, 628.0], 61.0, "ADD VOICE");
    group([706.0, 966.0], 276.0, "CANCEL VOICE");
    group([320.0, 632.0], 312.0, "PROGRAM RHYTHM");
    text(p, pos2(150.0, 207.0), "FILL IN 1-7, ROLLING HB SD", 7.4, DIM);
    p.p.text(p.at(pos2(30.0, 33.0)), Align2::LEFT_CENTER, def.name, FontId::new(23.0 * p.s, lettering()), PRINT);
    text(p, pos2(238.0, 35.0), &def.tagline.to_uppercase(), 9.4, DIM);

    let sounding = sh.sounding();
    for (i, (t, key)) in b.pads.iter().enumerate() {
        let r = place(Part::Name(i as u8));
        let (lit, hot) = (sounding >> key & 1 == 1, v.hover == Some(Hit::Grid(Part::Name(i as u8))));
        p.fill(r, 4.0, if lit { AMBER } else { Color32::from_gray(if hot { 0x48 } else { 0x2c }) });
        p.edge(r, 4.0, 1.0, Color32::from_gray(0x58));
        fitted(p, r.center(), &t.to_uppercase(), 8.6, r.width() - 8.0, if lit { Color32::BLACK } else { PRINT });
    }
    // on for the first half of every beat
    lamp(p, l.light.unwrap_or_default(), sh.light.load(Relaxed) && sh.step.load(Relaxed) % 12 < 6, 4.2);
    if l.size.y > CASE { drawer(p, b, l, ps, v) }
    controls(p, b, l, ps, sh, v);
    let asks = b.status(&v.chosen, ps);
    display(p, l, ps, sh, v, asks.as_deref().unwrap_or(preset), 0x4c);

    // the drawer's button, like the one for the effects
    let r = place(Part::Drawer);
    let open = l.size.y > CASE;
    let grey = |x: u8| Color32::from_gray(x + if v.hover == Some(Hit::Grid(Part::Drawer)) { 0x14 } else { 0 });
    p.grad(r.shrink2(vec2(2.0, 0.0)), &[(0.0, grey(if open { 0x20 } else { 0x44 })), (1.0, grey(if open { 0x30 } else { 0x1c }))]);
    p.edge(r, 4.0, 2.0, grey(0x50));
    p.text(r.center() + vec2(8.0, 0.0), Align2::CENTER_CENTER, "PROGRAMS", 9.5, IVORY);
    let c = pos2(r.min.x + 14.0, r.center().y);
    let up = if open { -1.0 } else { 1.0 };
    let tri = [c + vec2(0.0, 3.0 * up), c + vec2(-4.5, -3.0 * up), c + vec2(4.5, -3.0 * up)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, IVORY, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_buttons_do_not_overlap() {
        let all: Vec<Rect> = (0..17).map(key).chain((0..14).map(|i| place(Part::Name(i)))).chain([place(Part::Drawer)]).collect();
        for (i, a) in all.iter().enumerate() { for b in &all[..i] { assert!(!a.intersects(*b), "{a:?} {b:?}") } }
        assert!(all.iter().all(|r| r.min.x > 14.0 && r.max.x < W - 14.0));
    }
}
