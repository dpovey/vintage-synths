//! The look of a wide pedal of the 1970s, seen from above: a black steel box with a white frame printed round its edge, a foot switch between two fields of
//! colour, and at its right a white column with two knobs and a slide switch between them. Below the box is a row of small knobs: what the original has inside, or
//! not at all. The first section is the box, and its accent the first field's colour; the second is the row. It shares its floor, cables and switch with the wah.
use super::{*, wedge::{SWITCH, cable, switch}};

const KNOB: f32 = 27.0;
const SMALL: f32 = 17.0;
/// How wide the white column is, and how far the frame lies inside the box.
const COLUMN: f32 = 158.0;
const FRAME: f32 = 20.0;
const SLOT: Vec2 = vec2(46.0, 18.0);
const WHITE: Color32 = Color32::from_rgb(0xf0, 0xee, 0xe6);
const BLACK: Color32 = Color32::from_rgb(0x15, 0x15, 0x17);
const OTHER: Color32 = Color32::from_rgb(0x2f, 0x8f, 0x83);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Button => Vec2::splat(2.0 * SWITCH + 6.0),
        Kind::Slide(_) => vec2(SLOT.x + 60.0, SLOT.y + 10.0),
        Kind::Knob => Vec2::splat(2.0 * KNOB + 8.0),
        _ => Vec2::splat(2.0 * SMALL + 10.0),
    }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    matches!(c.kind, Kind::Slide(_)).then_some(if at.x < c.rect.center().x { 0.0 } else { 1.0 })
}

/// Bars that show what each side does: on the left they swell and fall, on the right each stands where chance puts it.
fn fields(p: &Pen, left: Rect, right: Rect, first: Color32) {
    const CHANCE: [f32; 7] = [0.55, 0.18, 0.92, 0.40, 0.72, 0.12, 0.62];
    for (r, colour, by_chance) in [(left, first, false), (right, OTHER, true)] {
        p.fill(r, 0.0, mix(colour, Color32::BLACK, 0.45));
        let wide = r.width() / CHANCE.len() as f32;
        for (i, chance) in CHANCE.into_iter().enumerate() {
            let t = i as f32 / (CHANCE.len() - 1) as f32;
            let tall = if by_chance { chance } else { 0.10 + 0.82 * (t / 0.3).min(1.0) * (1.0 - ((t - 0.3).max(0.0) / 0.72).powf(0.7)) };
            let top = r.max.y - r.height() * tall;
            p.fill(Rect::from_min_max(pos2(r.min.x + i as f32 * wide + 1.5, top), pos2(r.min.x + (i + 1) as f32 * wide - 1.5, r.max.y)), 0.0, colour);
        }
    }
}

