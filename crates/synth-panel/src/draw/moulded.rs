//! The moulded look: a grey plastic case cut into sections by grooves, sliders with long caps in recesses, plain black
//! knobs, a two-and-a-half-octave keyboard, and the playing controls with their bender at its left.
use super::*;
use egui::Rangef;

/// The raised plate, from the lip at the back to where the keys begin, and the grooves across it.
const PLATE: Rangef = Rangef { min: 26.0, max: 296.0 };
const EDGE: f32 = 24.0;
const TITLES: f32 = 28.0;
const TOP: f32 = 54.0;
const BOTTOM: f32 = 216.0;
/// The block of playing controls, and the case right of the keys.
const LEFT: f32 = 184.0;
const RIGHT: f32 = 70.0;

const CAP: Vec2 = vec2(18.0, 44.0);
/// Between the positions of a slider switch.
const STEP: f32 = 20.0;
const KNOB: f32 = 19.0;
/// How far the bender lever goes to each side.
pub const BEND: f32 = 34.0;
const YELLOW: Color32 = Color32::from_rgb(0xf0, 0xd8, 0x2c);
const POINTER: Color32 = Color32::from_rgb(0xff, 0x8a, 0x2a);

pub fn lettering() -> egui::FontFamily {
    egui::FontFamily::Name("grotesque".into())
}

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(EDGE, TOP), pos2(w - EDGE, BOTTOM)),
        keys: Rect::from_min_max(pos2(LEFT + 2.0, PLATE.max + 6.0), pos2(w - RIGHT, h - 10.0)),
        range: (41, 72),
        black_h: 176.0,
        wheels: Vec::new(),
        bender: Some(Rect::from_min_max(pos2(32.0, 526.0), pos2(152.0, 566.0))),
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(486.0, 241.0), vec2(230.0, 28.0)),
        effects: Rect::from_min_size(pos2(756.0, 243.0), vec2(76.0, 24.0)),
        list: Rect::from_min_max(pos2(EDGE, TITLES + 2.0), pos2(w - EDGE, BOTTOM - 2.0)),
    }
}

/// The recess a slider runs in.
fn recess(c: Pos2, r: Rect) -> Rect {
    Rect::from_min_max(pos2(c.x - 11.0, r.min.y + 30.0), pos2(c.x + 11.0, r.max.y - 16.0))
}
/// The heights between which a slider's line moves.
pub fn travel(r: Rect) -> Rangef {
    Rangef::new(r.min.y + 30.0 + CAP.y / 2.0 + 4.0, r.max.y - 16.0 - CAP.y / 2.0 - 4.0)
}
fn middle(c: &Placed) -> Pos2 {
    pos2(c.x, travel(c.rect).center())
}
fn knob_middle(c: &Placed) -> Pos2 {
    pos2(c.x, c.rect.min.y + 90.0f32.min(c.rect.height() * 0.6))
}
/// A rotary switch's positions, 30 degrees apart about the top.
fn rotary_dir(i: usize, n: usize) -> Vec2 {
    let a = (-90.0 + 30.0 * (i as f32 - (n as f32 - 1.0) / 2.0)).to_radians();
    vec2(a.cos(), a.sin())
}
/// Between push buttons.
const BUTTONS: f32 = 33.0;
fn button_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + BUTTONS * (i as f32 - (n as f32 - 1.0) / 2.0)
}
fn slide_x(c: &Placed, i: usize, n: usize) -> f32 {
    c.x + 19.0 * (i as f32 - (n as f32 - 1.0) / 2.0)
}

