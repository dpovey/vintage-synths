//! The look of an upright pedal of the early 1970s, seen from above: a box of brushed aluminium in two steps. On the upper one lies a plate, blue at its left
//! with three black knobs one below the other, black at its right with rocker switches; on the lower one are the name and a foot switch. Below the box is a row
//! of small knobs: what the original has inside, or not at all. The first section is the box, and its accent the plate's blue; the second is the row. It shares
//! its floor, cables and switch with the wah.
use super::{*, wedge::{SWITCH, cable, switch}};

const KNOB: f32 = 27.0;
const SMALL: f32 = 17.0;
/// How far down the box the upper step goes, and how much of the plate is blue.
const STEP: f32 = 0.62;
const BLUE: f32 = 0.56;
const ROCKER: Vec2 = vec2(58.0, 24.0);
const PRINT: Color32 = Color32::from_rgb(0xec, 0xec, 0xe8);
const INK: Color32 = Color32::from_rgb(0x18, 0x18, 0x1a);
const ROCKERS: [Color32; 2] = [Color32::from_rgb(0x6f, 0x9b, 0xa6), Color32::from_rgb(0xb4, 0xab, 0x92)];
const CURVES: [Color32; 3] = [Color32::from_rgb(0xe9, 0x4f, 0x7a), Color32::from_rgb(0xf2, 0xc2, 0x3c), Color32::from_rgb(0x4c, 0xc3, 0xd9)];

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Button => Vec2::splat(2.0 * SWITCH + 6.0),
        Kind::Slide(_) => ROCKER + vec2(8.0, 10.0),
        Kind::Knob | Kind::Rotary(_) => Vec2::splat(2.0 * KNOB + 8.0),
        _ => Vec2::splat(2.0 * SMALL + 10.0),
    }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    matches!(c.kind, Kind::Slide(_)).then_some(if at.x < c.rect.center().x { 0.0 } else { 1.0 })
}

