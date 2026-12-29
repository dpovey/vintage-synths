//! The fascia look: a studio unit of the 1970s in a brown leathered case. White plates with rounded corners on black steel, printed in
//! wide black capitals; fluted black knobs with coloured caps and a dial from 0 to 10 round each; small chrome toggles; a VU meter and
//! three lamps on the upper row; a pin matrix on the lower one; and a five-octave keyboard in front.
use super::*;

const EDGE: f32 = 14.0;
/// The front of the unit, and where the keys begin.
const TOP: f32 = 14.0;
const FOOT: f32 = 534.0;
const KEYS: f32 = 548.0;
const BLOCK: f32 = 132.0;
const KNOB: f32 = 15.0;
const SMALL: f32 = 11.5;
const LABEL: f32 = 6.4;
const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
/// The meter, the lamps with the bit each one shows, and the name.
const METER: Rect = Rect { min: pos2(222.0, 46.0), max: pos2(310.0, 104.0) };
const LAMPS: [(f32, f32, u8, Color32); 3] = [
    (497.0, 60.0, 2, Color32::from_rgb(0xff, 0xc4, 0x20)),
    (597.0, 60.0, 1, Color32::from_rgb(0x4c, 0xe0, 0x5a)),
    (824.0, 60.0, 4, LED),
];
const NAME: Rect = Rect { min: pos2(480.0, 200.0), max: pos2(1298.0, 248.0) };

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(62.0, 28.0), pos2(w - 62.0, FOOT - 14.0)),
        keys: Rect::from_min_max(pos2(EDGE + BLOCK, KEYS), pos2(w - EDGE - 4.0, h - 5.0)),
        range: (36, 96),
        black_h: 78.0,
        wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(EDGE + 30.0 + 44.0 * i, KEYS + 12.0), vec2(22.0, 84.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(110.0, 202.0), vec2(214.0, 27.0)),
        effects: Rect::from_min_size(pos2(364.0, 203.0), vec2(84.0, 25.0)),
        list: Rect::from_min_max(pos2(62.0, 262.0), pos2(w - 62.0, FOOT - 8.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Slide(names) if names.len() == 2 => vec2(82.0, 24.0),
        Kind::Slide(_) => vec2(70.0, 44.0),
        Kind::Rotary(_) => vec2(110.0, 62.0),
        Kind::Tuning => vec2(38.0, 38.0),
        Kind::Pins(n) => vec2(Kind::PIN, Kind::PIN * n as f32),
        _ => vec2(48.0, 48.0),
    }
}