pub(crate) fn pointed(c: &Placed, now: f32, at: Pos2, dragging: bool) -> Option<f32> {
    let nearest = |n: usize, off: &dyn Fn(usize) -> f32| (0..n).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0);
    let share = |i: usize, n: usize| i as f32 / (n as f32 - 1.0).max(1.0);
    match c.kind {
        Kind::Switch(names) => {
            let (n, y) = (names.len(), middle(c).y);
            // from the top of the cap at the first position to its foot at the last, not the title above
            let on = (at.y - y).abs() < STEP * (n as f32 - 1.0) / 2.0 + CAP.y / 2.0;
            (on || dragging).then(|| share(nearest(n, &|i| (at.y - y - STEP * (i as f32 - (n as f32 - 1.0) / 2.0)).abs()), n))
        }
        Kind::Slide(names) => {
            let i = nearest(names.len(), &|i| (at.x - slide_x(c, i, names.len())).abs());
            Some(share(names[i].1 as usize, names.len()))
        }
        Kind::Choice(names) => {
            let i = nearest(names.len(), &|i| (at.x - button_x(c, i, names.len())).abs());
            let to = names[i].1 as f32 / names.len() as f32;
            // the one that is on goes off
            Some(if (to - now).abs() < 1e-3 { 0.0 } else { to })
        }
        // the knob itself is dragged; only its labels are pointed at
        Kind::Rotary(names) => {
            let d = at - knob_middle(c);
            let n = names.len();
            ((KNOB + 1.0..KNOB + 28.0).contains(&d.length()) && d.y < 5.0).then(|| share(nearest(n, &|i| -rotary_dir(i, n).dot(d.normalized())), n))
        }
        _ => None,
    }
}

