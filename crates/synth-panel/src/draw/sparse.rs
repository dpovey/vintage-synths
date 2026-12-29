//! The sparse look: a black plastic case with a ribbed grille along its back, a dark band with a small display and thin grey buttons under
//! small white print, blue lines and a blue name, a joystick in a square well, and printed diagrams at the right. A drawer below the keys
//! has every setting.
use super::*;
use crate::menu::{self, Book, Menu, Part};

const W: f32 = 1360.0;
const SIDE: f32 = 20.0;
/// The grille ends, the band starts and ends, the keys start, and the case ends.
const GRILLE: f32 = 32.0;
const BAND: (f32, f32) = (58.0, 218.0);
const KEYS: f32 = 246.0;
const CASE: f32 = 482.0;
const LCD: Rect = Rect { min: pos2(454.0, 80.0), max: pos2(810.0, 124.0) };
/// The rows of the buttons right of the display, the row under it, and the one at the foot.
const ROWS: [f32; 4] = [88.0, 113.0, 138.0, 163.0];
const UNDER: f32 = 158.0;
const FOOT: f32 = 197.0;
const BUTTON: Vec2 = vec2(27.0, 8.5);
const CARD: Rect = Rect { min: pos2(168.0, 5.0), max: pos2(236.0, 45.0) };
pub const STICK: (f32, f32) = (326.0, 124.0);
pub const VOLUME: (f32, f32) = (58.0, 312.0);
pub const SWITCHES: [(f32, f32); 3] = [(118.0, 284.0), (118.0, 312.0), (118.0, 340.0)];
pub const TRAVEL: f32 = 60.0;

const BLUE: Color32 = Color32::from_rgb(0x6c, 0x96, 0xff);
const RED: Color32 = Color32::from_rgb(0xff, 0x5a, 0x50);
const GLASS: Color32 = Color32::from_rgb(0x9c, 0xae, 0x5e);

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(SIDE, 0.0), pos2(w - SIDE, CASE)),
        keys: Rect::from_min_max(pos2(156.0, KEYS), pos2(w - 36.0, CASE - 8.0)),
        range: (36, 96),
        black_h: 138.0,
        wheels: Vec::new(),
        bender: Some(Rect::from_center_size(pos2(86.0, 428.0), vec2(112.0, 50.0))),
        pads: Vec::new(),
        display: LCD,
        effects: Rect::from_min_size(pos2(1246.0, 35.0), vec2(84.0, 20.0)),
        // over the display: the effects write their values themselves
        list: Rect::from_min_max(pos2(SIDE + 6.0, BAND.0 + 2.0), pos2(w - SIDE - 6.0, KEYS - 6.0)),
    }
}

/// Where the mouse finds a part.
pub fn place(part: Part) -> Rect {
    let button = |x: f32, y: f32, wide: f32| Rect::from_center_size(pos2(x, y - 3.0), vec2(wide, 20.0));
    match part {
        Part::Tone(n) => button(406.0, ROWS[n as usize], 44.0),
        Part::Drawer => button(406.0, ROWS[2], 44.0),
        Part::Init => button(406.0, ROWS[3], 44.0),
        Part::Tune => button(326.0, FOOT, 48.0),
        Part::Internal => button(384.0, FOOT, 38.0),
        Part::Card => button(424.0, FOOT, 38.0),
        Part::Quick(n) => button(under(n as usize), UNDER, 48.0),
        Part::Edit(n) => button(under(n as usize + 4), UNDER, 48.0),
        Part::Bank(n) => button(LCD.min.x + 44.5 * (n as f32 + 0.5), FOOT, 44.0),
        Part::Number(n) => button(842.0 + 34.4 * n as f32, FOOT, 34.0),
        Part::Compare => button(856.0, ROWS[0], 56.0),
        Part::Copy => button(856.0, ROWS[1], 56.0),
        Part::Undo => button(856.0, ROWS[2], 56.0),
        Part::Exit => button(856.0, ROWS[3], 56.0),
        Part::Transfer => button(924.0, ROWS[0], 62.0),
        Part::Write => button(924.0, ROWS[1], 62.0),
        Part::Up => button(924.0, ROWS[2], 62.0),
        Part::Down => button(924.0, ROWS[3], 62.0),
        Part::Digit(0) => button(1036.0, ROWS[3], 40.0),
        Part::Digit(n) => button(994.0 + 42.0 * ((n - 1) % 3) as f32, ROWS[2 - (n as usize - 1) / 3], 40.0),
        Part::Sign => button(994.0, ROWS[3], 40.0),
        Part::Enter => button(1078.0, ROWS[3], 40.0),
        Part::Screen(n) => Rect::from_min_size(LCD.min + vec2(n as f32 * LCD.width() / 4.0, 0.0), vec2(LCD.width() / 4.0, LCD.height())),
    }
}
fn under(n: usize) -> f32 {
    LCD.min.x + LCD.width() / 7.0 * (n as f32 + 0.5)
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Value => vec2(35.0, 29.0),
        Kind::Field(w) => vec2(w, 29.0),
        Kind::Stick(_) => vec2(60.0, 60.0),
        Kind::Button => vec2(60.0, 26.0),
        _ => vec2(34.0, TRAVEL + 26.0),
    }
}

