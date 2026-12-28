//! Painting. All coordinates are design points, scaled on the way out.
use super::*;
use egui::{Align2, FontId, LayerId, Mesh, Painter, Shape, Stroke, StrokeKind};

const DARK: Color32 = Color32::from_rgb(0x1d, 0x1c, 0x1b);
const LED: Color32 = Color32::from_rgb(0xff, 0x4a, 0x2e);
const AMBER: Color32 = Color32::from_rgb(0xff, 0xb0, 0x45);

pub fn preset_window(panel_width: f32) -> Rect {
    Rect::from_min_size(pos2(panel_width - 340.0, 13.0), vec2(230.0, 28.0))
}
fn slot(r: Rect) -> Rect {
    Rect::from_min_max(pos2(r.center().x - 3.0, r.min.y + 14.0), pos2(r.center().x + 3.0, r.max.y - 24.0))
}
pub fn fader_travel(r: Rect) -> f32 {
    slot(r).height() - 16.0
}
fn switch_slot(r: Rect, n: usize) -> Rect {
    let h = 17.0 * n as f32;
    Rect::from_center_size(pos2(r.min.x + 17.0, r.center().y - 5.0), vec2(14.0, h))
}
/// The normalised value of the switch position nearest `y`.
pub fn switch_pos(r: Rect, n: usize, y: f32) -> f32 {
    let s = switch_slot(r, n);
    let i = ((y - s.min.y) / s.height() * n as f32).floor().clamp(0.0, n as f32 - 1.0);
    i / (n as f32 - 1.0).max(1.0)
}

struct Pen {
    p: Painter,
    s: f32,
    style: Style,
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_premultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}
fn shade(a: u8) -> Color32 { Color32::from_black_alpha(a) }
fn shine(a: u8) -> Color32 { Color32::from_white_alpha(a) }

impl Pen {
    fn ink(&self) -> Color32 { self.style.ink }
    /// The highlight on an edge cut into the panel; faint on black.
    fn bevel(&self) -> Color32 { shine(if self.style.bars { 110 } else { 28 }) }
    fn at(&self, p: Pos2) -> Pos2 { (p.to_vec2() * self.s).to_pos2() }
    fn r(&self, r: Rect) -> Rect { Rect::from_min_max(self.at(r.min), self.at(r.max)) }
    fn fill(&self, r: Rect, round: f32, c: Color32) { self.p.rect_filled(self.r(r), round * self.s, c); }
    fn edge(&self, r: Rect, round: f32, w: f32, c: Color32) {
        self.p.rect_stroke(self.r(r), round * self.s, Stroke::new(w * self.s, c), StrokeKind::Inside);
    }
    fn line(&self, a: Pos2, b: Pos2, w: f32, c: Color32) {
        self.p.line_segment([self.at(a), self.at(b)], Stroke::new(w * self.s, c));
    }
    fn text(&self, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) {
        self.p.text(self.at(at), a, t, FontId::proportional(size * self.s), c);
    }
    /// Colours at heights 0..1 down the rectangle.
    fn grad(&self, r: Rect, stops: &[(f32, Color32)]) {
        let r = self.r(r);
        let mut m = Mesh::default();
        for (i, (t, c)) in stops.iter().enumerate() {
            let y = r.min.y + r.height() * t;
            m.colored_vertex(pos2(r.min.x, y), *c);
            m.colored_vertex(pos2(r.max.x, y), *c);
            if i > 0 {
                let k = 2 * i as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1);
            }
        }
        self.p.add(Shape::mesh(m));
    }
    /// A disc lit from the top left: `a` on the lit edge, `b` on the far one.
    fn disc(&self, c: Pos2, r: f32, a: Color32, b: Color32) {
        let (c, r) = (self.at(c), r * self.s);
        let mut m = Mesh::default();
        m.colored_vertex(c, mix(a, b, 0.5));
        const N: u32 = 48;
        for i in 0..N {
            let t = std::f32::consts::TAU * i as f32 / N as f32;
            let d = vec2(t.cos(), t.sin());
            let lit = (d.x * -0.45 + d.y * -0.89) * 0.5 + 0.5;
            m.colored_vertex(c + d * r, mix(b, a, lit));
            m.add_triangle(0, 1 + i, 1 + (i + 1) % N);
        }
        self.p.add(Shape::mesh(m));
        // a hairline of the same tone hides the polygon's hard edge
        self.p.circle_stroke(c, r, Stroke::new(1.0f32, mix(a, b, 0.6)));
    }
    fn shadow(&self, r: Rect, round: f32, drop: f32, blur: f32, alpha: u8) {
        let shape = egui::epaint::RectShape::filled(self.r(r.translate(vec2(0.0, drop))), round * self.s, shade(alpha))
            .with_blur_width(blur * self.s);
        self.p.add(shape);
    }
    fn screw(&self, c: Pos2, turn: f32) {
        self.disc(c + vec2(0.0, 1.0), 5.4, shade(70), shade(70));
        self.disc(c, 5.0, Color32::from_gray(0xd8), Color32::from_gray(0x70));
        let d = vec2(turn.cos(), turn.sin()) * 3.6;
        self.line(c - d, c + d, 1.5, Color32::from_gray(0x35));
    }
    fn led(&self, c: Pos2, on: bool, col: Color32) {
        if on {
            for (r, a) in [(11.0, 0.10), (8.0, 0.18), (6.0, 0.30)] {
                self.p.circle_filled(self.at(c), r * self.s, col.gamma_multiply(a));
            }
        }
        self.disc(c, 4.2, DARK, Color32::from_gray(0x70));
        let core = if on { col } else { mix(col, DARK, 0.75) };
        self.disc(c, 3.2, mix(core, Color32::WHITE, if on { 0.5 } else { 0.1 }), core);
    }
}

