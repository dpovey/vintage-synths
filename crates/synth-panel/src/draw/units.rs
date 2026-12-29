//! The look of two rack units of about 1975, one above the other, for the left and the right side, over a narrow third one for what they share: black
//! steel with white outlines, small black knobs, cream push buttons, and a dark red window with three lit digits.
use super::*;

/// The height of one of the two units, and what is between them.
const UNIT: f32 = 176.0;
const GAP: f32 = 4.0;
const KNOB: f32 = 21.0;
/// From one button to the next, for the delays and for the pitches.
const DELAYS: f32 = 42.0;
const PITCHES: f32 = 45.0;
const CAP: Vec2 = vec2(31.0, 19.0);
const WINDOW: Rect = Rect { min: pos2(296.0, 26.0), max: pos2(436.0, 82.0) };
const LIMIT: f32 = 146.0;
const CREAM: Color32 = Color32::from_rgb(0xe9, 0xe0, 0xc6);
const RED: Color32 = Color32::from_rgb(0xff, 0x3b, 0x24);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Set(names) => vec2(DELAYS * names.len() as f32, CAP.y + 6.0),
        Kind::Choice(names) => vec2(PITCHES * names.len() as f32, CAP.y + 6.0),
        Kind::Button => CAP + vec2(12.0, 6.0),
        _ => Vec2::splat(2.0 * KNOB + 6.0),
    }
}
pub(crate) fn pointed(c: &Placed, now: f32, n: Option<usize>, at: Pos2) -> Option<f32> {
    let which = |each: f32, count: usize| ((at.x - c.rect.min.x) / each).clamp(0.0, count as f32 - 1.0) as usize;
    match c.kind {
        Kind::Set(names) => Some(banded::pushed(now, which(DELAYS, names.len()), names.len())),
        Kind::Choice(names) => {
            let step = names[which(PITCHES, names.len())].1;
            let n = n? as f32;
            Some(if (now * n).round() == step as f32 { 0.0 } else { step as f32 / n })
        }
        _ => None,
    }
}

/// One digit of seven segments, leaning a little.
fn digit(p: &Pen, c: Pos2, n: Option<u32>) {
    const LIT: [u8; 10] = [0b1111110, 0b0110000, 0b1101101, 0b1111001, 0b0110011, 0b1011011, 0b1011111, 0b1110000, 0b1111111, 0b1111011];
    let (w, h) = (8.0, 15.5);
    let q = |x: f32, y: f32| c + vec2(x * w - y * 1.8, y * h);
    let ends = [(q(-1.0, -1.0), q(1.0, -1.0)), (q(1.0, -1.0), q(1.0, 0.0)), (q(1.0, 0.0), q(1.0, 1.0)), (q(-1.0, 1.0), q(1.0, 1.0)), (q(-1.0, 0.0), q(-1.0, 1.0)), (q(-1.0, -1.0), q(-1.0, 0.0)), (q(-1.0, 0.0), q(1.0, 0.0))];
    for (i, (a, b)) in ends.into_iter().enumerate() {
        let d = (b - a).normalized() * 1.9;
        let on = n.is_some_and(|n| LIT[n as usize] >> (6 - i) & 1 == 1);
        if on { p.line(a + d, b - d, 6.5, RED.gamma_multiply(0.16)) }
        p.line(a + d, b - d, 2.9, if on { RED } else { shine(6) });
    }
}

/// A cream button, with its light over it.
fn button(p: &Pen, c: Pos2, on: bool, hot: bool) {
    let r = Rect::from_center_size(c, CAP);
    p.fill(r.expand(1.6), 2.5, Color32::BLACK);
    p.edge(r.expand(2.4), 3.0, 0.8, shine(46));
    let k = if on { 0.16 } else if hot { 0.0 } else { 0.06 };
    let top = mix(if hot { mix(CREAM, Color32::WHITE, 0.4) } else { CREAM }, Color32::BLACK, k);
    let r = if on { r.translate(vec2(0.0, 0.8)).shrink(0.6) } else { r };
    p.grad(r, &[(0.0, mix(top, Color32::WHITE, 0.45)), (0.12, top), (0.8, mix(top, Color32::BLACK, 0.12)), (1.0, mix(top, Color32::BLACK, 0.42))]);
    light(p, c - vec2(0.0, 18.0), on);
}
fn light(p: &Pen, c: Pos2, on: bool) {
    if on { for (r, a) in [(8.0, 0.12), (5.5, 0.25)] { p.p.circle_filled(p.at(c), r * p.s, RED.gamma_multiply(a)); } }
    p.disc(c, 3.0, Color32::from_gray(0x50), Color32::from_gray(0x18));
    p.disc(c, 2.3, if on { mix(RED, Color32::WHITE, 0.45) } else { Color32::from_rgb(0x4a, 0x14, 0x10) }, if on { RED } else { Color32::from_rgb(0x2a, 0x0a, 0x08) });
}

