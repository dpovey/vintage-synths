//! The black machine.
use super::*;

const INK: &Colours = &COLOURS[0];
const BLUE: Color32 = Color32::from_rgb(0x1f, 0x8f, 0xc4);
const KEY: Color32 = Color32::from_rgb(0x3a, 0x3e, 0x3b);
const RED: Color32 = Color32::from_rgb(0xa8, 0x26, 0x1c);
/// The columns: the first card's middle, and from one to the next.
const CARDS: (f32, f32) = (80.0, 68.0);
/// The drum buttons: the middle of the upper row, and from row to row.
const DRUMS: (f32, f32) = (406.0, 80.0);
/// The keypad's first key, and from one to the next.
const PAD: (Pos2, Vec2) = (pos2(1039.0, 232.0), vec2(61.0, 45.0));
const FADER: Vec2 = vec2(30.0, 34.0);
pub const TRAVEL: f32 = 150.0;

pub fn place(part: Part) -> Option<Rect> {
    let key = |x: usize, y: usize| Some(Rect::from_center_size(PAD.0 + PAD.1 * vec2(x as f32, y as f32), vec2(54.0, 40.0)));
    match part {
        Part::Drum(n) => {
            let (card, row) = (n / 3, n % 3);
            Some(Rect::from_center_size(pos2(CARDS.0 + CARDS.1 * card as f32, DRUMS.0 + DRUMS.1 * row as f32), vec2(48.0, 48.0)))
        }
        Part::Digit(0) => key(1, 3),
        Part::Digit(d) => key((d as usize - 1) % 3, 2 - (d as usize - 1) / 3),
        Part::Back => key(0, 3),
        Part::On => key(2, 3),
        _ => None,
    }
}

fn boxed(p: &Pen, x: f32, y: f32, w: f32, h: f32) {
    let r = Rect::from_min_size(pos2(x, y), vec2(w, h));
    p.fill(r, 9.0, INK.box_);
    p.edge(r, 9.0, 1.3, INK.print);
}

pub fn case(p: &Pen, def: &Panel, l: &Layout) {
    let (left, right) = (26.0, W - 26.0);
    p.grad(Rect::from_min_max(pos2(left, 0.0), pos2(right, CASE)), &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    for y in [0.0, 640.0] {
        let r = Rect::from_min_max(pos2(left, y), pos2(right, if y == 0.0 { 112.0 } else { CASE }));
        p.grad(r, &[(0.0, mix(INK.ground, Color32::WHITE, 0.06)), (1.0, INK.ground)]);
    }
    for i in 0..38 {
        let y = 119.0 + 13.9 * i as f32;
        if y < 638.0 { p.line(pos2(left, y), pos2(right, y), 1.1, BLUE) }
    }
    for x in [0.0, right] {
        cheek(p, Rect::from_min_size(pos2(x, 0.0), vec2(26.0, CASE)), Color32::from_rgb(0x6b, 0x43, 0x27), 90);
        let inner = if x == 0.0 { 24.0 } else { right };
        p.fill(Rect::from_min_size(pos2(inner, 0.0), vec2(2.0, CASE)), 0.0, shade(150));
    }
    for (t, y) in [("TUNE", 40.0), ("PAN", 84.0)] { p.bold(pos2(36.0, y), Align2::LEFT_CENTER, t, 8.4, INK.print); }
    // faders and the volume, the drums, the display, the keypad, and the pattern's buttons around it
    for (x, y, w, h) in [
        (40.0, 126.0, 694.0, 232.0), (750.0, 126.0, 64.0, 232.0), (40.0, 370.0, 694.0, 258.0), (832.0, 126.0, 368.0, 64.0),
        (1000.0, 204.0, 200.0, 190.0), (832.0, 204.0, 154.0, 190.0), (832.0, 408.0, 154.0, 220.0), (1000.0, 408.0, 200.0, 168.0),
    ] { boxed(p, x, y, w, h) }
    window(p, l.display, None);
    p.bold(pos2(1199.0, 605.0), Align2::RIGHT_CENTER, def.name, 36.0, INK.print);
}

pub fn control(p: &Pen, c: &Placed, q: &P1, at: f32, ghost: Option<f32>, hot: bool, sh: &Shared) {
    let m = c.rect.center();
    match c.kind {
        Kind::Fader => {
            slider(p, m.x, (m.y - TRAVEL / 2.0, m.y + TRAVEL / 2.0), FADER, at, ghost, hot);
            text(p, pos2(m.x, 347.0), &c.label.to_uppercase(), 10.0, INK.print);
        }
        Kind::Tuning => {
            let half = m + vec2(0.0, -15.5);
            p.line(half, half - vec2(0.0, 3.5), 1.2, INK.print);
            trimmer(p, m, 13.0, at, ghost, hot);
        }
        Kind::Cap(ivory) => {
            let face = cap(p, Rect::from_center_size(m, Vec2::splat(78.0)), ivory, hot, at > 0.5);
            p.edge(face, 3.0, 1.0, shine(120));
            below(p, m + vec2(0.0, 52.0), c.label, 10.5, INK.print);
            lamp(p, m - vec2(0.0, 56.0), sh.light.load(Relaxed));
        }
        Kind::Pad(_) => {
            let down = at > 0.5 || sh.panel_pad.load(Relaxed) as usize == c.index;
            cap(p, Rect::from_center_size(m, vec2(43.0, 42.0)), RED, hot, down);
            below(p, m + vec2(0.0, 31.0), c.label, 8.6, INK.print);
        }
        _ => {
            // the four at the right stand closer
            let r = Rect::from_center_size(m, vec2(if m.x > 1000.0 { 43.0 } else { 48.0 }, 42.0));
            valued(p, r, if c.label == "Write" { RED } else { KEY }, hot, &short(q, at), INK.print);
            below(p, m + vec2(0.0, 31.0), c.label, 8.6, INK.print);
            if let Some(g) = ghost { p.fill(Rect::from_center_size(pos2(r.min.x + r.width() * g, r.max.y - 1.0), vec2(3.0, 7.0)), 0.0, AMBER) }
        }
    }
}

pub fn buttons(p: &Pen, m: &Machines, sh: &Shared, v: &View) {
    let sounding = sh.sounding();
    let state = |part: Part| (v.hover == Some(Hit::Machines(part)), v.drag.as_ref().is_some_and(|d| d.hit == Hit::Machines(part)));
    for (n, d) in m.drums[0].iter().enumerate() {
        let part = Part::Drum(n as u8);
        let Some(r) = place(part) else { continue };
        let (hot, down) = state(part);
        let chosen = d.row as usize == v.drums.row;
        let lit = sounding >> d.key & 1 == 1;
        cap(p, r, if lit { mix(KEY, BLUE, 0.6) } else { KEY }, hot, down);
        text(p, pos2(r.center().x, r.max.y + 11.0), &d.name.to_uppercase(), 9.4, if chosen { LAMP } else { INK.print });
    }
    for part in (0..10).map(Part::Digit).chain([Part::Back, Part::On]) {
        let Some(r) = place(part) else { continue };
        let (hot, down) = state(part);
        let face = cap(p, r, KEY, hot, down);
        let t = match part { Part::Digit(d) => d.to_string(), Part::Back => "<".into(), _ => ">".into() };
        text(p, face.center(), &t, 15.0, INK.print);
    }
}
