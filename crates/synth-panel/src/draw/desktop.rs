//! The desktop look: a large studio console of the 1970s, silver-white with thin black boxes and wide capitals, between wooden ends. Tall black
//! knobs with coloured caps and a scale from 0 round to 10, three dials with a vernier, chrome levers, peak programme meters, a patchboard that takes
//! any number of pins, and two staggered rows of level knobs, each under its lamp; and a five-octave keyboard in front.
use super::fascia::{knob, toggle};
use super::suitcase::vernier;
use super::*;

const EDGE: f32 = 26.0;
const FOOT: f32 = 724.0;
const KEYS: f32 = 734.0;
const BLOCK: f32 = 120.0;
const KNOB: f32 = 13.0;
const SMALL: f32 = 11.0;
const LABEL: f32 = 5.8;
const INK: Color32 = Color32::from_rgb(0x18, 0x18, 0x1a);
const VOICED: Color32 = Color32::from_rgb(0x4c, 0xe0, 0x5a);
const UNVOICED: Color32 = Color32::from_rgb(0xff, 0xc4, 0x20);
/// The meters, with what each one reads.
const METERS: [(f32, &str); 3] = [(566.0, "SPEECH"), (904.0, "EXCITATION"), (1190.0, "OUTPUT")];
/// The line of the bands' lamps.
const LAMPS: f32 = 547.0;

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(36.0, 18.0), pos2(w - 36.0, FOOT)),
        keys: Rect::from_min_max(pos2(EDGE + BLOCK, KEYS), pos2(w - EDGE - 2.0, h - 6.0)),
        range: (36, 96),
        black_h: 52.0,
        wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(EDGE + 26.0 + 42.0 * i, KEYS + 7.0), vec2(20.0, 58.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(228.0, 34.0), vec2(214.0, 27.0)),
        effects: Rect::from_min_size(pos2(293.0, 66.0), vec2(84.0, 25.0)),
        list: Rect::from_min_max(pos2(36.0, 98.0), pos2(w - 36.0, 530.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(_) => Vec2::splat(52.0),
        Kind::Switch(_) => vec2(38.0, 46.0),
        Kind::Rotary(_) => vec2(72.0, 62.0),
        Kind::Tuning => vec2(36.0, 36.0),
        Kind::Holes(n) => vec2(Kind::HOLE, Kind::HOLE * n as f32),
        _ => vec2(44.0, 44.0),
    }
}