/// Which way a switch with this many positions leans in each.
fn lean(n: usize) -> &'static [Vec2] {
    if n == 2 { &[Vec2 { x: -1.0, y: 0.0 }, Vec2 { x: 1.0, y: 0.0 }] } else { &[Vec2 { x: -1.0, y: 0.0 }, Vec2 { x: 0.0, y: 1.0 }, Vec2 { x: 1.0, y: 0.0 }] }
}
fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The rotary switch points left, down and right at its names.
fn turn(v: f32) -> Vec2 {
    let a = (180.0 - 180.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}

pub(crate) fn pointed(c: &Placed, now: f32, at: Pos2, dragging: bool) -> Option<f32> {
    let m = at - c.rect.center();
    match c.kind {
        Kind::Slide(names) => {
            let n = names.len();
            let i = if n == 3 && m.y > 4.0 && m.x.abs() < 14.0 { 1 } else if m.x < 0.0 { 0 } else { n - 1 };
            Some(names[i].1 as f32 / (n as f32 - 1.0))
        }
        // a click on a name; the knob itself is dragged
        Kind::Rotary(_) if !dragging && m.length() > KNOB + 3.0 => {
            Some(if m.y > 12.0 && m.x.abs() < 26.0 { 0.5 } else if m.x < 0.0 { 0.0 } else { 1.0 })
        }
        Kind::Pins(n) => {
            let row = ((at.y - c.rect.min.y) / Kind::PIN).floor().clamp(0.0, n as f32 - 1.0) + 1.0;
            // the pin that is in comes out
            Some(if !dragging && row == (now * n as f32).round() { 0.0 } else { row / n as f32 })
        }
        _ => None,
    }
}

pub(super) fn knob(p: &Pen, m: Pos2, r: f32, to: Vec2, cap: Color32, hot: bool) {
    p.shadow(Rect::from_center_size(m + vec2(1.0, 1.0), Vec2::splat(2.0 * r)), r, 4.0, 8.0, 130);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.disc(m, r, g(0x4a), g(0x06));
    let n = (r * 2.2) as usize;
    for i in 0..n {
        let t = std::f32::consts::TAU * i as f32 / n as f32;
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (r - 2.6), m + d * (r - 0.3), 1.0, shade(150));
    }
    p.line(m + to * (r * 0.5), m + to * (r - 0.6), 2.0, Color32::from_gray(0xf4));
    let lit = mix(cap, Color32::WHITE, if hot { 0.2 } else { 0.0 });
    p.disc(m, r * 0.64, mix(lit, Color32::WHITE, 0.35), mix(lit, Color32::BLACK, 0.28));
    p.disc(m, r * 0.56, mix(lit, Color32::WHITE, 0.10), lit);
}
/// 0 to 10 round a knob, or only its ends if it is small.
fn scale(p: &Pen, m: Pos2, r: f32, ghost: Option<f32>) {
    let small = r < KNOB;
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(m + d * (r + 1.5), m + d * (r + 3.6), 0.8, INK);
        if !small { p.bold(m + d * (r + 9.0), Align2::CENTER_CENTER, &i.to_string(), 6.6, INK); }
    }
    if let Some(g) = ghost { p.line(m + dir(g) * (r + 0.5), m + dir(g) * (r + 7.0), 2.4, Color32::from_rgb(0xe8, 0x80, 0x00)) }
}
pub(super) fn toggle(p: &Pen, m: Pos2, to: Vec2, hot: bool) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 16 } else { 0 }));
    p.shadow(Rect::from_center_size(m, Vec2::splat(12.0)), 6.0, 1.5, 4.0, 110);
    p.disc(m, 6.0, g(0xe8), g(0x78));
    p.disc(m, 3.8, g(0x50), g(0x20));
    let tip = m + to * 9.0;
    for i in 0..=9 {
        let t = i as f32 / 9.0;
        p.disc(m + (tip - m) * t, 1.7 + 1.3 * t, g(0xf4), g(0x80));
    }
}
/// `~even` and `~quick`: how a sound comes and goes with the two time symmetries.
fn word(p: &Pen, at: Pos2, a: Align2, t: &str, on: bool) {
    let ink = if on { INK } else { INK.gamma_multiply(0.62) };
    let shape: &[(f32, f32)] = match t {
        "~even" => &[(-7.0, 3.0), (0.0, -4.0), (7.0, 3.0)],
        "~quick" => &[(-6.0, 3.0), (-6.0, -4.0), (7.0, 3.0)],
        _ => {
            p.bold(at, a, &t.to_uppercase(), 6.4, ink);
            return;
        }
    };
    let side = if a == Align2::RIGHT_CENTER { -7.0 } else { 7.0 };
    p.p.add(Shape::line(shape.iter().map(|(x, y)| p.at(at + vec2(x + side, *y))).collect(), Stroke::new(1.3 * p.s, ink)));
}

