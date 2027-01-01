//! The drawbar look: an organ seen from above. A lid, a dark strip with drawbars that come out towards the player, switches and some small knobs, and the keys.
//! `Organ` says what it is dressed in: leathercloth with a chrome edge and keys whose colours are the wrong way round, or walnut and white keys.
use super::banded::light;
use super::*;

const SIDE: f32 = 40.0;
/// A console's lowest key. Its first octave, with the colours the wrong way round, plays the pedals.
const PEDALS: u8 = 24;
/// The feet of the lid and of the strip, and the front.
const LID: f32 = 126.0;
const STRIP: f32 = 294.0;
const FRONT: f32 = 490.0;

/// How far a drawbar comes out, and where its slot is above its middle.
pub const THROW: f32 = 96.0;
const SHAFT: f32 = 15.0;
const TIP: Vec2 = vec2(27.0, 17.0);
const KNOB: f32 = 12.0;
const ROCKER: Vec2 = vec2(38.0, 58.0);
/// A knob with places, and how far from its middle they are printed.
const LARGE: f32 = 17.0;
const PLACES: f32 = 29.0;
const SMALL: f32 = 7.4;
const CLOTH: Color32 = Color32::from_rgb(0xd8, 0x43, 0x1f);

pub(crate) fn frame(organ: Organ, w: f32, _h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(SIDE, LID), pos2(w - SIDE, STRIP)),
        keys: Rect::from_min_max(pos2(SIDE + 22.0, STRIP + 8.0), pos2(w - SIDE - 22.0, FRONT - 6.0)),
        range: if organ == Organ::Combo { (48, 96) } else { (PEDALS, 96) },
        black_h: 112.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(w - 372.0, 38.0), vec2(204.0, 28.0)),
        effects: Rect::from_min_size(pos2(w - 312.0, 82.0), vec2(86.0, 24.0)),
        // the effects' pedals need 184
        list: Rect::from_min_max(pos2(SIDE + 6.0, LID - 17.0), pos2(w - SIDE - 6.0, STRIP - 1.0)),
    }
}
/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Paddle(..) => vec2(TIP.x + 6.0, THROW + TIP.y + 12.0),
        Kind::Cap(_) => ROCKER + vec2(6.0, 6.0),
        Kind::Rotary(_) => Vec2::splat(2.0 * PLACES + 18.0),
        _ => Vec2::splat(2.0 * KNOB + 14.0),
    }
}
/// Which way a knob points, from seven o'clock to five.
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// Where the places of a knob with `n` of them are printed: it turns half round.
fn place(m: Pos2, i: usize, n: usize) -> Pos2 { m + dir(0.2 + 0.6 * i as f32 / (n.max(2) - 1) as f32) * PLACES }
pub(super) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Rotary(names) = c.kind else { return None };
    let m = c.rect.center();
    if (at - m).length() < LARGE + 2.0 { return None }
    let i = (0..names.len()).min_by(|a, b| (place(m, *a, names.len()) - at).length().total_cmp(&(place(m, *b, names.len()) - at).length()))?;
    Some(i as f32 / (names.len().max(2) - 1) as f32)
}

