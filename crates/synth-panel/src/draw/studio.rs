//! The studio look's painting: pale plates of small knobs in a wooden case, and its two matrices, small on the console and large on pages of
//! their own.
use super::suitcase::{PINS, fine, leather, print, upright};
use super::*;
use crate::studio::{self as desk, CONSOLE, Part, SEQUENCER, SIGNALS, Sheet, Studio, end, tab};
use synth_surface::cables::Cable;

mod roll;

const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
const KNOB: f32 = 9.5;
const LABEL: f32 = 7.0;
const KEYS: f32 = 688.0;
/// The mixer's faders.
pub const TRAVEL: f32 = 74.0;
const STICK: f32 = 34.0;
/// What feeds the selected module, the module itself, and what it feeds.
const FROM: Color32 = Color32::from_rgb(0xe8, 0x8a, 0x10);
const HERE: Color32 = Color32::from_rgb(0x1c, 0x64, 0xd0);
const TO: Color32 = Color32::from_rgb(0x18, 0x9a, 0x48);

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(12.0, desk::TOP), pos2(w - 12.0, desk::FOOT)),
        keys: Rect::from_min_max(pos2(104.0, KEYS), pos2(w - 14.0, h - 8.0)),
        range: (36, 96),
        black_h: 42.0,
        wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(28.0 + 38.0 * i, KEYS + 2.0), vec2(18.0, 52.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(676.0, 7.0), vec2(420.0, 24.0)),
        effects: Rect::from_min_size(pos2(1146.0, 7.0), vec2(90.0, 24.0)),
        list: Rect::from_min_max(pos2(12.0, desk::TOP + 2.0), pos2(w - 12.0, desk::FOOT)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Stick(_) => Vec2::splat(2.0 * STICK + 6.0),
        Kind::Fader => vec2(34.0, TRAVEL + 22.0),
        Kind::Choice(names) => vec2(50.0 * names.len() as f32, 22.0),
        Kind::Slide(_) => vec2(40.0, 34.0),
        Kind::Pad(_) | Kind::Button => vec2(26.0, 24.0),
        _ => vec2(34.0, 34.0),
    }
}
pub(crate) fn pointed(c: &Placed, steps: Option<usize>, now: f32, at: Pos2, dragging: bool) -> Option<f32> {
    match c.kind {
        Kind::Slide(_) => Some(if at.y < c.rect.center().y { 0.0 } else { 1.0 }),
        Kind::Choice(names) if !dragging => {
            let i = ((at.x - c.rect.min.x) / c.rect.width() * names.len() as f32).clamp(0.0, names.len() as f32 - 1.0) as usize;
            let to = names[i].1 as f32 / steps.unwrap_or(1) as f32;
            Some(if (now - to).abs() < 0.1 { 0.0 } else { to })
        }
        _ => None,
    }
}

