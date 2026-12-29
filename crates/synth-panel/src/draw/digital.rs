//! The membrane look: dark brown sheet metal, a printed chart, a band with two sliders, coloured flat buttons with their
//! names above and below, a red number and a small liquid-crystal display; then the keys. Below them a drawer can open,
//! printed the same way, with every value in it.
use super::*;
use crate::deck::{self, Mode, Part};

const W: f32 = 1360.0;
const CHEEK: f32 = 24.0;
/// Where the band with the buttons starts and ends, the keys start, and the case ends.
const BAND: (f32, f32) = (118.0, 274.0);
const KEYS: f32 = 292.0;
const CASE: f32 = 480.0;
/// The middles of the two rows of buttons.
const ROWS: [f32; 2] = [166.0, 232.0];
const BUTTON: Vec2 = vec2(37.0, 17.0);
/// The first of the 32 buttons' left edge, and from one to the next.
const GRID: (f32, f32) = (628.0, 38.0);
const GROUP: f32 = 246.0;
const DISPLAY: Rect = Rect { min: pos2(416.0, 206.0), max: pos2(612.0, 262.0) };
pub const TRAVEL: f32 = 76.0;
pub const VOLUME: (f32, f32) = (72.0, 200.0);
const DATA: (f32, f32) = (134.0, 200.0);

pub(super) const TEAL: Color32 = Color32::from_rgb(0x34, 0xb8, 0xaa);
pub(super) const VIOLET: Color32 = Color32::from_rgb(0x8d, 0x86, 0xcc);
const RED: Color32 = Color32::from_rgb(0xdc, 0x58, 0x58);
const BROWN: Color32 = Color32::from_rgb(0xb8, 0x74, 0x44);
const CREAM: Color32 = Color32::from_rgb(0xe8, 0xe0, 0xcc);
const GLASS: Color32 = Color32::from_rgb(0x9f, 0xa8, 0x8c);

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(CHEEK, 0.0), pos2(w - CHEEK, CASE)),
        keys: Rect::from_min_max(pos2(182.0, KEYS), pos2(w - 74.0, CASE - 9.0)),
        range: (36, 96),
        black_h: 112.0,
        wheels: [70.0, 124.0].map(|x| Rect::from_min_size(pos2(x, 332.0), vec2(18.0, 96.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: DISPLAY,
        effects: Rect::from_min_size(pos2(1246.0, 208.0), vec2(84.0, 22.0)),
        list: Rect::from_min_max(pos2(CHEEK + 6.0, 6.0), pos2(w - CHEEK - 6.0, 200.0)),
    }
}

/// Where the mouse finds a part.
pub fn place(part: Part) -> Rect {
    let button = |x: f32, row: usize| Rect::from_center_size(pos2(x + 0.5 * GRID.1, ROWS[row]), vec2(GRID.1, BUTTON.y));
    match part {
        Part::Key(n) => button(GRID.0 + (n % 16) as f32 * GRID.1, n as usize / 16),
        Part::Store => button(GROUP, 0),
        Part::Load => button(GROUP + GRID.1, 0),
        Part::Save => button(GROUP + 2.0 * GRID.1, 0),
        Part::Operator => button(GROUP + 3.0 * GRID.1, 0),
        Part::Edit => button(GROUP, 1),
        Part::Internal => button(GROUP + GRID.1, 1),
        Part::Cartridge => button(GROUP + 2.0 * GRID.1, 1),
        Part::Function => button(GROUP + 3.0 * GRID.1, 1),
        Part::No => button(160.0, 1),
        Part::Yes => button(160.0 + GRID.1, 1),
        Part::Data => Rect::from_center_size(pos2(DATA.0, DATA.1), vec2(32.0, TRAVEL + 26.0)),
        Part::Drawer => Rect::from_min_size(pos2(1246.0, 240.0), vec2(84.0, 22.0)),
    }
}

/// The room a control placed by its middle takes.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Value => vec2(36.0, 29.0),
        _ => vec2(32.0, TRAVEL + 26.0),
    }
}