fn wood(p: &Pen, r: Rect) {
    let (a, b) = (Color32::from_rgb(0x7a, 0x48, 0x28), Color32::from_rgb(0x4a, 0x29, 0x16));
    p.grad(r, &[(0.0, a), (0.5, mix(a, b, 0.4)), (1.0, b)]);
    let mut seed = synth_noise(r.min.x as u32 + 7);
    for i in 0..15 {
        let x = r.min.x + r.width() * (i as f32 + 0.5 * seed()) / 15.0;
        let (amp, ph) = (1.5 * seed(), 6.0 * seed());
        let c = if seed() > 0.35 { shade(20 + (seed() * 45.0) as u8) } else { shine((seed() * 16.0) as u8) };
        let pts: Vec<Pos2> = (0..=24).map(|k| {
            let t = k as f32 / 24.0;
            let x = (x + amp * (ph + t * 5.0).sin()).clamp(r.min.x, r.max.x);
            p.at(pos2(x, r.min.y + r.height() * t))
        }).collect();
        p.p.add(Shape::line(pts, Stroke::new((0.5 + seed()) * p.s, c)));
    }
}
fn synth_noise(mut s: u32) -> impl FnMut() -> f32 {
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s >> 8) as f32 / 16777216.0
    }
}

fn fader(p: &Pen, r: Rect, v: f32, ghost: Option<f32>, hot: bool) {
    let s = slot(r);
    let y = |v: f32| s.max.y - 8.0 - v * (s.height() - 16.0);
    for i in 0..=10 {
        let w = if i % 5 == 0 { 9.0 } else { 6.0 };
        let yy = y(i as f32 / 10.0);
        for side in [-1.0, 1.0] {
            let x = s.center().x + side * 7.0;
            p.line(pos2(x, yy), pos2(x + side * w * 0.8, yy), 0.9, p.ink().gamma_multiply(0.75));
        }
    }
    p.fill(s.expand(1.5).translate(vec2(0.0, 0.8)), 4.0, p.bevel());
    p.fill(s.expand(1.0), 4.0, DARK);
    p.grad(s.shrink2(vec2(1.0, 3.0)), &[(0.0, Color32::BLACK), (0.15, DARK), (1.0, Color32::from_gray(0x2c))]);
    if let Some(g) = ghost {
        let yy = y(g);
        p.line(pos2(s.min.x - 9.0, yy), pos2(s.max.x + 9.0, yy), 2.0, AMBER);
    }
    let cap = Rect::from_center_size(pos2(s.center().x, y(v)), vec2(22.0, 15.0));
    p.shadow(cap, 3.0, 4.0, 7.0, 150);
    p.fill(cap, 2.0, Color32::from_gray(0x18));
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.grad(cap.shrink(1.0), &[(0.0, g(0x78)), (0.12, g(0x50)), (0.45, g(0x2a)), (0.55, g(0x2a)), (0.88, g(0x44)), (1.0, g(0x20))]);
    for k in [-4.6, -3.0, 3.0, 4.6] {
        let yy = cap.center().y + k;
        p.line(pos2(cap.min.x + 2.0, yy), pos2(cap.max.x - 2.0, yy), 0.6, shade(120));
    }
    p.line(pos2(cap.min.x + 1.0, cap.center().y), pos2(cap.max.x - 1.0, cap.center().y), 1.7, Color32::from_gray(0xf2));
}