impl Pen {
    pub(super) fn bold(&self, at: Pos2, a: Align2, t: &str, size: f32, c: Color32) -> f32 {
        self.p.text(self.at(at), a, t, FontId::new(size * self.s, lettering()), c).width() / self.s
    }
    pub(super) fn path(&self, at: Pos2, pts: &[(f32, f32)], w: f32) {
        let pts = pts.iter().map(|(x, y)| self.at(at + vec2(*x, *y))).collect();
        self.p.add(Shape::line(pts, Stroke::new(w * self.s, self.ink())));
    }
    /// Print of one or more lines, centred on `at` in height; a line may be a symbol. See `MOULDED`.
    pub(super) fn lines(&self, at: Pos2, a: Align2, t: &str, size: f32) {
        let n = t.split('\n').count() as f32;
        for (i, line) in t.split('\n').enumerate() {
            let y = at.y + (i as f32 - (n - 1.0) / 2.0) * (size + 1.2);
            let sign: &[(f32, f32)] = match line {
                "~tri" => &[(-6.0, 0.0), (-3.0, -3.0), (3.0, 3.0), (6.0, 0.0)],
                "~square" => &[(-6.0, 3.0), (-6.0, -3.0), (0.0, -3.0), (0.0, 3.0), (6.0, 3.0), (6.0, -3.0)],
                "~pulse" => &[(-6.0, 3.0), (-6.0, -3.0), (-3.5, -3.0), (-3.5, 3.0), (3.5, 3.0), (3.5, -3.0), (6.0, -3.0), (6.0, 3.0)],
                "~saw" => &[(-6.0, 3.0), (5.0, -3.0), (5.0, 3.0)],
                "~fall" => &[(-5.0, 3.0), (-5.0, -3.0), (6.0, 3.0)],
                "~sine" => &[(-6.0, 0.0), (-5.0, -1.9), (-3.0, -3.0), (-1.0, -1.9), (0.0, 0.0), (1.0, 1.9), (3.0, 3.0), (5.0, 1.9), (6.0, 0.0)],
                "~env" => &[(-6.5, 3.0), (-3.5, -3.0), (-1.0, -0.8), (3.0, -0.8), (6.5, 3.0)],
                "~dip" => &[(-6.5, -3.0), (-3.5, 3.0), (-1.0, 0.8), (3.0, 0.8), (6.5, -3.0)],
                "~gate" => &[(-6.5, 3.0), (-3.0, 3.0), (-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (6.5, 3.0)],
                _ => {
                    self.bold(pos2(at.x, y), Align2([a.x(), egui::Align::Center]), &line.to_uppercase(), size, self.ink());
                    continue;
                }
            };
            self.path(pos2(at.x - 6.5 * a.x().to_sign(), y), sign, 0.9);
        }
    }
    /// A groove: a dark cut with a lit far edge.
    fn groove(&self, a: Pos2, b: Pos2) {
        let off = if a.x == b.x { vec2(1.3, 0.0) } else { vec2(0.0, 1.3) };
        self.line(a + off, b + off, 1.0, shine(14));
        self.line(a, b, 1.7, Color32::from_gray(0x2e));
    }
    fn lamp(&self, c: Pos2, on: bool, col: Color32) {
        let r = Rect::from_center_size(c, vec2(12.0, 5.5));
        if on {
            for (grow, a) in [(5.0, 0.12), (3.0, 0.2), (1.6, 0.35)] { self.fill(r.expand(grow), 2.0 + grow, col.gamma_multiply(a)) }
        }
        self.fill(r.expand(1.0), 1.0, Color32::from_gray(0x24));
        let core = if on { col } else { mix(col, Color32::BLACK, 0.68) };
        self.grad(r, &[(0.0, mix(core, Color32::WHITE, if on { 0.45 } else { 0.12 })), (0.5, core), (1.0, mix(core, Color32::BLACK, 0.2))]);
    }
}

fn cap(p: &Pen, c: Pos2, line: Color32, hot: bool) {
    let r = Rect::from_center_size(c, CAP);
    p.shadow(r.translate(vec2(2.5, 0.0)), 3.0, 3.0, 7.0, 150);
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.fill(r, 2.5, g(0x12));
    // both ends rise to a ridge either side of the line
    p.grad(r.shrink2(vec2(1.2, 1.5)), &[
        (0.0, g(0x44)), (0.06, g(0x2c)), (0.30, g(0x20)), (0.42, g(0x3a)), (0.5, g(0x18)), (0.58, g(0x34)), (0.7, g(0x24)), (0.94, g(0x1c)), (1.0, g(0x0c)),
    ]);
    for k in [-17.0, -14.5, -12.0, -9.5, 9.5, 12.0, 14.5, 17.0] {
        p.line(pos2(r.min.x + 2.5, c.y + k), pos2(r.max.x - 2.5, c.y + k), 0.7, shade(120));
    }
    p.line(pos2(r.min.x + 0.8, c.y), pos2(r.max.x - 0.8, c.y), 2.2, line);
}

fn cut(p: &Pen, r: Rect, slit: Rangef) {
    let case = mix(p.style.top, p.style.bottom, 0.6);
    p.fill(r, 1.0, mix(case, Color32::BLACK, 0.10));
    p.line(r.left_top(), r.left_bottom(), 1.5, Color32::from_gray(0x2e));
    p.line(r.left_bottom(), r.right_bottom(), 1.5, Color32::from_gray(0x2e));
    p.line(r.right_top(), r.right_bottom(), 1.0, shine(16));
    p.line(r.left_top(), r.right_top(), 1.0, shine(16));
    p.fill(Rect::from_x_y_ranges(Rangef::new(r.center().x - 4.0, r.center().x + 4.0), slit), 0.5, Color32::from_gray(0x0c));
}

/// `steps`: the slider counts these instead of 0 to 10. `sides`: how far the scale reaches, and whether it ends there and
/// is numbered.
fn slider(p: &Pen, c: &Placed, q: &P1, ghost: Option<f32>, hot: bool, sides: [(f32, bool); 2]) {
    let t = travel(c.rect);
    let y = |v: f32| t.max - v * t.span();
    let n = q.steps().unwrap_or(10);
    for (side, (reach, end)) in [-1.0, 1.0].into_iter().zip(sides).filter(|x| x.1.0 > 0.0) {
        for i in 0..=n {
            let yy = y(i as f32 / n as f32);
            let numbered = end && (i == 0 || i == n || 2 * i == n);
            p.line(pos2(c.x + side * 12.5, yy), pos2(c.x + side * reach, yy), 0.9, p.ink().gamma_multiply(if numbered { 1.0 } else { 0.9 }));
            if numbered {
                // the number sits on its line, in a gap left in the scale
                let at = pos2(c.x + side * (reach + 1.0), yy);
                p.bold(at, if side < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, &i.to_string(), 6.2, p.ink());
            }
        }
    }
    cut(p, recess(middle(c), c.rect), t.expand(6.0));
    if let Some(g) = ghost { p.line(pos2(c.x - 14.0, y(g)), pos2(c.x + 14.0, y(g)), 2.4, AMBER) }
    cap(p, pos2(c.x, y(q.value())), c.accent, hot);
}

fn slider_switch(p: &Pen, c: &Placed, names: &[&str], v: f32, hot: bool) {
    let (n, m) = (names.len() as f32, middle(c));
    let y = |i: f32| m.y + STEP * (i - (n - 1.0) / 2.0);
    cut(p, recess(m, c.rect), Rangef::new(y(0.0) - 5.0, y(n - 1.0) + 5.0));
    let side = if c.x - c.rect.min.x > c.rect.max.x - c.x { -1.0 } else { 1.0 };
    for (i, name) in names.iter().enumerate() {
        let y = y(i as f32);
        p.line(pos2(c.x + side * 12.5, y), pos2(c.x + side * 16.5, y), 0.9, p.ink());
        p.lines(pos2(c.x + side * 18.5, y), if side < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, name, 6.2);
    }
    cap(p, pos2(c.x, y((v * (n - 1.0)).round())), YELLOW, hot);
}

fn slide(p: &Pen, c: &Placed, names: &[(&str, u8)], v: f32, hot: bool) {
    let n = names.len();
    let y = c.rect.center().y;
    let slot = Rect::from_center_size(pos2(c.x, y), vec2(56.0, 15.0));
    p.fill(slot.expand(1.0).translate(vec2(0.0, 0.9)), 8.5, shine(16));
    p.fill(slot, 7.5, Color32::from_gray(0x0a));
    for (i, (name, step)) in names.iter().enumerate() {
        let x = slide_x(c, i, n);
        p.bold(pos2(x, slot.min.y - 6.0), Align2::CENTER_CENTER, name, 6.2, p.ink());
        if (v * (n as f32 - 1.0)).round() as u8 == *step {
            let g = |x: u8| Color32::from_gray(x + if hot { 12 } else { 0 });
            p.disc(pos2(x, y), 6.4, g(0xf0), g(0x78));
            p.disc(pos2(x, y), 4.2, g(0xb0), g(0xe6));
        }
    }
    p.bold(pos2(c.x, slot.max.y + 8.0), Align2::CENTER_CENTER, &c.label.to_uppercase(), 7.0, p.ink());
}

/// A push button under its light.
fn push(p: &Pen, x: f32, r: Rect, name: &str, on: bool, hot: bool) {
    p.lamp(pos2(x, r.min.y + 9.0), on, LED);
    let b = Rect::from_center_size(pos2(x, r.min.y + 26.0), vec2(25.0, 13.0));
    let g = |x: u8| Color32::from_rgb(x + if hot { 14 } else { 0 }, x - 3 + if hot { 14 } else { 0 }, x - 17 + if hot { 14 } else { 0 });
    p.fill(b.expand(1.8), 1.5, Color32::from_gray(0x1a));
    p.shadow(b.translate(vec2(1.0, 0.0)), 1.0, 1.5, 3.0, 110);
    p.fill(b, 1.0, g(0x84));
    p.grad(b.shrink2(vec2(1.4, 1.6)), &[(0.0, g(0xd6)), (0.7, g(0xbc)), (1.0, g(0xa6))]);
    p.bold(pos2(x, r.min.y + 42.0), Align2::CENTER_CENTER, &name.to_uppercase(), 6.6, p.ink());
}

fn cap_knob(p: &Pen, c: Pos2, dir: Vec2, ghost: Option<Vec2>, hot: bool) {
    if let Some(g) = ghost { p.line(c + g * (KNOB - 1.0), c + g * (KNOB + 5.0), 2.6, AMBER) }
    p.shadow(Rect::from_center_size(c + vec2(3.0, 0.0), vec2(2.0, 2.0) * KNOB), KNOB, 5.0, 10.0, 160);
    let g = |x: u8| Color32::from_gray(x + if hot { 16 } else { 0 });
    p.disc(c, KNOB, g(0x48), g(0x0a));
    p.disc(c - vec2(0.0, 0.8), KNOB - 2.2, g(0x34), g(0x1e));
    p.disc(c - vec2(0.0, 0.8), KNOB - 3.4, g(0x26), g(0x24));
    p.line(c + dir * (KNOB - 8.0), c + dir * (KNOB - 0.6), 2.6, POINTER);
}

fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}