fn thin() -> egui::FontFamily { diagram::lettering() }
fn bold() -> egui::FontFamily { moulded::lettering() }

/// Small print; `at` is the middle of the line. Returns its width.
fn small(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) -> f32 {
    p.p.text(p.at(at), a, t, FontId::new(size * p.s, thin()), c).width() / p.s
}
/// Lines that end at this height, or start there.
fn lines(p: &Pen, x: f32, y: f32, t: &str, up: bool, c: Color32) {
    let n = t.split('\n').count() as f32;
    for (i, line) in t.split('\n').enumerate() {
        let y = if up { y - (n - 1.0 - i as f32) * 6.6 } else { y + i as f32 * 6.6 };
        small(p, pos2(x, y), Align2::CENTER_CENTER, line, 6.0, c);
    }
}

/// A slot with a black cap; `v` is where the cap is.
fn slider(p: &Pen, (x, y): (f32, f32), v: f32, ghost: Option<f32>, hot: bool, dim: bool) {
    let slot = Rect::from_center_size(pos2(x, y), vec2(24.0, TRAVEL + 18.0));
    p.fill(slot.expand(1.0).translate(vec2(0.0, 1.0)), 1.0, shine(20));
    p.fill(slot, 1.0, Color32::from_gray(0x07));
    p.fill(Rect::from_center_size(pos2(x, y), vec2(5.0, TRAVEL + 10.0)), 1.0, Color32::BLACK);
    let at = |v: f32| y + TRAVEL * (0.5 - v);
    for i in 0..=20 {
        let long = if i % 10 == 0 { 9.0 } else { 6.0 };
        p.line(pos2(x + 17.0, at(i as f32 / 20.0)), pos2(x + 17.0 + long, at(i as f32 / 20.0)), 0.8, p.ink().gamma_multiply(0.75));
    }
    if let Some(g) = ghost { p.line(pos2(x - 13.0, at(g)), pos2(x + 13.0, at(g)), 2.0, AMBER) }
    let cap = Rect::from_center_size(pos2(x, at(v)), vec2(21.0, 13.0));
    p.shadow(cap, 1.0, 4.0, 6.0, 190);
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.grad(cap, &[(0.0, g(0x5c)), (0.15, g(0x2a)), (0.46, g(0x18)), (0.54, g(0x18)), (0.85, g(0x34)), (1.0, g(0x12))]);
    p.line(pos2(cap.min.x, cap.center().y), pos2(cap.max.x, cap.center().y), 1.3, Color32::from_gray(if dim { 0x80 } else { 0xf0 }));
}

/// A flat printed button. Lit, it glows; pressed, it is darker.
fn button(p: &Pen, r: Rect, c: Color32, lit: bool, hot: bool, down: bool) {
    let r = Rect::from_center_size(r.center(), BUTTON);
    let c = mix(c, Color32::BLACK, if down { 0.35 } else if lit { 0.0 } else { 0.14 });
    let c = if hot || lit { mix(c, Color32::WHITE, if lit { 0.34 } else { 0.12 }) } else { c };
    p.fill(r.translate(vec2(0.0, 1.0)), 1.0, shade(150));
    p.grad(r, &[(0.0, mix(c, Color32::WHITE, 0.10)), (0.12, c), (1.0, mix(c, Color32::BLACK, 0.10))]);
    // the raised edge of the foil over the contact
    p.edge(r.shrink(2.2), 1.0, 0.6, shade(44));
}