/// Seven o'clock to five o'clock.
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn knob(p: &Pen, m: Pos2, v: f32, cap: Color32, ghost: Option<f32>, hot: bool, zero: bool) {
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        let long = if zero { i == 5 } else { i % 5 == 0 };
        p.line(m + d * (KNOB + 1.2), m + d * (KNOB + if long { 3.8 } else { 2.6 }), 0.7, INK);
    }
    if let Some(g) = ghost { p.line(m + dir(g) * KNOB, m + dir(g) * (KNOB + 6.0), 2.2, Color32::from_rgb(0xe8, 0x80, 0x00)) }
    p.shadow(Rect::from_center_size(m + vec2(0.6, 0.6), Vec2::splat(2.0 * KNOB)), KNOB, 2.0, 5.0, 120);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x20 } else { 0 });
    p.disc(m, KNOB, g(0x48), g(0x0a));
    let lit = mix(cap, Color32::WHITE, if hot { 0.25 } else { 0.0 });
    p.disc(m, KNOB * 0.62, mix(lit, Color32::WHITE, 0.3), mix(lit, Color32::BLACK, 0.2));
    p.line(m + dir(v) * 2.0, m + dir(v) * (KNOB - 0.4), 1.7, Color32::WHITE);
}
fn toggle(p: &Pen, m: Pos2, up: bool, names: [&str; 2], hot: bool, ghost: bool) {
    super::fascia::toggle(p, m, vec2(0.0, if up { -0.8 } else { 0.8 }), hot);
    fine(p, m - vec2(0.0, 13.5), Align2::CENTER_CENTER, names[0], LABEL, INK);
    fine(p, m + vec2(0.0, 13.5), Align2::CENTER_CENTER, names[1], LABEL, INK);
    if ghost { p.p.circle_stroke(p.at(m), 9.0 * p.s, Stroke::new(1.6 * p.s, AMBER)); }
}
fn stick(p: &Pen, m: Pos2, x: f32, y: f32, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.disc(m, STICK, g(0x3a), g(0x0a));
    p.disc(m, STICK - 3.0, g(0x20), g(0x14));
    p.disc(m, 14.0, g(0x34), g(0x08));
    let to = m + vec2(2.0 * x - 1.0, 1.0 - 2.0 * y) * 16.0;
    for i in 0..=8 { let t = i as f32 / 8.0; p.disc(m + (to - m) * t, 3.8 + 1.2 * t, g(0x3c), g(0x12)) }
    p.disc(to, 7.5, g(0x78), g(0x12));
}
fn fader(p: &Pen, r: Rect, v: f32, ghost: Option<f32>, hot: bool) {
    let x = r.center().x;
    let y = |v: f32| r.center().y + TRAVEL * (0.5 - v);
    for i in 0..=10 {
        let yy = y(i as f32 / 10.0);
        p.line(pos2(x - 11.0, yy), pos2(x - if i % 5 == 0 { 5.0 } else { 7.0 }, yy), 0.7, INK);
        if i % 5 == 0 { fine(p, pos2(x - 16.0, yy), Align2::CENTER_CENTER, &i.to_string(), 6.2, INK) }
    }
    p.fill(Rect::from_min_max(pos2(x - 2.0, y(1.0) - 4.0), pos2(x + 2.0, y(0.0) + 4.0)), 2.0, Color32::from_gray(0x10));
    if let Some(g) = ghost { p.line(pos2(x - 10.0, y(g)), pos2(x + 12.0, y(g)), 2.0, AMBER) }
    let cap = Rect::from_center_size(pos2(x, y(v)), vec2(18.0, 12.0));
    p.shadow(cap, 2.0, 2.0, 5.0, 130);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.grad(cap, &[(0.0, g(0x58)), (0.45, g(0x24)), (0.55, g(0x24)), (1.0, g(0x10))]);
    p.line(pos2(cap.min.x, cap.center().y), pos2(cap.max.x, cap.center().y), 1.4, Color32::WHITE);
}
fn push(p: &Pen, m: Pos2, colour: Color32, down: bool, hot: bool) {
    p.disc(m, 8.0, Color32::from_gray(0xf2), Color32::from_gray(0x70));
    let c = mix(colour, Color32::WHITE, if down { 0.45 } else if hot { 0.2 } else { 0.0 });
    p.disc(m, 6.2, mix(c, Color32::WHITE, 0.25), mix(c, Color32::BLACK, 0.3));
}

