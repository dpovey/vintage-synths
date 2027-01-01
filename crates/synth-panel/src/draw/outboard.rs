//! The look of an effect on its own: the banded look's steel, title bars, buttons and knobs, larger, on a small panel.
use super::*;

const END: f32 = 16.0;
/// A section's title bar and the thin bar at its foot.
const BAR: f32 = 24.0;
const FOOT: f32 = 6.0;
/// The buttons and knobs are the banded look's, this much larger.
const LARGER: f32 = 1.8;
const BUTTON: f32 = 34.0;
const PITCH: f32 = 52.0;

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(END, 0.0), pos2(w - END, h)),
        // nothing to play, choose or open: a rectangle that holds no point
        keys: Rect::NOTHING, range: (1, 0), black_h: 0.0, wheels: Vec::new(), bender: None, pads: Vec::new(),
        display: Rect::NOTHING, effects: Rect::NOTHING, list: Rect::NOTHING,
    }
}

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Set(names) | Kind::Latch(names) => vec2(PITCH * names.len() as f32, BUTTON + 6.0),
        _ => Vec2::splat(56.0),
    }
}
fn button_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + PITCH * (i as f32 - (n as f32 - 1.0) / 2.0)
}
pub(crate) fn pointed(c: &Placed, now: f32, at: Pos2) -> Option<f32> {
    match c.kind {
        Kind::Set(names) => Some(banded::pushed(now, button_at(c, at, names.len()), names.len())),
        Kind::Latch(names) => Some(banded::pushed(0.0, button_at(c, at, names.len()), names.len())),
        _ => None,
    }
}
fn button_at(c: &Placed, at: Pos2, n: usize) -> usize {
    ((at.x - c.rect.min.x) / PITCH).clamp(0.0, n as f32 - 1.0) as usize
}
/// What a press with Shift makes of a `Kind::Latch`: this button as well, or no longer.
pub(crate) fn beside(c: &Placed, now: f32, at: Pos2) -> Option<f32> {
    let Kind::Latch(names) = c.kind else { return None };
    Some(banded::pushed(now, button_at(c, at, names.len()), names.len()))
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let steel = Rect::from_min_max(pos2(END, 0.0), pos2(w - END, h));
    p.grad(steel, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(23);
    let mut m = Mesh::default();
    for _ in 0..(steel.area() / 260.0) as usize {
        let at = steel.min + vec2(rnd() * steel.width(), rnd() * steel.height());
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.8, 0.8) * (0.7 + rnd()))), if rnd() > 0.5 { shine(2) } else { shade(36) });
    }
    p.p.add(Shape::mesh(m));
    p.line(pos2(END, 1.0), pos2(w - END, 1.0), 1.2, shine(56));

    for (r, title, col) in &l.sections {
        p.fill(Rect::from_min_size(r.min, vec2(r.width(), BAR)), 0.0, *col);
        p.fill(Rect::from_min_max(pos2(r.min.x, r.max.y - FOOT), r.max), 0.0, *col);
        let pale = col.r() as u32 + col.g() as u32 + col.b() as u32 > 420;
        p.bold(pos2(r.center().x, r.min.y + BAR / 2.0 + 0.5), Align2::CENTER_CENTER, title, 13.0, if pale { Color32::from_gray(0x18) } else { ink });
    }
    let big = Pen { p: p.p.clone(), s: p.s * LARGER, style: p.style };
    let to = |q: Pos2| (q.to_vec2() / LARGER).to_pos2();
    for c in &l.controls {
        let _own = p.own(c);
        let (q, hot) = (&ps[c.index], v.hover == Some(Hit::Control(c.index)));
        let y = c.rect.center().y;
        if let Kind::Set(names) | Kind::Latch(names) = c.kind {
            for (i, name) in names.iter().enumerate() {
                let m = pos2(button_x(c, i, names.len()), y);
                let on = banded::lit(q.value(), i, names.len());
                banded::button(&big, Rect::from_center_size(to(m), Vec2::splat(BUTTON / LARGER)), SHADES[i.min(2)], on && i > 0, false, hot);
                if i > 0 { banded::light(&big, to(m - vec2(0.0, 32.0)), on, banded::RED) }
                p.bold(m - vec2(0.0, 50.0), Align2::CENTER_CENTER, name, 11.0, ink);
            }
        } else {
            banded::knob(&big, to(pos2(c.x, y)), false, q.value(), None, hot);
            p.bold(pos2(c.x, y + 50.0), Align2::CENTER_CENTER, &q.text(q.value()), 11.0, ink);
        }
    }
    p.bold(pos2(END + 14.0, 24.0), Align2::LEFT_CENTER, &def.name.to_uppercase(), 21.0, ink);
    p.bold(pos2(w - END - 14.0, 25.0), Align2::RIGHT_CENTER, &def.tagline.to_uppercase(), 9.0, ink);
    banded::end(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(END, h)), false);
    banded::end(p, Rect::from_min_max(pos2(w - END, 0.0), pos2(w, h)), true);
}

#[cfg(test)]
#[test]
fn a_latched_button_lets_the_others_out() {
    let n = 5;
    let c = Placed { index: 0, label: "", kind: Kind::Latch(&["OFF", "1", "2", "3", "4"]), x: 200.0, rect: Rect::from_center_size(pos2(200.0, 50.0), vec2(PITCH * 5.0, 40.0)), accent: Color32::WHITE, grouped: false, skin: Skin::Plain };
    let at = |i: usize| pos2(button_x(&c, i, n), 50.0);
    let bits = |x: Option<f32>| (x.unwrap() * 15.0).round() as u32;
    let two = 2.0 / 15.0;
    assert_eq!([0, 1, 2, 3, 4].map(|i| bits(pointed(&c, two, at(i)))), [0, 1, 2, 4, 8]);
    assert_eq!([0, 1, 2, 3, 4].map(|i| bits(beside(&c, two, at(i)))), [0, 3, 0, 6, 10]);
}