fn drawbar(p: &Pen, c: &Placed, col: Color32, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    let slot = m.y - 0.5 * (THROW + TIP.y);
    let out = |v: f32| slot + v * THROW;
    // the tip, which is there even when the bar is in, and the bar behind it with a line for each place
    let tip = Rect::from_min_size(pos2(m.x - 0.5 * TIP.x, out(v)), TIP);
    p.fill(Rect::from_center_size(pos2(m.x, slot), vec2(TIP.x + 5.0, 7.0)), 2.0, Color32::BLACK);
    p.line(pos2(m.x - 0.5 * TIP.x - 2.0, slot + 4.0), pos2(m.x + 0.5 * TIP.x + 2.0, slot + 4.0), 0.8, shine(60));
    let shaft = Rect::from_min_max(pos2(m.x - 0.5 * SHAFT, slot), pos2(m.x + 0.5 * SHAFT, tip.min.y + 3.0));
    if v > 0.0 {
        p.shadow(shaft, 1.0, 3.0, 6.0, 180);
        p.fill(shaft, 0.0, Color32::from_gray(0xcc));
        p.fill(Rect::from_min_max(shaft.min, pos2(shaft.min.x + 3.0, shaft.max.y)), 0.0, Color32::from_gray(0xee));
        for i in 1..=8 {
            // the line that is at the slot says how far it is out
            let y = tip.min.y - i as f32 / 8.0 * THROW;
            if y > slot + 1.0 { p.line(pos2(shaft.min.x + 2.0, y), pos2(shaft.max.x - 2.0, y), 0.9, Color32::from_gray(0x50)) }
        }
    }
    if let Some(g) = ghost { p.line(pos2(m.x - 16.0, out(g) + 0.5 * TIP.y), pos2(m.x + 16.0, out(g) + 0.5 * TIP.y), 2.2, AMBER) }
    let t = |t: f32| { let c = mix(col, Color32::WHITE, if hot { 0.14 } else { 0.0 }); if t > 0.0 { mix(c, Color32::WHITE, t) } else { mix(c, Color32::BLACK, -t) } };
    p.shadow(tip, 3.0, 4.0, 7.0, 220);
    p.fill(tip, 3.0, t(-0.5));
    p.grad(tip.shrink2(vec2(1.6, 1.0)), &[(0.0, t(0.3)), (0.25, t(0.1)), (0.7, t(-0.1)), (1.0, t(-0.34))]);
    // it is hollowed for a finger
    p.fill(Rect::from_center_size(tip.center() + vec2(0.0, 1.0), vec2(TIP.x - 12.0, 4.6)), 2.3, t(-0.3));
    p.line(tip.center() + vec2(8.5 - 0.5 * TIP.x, 3.6), tip.center() + vec2(0.5 * TIP.x - 8.5, 3.6), 0.8, t(0.32));
}
/// `names`: for off and on.
/// A switch of two halves. A combo's has a lamp beside it, so its pressed half only lies in the shade; on a console, where nothing else tells,
/// the half that counts is the bright one.
fn rocker(p: &Pen, m: Pos2, names: [&str; 2], on: bool, ghost: bool, hot: bool, lamp: bool) {
    let r = Rect::from_center_size(m, ROCKER);
    p.fill(r.expand(2.0), 3.0, Color32::BLACK);
    if ghost { p.edge(r.expand(4.0), 3.0, 1.6, AMBER) }
    let g = |x: u8| Color32::from_rgb(x, x, x.saturating_sub(8)).gamma_multiply(if hot { 1.0 } else { 0.95 });
    let (upper, lower) = (Rect::from_min_max(r.min, pos2(r.max.x, m.y)), Rect::from_min_max(pos2(r.min.x, m.y), r.max));
    let (a, b) = match (lamp, on) {
        (true, true) => ([0xf4, 0xe6], [0xa8, 0xc4]),
        (true, false) => ([0xb4, 0xc8], [0xea, 0xf6]),
        (false, true) => ([0x4a, 0x56], [0xea, 0xf6]),
        (false, false) => ([0xf6, 0xea], [0x56, 0x4a]),
    };
    p.grad(upper, &[(0.0, g(a[0])), (1.0, g(a[1]))]);
    p.grad(lower, &[(0.0, g(b[0])), (1.0, g(b[1]))]);
    p.line(upper.left_bottom(), upper.right_bottom(), 0.9, shade(130));
    let ink = |counts: bool| Color32::from_gray(if lamp || counts { 0x28 } else { 0xb0 });
    p.bold(upper.center(), Align2::CENTER_CENTER, names[0], 7.0, ink(!on));
    p.bold(lower.center(), Align2::CENTER_CENTER, names[1], 7.0, ink(on));
}
fn rotary(p: &Pen, m: Pos2, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let n = names.len();
    let turn = |v: f32| dir(0.2 + 0.6 * v);
    for (i, name) in names.iter().enumerate() {
        let way = turn(i as f32 / (n.max(2) - 1) as f32);
        p.line(m + way * (LARGE + 2.0), m + way * (LARGE + 5.0), 1.0, p.ink().gamma_multiply(0.8));
        p.bold(place(m, i, n), Align2::CENTER_CENTER, name, SMALL, p.ink());
    }
    if let Some(g) = ghost { p.line(m + turn(g) * LARGE, m + turn(g) * (LARGE + 7.0), 2.2, AMBER) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * LARGE)), LARGE, 3.0, 7.0, 200);
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 20 } else { 0 }));
    p.disc(m, LARGE, g(0x58), g(0x10));
    p.disc(m, LARGE - 4.0, g(0x3c), g(0x1c));
    p.line(m + turn(v) * 3.0, m + turn(v) * (LARGE - 1.0), 2.4, Color32::from_gray(0xf0));
}
fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let m = c.rect.center();
    for i in 0..=8 { p.line(m + dir(i as f32 / 8.0) * (KNOB + 2.5), m + dir(i as f32 / 8.0) * (KNOB + if i % 4 == 0 { 6.0 } else { 4.4 }), 0.9, p.ink().gamma_multiply(0.8)) }
    if let Some(g) = ghost { p.line(m + dir(g) * KNOB, m + dir(g) * (KNOB + 7.0), 2.2, AMBER) }
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * KNOB)), KNOB, 3.0, 6.0, 200);
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 20 } else { 0 }));
    p.disc(m, KNOB, g(0x60), g(0x12));
    p.disc(m, KNOB - 3.4, g(0xe6), g(0x84));
    p.line(m + dir(v) * 1.0, m + dir(v) * (KNOB - 0.6), 2.2, Color32::from_gray(if hot { 0xff } else { 0xf0 }));
}
/// The long keys are black here, and the short ones white.
fn key(p: &Pen, r: Rect, short: bool, down: bool) {
    let white = |x: u8| Color32::from_rgb(x, x, x - 6);
    let g = Color32::from_gray;
    if short {
        p.shadow(r.translate(vec2(2.0, 0.0)), 1.5, 3.0, 6.0, if down { 90 } else { 190 });
        p.fill(r, 1.5, white(0x74));
        let front = if down { 6.0 } else { 12.0 };
        let top = Rect::from_min_max(r.min + vec2(1.6, 0.0), r.max - vec2(1.6, front));
        let (a, b) = if down { (0xb4, 0xd0) } else { (0xd6, 0xf4) };
        p.grad(top, &[(0.0, white(a - 60)), (0.06, white(a)), (1.0, white(b))]);
        p.grad(Rect::from_min_max(top.left_bottom(), r.max - vec2(1.6, 1.2)), &[(0.0, white(0xfa)), (0.2, white(0xc2)), (1.0, white(0x8c))]);
    } else {
        let r = r.shrink2(vec2(0.7, 0.0));
        p.fill(r, 1.5, Color32::BLACK);
        let face = Rect::from_min_max(r.min + vec2(0.6, 0.0), r.max - vec2(0.8, if down { 1.0 } else { 5.0 }));
        let (a, b) = if down { (0x0c, 0x18) } else { (0x17, 0x2c) };
        p.grad(face, &[(0.0, g(0x06)), (0.08, g(a)), (0.9, g(b)), (1.0, g(b + 0x16))]);
        p.line(face.left_top() + vec2(0.8, 0.0), face.left_bottom() + vec2(0.8, 0.0), 0.8, shine(26));
    }
}
/// Ivory and ebony, as on a piano, but with fronts that are cut off straight.
fn ivory(p: &Pen, r: Rect, short: bool, down: bool) {
    let white = |x: u8| Color32::from_rgb(x, x - 4, x - 18);
    let g = Color32::from_gray;
    if short {
        p.shadow(r.translate(vec2(2.0, 0.0)), 1.5, 3.0, 6.0, if down { 90 } else { 200 });
        p.fill(r, 1.5, g(0x08));
        let front = if down { 5.0 } else { 11.0 };
        let top = Rect::from_min_max(r.min + vec2(1.8, 0.0), r.max - vec2(1.8, front));
        p.grad(top, &[(0.0, g(0x10)), (0.08, g(0x2c)), (1.0, g(0x34))]);
        p.grad(Rect::from_min_max(top.left_bottom(), r.max - vec2(1.8, 1.4)), &[(0.0, g(0x5c)), (0.25, g(0x2a)), (1.0, g(0x12))]);
    } else {
        let r = r.shrink2(vec2(0.6, 0.0));
        p.fill(r, 1.5, white(0x60));
        let face = Rect::from_min_max(r.min + vec2(0.5, 0.0), r.max - vec2(0.7, if down { 1.0 } else { 6.0 }));
        let (a, b) = if down { (0xbc, 0xd2) } else { (0xde, 0xf2) };
        p.grad(face, &[(0.0, white(a - 50)), (0.1, white(a)), (0.94, white(b)), (1.0, white(b + 10))]);
    }
}