fn control(p: &Pen, c: &Placed, ps: &[P1], sh: &Shared, v: &View) {
    let _own = p.own(c);
    let q = &ps[c.index];
    let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
    let m = c.rect.center();
    let learning = sh.learning();
    if learning == Some(c.index) || matches!(c.kind, Kind::Stick(y) if learning == Some(y)) { p.fill(c.rect, 4.0, AMBER.gamma_multiply(0.7)) }
    let down = sh.panel_pad.load(Relaxed) as usize == c.index || at > 0.5;
    let under = |t: &str| print(p, m + vec2(0.0, 17.5), Align2::CENTER_CENTER, t, LABEL);
    match c.kind {
        Kind::Stick(y) => {
            stick(p, m, at, ps[y].value(), hot);
            for (g, d) in [(ghost, vec2(1.0, 0.0)), (sh.ghost(y), vec2(0.0, -1.0))] {
                if let Some(g) = g { p.p.circle_filled(p.at(m + d * (2.0 * g - 1.0) * 16.0), 2.4 * p.s, AMBER); }
            }
        }
        Kind::Slide(names) => toggle(p, m, at < 0.5, [names[0].0, names[1].0], hot, ghost.is_some()),
        Kind::Fader => fader(p, c.rect, at, ghost, hot),
        Kind::Button => {
            p.led(m - vec2(0.0, 0.5), at > 0.5, c.accent);
            p.p.circle_stroke(p.at(m - vec2(0.0, 0.5)), 6.6 * p.s, Stroke::new(if hot { 1.8 } else { 1.0 } * p.s, INK));
            under(c.label);
        }
        Kind::Pad(_) => {
            push(p, m, c.accent, down, hot);
            under(c.label);
        }
        Kind::Choice(names) => {
            let w = c.rect.width() / names.len() as f32;
            let n = q.steps().unwrap_or(1) as f32;
            for (i, (name, step)) in names.iter().enumerate() {
                let r = Rect::from_min_size(c.rect.min + vec2(i as f32 * w + 2.0, 1.0), vec2(w - 4.0, 20.0));
                let on = (at * n - *step as f32).abs() < 0.1;
                p.fill(r.expand(1.0), 3.0, INK);
                let k = if on { mix(TO, Color32::WHITE, 0.25) } else { Color32::from_gray(if hot { 0x68 } else { 0x4c }) };
                p.grad(r, &[(0.0, mix(k, Color32::WHITE, 0.2)), (1.0, mix(k, Color32::BLACK, 0.2))]);
                fine(p, r.center(), Align2::CENTER_CENTER, name, 7.6, Color32::WHITE);
            }
        }
        Kind::Rotary(names) => {
            knob(p, m, at, c.accent, ghost, hot, false);
            under(names[((at * (names.len() - 1) as f32).round() as usize).min(names.len() - 1)]);
        }
        _ => {
            let zero = q.default() == 0.5 && q.plain_of(0.5) == 0.0 || q.plain_of(0.0) == -1.0;
            knob(p, m, at, c.accent, ghost, hot, zero);
            under(c.label);
        }
    }
}

/// How the selected module and those it is joined to stand out.
struct Follow {
    module: Option<u8>,
    from: u64,
    to: u64,
}
impl Follow {
    fn colour(&self, m: u8) -> Option<Color32> {
        if self.module == Some(m) { return Some(HERE) }
        match (self.from >> m & 1 == 1, self.to >> m & 1 == 1) {
            // in a loop: both before and after it
            (true, true) => Some(mix(FROM, TO, 0.5)),
            (true, false) => Some(FROM),
            (false, true) => Some(TO),
            _ => None,
        }
    }
}

