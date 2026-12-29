//! The block-diagram look: black steel with an orange outline, filled orange boxes for the parts of the synth, orange
//! lines from them to their sliders and on to the switches that pick each slider's source, slim caps with coloured tips,
//! and three white pads. The keys lie in a black recess between two sloping blocks.
use super::*;

pub const ORANGE: Color32 = Color32::from_rgb(0xe0, 0x4a, 0x26);
const EDGE: f32 = 12.0;
/// The panel ends here; then the rail with the nameplate and the display, then the keys.
const PANEL: f32 = 500.0;
const RAIL: f32 = 46.0;
/// The blocks beside the keys.
const BLOCK: f32 = 92.0;
/// How far a slider's cap moves.
pub const TRAVEL: f32 = 84.0;
const SWITCH: Vec2 = vec2(13.0, 30.0);
const SIZE: f32 = 7.4;

pub fn lettering() -> egui::FontFamily {
    egui::FontFamily::Name("light grotesque".into())
}

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(EDGE, EDGE), pos2(w - EDGE, PANEL)),
        keys: Rect::from_min_max(pos2(EDGE + BLOCK, PANEL + RAIL), pos2(w - EDGE - BLOCK, h - 10.0)),
        range: (48, 84),
        black_h: 104.0,
        wheels: Vec::new(),
        bender: None,
        pads: [0.0, 1.0, 2.0].map(|i| Rect::from_min_size(pos2(29.0 + 47.0 * i, 396.0), vec2(44.0, 44.0))).to_vec(),
        display: Rect::from_min_size(pos2(156.0, PANEL + 9.0), vec2(240.0, 27.0)),
        effects: Rect::from_min_size(pos2(590.0, PANEL + 11.0), vec2(84.0, 23.0)),
        list: Rect::from_min_max(pos2(EDGE + 10.0, EDGE + 10.0), pos2(w - EDGE - 10.0, PANEL - 10.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Switch(_) => vec2(34.0, SWITCH.y + 30.0),
        _ => vec2(36.0, TRAVEL + 18.0),
    }
}

/// Above the middle is the first position, below it the last. A switch with three has the second at its middle.
pub fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Switch(names) = c.kind else { return None };
    let n = names.len() as f32;
    let i = ((at.y - c.rect.center().y) / (SWITCH.y / n) + n / 2.0).floor().clamp(0.0, n - 1.0);
    Some(i / (n - 1.0))
}

/// A line of print, or a symbol. `at` is the middle of its height.
fn line(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) {
    let sign: &[(f32, f32)] = match t {
        "~sine" => &[
            (-8.0, 0.0), (-7.0, -2.2), (-6.0, -3.0), (-5.0, -2.2), (-4.0, 0.0), (-3.0, 2.2), (-2.0, 3.0), (-1.0, 2.2), (0.0, 0.0),
            (1.0, -2.2), (2.0, -3.0), (3.0, -2.2), (4.0, 0.0), (5.0, 2.2), (6.0, 3.0), (7.0, 2.2), (8.0, 0.0),
        ],
        "~square" => &[(-9.0, 3.0), (-6.0, 3.0), (-6.0, -3.0), (-2.0, -3.0), (-2.0, 3.0), (2.0, 3.0), (2.0, -3.0), (6.0, -3.0), (6.0, 3.0), (9.0, 3.0)],
        "~saw" => &[(-9.0, 3.0), (-3.0, -3.0), (-3.0, 3.0), (3.0, -3.0), (3.0, 3.0), (9.0, -3.0), (9.0, 3.0)],
        "~adsr" => &[(-10.0, 3.0), (-7.0, 3.0), (-4.0, -3.5), (-1.0, -0.6), (4.0, -0.6), (7.0, 3.0), (10.0, 3.0)],
        "~ar" => &[(-10.0, 3.0), (-7.0, 3.0), (-4.0, -3.0), (4.0, -3.0), (7.0, 3.0), (10.0, 3.0)],
        _ => {
            p.p.text(p.at(at), Align2([a.x(), egui::Align::Center]), t, FontId::new(size * p.s, lettering()), c);
            return;
        }
    };
    let pts = sign.iter().map(|(x, y)| p.at(at + vec2(*x, *y))).collect();
    p.p.add(Shape::line(pts, Stroke::new(1.0 * p.s, c)));
}
/// Lines of print, the first at `at` and the rest below it; or, `up`, the last at `at` and the rest above.
fn lines(p: &Pen, at: Pos2, t: &str, up: bool) {
    let n = t.split('\n').count();
    for (i, t) in t.split('\n').enumerate() {
        let k = if up { i as f32 - (n as f32 - 1.0) } else { i as f32 };
        line(p, at + vec2(0.0, k * 9.2), Align2::CENTER_CENTER, t, SIZE, p.ink());
    }
}