fn knob(p: &Pen, m: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let c = knob_middle(m);
    if m.kind == Kind::Tuning {
        // a ring from flat to sharp
        let arc = (0..=60).map(|i| p.at(c + turn(i as f32 / 60.0) * 24.0)).collect();
        p.p.add(Shape::line(arc, Stroke::new(1.3 * p.s, p.ink())));
        for v in [0.0, 1.0] { p.line(c + turn(v) * 23.5, c + turn(v) * 28.0, 1.2, p.ink()) }
        p.line(c + turn(0.5) * 24.0, c + turn(0.5) * 27.5, 1.2, p.ink());
        let at = c + turn(0.0) * 28.0;
        p.path(at + vec2(-5.0, 3.0), &[(0.0, -6.5), (0.0, 3.0), (3.4, 0.6), (3.4, -1.4), (1.6, -1.8), (0.0, -0.6)], 1.0);
        let at = c + turn(1.0) * 28.0 + vec2(3.5, 3.0);
        for x in [-1.3, 1.3] { p.path(at, &[(x, -4.6 - x * 0.3), (x, 4.0 - x * 0.3)], 0.9) }
        for y in [-1.6, 1.4] { p.path(at, &[(-3.0, y + 0.7), (3.0, y - 0.7)], 1.3) }
    } else {
        for i in 0..=10 {
            let d = turn(i as f32 / 10.0);
            p.line(c + d * 23.0, c + d * 26.5, 1.0, p.ink());
            if i % 5 == 0 { p.bold(c + d * 32.0, Align2::CENTER_CENTER, &i.to_string(), 6.6, p.ink()); }
        }
    }
    cap_knob(p, c, turn(v), ghost.map(turn), hot);
}