/// The steel of a unit, with the holes and screws it is held by.
fn steel(p: &Pen, r: Rect, seed: u32) {
    p.grad(r, &[(0.0, p.style.top), (1.0, p.style.bottom)]);
    let mut rnd = synth_noise(seed);
    let mut m = Mesh::default();
    for _ in 0..(r.area() / 180.0) as usize {
        let at = r.min + vec2(rnd() * r.width(), rnd() * r.height());
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0, 0.8))), if rnd() > 0.5 { shine(4) } else { shade(40) });
    }
    p.p.add(Shape::mesh(m));
    p.line(r.left_top() + vec2(0.0, 0.7), r.right_top() + vec2(0.0, 0.7), 1.2, shine(48));
    p.line(r.left_bottom() - vec2(0.0, 0.7), r.right_bottom() - vec2(0.0, 0.7), 1.2, shade(170));
    let ys = if r.height() > 120.0 { vec![r.min.y + 26.0, r.max.y - 26.0] } else { vec![r.center().y] };
    for (i, y) in ys.into_iter().enumerate() {
        for (k, x) in [r.min.x + 17.0, r.max.x - 17.0].into_iter().enumerate() {
            p.fill(Rect::from_center_size(pos2(x, y), vec2(20.0, 11.0)), 5.5, Color32::from_gray(0x04));
            p.screw(pos2(x, y), 0.5 + 1.1 * (i + 2 * k) as f32 + seed as f32);
        }
    }
}