fn knob(p: &Pen, m: Pos2, size: f32, v: f32, marks: usize, hot: bool, print: Color32) {
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    let dir = |v: f32| { let a = (135.0 + 270.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=marks { let d = dir(i as f32 / marks as f32); p.line(m + d * (size + 3.0), m + d * (size + 7.0), 1.2, print) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * size)), size, 4.0, 9.0, 170);
    p.disc(m, size, g(0x46), g(0x0c));
    for i in 0..30 { let a = i as f32 * std::f32::consts::TAU / 30.0; let d = vec2(a.cos(), a.sin()); p.line(m + d * (size - 4.0), m + d * (size - 0.8), 1.0, shade(140)) }
    p.disc(m, size - 5.0, g(0xd8), g(0x9a));
    // a pointer as wide as a finger
    let (d, side) = (dir(v), dir(v).rot90());
    let tip = [m + d * (size - 6.0), m - d * (0.35 * size) + side * (0.26 * size), m - d * (0.35 * size) - side * (0.26 * size)];
    p.p.add(Shape::convex_polygon(tip.map(|q| p.at(q)).to_vec(), BLACK, Stroke::NONE));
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
    p.fill(r, 5.0, Color32::from_gray(0x08));
    p.grad(r.shrink(1.5), &[(0.0, Color32::from_gray(0x2c)), (0.05, Color32::from_gray(0x1c)), (1.0, Color32::from_gray(0x12))]);
    // paint that dried rough
    let mut rnd = synth_noise(71);
    let mut m = Mesh::default();
    for _ in 0..(r.area() * 0.02) as usize {
        let at = r.shrink(4.0).min + vec2(rnd() * (r.width() - 9.0), rnd() * (r.height() - 9.0));
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0, 1.0))), if rnd() > 0.5 { shine((rnd() * 16.0) as u8) } else { shade((rnd() * 70.0) as u8) });
    }
    p.p.add(Shape::mesh(m));
    p.edge(r.shrink(FRAME), 0.0, 7.0, WHITE);
    let inside = r.shrink(FRAME + 14.0);
    let column = Rect::from_min_max(pos2(inside.max.x - COLUMN, inside.min.y), inside.max);
    p.fill(column, 0.0, WHITE);
    let art = Rect::from_min_max(inside.min, pos2(column.min.x - 14.0, inside.max.y));
    p.bold(pos2(art.min.x + 2.0, art.min.y + 22.0), Align2::LEFT_CENTER, def.name, 34.0, WHITE);
    p.thin(pos2(art.min.x + 4.0, art.max.y - 14.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 16.0, true);
    let (top, foot) = (art.min.y + 54.0, art.max.y - 36.0);
    let wide = 0.5 * art.width() - SWITCH - 12.0;
    fields(p, Rect::from_min_max(pos2(art.min.x, top), pos2(art.min.x + wide, foot)), Rect::from_min_max(pos2(art.max.x - wide, top), pos2(art.max.x, foot)), front.accent);

    for (s, row) in places {
        p.line(pos2(s.min.x, s.min.y), pos2(s.max.x, s.min.y), 1.0, shine(40));
        p.thin(pos2(s.min.x, s.min.y + 14.0), Align2::LEFT_CENTER, row.title, 11.0, true);
    }
    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        let on_white = column.contains(m);
        let print = if on_white { BLACK } else { p.ink() };
        let word = |at: Pos2, t: &str, size: f32| if on_white { p.bold(at, Align2::CENTER_CENTER, t, size, BLACK); } else { p.thin(at, Align2::CENTER_CENTER, t, size, true); };
        match c.kind {
            Kind::Button => {
                switch(p, m, q.value() > 0.5, hot);
                word(m + vec2(0.0, SWITCH + 14.0), c.label, 12.0);
            }
            Kind::Slide(names) => {
                let slot = Rect::from_center_size(m, SLOT);
                for (i, colour) in [front.accent, OTHER].into_iter().enumerate() {
                    let x = m.x + 41.0 * (2.0 * i as f32 - 1.0);
                    p.fill(Rect::from_center_size(pos2(x, m.y), vec2(34.0, 34.0)), 0.0, colour);
                    word(pos2(x, m.y + 27.0), names[i].0, 11.0);
                }
                p.fill(slot, 2.0, Color32::from_gray(0x08));
                let cap = Rect::from_center_size(pos2(m.x + (q.value().round() - 0.5) * 22.0, m.y), vec2(22.0, SLOT.y - 3.0));
                p.fill(cap, 1.5, Color32::from_gray(if hot { 0x60 } else { 0x48 }));
                for i in -2..=2 { let x = cap.center().x + 3.6 * i as f32; p.line(pos2(x, cap.min.y + 2.0), pos2(x, cap.max.y - 2.0), 1.2, shade(170)) }
            }
            _ => {
                let size = if matches!(c.kind, Kind::Knob) { KNOB } else { SMALL };
                knob(p, m, size, q.value(), if let Kind::Rotary(names) = c.kind { names.len() - 1 } else { 10 }, hot, print);
                word(m + vec2(0.0, size + 17.0), c.label, 12.0);
                word(m + vec2(0.0, size + 32.0), &q.text(q.value()), 11.0);
            }
        }
    }
}