fn meter(p: &Pen, r: Rect, v: f32) {
    let g = Color32::from_gray;
    p.fill(r.expand(3.0), 2.5, g(0x14));
    p.grad(r, &[(0.0, Color32::from_rgb(0xf4, 0xea, 0xc4)), (1.0, Color32::from_rgb(0xe0, 0xd0, 0x9c))]);
    let foot = pos2(r.center().x, r.max.y + 12.0);
    // 0 VU sits at 0.7 of the scale; the needle goes by level
    let to = |v: f32| { let a = (-90.0 + 84.0 * (v - 0.5)).to_radians(); vec2(a.cos(), a.sin()) };
    let far = r.height() - 6.0;
    let red = Color32::from_rgb(0xc8, 0x1c, 0x14);
    let arc = |a: f32, b: f32, w: f32, c: Color32| {
        let pts = (0..=20).map(|i| p.at(foot + to(a + (b - a) * i as f32 / 20.0) * far)).collect();
        p.p.add(Shape::line(pts, Stroke::new(w * p.s, c)));
    };
    arc(0.0, 0.7, 0.9, INK);
    arc(0.7, 1.0, 2.6, red);
    for (db, t) in [(-20.0, "20"), (-10.0, "10"), (-5.0, "5"), (0.0, "0"), (3.0, "3")] {
        let v = (0.7 * 10f32.powf(db / 20.0)).min(1.0);
        let c = if db >= 0.0 { red } else { INK };
        p.line(foot + to(v) * far, foot + to(v) * (far + 3.4), 0.9, c);
        p.bold(foot + to(v) * (far + 8.0), Align2::CENTER_CENTER, t, 6.0, c);
    }
    p.bold(pos2(r.center().x, r.max.y - 14.0), Align2::CENTER_CENTER, "VU", 9.0, INK);
    let clip = p.p.with_clip_rect(p.r(r));
    let needle = [foot + to(v) * 14.0, foot + to(v) * (far + 4.0)].map(|q| p.at(q));
    clip.line_segment(needle.map(|q| q + vec2(1.2, 1.6) * p.s), Stroke::new(1.2 * p.s, shade(60)));
    clip.line_segment(needle, Stroke::new(1.2 * p.s, Color32::from_rgb(0x20, 0x12, 0x10)));
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 20.0)), &[(0.0, shine(90)), (1.0, shine(0))]);
    p.edge(r, 0.0, 1.0, shade(120));
}

/// The case: brown leathercloth, seen at its edges and between the keys and the unit.
fn leather(p: &Pen, w: f32, h: f32) {
    let r = Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h));
    p.grad(r, &[(0.0, Color32::from_rgb(0x8c, 0x68, 0x58)), (0.02, Color32::from_rgb(0x72, 0x51, 0x43)), (1.0, Color32::from_rgb(0x58, 0x3c, 0x31))]);
    let mut rnd = synth_noise(77);
    for _ in 0..1500 {
        // only where it shows
        let (a, b) = (rnd(), rnd());
        let at = match (rnd() * 4.0) as u8 { 0 => pos2(a * EDGE, b * h), 1 => pos2(w - a * EDGE, b * h), 2 => pos2(a * w, b * TOP), _ => pos2(a * w, FOOT + b * (KEYS - FOOT)) };
        p.line(at, at + vec2(rnd() * 3.0, rnd() * 2.0), 0.7, if rnd() > 0.5 { shine(16) } else { shade(34) });
    }
}
fn plate(p: &Pen, r: Rect) {
    p.fill(r.expand(0.8), 8.0, Color32::from_gray(0x50));
    p.fill(r, 7.5, Color32::from_rgb(0xec, 0xec, 0xe8));
    p.grad(Rect::from_min_max(r.min + vec2(4.0, 1.0), pos2(r.max.x - 4.0, r.min.y + 26.0)), &[(0.0, shine(130)), (1.0, shine(0))]);
}