/// As on the original, 0 is at one o'clock and 10 at eleven o'clock.
fn dir(v: f32) -> Vec2 {
    let a = (-60.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The position switch has its letters along the foot, from left to right.
fn turn(v: f32) -> Vec2 {
    let a = (160.0 - 140.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// A PITCH knob has 0 at the foot and plus at the right.
fn both_ways(c: &Placed) -> bool { c.label == "Pitch" }

pub(crate) fn pointed(c: &Placed, now: f32, at: Pos2, dragging: bool) -> Option<f32> {
    let m = at - c.rect.center();
    match c.kind {
        Kind::Switch(names) => {
            let n = names.len() as f32;
            Some(((m.y / c.rect.height() + 0.5) * n).floor().clamp(0.0, n - 1.0) / (n - 1.0))
        }
        // a click on a letter; the knob itself is dragged
        Kind::Rotary(names) if !dragging && m.length() > KNOB + 2.0 && m.y > -4.0 => {
            let n = names.len() - 1;
            (0..=n).map(|i| i as f32 / n as f32).min_by(|a, b| turn(*b).dot(m).total_cmp(&turn(*a).dot(m)))
        }
        Kind::Holes(n) if !dragging => {
            let row = ((at.y - c.rect.min.y) / Kind::HOLE).floor().clamp(0.0, n as f32 - 1.0) as u32;
            let all = ((1u32 << n) - 1) as f64;
            Some((((now as f64 * all).round() as u32 ^ 1 << row) as f64 / all) as f32)
        }
        _ => None,
    }
}

/// Round a knob: a mark and a number for each step.
fn scale(p: &Pen, m: Pos2, r: f32, mirrored: bool, ghost: Option<f32>) {
    let to = |v: f32| dir(if mirrored { 1.0 - v } else { v });
    for i in 0..=10 {
        let d = to(i as f32 / 10.0);
        p.p.circle_filled(p.at(m + d * (r + 2.4)), 0.8 * p.s, INK);
        let t = if mirrored { (i as i32 - 5).abs().to_string() } else { i.to_string() };
        p.bold(m + d * (r + 7.4), Align2::CENTER_CENTER, &t, 5.0, INK);
    }
    if let Some(g) = ghost { p.line(m + to(g) * (r + 0.5), m + to(g) * (r + 6.0), 2.2, Color32::from_rgb(0xe8, 0x80, 0x00)) }
}

/// A needle over 1 to 7, 4 dB apart, white on black.
fn meter(p: &Pen, r: Rect, v: f32) {
    let g = Color32::from_gray;
    p.fill(r.expand(3.0), 2.0, g(0xc4));
    p.edge(r.expand(3.0), 2.0, 0.8, g(0x70));
    p.grad(r, &[(0.0, g(0x22)), (1.0, g(0x0c))]);
    let foot = pos2(r.center().x, r.max.y + 2.0);
    let to = |v: f32| { let a = (-90.0 + 96.0 * (v - 0.5)).to_radians(); vec2(a.cos(), a.sin()) };
    let far = r.height() - 15.0;
    for i in 1..=7 {
        let d = to((4.0 * i as f32) / 32.0);
        p.line(foot + d * (far - 4.0), foot + d * far, 1.2, g(0xf0));
        p.bold(foot + d * (far + 6.0), Align2::CENTER_CENTER, &i.to_string(), 6.4, g(0xf0));
    }
    let clip = p.p.with_clip_rect(p.r(r));
    clip.line_segment([foot, foot + to(v) * (far + 1.0)].map(|q| p.at(q)), Stroke::new(1.3 * p.s, g(0xff)));
    p.grad(Rect::from_min_max(pos2(r.min.x, r.max.y - 11.0), r.max), &[(0.0, g(0x2c)), (1.0, g(0x18))]);
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 16.0)), &[(0.0, shine(40)), (1.0, shine(0))]);
}

fn patchboard(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let columns: Vec<(&Placed, u8)> = l.controls.iter().filter_map(|c| if let Kind::Holes(n) = c.kind { Some((c, n)) } else { None }).collect();
    let (Some(first), Some(last)) = (columns.first(), columns.last()) else { return };
    let field = first.0.rect.union(last.0.rect);
    p.fill(field.expand(2.5), 1.0, Color32::from_gray(0x90));
    p.fill(field, 0.0, Color32::from_gray(0xc6));
    for (x, (c, n)) in columns.iter().enumerate() {
        let _own = p.own(c);
        let bits = |v: f32| (v as f64 * ((1u32 << n) - 1) as f64).round() as u32;
        let pins = bits(ps[c.index].value());
        let ghost = sh.ghost(c.index).map(bits);
        if sh.learning() == Some(c.index) { p.fill(c.rect, 0.0, AMBER.gamma_multiply(0.8)) } else if v.hover == Some(Hit::Control(c.index)) { p.fill(c.rect, 0.0, shine(110)) }
        let hole = |y: u8| pos2(c.rect.center().x, c.rect.min.y + Kind::HOLE * (y as f32 + 0.5));
        for y in 0..*n {
            // the straight way through is marked
            p.p.circle_filled(p.at(hole(y)), 2.7 * p.s, Color32::from_gray(if x == y as usize { 0xf2 } else { 0xa4 }));
            p.p.circle_filled(p.at(hole(y)), 1.7 * p.s, Color32::from_gray(0x20));
            if ghost.is_some_and(|g| (g ^ pins) >> y & 1 == 1) { p.p.circle_stroke(p.at(hole(y)), 4.0 * p.s, Stroke::new(1.3 * p.s, Color32::from_rgb(0xe8, 0x80, 0x00))); }
        }
        for y in (0..*n).filter(|y| pins >> y & 1 == 1) {
            let at = hole(y);
            p.p.circle_filled(p.at(at + vec2(0.8, 1.4)), 4.4 * p.s, shade(90));
            p.disc(at, 4.2, Color32::from_rgb(0x6c, 0xc8, 0x82), Color32::from_rgb(0x0c, 0x50, 0x28));
            p.disc(at, 2.3, Color32::from_rgb(0x48, 0xa8, 0x62), Color32::from_rgb(0x2c, 0x88, 0x48));
        }
    }
    let middle = |x: usize| (columns[x].0.rect.center().x, field.min.y + Kind::HOLE * (x as f32 + 0.5));
    for x in 0..columns.len() {
        let (cx, y) = middle(x);
        p.bold(pos2(cx, field.max.y + 7.0), Align2::CENTER_CENTER, &(x + 1).to_string(), 5.0, INK);
        p.bold(pos2(field.min.x - 5.0, y), Align2::RIGHT_CENTER, &(x + 1).to_string(), 5.0, INK);
    }
    for (x, y, t) in &l.prints { p.bold(pos2(*x, *y), Align2::LEFT_CENTER, t, 6.0, INK); }
    for (i, t) in ["FROM THE", "VOICE'S", "BANDS"].iter().enumerate() { p.print(pos2(field.min.x - 62.0, field.center().y - 10.0 + 10.0 * i as f32), t, LABEL, INK); }
    for (i, t) in ["TO THE", "EXCITATION'S", "BANDS"].iter().enumerate() { p.print(pos2(field.max.x + 94.0, field.max.y - 14.0 + 9.0 * i as f32), t, LABEL, INK); }
}

fn control(p: &Pen, c: &Placed, ps: &[P1], sh: &Shared, v: &View, lamps: u8) {
    let _own = p.own(c);
    let (at, ghost, hot) = (ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
    let m = c.rect.center();
    if sh.learning() == Some(c.index) { p.fill(c.rect, 5.0, AMBER.gamma_multiply(0.7)) }
    let label = c.label.to_uppercase();
    let words = |at: Pos2, a: Align2, t: &str| {
        let x = p.print_width(t, LABEL) / 2.0;
        p.print(at - vec2(x * a.x().to_sign(), 0.0), t, LABEL, INK);
    };
    match c.kind {
        Kind::Switch(names) => {
            let n = names.len();
            for (i, name) in names.iter().enumerate() {
                let to = if i == 0 { vec2(0.0, -16.0) } else if i == n - 1 { vec2(0.0, 16.0) } else { vec2(10.0, 0.0) };
                if name.starts_with('~') { p.lines(m + to, Align2::CENTER_CENTER, name, LABEL) } else { words(m + to, if to.x > 0.0 { Align2::LEFT_CENTER } else { Align2::CENTER_CENTER }, &name.to_uppercase()) }
                // what the voice is now, where a gate waits for it
                let lit = match *name { "V" => Some((1, VOICED)), "UV" => Some((2, UNVOICED)), _ => None };
                if let Some((bit, colour)) = lit { p.led(m + to + vec2(-19.0, 0.0), lamps & bit != 0, colour) }
            }
            if !label.is_empty() { words(m - vec2(0.0, 27.0), Align2::CENTER_CENTER, &label) }
            let i = (at * (n as f32 - 1.0)).round();
            let lean = if n == 3 && i == 1.0 { Vec2::ZERO } else if i == 0.0 { vec2(0.0, -0.9) } else { vec2(0.0, 0.9) };
            toggle(p, m, lean, hot);
            if ghost.is_some() { p.p.circle_stroke(p.at(m), 9.0 * p.s, Stroke::new(1.5 * p.s, Color32::from_rgb(0xe8, 0x80, 0x00))); }
        }
        Kind::Rotary(names) => {
            words(m - vec2(0.0, 30.0), Align2::CENTER_CENTER, &label);
            for (i, name) in names.iter().enumerate() { p.bold(m + turn(i as f32 / (names.len() as f32 - 1.0)) * (KNOB + 9.0), Align2::CENTER_CENTER, name, 9.0, INK); }
            if let Some(g) = ghost { p.line(m + turn(g) * KNOB, m + turn(g) * (KNOB + 5.0), 2.2, Color32::from_rgb(0xe8, 0x80, 0x00)) }
            knob(p, m, KNOB, turn(at), c.accent, hot);
        }
        Kind::Silver(_) => {
            vernier(p, m, at, c.accent, ghost, hot);
            // under it, or beside it in a low box
            match c.label {
                "Frequency" => words(m + vec2(0.0, 33.0), Align2::CENTER_CENTER, &label),
                "Shift" => words(m + vec2(34.0, 0.0), Align2::LEFT_CENTER, &label),
                _ => words(m - vec2(32.0, 0.0), Align2::RIGHT_CENTER, &label),
            }
        }
        _ => {
            let r = if c.kind == Kind::Tuning { SMALL } else { KNOB };
            let mirrored = both_ways(c);
            if c.kind == Kind::Tuning && !label.is_empty() { words(m - vec2(25.0, 0.0), Align2::RIGHT_CENTER, &label) } else if !label.is_empty() { words(m - vec2(0.0, r + 16.0), Align2::CENTER_CENTER, &label) }
            scale(p, m, r, mirrored, ghost);
            knob(p, m, r, dir(if mirrored { 1.0 - at } else { at }), c.accent, hot);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    suitcase::leather(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), 5);
    let plate = Rect::from_min_max(pos2(EDGE, 8.0), pos2(w - EDGE, FOOT));
    p.grad(plate, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    for (r, title, _) in l.sections.iter().filter(|s| s.0.width() > 0.0) {
        p.edge(*r, 7.0, 1.2, INK);
        if !title.is_empty() {
            let t = title.to_uppercase();
            p.print(pos2(r.min.x + 9.0 + p.print_width(&t, 6.6) / 2.0, r.min.y + 9.0), &t, 6.6, INK);
        }
    }

    let [lamps, needles, low, high] = sh.readings();
    let (lamps, needles) = (lamps as u8, needles as u32);
    for (i, (x, name)) in METERS.iter().enumerate() {
        let r = Rect::from_min_size(pos2(*x, 22.0), vec2(100.0, 55.0));
        meter(p, r, (needles >> (7 * i) & 127) as f32 / 127.0);
        p.print(pos2(r.center().x, r.max.y + 11.0), name, LABEL, INK);
    }
    // the lamps of slewing and of the bands, whose lines go down to their knobs
    p.led(pos2(306.0, 146.0), lamps & 4 != 0, LED);
    let all = l.controls.iter().filter(|c| c.kind == Kind::Tuning && c.label.is_empty());
    let mut ends = [f32::MAX, 0.0];
    for (i, c) in all.enumerate() {
        let m = c.rect.center();
        ends = [ends[0].min(m.x), ends[1].max(m.x)];
        p.line(pos2(m.x, LAMPS), pos2(m.x, m.y - SMALL - 11.0), 0.8, INK);
        let bits = if i < 11 { low as u32 >> (2 * i) } else { high as u32 >> (2 * (i - 11)) } & 3;
        // brighter with the band's level
        p.led(pos2(m.x, LAMPS), bits > 0, mix(DARK, LED, bits as f32 / 3.0));
        p.bold(pos2(m.x + 8.0, LAMPS), Align2::LEFT_CENTER, &(i + 1).to_string(), 6.6, INK);
    }
    p.print(pos2(0.5 * (ends[0] + ends[1]), 652.0), "SYNTHESIS INPUT LEVELS", 6.6, INK);
    p.print(pos2(251.0, 506.0), "0.05 HZ - 1 KHZ", LABEL, INK);
    // what each end of the shifter's mixes is
    for (x, left, right) in [(808.0, "UP MIX", "DOWN MIX"), (976.0, "UP", "PURE"), (1144.0, "DOWN", "PURE")] {
        p.bold(pos2(x - 23.0, 488.0), Align2::RIGHT_CENTER, left, 6.0, INK);
        p.bold(pos2(x + 23.0, 488.0), Align2::LEFT_CENTER, right, 6.0, INK);
    }
    // the mixer's letters are the shifter's places
    for (x, y, t) in [(1106.0, 156.0, "A"), (1186.0, 156.0, "B"), (1106.0, 252.0, "C"), (1186.0, 252.0, "D")] { p.bold(pos2(x, y), Align2::CENTER_CENTER, t, 11.0, INK); }

    let name = format!("{} {}", def.name.to_uppercase(), def.tagline.to_uppercase());
    p.bold(pos2(44.0, 693.0), Align2::LEFT_CENTER, &name, 46.0, INK);
    for (x, on, colour, t) in [(1010.0, sh.sounding() != 0, AMBER, "KEY"), (1052.0, sh.learning().is_some(), LED, "LEARN")] {
        p.led(pos2(x, 688.0), on, colour);
        p.print(pos2(x, 701.0), t, LABEL, INK);
    }
    for (i, at) in [(31.0, 96.0), (w - 31.0, 96.0), (31.0, 662.0), (w - 31.0, 662.0)].into_iter().enumerate() { p.screw(pos2(at.0, at.1), 0.4 + 1.1 * i as f32) }
    display(p, l, ps, sh, v, preset, 0x4c);
    patchboard(p, l, ps, sh, v);
    for c in l.controls.iter().filter(|c| !matches!(c.kind, Kind::Holes(_))) { control(p, c, ps, sh, v, lamps) }

    let sounding = sh.sounding();
    p.fill(Rect::from_min_max(pos2(EDGE, KEYS - 4.0), pos2(w - EDGE, h - 4.0)), 0.0, g(0x0c));
    p.grad(Rect::from_min_max(pos2(EDGE + 2.0, KEYS), pos2(EDGE + BLOCK - 4.0, h - 6.0)), &[(0.0, g(0x30)), (0.04, g(0x20)), (1.0, g(0x18))]);
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(EDGE, KEYS - 4.0), vec2(w - 2.0 * EDGE, 10.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    for (i, (r, name)) in l.wheels.iter().zip(["BEND", "WHEEL"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        p.print(pos2(r.center().x, r.max.y + 9.0), name, 5.6, g(0xd8));
    }
    for x in [0.0, w - EDGE] { wood(p, Rect::from_min_size(pos2(x, 0.0), vec2(EDGE, h))) }
    for x in [EDGE, w - EDGE] { p.line(pos2(x, 0.0), pos2(x, h), 1.4, shade(150)) }
}