/// Bare metal with the marks of the brush running across.
fn metal(p: &Pen, r: Rect, round: f32, top: u8, bottom: u8, seed: u32) {
    p.fill(r, round, Color32::from_gray(0x50));
    p.grad(r.shrink(1.2), &[(0.0, Color32::from_gray(top)), (1.0, Color32::from_gray(bottom))]);
    let mut rnd = synth_noise(seed);
    let mut m = Mesh::default();
    for _ in 0..(r.area() * 0.012) as usize {
        let long = 10.0 + 50.0 * rnd();
        let at = r.shrink(3.0).min + vec2(rnd() * (r.width() - 7.0 - long), rnd() * (r.height() - 7.0));
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(long, 0.7))), if rnd() > 0.5 { shine((rnd() * 34.0) as u8) } else { shade((rnd() * 26.0) as u8) });
    }
    p.p.add(Shape::mesh(m));
}
fn knob(p: &Pen, m: Pos2, size: f32, v: f32, marks: usize, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    let dir = |v: f32| { let a = (135.0 + 270.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=marks { let d = dir(i as f32 / marks as f32); p.line(m + d * (size + 3.0), m + d * (size + 7.0), 1.2, PRINT) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * size)), size, 4.0, 9.0, 170);
    p.disc(m, size, g(0x3a), g(0x08));
    for i in 0..36 { let a = i as f32 * std::f32::consts::TAU / 36.0; let d = vec2(a.cos(), a.sin()); p.line(m + d * (size - 4.0), m + d * (size - 0.8), 1.0, shine(22)) }
    p.disc(m, size - 5.0, g(0x34), g(0x1c));
    let d = dir(v);
    p.line(m + d * (0.25 * size), m + d * (size - 2.0), 2.6, PRINT);
}
/// Three curves of a filter, each peak further up: what the pedal does.
fn curves(p: &Pen, r: Rect) {
    for (i, colour) in CURVES.into_iter().enumerate() {
        let at = 0.25 + 0.25 * i as f32;
        let points = (0..=60).map(|k| {
            let x = k as f32 / 60.0;
            let y = 0.12 + 0.86 / (1.0 + ((x - at) / 0.055).powi(2)) + if x < at { 0.16 } else { 0.0 } * (1.0 - (-((x - at) / 0.05).powi(2)).exp());
            p.at(pos2(r.min.x + x * r.width(), r.max.y - y.min(1.0) * r.height()))
        }).collect();
        p.p.add(Shape::line(points, Stroke::new(2.2 * p.s, colour)));
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut places = def.rows.iter().flatten().filter_map(|s| Some((s.place?, s)));
    let Some((r, front)) = places.next() else { return };
    let jacks = r.min.y + 46.0;
    cable(p, jacks, r.max.x - 2.0, w + 8.0);
    cable(p, jacks, r.min.x + 2.0, -8.0);
    p.thin(pos2(0.5 * (r.max.x + w), jacks - 20.0), Align2::CENTER_CENTER, "IN", 11.0, true);
    p.thin(pos2(0.5 * r.min.x, jacks - 20.0), Align2::CENTER_CENTER, "OUT", 11.0, true);

    p.shadow(r, 5.0, 8.0, 18.0, 220);
    let step = r.min.y + STEP * r.height();
    let (upper, slope, lower) = (Rect::from_min_max(r.min, pos2(r.max.x, step)), Rect::from_min_max(pos2(r.min.x, step), pos2(r.max.x, step + 46.0)), Rect::from_min_max(pos2(r.min.x, step + 46.0), r.max));
    metal(p, upper, 4.0, 0xd6, 0xc4, 72);
    metal(p, slope, 0.0, 0xa6, 0x90, 73);
    metal(p, lower, 4.0, 0xce, 0xb2, 74);
    p.bold(slope.center(), Align2::CENTER_CENTER, def.name, 29.0, INK);
    p.bold(pos2(lower.max.x - 16.0, lower.max.y - 16.0), Align2::RIGHT_CENTER, &def.tagline.to_lowercase(), 12.0, INK);
    for at in [pos2(lower.min.x + 20.0, lower.min.y + 24.0), pos2(lower.max.x - 20.0, lower.min.y + 24.0)] {
        p.disc(at, 5.5, Color32::from_gray(0xd8), Color32::from_gray(0x80));
        for d in [vec2(3.2, 3.2), vec2(3.2, -3.2)] { p.line(at - d, at + d, 1.4, shade(170)) }
    }
    let plate = upper.shrink(14.0);
    let blue = Rect::from_min_max(plate.min, pos2(plate.min.x + BLUE * plate.width(), plate.max.y));
    p.fill(plate, 14.0, INK);
    p.fill(blue, 14.0, front.accent);
    curves(p, Rect::from_min_max(pos2(blue.max.x + 22.0, plate.min.y + 18.0), pos2(plate.max.x - 22.0, plate.min.y + 78.0)));

    for (s, row) in places {
        p.line(pos2(s.min.x, s.min.y), pos2(s.max.x, s.min.y), 1.0, shine(40));
        p.thin(pos2(s.min.x, s.min.y + 14.0), Align2::LEFT_CENTER, row.title, 11.0, true);
    }
    let mut colours = ROCKERS.into_iter().cycle();
    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Button => switch(p, m, q.value() > 0.5, hot),
            Kind::Slide(names) => {
                let colour = colours.next().unwrap_or(ROCKERS[0]);
                let side = Rect::from_center_size(m, ROCKER);
                p.fill(side.expand(3.0), 2.0, Color32::BLACK);
                // the half that is pressed lies in the shade, and the other stands up
                let right = q.value() > 0.5;
                for (is_right, x) in [(false, side.min.x), (true, m.x)] {
                    let half = Rect::from_min_size(pos2(x, side.min.y), vec2(0.5 * ROCKER.x, ROCKER.y));
                    let (a, b) = if is_right == right { (0.45, 0.30) } else { (0.0, 0.12) };
                    p.grad(half, &[(0.0, mix(colour, Color32::BLACK, a)), (1.0, mix(colour, Color32::BLACK, b))]);
                }
                if hot { p.fill(side, 0.0, shine(24)) }
                for (i, (name, _)) in names.iter().enumerate().take(2) {
                    let (x, bright) = (m.x + (i as f32 * 2.0 - 1.0) * 0.30 * ROCKER.x, (i == 1) == right);
                    p.bold(pos2(x, m.y - 24.0), Align2::CENTER_CENTER, name, 10.0, if bright { PRINT } else { mix(PRINT, INK, 0.55) });
                }
                p.bold(m + vec2(0.0, 25.0), Align2::CENTER_CENTER, c.label, 12.0, PRINT);
            }
            Kind::Rotary(names) => {
                knob(p, m, KNOB, q.value(), names.len() - 1, hot);
                for (i, name) in names.iter().enumerate() {
                    let a = (135.0 + 270.0 * i as f32 / (names.len() - 1) as f32).to_radians();
                    p.bold(m + vec2(a.cos(), a.sin()) * (KNOB + 19.0), Align2::CENTER_CENTER, name, 11.0, PRINT);
                }
                p.bold(pos2(blue.min.x + 14.0, m.y), Align2::LEFT_CENTER, c.label, 13.0, PRINT);
            }
            Kind::Knob => {
                knob(p, m, KNOB, q.value(), 10, hot);
                p.bold(pos2(blue.min.x + 14.0, m.y - 7.0), Align2::LEFT_CENTER, c.label, 13.0, PRINT);
                p.bold(pos2(blue.min.x + 14.0, m.y + 9.0), Align2::LEFT_CENTER, &q.text(q.value()), 10.0, PRINT);
            }
            _ => {
                knob(p, m, SMALL, q.value(), 10, hot);
                p.thin(m + vec2(0.0, SMALL + 17.0), Align2::CENTER_CENTER, c.label, 12.0, true);
                p.thin(m + vec2(0.0, SMALL + 32.0), Align2::CENTER_CENTER, &q.text(q.value()), 11.0, true);
            }
        }
    }
}
