//! The monitor look's painting: a pale case with a green screen in it, and a keyboard before it. Everything on the screen is green on black, in one size
//! of a typewriter's letters and two of brightness.
use super::*;
mod compose;
use crate::monitor::{self as desk, COMPOSE, CONTROL, DRAW, Desk, FOOT, HARMONY, Monitor, NAME, PAGES, Part, RELIEF, SAMPLE, SCREEN, SOUNDS, VOICES, WAVES, graph, strip};
use synth_samples::{HARMONICS, LENGTH, SEGMENT, SEGMENTS, SLOTS, TIMES, factory, make};

/// The case at its top and its foot.
pub const CASE: (Color32, Color32) = (Color32::from_rgb(0xe2, 0xdd, 0xd0), Color32::from_rgb(0xcf, 0xc9, 0xba));
const GREEN: Color32 = Color32::from_rgb(0x7c, 0xff, 0x9a);
/// Where a voice is now.
const BRIGHT: Color32 = Color32::from_rgb(0xdc, 0xff, 0xe4);
const HALF: Color32 = Color32::from_rgb(0x3f, 0xb8, 0x62);
const DIM: Color32 = Color32::from_rgb(0x1c, 0x5c, 0x32);
const BLACK: Color32 = Color32::from_rgb(0x03, 0x0e, 0x07);
const KEYS: f32 = 662.0;
/// The two faders beside the display.
pub const TRAVEL: f32 = 112.0;

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: SCREEN,
        keys: Rect::from_min_max(pos2(122.0, KEYS), pos2(w - 26.0, 750.0)),
        range: (29, 96),
        black_h: 54.0,
        wheels: [0.0, 1.0].map(|i| Rect::from_min_size(pos2(36.0 + 40.0 * i, KEYS + 4.0), vec2(18.0, 66.0))).to_vec(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(520.0, 618.0), vec2(330.0, 26.0)),
        effects: Rect::from_min_size(pos2(1150.0, 619.0), vec2(96.0, 24.0)),
        list: SCREEN.shrink(6.0),
    }
}
/// The room a control takes for the mouse, about its middle. A `Value` is a line of the screen, a `Stepper` a cell of a table.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Choice(names) => vec2((names.iter().map(|n| n.0.len()).max().unwrap_or(1) as f32 * 7.4 + 12.0).max(28.0) * names.len() as f32, 22.0),
        Kind::Stepper => vec2(62.0, 24.0),
        Kind::Across => vec2(TRAVEL + 24.0, 34.0),
        _ => vec2(212.0, 24.0),
    }
}
pub(crate) fn pointed(c: &Placed, at: Pos2, dragging: bool) -> Option<f32> {
    let Kind::Choice(names) = c.kind else { return None };
    if dragging { return None }
    let n = names.len() as f32;
    Some(((at.x - c.rect.min.x) / c.rect.width() * n).floor().clamp(0.0, n - 1.0) / (n - 1.0).max(1.0))
}

