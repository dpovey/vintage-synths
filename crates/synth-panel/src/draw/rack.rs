//! The rack: a steel case with three rows of modules over a keyboard. A module has the face of the synth its part came from: its
//! enamel, the way it prints a title, and its sliders or knobs. The faces share one grid, so that the rack holds together. Below each
//! module a strip holds its jacks, which stay where they are when the module changes.
use super::banded::{RED, light};
use super::*;
use egui::Rangef;

const RAIL: f32 = 18.0;
const HEAD: f32 = 50.0;
const KEYS: f32 = 662.0;
const BLOCK: f32 = 122.0;
pub const TRAVEL: f32 = 60.0;
const KNOB: f32 = 15.0;
/// Between the entries of a list.
const ENTRY: f32 = 13.0;
const LABEL: f32 = 8.0;
/// An arrow's room at the side of a box or plate.
const ARROW: f32 = 16.0;
const PLATE: Vec2 = vec2(104.0, 17.0);
const JACK: f32 = 7.6;

/// The button for the cables.
pub(crate) fn cables(w: f32) -> Rect {
    Rect::from_min_size(pos2(w - 800.0, 13.0), vec2(112.0, 25.0))
}

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(RAIL, HEAD), pos2(w - RAIL, KEYS - 12.0)),
        keys: Rect::from_min_max(pos2(BLOCK + 2.0, KEYS), pos2(w - RAIL - 2.0, h - 4.0)),
        range: (36, 96),
        black_h: 78.0,
        wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(RAIL + 20.0 + 42.0 * i, KEYS + 14.0), vec2(22.0, 82.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(w - 380.0, 11.0), vec2(300.0, 28.0)),
        effects: Rect::from_min_size(pos2(w - 520.0, 13.0), vec2(84.0, 25.0)),
        list: Rect::from_min_max(pos2(RAIL + 6.0, HEAD + 6.0), pos2(w - RAIL - 6.0, KEYS - 14.0)),
    }
}

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Part(_) => PLATE + vec2(6.0, 4.0),
        Kind::Pick(list) => vec2(54.0, ENTRY * list.len() as f32 + 2.0),
        Kind::Field(w) => vec2(w, 22.0),
        Kind::Stepper => vec2(42.0, 60.0),
        _ => vec2(42.0, TRAVEL + 26.0),
    }
}

/// What a click sets, if it isn't on something to drag. `n`: the parameter's steps after the first.
pub(crate) fn pointed(c: &Placed, now: f32, n: Option<usize>, at: Pos2) -> Option<f32> {
    let n = n? as f32;
    let step = (now * n).round();
    let r = c.rect;
    match c.kind {
        Kind::Part(_) => {
            // round and round, the arrow or the half that is nearer
            let to = if at.x < r.center().x { -1.0 } else { 1.0 };
            Some((step + to).rem_euclid(n + 1.0) / n)
        }
        Kind::Pick(list) => {
            let i = ((at.y - r.min.y - 1.0) / ENTRY).clamp(0.0, list.len() as f32 - 1.0) as usize;
            Some(list[i].steps[0] as f32 / n)
        }
        Kind::Field(_) | Kind::Stepper => {
            let (down, up) = if matches!(c.kind, Kind::Stepper) { (at.y > r.max.y - ARROW, at.y < r.min.y + ARROW) } else { (at.x < r.min.x + ARROW, at.x > r.max.x - ARROW) };
            (down || up).then(|| ((step + if up { 1.0 } else { -1.0 }) / n).clamp(0.0, 1.0))
        }
        _ => None,
    }
}

const ORANGE: Color32 = Color32::from_rgb(0xee, 0x6c, 0x26);
const CREAM: Color32 = Color32::from_rgb(0xe9, 0xe7, 0xd8);