fn console(p: &Pen, d: &Studio, l: &Layout, sh: &Shared, v: &View, board: &Board, f: &Follow, levels: bool) {
    for (m, r) in &l.modules {
        let r = r.shrink(1.0);
        let hot = v.hover == Some(Hit::Studio(Part::Module(*m)));
        if let Some(c) = f.colour(*m) {
            p.fill(r, 3.0, mix(p.style.top, c, 0.28));
            p.edge(r, 3.0, 1.8, c);
        } else {
            p.edge(r, 3.0, if hot { 1.2 } else { 0.6 }, INK.gamma_multiply(if hot { 0.9 } else { 0.45 }));
        }
    }
    for (r, title, _) in &l.sections {
        if !title.is_empty() { p.bold(pos2(r.center().x, r.min.y + 7.5), Align2::CENTER_CENTER, title, 6.8, INK); }
    }
    scope(p, sh);
    meters(p, sh, levels);
    for (i, r) in desk::SMALL.iter().enumerate() {
        let hot = v.hover == Some(Hit::Studio(Part::Page(SIGNALS + i as u8)));
        p.fill(*r, 3.0, Color32::from_gray(0x14));
        p.edge(*r, 3.0, if hot { 2.0 } else { 1.0 }, if hot { AMBER } else { INK });
        fine(p, pos2(r.min.x + 8.0, r.min.y + 9.0), Align2::LEFT_CENTER, ["SIGNAL PINS", "VOLTAGE PINS"][i], 8.0, Color32::from_gray(0xe8));
        fine(p, pos2(r.max.x - 8.0, r.min.y + 9.0), Align2::RIGHT_CENTER, "click to open", 7.4, Color32::from_gray(0xa0));
        let field = Rect::from_min_max(r.min + vec2(8.0, 18.0), r.max - vec2(8.0, 8.0));
        let sheet = d.sheet(board, i as u8, field, 2.0, None);
        // the holes: a stripe for each row, cut between the columns, because thousands of dots cost too much each time a meter moves
        let bar = |from: Pos2, to: Pos2, c: u8| { p.p.rect_filled(Rect::from_min_max(p.at(from), p.at(to)), 0.0, Color32::from_gray(c)); };
        for a in &sheet.rows { bar(pos2(field.min.x, a.mid - 0.6), pos2(field.max.x, a.mid + 0.6), 0x50); }
        let mut x = field.min.x;
        for end in sheet.columns.iter().map(|b| b.mid - 0.6).chain([field.max.x]) {
            bar(pos2(x, field.min.y), pos2(end, field.max.y), 0x14);
            x = end + 1.2;
        }
        small_pins(p, &sheet, board, 2.7);
    }
}
fn small_pins(p: &Pen, s: &Sheet, board: &Board, r: f32) {
    for a in &s.rows {
        for b in &s.columns {
            if let Some(k) = board.pin(a.jack as usize, b.jack as usize) { p.p.circle_filled(p.at(pos2(b.mid, a.mid)), r * p.s, PINS[k as usize % PINS.len()].0); }
        }
    }
}
fn scope(p: &Pen, sh: &Shared) {
    let r = Rect::from_min_max(pos2(368.0, 48.0), pos2(612.0, 228.0));
    p.fill(r.expand(2.0), 8.0, Color32::from_gray(0x18));
    p.grad(r.shrink(3.0), &[(0.0, Color32::from_rgb(0x10, 0x2a, 0x20)), (1.0, Color32::from_rgb(0x08, 0x18, 0x12))]);
    let green = Color32::from_rgb(0x50, 0xe0, 0x90);
    for i in 1..8 { let x = r.min.x + r.width() * i as f32 / 8.0; p.line(pos2(x, r.min.y + 4.0), pos2(x, r.max.y - 4.0), 0.5, green.gamma_multiply(0.25)) }
    for i in 1..6 { let y = r.min.y + r.height() * i as f32 / 6.0; p.line(pos2(r.min.x + 4.0, y), pos2(r.max.x - 4.0, y), 0.5, green.gamma_multiply(0.25)) }
    let screen = &sh.screen;
    let point = |k: usize, i: usize| screen.get(desk::TRACES + k * desk::TRACE + i);
    // a volt to a line, and with two traces each about its own
    let y = |v: f32, mid: f32| (mid - v * r.height() / 6.0).clamp(r.min.y + 5.0, r.max.y - 5.0);
    let trace = |all: Vec<Pos2>, c: Color32| { p.p.add(egui::Shape::line(all.into_iter().map(|q| p.at(q)).collect(), Stroke::new(1.3 * p.s, c))); };
    let across = |k: usize, mid: f32| (0..desk::TRACE).map(|i| pos2(r.min.x + 5.0 + (r.width() - 10.0) * i as f32 / (desk::TRACE - 1) as f32, y(point(k, i), mid))).collect::<Vec<_>>();
    let mid = r.center();
    match screen.get(desk::SCOPE) as u8 {
        1 => trace(across(0, mid.y), green),
        2 => {
            trace(across(0, mid.y - r.height() / 6.0), green);
            trace(across(1, mid.y + r.height() / 6.0), Color32::from_rgb(0xd8, 0xe0, 0x60));
        }
        3 => trace((0..desk::TRACE).map(|i| pos2((mid.x + point(0, i) * r.height() / 6.0).clamp(r.min.x + 5.0, r.max.x - 5.0), y(point(1, i), mid.y))).collect(), green),
        _ => fine(p, mid, Align2::CENTER_CENTER, "pin a sound to Oscilloscope Y1", 8.4, green.gamma_multiply(0.7)),
    }
    fine(p, pos2(368.0, 248.0), Align2::LEFT_CENTER, "FREQUENCY METER", 7.0, INK);
    lit(p, Rect::from_min_max(pos2(470.0, 238.0), pos2(612.0, 258.0)), &hertz(screen.get(desk::HERTZ)));
}
/// Four figures of a frequency.
fn hertz(hz: f32) -> String {
    if hz <= 0.0 { return "- - - - Hz".into() }
    let places = if hz < 100.0 { 2 } else if hz < 1000.0 { 1 } else { 0 };
    format!("{hz:.places$} Hz")
}
/// Red figures in a dark window.
fn lit(p: &Pen, r: Rect, t: &str) {
    p.fill(r.expand(1.5), 2.0, Color32::from_gray(0x08));
    p.grad(r, &[(0.0, Color32::from_rgb(0x20, 0x06, 0x04)), (1.0, Color32::from_rgb(0x32, 0x0a, 0x06))]);
    fine(p, r.center(), Align2::CENTER_CENTER, t, 12.0, LED);
}
fn meters(p: &Pen, sh: &Shared, levels: bool) {
    for i in 0..8 {
        let r = Rect::from_min_size(pos2(974.0 + 47.0 * i as f32, 42.0), vec2(43.0, 56.0));
        p.fill(r, 2.0, Color32::from_gray(0x24));
        p.grad(r.shrink(2.0), &[(0.0, Color32::from_gray(0xfa)), (1.0, Color32::from_gray(0xe2))]);
        let foot = pos2(r.center().x, r.max.y - 14.0);
        let to = |v: f32| { let a = (-90.0 + 72.0 * (v - 0.5)).to_radians(); vec2(a.cos(), a.sin()) };
        for k in 0..=8 { let d = to(k as f32 / 8.0); p.line(foot + d * 26.0, foot + d * if k % 4 == 0 { 31.0 } else { 29.0 }, 0.7, INK) }
        // a volt, or three either way
        let v = sh.screen.get(desk::METERS + i);
        let at = if levels { v / 1.5 } else { 0.5 + v / 6.0 };
        p.line(foot, foot + to(at.clamp(-0.04, 1.04)) * 28.0, 1.0, Color32::from_rgb(0xa0, 0x18, 0x10));
        p.fill(Rect::from_min_max(pos2(r.min.x + 2.0, r.max.y - 13.0), r.max - vec2(2.0, 2.0)), 0.0, Color32::from_gray(0x24));
        fine(p, pos2(r.center().x, r.max.y - 7.5), Align2::CENTER_CENTER, &(i + 1).to_string(), 7.4, Color32::WHITE);
    }
    fine(p, pos2(974.0, 126.0), Align2::LEFT_CENTER, "SEQUENCER TIME", 7.0, INK);
    lit(p, Rect::from_min_max(pos2(1056.0, 110.0), pos2(1150.0, 142.0)), &format!("{:04.0}", sh.screen.get(desk::COUNT)));
    fine(p, pos2(1164.0, 126.0), Align2::LEFT_CENTER, "EVENTS", 7.0, INK);
    lit(p, Rect::from_min_max(pos2(1210.0, 110.0), pos2(1344.0, 142.0)), &format!("{} of 256", sh.tape.as_ref().map_or(0, |t| t.len())));
}

