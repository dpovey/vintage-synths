//! The look of an organ's loudspeaker cabinet: walnut with a row of slots along its top and its foot, where the sound comes out. In its window one looks down into it from above: the
//! horn and the drum below it point where the sound has them, and the two microphones stand as far off and as far apart as the knobs say. The first two readings are where the horn
//! and the drum point, in turns.
use super::*;

const WINDOW: Rect = Rect { min: pos2(40.0, 62.0), max: pos2(292.0, 314.0) };
const PLATE: Rect = Rect { min: pos2(312.0, 62.0), max: pos2(700.0, 314.0) };
/// The metres that a microphone is from the axis at either end of its knob, and the points they are drawn at.
const NEAR_FAR: [f32; 2] = [0.3, 3.0];
const DRAWN: [f32; 2] = [72.0, 112.0];
/// By kind: the one for the drive, and the others.
const MAIN: f32 = 32.0;
const SMALL: f32 = 20.0;
const LEVER: Vec2 = vec2(132.0, 74.0);

fn radius(k: Kind) -> f32 {
    if matches!(k, Kind::Silver(_)) { MAIN } else { SMALL }
}
pub fn reach(k: Kind) -> Vec2 {
    if matches!(k, Kind::Switch(_)) { LEVER } else { Vec2::splat(2.0 * radius(k) + 10.0) }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Switch(names) = c.kind else { return None };
    let n = names.len() as f32;
    Some(((at.x - c.rect.min.x) / c.rect.width() * n).floor().clamp(0.0, n - 1.0) / (n - 1.0))
}

fn brass(k: f32) -> Color32 {
    mix(Color32::from_rgb(0x3a, 0x28, 0x10), Color32::from_rgb(0xe2, 0xbd, 0x74), k)
}
/// Slots cut into the wood.
fn slots(p: &Pen, r: Rect, n: usize) {
    let each = r.width() / n as f32;
    for i in 0..n {
        let s = Rect::from_min_size(pos2(r.min.x + each * i as f32 + 5.0, r.min.y), vec2(each - 10.0, r.height()));
        p.fill(s.expand(1.2).translate(vec2(0.0, 1.0)), 4.0, shine(34));
        p.fill(s, 4.0, Color32::from_gray(0x08));
        p.grad(s.shrink2(vec2(2.0, 1.0)), &[(0.0, Color32::BLACK), (1.0, Color32::from_rgb(0x24, 0x18, 0x10))]);
    }
}

/// From above: to the front is down, and a turn goes on clockwise. `readings`: the horn's and the drum's place.
fn window(p: &Pen, [horn, drum]: [f32; 2], distance: f32, apart: f32) {
    let g = Color32::from_gray;
    // a little up, as the microphones are in front
    let (r, c) = (WINDOW, WINDOW.center() - vec2(0.0, 18.0));
    p.edge(r.expand(2.0), 4.0, 2.0, shade(150));
    p.grad(r, &[(0.0, g(0x16)), (1.0, g(0x22))]);
    // the front is where the microphones' middle is
    let to = |turns: f32| { let (s, c) = (std::f32::consts::TAU * turns).sin_cos(); vec2(s, c) };
    // the cabinet's four walls, a little deeper than wide as one looks at it
    let walls = Rect::from_center_size(c, vec2(128.0, 92.0));
    p.fill(walls.expand(5.0), 2.0, Color32::from_rgb(0x6a, 0x42, 0x27));
    p.fill(walls, 1.0, g(0x0d));
    // the drum, and the side that its scoop opens to
    p.disc(c, 42.0, g(0x4a), g(0x34));
    let scoop = |way: f32, r: f32| c + to(drum + way) * r;
    let mouth: Vec<Pos2> = std::iter::once(c).chain((0..=10).map(|i| scoop(0.13 * (i as f32 / 5.0 - 1.0), 42.0))).map(|q| p.at(q)).collect();
    p.p.add(Shape::convex_polygon(mouth, g(0x12), Stroke::new(1.0 * p.s, g(0x70))));
    // the horn: only one of its two bells sounds, and the other keeps the balance
    for (way, sounds) in [(0.5, false), (0.0, true)] {
        let d = to(horn + way);
        let side = vec2(d.y, -d.x);
        let bell: Vec<Pos2> = [(6.0, 3.0), (18.0, 4.0), (29.0, 7.0), (36.0, 13.0), (36.0, -13.0), (29.0, -7.0), (18.0, -4.0), (6.0, -3.0)].map(|(far, wide)| p.at(c + d * far + side * wide)).to_vec();
        let paint = if sounds { brass(0.9) } else { brass(0.28) };
        // it isn't convex, so in two halves
        for half in [[0, 1, 6, 7], [1, 2, 5, 6], [2, 3, 4, 5]] { p.p.add(Shape::convex_polygon(half.map(|i| bell[i]).to_vec(), paint, Stroke::NONE)); }
        p.line(c + d * 36.0 + side * 13.0, c + d * 36.0 - side * 13.0, 2.4, if sounds { Color32::WHITE } else { g(0x70) });
    }
    p.disc(c, 7.0, g(0xb0), g(0x48));
    let print = g(0xc8);
    let metres = NEAR_FAR[0] * (NEAR_FAR[1] / NEAR_FAR[0]).powf(distance);
    let far = DRAWN[0] + (DRAWN[1] - DRAWN[0]) * distance;
    for (way, name) in [(-0.5, "L"), (0.5, "R")] {
        let d = to(way * 0.5 * apart);
        let side = vec2(d.y, -d.x);
        let at = c + d * far;
        p.line(at + d * 2.0, at + d * 12.0, 5.0, g(0x8c));
        p.p.circle_filled(p.at(at), 5.0 * p.s, g(0xe0));
        p.bold(at + side * if name == "L" { -12.0 } else { 12.0 }, Align2::CENTER_CENTER, name, 10.0, print);
    }
    p.bold(r.left_top() + vec2(9.0, 12.0), Align2::LEFT_CENTER, "FROM ABOVE", 8.0, g(0x8c));
    p.bold(r.right_top() + vec2(-9.0, 12.0), Align2::RIGHT_CENTER, &format!("{metres:.2} m"), 9.0, print);
}

