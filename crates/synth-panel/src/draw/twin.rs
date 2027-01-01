//! The look of a studio limiter of 1959 for two channels: a black plate with white print, and for each channel a row with a meter in a grey case, two large knobs and a pointer, the switch for both
//! between the rows. What the original has inside, or not at all, is smaller and has a thin line round it. The readings are where the two needles are: 1 at 0 VU.
use super::*;

const LARGE: f32 = 34.0;
const SMALL: f32 = 15.0;
const SLOT: f32 = 9.0;
const TURNED: f32 = 15.0;
/// The two rows, down the middle of their knobs, and the meters in them.
const ROWS: [f32; 2] = [118.0, 300.0];
const METER: Rect = Rect { min: pos2(112.0, -52.0), max: pos2(272.0, 62.0) };
const INK: Color32 = Color32::from_rgb(0xec, 0xea, 0xe2);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::BigDial(_) => Vec2::splat(2.0 * LARGE + 8.0),
        Kind::Dial(_) => Vec2::splat(2.0 * SMALL + 12.0),
        Kind::Rotary(_) => vec2(92.0, 76.0),
        Kind::Switch(_) | Kind::Button => vec2(44.0, 60.0),
        _ => Vec2::splat(2.0 * SLOT + 14.0),
    }
}
/// A pointer's numbers lie round its upper half.
fn turn(v: f32, last: usize) -> Vec2 {
    let far = if last < 2 { 100.0 } else { 180.0 };
    let a = (-90.0 + far * (v - 0.5)).to_radians();
    vec2(a.cos(), a.sin())
}
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
fn middle(c: &Placed) -> Pos2 {
    if matches!(c.kind, Kind::Rotary(_)) { c.rect.center() + vec2(0.0, 14.0) } else { c.rect.center() }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    match c.kind {
        Kind::Button => Some(if at.y < c.rect.center().y { 1.0 } else { 0.0 }),
        Kind::Switch(_) => Some(if at.y < c.rect.center().y { 0.0 } else { 1.0 }),
        Kind::Rotary(names) => {
            let (way, last) = (at - middle(c), names.len() - 1);
            let near = |i: &usize| (way - turn(*i as f32 / last as f32, last) * way.length()).length();
            (0..=last).min_by(|a, b| near(a).total_cmp(&near(b))).map(|i| i as f32 / last as f32)
        }
        _ => None,
    }
}

