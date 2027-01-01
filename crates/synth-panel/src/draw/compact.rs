//! The compact look: a flat black plastic case with fine white print, blocks outlined in blue and red, small grey rubber buttons, a liquid-crystal display
//! with a strip for pictures, and four octaves of short keys with one wheel beside them. Every value has a box of its own, so nothing hides behind the display.
use super::*;

const KEYS: f32 = 444.0;
/// The display and the strip under its two lines.
const DISPLAY: Rect = Rect { min: pos2(246.0, 78.0), max: pos2(486.0, 134.0) };
/// The two buttons that load and save a file.
const FILE: [Rect; 2] = [Rect { min: pos2(218.0, 150.0), max: pos2(286.0, 168.0) }, Rect { min: pos2(294.0, 150.0), max: pos2(362.0, 168.0) }];
pub const TRAVEL: f32 = 84.0;
const GLASS: Color32 = Color32::from_rgb(0x9c, 0xa8, 0x90);
const LCD: Color32 = Color32::from_rgb(0x1a, 0x20, 0x1a);
/// Between two buttons of a `Choice`.
const STEP: f32 = 46.0;
const CAP: Vec2 = vec2(27.0, 11.0);

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(14.0, 48.0), pos2(w - 14.0, KEYS - 20.0)),
        keys: Rect::from_min_max(pos2(120.0, KEYS), pos2(w - 24.0, h - 10.0)),
        range: (36, 84),
        black_h: 0.58 * (h - 10.0 - KEYS),
        wheels: vec![Rect::from_min_size(pos2(56.0, KEYS + 24.0), vec2(20.0, h - KEYS - 70.0))],
        bender: None,
        pads: Vec::new(),
        display: DISPLAY,
        effects: Rect::from_min_size(pos2(424.0, 146.0), vec2(84.0, 25.0)),
        list: Rect::from_min_max(pos2(202.0, 234.0), pos2(w - 14.0, KEYS - 12.0)),
    }
}

/// Which of the file buttons is here: the first loads, the other saves.
pub fn file(at: Pos2) -> Option<bool> { FILE.iter().position(|r| r.contains(at)).map(|i| i == 1) }

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Field(w) => vec2(w, 29.0),
        Kind::Fader => vec2(34.0, TRAVEL + 22.0),
        Kind::Choice(names) => vec2(STEP * names.len() as f32, 32.0),
        _ => vec2(44.0, 32.0),
    }
}
fn spot(c: &Placed, i: usize, n: usize) -> Pos2 { c.rect.center() + vec2(STEP * (i as f32 - (n as f32 - 1.0) / 2.0), 5.0) }
pub fn pointed(c: &Placed, steps: Option<usize>, at: Pos2) -> Option<f32> {
    let Kind::Choice(names) = c.kind else { return None };
    let n = names.len();
    let i = (0..n).min_by(|a, b| (spot(c, *a, n).x - at.x).abs().total_cmp(&(spot(c, *b, n).x - at.x).abs()))?;
    Some(names[i].1 as f32 / steps?.max(1) as f32)
}