/// The matrix: a hole for each pair of bands, and the pins.
fn matrix(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let columns: Vec<&Placed> = l.controls.iter().filter(|c| matches!(c.kind, Kind::Pins(_))).collect();
    let (Some(first), Some(last)) = (columns.first(), columns.last()) else { return };
    let field = first.rect.union(last.rect);
    p.fill(field.expand(3.0), 2.0, Color32::from_gray(0x1c));
    let n = columns.len();
    for (x, c) in columns.iter().enumerate() {
        let _own = p.own(c);
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect, 0.0, AMBER.gamma_multiply(0.6)) } else if hot { p.fill(c.rect, 0.0, shine(34)) }
        let row = (q.value() * n as f32).round() as usize;
        let ghost = sh.ghost(c.index).map(|g| (g * n as f32).round() as usize);
        let hole = |y: usize| pos2(c.rect.center().x, c.rect.min.y + Kind::PIN * (y as f32 + 0.5));
        for y in 0..n {
            p.p.circle_filled(p.at(hole(y)), 2.6 * p.s, Color32::from_gray(if x == y { 0x9a } else { 0x5e }));
            p.p.circle_filled(p.at(hole(y)), 1.7 * p.s, Color32::BLACK);
            if ghost == Some(y + 1) { p.p.circle_stroke(p.at(hole(y)), 4.6 * p.s, Stroke::new(1.4 * p.s, AMBER)); }
        }
        if row > 0 {
            let at = hole(row - 1);
            p.shadow(Rect::from_center_size(at + vec2(1.0, 1.5), Vec2::splat(8.0)), 4.0, 1.0, 4.0, 200);
            p.disc(at, 4.6, Color32::from_rgb(0xff, 0x7a, 0x70), Color32::from_rgb(0x8e, 0x10, 0x14));
            p.disc(at, 2.6, Color32::from_rgb(0xf0, 0x40, 0x3a), Color32::from_rgb(0xd0, 0x20, 0x22));
        }
        p.bold(pos2(c.rect.center().x, field.max.y + 8.5), Align2::CENTER_CENTER, &(x + 1).to_string(), 6.0, INK);
        p.bold(pos2(field.min.x - 7.0, hole(x).y), Align2::RIGHT_CENTER, &(x + 1).to_string(), 6.0, INK);
    }
    let x = field.min.x - 38.0;
    for (i, t) in ["FROM", "THE", "VOICE'S", "BANDS"].iter().enumerate() { p.bold(pos2(x, field.center().y - 16.0 + 10.0 * i as f32), Align2::CENTER_CENTER, t, LABEL, INK); }
    p.print(pos2(field.center().x, field.max.y + 19.5), "TO THE EXCITATION'S BANDS", 6.4, INK);
}

/// The knobs of the bands, each on a line from its number.
fn bands(p: &Pen, l: &Layout) {
    let all = l.controls.iter().filter(|c| c.kind == Kind::Tuning && c.label.is_empty());
    let mut middle = None;
    for (i, c) in all.enumerate() {
        let m = c.rect.center();
        let y = 306.0;
        p.line(pos2(m.x, y + 8.0), pos2(m.x, m.y - SMALL - 6.0), 0.9, INK);
        p.print(pos2(m.x, y), &(i + 1).to_string(), 8.0, INK);
        middle = Some(m.x);
    }
    if let Some(x) = middle { p.print(pos2(0.5 * (100.0 + x), 506.0), "SYNTHESIS BANDS   LEVEL, HZ", 7.0, INK); }
}