/// A black knob with a white dot near its edge, and the scale that is printed round it.
fn knob(p: &Pen, m: Pos2, r: f32, v: f32, scale: &[(f32, &str)], ghost: Option<f32>, hot: bool, ink: Color32) {
    let big = r > 20.0;
    for &(at, name) in scale {
        let d = dir(at);
        // a step without a number has a small ring
        if name.is_empty() { p.p.circle_stroke(p.at(m + d * (r + 13.0)), 1.5 * p.s, Stroke::new(0.9 * p.s, ink)); } else { p.bold(m + d * (r + if big { 13.0 } else { 11.0 }), Align2::CENTER_CENTER, name, if big { 10.0 } else { 7.5 }, ink); }
    }
    if let Some(v) = ghost { p.line(m + dir(v) * (r + 1.0), m + dir(v) * (r + 8.0), 3.0, Color32::from_rgb(0xff, 0xb0, 0x40)) }
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 4.0, 10.0, 200);
    p.disc(m, r, g(0x4a), g(0x14));
    p.disc(m, r - 1.2, g(0x30), g(0x10));
    // its skirt's pointer
    let (d, side) = (dir(v), vec2(-dir(v).y, dir(v).x));
    let tip = [(r - 1.0, 0.0), (0.8 * r, 0.1 * r), (0.8 * r, -0.1 * r)].map(|(far, wide)| p.at(m + d * far + side * wide)).to_vec();
    p.p.add(Shape::convex_polygon(tip, INK, Stroke::NONE));
    p.disc(m, 0.74 * r, g(0x42), g(0x12));
    p.disc(m, 0.66 * r, g(0x2c), g(0x1c));
    p.disc(m + d * (0.52 * r), 0.075 * r + 0.8, INK, INK);
}
/// A knob shaped like an arrow's head, over its numbers.
fn pointer(p: &Pen, m: Pos2, names: &[&str], v: f32, ghost: Option<f32>, hot: bool, ink: Color32) {
    let last = names.len() - 1;
    for (i, name) in names.iter().enumerate() {
        let d = turn(i as f32 / last as f32, last);
        p.bold(m + d * (TURNED + 13.0) + vec2(if last < 2 { 15.0 * d.x } else { 0.0 }, 0.0), Align2::CENTER_CENTER, name, if last < 2 { 8.5 } else { 10.0 }, ink);
    }
    if let Some(v) = ghost { let d = turn(v, last); p.line(m + d * (TURNED + 1.0), m + d * (TURNED + 6.0), 3.0, Color32::from_rgb(0xff, 0xb0, 0x40)) }
    let d = turn(v, last);
    let side = vec2(d.y, -d.x);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.shadow(Rect::from_center_size(m, Vec2::splat(1.8 * TURNED)), 0.9 * TURNED, 3.0, 8.0, 190);
    p.disc(m, 0.9 * TURNED, g(0x3c), g(0x14));
    let body: Vec<Pos2> = [(TURNED + 3.0, 0.0), (0.4 * TURNED, 0.42 * TURNED), (-TURNED, 0.36 * TURNED), (-TURNED, -0.36 * TURNED), (0.4 * TURNED, -0.42 * TURNED)].map(|(far, wide)| p.at(m + d * far + side * wide)).to_vec();
    p.p.add(Shape::convex_polygon(body, g(0x26), Stroke::new(0.8 * p.s, g(0x5c))));
    p.line(m + d * (0.3 * TURNED), m + d * (TURNED + 1.0), 2.0, INK);
}
/// A shaft with a slot for a screwdriver.
fn slotted(p: &Pen, m: Pos2, v: f32, ghost: Option<f32>, hot: bool, ink: Color32) {
    for i in 0..=10 { let d = dir(i as f32 / 10.0); p.line(m + d * (SLOT + 3.0), m + d * (SLOT + if i % 5 == 0 { 7.0 } else { 5.0 }), 0.9, ink) }
    if let Some(v) = ghost { p.line(m + dir(v) * (SLOT + 1.0), m + dir(v) * (SLOT + 7.0), 2.5, Color32::from_rgb(0xff, 0xb0, 0x40)) }
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.disc(m, SLOT, g(0xc8), g(0x70));
    p.disc(m, SLOT - 1.2, g(0xa4), g(0x8c));
    p.line(m - dir(v) * (SLOT - 2.0), m + dir(v) * (SLOT - 1.0), 2.4, g(0x18));
    p.disc(m + dir(v) * (SLOT - 2.5), 1.3, INK, INK);
}