fn rotary(p: &Pen, m: &Placed, names: &[&str], v: f32, ghost: Option<f32>, hot: bool) {
    let (c, n) = (knob_middle(m), names.len());
    let dir = |v: f32| rotary_dir((v * (n as f32 - 1.0)).round() as usize, n);
    for (i, name) in names.iter().enumerate() {
        let d = rotary_dir(i, n);
        p.line(c + d * 21.5, c + d * 25.5, 1.0, p.ink());
        let short = name.len() < 5 || name.starts_with('~');
        let (at, a) = match d.x {
            x if x < -0.5 => (d * 28.0, Align2::RIGHT_CENTER),
            x if x > 0.5 && short => (d * 28.0, Align2::LEFT_CENTER),
            _ if short => (d * 33.0, Align2::CENTER_CENTER),
            // long words run off to the right, clear of each other
            _ => (d * vec2(27.0, 30.0), Align2::LEFT_CENTER),
        };
        p.lines(c + at, a, name, 6.4);
    }
    cap_knob(p, c, dir(v), ghost.map(dir), hot);
}

/// Speckle, as on moulded plastic: one mesh, so it costs one draw.
fn grain(p: &Pen, r: Rect) {
    let mut rnd = synth_noise(41);
    let mut m = Mesh::default();
    for _ in 0..2600 {
        let at = r.min + vec2(rnd() * r.width(), rnd() * r.height());
        let c = if rnd() > 0.5 { shine(2) } else { shade(16) };
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.8, 0.8) * (0.8 + rnd()))), c);
    }
    p.p.add(Shape::mesh(m));
}