/// A pin seen from above, with its foot in shadow.
fn pin(p: &Pen, at: Pos2, r: f32, col: Color32) {
    p.p.circle_filled(p.at(at + vec2(0.7, 1.2)), (r + 0.6) * p.s, Color32::BLACK);
    p.disc(at, r, mix(col, Color32::WHITE, 0.35), mix(col, Color32::BLACK, 0.3));
    p.p.circle_filled(p.at(at), r * 0.5 * p.s, mix(col, Color32::WHITE, 0.2));
}

fn matrix(p: &Pen, d: &Studio, v: &View, board: &Board, f: &Follow) {
    let desk = &v.studio;
    let s = d.page(board, desk);
    let (field, half) = (s.field, s.pitch / 2.0);
    let size = if desk.lens.is_some() { 9.2 } else { 7.9 };
    let over = match v.hover {
        Some(Hit::Studio(Part::Hole(o, i) | Part::Pinned(o, i) | Part::Take(o, i))) => Some((Some(o), Some(i))),
        Some(Hit::Studio(Part::Line(j))) => Some((Some(j), Some(j))),
        _ => desk.spot.map(|(o, i)| (Some(o), Some(i))),
    };
    let on = |j: u8, k: usize| over.is_some_and(|o| [o.0, o.1][k] == Some(j));
    p.grad(field.expand(3.0), &[(0.0, Color32::from_gray(0x24)), (1.0, Color32::from_gray(0x16))]);
    for (lines, row) in [(&s.rows, true), (&s.columns, false)] {
        for (k, l) in lines.iter().enumerate() {
            let place = &d.places[l.jack as usize];
            let (name, hot, tint) = (board.jacks()[l.jack as usize].name, on(l.jack, !row as usize), f.colour(place.module));
            let strip = |a: f32, b: f32| if row { Rect::from_min_max(pos2(a, l.mid - half.y), pos2(b, l.mid + half.y)) } else { Rect::from_min_max(pos2(l.mid - half.x, a), pos2(l.mid + half.x, b)) };
            let (edge, far) = if row { (field.min.x, field.max.x) } else { (field.min.y, field.max.y) };
            let label = strip(edge - if row { 144.0 } else { 104.0 }, edge - 4.0);
            if let Some(c) = tint { p.fill(label, 0.0, mix(p.style.top, c, 0.45)) }
            if tint == Some(HERE) { p.fill(strip(edge, far), 0.0, HERE.gamma_multiply(0.35)) }
            if hot {
                p.fill(label, 0.0, AMBER);
                p.fill(strip(edge, far), 0.0, AMBER.gamma_multiply(0.22));
            }
            let t = format!("{name}  {}", place.number);
            if row { fine(p, pos2(edge - 7.0, l.mid), Align2::RIGHT_CENTER, &t, size, INK) } else { upright(p, pos2(l.mid, edge - 7.0), &t, size) }
            // a line where the module changes
            if k > 0 && d.module(lines[k - 1].jack as usize) != place.module {
                let r = strip(edge, far);
                let (a, b) = if row { (r.left_top(), r.right_top()) } else { (r.left_top(), r.left_bottom()) };
                p.line(a, b, 0.6, Color32::from_gray(0x78));
            }
        }
    }
    let r = (half.min_elem() - 1.0).clamp(2.0, 7.0);
    for a in &s.rows {
        for b in &s.columns {
            let at = pos2(b.mid, a.mid);
            match board.pin(a.jack as usize, b.jack as usize) {
                Some(k) => pin(p, at, r, PINS[k as usize % PINS.len()].0),
                None => {
                    let c = p.r(Rect::from_center_size(at, Vec2::splat(r * 0.95)));
                    p.p.rect_filled(c, r * 0.4 * p.s, Color32::from_gray(0x5a));
                    p.p.rect_filled(c.shrink(0.8 * p.s), r * 0.4 * p.s, Color32::BLACK);
                }
            }
        }
    }
    if let Some((Some(o), Some(i))) = over && let (Some(a), Some(b)) = (s.rows.iter().find(|l| l.jack == o), s.columns.iter().find(|l| l.jack == i)) {
        p.p.circle_stroke(p.at(pos2(b.mid, a.mid)), (r + 1.4) * p.s, Stroke::new(1.4 * p.s, AMBER));
    }
    if let Some(lens) = desk.lens {
        let all = d.sheet(board, desk.page - SIGNALS, desk::MAP, 1.0, None);
        p.fill(desk::MAP.expand(3.0), 2.0, Color32::from_gray(0x18));
        small_pins(p, &all, board, 1.5);
        let (y, x) = (all.rows[lens[0].min(all.rows.len() - 1)].mid - all.pitch.y / 2.0, all.columns[lens[1].min(all.columns.len() - 1)].mid - all.pitch.x / 2.0);
        p.edge(Rect::from_min_size(pos2(x, y), desk::MAP.size() / 2.0).intersect(desk::MAP.expand(1.0)), 0.0, 1.4, AMBER);
    } else {
        for (k, t) in ["Click a hole to put a pin in or take it out.", "Click a name to select its module."].into_iter().enumerate() { wrapped(p, pos2(16.0, 52.0 + 40.0 * k as f32), t, 120.0) }
    }
}
fn wrapped(p: &Pen, at: Pos2, t: &str, wide: f32) {
    let g = p.p.layout(t.into(), FontId::new(8.0 * p.s, diagram::lettering()), INK, wide * p.s);
    p.p.galley(p.at(at), g, INK);
}