/// Seven strokes to a digit.
fn digit(p: &Pen, r: Rect, d: char, on: Color32) {
    let (l, t, w, h) = (r.min.x, r.min.y, r.width(), r.height());
    let ends = [
        (0.0, 0.0, 1.0, 0.0), (1.0, 0.0, 1.0, 0.5), (1.0, 0.5, 1.0, 1.0), (0.0, 1.0, 1.0, 1.0), (0.0, 0.5, 0.0, 1.0), (0.0, 0.0, 0.0, 0.5), (0.0, 0.5, 1.0, 0.5),
    ];
    let lit = match d {
        '0' => 0b0111111, '1' => 0b0000110, '2' => 0b1011011, '3' => 0b1001111, '4' => 0b1100110, '5' => 0b1101101,
        '6' => 0b1111101, '7' => 0b0000111, '8' => 0b1111111, '9' => 0b1101111, '-' => 0b1000000, _ => 0,
    };
    for (i, (x0, y0, x1, y1)) in ends.into_iter().enumerate() {
        let q = |x: f32, y: f32| pos2(l + w * x + (0.5 - y) * 2.4, t + h * y);
        let (a, b) = (q(x0, y0), q(x1, y1));
        let gap = (b - a).normalized() * 1.2;
        p.line(a + gap, b - gap, 2.0, if lit >> i & 1 == 1 { on } else { mix(on, Color32::BLACK, 0.86) });
    }
}

fn display(p: &Pen, number: &str, lines: &[String; 2], open: bool) {
    let d = DISPLAY;
    p.fill(d.expand(1.0).translate(vec2(0.0, 1.0)), 2.0, shine(18));
    p.fill(d, 2.0, Color32::from_rgb(0x12, 0x0d, 0x0c));
    for (i, c) in format!("{number:>2}").chars().take(2).enumerate() {
        digit(p, Rect::from_min_size(pos2(d.min.x + 14.0 + 17.0 * i as f32, d.center().y - 10.0), vec2(9.0, 20.0)), c, Color32::from_rgb(0xff, 0x3c, 0x28));
    }
    let glass = Rect::from_min_max(pos2(d.min.x + 54.0, d.min.y + 10.0), d.max - vec2(8.0, 10.0));
    p.fill(glass.expand(1.5), 1.0, Color32::BLACK);
    p.grad(glass, &[(0.0, mix(GLASS, Color32::BLACK, 0.22)), (0.25, GLASS), (1.0, mix(GLASS, Color32::WHITE, 0.10))]);
    // sixteen characters to a line, each in its own cell
    let cell = (glass.width() - 6.0) / 16.0;
    for (row, text) in lines.iter().enumerate() {
        let y = glass.min.y + glass.height() * (0.29 + 0.43 * row as f32);
        for i in 0..16 {
            let x = glass.min.x + 3.0 + (i as f32 + 0.5) * cell;
            p.fill(Rect::from_center_size(pos2(x, y), vec2(cell - 1.0, 13.0)), 0.0, shade(9));
        }
        for (i, c) in text.chars().take(16).enumerate() {
            let x = glass.min.x + 3.0 + (i as f32 + 0.5) * cell;
            p.p.text(p.at(pos2(x, y)), Align2::CENTER_CENTER, c, FontId::monospace(11.5 * p.s), Color32::from_rgb(0x1c, 0x22, 0x18));
        }
    }
    p.grad(Rect::from_min_size(glass.min, vec2(glass.width(), 5.0)), &[(0.0, shade(70)), (1.0, shade(0))]);
    // it opens the list of voices
    let c = pos2(d.max.x - 13.0, d.max.y - 5.0);
    let up = if open { -1.0 } else { 1.0 };
    let tri = [c + vec2(0.0, 2.0 * up), c + vec2(-3.5, -2.0 * up), c + vec2(3.5, -2.0 * up)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, p.ink().gamma_multiply(0.8), Stroke::NONE));
}