fn enamel(k: Skin) -> (Color32, Color32, Color32) {
    let of = |s: Style| (s.top, s.bottom, s.ink);
    match k {
        Skin::Plain => (Color32::from_rgb(0xc9, 0xcb, 0xcc), Color32::from_rgb(0xb2, 0xb5, 0xb7), Color32::from_rgb(0x1e, 0x20, 0x24)),
        Skin::Blank => (Color32::from_rgb(0x96, 0x99, 0x9c), Color32::from_rgb(0x86, 0x89, 0x8c), Color32::from_rgb(0x1e, 0x20, 0x24)),
        Skin::MonoR82 => of(MOULDED),
        Skin::PolyS78 => of(BLACK),
        Skin::MonoM70 => of(UPRIGHT),
        Skin::PolyR82 => of(BANDED),
        Skin::DuoA78 => of(DIAGRAM),
        Skin::QuadR78 => of(CONSOLE),
        Skin::TwinY77 => of(TOURING),
        Skin::OctaOb80 => (pinstripe::PLASTIC, pinstripe::PLASTIC, pinstripe::INK),
        Skin::BassR81 => SILVER.into(),
        Skin::DigiY83 => (Color32::from_rgb(0x2f, 0x29, 0x26), Color32::from_rgb(0x23, 0x1f, 0x1d), Color32::from_rgb(0xe0, 0xda, 0xcf)),
        Skin::StringA74 => (Color32::from_rgb(0x20, 0x20, 0x22), Color32::from_rgb(0x15, 0x15, 0x17), CABINET.ink),
        Skin::MonoK78 => of(PATCHBAY),
        Skin::TableP82 => (keyed::BLUE.0, keyed::BLUE.1, keyed::PALE),
        Skin::Strip => (Color32::from_rgb(0x2b, 0x2d, 0x30), Color32::from_rgb(0x1e, 0x20, 0x22), Color32::from_rgb(0xe4, 0xe4, 0xe0)),
        Skin::GridE71 => of(SUITCASE),
    }
}

fn arrow(p: &Pen, c: Pos2, to: Vec2, col: Color32) {
    let side = vec2(-to.y, to.x);
    let tri = [to * 3.6, to * -2.4 + side * 3.8, to * -2.4 - side * 3.8].map(|q| p.at(c + q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, col, Stroke::NONE));
}