fn key(p: &Pen, r: Rect, black: bool, down: bool) {
    let g = Color32::from_gray;
    if black {
        p.shadow(r.translate(vec2(2.0, 0.0)), 2.0, 3.0, 6.0, if down { 90 } else { 170 });
        p.fill(r, 2.5, g(0x08));
        let front = if down { 9.0 } else { 15.0 };
        let top = Rect::from_min_max(r.min + vec2(3.0, 0.0), r.max - vec2(3.0, front));
        p.grad(top, &[(0.0, g(0x16)), (0.8, g(0x24)), (1.0, g(0x30))]);
        p.line(top.left_bottom(), top.right_bottom(), 1.4, g(0x78));
        p.grad(Rect::from_min_max(top.left_bottom() + vec2(0.0, 1.0), r.max - vec2(3.0, 2.0)), &[(0.0, g(0x34)), (1.0, g(0x12))]);
        p.line(pos2(top.max.x, r.min.y), top.right_bottom(), 0.8, g(0x44));
    } else {
        let r = r.shrink2(vec2(0.7, 0.0));
        p.fill(r, 3.5, g(0x80));
        let (a, b) = if down { (0xc0, 0xd4) } else { (0xee, 0xf8) };
        let face = Rect::from_min_max(r.min, r.max - vec2(0.8, if down { 1.0 } else { 4.0 }));
        p.fill(face, 3.5, Color32::from_rgb(b, b, b - 4));
        p.grad(Rect::from_min_max(face.min, face.max - vec2(0.0, 5.0)), &[(0.0, g(a - 50)), (0.05, g(a)), (1.0, Color32::from_rgb(b, b, b - 4))]);
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    let hot = |i: usize| v.hover == Some(Hit::Control(i));
    let dark = Color32::from_gray(0x2e);

    // the case, and the raised plate on it
    let (top, bottom) = (def.style.top, def.style.bottom);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)), &[(0.0, mix(top, Color32::BLACK, 0.12)), (0.5, mix(bottom, Color32::BLACK, 0.06)), (1.0, bottom)]);
    p.grad(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, 7.0)), &[(0.0, shine(24)), (0.3, shine(7)), (1.0, shine(0))]);
    let plate = Rect::from_min_max(pos2(EDGE - 7.0, PLATE.min - 6.0), pos2(w - EDGE + 7.0, PLATE.max));
    p.shadow(plate, 3.0, 4.0, 11.0, 150);
    p.fill(plate, 3.0, mix(top, Color32::WHITE, 0.22));
    p.fill(Rect::from_min_max(plate.min + vec2(1.4, 1.4), plate.max), 3.0, mix(bottom, Color32::BLACK, 0.42));
    let face = Rect::from_min_max(plate.min + vec2(1.4, 1.4), plate.max - vec2(3.0, 4.0));
    p.fill(face, 2.0, bottom);
    p.grad(face.shrink(1.0), &[(0.0, top), (1.0, bottom)]);
    grain(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h)));

    // grooves and titles
    let across = (EDGE, w - EDGE);
    for y in [TITLES, TOP, BOTTOM] { p.groove(pos2(across.0, y), pos2(across.1, y)) }
    for (r, title, _) in l.sections.iter().filter(|s| s.0.min.y == TOP) {
        if r.min.x > EDGE { p.groove(pos2(r.min.x, TITLES), pos2(r.min.x, BOTTOM)) }
        p.bold(pos2(r.center().x, (TITLES + TOP) / 2.0 + 0.5), Align2::CENTER_CENTER, title, 13.5, ink);
    }

    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), hot(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect.shrink2(vec2(0.5, 4.0)), 4.0, AMBER.gamma_multiply(0.45)) }
        let mut label = pos2(c.x, c.rect.min.y + 22.0);
        match c.kind {
            Kind::Fader | Kind::Centred | Kind::Slider(..) | Kind::Across => {
                // the scale runs on to the next slider in the row, or ends with numbers
                let side = |s: f32| {
                    let near = l.controls.iter().filter(|o| o.kind == Kind::Fader && o.rect.min.y == c.rect.min.y)
                        .map(|o| ((o.x - c.x) * s, o)).filter(|(d, _)| *d > 0.0 && *d < 40.0).min_by(|a, b| a.0.total_cmp(&b.0));
                    match near {
                        None => (15.5, true),
                        // a count of steps leaves the space between to a neighbour's 0 to 10
                        Some((_, o)) if q.steps().is_some() && ps[o.index].steps().is_none() => (0.0, false),
                        Some((d, _)) => (d / 2.0, false),
                    }
                };
                slider(p, c, q, ghost, hot, [side(-1.0), side(1.0)]);
            }
            Kind::Switch(names) => slider_switch(p, c, names, at, hot),
            Kind::Slide(names) => {
                slide(p, c, names, at, hot);
                continue;
            }
            Kind::Choice(names) => {
                for (i, (name, step)) in names.iter().enumerate() {
                    push(p, button_x(c, i, names.len()), c.rect, name, (at * names.len() as f32).round() as u8 == *step, hot);
                }
                continue;
            }
            Kind::Button => {
                push(p, c.x, c.rect, c.label, at > 0.5, hot);
                continue;
            }
            Kind::Rotary(names) => rotary(p, c, names, at, ghost, hot),
            Kind::Knob | Kind::Dial(_) | Kind::BigDial(_) | Kind::Silver(_) | Kind::Tuning | Kind::Set(_) | Kind::Latch(_) | Kind::Part(_) | Kind::Pick(_) | Kind::Field(_) | Kind::Stepper | Kind::Pins(_) | Kind::Holes(_) | Kind::Paddle(..) | Kind::Column(_) | Kind::Steps | Kind::Stick(_) | Kind::Note | Kind::Value | Kind::Ring(_) => {
                if c.rect.min.y > PLATE.max { label.y = c.rect.min.y + 9.0 }
                knob(p, c, at, ghost, hot);
            }
            Kind::Wave(_) | Kind::Rocker(_) | Kind::Cap(_) | Kind::Pad(_) => lit_button(p, c.rect, at > 0.5, ghost, hot),
        }
        let more = c.label.matches('\n').count() as f32;
        p.lines(label - vec2(0.0, more * 4.6), Align2::CENTER_CENTER, c.label, 8.0);
    }
    for (r, name) in &l.groups {
        p.lines(pos2(r.center().x, r.min.y + 22.0), Align2::CENTER_CENTER, name, 8.0);
        let y = r.max.y - 13.0;
        p.path(pos2(0.0, y), &[(r.min.x, 0.0), (r.min.x, 6.0), (r.max.x, 6.0), (r.max.x, 0.0)], 1.0);
    }

    for (x, y, text) in &l.prints { p.lines(pos2(*x, *y), Align2::CENTER_CENTER, text, 8.0) }
    if let Some(at) = l.light { p.lamp(at, sh.light.load(Relaxed), LED) }

    // below the sections: lamps, the display, and the name
    let sounding = sh.sounding();
    for (x, name, on, col) in [(72.0, "GATE", sounding != 0, LED), (124.0, "LEARN", sh.learning().is_some(), AMBER)] {
        p.lamp(pos2(x, 248.0), on, col);
        p.bold(pos2(x, 263.0), Align2::CENTER_CENTER, name, 8.0, ink);
    }
    display(p, l, ps, sh, v, preset, 0xc0);
    let base = pos2(w - EDGE - 18.0, 256.0);
    let name = p.bold(base, Align2::RIGHT_CENTER, &def.name.to_uppercase(), 36.0, ink);
    // the lower half of the name dissolves into stripes
    let case = mix(top, bottom, 0.9);
    for i in 0..5 {
        let y = base.y + 1.0 + 3.2 * i as f32;
        p.line(pos2(base.x - name - 2.0, y), pos2(base.x + 2.0, y), 0.7 + 0.3 * i as f32, case);
    }
    p.bold(pos2(base.x - name - 14.0, base.y + 10.5), Align2::RIGHT_CENTER, &def.tagline.to_uppercase(), 8.0, ink);

    // keys, in a well
    let keys = l.keys.iter().fold(Rect::NOTHING, |r, k| r.union(k.1));
    p.fill(Rect::from_min_max(pos2(keys.min.x - 2.0, PLATE.max), pos2(keys.max.x + 2.0, h)), 0.0, Color32::from_gray(0x0c));
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) { key(p, *r, black, sounding >> *n & 1 == 1) }
    }
    p.grad(Rect::from_min_max(pos2(keys.min.x - 2.0, PLATE.max), pos2(keys.max.x + 2.0, PLATE.max + 14.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    p.line(pos2(keys.max.x + 2.6, PLATE.max + 2.0), pos2(keys.max.x + 2.6, h), 1.2, shine(20));
    p.line(pos2(keys.min.x - 2.6, PLATE.max + 2.0), pos2(keys.min.x - 2.6, h), 1.2, dark);

    if let Some(r) = l.bender { bender(p, r, sh.wheel(0), sh.wheel(1), v.hover == Some(Hit::Bender)) }
    // the knob works the switch below it
    for k in l.controls.iter().filter(|k| k.kind == Kind::Knob) {
        let below = l.controls.iter().filter(|c| c.x == k.x && c.rect.min.y > k.rect.min.y).min_by(|a, b| a.rect.min.y.total_cmp(&b.rect.min.y));
        if let Some(c @ Placed { kind: Kind::Slide(names), .. }) = below {
            let (from, y) = (knob_middle(k).y + 23.0, c.rect.center().y - 20.0);
            p.path(pos2(c.x, 0.0), &[(0.0, from), (0.0, y - 6.0)], 1.0);
            let x = slide_x(c, names.len() - 1, names.len()) - c.x;
            p.path(pos2(c.x, 0.0), &[(-x, y), (-x, y - 6.0), (x, y - 6.0), (x, y)], 1.0);
        }
    }
}

/// The lever: sideways bends the pitch, a push away from you brings in the modulation.
fn bender(p: &Pen, r: Rect, pitch: f32, modulation: f32, hot: bool) {
    let c = r.center();
    let well = Rect::from_center_size(c, vec2(104.0, 22.0));
    p.fill(well.expand(1.6).translate(vec2(0.0, 1.0)), 3.0, shine(18));
    p.fill(well.expand(1.6), 3.0, Color32::from_gray(0x22));
    p.grad(well, &[(0.0, Color32::BLACK), (0.5, Color32::from_gray(0x1c)), (1.0, Color32::from_gray(0x08))]);
    for k in 0..12 {
        let x = well.min.x + 6.0 + 8.4 * k as f32;
        p.line(pos2(x, well.min.y + 3.0), pos2(x, well.max.y - 3.0), 1.2, shade(110));
    }
    let g = |x: u8| Color32::from_gray(x + if hot { 18 } else { 0 });
    let lever = Rect::from_center_size(c + vec2(pitch * BEND, 2.0 - 8.0 * modulation), vec2(17.0, 28.0));
    p.shadow(lever.translate(vec2(2.0, 0.0)), 5.0, 4.0, 8.0, 190);
    p.fill(lever, 5.0, g(0x10));
    p.fill(lever.shrink(1.2), 4.0, g(0x3a));
    p.grad(lever.shrink2(vec2(2.4, 4.0)), &[(0.0, g(0x5c)), (0.25, g(0x38)), (0.75, g(0x24)), (1.0, g(0x18))]);

    // how it moves
    let ink = p.ink();
    let arrow = |tip: Pos2, d: Vec2| p.p.add(Shape::convex_polygon(
        [tip, tip - d * 5.0 + d.rot90() * 2.4, tip - d * 5.0 - d.rot90() * 2.4].map(|q| p.at(q)).to_vec(), ink, Stroke::NONE));
    let y = r.max.y + 1.0;
    p.line(pos2(well.min.x + 2.0, y), pos2(well.max.x - 2.0, y), 1.0, ink);
    arrow(pos2(well.min.x, y), vec2(-1.0, 0.0));
    arrow(pos2(well.max.x, y), vec2(1.0, 0.0));
    p.bold(pos2(c.x, y + 9.0), Align2::CENTER_CENTER, "BENDER", 8.0, ink);
    let up = well.min.y - 34.0;
    p.line(pos2(c.x, well.min.y - 10.0), pos2(c.x, up + 3.0), 1.0, ink);
    arrow(pos2(c.x, up), vec2(0.0, -1.0));
}