/// A box with a value; the `keyed` look's drawer has them too.
pub(super) fn value(p: &Pen, c: &Placed, text: &str, share: f32, ghost: Option<f32>, hot: bool) {
    let r = c.rect;
    let label = c.label.to_uppercase();
    let wide = p.p.layout_no_wrap(label.clone(), FontId::new(6.6 * p.s, thin()), p.ink()).size().x / p.s;
    small(p, pos2(r.center().x, r.min.y + 5.0), Align2::CENTER_CENTER, &label, 6.6f32.min(6.6 * (r.width() - 2.0) / wide.max(1.0)), p.ink());
    let b = Rect::from_min_max(pos2(r.min.x + 1.5, r.min.y + 10.5), pos2(r.max.x - 1.5, r.max.y - 2.0));
    p.fill(b.translate(vec2(0.0, 0.8)), 2.0, shine(18));
    p.fill(b, 2.0, if hot { Color32::from_rgb(0x2c, 0x33, 0x2e) } else { Color32::from_rgb(0x12, 0x14, 0x12) });
    // how far up its range the value is
    p.fill(Rect::from_min_max(pos2(b.min.x, b.max.y - 2.0), pos2(b.min.x + b.width() * share, b.max.y)), 0.0, c.accent);
    if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(b.min.x + b.width() * g, b.max.y - 1.5), vec2(2.0, 5.0)), 0.0, AMBER) }
    let font = |size: f32| FontId::new(size * p.s, bold());
    let wide = p.p.layout_no_wrap(text.into(), font(9.5), CREAM).size().x / p.s;
    p.p.text(p.at(b.center() - vec2(0.0, 0.8)), Align2::CENTER_CENTER, text, font(9.5f32.min(9.5 * (b.width() - 3.0) / wide)), CREAM);
}