fn slider(p: &Pen, c: Pos2, tip: Color32, marks: &[(f32, &str)], v: f32, ghost: Option<f32>, hot: bool) {
    let y = |v: f32| c.y + TRAVEL / 2.0 - v * TRAVEL;
    for i in 0..=5 {
        let yy = y(i as f32 / 5.0);
        for side in [-1.0, 1.0] { p.line(pos2(c.x + side * 6.5, yy), pos2(c.x + side * 11.5, yy), 0.9, p.ink().gamma_multiply(0.85)) }
    }
    for (at, text) in marks {
        let n = text.split('\n').count() as f32;
        for (i, t) in text.split('\n').enumerate() {
            line(p, pos2(c.x + 13.5, y(*at) + (i as f32 - (n - 1.0) / 2.0) * 7.4), Align2::LEFT_CENTER, t, 6.2, p.ink());
        }
    }
    let slit = Rect::from_center_size(c, vec2(5.0, TRAVEL + 18.0));
    p.fill(slit.expand(0.8).translate(vec2(0.6, 0.6)), 2.8, shine(26));
    p.fill(slit, 2.5, Color32::from_gray(0x04));
    if let Some(g) = ghost { p.line(pos2(c.x - 12.0, y(g)), pos2(c.x + 12.0, y(g)), 2.4, AMBER) }
    // a slim plastic cap, waisted, with a coloured tip that faces you
    let m = pos2(c.x, y(v));
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    let body = Rect::from_center_size(m, vec2(14.0, 21.0));
    p.shadow(body, 3.0, 4.0, 7.0, 190);
    p.fill(body, 3.0, g(0x07));
    p.grad(body.shrink2(vec2(1.0, 2.0)), &[(0.0, g(0x4c)), (0.16, g(0x2c)), (0.5, g(0x1c)), (0.86, g(0x26)), (1.0, g(0x0e))]);
    let face = Rect::from_center_size(m, vec2(10.0, 8.0));
    let tip = mix(tip, Color32::WHITE, if hot { 0.18 } else { 0.0 });
    p.fill(face.expand(0.8), 2.0, g(0x06));
    p.fill(face, 1.6, mix(tip, Color32::BLACK, 0.25));
    p.grad(face.shrink2(vec2(0.6, 1.0)), &[(0.0, mix(tip, Color32::WHITE, 0.35)), (0.3, tip), (1.0, mix(tip, Color32::BLACK, 0.18))]);
}

/// The first name goes above and the last below; one between them has no print. A switch with three positions is white.
fn switch(p: &Pen, c: Pos2, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let r = Rect::from_center_size(c, SWITCH);
    p.fill(r.expand(1.2).translate(vec2(0.6, 0.6)), 1.5, shine(28));
    p.fill(r.expand(0.8), 1.2, Color32::from_gray(0x03));
    let pale = names.len() > 2;
    let half = SWITCH.y / 4.0;
    let m = c + vec2(0.0, (2.0 * v - 1.0) * (half - 0.5));
    let cap = Rect::from_center_size(m, vec2(SWITCH.x - 1.4, SWITCH.y / 2.0));
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.shadow(cap, 1.0, 3.0, 5.0, 170);
    if pale { p.grad(cap, &[(0.0, g(0xf0)), (0.5, g(0xd6)), (1.0, g(0x98))]) }
    else { p.grad(cap, &[(0.0, g(0x66)), (0.18, g(0x3a)), (0.75, g(0x26)), (1.0, g(0x12))]) }
    for k in 0..5 {
        let y = cap.min.y + cap.height() * (k as f32 + 0.7) / 5.4;
        p.line(pos2(cap.min.x + 1.2, y), pos2(cap.max.x - 1.2, y), 0.8, shade(if pale { 70 } else { 190 }));
        if !pale { p.line(pos2(cap.min.x + 1.2, y + 0.9), pos2(cap.max.x - 1.2, y + 0.9), 0.6, shine(26)) }
    }
    if ghost.is_some() { p.edge(r.expand(3.0), 2.0, 1.4, AMBER) }
    if let [first, .., last] = names {
        lines(p, c - vec2(0.0, SWITCH.y / 2.0 + 8.0), first, true);
        lines(p, c + vec2(0.0, SWITCH.y / 2.0 + 8.0), last, false);
    }
}