fn small(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) -> f32 {
    p.p.text(p.at(at), a, t, FontId::new(size * p.s, diagram::lettering()), c).width() / p.s
}
/// Lines that end at this height.
fn above(p: &Pen, x: f32, y: f32, t: &str, c: Color32) {
    let n = t.split('\n').count();
    for (i, line) in t.split('\n').enumerate() { small(p, pos2(x, y - 7.0 * (n - 1 - i) as f32), Align2::CENTER_CENTER, line, 6.8, c); }
}

/// A thin grey key, with a red light at its end if it has one.
fn button(p: &Pen, r: Rect, hot: bool, down: bool, lit: Option<bool>) {
    let r = Rect::from_center_size(pos2(r.center().x, r.center().y + 3.0), BUTTON);
    p.fill(r.expand(1.4), 1.6, Color32::from_gray(0x04));
    let g = |x: u8| Color32::from_gray(x + if hot { 0x1c } else { 0 } - if down { 0x18 } else { 0 });
    p.grad(r, &[(0.0, g(0x74)), (0.25, g(0x5a)), (0.8, g(0x42)), (1.0, g(0x2a))]);
    if let Some(on) = lit {
        let l = Rect::from_center_size(r.center() + vec2(BUTTON.x / 2.0 - 5.0, 0.0), vec2(6.0, 3.4));
        if on { p.fill(l.expand(2.6), 3.0, RED.gamma_multiply(0.35)) }
        p.fill(l, 1.0, if on { mix(RED, Color32::WHITE, 0.2) } else { Color32::from_rgb(0x38, 0x12, 0x10) });
    }
}

fn lcd(p: &Pen, lines: &[String; 2], cursor: Option<(usize, usize)>) {
    p.fill(LCD.expand2(vec2(12.0, 11.0)), 2.0, Color32::from_gray(0x04));
    p.edge(LCD.expand2(vec2(12.0, 11.0)), 2.0, 0.8, shine(26));
    p.grad(LCD, &[(0.0, mix(GLASS, Color32::BLACK, 0.25)), (0.25, GLASS), (1.0, mix(GLASS, Color32::WHITE, 0.10))]);
    let cell = (LCD.width() - 8.0) / 40.0;
    let ink = Color32::from_rgb(0x16, 0x1c, 0x0c);
    for (row, line) in lines.iter().enumerate() {
        let y = LCD.min.y + LCD.height() * (0.28 + 0.44 * row as f32);
        let mut line = line.chars();
        for i in 0..40 {
            let x = LCD.min.x + 4.0 + (i as f32 + 0.5) * cell;
            p.fill(Rect::from_center_size(pos2(x, y), vec2(cell - 1.0, 16.0)), 0.0, shade(9));
            if let Some(c) = line.next() { p.p.text(p.at(pos2(x, y)), Align2::CENTER_CENTER, c, FontId::monospace(13.4 * p.s), ink); }
        }
        if let Some((from, n)) = cursor.filter(|_| row == 1) {
            p.fill(Rect::from_min_size(pos2(LCD.min.x + 4.0 + from as f32 * cell, y + 8.0), vec2(n as f32 * cell - 1.0, 1.8)), 0.0, ink);
        }
    }
    p.grad(Rect::from_min_size(LCD.min, vec2(LCD.width(), 5.0)), &[(0.0, shade(80)), (1.0, shade(0))]);
}