/// Grained sheet metal.
fn metal(p: &Pen, r: Rect, top: Color32, bottom: Color32, seed: u32) {
    p.grad(r, &[(0.0, top), (1.0, bottom)]);
    let mut rnd = synth_noise(seed);
    for _ in 0..(r.area() / 90.0) as usize {
        let at = r.min + vec2(rnd() * r.width(), rnd() * r.height());
        let c = if rnd() > 0.5 { shine(3) } else { shade(20) };
        p.line(at, at + vec2(0.8, 0.0), 0.8, c);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, m: &deck::Membrane, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) {
    let ink = p.ink();
    let d = &v.deck;
    let (top, bottom) = (def.style.top, def.style.bottom);
    metal(p, Rect::from_min_max(pos2(CHEEK, 0.0), pos2(W - CHEEK, BAND.0)), top, bottom, 11);
    metal(p, Rect::from_min_max(pos2(CHEEK, BAND.0), pos2(W - CHEEK, BAND.1)), mix(top, Color32::WHITE, 0.02), bottom, 12);
    p.line(pos2(CHEEK, BAND.0), pos2(W - CHEEK, BAND.0), 1.2, shade(190));
    p.line(pos2(CHEEK, BAND.0 + 1.4), pos2(W - CHEEK, BAND.0 + 1.4), 1.0, shine(34));

    // the nameplate, cut into stripes
    let name = pos2(CHEEK + 34.0, 60.0);
    let r = p.p.text(p.at(name), Align2::LEFT_CENTER, def.name.to_uppercase(), FontId::new(37.0 * p.s, lettering()), Color32::from_rgb(0xcf, 0xc8, 0xbc));
    let (x0, x1, y0, y1) = (r.min.x / p.s, r.max.x / p.s, r.min.y / p.s, r.max.y / p.s);
    let stripes = ((y1 - y0) / 3.6) as usize;
    for i in 0..stripes {
        let y = y0 + (i as f32 + 0.5) * 3.6;
        p.line(pos2(x0, y), pos2(x1, y), 1.05, mix(top, bottom, y / BAND.0));
    }
    small(p, pos2(x0 + 1.0, y1 - 2.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 7.6, ink.gamma_multiply(0.85));
    let chart = Rect::from_min_max(pos2(GRID.0, 10.0), pos2(W - CHEEK - 8.0, BAND.0 - 8.0));
    (m.chart)(&figure::Sketch { pen: p, ps, rect: chart, readings: sh.readings() });

    // sliders
    let param = d.param(m);
    for (x, name) in [(VOLUME.0, "VOLUME"), (DATA.0, "DATA ENTRY")] { small(p, pos2(x, 139.0), Align2::CENTER_CENTER, name, 6.6, ink); }
    for (t, y) in [("MAX", VOLUME.1 - TRAVEL / 2.0), ("MIN", VOLUME.1 + TRAVEL / 2.0)] { small(p, pos2(VOLUME.0 + 28.0, y), Align2::LEFT_CENTER, t, 5.4, ink); }
    let hot = |part: Part| v.hover == Some(Hit::Deck(part));
    let down = |part: Part| v.drag.as_ref().is_some_and(|d| d.hit == Hit::Deck(part));
    slider(p, DATA, param.map_or(0.0, |i| ps[i].value()), None, hot(Part::Data) && param.is_some(), param.is_none());

    // the buttons left of the display
    let put = |part: Part, c, lit| button(p, place(part), c, lit, hot(part), down(part));
    let mid = |part: Part| place(part).center();
    put(Part::Store, RED, d.armed);
    put(Part::Load, TEAL, false);
    put(Part::Save, TEAL, false);
    put(Part::Operator, VIOLET, false);
    put(Part::Edit, VIOLET, d.mode == Mode::Edit);
    put(Part::Internal, TEAL, d.mode == Mode::Play && !d.cartridge);
    put(Part::Cartridge, TEAL, d.mode == Mode::Play && d.cartridge);
    put(Part::Function, BROWN, d.mode == Mode::Function);
    put(Part::No, TEAL, false);
    put(Part::Yes, TEAL, false);
    for (part, t) in [
        (Part::Store, "STORE"), (Part::Load, "LOAD"), (Part::Save, "SAVE"), (Part::Operator, "OPERATOR\nSELECT"), (Part::Edit, "EDIT/\nCOMPARE"),
        (Part::Internal, "INTERNAL"), (Part::Cartridge, "CARTRIDGE"), (Part::Function, "FUNCTION"), (Part::No, "NO"), (Part::Yes, "YES"),
    ] { lines(p, mid(part).x, mid(part).y - 14.0, t, true, ink) }
    for (part, t) in [(Part::No, "-1"), (Part::Yes, "+1")] { lines(p, mid(part).x, mid(part).y + 14.0, t, false, ink) }
    for (row, t) in [(0, "CARTRIDGE FILE"), (1, "MEMORY SELECT")] {
        let x = GROUP + 2.0 * GRID.1;
        small(p, pos2(x, ROWS[row] - 24.0), Align2::CENTER_CENTER, t, 6.0, ink);
        p.line(pos2(x - GRID.1 + 2.0, ROWS[row] - 20.0), pos2(x + GRID.1 - 2.0, ROWS[row] - 20.0), 0.7, ink);
    }
    let play = Rect::from_min_size(pos2(GROUP + GRID.1 + 0.5, ROWS[1] + 10.0), vec2(2.0 * GRID.1 - 1.0, 9.0));
    p.fill(play, 1.0, CREAM);
    small(p, play.center(), Align2::CENTER_CENTER, "PLAY", 6.0, DARK);

    // the 32
    for (word, dy, group, names, up) in [
        (&m.edit, -14.0, m.edit_groups, VIOLET, true), (&m.function, 14.0, m.function_groups, BROWN, false),
    ] {
        let ink = mix(names, Color32::WHITE, 0.18);
        for n in 0..32 {
            let c = mid(Part::Key(n as u8));
            lines(p, c.x, c.y + dy, word[n], up, ink);
        }
        for (a, b, name) in group {
            let (a, b) = (place(Part::Key(*a as u8)), place(Part::Key(*b as u8)));
            let lines = (0..32).filter(|n| { let c = mid(Part::Key(*n as u8)); c.y == a.center().y && c.x > a.min.x && c.x < b.max.x })
                .map(|n| word[n].split('\n').count()).max().unwrap_or(1) as f32;
            let y = a.center().y + if up { -14.0 - lines * 6.6 + 2.2 } else { 14.0 + lines * 6.6 - 2.2 };
            p.line(pos2(a.min.x + 2.0, y), pos2(b.max.x - 2.0, y), 0.7, ink);
            let y = y + if up { -4.6 } else { 4.8 };
            small(p, pos2(a.min.x + 3.0, y), Align2::LEFT_CENTER, name, 6.0, ink);
        }
    }
    for n in 0..32u8 {
        let part = Part::Key(n);
        let list = |f| (m.pick)(n as usize, f, d.operator);
        let lit = match d.mode {
            Mode::Play => { let at = preset_at(library, preset); at == Some((d.cartridge, n as usize)) }
            Mode::Edit if (n as usize) < m.toggles => list(false).first().is_some_and(|i| ps[*i].value() > 0.5),
            _ => d.picked.is_some_and(|x| x.0 == n),
        };
        put(part, TEAL, lit);
        small(p, place(part).center(), Align2::CENTER_CENTER, &(n + 1).to_string(), 7.4, Color32::from_rgb(0x10, 0x30, 0x2c));
    }

    let (number, text) = deck::display(m, ps, sh, v, preset, library);
    display(p, &number, &text, v.list);

    // the cartridge, if there is one, sits in its slot
    let slot = Rect::from_center_size(pos2(1288.0, ROWS[0]), vec2(78.0, 22.0));
    p.fill(slot.expand(1.0).translate(vec2(0.0, 1.0)), 1.0, shine(24));
    p.fill(slot, 1.0, Color32::from_gray(0x06));
    if library.all().len() > library.own().len() {
        let c = slot.shrink2(vec2(3.0, 3.0));
        p.grad(c, &[(0.0, Color32::from_gray(0x48)), (0.2, Color32::from_gray(0x2c)), (1.0, Color32::from_gray(0x1c))]);
        p.fill(c.shrink2(vec2(8.0, 3.5)), 1.0, TEAL);
        small(p, c.center(), Align2::CENTER_CENTER, "32 VOICES", 6.4, DARK);
    }
    small(p, pos2(1288.0, ROWS[0] - 19.0), Align2::CENTER_CENTER, "CARTRIDGE", 6.0, ink);

    // the drawer's button, like the one for the effects
    let open = l.size.y > def.size.1 as f32;
    let r = place(Part::Drawer);
    let g = |x: u8| Color32::from_gray(x + if hot(Part::Drawer) { 0x14 } else { 0 });
    p.fill(r.translate(vec2(0.0, 1.2)), 4.0, shade(200));
    p.grad(r.shrink2(vec2(2.0, 0.0)), &[(0.0, g(if open { 0x20 } else { 0x44 })), (1.0, g(if open { 0x30 } else { 0x1c }))]);
    p.edge(r, 4.0, 2.0, g(0x12));
    p.text(r.center() + vec2(6.0, 0.0), Align2::CENTER_CENTER, "EDITOR", 9.5, CREAM);
    let c = pos2(r.min.x + 14.0, r.center().y);
    let up = if open { -1.0 } else { 1.0 };
    let tri = [c + vec2(0.0, 3.0 * up), c + vec2(-4.5, -3.0 * up), c + vec2(4.5, -3.0 * up)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, CREAM, Stroke::NONE));

    // the rail, the wheels and the keys
    let rail = Rect::from_min_max(pos2(CHEEK, BAND.1), pos2(W - CHEEK, KEYS - 5.0));
    p.grad(rail, &[(0.0, shade(255)), (0.12, mix(top, Color32::WHITE, 0.22)), (0.3, top), (1.0, mix(bottom, Color32::BLACK, 0.4))]);
    p.fill(Rect::from_min_max(pos2(CHEEK, KEYS - 5.0), pos2(W - CHEEK, CASE)), 0.0, Color32::from_rgb(0x0b, 0x0a, 0x09));
    let block = Rect::from_min_max(pos2(CHEEK, KEYS - 5.0), pos2(l.keys[0].1.min.x - 3.0, CASE));
    metal(p, block, mix(top, Color32::BLACK, 0.25), bottom, 13);
    metal(p, Rect::from_min_max(pos2(W - 72.0, KEYS - 5.0), pos2(W - CHEEK, CASE)), mix(top, Color32::BLACK, 0.25), bottom, 14);
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, b) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, *b, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(l.keys[0].1.min.x, KEYS - 5.0), vec2(W - 72.0 - l.keys[0].1.min.x, 11.0)), &[(0.0, shade(210)), (1.0, shade(0))]);
    for (i, (r, name)) in l.wheels.iter().zip(["PITCH", "MODULATION"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        small(p, pos2(r.center().x + 5.0, r.min.y - 21.0), Align2::CENTER_CENTER, name, 6.4, ink);
        // a printed wedge: both ways for pitch, upwards for modulation
        let (x, a, b, c) = (r.max.x + 11.0, r.min.y + 2.0, r.center().y, r.max.y - 2.0);
        let wedge = |a: f32, b: f32| p.p.add(Shape::convex_polygon([pos2(x - 2.5, a), pos2(x + 2.5, a), pos2(x, b)].map(|q| p.at(q)).to_vec(), ink.gamma_multiply(0.8), Stroke::NONE));
        if i == 0 { wedge(a, b); wedge(c, b); } else { wedge(a, c); }
        let words = if i == 0 { ["UP", "DOWN"] } else { ["MAX", "MIN"] };
        for (t, y) in [(words[0], a - 7.0), (words[1], c + 7.0)] { small(p, pos2(x, y), Align2::CENTER_CENTER, t, 5.4, ink); }
    }

    if open {
        let r = Rect::from_min_max(pos2(0.0, CASE), pos2(W, l.size.y));
        metal(p, r, mix(top, Color32::BLACK, 0.12), mix(bottom, Color32::BLACK, 0.12), 15);
        p.grad(Rect::from_min_size(r.min, vec2(W, 10.0)), &[(0.0, shade(230)), (1.0, shade(0))]);
        for (r, title, accent) in l.sections.iter().filter(|s| !s.1.is_empty()) {
            p.fill(r.translate(vec2(0.0, 1.0)), 3.0, shine(12));
            p.fill(*r, 3.0, mix(bottom, Color32::BLACK, 0.22));
            p.edge(*r, 3.0, 0.8, accent.gamma_multiply(0.7));
            p.p.text(p.at(r.min + vec2(8.0, 10.0)), Align2::LEFT_CENTER, title, FontId::new(8.6 * p.s, bold()), mix(*accent, Color32::WHITE, 0.25));
        }
        for (x, y, t) in &l.prints { small(p, pos2(*x, *y), Align2::LEFT_CENTER, t, 7.0, ink); }
        for (rect, draw) in &l.figures { draw(&figure::Sketch { pen: p, ps, rect: *rect, readings: sh.readings() }) }
    }
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect, 3.0, AMBER.gamma_multiply(0.5)) }
        if c.kind == Kind::Value {
            value(p, c, &q.text(q.value()), q.value(), sh.ghost(c.index), hot);
        } else {
            slider(p, (c.x, c.rect.center().y), q.value(), sh.ghost(c.index), hot, false);
        }
    }

    for (x, inner) in [(0.0, CHEEK), (W - CHEEK, W - CHEEK)] {
        let r = Rect::from_min_size(pos2(x, 0.0), vec2(CHEEK, CASE));
        p.grad(r, &[(0.0, mix(top, Color32::BLACK, 0.35)), (0.02, mix(top, Color32::WHITE, 0.10)), (1.0, mix(bottom, Color32::BLACK, 0.45))]);
        p.line(pos2(inner, 0.0), pos2(inner, CASE), 1.4, shade(170));
    }
    for (i, at) in [pos2(CHEEK + 12.0, 16.0), pos2(W - CHEEK - 12.0, 132.0), pos2(CHEEK + 12.0, BAND.1 - 12.0)].into_iter().enumerate() {
        p.disc(at, 3.6, Color32::from_gray(0x4a), Color32::from_gray(0x14));
        let t = vec2((i as f32 * 1.3).cos(), (i as f32 * 1.3).sin()) * 2.2;
        p.line(at - t, at + t, 1.0, Color32::BLACK);
    }
}

/// Which button plays this preset: whether the cartridge's, and its number.
fn preset_at(library: &Library, name: &str) -> Option<(bool, usize)> {
    let own = library.own().len();
    let i = library.all().iter().position(|p| p.name == name)?;
    if i >= own { Some((true, i - own)) } else { Some((false, i.checked_sub(1)?)) }
}