/// An outline with its heading set into the top edge.
fn outline(p: &Pen, r: Rect, t: &str) {
    p.edge(r, 5.0, 1.3, p.ink());
    if t.is_empty() { return }
    let w = p.p.layout_no_wrap(t.into(), FontId::new(10.5 * p.s, moulded::lettering()), p.ink()).size().x / p.s;
    let c = pos2(r.center().x, r.min.y);
    p.fill(Rect::from_center_size(c, vec2(w + 10.0, 4.0)), 0.0, mix(p.style.top, p.style.bottom, 0.4));
    p.bold(c, Align2::CENTER_CENTER, t, 10.5, p.ink());
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let readings = sh.readings();
    p.fill(Rect::from_min_size(Pos2::ZERO, l.size), 0.0, Color32::from_gray(0x04));
    let value = |label: &str| l.controls.iter().find(|c| c.label == label).map_or(0.0, |c| ps[c.index].plain());
    let linked = value("LINK") > 0.5;
    let foot = 2.0 * (UNIT + GAP);
    for (i, side) in ["LEFT", "RIGHT"].into_iter().enumerate() {
        let top = i as f32 * (UNIT + GAP);
        let to = vec2(0.0, top);
        steel(p, Rect::from_min_size(pos2(0.0, top), vec2(w, UNIT)), 5 + i as u32);
        outline(p, Rect::from_min_max(pos2(48.0, 18.0), pos2(260.0, 102.0)).translate(to), "");
        outline(p, Rect::from_min_max(pos2(472.0, 18.0), pos2(766.0, 102.0)).translate(to), "");
        outline(p, Rect::from_min_max(pos2(48.0, 114.0), pos2(272.0, 168.0)).translate(to), "ADD'L DELAY  ms");
        outline(p, Rect::from_min_max(pos2(296.0, 114.0), pos2(766.0, 168.0)).translate(to), "PITCH SELECT  semitones");
        light(p, pos2(LIMIT, 62.0) + to, readings[i] > 0.5);
        p.bold(pos2(LIMIT, 46.0) + to, Align2::CENTER_CENTER, "LIMIT", 8.5, ink);

        let glass = WINDOW.translate(to);
        p.fill(glass.expand(3.0), 3.0, Color32::BLACK);
        p.edge(glass.expand(3.0), 3.0, 0.9, shine(40));
        p.grad(glass, &[(0.0, Color32::from_rgb(0x2c, 0x05, 0x05)), (1.0, Color32::from_rgb(0x1a, 0x02, 0x03))]);
        let ratio = if readings[2 + i] > 0.0 { readings[2 + i] } else { 1.0 };
        let hundredths = (ratio * 100.0).round() as u32;
        let c = glass.center();
        for (k, n) in [hundredths / 100 % 10, hundredths / 10 % 10, hundredths % 10].into_iter().enumerate() { digit(p, c + vec2(32.0 * (k as f32 - 1.0), 0.0), Some(n)) }
        p.p.circle_filled(p.at(c + vec2(-17.5, 15.0)), 1.9 * p.s, RED);
        p.grad(Rect::from_min_max(glass.min, pos2(glass.max.x, c.y)), &[(0.0, shine(26)), (1.0, shine(4))]);
        p.bold(glass.center_bottom() + vec2(0.0, 13.0), Align2::CENTER_CENTER, "PITCH RATIO", 9.5, ink);

        p.print(pos2(840.0, 50.0) + to, side, 19.0, ink);
        p.bold(pos2(840.0, 76.0) + to, Align2::CENTER_CENTER, if i == 1 && linked { "LINKED: AS THE LEFT" } else { "" }, 9.5, AMBER);
    }
    steel(p, Rect::from_min_max(pos2(0.0, foot), pos2(w, h)), 9);
    p.print(pos2(150.0, foot + 40.0), def.name, 17.0, ink);
    p.bold(pos2(150.0, foot + 63.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 9.5, ink);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Set(names) => for (i, name) in names.iter().enumerate() {
                let at = pos2(c.rect.min.x + DELAYS * (i as f32 + 0.5), m.y);
                button(p, at, banded::lit(q.value(), i, names.len()), hot);
                p.bold(at, Align2::CENTER_CENTER, name, 11.0, Color32::from_gray(0x18));
            },
            Kind::Choice(names) => for (i, (name, step)) in names.iter().enumerate() {
                let at = pos2(c.rect.min.x + PITCHES * (i as f32 + 0.5), m.y);
                button(p, at, q.plain().round() == *step as f32, hot);
                p.bold(at, Align2::CENTER_CENTER, name, if name.len() > 4 { 8.0 } else { 11.0 }, Color32::from_gray(0x18));
            },
            Kind::Button => {
                button(p, m, q.value() > 0.5, hot);
                p.bold(m + vec2(0.0, 20.0), Align2::CENTER_CENTER, c.label, 10.0, ink);
            }
            _ => {
                for i in 0..=10 {
                    let a = (120.0 + 30.0 * i as f32).to_radians();
                    let d = vec2(a.cos(), a.sin());
                    p.line(m + d * (KNOB + 1.5), m + d * (KNOB + if i % 5 == 0 { 6.0 } else { 4.0 }), 1.1, ink);
                }
                bench::knob(p, m, KNOB, q.value(), hot);
                let a = (120.0 + 300.0 * q.value()).to_radians();
                p.line(m + vec2(a.cos(), a.sin()) * 6.0, m + vec2(a.cos(), a.sin()) * (KNOB - 1.5), 2.2, ink);
                p.bold(m - vec2(0.0, KNOB + 13.0), Align2::CENTER_CENTER, c.label, 9.0, ink);
                p.bold(m + vec2(0.0, KNOB + 10.0), Align2::CENTER_CENTER, &q.text(q.value()), 10.5, ink);
            }
        }
    }
    // a linked side does as the other, whatever its own controls say
    if linked { p.fill(Rect::from_min_max(pos2(40.0, UNIT + GAP + 4.0), pos2(772.0, foot - GAP - 4.0)), 4.0, shade(120)) }
}
