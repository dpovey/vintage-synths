//! The look of a desk-top phaser of the middle 1970s: a flat box of bare metal with its name along the top and a field of blue below, which silver lines part into one frame for each section.
//! Black knobs with silver caps, rocker switches in faded colours, and black panels behind what joins the sections. Below it on the floor is the foot controller.
//! The first section is the box, and its accent the field; the last is the foot controller; those between are frames, each with its title.
use super::{*, wedge::switch};

const KNOB: f32 = 25.0;
const ROCKER: Vec2 = vec2(22.0, 46.0);
const PRINT: Color32 = Color32::from_rgb(0xe6, 0xe9, 0xee);
const INK: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1d);
const FRAME: Color32 = Color32::from_rgb(0xbd, 0xc6, 0xd6);
const ROCKERS: [Color32; 3] = [Color32::from_rgb(0x74, 0xa9, 0xb0), Color32::from_rgb(0xa9, 0x9a, 0x62), Color32::from_rgb(0x74, 0x9a, 0x78)];
const RED: Color32 = Color32::from_rgb(0xc4, 0x2c, 0x2a);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Button => Vec2::splat(2.0 * super::wedge::SWITCH + 6.0),
        Kind::Switch(_) => ROCKER + vec2(12.0, 8.0),
        _ => Vec2::splat(2.0 * KNOB + 8.0),
    }
}
/// A rocker goes to the end that is clicked.
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    matches!(c.kind, Kind::Switch(_)).then_some(if at.y < c.rect.center().y { 0.0 } else { 1.0 })
}