fn slider(p: &Pen, (x, y): (f32, f32), v: f32, ghost: Option<f32>, hot: bool) {
    let slot = Rect::from_center_size(pos2(x, y), vec2(7.0, TRAVEL + 14.0));
    let at = |v: f32| y + TRAVEL * (0.5 - v);
    for i in 0..=10 {
        for side in [-1.0, 1.0] { p.line(pos2(x + side * 11.0, at(i as f32 / 10.0)), pos2(x + side * if i % 5 == 0 { 16.0 } else { 14.0 }, at(i as f32 / 10.0)), 0.8, p.ink().gamma_multiply(0.75)) }
    }
    p.fill(slot.expand(0.8).translate(vec2(0.0, 0.8)), 1.0, shine(26));
    p.fill(slot, 1.0, Color32::BLACK);
    if let Some(g) = ghost { p.line(pos2(x - 13.0, at(g)), pos2(x + 13.0, at(g)), 2.0, AMBER) }
    let cap = Rect::from_center_size(pos2(x, at(v)), vec2(19.0, 11.0));
    p.shadow(cap, 1.0, 3.0, 5.0, 190);
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.grad(cap, &[(0.0, g(0x66)), (0.2, g(0x34)), (0.46, g(0x20)), (0.85, g(0x3a)), (1.0, g(0x14))]);
    p.line(pos2(cap.min.x, cap.center().y), pos2(cap.max.x, cap.center().y), 1.3, Color32::from_gray(0xf0));
}

fn stick(p: &Pen, m: Pos2, x: f32, y: f32, hot: bool) {
    let well = Rect::from_center_size(m, Vec2::splat(56.0));
    p.fill(well, 3.0, Color32::from_gray(0x2c));
    p.edge(well, 3.0, 1.0, Color32::from_gray(0x4c));
    p.disc(m, 24.0, Color32::from_gray(0x05), Color32::from_gray(0x24));
    let g = |x: u8| Color32::from_gray(x + if hot { 0x16 } else { 0 });
    let to = m + vec2(2.0 * x - 1.0, 1.0 - 2.0 * y) * 13.0;
    for i in 0..=8 { let t = i as f32 / 8.0; p.disc(m + (to - m) * t, 14.0 - 3.0 * t, g(0x1a), g(0x0a)) }
    p.shadow(Rect::from_center_size(to + vec2(1.0, 2.0), Vec2::splat(20.0)), 10.0, 2.0, 5.0, 170);
    p.disc(to, 10.5, g(0x5c), g(0x14));
    p.disc(to, 7.5, g(0x20), g(0x3c));
    for (d, t) in [(vec2(0.0, -1.0), "U"), (vec2(0.0, 1.0), "L"), (vec2(-1.0, 0.0), "1"), (vec2(1.0, 0.0), "2")] {
        let tip = m + d * 41.0;
        p.p.add(Shape::convex_polygon([tip, tip - d * 7.0 + d.rot90() * 5.0, tip - d * 7.0 - d.rot90() * 5.0].map(|q| p.at(q)).to_vec(), p.ink(), Stroke::NONE));
        small(p, tip + d * if d.y == 0.0 { 6.5 } else { 6.0 }, Align2::CENTER_CENTER, t, 7.4, p.ink());
    }
}