fn knob(p: &Pen, r: Rect, v: f32, ghost: Option<f32>, hot: bool) {
    let c = pos2(r.center().x, r.center().y - 6.0);
    let ang = |v: f32| (135.0 + 270.0 * v).to_radians();
    let dir = |v: f32| vec2(ang(v).cos(), ang(v).sin());
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(c + d * 21.0, c + d * if i % 5 == 0 { 26.0 } else { 24.0 }, 1.0, p.ink());
    }
    if let Some(g) = ghost { p.line(c + dir(g) * 20.0, c + dir(g) * 27.0, 2.4, AMBER) }
    p.shadow(Rect::from_center_size(c, vec2(36.0, 36.0)), 18.0, 5.0, 9.0, 150);
    p.disc(c, 18.0, Color32::from_gray(0x50), Color32::from_gray(0x10));
    for i in 0..30 {
        let t = std::f32::consts::TAU * i as f32 / 30.0;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * 15.4, c + d * 17.8, 0.9, shade(130));
    }
    let k = if hot { 0x12 } else { 0 };
    p.disc(c, 14.0, Color32::from_gray(0x74 + k), Color32::from_gray(0x2a + k));
    p.disc(c, 12.8, Color32::from_gray(0x46 + k), Color32::from_gray(0x38 + k));
    p.line(c + dir(v) * 5.0, c + dir(v) * 17.0, 2.2, Color32::from_gray(0xf2));
}

fn switch(p: &Pen, r: Rect, names: &[&str], v: f32, hot: bool) {
    let n = names.len();
    let s = switch_slot(r, n);
    let step = s.height() / n as f32;
    let sel = (v * (n as f32 - 1.0)).round() as usize;
    p.fill(s.expand(1.5).translate(vec2(0.0, 0.8)), 3.0, p.bevel());
    p.fill(s.expand(1.0), 3.0, DARK);
    for (i, name) in names.iter().enumerate() {
        let y = s.min.y + step * (i as f32 + 0.5);
        let on = i == sel;
        p.line(pos2(s.max.x + 3.0, y), pos2(s.max.x + 6.0, y), 0.9, p.ink());
        p.text(pos2(s.max.x + 8.0, y), Align2::LEFT_CENTER, name, 9.5, if on { p.ink() } else { p.ink().gamma_multiply(0.72) });
    }
    let cap = Rect::from_center_size(pos2(s.center().x, s.min.y + step * (sel as f32 + 0.5)), vec2(12.0, step - 2.0));
    let g = |x: u8| Color32::from_gray(x + if hot { 10 } else { 0 });
    p.fill(cap.translate(vec2(0.0, 1.5)), 2.0, Color32::BLACK);
    p.grad(cap, &[(0.0, g(0xf0)), (0.2, g(0xcc)), (0.8, g(0x98)), (1.0, g(0x60))]);
    for k in [-3.0, 0.0, 3.0] {
        let y = cap.center().y + k;
        p.line(pos2(cap.min.x + 2.0, y), pos2(cap.max.x - 2.0, y), 0.9, shade(130));
    }
}