fn knob(p: &Pen, m: Pos2, r: f32, v: f32, hot: bool) {
    let dir = |v: f32| { let a = (135.0 + 270.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 { let d = dir(i as f32 / 10.0); p.line(m + d * (r + 3.5), m + d * (r + if i % 5 == 0 { 8.5 } else { 6.5 }), 1.2, p.ink()) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 4.0, 8.0, 200);
    let more = if hot { 0.14 } else { 0.0 };
    let dark = |x: u8| mix(Color32::from_rgb(x, x * 3 / 4, x / 2), Color32::WHITE, more);
    p.disc(m, r, dark(0x52), dark(0x1c));
    p.disc(m, 0.66 * r, brass(0.95), brass(0.5));
    let d = dir(v);
    p.line(m + d * (0.3 * r), m + d * (r - 2.0), 0.05 * r + 1.4, Color32::from_gray(0xf6));
}
/// Half a moon, with a lever that points to one of the names round it.
fn lever(p: &Pen, c: &Placed, names: &[&str], on: usize, hot: bool) {
    let foot = pos2(c.rect.center().x, c.rect.max.y - 12.0);
    let way = |i: usize| { let a = (180.0 + 180.0 * (i as f32 + 0.5) / names.len() as f32).to_radians(); vec2(a.cos(), a.sin()) };
    let moon: Vec<Pos2> = (0..=24).map(|i| { let a = (180.0 + 7.5 * i as f32).to_radians(); p.at(foot + vec2(a.cos(), a.sin()) * 27.0) }).collect();
    p.p.add(Shape::convex_polygon(moon, Color32::from_gray(0x10), Stroke::new(1.4 * p.s, brass(0.7))));
    for (i, name) in names.iter().enumerate() {
        let at = foot + way(i) * vec2(50.0, 45.0);
        p.bold(at, Align2::CENTER_CENTER, name, 11.0, if i == on { Color32::WHITE } else { p.ink().gamma_multiply(0.6) });
    }
    let d = way(on);
    p.line(foot, foot + d * 30.0, 7.0, mix(brass(0.95), Color32::WHITE, if hot { 0.3 } else { 0.0 }));
    p.disc(foot, 8.0, brass(1.0), brass(0.35));
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    upright::walnut(p, Rect::from_min_max(Pos2::ZERO, pos2(w, h)), 0.0);
    p.line(pos2(0.0, 1.0), pos2(w, 1.0), 1.4, shine(60));
    p.line(pos2(0.0, h - 1.0), pos2(w, h - 1.0), 1.4, shade(150));
    slots(p, Rect::from_min_max(pos2(40.0, 20.0), pos2(w - 40.0, 42.0)), 6);
    slots(p, Rect::from_min_max(pos2(40.0, h - 42.0), pos2(w - 40.0, h - 20.0)), 6);

    p.shadow(PLATE, 4.0, 3.0, 8.0, 170);
    p.fill(PLATE, 4.0, brass(0.55));
    let plate = PLATE.shrink(1.5);
    p.grad(plate, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.bold(plate.left_top() + vec2(16.0, 24.0), Align2::LEFT_CENTER, def.name, 21.0, p.ink());
    p.bold(plate.right_top() + vec2(-16.0, 25.0), Align2::RIGHT_CENTER, &def.tagline.to_uppercase(), 9.5, p.ink());

    let value = |label: &str| l.controls.iter().find(|c| c.label == label).map_or(0.5, |c| ps[c.index].value());
    let [horn, drum, ..] = sh.readings();
    window(p, [horn, drum], value("DISTANCE"), value("WIDTH"));
    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        if let Kind::Switch(names) = c.kind {
            lever(p, c, names, (q.value() * (names.len() as f32 - 1.0)).round() as usize, hot);
            p.bold(pos2(m.x, c.rect.max.y + 8.0), Align2::CENTER_CENTER, c.label, 11.0, p.ink());
            continue;
        }
        let r = radius(c.kind);
        knob(p, m, r, q.value(), hot);
        p.bold(m + vec2(0.0, r + 15.0), Align2::CENTER_CENTER, c.label, 10.5, p.ink());
        p.bold(m + vec2(0.0, r + 28.0), Align2::CENTER_CENTER, &q.text(q.value()), 10.5, p.ink().gamma_multiply(0.8));
    }
}