fn controls(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in l.controls.iter().filter(|c| !matches!(c.kind, Kind::Pins(_))) {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand(2.0), 5.0, AMBER.gamma_multiply(0.7)) }
        let label = |y: f32| { p.print(pos2(m.x, y), &c.label.to_uppercase(), LABEL, INK); };
        match c.kind {
            Kind::Slide(names) => {
                label(m.y - 16.0);
                let i = (at * (names.len() as f32 - 1.0)).round() as usize;
                for (k, ((name, _), to)) in names.iter().zip(lean(names.len())).enumerate() {
                    let on = k == i;
                    if to.y > 0.0 {
                        word(p, m + vec2(0.0, 17.0), Align2::CENTER_CENTER, name, on);
                    } else {
                        word(p, m + vec2(to.x * 14.0, 0.0), if to.x < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, name, on);
                    }
                }
                if ghost.is_some() { p.p.circle_stroke(p.at(m), 9.0 * p.s, Stroke::new(1.6 * p.s, AMBER)); }
                toggle(p, m, lean(names.len())[i.min(names.len() - 1)], hot);
            }
            Kind::Rotary(names) => {
                label(m.y - 36.0);
                for (k, name) in names.iter().enumerate() {
                    let t = k as f32 / (names.len() as f32 - 1.0);
                    let d = turn(t);
                    p.line(m + d * (KNOB + 1.5), m + d * (KNOB + 4.5), 0.9, INK);
                    let a = if t < 0.3 { Align2::RIGHT_CENTER } else if t > 0.7 { Align2::LEFT_CENTER } else { Align2::CENTER_CENTER };
                    word(p, m + d * (KNOB + if a == Align2::CENTER_CENTER { 10.0 } else { 7.0 }), a, name, (at - t).abs() < 0.2);
                }
                if let Some(g) = ghost { p.line(m + turn(g) * KNOB, m + turn(g) * (KNOB + 7.0), 2.4, AMBER) }
                knob(p, m, KNOB, turn(at), c.accent, hot);
            }
            Kind::Tuning => {
                if !c.label.is_empty() { label(m.y + SMALL + 13.0) }
                scale(p, m, SMALL, ghost);
                knob(p, m, SMALL, dir(at), c.accent, hot);
            }
            _ => {
                label(m.y - 36.0);
                scale(p, m, KNOB, ghost);
                knob(p, m, KNOB, dir(at), c.accent, hot);
            }
        }
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    leather(p, w, h);
    // two units, one above the other, with their screws
    for (y0, y1) in [(TOP, 262.0), (268.0, FOOT)] {
        let r = Rect::from_min_max(pos2(EDGE, y0), pos2(w - EDGE, y1));
        p.shadow(r, 1.0, 1.0, 5.0, 180);
        p.grad(r, &[(0.0, g(0x34)), (0.02, g(0x1c)), (1.0, g(0x12))]);
        for (i, (x, y)) in [(EDGE + 22.0, y0 + 20.0), (EDGE + 22.0, y1 - 20.0), (w - EDGE - 22.0, y0 + 20.0), (w - EDGE - 22.0, y1 - 20.0)].into_iter().enumerate() {
            p.screw(pos2(x, y), 0.3 + 1.3 * i as f32 + y0 * 0.01);
        }
    }
    for (r, ..) in l.sections.iter().filter(|s| s.0.width() > 0.0) { plate(p, *r) }

    plate(p, NAME);
    p.edge(NAME.shrink(4.0), 5.0, 1.4, INK);
    let name = format!("{} {}", def.name.to_uppercase(), def.tagline.to_uppercase());
    p.bold(NAME.center(), Align2::CENTER_CENTER, &name, 37.0, INK);

    let [lamps, level, ..] = sh.readings();
    let lamps = lamps as u8;
    meter(p, METER, level);
    for (x, y, bit, colour) in LAMPS { p.led(pos2(x, y), lamps & bit != 0, colour) }
    // what the lamps and the switches below them have to do with each other
    for ((x, y, ..), t) in LAMPS.iter().zip(["UV", "V", ""]) { p.bold(pos2(*x, y + 11.0), Align2::CENTER_CENTER, t, 6.0, INK); }
    // the head of the section between the slew rate and the output
    p.print(pos2(1047.0, 52.0 - 8.0), "PAUSE STUFFING", 7.6, INK);
    for (a, b) in [((934.0, 40.0), (934.0, 130.0)), ((934.0, 130.0), (1160.0, 130.0)), ((1160.0, 130.0), (1160.0, 40.0))] { p.line(pos2(a.0, a.1), pos2(b.0, b.1), 0.9, INK); }
    bands(p, l);
    for (x, y, text) in &l.prints { p.bold(pos2(*x, *y), Align2::CENTER_CENTER, text, 6.6, INK); }
    matrix(p, l, ps, sh, v);
    controls(p, l, ps, sh, v);
    p.print(pos2(l.display.center().x, l.display.max.y + 9.0), "PATCH", LABEL, INK);
    display(p, l, ps, sh, v, preset, 0x4c);

    // the keys, in the same case
    let sounding = sh.sounding();
    let bed = Rect::from_min_max(pos2(EDGE, KEYS - 4.0), pos2(w - EDGE, h));
    p.fill(bed, 0.0, g(0x0e));
    let block = Rect::from_min_max(pos2(EDGE + 2.0, KEYS), pos2(EDGE + BLOCK - 4.0, h - 5.0));
    p.grad(block, &[(0.0, g(0x30)), (0.04, g(0x20)), (1.0, g(0x18))]);
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(EDGE, KEYS - 4.0), vec2(w - 2.0 * EDGE, 11.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    for (i, (r, name)) in l.wheels.iter().zip(["BEND", "SWELL"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        p.print(pos2(r.center().x, r.max.y + 11.0), name, 6.0, g(0xd8));
    }
}