fn small(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) {
    p.p.text(p.at(at), a, t, FontId::new(size * p.s, moulded::lettering()), c);
}
/// A rubber button in its hole, with its name above and a light between them.
fn button(p: &Pen, at: Pos2, name: &str, lit: Option<bool>, ghost: bool, hot: bool) {
    let r = Rect::from_center_size(at, CAP);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    p.fill(r.expand(1.2), 2.5, Color32::from_gray(0x04));
    p.grad(r, &[(0.0, g(0x92)), (0.2, g(0x74)), (0.8, g(0x62)), (1.0, g(0x44))]);
    if ghost { p.edge(r.expand(3.0), 3.0, 1.4, AMBER) }
    let up = r.min.y;
    small(p, pos2(at.x, up - if lit.is_some() { 14.0 } else { 7.0 }), Align2::CENTER_CENTER, name, 6.4, p.ink());
    if let Some(on) = lit {
        let l = Rect::from_center_size(pos2(at.x, up - 6.0), vec2(7.0, 3.0));
        if on { p.fill(l.expand(2.0), 2.0, LED.gamma_multiply(0.35)) }
        p.fill(l, 0.5, if on { LED } else { Color32::from_rgb(0x42, 0x10, 0x0c) });
    }
}
fn fader(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    let y = |v: f32| m.y + TRAVEL * (0.5 - v);
    p.fill(Rect::from_center_size(m, vec2(7.0, TRAVEL + 14.0)), 2.0, Color32::BLACK);
    for i in 0..=10 { p.line(pos2(m.x + 9.0, y(i as f32 / 10.0)), pos2(m.x + if i % 5 == 0 { 16.0 } else { 13.0 }, y(i as f32 / 10.0)), 0.8, p.ink()) }
    if let Some(g) = ghost { p.line(pos2(m.x - 13.0, y(g)), pos2(m.x + 13.0, y(g)), 2.0, AMBER) }
    let cap = Rect::from_center_size(pos2(m.x, y(v)), vec2(17.0, 12.0));
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.shadow(cap, 1.0, 3.0, 5.0, 200);
    p.grad(cap, &[(0.0, g(0x70)), (0.2, g(0x3c)), (0.8, g(0x2a)), (1.0, g(0x14))]);
    p.line(pos2(cap.min.x, cap.center().y), pos2(cap.max.x, cap.center().y), 1.3, Color32::from_gray(0xf0));
    small(p, pos2(m.x, c.rect.min.y - 6.0), Align2::CENTER_CENTER, &c.label.to_uppercase(), 6.6, p.ink());
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    p.grad(Rect::from_min_size(Pos2::ZERO, l.size), &[(0.0, mix(def.style.top, Color32::WHITE, 0.10)), (0.012, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(83);
    let mut grain = Mesh::default();
    for _ in 0..9000 {
        let at = pos2(rnd() * w, rnd() * (KEYS - 12.0));
        grain.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.9, 0.8))), if rnd() > 0.5 { shine(5) } else { shade(38) });
    }
    p.p.add(Shape::mesh(grain));

    // the name, and a line under it over the whole width
    p.p.text(p.at(pos2(22.0, 23.0)), Align2::LEFT_CENTER, def.name, FontId::new(23.0 * p.s, lettering()), ink);
    small(p, pos2(w - 22.0, 25.0), Align2::RIGHT_CENTER, &def.tagline.to_uppercase(), 10.0, ink);
    p.line(pos2(14.0, 41.0), pos2(w - 14.0, 41.0), 1.4, ink);

    for (r, title, accent) in l.sections.iter().filter(|s| !s.1.is_empty()) {
        p.edge(*r, 3.0, 1.1, *accent);
        let bar = Rect::from_min_size(r.min, vec2(r.width(), 14.0));
        p.fill(bar, 3.0, *accent);
        p.fill(Rect::from_min_max(pos2(bar.min.x, bar.max.y - 4.0), bar.max), 0.0, *accent);
        small(p, bar.min + vec2(7.0, 7.2), Align2::LEFT_CENTER, title, 8.2, Color32::from_gray(0x0a));
    }
    for (x, y, t) in &l.prints { small(p, pos2(*x, *y), Align2::CENTER_CENTER, t, 7.0, ink) }
    for [x0, y0, x1, y1] in &l.rules {
        // from one block to the next, with a head
        p.line(pos2(*x0, *y0), pos2(*x1, *y1), 1.6, ink);
        let tri = [pos2(*x1, *y1), pos2(x1 - 4.0, y1 - 3.5), pos2(x1 - 4.0, y1 + 3.5)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, ink, Stroke::NONE));
    }

    // the display: the sound, and what was turned last
    let d = l.display;
    p.fill(d.expand(5.0), 4.0, Color32::from_gray(0x05));
    p.edge(d.expand(5.0), 4.0, 0.8, shine(40));
    p.grad(d, &[(0.0, mix(GLASS, Color32::BLACK, 0.18)), (0.2, GLASS), (1.0, mix(GLASS, Color32::WHITE, 0.08))]);
    let turned = v.tip.turned().map(|i| format!("{} {}", ps[i].name(), ps[i].text(ps[i].value())));
    let second = v.deck.message().map(str::to_string).or(turned).unwrap_or_else(|| "SELECT A SOUND: CLICK HERE".into());
    for (y, t, size) in [(0.32, shown(ps, sh, preset).to_uppercase(), 14.0), (0.74, second.to_uppercase().replace('\n', " "), 10.0f32)] {
        let font = |size: f32| FontId::monospace(size * p.s);
        let wide = p.p.layout_no_wrap(t.clone(), font(size), LCD).size().x / p.s;
        p.p.text(p.at(pos2(d.min.x + 8.0, d.min.y + d.height() * y)), Align2::LEFT_CENTER, &t, font(size.min(size * (d.width() - 16.0) / wide)), LCD);
    }
    p.grad(Rect::from_min_size(d.min, vec2(d.width(), 5.0)), &[(0.0, shade(80)), (1.0, shade(0))]);
    for (x, dir, id) in [(d.min.x - 17.0, -1.0, -1), (d.max.x + 17.0, 1.0, 1)] {
        let r = Rect::from_center_size(pos2(x, d.center().y), vec2(15.0, 22.0));
        let g = |x: u8| Color32::from_gray(x + if v.hover == Some(Hit::Preset(id)) { 24 } else { 0 });
        p.fill(r.expand(1.2), 2.5, Color32::BLACK);
        p.grad(r, &[(0.0, g(0x92)), (0.2, g(0x74)), (1.0, g(0x4a))]);
        let c = r.center();
        let tri = [c + vec2(3.5 * dir, 0.0), c + vec2(-2.5 * dir, -4.5), c + vec2(-2.5 * dir, 4.5)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, Color32::from_gray(0x10), Stroke::NONE));
    }
    for (i, (r, name)) in FILE.iter().zip(["LOAD", "SAVE"]).enumerate() {
        button(p, r.center() + vec2(0.0, 4.0), name, None, false, v.hover == Some(Hit::File(i == 1)));
    }

    for (rect, draw) in &l.figures { draw(&figure::Sketch { pen: p, ps, rect: *rect, readings: sh.readings() }) }
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand(1.0), 3.0, AMBER.gamma_multiply(0.5)) }
        match c.kind {
            Kind::Button => button(p, c.rect.center() + vec2(0.0, 5.0), &c.label.to_uppercase(), Some(at > 0.5), ghost.is_some(), hot),
            Kind::Choice(names) => {
                let step = (at * q.steps().unwrap_or(1) as f32).round() as u8;
                for (i, (t, s)) in names.iter().enumerate() { button(p, spot(c, i, names.len()), t, Some(step == *s), ghost.is_some() && step == *s, hot) }
            }
            Kind::Fader => fader(p, c, at, ghost, hot),
            _ => digital::value(p, c, &q.text(at), at, ghost, hot),
        }
    }

    // a rail, the wheel and the keys
    let g = Color32::from_gray;
    p.grad(Rect::from_min_max(pos2(0.0, KEYS - 12.0), pos2(w, KEYS)), &[(0.0, g(0x34)), (0.25, g(0x16)), (1.0, g(0x04))]);
    p.grad(Rect::from_min_max(pos2(0.0, KEYS), pos2(w, h)), &[(0.0, g(0x12)), (1.0, g(0x0a))]);
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    if let Some(r) = l.wheels.first() {
        wheel(p, *r, sh.wheel(0) * 0.5 + 0.5, v.hover == Some(Hit::Wheel(0)));
        small(p, pos2(r.center().x, r.max.y + 14.0), Align2::CENTER_CENTER, "PITCH BEND", 6.6, ink);
    }
}