fn pad(p: &Pen, r: Rect, pressed: f32, hot: bool) {
    p.shadow(r, 2.0, 3.0, 7.0, 190);
    p.fill(r.expand(1.5), 2.5, Color32::from_gray(0x04));
    let g = |x: f32| {
        let v = (x - 46.0 * pressed + if hot { 6.0 } else { 0.0 }).clamp(0.0, 255.0) as u8;
        Color32::from_rgb(v, v, v.saturating_sub(8))
    };
    p.grad(r, &[(0.0, g(245.0)), (0.06, g(226.0)), (0.9, g(236.0)), (1.0, g(178.0))]);
    // pressed in, it lies in the shadow of its frame
    p.grad(Rect::from_min_size(r.min, vec2(r.width(), 12.0)), &[(0.0, shade((150.0 * pressed) as u8)), (1.0, shade(0))]);
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let sounding = sh.sounding();
    let g = Color32::from_gray;
    let ink = p.ink();

    // the panel: textured black paint on folded steel, whose front edge catches the light
    let face = Rect::from_min_max(pos2(0.0, 0.0), pos2(w, PANEL + 8.0));
    p.grad(face, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(17);
    let mut m = Mesh::default();
    for _ in 0..3400 {
        let at = face.min + vec2(rnd() * face.width(), rnd() * face.height());
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.9, 0.9) * (0.7 + rnd()))), if rnd() > 0.5 { shine(2) } else { shade(26) });
    }
    p.p.add(Shape::mesh(m));
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, 5.0)), &[(0.0, shine(70)), (0.4, shine(16)), (1.0, shine(0))]);

    // the print
    p.edge(Rect::from_min_max(pos2(EDGE, EDGE), pos2(w - EDGE, PANEL - 6.0)), 0.0, 1.6, ORANGE);
    for [a, b, c, d] in &l.rules { p.line(pos2(*a, *b), pos2(*c, *d), 1.3, ORANGE) }
    for (r, name) in &l.blocks {
        p.fill(*r, 0.0, ORANGE);
        let n = name.split('\n').count() as f32;
        for (i, t) in name.split('\n').enumerate() {
            line(p, pos2(r.min.x + 6.0, r.center().y + (i as f32 - (n - 1.0) / 2.0) * 10.4), Align2::LEFT_CENTER, t, 8.0, Color32::WHITE);
        }
    }
    for (x, y, t) in &l.prints { lines(p, pos2(*x, *y), t, false) }

    // the recess with the keys, between its blocks; the blocks carry controls, so they come first
    let rail = Rect::from_min_max(pos2(0.0, PANEL + 6.0), pos2(w, PANEL + RAIL));
    p.fill(Rect::from_min_max(rail.min, pos2(w, h)), 0.0, g(0x08));
    p.grad(rail, &[(0.0, g(0x05)), (0.35, g(0x12)), (1.0, g(0x1b))]);
    p.grad(Rect::from_min_max(pos2(0.0, PANEL), pos2(w, PANEL + 7.0)), &[(0.0, def.style.bottom), (0.3, g(0x4a)), (1.0, g(0x10))]);
    for x in [EDGE - 4.0, w - EDGE - BLOCK + 2.0] {
        let b = Rect::from_min_max(pos2(x, rail.max.y), pos2(x + BLOCK + 2.0, h - 10.0));
        let fold = b.max.y - 16.0;
        p.grad(Rect::from_min_max(b.min, pos2(b.max.x, fold)), &[(0.0, g(0x0e)), (0.1, g(0x1d)), (1.0, g(0x2b))]);
        p.grad(Rect::from_min_max(pos2(b.min.x, fold), b.max), &[(0.0, g(0x48)), (0.12, g(0x18)), (1.0, g(0x0c))]);
        for (i, x) in [b.min.x + 11.0, b.max.x - 11.0].into_iter().enumerate() { p.screw(pos2(x, fold - 11.0), 0.7 + 1.3 * i as f32) }
    }

    let bend = sh.wheel(0);
    for (i, (r, name)) in l.pads.iter().zip(["b", "~sine", "#"]).enumerate() {
        let pressed = match i { 0 => -bend, 1 => sh.wheel(1), _ => bend }.clamp(0.0, 1.0);
        pad(p, *r, pressed, v.hover == Some(Hit::Pad(i)));
        let at = pos2(r.center().x, r.min.y - 9.0);
        // the flat and the sharp are drawn: the typeface has only the letter and the number sign
        let strokes = |pts: &[(f32, f32)], w: f32| {
            let pts = pts.iter().map(|(x, y)| p.at(at + vec2(*x, *y))).collect();
            p.p.add(Shape::line(pts, Stroke::new(w * p.s, ink)));
        };
        match name {
            "b" => strokes(&[(-2.0, -6.5), (-2.0, 3.6), (1.8, 0.8), (1.8, -1.2), (0.2, -1.8), (-2.0, -0.4)], 1.0),
            "#" => {
                for x in [-1.4, 1.4] { strokes(&[(x, -4.8 - x * 0.3), (x, 4.2 - x * 0.3)], 0.9) }
                for y in [-1.7, 1.5] { strokes(&[(-3.2, y + 0.7), (3.2, y - 0.7)], 1.4) }
            }
            _ => line(p, at, Align2::CENTER_CENTER, name, SIZE, ink),
        }
    }

    for c in &l.controls {
        let _own = p.own(c);
        if sh.learning() == Some(c.index) { p.fill(c.rect, 4.0, AMBER.gamma_multiply(0.45)) }
        let (at, value, ghost, hot) = (c.rect.center(), ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        match c.kind {
            Kind::Switch(names) => switch(p, at, names, value, ghost, hot),
            Kind::Slider(tip, marks) => slider(p, at, tip, marks, value, ghost, hot),
            _ => slider(p, at, ink, &[], value, ghost, hot),
        }
        let half = if matches!(c.kind, Kind::Switch(_)) { SWITCH.y / 2.0 } else { TRAVEL / 2.0 + 9.0 };
        lines(p, at - vec2(0.0, half + 8.0), c.label, true);
    }

    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    let keys = Rect::from_min_max(pos2(EDGE + BLOCK, rail.max.y), pos2(w - EDGE - BLOCK, rail.max.y + 9.0));
    p.grad(keys, &[(0.0, shade(170)), (1.0, shade(0))]);
    // leather over the ends of the case
    for x in [0.0, w - EDGE + 4.0] {
        let r = Rect::from_min_max(pos2(x, PANEL + 8.0), pos2(x + EDGE - 4.0, h));
        p.grad(r, &[(0.0, Color32::from_rgb(0x3a, 0x22, 0x16)), (0.5, Color32::from_rgb(0x56, 0x34, 0x22)), (1.0, Color32::from_rgb(0x2e, 0x1b, 0x12))]);
    }

    // name, lamps and display on the rail
    let y = l.display.center().y;
    let (first, second) = def.name.split_once('-').unwrap_or((def.name, ""));
    let size = 21.0;
    let (a, b) = (p.print_width(&first.to_uppercase(), size), p.print_width(second, size));
    let end = w - EDGE - BLOCK - 8.0;
    p.print(pos2(end - b - 9.0 - a / 2.0, y - 1.0), &first.to_uppercase(), size, ink);
    p.print(pos2(end - b / 2.0, y - 1.0), second, size, ORANGE);
    p.p.text(p.at(pos2(end - a - b - 26.0, y + 1.0)), Align2::RIGHT_CENTER, def.tagline, FontId::new(10.0 * p.s, lettering()), g(0x9a));
    for (x, on, colour, name) in [(450.0, sounding != 0, LED, "GATE"), (516.0, sh.learning().is_some(), AMBER, "LEARN")] {
        p.led(pos2(x, y), on, colour);
        line(p, pos2(x + 11.0, y), Align2::LEFT_CENTER, name, 8.6, g(0x9a));
    }
    display(p, l, ps, sh, v, preset, 0x3c);
}
