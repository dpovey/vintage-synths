//! The look of a plate reverb's remote control: a grey enamelled steel front. In its window the plate hangs in its springs, seen from the edge, with the coil that
//! shakes it, the two pickups, and the porous sheet beside it, which is as near as the `Dial` with the decay time has it.
use super::*;

const WINDOW: Rect = Rect { min: pos2(26.0, 62.0), max: pos2(206.0, 316.0) };
/// By kind: the one for the decay time, and the others.
const MAIN: f32 = 50.0;
const SMALL: f32 = 27.0;
const KEY: Vec2 = vec2(46.0, 26.0);

fn radius(k: Kind) -> f32 {
    if matches!(k, Kind::Dial(_)) { MAIN } else { SMALL }
}
/// A row of keys, as wide as their names need.
fn key_w(names: &[&str]) -> f32 {
    if names.iter().any(|n| n.len() > 3) { 1.5 * KEY.x } else { KEY.x }
}
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Switch(names) => vec2(key_w(names) * names.len() as f32, KEY.y + 8.0),
        _ => Vec2::splat(2.0 * radius(k) + 6.0),
    }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Switch(names) = c.kind else { return None };
    let n = names.len() as f32;
    Some(((at.x - c.rect.min.x) / c.rect.width() * n).floor().clamp(0.0, n - 1.0) / (n - 1.0))
}

fn window(p: &Pen, decay: f32, felt: Color32) {
    let g = Color32::from_gray;
    let r = WINDOW;
    p.edge(r.expand(2.0), 3.0, 2.0, shade(120));
    p.grad(r, &[(0.0, g(0x14)), (1.0, g(0x24))]);
    let x = r.min.x + 62.0;
    let (top, foot) = (r.min.y + 42.0, r.max.y - 42.0);
    // the frame, and the springs between it and the plate
    for (bar, end, way) in [(r.min.y + 14.0, top, 1.0), (r.max.y - 14.0, foot, -1.0)] {
        p.fill(Rect::from_center_size(pos2(x, bar), vec2(70.0, 7.0)), 1.0, g(0x6a));
        let turns = 9;
        let from = bar + way * 3.5;
        let coil: Vec<Pos2> = (0..=turns).map(|i| {
            let side = if i == 0 || i == turns { 0.0 } else if i % 2 == 0 { 4.0 } else { -4.0 };
            p.at(pos2(x + side, from + (end - from) * i as f32 / turns as f32))
        }).collect();
        p.p.add(Shape::line(coil, Stroke::new(1.2 * p.s, g(0xa8))));
    }
    // the sheet: near and far as ears judge it, by ratios, as its distance goes
    let gap = 7.0 + 62.0 * decay;
    let sheet = Rect::from_min_max(pos2(x + gap, top + 4.0), pos2(x + gap + 13.0, foot - 4.0));
    p.fill(sheet.expand2(vec2(3.0, 0.0)).translate(vec2(5.0, 0.0)), 1.0, g(0x4a));
    p.fill(sheet, 1.0, felt);
    let mut rnd = synth_noise(41);
    let mut m = Mesh::default();
    for _ in 0..420 {
        let at = sheet.min + vec2(rnd() * (sheet.width() - 1.2), rnd() * (sheet.height() - 1.2));
        m.add_colored_rect(p.r(Rect::from_min_size(at, Vec2::splat(1.2))), if rnd() > 0.5 { shade(70) } else { shine(26) });
    }
    p.p.add(Shape::mesh(m));
    // the plate, with the coil that shakes it and a pickup either side of that
    p.fill(Rect::from_center_size(pos2(x, 0.5 * (top + foot)), vec2(3.4, foot - top)), 0.5, g(0xdc));
    let at = |t: f32| top + t * (foot - top);
    let coil = Rect::from_min_max(pos2(x - 30.0, at(0.5) - 13.0), pos2(x - 9.0, at(0.5) + 13.0));
    p.grad(coil, &[(0.0, g(0x9a)), (1.0, g(0x50))]);
    p.fill(Rect::from_min_max(pos2(x - 9.0, at(0.5) - 4.0), pos2(x - 1.5, at(0.5) + 4.0)), 0.0, Color32::from_rgb(0xc0, 0x74, 0x3a));
    for t in [0.2, 0.84] {
        p.fill(Rect::from_min_max(pos2(x - 12.0, at(t) - 4.0), pos2(x - 1.5, at(t) + 4.0)), 1.0, Color32::from_rgb(0xd9, 0xcf, 0xb2));
        p.line(pos2(x - 12.0, at(t)), pos2(x - 34.0, at(t)), 1.2, g(0x8c));
    }
    let print = g(0xc4);
    for (t, name) in [(0.2, "LEFT"), (0.5, "DRIVE"), (0.84, "RIGHT")] { p.bold(pos2(x - 34.0, at(t) - if name == "DRIVE" { 21.0 } else { 9.0 }), Align2::CENTER_CENTER, name, 8.5, print); }
    p.bold(pos2(sheet.center().x + 2.0, r.max.y - 26.0), Align2::CENTER_CENTER, "DAMPER", 8.5, print);
}