fn side(p: &Pen, d: &Studio, l: &Layout, ps: &[P1], sh: &Shared, v: &View, board: &Board, cables: &[Cable], f: &Follow) {
    let desk = &v.studio;
    let hot = |x: Part| v.hover == Some(Hit::Studio(x));
    let text = |at: Pos2, a: Align2, t: &str, size: f32, c: Color32| fine(p, at, a, t, size, c);
    let paper = Color32::from_rgb(0xf4, 0xf3, 0xee);
    let r = desk::SEARCH;
    p.fill(r, 3.0, paper);
    p.edge(r, 3.0, if desk.typing { 2.0 } else { 1.0 }, if desk.typing { HERE } else { INK });
    let at = r.left_center() + vec2(8.0, 0.0);
    if desk.search.is_empty() && !desk.typing {
        text(at, Align2::LEFT_CENTER, "Find by name: filter 3, osc 7 sync, attack ...", 9.6, INK.gamma_multiply(0.6));
    } else {
        text(at, Align2::LEFT_CENTER, &format!("{}{}", desk.search, if desk.typing { "|" } else { "" }), 10.4, INK);
    }
    for (i, (col, name)) in PINS.iter().enumerate() {
        let at = desk::STORE + vec2(i as f32 * desk::APART, 0.0);
        if v.pin as usize == i { p.edge(Rect::from_min_max(at - vec2(9.0, 9.0), at + vec2(45.0, 9.0)), 3.0, 1.6, HERE) }
        pin(p, at, 5.0, *col);
        text(at + vec2(10.0, 0.0), Align2::LEFT_CENTER, name, 9.0, INK);
    }
    let button = |r: Rect, t: &str, on: bool, hot: bool| {
        p.fill(r, 3.0, if on { Color32::from_gray(0x30) } else { mix(paper, Color32::BLACK, if hot { 0.2 } else { 0.1 }) });
        text(r.center(), Align2::CENTER_CENTER, t, 9.0, if on { Color32::WHITE } else { INK });
    };
    button(desk::LENS, "twice as large", desk.lens.is_some(), hot(Part::Lens));
    let lines = d.lines(board, cables, desk);
    let pins = cables.iter().filter(|c| board.jacks()[c.0].board == desk.page - SIGNALS).count();
    for (i, t) in [format!("Pins in ({pins})"), "Modules".into()].into_iter().enumerate() { button(desk::TABS[i], &t, desk.search.is_empty() && desk.modules == (i == 1), hot(Part::Tab(i as u8))) }
    p.fill(desk::LIST, 2.0, paper);
    if lines.is_empty() { text(desk::LIST.center(), Align2::CENTER_CENTER, if desk.search.is_empty() { "No pins in this matrix" } else { "Nothing has that name" }, 10.0, INK.gamma_multiply(0.6)) }
    let mut last = 0;
    for (k, (t, part)) in lines.iter().enumerate() {
        let Some(r) = Studio::slot(desk, k) else { continue };
        last = k + 1;
        let (over, take) = match *part { Part::Pinned(o, i) => (hot(*part) || hot(Part::Take(o, i)), true), x => (hot(x), false) };
        let module = match *part { Part::Module(m) => Some(m), Part::Line(j) => Some(d.module(j as usize)), Part::Pinned(o, _) => Some(d.module(o as usize)), _ => None };
        let tint = match *part {
            Part::Pinned(o, i) => (desk.module.is_some() && [o, i].iter().any(|j| Some(d.module(*j as usize)) == desk.module)).then_some(HERE),
            _ => module.and_then(|m| f.colour(m)),
        };
        if let Some(c) = tint { p.fill(r, 0.0, mix(paper, c, 0.25)) }
        if over || matches!(*part, Part::Pinned(o, i) if desk.spot == Some((o, i))) { p.fill(r, 0.0, AMBER.gamma_multiply(0.6)) }
        text(r.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, t, 9.0, INK);
        if take { text(r.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, "x", 9.6, if over { Color32::from_rgb(0xb0, 0x10, 0x10) } else { INK.gamma_multiply(0.5) }) }
    }
    if last < lines.len() { text(desk::LIST.right_bottom() - vec2(6.0, 6.0), Align2::RIGHT_CENTER, &format!("{} more, scroll", lines.len() - last), 7.6, HERE) }

    let r = desk::FOLLOW;
    p.edge(r, 3.0, 0.9, INK);
    let Some(m) = desk.module else {
        text(r.center(), Align2::CENTER_CENTER, "Select a module to follow what goes through it", 9.6, INK.gamma_multiply(0.7));
        return;
    };
    let name = Rect::from_min_size(r.min + vec2(6.0, 5.0), vec2(r.width() - 12.0, 19.0));
    p.fill(name, 3.0, HERE);
    text(name.center(), Align2::CENTER_CENTER, d.modules[m as usize].name, 11.0, Color32::WHITE);
    let [into, from] = d.ends(cables, m);
    for (side, (all, head, colour)) in [(into, "COMES FROM", FROM), (from, "GOES TO", TO)].into_iter().enumerate() {
        let x = r.min.x + r.width() * (0.25 + 0.5 * side as f32);
        p.bold(pos2(x, r.min.y + 34.0), Align2::CENTER_CENTER, head, 7.6, mix(colour, Color32::BLACK, 0.35));
        for (k, (o, i, _)) in all.iter().take(desk::ENDS).enumerate() {
            let r = end(side, k).shrink2(vec2(4.0, 1.0));
            let (far, near) = if side == 0 { (*o, *i) } else { (*i, *o) };
            let over = hot(Part::Module(d.module(far)));
            p.fill(r, 2.0, mix(paper, colour, if over { 0.6 } else { 0.22 }));
            text(r.min + vec2(5.0, 5.6), Align2::LEFT_CENTER, board.jacks()[far].name, 8.6, INK);
            text(r.min + vec2(5.0, 13.6), Align2::LEFT_CENTER, &format!("{} {}", if side == 0 { "into" } else { "from" }, board.jacks()[near].name), 7.0, INK.gamma_multiply(0.75));
        }
        if all.len() > desk::ENDS { text(pos2(x, r.max.y - 5.0), Align2::CENTER_CENTER, &format!("and {} more", all.len() - desk::ENDS), 7.6, INK) }
        if all.is_empty() { text(pos2(x, r.min.y + 54.0), Align2::CENTER_CENTER, "nothing", 8.6, INK.gamma_multiply(0.6)) }
    }
    p.edge(desk::DOCK, 3.0, 0.9, INK);
    if l.controls.len() <= 10 { text(desk::DOCK.min + vec2(8.0, 10.0), Align2::LEFT_CENTER, "Its settings", 8.0, INK) }
    for c in &l.controls { control(p, c, ps, sh, v) }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, d: &Studio, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, board: &Board) {
    let (w, h) = (l.size.x, l.size.y);
    let desk = &v.studio;
    super::board(p, Rect::from_min_max(Pos2::ZERO, pos2(w, h)));
    let plate = Rect::from_min_max(pos2(9.0, desk::TOP), pos2(w - 9.0, desk::FOOT));
    p.fill(plate.expand(1.5), 2.0, Color32::BLACK);
    p.grad(plate, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.print(pos2(88.0, 19.0), &def.name.to_uppercase(), 14.0, Color32::from_rgb(0xf4, 0xea, 0xd8));
    for (i, t) in desk::PAGES.iter().enumerate() {
        let (r, on) = (tab(i), desk.page == i as u8);
        p.fill(r, 3.0, if on { def.style.top } else { Color32::from_gray(if v.hover == Some(Hit::Studio(Part::Page(i as u8))) { 0x50 } else { 0x2c }) });
        fine(p, r.center(), Align2::CENTER_CENTER, t, 9.4, if on { INK } else { Color32::from_gray(0xe4) });
    }
    display(p, l, ps, sh, v, preset, 0x4c);
    for (x, on, colour, name) in [(1258.0, sh.sounding() != 0, LED, "key"), (1304.0, sh.learning().is_some(), AMBER, "learn")] {
        p.led(pos2(x, 19.0), on, colour);
        fine(p, pos2(x + 9.0, 19.0), Align2::LEFT_CENTER, name, 8.0, Color32::from_gray(0xf0));
    }
    let cables = board.cables();
    let reach = |forward| desk.module.map_or(0, |m| d.reach(&cables, m, forward));
    let f = Follow { module: desk.module, from: reach(false), to: reach(true) };
    match desk.page {
        CONSOLE => {
            console(p, d, l, sh, v, board, &f, ps.get(d.levels as usize).is_some_and(|q| q.value() > 0.5));
            for c in &l.controls { control(p, c, ps, sh, v) }
            // an envelope's lamp beside its name
            for i in 0..3 { p.led(pos2(24.0, 178.0 + 62.0 * i as f32), sh.screen.get(desk::LAMPS + i) > 0.5, LED) }
        }
        SEQUENCER => roll::page(p, d, l, ps, sh, v),
        _ => {
            matrix(p, d, v, board, &f);
            side(p, d, l, ps, sh, v, board, &cables, &f);
        }
    }

    let sounding = sh.sounding();
    let bed = Rect::from_min_max(pos2(9.0, KEYS - 5.0), pos2(w - 9.0, h - 5.0));
    leather(p, bed, 9);
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    for (i, (r, name)) in l.wheels.iter().zip(["pitch", "stick up"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        fine(p, pos2(r.center().x, r.max.y + 9.0), Align2::CENTER_CENTER, name, 7.0, Color32::from_gray(0xe0));
    }
}