/// A module's plate and title.
fn module(rack: &Pen, r: Rect, title: &str, skin: Skin, accent: Color32) {
    let (top, bottom, ink) = enamel(skin);
    let p = &Pen { p: rack.p.clone(), s: rack.s, style: Style { ink, ..rack.style } };
    p.shadow(r, 2.0, 2.0, 5.0, 170);
    p.fill(r, 2.0, mix(bottom, Color32::BLACK, 0.55));
    p.grad(r.shrink(1.0), &[(0.0, mix(top, Color32::WHITE, 0.22)), (0.012, top), (1.0, bottom)]);
    if skin == Skin::Strip { return }
    let at = pos2(r.center().x, r.min.y + 13.0);
    let bar = Rect::from_center_size(at, vec2(r.width() - 26.0, 15.0));
    let plain = |size| { p.bold(at, Align2::CENTER_CENTER, title, size, ink); };
    match skin {
        Skin::Plain | Skin::Blank => {
            // brushed
            let mut rnd = synth_noise(r.min.x as u32 + 5);
            for i in 0..(r.height() / 2.0) as usize {
                let y = r.min.y + 2.0 + 2.0 * i as f32;
                p.line(pos2(r.min.x + 1.0, y), pos2(r.max.x - 1.0, y), 0.8, if rnd() > 0.5 { shine((rnd() * 11.0) as u8) } else { shade((rnd() * 8.0) as u8) });
            }
            plain(10.5);
            if skin == Skin::Blank {
                for i in 0..5 {
                    let slot = Rect::from_center_size(pos2(at.x, r.min.y + 74.0 + 13.0 * i as f32), vec2(r.width() * 0.5, 5.0));
                    p.fill(slot.translate(vec2(0.0, 0.9)), 2.5, shine(90));
                    p.fill(slot, 2.5, Color32::from_gray(0x16));
                }
            }
        }
        Skin::MonoR82 => {
            plain(10.5);
            for (y, c) in [(23.0, Color32::from_gray(0x3a)), (24.4, shine(50))] { p.line(pos2(r.min.x + 5.0, r.min.y + y), pos2(r.max.x - 5.0, r.min.y + y), 1.4, c) }
        }
        Skin::PolyS78 => {
            let r = r.shrink2(vec2(10.0, 0.0));
            let line = Rect::from_min_max(pos2(r.min.x, at.y), pos2(r.max.x, r.max.y - 5.0));
            p.edge(line, 6.0, 1.5, ink);
            p.fill(Rect::from_center_size(at, vec2(p.print_width(title, 9.0) + 10.0, 5.0)), 0.0, top);
            p.print(at, title, 9.0, accent);
        }
        Skin::MonoM70 => {
            p.heading(at + vec2(0.0, 1.0), title, 14.0);
            for x in [r.min.x + 4.0, r.max.x - 4.0] { p.line(pos2(x, r.min.y + 8.0), pos2(x, r.max.y - 12.0), 1.4, ink) }
        }
        Skin::PolyR82 => {
            p.fill(Rect::from_min_max(r.min + vec2(1.0, 4.0), pos2(r.max.x - 1.0, r.min.y + 22.0)), 0.0, accent);
            plain(10.5);
        }
        Skin::DuoA78 => {
            let wide = p.p.layout_no_wrap(title.into(), FontId::new(9.5 * p.s, moulded::lettering()), ink).size().x / p.s + 16.0;
            p.edge(Rect::from_min_max(pos2(r.min.x + 5.0, at.y), r.max - vec2(5.0, 5.0)), 0.0, 1.5, ORANGE);
            p.fill(Rect::from_center_size(at, vec2(wide, 15.0)), 1.0, ORANGE);
            p.bold(at, Align2::CENTER_CENTER, title, 9.5, Color32::from_gray(0x14));
        }
        Skin::QuadR78 => {
            p.edge(Rect::from_min_max(bar.min, pos2(bar.max.x, r.max.y - 5.0)), 1.5, 0.9, ink);
            p.fill(bar, 1.0, CREAM);
            let wide = p.p.layout_no_wrap(title.into(), FontId::new(9.5 * p.s, moulded::lettering()), ink).size().x / p.s + 14.0;
            p.fill(Rect::from_center_size(at, vec2(wide, 12.6)), 1.0, ORANGE);
            p.bold(at, Align2::CENTER_CENTER, title, 9.5, ink);
        }
        Skin::TwinY77 => {
            p.edge(Rect::from_min_max(pos2(r.min.x + 5.0, at.y), r.max - vec2(5.0, 5.0)), 3.0, 1.4, ink);
            p.fill(Rect::from_center_size(at, vec2(p.print_width(title, 9.0) + 12.0, 6.0)), 0.0, top);
            p.bold(at, Align2::CENTER_CENTER, title, 9.0, ink);
        }
        Skin::MonoK78 => {
            patchbay::fine(p, r.min + vec2(14.0, 13.0), Align2::LEFT_CENTER, title, 9.0);
            // the thick lines between its sections
            for x in [r.min.x + 5.0, r.max.x - 5.0] { p.line(pos2(x, r.min.y + 16.0), pos2(x, r.max.y - 8.0), 1.7, ink) }
        }
        // a thick frame, broken by its title
        Skin::TableP82 => {
            p.edge(Rect::from_min_max(pos2(r.min.x + 5.0, at.y), r.max - vec2(5.0, 5.0)), 6.0, 2.2, ink);
            let wide = p.p.layout_no_wrap(title.into(), FontId::new(9.5 * p.s, moulded::lettering()), ink).size().x / p.s + 12.0;
            p.fill(Rect::from_center_size(at, vec2(wide, 6.0)), 0.0, mix(top, bottom, 0.08));
            p.bold(at, Align2::CENTER_CENTER, title, 9.5, ink);
        }
        // small print, and a thin black line round it all
        Skin::GridE71 => {
            p.edge(Rect::from_min_max(pos2(r.min.x + 5.0, at.y), r.max - vec2(5.0, 5.0)), 0.0, 1.1, ink);
            let wide = p.p.layout_no_wrap(title.into(), FontId::new(9.0 * p.s, diagram::lettering()), ink).size().x / p.s + 12.0;
            p.fill(Rect::from_center_size(at, vec2(wide, 6.0)), 0.0, mix(top, bottom, 0.08));
            suitcase::fine(p, at, Align2::CENTER_CENTER, title, 9.0, ink);
        }
        Skin::OctaOb80 => {
            // the lines stop at the title and leave the controls alone
            let y = |i: usize| r.min.y + 6.0 + 7.0 * i as f32;
            for i in 0..3 { p.line(pos2(r.min.x + 14.0, y(i)), pos2(r.max.x - 14.0, y(i)), 1.1, pinstripe::BLUE) }
            pinstripe::caption(p, at, title, 9.0);
        }
        Skin::BassR81 => {
            plated::tab(p, at, title, 9.5);
            p.line(pos2(r.min.x + 8.0, r.min.y + 25.0), pos2(r.max.x - 8.0, r.min.y + 25.0), 1.1, ink);
        }
        // a teal button for a title, on the line that runs above a group of them
        Skin::DigiY83 => {
            p.line(pos2(r.min.x + 14.0, at.y), pos2(r.max.x - 14.0, at.y), 1.1, digital::VIOLET);
            let key = Rect::from_center_size(at, vec2(p.p.layout_no_wrap(title.into(), FontId::new(9.5 * p.s, moulded::lettering()), ink).size().x / p.s + 18.0, 15.0));
            p.fill(key.expand(2.0), 0.0, top);
            p.grad(key, &[(0.0, mix(digital::TEAL, Color32::WHITE, 0.25)), (0.12, digital::TEAL), (1.0, mix(digital::TEAL, Color32::BLACK, 0.2))]);
            p.bold(at, Align2::CENTER_CENTER, title, 9.5, Color32::from_rgb(0x0c, 0x26, 0x23));
        }
        Skin::Strip => {}
        // a nameplate with a silver rim
        Skin::StringA74 => {
            let plate = Rect::from_center_size(at + vec2(0.0, 0.5), vec2(p.p.layout_no_wrap(title.into(), FontId::new(9.5 * p.s, moulded::lettering()), ink).size().x / p.s + 24.0, 16.0));
            p.fill(plate, 3.0, Color32::from_rgb(0xd4, 0xd2, 0xc8));
            p.fill(plate.shrink(1.2), 2.0, Color32::from_rgb(0x1c, 0x20, 0x2e));
            p.bold(plate.center(), Align2::CENTER_CENTER, title, 9.5, ink);
        }
    }
    // the wooden synths bring their wood
    if skin == Skin::PolyS78 { for x in [r.min.x, r.max.x - 7.0] { wood(p, Rect::from_min_size(pos2(x, r.min.y), vec2(7.0, r.height()))) } }
    if matches!(skin, Skin::MonoM70 | Skin::StringA74) { upright::walnut(p, Rect::from_min_max(pos2(r.min.x, r.max.y - 6.0), r.max), 0.1) }
    // no room for screws beside the plate of a narrow one
    if skin != Skin::PolyS78 && !(skin == Skin::PolyR82 && r.width() < 130.0) {
        for (i, x) in [r.min.x + 7.0, r.max.x - 7.0].into_iter().enumerate() {
            let c = pos2(x, r.min.y + if skin == Skin::PolyR82 { 29.0 } else { 7.0 });
            p.disc(c, 3.2, Color32::from_gray(0xd0), Color32::from_gray(0x68));
            let d = vec2((0.7 + x + i as f32).cos(), (0.7 + x + i as f32).sin()) * 2.3;
            p.line(c - d, c + d, 1.0, Color32::from_gray(0x30));
        }
    }
}