/// `marks`: where along the travel the scale says what.
fn knob(p: &Pen, m: Pos2, r: f32, v: f32, marks: &[(f32, &str)], hot: bool) {
    let dir = |v: f32| { let a = (135.0 + 270.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 { let d = dir(i as f32 / 10.0); if marks.is_empty() { p.line(m + d * (r + 4.0), m + d * (r + 8.0), 1.2, p.ink()) } }
    for (at, name) in marks {
        let d = dir(*at);
        p.line(m + d * (r + 4.0), m + d * (r + if name.is_empty() { 8.0 } else { 12.0 }), if name.is_empty() { 1.2 } else { 1.8 }, p.ink());
        p.bold(m + d * (r + 23.0), Align2::CENTER_CENTER, name, 14.0, p.ink());
    }
    bench::knob(p, m, r, 0.0, hot);
    // over that one's mark, which turns from another place
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.disc(m, r - 1.0, g(0x3a), g(0x12));
    p.disc(m, 0.7 * r, g(0x4c), g(0x1c));
    let d = dir(v);
    p.line(m + d * (0.25 * r), m + d * (r - 3.0), 0.06 * r + 1.4, Color32::from_gray(0xf2));
}

fn keys(p: &Pen, c: &Placed, names: &[&str], on: usize, hot: bool) {
    let w = key_w(names);
    for (i, name) in names.iter().enumerate() {
        let k = Rect::from_min_size(pos2(c.rect.min.x + w * i as f32, c.rect.center().y - 0.5 * KEY.y), vec2(w, KEY.y)).shrink2(vec2(2.0, 0.0));
        let (top, foot, ink) = if i == on { (0xf0, 0xd4, 0x14) } else { (0x46, 0x2a, 0xd8) };
        let more = if hot { 10 } else { 0 };
        if i != on { p.shadow(k, 2.0, 2.0, 5.0, 130) }
        p.grad(k, &[(0.0, Color32::from_gray(top + more)), (1.0, Color32::from_gray(foot + more))]);
        p.edge(k, 1.0, 1.0, shade(170));
        p.bold(k.center(), Align2::CENTER_CENTER, name, 11.5, Color32::from_gray(ink));
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.line(pos2(0.0, 1.0), pos2(w, 1.0), 1.4, shine(90));
    p.line(pos2(0.0, h - 1.0), pos2(w, h - 1.0), 1.4, shade(90));
    for (i, (x, y)) in [(13.0, 13.0), (w - 13.0, 13.0), (13.0, h - 13.0), (w - 13.0, h - 13.0)].into_iter().enumerate() { p.screw(pos2(x, y), 0.3 + 0.9 * i as f32) }
    p.bold(pos2(WINDOW.min.x, 34.0), Align2::LEFT_CENTER, def.name, 24.0, p.ink());
    p.bold(pos2(w - 28.0, 36.0), Align2::RIGHT_CENTER, &def.tagline.to_uppercase(), 11.0, p.ink());
    let decay = l.controls.iter().find(|c| matches!(c.kind, Kind::Dial(_))).map_or(0.5, |c| ps[c.index].value());
    window(p, decay, l.sections.first().map_or(Color32::from_gray(0x90), |s| s.2));

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        if let Kind::Switch(names) = c.kind {
            p.bold(m - vec2(0.0, 27.0), Align2::CENTER_CENTER, c.label, 11.0, p.ink());
            keys(p, c, names, (q.value() * (names.len() as f32 - 1.0)).round() as usize, hot);
            continue;
        }
        let r = radius(c.kind);
        knob(p, m, r, q.value(), if let Kind::Dial(marks) = c.kind { marks } else { &[] }, hot);
        p.bold(m + vec2(0.0, r + 19.0), Align2::CENTER_CENTER, c.label, 11.0, p.ink());
        p.bold(m + vec2(0.0, r + 34.0), Align2::CENTER_CENTER, &q.text(q.value()), if r == MAIN { 15.0 } else { 12.0 }, p.ink());
    }
}