fn plate(p: &Pen, r: Rect) {
    p.grad(r, &[(0.0, mix(p.style.top, Color32::WHITE, 0.08)), (0.05, p.style.top), (1.0, p.style.bottom)]);
    // wrinkled enamel
    let mut rnd = synth_noise(59);
    let mut m = Mesh::default();
    for _ in 0..3600 {
        let at = pos2(r.min.x + rnd() * r.width(), r.min.y + rnd() * r.height());
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0 + 1.6 * rnd(), 0.8 + rnd()))), if rnd() > 0.5 { shine((rnd() * 7.0) as u8) } else { shade((rnd() * 40.0) as u8) });
    }
    p.p.add(Shape::mesh(m));
    p.line(r.left_top() + vec2(0.0, 0.8), r.right_top() + vec2(0.0, 0.8), 1.2, shine(70));
    p.line(r.left_bottom() - vec2(0.0, 0.8), r.right_bottom() - vec2(0.0, 0.8), 1.6, shade(160));
    for (k, x) in [r.min.x + 16.0, r.max.x - 16.0].into_iter().enumerate() {
        for (i, y) in [r.min.y + 44.0, r.max.y - 44.0].into_iter().enumerate() { p.screw(pos2(x, y), 0.5 + 1.2 * (i + 2 * k) as f32) }
    }
}
/// A meter in its moulded case, which has ribs below the glass.
fn meter(p: &Pen, y: f32, v: f32, on: bool) {
    let r = METER.translate(vec2(0.0, y - 14.0));
    let case = Rect::from_min_max(r.min - vec2(12.0, 12.0), r.max + vec2(12.0, 38.0));
    p.shadow(case, 8.0, 3.0, 9.0, 170);
    p.fill(case, 8.0, Color32::from_rgb(0x56, 0x58, 0x58));
    p.edge(case, 8.0, 1.2, shine(60));
    for x in [-62.0, 0.0, 62.0] { for i in -3..=3 {
        let at = pos2(case.center().x + x + 4.0 * i as f32, r.max.y + 23.0);
        p.line(at - vec2(0.0, 9.0), at + vec2(0.0, 9.0), 1.1, shade(110));
    } }
    faceplate::meter(p, r, v, on);
    p.screw(pos2(case.center().x, r.max.y + 23.0), 0.4);
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    plate(p, Rect::from_min_size(Pos2::ZERO, l.size));
    let set = |label: &str| l.controls.iter().find(|c| c.label == label).is_some_and(|c| ps[c.index].value() > 0.5);
    let (on, ganged, sides) = (set("ON"), set("GANG"), set("MODE"));
    for (y, reading) in ROWS.into_iter().zip(sh.readings()) { meter(p, y, if on { reading } else { 0.0 }, on) }
    p.print(pos2(540.0, 400.0), def.name, 19.0, INK);
    p.bold(pos2(540.0, 418.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 8.5, INK);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], middle(c));
        let hot = v.hover == Some(Hit::Control(c.index));
        let ghost = sh.ghost(c.index);
        let low = m.y > 0.5 * (ROWS[0] + ROWS[1]) + 30.0;
        // the lower row's knobs do nothing while they go with the upper one's
        let ink = if low && ganged && !matches!(c.kind, Kind::Dial(_)) { INK.gamma_multiply(0.38) } else { INK };
        let title = |y: f32, first: &str| {
            p.bold(pos2(m.x, y - 12.0), Align2::CENTER_CENTER, first, 9.0, ink);
            p.bold(pos2(m.x, y), Align2::CENTER_CENTER, c.label, 9.0, ink);
        };
        // which sound a channel turns down
        let of = ["LEFT", "RIGHT", "LATERAL", "VERTICAL"][low as usize + 2 * sides as usize];
        match c.kind {
            Kind::BigDial(scale) => {
                knob(p, m, LARGE, q.value(), scale, ghost, hot, ink);
                // the attenuators come before the matrix
                title(m.y - LARGE - 24.0, ["LEFT", "RIGHT"][low as usize]);
            }
            Kind::Dial(scale) => {
                knob(p, m, SMALL, q.value(), scale, ghost, hot, ink);
                p.bold(m - vec2(0.0, SMALL + 24.0), Align2::CENTER_CENTER, c.label, 8.5, ink);
                p.bold(m + vec2(0.0, SMALL + 20.0), Align2::CENTER_CENTER, &q.text(q.value()), 8.5, ink.gamma_multiply(0.85));
                p.edge(Rect::from_center_size(m + vec2(0.0, -1.0), vec2(78.0, 98.0)), 5.0, 0.8, INK.gamma_multiply(0.35));
            }
            Kind::Rotary(names) => {
                pointer(p, m, names, q.value(), ghost, hot, ink);
                if names.len() > 2 { title(m.y - TURNED - 28.0, of) }
            }
            Kind::Button => {
                fascia::toggle(p, m, vec2(0.0, if on { -1.0 } else { 1.0 }), hot);
                for (name, y) in [("ON", -22.0), ("OFF", 22.0)] { p.bold(m + vec2(0.0, y), Align2::CENTER_CENTER, name, 9.0, ink); }
            }
            Kind::Switch(names) => {
                fascia::toggle(p, m, vec2(0.0, if q.value() < 0.5 { -1.0 } else { 1.0 }), hot);
                for (name, y) in names.iter().zip([-22.0, 22.0]) { p.bold(m + vec2(0.0, y), Align2::CENTER_CENTER, name, 8.0, ink); }
                p.bold(m - vec2(0.0, 39.0), Align2::CENTER_CENTER, c.label, 8.5, ink);
                p.edge(Rect::from_center_size(m + vec2(0.0, -7.0), vec2(78.0, 86.0)), 5.0, 0.8, INK.gamma_multiply(0.35));
            }
            _ => {
                slotted(p, m, q.value(), ghost, hot, ink);
                p.bold(m - vec2(0.0, SLOT + 17.0), Align2::CENTER_CENTER, c.label, 8.0, ink);
                p.bold(m + vec2(0.0, SLOT + 16.0), Align2::CENTER_CENTER, "INSIDE", 7.0, ink.gamma_multiply(0.8));
                p.edge(Rect::from_center_size(m + vec2(0.0, -1.0), vec2(76.0, 72.0)), 5.0, 0.8, INK.gamma_multiply(0.35));
            }
        }
    }
}