/// A slider, with the cap of its synth.
fn slider(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    let y = |v: f32| m.y + TRAVEL / 2.0 - v * TRAVEL;
    let centred = c.kind == Kind::Centred;
    for i in 0..=10 {
        let long = i % 5 == 0;
        let (w, k) = if long { (9.0, 1.0) } else { (6.0, 0.6) };
        for s in [-1.0, 1.0] { p.line(pos2(m.x + s * 5.0, y(i as f32 / 10.0)), pos2(m.x + s * (5.0 + w), y(i as f32 / 10.0)), if long { 1.1 } else { 0.7 }, p.ink().gamma_multiply(k)) }
    }
    if centred { p.bold(pos2(m.x + 18.0, m.y), Align2::CENTER_CENTER, "0", 6.5, p.ink()); }
    let slit = Rect::from_center_size(m, vec2(5.0, TRAVEL + 12.0));
    p.fill(slit.expand(0.8), 3.0, shine(34));
    p.fill(slit, 2.5, Color32::from_gray(0x05));
    if let Some(g) = ghost { p.line(pos2(m.x - 13.0, y(g)), pos2(m.x + 13.0, y(g)), 2.4, AMBER) }
    let at = pos2(m.x, y(v));
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 18 } else { 0 }));
    let size = match c.skin { Skin::MonoR82 => vec2(17.0, 24.0), Skin::DuoA78 => vec2(14.0, 19.0), _ => vec2(22.0, 13.0) };
    let r = Rect::from_center_size(at, size);
    p.shadow(r, 2.0, 4.0, 7.0, 190);
    p.fill(r, 2.0, g(0x08));
    match c.skin {
        // a long grey cap with a coloured line
        Skin::MonoR82 => {
            p.grad(r.shrink(1.2), &[(0.0, g(0x48)), (0.1, g(0x28)), (0.42, g(0x3a)), (0.5, g(0x18)), (0.58, g(0x34)), (0.92, g(0x1c)), (1.0, g(0x0c))]);
            for k in [-8.0, -5.6, 5.6, 8.0] { p.line(pos2(r.min.x + 2.0, at.y + k), pos2(r.max.x - 2.0, at.y + k), 0.7, shade(130)) }
            p.line(pos2(r.min.x + 0.8, at.y), pos2(r.max.x - 0.8, at.y), 2.2, c.accent);
        }
        // a slim cap with a coloured tip
        Skin::DuoA78 => {
            p.grad(r.shrink2(vec2(1.0, 1.6)), &[(0.0, g(0x4c)), (0.2, g(0x26)), (0.8, g(0x24)), (1.0, g(0x0e))]);
            let face = Rect::from_center_size(at, vec2(10.0, 8.0));
            p.grad(face, &[(0.0, mix(c.accent, Color32::WHITE, 0.4)), (0.3, c.accent), (1.0, mix(c.accent, Color32::BLACK, 0.2))]);
        }
        // the rack's own: turned aluminium
        Skin::Plain | Skin::Blank => {
            p.grad(r.shrink(0.9), &[(0.0, g(0xf4)), (0.2, g(0xc8)), (0.45, g(0x90)), (0.55, g(0xb4)), (1.0, g(0x70))]);
            p.line(pos2(r.min.x + 0.8, at.y), pos2(r.max.x - 0.8, at.y), 1.8, Color32::from_rgb(0xb8, 0x20, 0x1c));
        }
        // a wide black bar with a white line
        _ => {
            p.grad(r.shrink(0.9), &[(0.0, g(0x5c)), (0.16, g(0x30)), (0.5, g(0x1a)), (1.0, g(0x0c))]);
            p.line(pos2(r.min.x + 0.8, at.y - 0.6), pos2(r.max.x - 0.8, at.y - 0.6), 2.0, Color32::from_gray(0xf4));
        }
    }
}

fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center() - vec2(0.0, 3.0);
    let marks: [(f32, &str); 3] = if c.kind == Kind::Centred { [(0.0, "-"), (0.5, "0"), (1.0, "+")] } else { [(0.0, "0"), (0.5, "5"), (1.0, "10")] };
    if c.skin == Skin::MonoM70 { return upright::dial(p, m, KNOB, &marks, v, ghost, hot) }
    let dir = |v: f32| { let a = (120.0 + 300.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 { p.line(m + dir(i as f32 / 10.0) * (KNOB + 2.0), m + dir(i as f32 / 10.0) * (KNOB + 4.6), 0.9, p.ink()) }
    for (at, t) in marks { p.bold(m + dir(at) * (KNOB + 9.0), Align2::CENTER_CENTER, t, 6.5, p.ink()); }
    if c.skin == Skin::BassR81 { return plated::knob(p, m, KNOB - 1.5, v, ghost, hot) }
    if c.skin == Skin::MonoK78 { return patchbay::bare(p, m, KNOB, v, ghost, hot) }
    if c.skin == Skin::OctaOb80 { return pinstripe::knob(p, m, v, ghost, hot) }
    if let Some(g) = ghost { p.line(m + dir(g) * KNOB, m + dir(g) * (KNOB + 6.0), 2.4, AMBER) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 5.0, 9.0, 200);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.disc(m, KNOB, g(0x5a), g(0x08));
    for i in 0..36 {
        let d = dir(i as f32 / 30.0);
        p.line(m + d * (KNOB * 0.86), m + d * (KNOB - 0.3), 0.8, shade(150));
    }
    p.disc(m, KNOB * 0.83, g(0x68), g(0x1c));
    p.disc(m, KNOB * 0.75, g(0x36), g(0x26));
    p.line(m + dir(v), m + dir(v) * (KNOB - 0.6), 2.0, Color32::from_gray(0xf4));
}

fn pick(p: &Pen, c: &Placed, list: &[Step], on: usize, ghost: bool, hot: bool) {
    let r = c.rect;
    for (i, s) in list.iter().enumerate() {
        let y = r.min.y + 1.0 + ENTRY * (i as f32 + 0.5);
        light(p, pos2(r.min.x + 7.0, y), i == on, if ghost { AMBER } else { RED });
        let ink = if i == on { p.ink() } else { p.ink().gamma_multiply(if hot { 0.85 } else { 0.66 }) };
        p.bold(pos2(r.min.x + 14.0, y), Align2::LEFT_CENTER, s.label, 8.6, ink);
    }
}

/// A dark window with its value; for a parameter without steps, a bar shows it as well.
pub(super) fn field(p: &Pen, c: &Placed, text: &str, v: f32, steps: bool, ghost: Option<f32>, hot: bool) {
    let r = c.rect;
    let tall = matches!(c.kind, Kind::Stepper);
    let glass = if tall { Rect::from_center_size(r.center(), vec2(r.width() - 4.0, 19.0)) } else { r.shrink2(vec2(if steps { ARROW } else { 1.0 }, 1.0)) };
    p.fill(glass.expand(1.0), 2.5, shade(120));
    p.fill(glass, 2.0, Color32::from_rgb(0x1c, 0x0b, 0x05));
    if hot { p.edge(glass, 2.0, 1.0, AMBER.gamma_multiply(0.6)) }
    if !steps {
        let x = |v: f32| glass.min.x + 2.0 + v * (glass.width() - 4.0);
        let (a, b) = (x(0.5).min(x(v)), x(0.5).max(x(v)));
        p.fill(Rect::from_min_max(pos2(a, glass.max.y - 3.6), pos2(b.max(a + 1.0), glass.max.y - 1.4)), 0.0, AMBER);
    }
    if let Some(g) = ghost {
        let x = glass.min.x + g * glass.width();
        p.line(pos2(x, glass.min.y), pos2(x, glass.max.y), 1.6, RED);
    }
    let wide = p.p.layout_no_wrap(text.into(), FontId::proportional(10.5 * p.s), AMBER).size().x / p.s;
    p.text(glass.center() - vec2(0.0, if steps { 0.0 } else { 1.4 }), Align2::CENTER_CENTER, text, 10.5f32.min(10.5 * (glass.width() - 4.0) / wide), if text == "Off" { AMBER.gamma_multiply(0.5) } else { AMBER });
    if steps {
        let ends = if tall {
            [(pos2(r.center().x, glass.min.y - 10.0), vec2(0.0, -1.0)), (pos2(r.center().x, glass.max.y + 10.0), vec2(0.0, 1.0))]
        } else {
            [(pos2(r.min.x + ARROW / 2.0 - 1.0, r.center().y), vec2(-1.0, 0.0)), (pos2(r.max.x - ARROW / 2.0 + 1.0, r.center().y), vec2(1.0, 0.0))]
        };
        for (at, to) in ends { arrow(p, at, to, p.ink()) }
    }
}

fn plate(p: &Pen, c: &Placed, name: &str, ghost: bool, hot: bool) {
    let r = Rect::from_center_size(c.rect.center(), PLATE);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x16 } else { 0 });
    p.fill(r.translate(vec2(0.0, 1.2)), 3.0, shade(130));
    p.fill(r, 3.0, g(0x0e));
    p.grad(r.shrink(1.2), &[(0.0, g(0x4a)), (0.12, g(0x2c)), (1.0, g(0x1c))]);
    if ghost { p.edge(r.expand(1.5), 4.0, 1.4, AMBER) }
    p.bold(r.center(), Align2::CENTER_CENTER, name, 10.0, Color32::from_gray(0xf6));
    for s in [-1.0, 1.0] { arrow(p, pos2(r.center().x + s * (PLATE.x / 2.0 - 9.0), r.center().y), vec2(s, 0.0), AMBER) }
}