fn controls(p: &Pen, organ: Organ, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in &l.controls {
        let _own = p.own(c);
        let (at, ghost, hot) = (ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand2(vec2(0.0, 2.0)), 4.0, AMBER.gamma_multiply(0.45)) }
        match c.kind {
            Kind::Paddle(col, _) => {
                drawbar(p, c, col, at, ghost, hot);
                p.lines(pos2(m.x, LID + 16.0), Align2::CENTER_CENTER, c.label, 11.0);
            }
            Kind::Cap(_) => {
                if organ == Organ::Combo {
                    rocker(p, m, ["OFF", "ON"], at > 0.5, ghost.is_some(), hot, true);
                    light(p, pos2(m.x + 0.5 * ROCKER.x + 13.0, m.y), at > 0.5, Color32::from_rgb(0xff, 0x3a, 0x22));
                } else {
                    let [off, on] = [0.0, 1.0].map(|v| ps[c.index].text(v).to_uppercase());
                    rocker(p, m, [&off, &on], at > 0.5, ghost.is_some(), hot, false);
                }
                p.lines(pos2(m.x, LID + 16.0), Align2::CENTER_CENTER, c.label, SMALL);
            }
            Kind::Rotary(names) => {
                rotary(p, m, names, at, ghost, hot);
                p.lines(pos2(m.x, LID + 16.0), Align2::CENTER_CENTER, c.label, SMALL);
            }
            _ => {
                knob(p, c, at, ghost, hot);
                p.lines(pos2(m.x, m.y + 28.0), Align2::CENTER_CENTER, c.label, SMALL);
            }
        }
    }
}