fn metal(p: &Pen, r: Rect, seed: u32) {
    p.fill(r, 5.0, Color32::from_gray(0x58));
    p.grad(r.shrink(1.2), &[(0.0, Color32::from_gray(0xd2)), (1.0, Color32::from_gray(0xb8))]);
    let mut rnd = synth_noise(seed);
    let mut m = Mesh::default();
    for _ in 0..(r.area() * 0.01) as usize {
        let long = 14.0 + 70.0 * rnd();
        let at = r.shrink(3.0).min + vec2(rnd() * (r.width() - 7.0 - long), rnd() * (r.height() - 7.0));
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(long, 0.7))), if rnd() > 0.5 { shine((rnd() * 30.0) as u8) } else { shade((rnd() * 22.0) as u8) });
    }
    p.p.add(Shape::mesh(m));
}
fn way(v: f32, from: f32, over: f32) -> Vec2 {
    let a = (from + over * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn knob(p: &Pen, m: Pos2, d: Vec2, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 4.0, 9.0, 150);
    p.disc(m, KNOB, g(0x36), g(0x08));
    for i in 0..30 { let d = way(i as f32 / 30.0, 0.0, 360.0); p.line(m + d * (KNOB - 5.0), m + d * (KNOB - 0.8), 1.1, shine(24)) }
    p.disc(m, KNOB - 9.0, Color32::from_gray(0xe4), Color32::from_gray(0x94));
    p.line(m + d * (KNOB - 9.0), m + d * (KNOB - 1.0), 2.8, PRINT);
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let places: Vec<_> = def.rows.iter().flatten().filter_map(|s| Some((s.place?, s))).collect();
    let [(r, front), frames @ .., (foot, row)] = &places[..] else { return };
    p.shadow(*r, 6.0, 8.0, 18.0, 210);
    metal(p, *r, 75);
    p.bold(pos2(r.min.x + 26.0, r.min.y + 32.0), Align2::LEFT_CENTER, def.name, 27.0, INK);
    p.bold(pos2(r.max.x - 26.0, r.min.y + 32.0), Align2::RIGHT_CENTER, &def.tagline.to_lowercase(), 13.0, INK);
    let field = Rect::from_min_max(pos2(r.min.x + 12.0, r.min.y + 60.0), r.max - vec2(12.0, 12.0));
    p.fill(field, 10.0, front.accent);
    for (s, part) in frames {
        p.edge(*s, 9.0, 2.0, FRAME);
        p.bold(pos2(s.min.x + 16.0, s.min.y + 17.0), Align2::LEFT_CENTER, part.title, 13.0, PRINT);
        for (b, name) in &part.blocks { if name.is_empty() { p.fill(*b, 9.0, INK) } else { p.edge(*b, 9.0, 2.0, INK); p.bold(pos2(b.center().x, b.max.y - 15.0), Align2::CENTER_CENTER, name, 11.0, PRINT); } }
    }
    p.shadow(*foot, 5.0, 6.0, 14.0, 190);
    metal(p, *foot, 76);
    p.bold(pos2(foot.min.x + 26.0, foot.center().y), Align2::LEFT_CENTER, row.title, 13.0, INK);

    let mut colours = ROCKERS.into_iter().cycle();
    let on_metal = |m: Pos2| foot.contains(m);
    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        let ink = if on_metal(m) { INK } else { PRINT };
        match c.kind {
            Kind::Button => {
                let on = q.value() > 0.5;
                switch(p, m, on, hot);
                p.bold(m + vec2(0.0, 47.0), Align2::CENTER_CENTER, c.label, 12.0, ink);
            }
            Kind::Switch(names) => {
                // the red one is the one that the eye has to find
                let colour = if c.label == "SWEEP SYNC" { RED } else { colours.next().unwrap_or(RED) };
                let side = Rect::from_center_size(m, ROCKER);
                p.fill(side.expand(2.5), 2.0, Color32::BLACK);
                let low = q.value() > 0.5;
                for (is_low, y) in [(false, side.min.y), (true, m.y)] {
                    let half = Rect::from_min_size(pos2(side.min.x, y), vec2(ROCKER.x, 0.5 * ROCKER.y));
                    // the chosen half is the bright one
                    let (a, b) = if is_low == low { (0.0, 0.14) } else { (0.50, 0.38) };
                    p.grad(half, &[(0.0, mix(colour, Color32::BLACK, a)), (1.0, mix(colour, Color32::BLACK, b))]);
                }
                if hot { p.fill(side, 0.0, shine(24)) }
                for (i, name) in names.iter().enumerate().take(2) {
                    let (y, bright) = (m.y + (i as f32 * 2.0 - 1.0) * (0.5 * ROCKER.y + 11.0), (i == 1) == low);
                    p.bold(pos2(m.x, y), Align2::CENTER_CENTER, name, 10.0, if bright { ink } else { mix(ink, front.accent, 0.45) });
                }
                let below = frames.iter().any(|(s, _)| s.contains(m) && s.height() > 150.0);
                if below { p.bold(m + vec2(0.0, 0.5 * ROCKER.y + 27.0), Align2::CENTER_CENTER, c.label, 11.0, ink); } else { p.bold(m + vec2(22.0, 0.0), Align2::LEFT_CENTER, c.label, 11.0, ink); }
            }
            Kind::Rotary(names) => {
                // its places are close together at the top, as in the original
                let (from, over) = (-150.0, 120.0);
                knob(p, m, way(q.value(), from, over), hot);
                for (i, name) in names.iter().enumerate() {
                    let d = way(i as f32 / (names.len() - 1) as f32, from, over);
                    p.line(m + d * (KNOB + 3.0), m + d * (KNOB + 7.0), 1.3, PRINT);
                    let side = if d.x < -0.3 { Align2::RIGHT_CENTER } else if d.x > 0.3 { Align2::LEFT_CENTER } else { Align2::CENTER_CENTER };
                    p.bold(m + d * (KNOB + if side == Align2::CENTER_CENTER { 15.0 } else { 10.0 }), side, name, 10.0, PRINT);
                }
                if !c.label.is_empty() { p.bold(m + vec2(0.0, KNOB + 15.0), Align2::CENTER_CENTER, c.label, 11.0, PRINT); }
            }
            _ => {
                for i in 0..=10 { let d = way(i as f32 / 10.0, 135.0, 270.0); p.line(m + d * (KNOB + 3.0), m + d * (KNOB + 7.0), 1.3, ink) }
                knob(p, m, way(q.value(), 135.0, 270.0), hot);
                p.bold(m + vec2(KNOB + 17.0, -8.0), Align2::LEFT_CENTER, c.label, 13.0, ink);
                p.bold(m + vec2(KNOB + 17.0, 9.0), Align2::LEFT_CENTER, &q.text(q.value()), 10.0, ink);
            }
        }
    }
}