/// An output stands on a light plate.
fn jack(p: &Pen, j: &Socket, out: bool, hot: bool, ring: bool) {
    let _own = p.owns(Hit::Jack(j.index), p.ink());
    let c = pos2(j.x, j.y);
    let ink = enamel(Skin::Strip).2;
    if out { p.fill(Rect::from_center_size(c - vec2(0.0, 6.0), vec2(37.0, 27.0)), 2.5, ink) }
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * JACK)), JACK, 1.5, 3.0, 170);
    upright::metal(p, c, JACK, if hot { 0x18 } else { 0 });
    p.p.circle_stroke(p.at(c), 5.1 * p.s, Stroke::new(1.0 * p.s, shine(170)));
    p.disc(c, 4.3, Color32::from_gray(0x04), Color32::from_gray(0x1c));
    if ring { p.p.circle_stroke(p.at(c), (JACK + 1.8) * p.s, Stroke::new(1.8 * p.s, AMBER)); }
    p.bold(c - vec2(0.0, JACK + 6.0), Align2::CENTER_CENTER, j.above, 7.0, if out { Color32::from_gray(0x18) } else { ink });
}

fn controls(rack: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let p = &Pen { p: rack.p.clone(), s: rack.s, style: Style { ink: enamel(c.skin).2, ..rack.style } };
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand(1.0), 4.0, AMBER.gamma_multiply(0.5)) }
        let steps = q.steps();
        match c.kind {
            Kind::Part(names) => {
                let i = (at * steps.unwrap_or(0) as f32).round() as usize;
                plate(p, c, names.get(i).unwrap_or(&"?"), ghost.is_some(), hot);
            }
            Kind::Pick(list) => pick(p, c, list, picked(list, at, steps.unwrap_or(1)), ghost.is_some(), hot),
            Kind::Field(_) | Kind::Stepper => {
                let text = q.text(at);
                field(p, c, text.trim_end_matches(" st"), at, steps.is_some(), ghost, hot);
            }
            _ if matches!(c.skin, Skin::MonoM70 | Skin::PolyS78 | Skin::OctaOb80 | Skin::BassR81 | Skin::MonoK78) => knob(p, c, at, ghost, hot),
            _ => slider(p, c, at, ghost, hot),
        }
    }
    // all labels of a row stand on one line, below the longest control
    for c in l.controls.iter().filter(|c| !c.label.is_empty()) {
        let p = &Pen { p: rack.p.clone(), s: rack.s, style: Style { ink: enamel(c.skin).2, ..rack.style } };
        let _own = p.own(c);
        let two = c.label.contains('\n') as u8 as f32;
        p.lines(pos2(c.x, c.rect.center().y + TRAVEL / 2.0 + 20.0 + 4.6 * two), Align2::CENTER_CENTER, c.label, LABEL);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, cables: &Board) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    let ink = p.ink();
    p.grad(Rect::from_min_max(Pos2::ZERO, pos2(w, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);

    // the well the modules hang in, and the bars that hold them
    let well = Rect::from_min_max(pos2(RAIL, HEAD), pos2(w - RAIL, KEYS - 8.0));
    p.fill(well, 0.0, g(0x0b));
    let mut feet: Vec<f32> = l.sections.iter().map(|s| s.0.max.y).collect();
    feet.sort_by(f32::total_cmp);
    feet.dedup();
    for y in feet { p.grad(Rect::from_x_y_ranges(well.x_range(), Rangef::new(y, y + 6.0)), &[(0.0, g(0x20)), (0.4, g(0x6a)), (1.0, g(0x18))]) }

    let name = def.name.to_uppercase();
    let wide = p.print_width(&name, 17.0);
    p.print(pos2(RAIL + 16.0 + wide / 2.0, 25.0), &name, 17.0, ink);
    p.bold(pos2(RAIL + 48.0 + wide, 26.0), Align2::LEFT_CENTER, def.tagline, 11.0, ink.gamma_multiply(0.75));
    let sounding = sh.sounding();
    for (x, name, on, col) in [(w - 650.0, "GATE", sounding != 0, RED), (w - 590.0, "LEARN", sh.learning().is_some(), AMBER)] {
        light(p, pos2(x, 25.0), on, col);
        p.bold(pos2(x + 9.0, 25.5), Align2::LEFT_CENTER, name, 8.5, ink.gamma_multiply(0.8));
    }
    if let Some(r) = l.cables {
        let k = |x: u8| g(x + if v.hover == Some(Hit::Cables) { 0x12 } else { 0 });
        p.fill(r, 3.0, k(0x0e));
        p.grad(r.shrink(1.2), &[(0.0, k(0x4a)), (0.12, k(0x2c)), (1.0, k(0x1c))]);
        p.bold(pos2(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, "CABLES", 9.5, k(0xe4));
        p.bold(pos2(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, v.shown.name(), 9.5, AMBER);
    }
    display(p, l, ps, sh, v, preset, 0x4c);

    for ((r, title, accent), skin) in l.sections.iter().zip(&l.skins) { module(p, *r, title, *skin, *accent) }
    controls(p, l, ps, sh, v);

    for (x, y, text) in &l.prints { p.bold(pos2(*x, *y), Align2::CENTER_CENTER, &text.to_uppercase(), LABEL, enamel(Skin::Plain).2); }

    // the keys, and the wheels in their block
    p.fill(Rect::from_min_max(pos2(RAIL, KEYS - 4.0), pos2(w - RAIL, h)), 0.0, g(0x08));
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(RAIL, KEYS - 4.0), vec2(w - 2.0 * RAIL, 11.0)), &[(0.0, shade(200)), (1.0, shade(0))]);
    p.grad(Rect::from_min_max(pos2(RAIL, KEYS - 4.0), pos2(BLOCK, h)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    for (i, (r, name)) in l.wheels.iter().zip(["PITCH", "MOD"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        p.bold(pos2(r.center().x, r.max.y + 13.0), Align2::CENTER_CENTER, name, 8.0, ink);
    }

    // the case's folded sides, with holes for the rack's screws
    for x in [0.0, w - RAIL] {
        let side = Rect::from_min_size(pos2(x, 0.0), vec2(RAIL, h));
        p.grad(side, &[(0.0, g(0x52)), (0.5, g(0x40)), (1.0, g(0x34))]);
        for y in [20.0, 252.0, 452.0, 640.0, h - 24.0] {
            let hole = Rect::from_center_size(pos2(side.center().x, y), vec2(8.0, 13.0));
            p.fill(hole.translate(vec2(0.0, 1.0)), 4.0, shine(50));
            p.fill(hole, 4.0, g(0x08));
        }
        let edge = if x == 0.0 { side.max.x } else { side.min.x };
        p.line(pos2(edge, 0.0), pos2(edge, h), 1.4, shade(170));
    }

    for j in &l.jacks { jack(p, j, cables.jacks().get(j.index).is_some_and(|k| k.out), v.hover == Some(Hit::Jack(j.index)), cables::fits(v, cables, j.index)) }
    cables::draw(p, l, v, cables, 0.8, 0.12);
}