/// The lever left of the keys: sideways bends the pitch, a push away from you brings in the modulation.
fn bender(p: &Pen, r: Rect, pitch: f32, modulation: f32, hot: bool) {
    let c = r.center();
    let well = Rect::from_center_size(c, vec2(100.0, 24.0));
    p.fill(well.expand(1.4).translate(vec2(0.0, 1.0)), 5.0, shine(22));
    p.grad(well, &[(0.0, Color32::BLACK), (0.5, Color32::from_gray(0x18)), (1.0, Color32::from_gray(0x08))]);
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    let lever = Rect::from_center_size(c + vec2(pitch * moulded::BEND, 1.0 - 7.0 * modulation), vec2(28.0, 17.0));
    p.shadow(lever, 7.0, 4.0, 7.0, 190);
    p.fill(lever, 7.0, g(0x14));
    p.grad(lever.shrink2(vec2(5.0, 2.5)), &[(0.0, g(0x64)), (0.3, g(0x3c)), (1.0, g(0x1c))]);
    let ink = p.ink();
    small(p, pos2(c.x, well.max.y + 10.0), Align2::CENTER_CENTER, "BENDER", 6.8, ink);
    small(p, pos2(c.x, well.min.y - 16.0), Align2::CENTER_CENTER, "MODULATION", 6.8, ink);
    let arrow = |tip: Pos2, d: Vec2| p.p.add(Shape::convex_polygon([tip, tip - d * 5.0 + d.rot90() * 2.6, tip - d * 5.0 - d.rot90() * 2.6].map(|q| p.at(q)).to_vec(), ink, Stroke::NONE));
    arrow(pos2(well.min.x + 2.0, well.max.y + 10.0), vec2(-1.0, 0.0));
    arrow(pos2(well.max.x - 2.0, well.max.y + 10.0), vec2(1.0, 0.0));
    arrow(pos2(c.x, well.min.y - 10.0), vec2(0.0, -1.0));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, m: &Menu, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library) {
    let ink = p.ink();
    let (desk, d) = (&v.menu, &v.deck);
    let open = l.size.y > CASE;
    let g = Color32::from_gray;

    // the grille with the card's slot, and the case in front of it
    p.fill(Rect::from_min_max(Pos2::ZERO, pos2(W, CASE)), 0.0, g(0x12));
    p.fill(Rect::from_min_max(pos2(SIDE, 0.0), pos2(W - SIDE, GRILLE)), 0.0, g(0x0a));
    for i in 0..6 {
        let y = 3.0 + 4.8 * i as f32;
        p.grad(Rect::from_min_size(pos2(SIDE + 8.0, y), vec2(W - 2.0 * SIDE - 16.0, 3.4)), &[(0.0, g(0x44)), (0.5, g(0x26)), (1.0, g(0x10))]);
    }
    p.grad(Rect::from_min_max(pos2(0.0, GRILLE), pos2(W, CASE)), &[(0.0, g(0x36)), (0.02, g(0x26)), (0.4, g(0x1f)), (1.0, g(0x18))]);
    let filled = library.all().len() > library.own().len();
    p.fill(CARD.expand(2.0), 2.0, g(0x05));
    if filled {
        p.grad(CARD, &[(0.0, g(0xb8)), (0.5, g(0x9c)), (0.52, g(0x34)), (1.0, g(0x28))]);
        small(p, CARD.center() + vec2(0.0, 10.0), Align2::CENTER_CENTER, "64 PATCHES", 7.4, BLUE);
    } else {
        p.grad(CARD, &[(0.0, g(0x08)), (1.0, g(0x18))]);
        p.line(pos2(CARD.min.x + 4.0, CARD.max.y - 5.0), pos2(CARD.max.x - 4.0, CARD.max.y - 5.0), 2.0, Color32::BLACK);
    }
    small(p, pos2(CARD.max.x + 8.0, 45.0), Align2::LEFT_CENTER, "MEMORY CARD", 6.8, ink);

    let band = Rect::from_min_max(pos2(SIDE, BAND.0), pos2(W - SIDE, BAND.1));
    p.fill(band.expand(1.0).translate(vec2(0.0, 1.0)), 1.0, shine(22));
    p.grad(band, &[(0.0, def.style.top), (1.0, def.style.bottom)]);

    let name = p.p.text(p.at(pos2(SIDE + 18.0, 98.0)), Align2::LEFT_CENTER, def.name.to_uppercase(), FontId::new(29.0 * p.s, lettering()), BLUE);
    p.p.text(name.min, Align2::LEFT_TOP, def.name.to_uppercase(), FontId::new(29.0 * p.s, lettering()), BLUE);
    small(p, pos2(SIDE + 20.0, 126.0), Align2::LEFT_CENTER, &def.tagline.to_uppercase(), 8.4, BLUE);

    let hot = |part: Part| v.hover == Some(Hit::Menu(part));
    let down = |part: Part| v.drag.as_ref().is_some_and(|d| d.hit == Hit::Menu(part));
    let put = |part: Part, lit: Option<bool>| button(p, place(part), hot(part), down(part), lit);
    let label = |part: Part, t: &str, c: Color32| { let r = place(part).center(); above(p, r.x, r.y - 6.5, t, c) };
    let edited = ps[m.edit].plain() > 0.5;
    let playing = desk.book == Book::Play;
    for (part, t, lit) in [
        (Part::Tone(0), "UPPER", Some(!edited)), (Part::Tone(1), "LOWER", Some(edited)), (Part::Drawer, "EDITOR", Some(open)), (Part::Init, "INIT", None),
        (Part::Tune, "TUNE/FUNCTION", None), (Part::Internal, "INTERNAL", Some(!d.cartridge)), (Part::Card, "CARD", Some(d.cartridge)),
        (Part::Quick(0), "TONE\nDETUNE", None), (Part::Quick(1), "KEY\nMODE", None), (Part::Quick(2), "SPLIT\nPOINT", None), (Part::Quick(3), "TONE\nBALANCE", None),
        (Part::Edit(0), "L-TONE\nEDIT", Some(desk.book == Book::Lower)), (Part::Edit(1), "U-TONE\nEDIT", Some(desk.book == Book::Upper)), (Part::Edit(2), "PATCH\nEDIT", Some(desk.book == Book::Patch)),
        (Part::Compare, "COMPARE", Some(d.edited.is_some())), (Part::Copy, "COPY", None), (Part::Undo, "UNDO", None), (Part::Exit, "EXIT", None),
        (Part::Up, "INCREMENT", None), (Part::Down, "DECREMENT", None),
    ] {
        put(part, lit);
        label(part, t, ink);
    }
    for (part, t, lit) in [(Part::Transfer, "DATA TRANSFER", desk.transfer), (Part::Write, "WRITE", d.armed)] {
        put(part, Some(lit));
        label(part, t, RED);
    }
    for n in 0..10 { put(Part::Digit(n), None); label(Part::Digit(n), &n.to_string(), ink) }
    put(Part::Sign, None);
    label(Part::Sign, "+/-", RED);
    put(Part::Enter, None);
    label(Part::Enter, "ENTER", RED);
    // UPPER and LOWER belong together
    let (a, b) = (place(Part::Tone(0)), place(Part::Tone(1)));
    let x = a.min.x - 2.0;
    p.p.add(Shape::line([pos2(x + 4.0, a.center().y + 3.0), pos2(x, a.center().y + 3.0), pos2(x, b.center().y + 3.0), pos2(x + 4.0, b.center().y + 3.0)].map(|q| p.at(q)).to_vec(), Stroke::new(0.8 * p.s, ink)));

    // banks and numbers, which are groups and pages while something is edited
    let here = menu::whose(library, preset).filter(|w| w.0 == d.cartridge);
    let (page, pages) = desk.pages(m);
    for (part, name, second) in [(Part::Bank as fn(u8) -> Part, "PATCH BANK", "GROUP"), (Part::Number, "PATCH NUMBER", "PAGE")] {
        let (from, to) = (place(part(0)).min.x + 2.0, place(part(7)).max.x - 2.0);
        let mid = (from + to) / 2.0;
        let half = small(p, pos2(mid, FOOT - 24.0), Align2::CENTER_CENTER, name, 6.8, BLUE) / 2.0 + 4.0;
        for (a, b) in [(from, mid - half), (mid + half, to)] { p.line(pos2(a, FOOT - 24.0), pos2(b, FOOT - 24.0), 0.9, BLUE) }
        for n in 0..8u8 {
            let k = n as usize;
            let lit = if second == "GROUP" {
                if playing { desk.bank.map_or(here.is_some_and(|h| h.1 / 8 == k), |b| b == k) } else { desk.group == k }
            } else if playing { desk.bank.is_none() && here.is_some_and(|h| h.1 % 8 == k) } else { page == k && k < pages };
            put(part(n), Some(lit));
            label(part(n), &(n + 1).to_string(), ink);
        }
        if second == "GROUP" {
            for n in 0..8u8 { small(p, pos2(place(part(n)).center().x, FOOT + 11.5), Align2::CENTER_CENTER, m.groups[n as usize], 6.4, BLUE); }
        } else { small(p, pos2(mid, FOOT + 11.5), Align2::CENTER_CENTER, "PAGE", 6.4, BLUE); }
    }

    let (lines, cursor) = menu::display(m, ps, sh, v, preset, library);
    lcd(p, &lines, cursor);
    let chart = Rect::from_min_max(pos2(1114.0, 68.0), pos2(W - SIDE - 10.0, BAND.1 - 8.0));
    (m.chart)(&figure::Sketch { pen: p, ps, rect: chart, readings: sh.readings() });

    if open { drawer(p, l, ps, sh) }
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect, 3.0, AMBER.gamma_multiply(0.5)) }
        let ghost = sh.ghost(c.index);
        match c.kind {
            Kind::Value | Kind::Field(_) => digital::value(p, c, &q.text(q.value()), q.value(), ghost, hot),
            Kind::Stick(y) => {
                if sh.learning() == Some(y) { p.fill(c.rect, 3.0, AMBER.gamma_multiply(0.5)) }
                stick(p, c.rect.center(), q.value(), ps[y].value(), hot);
            }
            Kind::Button => {
                button(p, c.rect.translate(vec2(0.0, 1.0)), hot, false, Some(q.value() > 0.5));
                if ghost.is_some() { p.edge(c.rect, 3.0, 1.2, AMBER) }
                above(p, c.x, c.rect.center().y - 6.5, &c.label.to_uppercase(), ink);
            }
            _ => {
                slider(p, (c.x, c.rect.center().y), q.value(), ghost, hot);
                small(p, pos2(c.x, c.rect.min.y - 5.0), Align2::CENTER_CENTER, &c.label.to_uppercase(), 6.8, ink);
            }
        }
    }

    // the keys
    p.fill(Rect::from_min_max(pos2(l.keys[0].1.min.x - 4.0, KEYS - 6.0), pos2(W - 32.0, CASE)), 0.0, g(0x04));
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, b) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, *b, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(l.keys[0].1.min.x, KEYS - 6.0), vec2(W - 36.0 - l.keys[0].1.min.x, 16.0)), &[(0.0, shade(230)), (1.0, shade(0))]);
    if let Some(r) = l.bender { bender(p, r, sh.wheel(0), sh.wheel(1), v.hover == Some(Hit::Bender)) }
}

fn drawer(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared) {
    let r = Rect::from_min_max(pos2(0.0, CASE), pos2(W, l.size.y));
    p.grad(r, &[(0.0, Color32::from_gray(0x26)), (1.0, Color32::from_gray(0x1c))]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 9.0)), &[(0.0, shade(230)), (1.0, shade(0))]);
    for (r, title, accent) in l.sections.iter().filter(|s| !s.1.is_empty()) {
        p.fill(r.translate(vec2(0.0, 1.0)), 3.0, shine(14));
        p.fill(*r, 3.0, Color32::from_gray(0x12));
        p.edge(*r, 3.0, 0.9, accent.gamma_multiply(0.7));
        p.p.text(p.at(r.min + vec2(8.0, 9.5)), Align2::LEFT_CENTER, title, FontId::new(8.6 * p.s, moulded::lettering()), mix(*accent, Color32::WHITE, 0.25));
    }
    for (rect, draw) in &l.figures { draw(&figure::Sketch { pen: p, ps, rect: *rect, readings: sh.readings() }) }
}