fn mono(p: &Pen, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) {
    p.p.text(p.at(at), a, t, FontId::monospace(size * p.s), c);
}
fn left(p: &Pen, x: f32, y: f32, t: &str, c: Color32) {
    mono(p, pos2(x, y), Align2::LEFT_CENTER, t, 13.0, c);
}
/// A line as the tube shows it, with a little light around it.
fn beam(p: &Pen, points: Vec<Pos2>, w: f32, c: Color32) {
    let points: Vec<Pos2> = points.into_iter().map(|q| p.at(q)).collect();
    p.p.add(Shape::line(points.clone(), Stroke::new(3.6 * w * p.s, c.gamma_multiply(0.13))));
    p.p.add(Shape::line(points, Stroke::new(w * p.s, c)));
}
fn boxed(p: &Pen, r: Rect, t: &str, on: bool, hot: bool) {
    if on { p.fill(r, 0.0, GREEN) } else {
        if hot { p.fill(r, 0.0, DIM.gamma_multiply(0.7)) }
        p.edge(r, 0.0, 1.0, if hot { GREEN } else { DIM });
    }
    mono(p, r.center(), Align2::CENTER_CENTER, t, 12.0, if on { BLACK } else { GREEN });
}
/// A graph's frame, with a dotted line at each of these heights.
fn axes(p: &Pen, r: Rect, lines: &[(f32, &str)], marks: &[(f32, String)]) {
    p.edge(r.expand(1.0), 0.0, 1.0, HALF);
    for (y, name) in lines {
        let y = r.max.y - y * r.height();
        if (r.min.y + 2.0..r.max.y - 2.0).contains(&y) { p.line(pos2(r.min.x, y), pos2(r.max.x, y), 0.8, DIM.gamma_multiply(0.7)) }
        mono(p, pos2(r.min.x - 7.0, y), Align2::RIGHT_CENTER, name, 11.0, HALF);
    }
    for (x, name) in marks {
        let x = r.min.x + x * r.width();
        p.line(pos2(x, r.max.y), pos2(x, r.max.y + 4.0), 1.0, HALF);
        mono(p, pos2(x, r.max.y + 12.0), Align2::CENTER_CENTER, name, 11.0, HALF);
    }
}
/// A wave from its columns' lowest and highest points; `lit` is the part of it that is bright.
fn outline(p: &Pen, r: Rect, peaks: &[(f32, f32)], lit: [f32; 2]) {
    let w = r.width() / peaks.len().max(1) as f32;
    let mut m = Mesh::default();
    for (i, (a, b)) in peaks.iter().enumerate() {
        let f = (i as f32 + 0.5) / peaks.len() as f32;
        let c = if (lit[0]..=lit[1]).contains(&f) { GREEN } else { DIM };
        let y = |v: f32| r.center().y - v.clamp(-1.0, 1.0) * r.height() * 0.48;
        let x = r.min.x + i as f32 * w;
        m.add_colored_rect(p.r(Rect::from_min_max(pos2(x, y(*b) - 0.6), pos2(x + w, y(*a) + 0.6))), c);
    }
    p.p.add(Shape::mesh(m));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, m: &Monitor, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    case(p, w, h);
    p.print(pos2(132.0, 579.0), &def.name.to_uppercase(), 12.0, p.ink());
    p.text(pos2(218.0, 579.5), Align2::LEFT_CENTER, def.tagline, 10.5, p.ink().gamma_multiply(0.75));

    let d = &v.monitor;
    screen(p, m, l, ps, sh, v, d);

    // the keyboard's own panel
    display(p, l, ps, sh, v, preset, 0x46);
    for c in l.controls.iter().filter(|c| c.kind == Kind::Across) {
        fader(p, c, ps[c.index].value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)), sh.learning() == Some(c.index));
    }
    let bed = Rect::from_min_max(pos2(l.keys[0].1.min.x - 4.0, KEYS - 4.0), pos2(w - 22.0, h - 6.0));
    p.fill(bed, 3.0, Color32::from_gray(0x10));
    let sounding = sh.sounding();
    for black in [false, true] {
        for (n, r, b) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, *b, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_size(pos2(l.keys[0].1.min.x, KEYS), vec2(bed.width() - 8.0, 8.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    for (i, (r, name)) in l.wheels.iter().zip(["BEND", "VIBRATO"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        p.text(pos2(r.center().x, r.max.y + 11.0), Align2::CENTER_CENTER, name, 8.5, p.ink());
    }
}

fn case(p: &Pen, w: f32, h: f32) {
    let (top, bottom) = CASE;
    p.fill(Rect::from_min_max(Pos2::ZERO, pos2(w, h)), 0.0, Color32::from_gray(0x16));
    let monitor = Rect::from_min_max(pos2(6.0, 4.0), pos2(w - 6.0, 592.0));
    p.fill(monitor, 9.0, mix(bottom, Color32::BLACK, 0.35));
    p.fill(monitor.shrink(1.2), 8.0, top);
    p.grad(Rect::from_min_max(pos2(14.0, 560.0), pos2(w - 14.0, 588.0)), &[(0.0, top), (1.0, bottom)]);
    // the dark frame slopes in to the glass
    let frame = SCREEN.expand2(vec2(30.0, 9.0));
    p.fill(frame.translate(vec2(0.0, 1.5)), 12.0, shine(130));
    p.fill(frame, 12.0, Color32::from_rgb(0x2b, 0x29, 0x26));
    p.fill(SCREEN.expand2(vec2(12.0, 5.0)), 12.0, Color32::from_rgb(0x15, 0x14, 0x13));
    let keyboard = Rect::from_min_max(pos2(6.0, 600.0), pos2(w - 6.0, h - 2.0));
    p.fill(keyboard, 6.0, mix(bottom, Color32::BLACK, 0.35));
    p.fill(keyboard.shrink(1.2), 5.0, bottom);
    p.grad(Rect::from_min_max(pos2(10.0, 604.0), pos2(w - 10.0, KEYS - 8.0)), &[(0.0, top), (1.0, bottom)]);
    p.line(pos2(12.0, KEYS - 7.0), pos2(w - 12.0, KEYS - 7.0), 1.0, shade(60));
}
fn fader(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool, learning: bool) {
    if learning { p.fill(c.rect, 4.0, AMBER.gamma_multiply(0.6)) }
    let (x0, y) = (c.rect.center().x - TRAVEL * 0.5, c.rect.min.y + 9.0);
    p.fill(Rect::from_min_max(pos2(x0 - 5.0, y - 2.5), pos2(x0 + TRAVEL + 5.0, y + 2.5)), 2.5, Color32::from_gray(0x18));
    for i in 0..=10 { let x = x0 + TRAVEL * i as f32 / 10.0; p.line(pos2(x, y + 9.0), pos2(x, y + if i % 5 == 0 { 13.5 } else { 11.5 }), 0.8, p.ink()) }
    if let Some(g) = ghost { p.line(pos2(x0 + TRAVEL * g, y - 9.0), pos2(x0 + TRAVEL * g, y + 9.0), 2.0, Color32::from_rgb(0xd0, 0x60, 0x00)) }
    let cap = Rect::from_center_size(pos2(x0 + TRAVEL * v, y), vec2(11.0, 17.0));
    p.shadow(cap, 2.0, 2.0, 4.0, 130);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.fill(cap, 2.0, g(0x20));
    p.line(cap.center_top(), cap.center_bottom(), 1.4, Color32::WHITE);
    p.text(pos2(c.rect.center().x, c.rect.max.y - 5.0), Align2::CENTER_CENTER, c.label, 9.5, p.ink());
}

fn screen(p: &Pen, m: &Monitor, l: &Layout, ps: &[P1], sh: &Shared, v: &View, d: &Desk) {
    p.fill(SCREEN, 9.0, BLACK);
    p.grad(SCREEN.shrink2(vec2(4.0, 6.0)), &[(0.0, BLACK), (0.5, Color32::from_rgb(0x05, 0x17, 0x0b)), (1.0, BLACK)]);
    let on = |part: Part| v.hover == Some(Hit::Monitor(part));
    for (i, (n, name)) in PAGES.iter().enumerate() {
        boxed(p, desk::tab(i as u8), &format!("{n} {name}"), i as u8 == d.page, on(Part::Page(i as u8)));
    }
    // which sound it is about
    let chosen = desk::chosen(m, ps);
    left(p, 76.0, 69.0, "SOUND", HALF);
    left(p, 372.0, 69.0, "NAME", HALF);
    let typing = d.typing.as_ref().map(|t| format!("{t}_"));
    if on(Part::Name) && typing.is_none() { p.fill(NAME, 0.0, DIM.gamma_multiply(0.7)) }
    if typing.is_some() { p.fill(NAME, 0.0, GREEN) }
    left(p, NAME.min.x + 5.0, 69.0, typing.as_ref().unwrap_or(&d.sound.name), if typing.is_some() { BLACK } else { GREEN });
    let made = if d.sound.drawn { "MADE FROM HARMONICS".into() } else if d.sound.cycles == 1 { "A WAVE, 1 CYCLE A SEGMENT".into() } else { format!("A WAVE, {} CYCLES A SEGMENT", d.sound.cycles) };
    left(p, 580.0, 69.0, &made, HALF);
    if d.busy() { mono(p, pos2(1204.0, 69.0), Align2::RIGHT_CENTER, "WORKING...", 13.0, GREEN) }

    for (i, (name, ..)) in desk::tools(d.kit()).iter().enumerate() {
        let part = Part::Tool(i as u8);
        let lit = match d.page { DRAW => i == 0 && d.whole, COMPOSE => i == 1 && sh.composer.as_ref().is_some_and(|c| c.record.load(std::sync::atomic::Ordering::Relaxed)) || !d.paper.song && (i == 2 && d.paper.erase || i == 14 && d.paper.follow), _ => false };
        let name = if name.is_empty() { if d.whole { "ON: WHOLE" } else { "ON: SEGMENT" } } else { name };
        boxed(p, desk::tool(i), name, lit, on(part));
    }
    let cells: Vec<f32> = (0..3 * VOICES).map(|i| sh.screen.get(i)).collect();
    let voices: Vec<(usize, f32, f32)> = cells.chunks(3).filter(|c| c[0] > 0.0).map(|c| (c[0] as usize - 1, c[1], c[2])).collect();
    match d.page {
        SOUNDS => sounds(p, d, chosen, &cells, &on),
        HARMONY => harmonics(p, d, &on),
        WAVES => spectrum(p, d),
        DRAW => drawing(p, d, chosen, &voices),
        CONTROL => control(p, m, ps, d, chosen, &voices, &on),
        SAMPLE => sample(p, d, &on),
        RELIEF => relief(p, d, chosen, &voices),
        COMPOSE => compose::page(p, d, sh, chosen, &on),
        _ => {}
    }
    for (x, y, t) in &l.prints { left(p, *x, *y, t, HALF) }
    for c in l.controls.iter().filter(|c| c.kind != Kind::Across) {
        let q = &ps[c.index];
        value(p, c, q, sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)), sh.learning() == Some(c.index));
    }

    // the foot: what happened, or what the mouse is on
    p.line(pos2(76.0, FOOT - 12.0), pos2(1204.0, FOOT - 12.0), 1.0, DIM);
    let hover = if let Some(Hit::Monitor(part)) = v.hover { Some(part) } else { None };
    let (text, bright) = if d.over { (format!("LET GO TO PUT THE FILE INTO SOUND {}", chosen + 1), true) }
        else if let Some(t) = &d.message { (t.clone(), true) }
        else if let Some(Hit::Control(i)) = v.hover { (format!("{}: DRAG UP OR DOWN, OR TURN THE WHEEL; SHIFT IS FINER", ps[i].name().to_uppercase()), false) }
        else { (desk::says(d, hover), false) };
    left(p, 76.0, FOOT, if text.is_empty() { "READY" } else { &text }, if bright { GREEN } else { HALF });
    // the lines of the tube, and the light on its glass
    let mut lines = Mesh::default();
    for i in 0..180 {
        let y = SCREEN.min.y + 3.0 * i as f32;
        lines.add_colored_rect(p.r(Rect::from_min_max(pos2(SCREEN.min.x, y), pos2(SCREEN.max.x, y + 1.0))), shade(26));
    }
    p.p.add(Shape::mesh(lines));
}

fn value(p: &Pen, c: &Placed, q: &P1, ghost: Option<f32>, hot: bool, learning: bool) {
    let r = c.rect.shrink2(vec2(1.0, 1.5));
    if learning { p.fill(r, 0.0, HALF) } else if hot { p.fill(r, 0.0, DIM.gamma_multiply(0.8)) }
    let text = q.text(q.value()).to_uppercase();
    if let Some(g) = ghost { p.line(pos2(r.min.x + g * r.width(), r.min.y), pos2(r.min.x + g * r.width(), r.max.y), 2.0, GREEN) }
    match c.kind {
        Kind::Choice(names) => {
            let w = c.rect.width() / names.len() as f32;
            let now = (q.value() * (names.len() - 1) as f32).round() as usize;
            for (i, (name, _)) in names.iter().enumerate() {
                boxed(p, Rect::from_min_size(c.rect.min + vec2(w * i as f32 + 1.5, 0.5), vec2(w - 3.0, 21.0)), name, i == now, false);
            }
        }
        Kind::Stepper => {
            p.line(pos2(r.min.x + 4.0, r.max.y), pos2(r.max.x - 4.0, r.max.y), 0.8, DIM);
            mono(p, r.center(), Align2::CENTER_CENTER, &text, 13.0, GREEN);
        }
        _ => {
            left(p, r.min.x + 4.0, r.center().y, &c.label.to_uppercase(), HALF);
            mono(p, pos2(r.max.x - 5.0, r.center().y), Align2::RIGHT_CENTER, &text, 13.0, GREEN);
            p.line(pos2(r.min.x + 4.0, r.max.y), pos2(r.max.x - 4.0, r.max.y), 0.8, DIM);
        }
    }
}

fn sounds(p: &Pen, d: &Desk, chosen: usize, cells: &[f32], on: &dyn Fn(Part) -> bool) {
    for n in 0..SLOTS {
        let r = desk::slot(n as u8);
        let (name, _) = d.names.get(n).cloned().unwrap_or_default();
        let lit = n == chosen;
        if lit { p.fill(r, 0.0, GREEN) } else if on(Part::Slot(n as u8)) { p.fill(r, 0.0, DIM.gamma_multiply(0.7)) }
        left(p, r.min.x + 6.0, r.center().y, &format!("{} {name}", n + 1), if lit { BLACK } else { GREEN });
    }
    left(p, 704.0, 104.0, "SOUNDS THAT COME WITH IT", HALF);
    for (i, name) in factory::NAMES.iter().enumerate() {
        let r = desk::built(i as u8);
        let there = d.sound.name == *name;
        if on(Part::Built(i as u8)) { p.fill(r, 0.0, DIM.gamma_multiply(0.7)) }
        if there { p.edge(r, 0.0, 1.0, GREEN) }
        left(p, r.min.x + 6.0, r.center().y, name, GREEN);
    }
    left(p, 704.0, 408.0, "VOICES", HALF);
    for (i, c) in cells.chunks(3).enumerate() {
        let r = Rect::from_min_size(pos2(704.0 + 250.0 * (i / 4) as f32, 422.0 + 24.0 * (i % 4) as f32), vec2(236.0, 20.0));
        let sound = c[0] as usize;
        left(p, r.min.x + 6.0, r.center().y, &format!("{}", i + 1), HALF);
        if sound == 0 { left(p, r.min.x + 28.0, r.center().y, "-", DIM); continue }
        left(p, r.min.x + 28.0, r.center().y, d.names.get(sound - 1).map_or("", |n| &n.0), GREEN);
        // where it is in the sound, as bright as it is loud
        let bar = Rect::from_min_max(pos2(r.min.x + 138.0, r.min.y + 5.0), pos2(r.max.x, r.max.y - 5.0));
        p.edge(bar, 0.0, 1.0, DIM);
        p.fill(Rect::from_min_size(bar.min, vec2(bar.width() * (c[1] / SEGMENTS as f32).clamp(0.02, 1.0), bar.height())), 0.0, mix(DIM, GREEN, c[2].clamp(0.0, 1.0).sqrt()));
    }
}

fn harmonics(p: &Pen, d: &Desk, on: &dyn Fn(Part) -> bool) {
    let g = graph(HARMONY);
    let marks: Vec<_> = (0..=4).map(|i| (i as f32 / 4.0, format!("{}", (i * TIMES / 4).max(1)))).collect();
    axes(p, g, &[(1.0, "0"), (0.75, "-12"), (0.5, "-24"), (0.25, "-36"), (0.0, "OFF")], &marks);
    let s = &d.sound;
    let line = |h: usize| -> Vec<Pos2> {
        let y = |t: usize| if h == HARMONICS { s.energy[t] } else { s.harmonics[t][h] } as f32 / 255.0;
        (0..TIMES).map(|t| pos2(g.min.x + (t as f32 + 0.5) / TIMES as f32 * g.width(), g.max.y - y(t) * g.height())).collect()
    };
    let level = |h: usize| if h == HARMONICS { s.energy.iter().copied().max() } else { s.harmonics.iter().map(|t| t[h]).max() }.unwrap_or(0);
    let now = d.harmonic as usize;
    for h in (0..HARMONICS).filter(|h| *h != now && level(*h) > 0) {
        p.p.add(Shape::line(line(h).into_iter().map(|q| p.at(q)).collect(), Stroke::new(0.9 * p.s, DIM)));
    }
    if s.harmonics.iter().flatten().all(|v| *v == 0) {
        mono(p, g.center(), Align2::CENTER_CENTER, "NO HARMONICS YET: ANALYSE FINDS THEM IN THE WAVE, OR DRAW SOME AND COMPUTE", 13.0, HALF);
    }
    let bright = line(now);
    for q in &bright { p.fill(Rect::from_center_size(*q, Vec2::splat(4.5)), 0.0, GREEN) }
    beam(p, bright, 1.8, GREEN);
    for h in 0..=HARMONICS {
        let r = desk::line(h as u8);
        let lit = h == now;
        let bar = Rect::from_min_max(r.min, pos2(r.max.x, r.max.y - 20.0));
        if on(Part::Line(h as u8)) { p.fill(r, 0.0, DIM.gamma_multiply(0.6)) }
        p.edge(bar, 0.0, 0.8, DIM);
        let v = level(h) as f32 / 255.0;
        p.fill(Rect::from_min_max(pos2(bar.min.x, bar.max.y - v * bar.height()), bar.max), 0.0, if lit { GREEN } else { HALF });
        let number = Rect::from_min_max(pos2(r.min.x, r.max.y - 18.0), r.max);
        if lit { p.fill(number, 0.0, GREEN) }
        mono(p, number.center(), Align2::CENTER_CENTER, &if h == HARMONICS { "ALL".into() } else { (h + 1).to_string() }, 11.0, if lit { BLACK } else { GREEN });
    }
}

fn spectrum(p: &Pen, d: &Desk) {
    let g = graph(WAVES);
    let marks: Vec<_> = (0..HARMONICS).filter(|h| h % 4 == 3 || *h == 0).map(|h| ((h as f32 + 0.5) / HARMONICS as f32, (h + 1).to_string())).collect();
    axes(p, g, &[(1.0, "0"), (0.75, "-12"), (0.5, "-24"), (0.25, "-36"), (0.0, "OFF")], &marks);
    let w = g.width() / HARMONICS as f32;
    let bars = |t: usize, c: Color32, inset: f32| for (h, v) in d.sound.harmonics[t].iter().enumerate().filter(|x| *x.1 > 0) {
        let x = g.min.x + h as f32 * w;
        p.fill(Rect::from_min_max(pos2(x + inset, g.max.y - *v as f32 / 255.0 * g.height()), pos2(x + w - inset, g.max.y)), 0.0, c);
    };
    bars(d.time, HALF, 3.0);
    for (h, v) in d.sound.harmonics[d.time].iter().enumerate() {
        let (x, y) = (g.min.x + h as f32 * w, g.max.y - *v as f32 / 255.0 * g.height());
        p.line(pos2(x + 2.0, y), pos2(x + w - 2.0, y), 2.4, GREEN);
    }
    let r = strip(WAVES);
    left(p, 76.0, r.center().y, "TIME", HALF);
    let tw = r.width() / TIMES as f32;
    for t in 0..TIMES {
        let sum: f32 = d.sound.harmonics[t].iter().map(|v| make::amount(*v).powi(2)).sum::<f32>().sqrt();
        let v = make::drawn(sum.min(1.0)) as f32 / 255.0;
        let cell = Rect::from_min_size(pos2(r.min.x + t as f32 * tw + 1.0, r.min.y), vec2(tw - 2.0, r.height()));
        if t == d.time { p.edge(cell.expand(2.0), 0.0, 1.6, GREEN) } else { p.edge(cell, 0.0, 0.8, DIM) }
        p.fill(Rect::from_min_max(pos2(cell.min.x, cell.max.y - v * cell.height()), cell.max), 0.0, if t == d.time { GREEN } else { HALF });
    }
    // the wave at that time
    let r = Rect::from_min_max(pos2(112.0, 440.0), pos2(1040.0, 518.0));
    left(p, 76.0, r.center().y, "WAVE", HALF);
    segment(p, r, &d.sound.wave[d.time * SEGMENTS / TIMES * SEGMENT..][..SEGMENT], 1.4);
}
/// A segment three times over would hide its steps, so it is there once, as the converter holds each sample.
fn segment(p: &Pen, r: Rect, wave: &[u8], w: f32) {
    let step = r.width() / wave.len() as f32;
    let y = |x: u8| r.center().y - synth_samples::level(x) * r.height() * 0.5;
    let points = wave.iter().enumerate().flat_map(|(i, x)| [pos2(r.min.x + i as f32 * step, y(*x)), pos2(r.min.x + (i + 1) as f32 * step, y(*x))]).collect();
    beam(p, points, w, GREEN);
}

fn drawing(p: &Pen, d: &Desk, chosen: usize, voices: &[(usize, f32, f32)]) {
    let g = graph(DRAW);
    let marks: Vec<_> = (0..=4).map(|i| (i as f32 / 4.0, format!("{}", i * SEGMENT / 4))).collect();
    axes(p, g, &[(1.0, "+127"), (0.75, "+64"), (0.5, "0"), (0.25, "-64"), (0.0, "-127")], &marks);
    segment(p, g, &d.sound.wave[d.segment * SEGMENT..][..SEGMENT], 1.7);
    let r = strip(DRAW);
    left(p, 76.0, r.min.y + 14.0, "SEG", HALF);
    left(p, 76.0, r.min.y + 32.0, &format!("{}", d.segment + 1), GREEN);
    p.edge(r.expand(1.0), 0.0, 1.0, DIM);
    outline(p, r, &desk::peaks(&d.sound.wave, 464), if d.whole { [0.0, 1.0] } else { [d.segment as f32 / SEGMENTS as f32, (d.segment + 1) as f32 / SEGMENTS as f32] });
    let x = r.min.x + d.segment as f32 / SEGMENTS as f32 * r.width();
    p.edge(Rect::from_min_max(pos2(x - 1.5, r.min.y - 3.0), pos2(x + r.width() / SEGMENTS as f32 + 1.5, r.max.y + 3.0)), 0.0, 1.2, GREEN);
    positions(p, r, chosen, voices);
}
/// Where the voices are in the chosen sound.
fn positions(p: &Pen, r: Rect, chosen: usize, voices: &[(usize, f32, f32)]) {
    for (_, at, env) in voices.iter().filter(|v| v.0 == chosen) {
        let x = r.min.x + (at + 0.5) / SEGMENTS as f32 * r.width();
        p.line(pos2(x, r.min.y), pos2(x, r.max.y), 1.6, mix(HALF, BRIGHT, env.clamp(0.0, 1.0)));
    }
}

fn control(p: &Pen, m: &Monitor, ps: &[P1], d: &Desk, chosen: usize, voices: &[(usize, f32, f32)], on: &dyn Fn(Part) -> bool) {
    let g = graph(CONTROL);
    let [looped, start, len, first] = (m.looped)(chosen).map(|i| ps[i].plain());
    let (looped, a, z) = (looped > 0.5, (start - 1.0) / SEGMENTS as f32, ((start - 1.0 + len) / SEGMENTS as f32).min(1.0));
    let first = (first - 1.0) / SEGMENTS as f32;
    let x = |f: f32| g.min.x + f * g.width();
    p.edge(g.expand(1.0), 0.0, 1.0, HALF);
    if looped { p.fill(Rect::from_min_max(pos2(x(a), g.min.y), pos2(x(z), g.max.y)), 0.0, DIM.gamma_multiply(0.45)) }
    outline(p, g, &desk::peaks(&d.sound.wave, 928), [first, 1.0]);
    // where a note starts, above; the loop, below
    let hot = on(Part::Loop(3));
    p.p.add(Shape::convex_polygon([pos2(x(first), g.min.y - 1.0), pos2(x(first) - 6.0, g.min.y - 11.0), pos2(x(first) + 6.0, g.min.y - 11.0)].map(|q| p.at(q)).to_vec(), if hot { BRIGHT } else { GREEN }, Stroke::NONE));
    mono(p, pos2(103.0, g.min.y + 2.0), Align2::RIGHT_CENTER, "START", 11.0, HALF);
    mono(p, pos2(103.0, g.max.y + 11.0), Align2::RIGHT_CENTER, "LOOP", 11.0, HALF);
    let r = Rect::from_min_max(pos2(x(a), g.max.y + 5.0), pos2(x(z), g.max.y + 18.0));
    let hot = on(Part::Loop(2));
    p.line(pos2(g.min.x, r.center().y), pos2(g.max.x, r.center().y), 1.0, DIM);
    if looped { p.fill(r, 0.0, if hot { GREEN } else { HALF }) } else { p.edge(r, 0.0, 1.0, if hot { GREEN } else { HALF }) }
    for e in [r.min.x, r.max.x] { p.line(pos2(e, r.min.y - 3.0), pos2(e, r.max.y + 3.0), 2.4, GREEN) }
    positions(p, g, chosen, voices);
}

fn sample(p: &Pen, d: &Desk, on: &dyn Fn(Part) -> bool) {
    let g = graph(SAMPLE);
    p.edge(g.expand(1.0), 0.0, 1.0, if d.over { GREEN } else { HALF });
    let Some(t) = &d.take else {
        for (i, line) in ["DROP A WAV OR AIFF FILE HERE", "OR PRESS LOAD FILE", "", "IT BECOMES 16384 SAMPLES OF 8 BITS, A WHOLE NUMBER OF CYCLES TO EACH OF 128 SEGMENTS,", "AND IS SAVED WITH THE PROJECT: THE FILE IS NOT NEEDED AFTER THAT"].iter().enumerate() {
            mono(p, pos2(g.center().x, g.center().y - 44.0 + 22.0 * i as f32), Align2::CENTER_CENTER, line, 13.0, if i < 2 { GREEN } else { HALF });
        }
        return;
    };
    let ends = desk::marks(t, &d.wish);
    let long = t.audio.samples.len() as f64 / t.audio.rate;
    let taken = d.got.map_or([0.0, 0.0], |g| [g.3.0, g.3.1].map(|x| (x / long) as f32));
    outline(p, g, &t.peaks, taken);
    for (i, e) in ends.iter().enumerate() {
        let x = g.min.x + e * g.width();
        p.line(pos2(x, g.min.y - 8.0), pos2(x, g.max.y + 8.0), if on(Part::Mark(i as u8)) { 3.0 } else { 1.8 }, GREEN);
        let side = if i == 0 { 1.0 } else { -1.0 };
        p.p.add(Shape::convex_polygon([pos2(x, g.min.y - 9.0), pos2(x + 10.0 * side, g.min.y - 9.0), pos2(x, g.min.y + 3.0)].map(|q| p.at(q)).to_vec(), GREEN, Stroke::NONE));
    }
    let time = |f: f32| format!("{:.2} S", f as f64 * long);
    for e in [0.0, 0.25, 0.5, 0.75, 1.0] { mono(p, pos2(g.min.x + e * g.width(), g.max.y + 16.0), Align2::CENTER_CENTER, &time(e), 11.0, HALF) }
    left(p, 112.0, 368.0, "FILE", HALF);
    left(p, 200.0, 368.0, &format!("{}, {:.2} S AT {:.0} HZ", t.name.to_uppercase().chars().take(40).collect::<String>(), long, t.audio.rate), GREEN);
    let Some((rate, root, sure, (a, b))) = d.got else { return };
    left(p, 112.0, 396.0, "TAKEN", HALF);
    left(p, 200.0, 396.0, &format!("{a:.2} TO {b:.2} S, INTO SOUND {}: THE BRIGHT PART. WHAT DOESN'T FIT IS LEFT OUT", d.into + 1), GREEN);
    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let n = root.round().max(0.0) as usize;
    let cents = ((root - n as f32) * 100.0).round();
    let note = format!("{}{}{}", names[n % 12], n as i32 / 12 - 1, if cents == 0.0 { String::new() } else { format!(" {cents:+}") });
    for (row, name, text, auto, by) in [
        (0u8, "NOTE", note, d.wish.root.is_none(), if d.wish.root.is_some() { "SET BY HAND" } else if sure { "FOUND IN THE RECORDING" } else { "NO CLEAR NOTE IN IT: SET IT BY HAND IF IT HAS ONE" }),
        (1, "RATE", format!("{rate:.0} HZ"), d.wish.rate.is_none(), if d.wish.rate.is_some() { "SET BY HAND" } else { "TO SUIT ITS LENGTH" }),
    ] {
        let y = desk::step(row, 0).center().y;
        left(p, 112.0, y, name, HALF);
        left(p, 200.0, y, &text, GREEN);
        for (k, (t, part)) in [("-", Part::Less(row)), ("+", Part::More(row)), ("AUTO", Part::Auto(row))].into_iter().enumerate() { boxed(p, desk::step(row, k as u8), t, k == 2 && auto, on(part)) }
        left(p, 450.0, y, by, HALF);
    }
    left(p, 112.0, 496.0, &format!("A SOUND HOLDS {:.2} S AT THIS RATE", LENGTH as f64 / rate), HALF);
}

/// The sound as a relief: a line for every other segment, the first at the back, each hiding what is behind it.
fn relief(p: &Pen, d: &Desk, chosen: usize, voices: &[(usize, f32, f32)]) {
    const LINES: usize = 64;
    let (wide, far) = (820.0, vec2(300.0, -330.0));
    let origin = pos2(76.0, 486.0);
    for i in 0..LINES {
        let back = 1.0 - i as f32 / (LINES - 1) as f32;
        let from = origin + far * back;
        let seg = i * SEGMENTS / LINES;
        let wave = &d.sound.wave[seg * SEGMENT..][..SEGMENT];
        let energy = d.sound.energy[seg * TIMES / SEGMENTS] as f32 / 255.0;
        let points: Vec<Pos2> = wave.iter().enumerate().map(|(k, x)| from + vec2(wide * k as f32 / SEGMENT as f32, -44.0 * energy * synth_samples::level(*x))).collect();
        let mut m = Mesh::default();
        for (k, q) in points.iter().enumerate() {
            m.colored_vertex(p.at(*q), BLACK);
            m.colored_vertex(p.at(pos2(q.x, from.y + 46.0)), Color32::TRANSPARENT);
            if k > 0 {
                let n = 2 * k as u32;
                m.add_triangle(n - 2, n - 1, n);
                m.add_triangle(n - 1, n, n + 1);
            }
        }
        p.p.add(Shape::mesh(m));
        let here = voices.iter().any(|v| v.0 == chosen && v.1 as usize * LINES / SEGMENTS == i);
        let c = if here { BRIGHT } else { mix(GREEN, DIM, back * 0.75) };
        p.p.add(Shape::line(points.into_iter().map(|q| p.at(q)).collect(), Stroke::new(if here { 2.0 } else { 1.0 } * p.s, c)));
    }
    left(p, 912.0, 512.0, "END", HALF);
    left(p, 330.0, 158.0, "START", HALF);
}