/// Walnut: a board with a darker stain.
fn walnut(p: &Pen, r: Rect) {
    board(p, r);
    p.fill(r, 0.0, Color32::from_rgba_unmultiplied(0x2c, 0x12, 0x06, 120));
}
fn cloth(p: &Pen, lid: Rect) {
    p.fill(lid, 8.0, CLOTH);
    p.grad(lid.shrink2(vec2(0.0, 8.0)), &[(0.0, shine(22)), (0.4, shine(4)), (1.0, shade(50))]);
    let mut rnd = synth_noise(62);
    for _ in 0..2600 {
        let at = pos2(lid.min.x + 6.0 + (lid.width() - 14.0) * rnd(), lid.min.y + 4.0 + (lid.height() - 8.0) * rnd());
        let to = at + vec2(5.0 * rnd() - 2.5, 4.0 * rnd() - 2.0);
        p.line(at, to, 0.6, if rnd() > 0.45 { shade(38) } else { shine(26) });
    }
}

pub(super) fn panel(p: &Pen, organ: Organ, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    let part = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
    p.fill(part(0.0, 0.0, w, h), 0.0, g(0x20));
    // the case: grey at the ends and in front, and rounded
    let case = part(8.0, 6.0, w - 8.0, h - 8.0);
    p.shadow(case, 12.0, 5.0, 14.0, 200);
    p.fill(case, 12.0, g(0x0c));
    p.fill(case.shrink(1.5), 11.0, g(0x3c));

    // the lid: leathercloth with fine creases that run every way, or wood
    let (combo, lid) = (organ == Organ::Combo, part(14.0, 12.0, w - 14.0, LID));
    if combo { cloth(p, lid) } else { walnut(p, lid) }
    // its edge, in chrome or in brass
    let edge = part(14.0, LID - 5.0, w - 14.0, LID + 1.0);
    let metal = |x: u8| if combo { g(x) } else { mix(Color32::from_rgb(0x1c, 0x12, 0x06), Color32::from_rgb(0xc8, 0xa2, 0x5c), x as f32 / 255.0) };
    p.grad(edge, &[(0.0, metal(0xf2)), (0.3, metal(0xb0)), (0.55, metal(0x5c)), (0.8, metal(0xda)), (1.0, metal(0x70))]);

    // the strip, and what is round the keys
    let strip = part(14.0, LID + 1.0, w - 14.0, STRIP);
    p.grad(strip, &[(0.0, g(0x06)), (0.12, def.style.top), (1.0, def.style.bottom)]);
    p.fill(part(14.0, STRIP, w - 14.0, FRONT), 0.0, g(0x08));
    p.line(strip.left_bottom(), strip.right_bottom(), 1.4, g(0x70));
    for (x0, x1) in [(14.0, l.keys[0].1.min.x - 4.0), (w - SIDE - 18.0, w - 14.0)] {
        let cheek = part(x0, STRIP + 2.0, x1, FRONT);
        if combo { p.grad(cheek, &[(0.0, g(0x2a)), (0.06, g(0x3c)), (1.0, g(0x2c))]) } else { walnut(p, cheek) }
    }
    let sounding = sh.sounding();
    for short in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == short) {
            let down = sounding >> *n & 1 == 1;
            if combo || *n < PEDALS + 12 { key(p, *r, short, down) } else { ivory(p, *r, short, down) }
        }
    }
    p.grad(part(l.keys[0].1.min.x, STRIP + 1.0, w - SIDE - 22.0, STRIP + 18.0), &[(0.0, shade(210)), (1.0, shade(0))]);
    // the front edge, dressed as the lid is
    let front = part(14.0, FRONT, w - 14.0, h - 14.0);
    if combo { p.fill(front, 5.0, CLOTH) } else { walnut(p, front) }
    p.grad(front, &[(0.0, shade(120)), (0.3, shade(20)), (1.0, shade(90))]);

    for (x, y, text) in &l.prints { p.bold(pos2(*x, *y), Align2::CENTER_CENTER, &text.to_uppercase(), SMALL, p.ink()); }
    for [x0, y0, x1, y1] in &l.rules { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 0.9, p.ink().gamma_multiply(0.45)) }
    controls(p, organ, l, ps, sh, v);

    // our own plate: chrome round black, with wide letters
    let plate = part(64.0, 34.0, 424.0, 96.0);
    p.shadow(plate, 6.0, 3.0, 6.0, 160);
    p.fill(plate, 6.0, g(0x70));
    p.grad(plate.shrink2(vec2(0.0, 5.0)), &[(0.0, g(0xf0)), (0.4, g(0xa8)), (0.6, g(0x68)), (1.0, g(0xd8))]);
    p.fill(plate.shrink(3.0), 4.0, g(0x0e));
    p.print(plate.center() - vec2(0.0, 8.0), &def.name.to_uppercase(), 23.0, g(0xf4));
    p.print(plate.center() + vec2(0.0, 17.0), &def.tagline.to_uppercase(), 7.6, g(0xb8));

    display(p, l, ps, sh, v, preset, 0x34);
    if sh.learning().is_some() { light(p, l.display.right_center() + vec2(44.0, 0.0), true, AMBER) }
}