fn button(p: &Pen, r: Rect, on: bool, ghost: Option<f32>, hot: bool) {
    let c = pos2(r.center().x, r.center().y + 1.0);
    p.led(c - vec2(0.0, 21.0), on, LED);
    let cap = Rect::from_center_size(c + vec2(0.0, if on { 1.0 } else { 0.0 }), vec2(21.0, 21.0));
    p.fill(Rect::from_center_size(c, vec2(25.0, 25.0)).translate(vec2(0.0, 0.8)), 3.0, p.bevel());
    p.fill(Rect::from_center_size(c, vec2(25.0, 25.0)), 3.0, Color32::from_gray(0x08));
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.fill(cap, 2.0, g(0x20));
    p.grad(cap.shrink(1.0), &[(0.0, g(if on { 0x5a } else { 0x8a })), (0.1, g(if on { 0x46 } else { 0x62 })), (0.9, g(0x3c)), (1.0, g(0x24))]);
    if ghost.is_some() { p.edge(cap.expand(3.5), 4.0, 1.4, AMBER) }
}

fn key(p: &Pen, r: Rect, black: bool, down: bool) {
    if black {
        p.shadow(r, 2.0, 3.0, 5.0, if down { 90 } else { 170 });
        p.fill(r, 2.0, Color32::from_gray(0x0c));
        let top = Rect::from_min_max(r.min + vec2(2.0, 0.0), pos2(r.max.x - 2.0, r.max.y - if down { 3.0 } else { 8.0 }));
        p.grad(top, &[(0.0, Color32::from_gray(0x20)), (0.85, Color32::from_gray(0x36)), (1.0, Color32::from_gray(0x5c))]);
    } else {
        let r = r.shrink2(vec2(0.6, 0.0));
        let (a, b) = if down { (0xb8, 0xd6) } else { (0xd6, 0xf4) };
        p.fill(r, 2.0, Color32::from_gray(0x6a));
        p.grad(Rect::from_min_max(r.min, r.max - vec2(0.0, if down { 1.0 } else { 5.0 })),
            &[(0.0, Color32::from_gray(a - 60)), (0.08, Color32::from_gray(a)), (1.0, Color32::from_rgb(b, b - 2, b - 10))]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(ctx: &egui::Context, s: f32, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let p = Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style };
    let (w, h) = (l.size.x, l.size.y);
    p.p.rect_filled(ctx.screen_rect(), 0.0, Color32::from_gray(0x12));

    // body: enamelled steel between two wooden cheeks
    let body = Rect::from_min_max(pos2(CHEEK, 0.0), pos2(w - CHEEK, h));
    p.grad(body, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(99);
    for i in 0..140 {
        let y = h * i as f32 / 140.0 + rnd() * 3.0;
        let c = if rnd() > 0.5 { shine((rnd() * if def.style.bars { 3.0 } else { 1.6 }) as u8) } else { shade((rnd() * 7.0) as u8) };
        p.line(pos2(CHEEK, y), pos2(w - CHEEK, y), 0.7, c);
    }

    // header
    let head = Rect::from_min_max(pos2(CHEEK, 0.0), pos2(w - CHEEK, HEADER));
    p.grad(head, &[(0.0, Color32::from_gray(0x3a)), (0.06, Color32::from_gray(0x2a)), (1.0, Color32::from_gray(0x1a))]);
    p.line(head.left_bottom(), head.right_bottom(), 1.2, shade(200));
    p.line(head.left_bottom() + vec2(0.0, 1.2), head.right_bottom() + vec2(0.0, 1.2), 1.0, shine(120));
    p.text(pos2(CHEEK + 32.0, 26.0), Align2::LEFT_CENTER, def.name, 27.0, Color32::from_rgb(0xee, 0xe9, 0xdc));
    p.text(pos2(CHEEK + 152.0, 29.0), Align2::LEFT_CENTER, def.tagline, 11.0, Color32::from_gray(0x9a));
    let sounding = sh.sounding();
    p.led(pos2(CHEEK + 380.0, 28.0), sounding != 0, LED);
    p.text(pos2(CHEEK + 391.0, 28.0), Align2::LEFT_CENTER, "GATE", 9.5, Color32::from_gray(0x9a));
    p.led(pos2(CHEEK + 440.0, 28.0), sh.learning().is_some(), AMBER);
    p.text(pos2(CHEEK + 451.0, 28.0), Align2::LEFT_CENTER, "LEARN", 9.5, Color32::from_gray(0x9a));

    // the display shows the preset, or the control being pointed at
    let d = preset_window(w);
    p.fill(d.expand(2.0), 4.0, Color32::from_gray(0x08));
    p.grad(d, &[(0.0, Color32::from_rgb(0x1a, 0x09, 0x04)), (1.0, Color32::from_rgb(0x2c, 0x10, 0x06))]);
    let shown = if let Some(i) = sh.learning() {
        format!("Move a control for {}", ps[i].name())
    } else if let Some(Hit::Control(i)) = v.hover {
        format!("{}  {}", ps[i].name(), ps[i].text(ps[i].value()))
    } else if preset.is_empty() {
        "Init".into()
    } else {
        preset.into()
    };
    p.text(d.center(), Align2::CENTER_CENTER, &shown, 13.0, AMBER);
    p.grad(Rect::from_min_max(d.min, pos2(d.max.x, d.center().y)), &[(0.0, shine(26)), (1.0, shine(6))]);
    for (x, dir, id) in [(d.min.x - 15.0, -1.0, -1), (d.max.x + 15.0, 1.0, 1)] {
        let b = Rect::from_center_size(pos2(x, d.center().y), vec2(20.0, 22.0));
        let k = if v.hover == Some(Hit::Preset(id)) { 0x18 } else { 0 };
        p.fill(b.translate(vec2(0.0, 1.5)), 3.0, Color32::BLACK);
        p.grad(b, &[(0.0, Color32::from_gray(0x70 + k)), (0.15, Color32::from_gray(0x4c + k)), (1.0, Color32::from_gray(0x34 + k))]);
        let c = b.center();
        let tri = [c + vec2(4.0 * dir, 0.0), c + vec2(-3.0 * dir, -5.0), c + vec2(-3.0 * dir, 5.0)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, Color32::from_gray(0xe0), Stroke::NONE));
    }

    for (r, title, accent) in &l.sections {
        if !def.style.bars {
            // printed: an outline, broken by the title
            let r = Rect::from_min_max(r.min + vec2(0.0, 8.0), r.max);
            p.edge(r, 5.0, 1.2, p.ink().gamma_multiply(0.75));
            let half = title.len() as f32 * 4.3 + 8.0;
            let gap = Rect::from_center_size(pos2(r.center().x, r.min.y), vec2(half * 2.0, 6.0));
            p.fill(gap, 0.0, mix(def.style.top, def.style.bottom, r.min.y / h));
            p.text(pos2(r.center().x, r.min.y), Align2::CENTER_CENTER, title, 12.0, *accent);
            continue;
        }
        p.edge(r.translate(vec2(0.0, 1.0)), 4.0, 1.0, shine(120));
        p.edge(*r, 4.0, 1.0, shade(90));
        let bar = Rect::from_min_size(r.min, vec2(r.width(), 18.0));
        p.fill(bar, 4.0, *accent);
        p.grad(bar.shrink2(vec2(2.0, 1.0)), &[(0.0, shine(50)), (0.4, shine(8)), (1.0, shade(30))]);
        p.text(bar.center(), Align2::CENTER_CENTER, title, 11.0, Color32::from_rgb(0xfb, 0xf7, 0xec));
    }
    for c in &l.controls {
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        let ghost = sh.ghost(c.index);
        if sh.learning() == Some(c.index) {
            p.fill(c.rect.shrink(1.0), 4.0, AMBER.gamma_multiply(0.45));
        }
        match c.kind {
            Kind::Fader => fader(&p, c.rect, q.value(), ghost, hot),
            Kind::Knob => knob(&p, c.rect, q.value(), ghost, hot),
            Kind::Button => button(&p, c.rect, q.value() > 0.5, ghost, hot),
            Kind::Switch(names) => switch(&p, c.rect, names, q.value(), hot),
        }
        let y = c.rect.max.y - 9.0;
        p.text(pos2(c.rect.center().x, y + 0.8), Align2::CENTER_CENTER, c.label, 10.0, if def.style.bars { shine(120) } else { shade(120) });
        p.text(pos2(c.rect.center().x, y), Align2::CENTER_CENTER, c.label, 10.0, p.ink());
    }

    // keyboard
    let bed = Rect::from_min_max(pos2(CHEEK, h - KEYS_H + 2.0), pos2(w - CHEEK, h));
    p.fill(bed, 0.0, Color32::from_gray(0x10));
    for black in [false, true] {
        for (n, r, b) in l.keys.iter().filter(|k| k.2 == black) {
            key(&p, *r, *b, sounding >> *n & 1 == 1);
        }
    }
    p.grad(Rect::from_min_size(pos2(CHEEK, h - KEYS_H + 8.0), vec2(w - 2.0 * CHEEK, 9.0)), &[(0.0, shade(150)), (1.0, shade(0))]);
    p.fill(Rect::from_min_size(pos2(CHEEK, h - KEYS_H + 4.0), vec2(w - 2.0 * CHEEK, 4.0)), 0.0, Color32::from_rgb(0x8c, 0x1f, 0x1c));

    for x in [0.0, w - CHEEK] { wood(&p, Rect::from_min_size(pos2(x, 0.0), vec2(CHEEK, h))) }
    p.line(pos2(CHEEK, 0.0), pos2(CHEEK, h), 1.6, shade(150));
    p.line(pos2(w - CHEEK, 0.0), pos2(w - CHEEK, h), 1.6, shade(150));
    for (i, x) in [CHEEK + 14.0, w - CHEEK - 14.0].into_iter().enumerate() { p.screw(pos2(x, 27.0), 0.6 + 1.9 * i as f32) }
    for i in 1..=3 {
        let k = 4.0 * i as f32;
        p.line(pos2(w - k - 2.0, h - 2.0), pos2(w - 2.0, h - k - 2.0), 1.0, shine(120));
    }
    if let Some(k) = v.resize_to {
        let t = format!("{:.0} %", k * 100.0);
        p.text(pos2(w - 30.0, h - 22.0), Align2::RIGHT_BOTTOM, &t, 20.0, LED);
    }
}

/// The open preset list, over the controls.
pub(super) fn list(ctx: &egui::Context, s: f32, def: &Panel, items: &[(Rect, Option<usize>, &str)], over: Option<usize>, current: &str, about: &str) {
    let p = Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style };
    let (w, h) = (def.size.0 as f32, def.size.1 as f32);
    let r = Rect::from_min_max(pos2(CHEEK + 8.0, HEADER + 6.0), pos2(w - CHEEK - 8.0, h - KEYS_H - 4.0));
    p.shadow(r, 5.0, 4.0, 10.0, 170);
    p.fill(r, 5.0, Color32::from_rgb(0x1a, 0x0c, 0x07));
    p.edge(r, 5.0, 1.2, AMBER.gamma_multiply(0.5));
    p.text(pos2(r.min.x + 14.0, r.max.y - 15.0), Align2::LEFT_CENTER, about, 12.0, AMBER.gamma_multiply(0.8));
    for (r, i, text) in items {
        let at = pos2(r.min.x + if i.is_some() { 16.0 } else { 4.0 }, r.center().y);
        if i.is_none() {
            p.text(at, Align2::LEFT_CENTER, &text.to_uppercase(), 10.5, AMBER.gamma_multiply(0.65));
            continue;
        }
        if *i == over { p.fill(*r, 3.0, AMBER.gamma_multiply(0.22)) }
        if *text == current { p.led(pos2(r.min.x + 7.0, r.center().y), true, LED) }
        p.text(at, Align2::LEFT_CENTER, text, 13.0, AMBER);
    }
}
