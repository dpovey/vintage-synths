//! Painting. All coordinates are design points, scaled on the way out.
pub mod banded;
pub mod bench;
pub mod sheet;
mod louvred;
pub mod cabinet;
mod cables;
pub mod compact;
pub mod console;
pub mod reels;
pub mod diagram;
pub mod desktop;
pub mod digital;
pub mod drawbars;
pub mod engraved;
mod faceplate;
pub mod fascia;
pub mod figure;
pub mod glow;
pub mod boxed;
pub mod slabs;
pub mod buttoned;
pub mod gridded;
pub mod keyed;
pub mod looped;
pub mod machines;
pub mod moulded;
pub mod outboard;
mod outlined;
pub mod patchbay;
pub mod pedals;
pub mod pinstripe;
pub mod plated;
pub mod rack;
pub mod blackface;
pub mod racked;
mod sloped;
pub mod sparse;
pub mod spectrum;
mod framed;
mod stomp;
pub mod monitor;
pub mod studio;
pub mod suitcase;
pub mod table;
pub mod tip;
pub mod touring;
mod treadle;
mod wedge;
pub mod twin;
pub mod units;
pub mod upright;

use super::*;
use egui::{Align2, FontId, LayerId, Mesh, Painter, Shape, Stroke, StrokeKind};

const DARK: Color32 = Color32::from_rgb(0x1d, 0x1c, 0x1b);
const LED: Color32 = Color32::from_rgb(0xff, 0x4a, 0x2e);
const AMBER: Color32 = Color32::from_rgb(0xff, 0xb0, 0x45);

/// The panel lettering: wide and square, as on late-70s synths.
fn lettering() -> egui::FontFamily {
    egui::FontFamily::Name("lettering".into())
}
pub fn fonts() -> egui::FontDefinitions {
    let mut f = egui::FontDefinitions::default();
    let data = egui::FontData::from_static(include_bytes!("../fonts/Michroma-Regular.ttf"));
    f.font_data.insert("michroma".into(), Arc::new(data));
    f.families.insert(lettering(), vec!["michroma".into()]);
    let data = egui::FontData::from_static(include_bytes!("../fonts/LiberationSans-Bold.ttf"));
    f.font_data.insert("liberation".into(), Arc::new(data));
    f.families.insert(moulded::lettering(), vec!["liberation".into()]);
    let data = egui::FontData::from_static(include_bytes!("../fonts/LiberationSans-Regular.ttf"));
    f.font_data.insert("liberation regular".into(), Arc::new(data));
    f.families.insert(diagram::lettering(), vec!["liberation regular".into()]);
    f.font_data.insert("petit formal script".into(), Arc::new(egui::FontData::from_static(cabinet::FONT)));
    f.families.insert(cabinet::script(), vec!["petit formal script".into()]);
    for (name, bytes) in upright::FONTS {
        f.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        f.families.insert(egui::FontFamily::Name(name.into()), vec![name.into()]);
    }
    f
}

fn slot(r: Rect) -> Rect {
    Rect::from_min_max(pos2(r.center().x - 3.0, r.min.y + 14.0), pos2(r.center().x + 3.0, r.max.y - 24.0))
}
pub fn fader_travel(look: Look, r: Rect) -> f32 {
    match look {
        Look::Wood | Look::Upright | Look::Ivory => slot(r).height() - 16.0,
        Look::Moulded => moulded::travel(r).span(),
        Look::Banded => banded::travel(r).span(),
        Look::Diagram => diagram::TRAVEL,
        Look::Outboard | Look::Bench | Look::Sheet | Look::Louvred | Look::Engraved | Look::Reels | Look::Units | Look::Looped | Look::Faceplate | Look::Racked | Look::Blackface | Look::Twin | Look::Fascia | Look::Desktop => 180.0,
        Look::Treadle => treadle::TRAVEL,
        Look::Wedge => wedge::TRAVEL,
        Look::Console | Look::Spectrum(_) => console::TRAVEL,
        Look::Digital(_) => digital::TRAVEL,
        Look::Rack => rack::TRAVEL,
        Look::Touring => touring::travel(r),
        Look::Cabinet => cabinet::TRAVEL,
        Look::Sparse(_) => sparse::TRAVEL,
        Look::Studio(_) => studio::TRAVEL,
        Look::Table => table::TRAVEL,
        Look::Drawbars(_) => drawbars::THROW,
        Look::Compact => compact::TRAVEL,
        Look::Monitor(_) => monitor::TRAVEL,
        Look::Machines(_) => machines::travel(r),
        Look::Boxed(_) => boxed::TRAVEL,
        Look::Slabs(_) => slabs::TRAVEL,
        // these have no faders
        Look::Pinstripe(_) | Look::Plated(_) | Look::Gridded(_) | Look::Buttoned(_) | Look::Patchbay | Look::Keyed(_) | Look::Suitcase | Look::Stomp | Look::Framed | Look::Sloped | Look::Outlined => 180.0,
    }
}
/// The room a control that is placed by its middle takes for the mouse.
pub fn reach(look: Look, k: Kind) -> Vec2 {
    match look {
        Look::Diagram => diagram::reach(k),
        Look::Outboard => outboard::reach(k),
        Look::Bench => bench::reach(k),
        Look::Sheet => sheet::reach(k),
        Look::Louvred => louvred::reach(k),
        Look::Engraved => engraved::reach(k),
        Look::Twin => twin::reach(k),
        Look::Treadle => treadle::reach(k),
        Look::Wedge => wedge::reach(k),
        Look::Stomp => stomp::reach(k),
        Look::Framed => framed::reach(k),
        Look::Sloped => sloped::reach(k),
        Look::Outlined => outlined::reach(k),
        Look::Reels => reels::reach(k),
        Look::Units => units::reach(k),
        Look::Looped => looped::reach(k),
        Look::Faceplate => faceplate::reach(k),
        Look::Racked => racked::reach(k),
        Look::Blackface => blackface::reach(k),
        Look::Digital(_) => digital::reach(k),
        Look::Console => console::reach(k),
        Look::Rack => rack::reach(k),
        Look::Fascia => fascia::reach(k),
        Look::Desktop => desktop::reach(k),
        Look::Touring => touring::reach(k),
        Look::Cabinet => cabinet::reach(k),
        Look::Pinstripe(_) => pinstripe::reach(k),
        Look::Spectrum(_) => spectrum::reach(k),
        Look::Plated(_) => plated::reach(k),
        Look::Gridded(_) => gridded::reach(k),
        Look::Buttoned(_) => buttoned::reach(k),
        Look::Boxed(_) => boxed::reach(k),
        Look::Slabs(_) => slabs::reach(k),
        Look::Machines(_) => machines::reach(k),
        Look::Patchbay => patchbay::reach(k),
        Look::Suitcase => suitcase::reach(k),
        Look::Studio(_) => studio::reach(k),
        Look::Monitor(_) => monitor::reach(k),
        Look::Keyed(_) => keyed::reach(k),
        Look::Sparse(_) => sparse::reach(k),
        Look::Table => table::reach(k),
        Look::Drawbars(_) => drawbars::reach(k),
        Look::Compact => compact::reach(k),
        _ => upright::reach(k),
    }
}
fn switch_slot(r: Rect, n: usize) -> Rect {
    let h = 17.0 * n as f32;
    Rect::from_center_size(pos2(r.min.x + 17.0, r.center().y - 5.0), vec2(14.0, h))
}
/// Whether the mouse, inside a control's room, is on the control itself.
pub(super) fn touches(look: Look, c: &Placed, at: Pos2) -> bool {
    match look { Look::Banded => banded::touches(c, at.y), Look::Gridded(_) => gridded::touches(c, at), _ => true }
}
/// The normalised value of the switch position the mouse points at, if the control has any there; the nearest one once it
/// is `dragging`. `q` is its parameter.
pub(super) fn pointed(look: Look, c: &Placed, q: &P1, at: Pos2, dragging: bool) -> Option<f32> {
    let now = q.value();
    match (look, c.kind) {
        (_, Kind::Note) => if dragging { None } else { pedals::pointed(c, now, q.steps(), at) },
        (Look::Upright | Look::Ivory, _) => if dragging && !matches!(c.kind, Kind::Slide(_)) { None } else { upright::pointed(c, at) },
        (Look::Patchbay, _) => if dragging { None } else { patchbay::pointed(c, at) },
        (Look::Studio(_), _) => studio::pointed(c, q.steps(), now, at, dragging),
        (Look::Monitor(_), _) => monitor::pointed(c, at, dragging),
        (Look::Suitcase, _) => suitcase::pointed(c, now, at, dragging),
        (Look::Moulded, _) => moulded::pointed(c, now, at, dragging),
        (Look::Banded, _) => banded::pointed(c, now, at),
        (Look::Diagram, _) => diagram::pointed(c, at),
        (Look::Outboard, _) => outboard::pointed(c, now, at),
        (Look::Bench, _) => bench::pointed(c, at),
        (Look::Sheet, _) => sheet::pointed(c, at),
        (Look::Louvred, _) => louvred::pointed(c, at),
        (Look::Engraved, _) => if dragging { None } else { engraved::pointed(c, at) },
        (Look::Twin, _) => if dragging { None } else { twin::pointed(c, at) },
        (Look::Treadle, _) => treadle::pointed(c, at),
        (Look::Framed, _) => framed::pointed(c, at),
        (Look::Sloped, _) => sloped::pointed(c, at),
        (Look::Outlined, _) => outlined::pointed(c, at),
        (Look::Stomp, _) => stomp::pointed(c, at),
        (Look::Reels, _) => if dragging { None } else { reels::pointed(c, now, q.steps(), at) },
        (Look::Looped, _) => if dragging { None } else { looped::pointed(c, q.steps(), at) },
        (Look::Units, _) => if dragging { None } else { units::pointed(c, now, q.steps(), at) },
        (Look::Faceplate, _) => if dragging { None } else { faceplate::pointed(c, at) },
        (Look::Racked, _) => if dragging { None } else { racked::pointed(c, at) },
        (Look::Blackface, _) => if dragging { None } else { blackface::pointed(c, q.steps(), at) },
        (Look::Console, _) => console::pointed(c, at, dragging),
        (Look::Rack, _) => if dragging { None } else { rack::pointed(c, now, q.steps(), at) },
        (Look::Cabinet, _) => cabinet::pointed(c, at),
        (Look::Pinstripe(_), _) => pinstripe::pointed(c, now, q.steps(), at),
        (Look::Spectrum(_), _) => spectrum::pointed(c, now, q.steps(), at, dragging),
        (Look::Fascia, _) => fascia::pointed(c, now, at, dragging),
        (Look::Desktop, _) => desktop::pointed(c, now, at, dragging),
        (Look::Touring, _) => touring::pointed(c, at),
        (Look::Plated(_), _) => plated::pointed(c, now, q.steps(), at, dragging),
        (Look::Gridded(_), _) => gridded::pointed(c, now, q.steps(), at, dragging),
        (Look::Buttoned(_), _) => buttoned::pointed(c, now, q.steps(), at, dragging),
        (Look::Boxed(_), _) => boxed::pointed(c, now, q.steps(), at, dragging),
        (Look::Slabs(_), _) => slabs::pointed(c, now, q.steps(), at, dragging),
        (Look::Machines(_), _) => machines::pointed(c, now, q.steps(), at, dragging),
        (Look::Keyed(_), _) => keyed::pointed(c, at, dragging),
        (Look::Table, _) => table::pointed(c, at),
        (Look::Compact, _) => if dragging { None } else { compact::pointed(c, q.steps(), at) },
        (Look::Drawbars(_), _) => if dragging { None } else { drawbars::pointed(c, at) },
        (Look::Wood, Kind::Switch(names)) => Some(switch_pos(c.rect, names.len(), at.y)),
        _ => None,
    }
}
fn switch_pos(r: Rect, n: usize, y: f32) -> f32 {
    let s = switch_slot(r, n);
    let i = ((y - s.min.y) / s.height() * n as f32).floor().clamp(0.0, n as f32 - 1.0);
    i / (n as f32 - 1.0).max(1.0)
}

pub(super) struct Pen {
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
    /// The highlight on an edge cut into the panel.
    fn bevel(&self) -> Color32 { shine(28) }
    fn at(&self, p: Pos2) -> Pos2 { (p.to_vec2() * self.s).to_pos2() }
    pub(super) fn r(&self, r: Rect) -> Rect { Rect::from_min_max(self.at(r.min), self.at(r.max)) }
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
    /// Panel print in the wide face, twice a pixel apart so it is as heavy as silk screen. Returns its width.
    fn print(&self, at: Pos2, t: &str, size: f32, c: Color32) -> f32 {
        let font = FontId::new(size * self.s, lettering());
        let r = self.p.text(self.at(at), Align2::CENTER_CENTER, t, font.clone(), c);
        let pixel = vec2(1.0 / self.p.ctx().pixels_per_point(), 0.0);
        self.p.text(self.at(at) + pixel, Align2::CENTER_CENTER, t, font, c);
        r.width() / self.s
    }
    fn print_width(&self, t: &str, size: f32) -> f32 {
        self.p.layout_no_wrap(t.into(), FontId::new(size * self.s, lettering()), Color32::WHITE).size().x / self.s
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
/// A board with the grain along it.
fn board(p: &Pen, r: Rect) {
    let (a, b) = (Color32::from_rgb(0x9c, 0x5e, 0x36), Color32::from_rgb(0x6b, 0x3b, 0x20));
    p.grad(r, &[(0.0, mix(a, Color32::WHITE, 0.12)), (0.06, a), (0.9, b), (1.0, mix(b, Color32::BLACK, 0.5))]);
    let mut rnd = synth_noise(r.min.y as u32 + 3);
    for i in 0..(r.height() * 0.9) as usize {
        let y = r.min.y + i as f32 / 0.9;
        let (amp, ph, len) = (0.4 + 1.6 * rnd(), 6.0 * rnd(), 2.0 + 5.0 * rnd());
        let c = if rnd() > 0.3 { shade(10 + (rnd() * 42.0) as u8) } else { shine((rnd() * 14.0) as u8) };
        let pts: Vec<Pos2> = (0..=60).map(|k| {
            let t = k as f32 / 60.0;
            let y = y + amp * (ph + t * len).sin() + 0.5 * (ph + t * 23.0).sin();
            p.at(pos2(r.min.x + r.width() * t, y.clamp(r.min.y, r.max.y)))
        }).collect();
        p.p.add(Shape::line(pts, Stroke::new((0.4 + 0.8 * rnd()) * p.s, c)));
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

/// Knobs of the wooden-case style: numbered, and silver if `silver` says whether the middle is zero.
fn dial(p: &Pen, r: Rect, v: f32, ghost: Option<f32>, hot: bool, silver: Option<bool>) {
    let c = pos2(r.center().x, r.center().y - 4.0);
    let dir = |v: f32| { let a = (120.0 + 300.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(c + d * 18.0, c + d * 20.5, 0.8, p.ink());
        let n = if silver == Some(true) { i - 5 } else { i };
        p.text(c + d * 25.0, Align2::CENTER_CENTER, &n.to_string(), 7.0, p.ink());
    }
    if let Some(g) = ghost { p.line(c + dir(g) * 17.0, c + dir(g) * 23.0, 2.4, AMBER) }
    p.shadow(Rect::from_center_size(c, vec2(33.0, 33.0)), 16.5, 6.0, 10.0, 200);
    let k = if hot { 0x14 } else { 0 };
    let g = |x: u8| Color32::from_gray(x + k);
    // skirt with fluting, then the cap
    p.disc(c, 16.5, g(0x5a), g(0x08));
    for i in 0..40 {
        let t = std::f32::consts::TAU * i as f32 / 40.0;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * 14.2, c + d * 16.3, 0.8, shade(150));
    }
    if silver.is_some() {
        p.disc(c, 14.0, g(0xe4), g(0x80));
        // turned metal: light catches it in two opposite wedges
        for i in 0..72 {
            let t = std::f32::consts::TAU * i as f32 / 72.0;
            let lit = (2.0 * t + 1.2).cos();
            let col = if lit > 0.0 { shine((lit * 80.0) as u8) } else { shade((-lit * 46.0) as u8) };
            p.line(c + vec2(t.cos(), t.sin()) * 1.5, c + vec2(t.cos(), t.sin()) * 12.6, 1.1, col);
        }
        p.line(c + dir(v) * 3.0, c + dir(v) * 14.0, 1.8, Color32::from_gray(0x14));
    } else {
        p.disc(c, 13.8, g(0x68), g(0x1c));
        p.disc(c, 12.6, g(0x36), g(0x26));
        p.line(c + dir(v) * 1.0, c + dir(v) * 16.0, 2.0, Color32::from_gray(0xf4));
    }
}

/// A tall cap with the light set into it.
fn lit_button(p: &Pen, r: Rect, on: bool, ghost: Option<f32>, hot: bool) {
    let c = pos2(r.center().x, r.center().y - 4.0);
    let well = Rect::from_center_size(c, vec2(23.0, 35.0));
    p.fill(well.translate(vec2(0.0, 0.9)), 2.0, p.bevel());
    p.fill(well, 2.0, Color32::from_gray(0x05));
    let cap = well.shrink(1.6);
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    let split = cap.min.y + cap.height() * 0.46;
    // the upper half leans back, the lower half faces you; pressed, it is the other way round
    let (top, low) = if on { (0x20, 0x3a) } else { (0x30, 0x2a) };
    p.grad(Rect::from_min_max(cap.min, pos2(cap.max.x, split)), &[(0.0, g(top + 0x1c)), (0.12, g(top)), (1.0, g(top - 8))]);
    p.grad(Rect::from_min_max(pos2(cap.min.x, split), cap.max), &[(0.0, g(low + 0x20)), (0.08, g(low)), (0.9, g(low - 0x10)), (1.0, g(0x0c))]);
    p.led(pos2(c.x, cap.min.y + 7.5), on, LED);
    if ghost.is_some() { p.edge(well.expand(2.0), 3.0, 1.4, AMBER) }
}

fn wave(p: &Pen, c: Pos2, w: Wave) {
    let pts: &[(f32, f32)] = match w {
        Wave::Saw => &[(-6.0, 3.0), (5.0, -4.0), (5.0, 3.0)],
        Wave::Triangle => &[(-7.0, 3.0), (0.0, -4.0), (7.0, 3.0)],
        Wave::Pulse => &[(-7.0, 3.0), (-3.5, 3.0), (-3.5, -4.0), (3.5, -4.0), (3.5, 3.0), (7.0, 3.0)],
    };
    let pts = pts.iter().map(|(x, y)| p.at(c + vec2(*x, *y))).collect();
    p.p.add(Shape::line(pts, Stroke::new(1.2 * p.s, p.ink())));
}

/// A pitch or modulation wheel seen edge on; `v` 0..1 from bottom to top.
fn wheel(p: &Pen, r: Rect, v: f32, hot: bool) {
    p.fill(r.expand(3.0).translate(vec2(0.0, 0.9)), 4.0, p.bevel());
    p.fill(r.expand(3.0), 4.0, Color32::from_gray(0x04));
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    p.grad(r, &[(0.0, g(0x06)), (0.3, g(0x2c)), (0.5, g(0x42)), (0.7, g(0x2c)), (1.0, g(0x06))]);
    // ridges turn with the wheel and crowd towards its edges
    let turn = (v - 0.5) * 1.5;
    for i in -24..=24 {
        let a = i as f32 * 0.115 + turn;
        if a.abs() < 1.45 {
            let y = r.center().y - a.sin() * r.height() * 0.5;
            p.line(pos2(r.min.x, y), pos2(r.max.x, y), 1.0, shade(150));
        }
    }
    let y = |a: f32| r.center().y - (a + turn).sin() * r.height() * 0.5;
    let notch = Rect::from_min_max(pos2(r.min.x, y(0.13)), pos2(r.max.x, y(-0.13)));
    p.grad(notch, &[(0.0, Color32::BLACK), (0.4, g(0x18)), (1.0, g(0x78))]);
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
pub(super) fn panel(ctx: &egui::Context, s: f32, def: &Panel, board: &[Pedal], l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, library: &Library, cables: &Board) {
    let p = Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style };
    let (w, h) = (l.size.x, l.size.y);
    tip::begin(ctx);
    p.p.rect_filled(ctx.screen_rect(), 0.0, Color32::from_gray(0x12));
    match def.style.look {
        Look::Wood => wood_panel(&p, def, l, ps, sh, v, preset),
        Look::Moulded => moulded::panel(&p, def, l, ps, sh, v, preset),
        Look::Upright | Look::Ivory => upright::panel(&p, def, l, ps, sh, v, preset),
        Look::Banded => banded::panel(&p, def, l, ps, sh, v, preset),
        Look::Diagram => diagram::panel(&p, def, l, ps, sh, v, preset),
        Look::Outboard => outboard::panel(&p, def, l, ps, v),
        Look::Bench => bench::panel(&p, def, l, ps, v),
        Look::Sheet => sheet::panel(&p, def, l, ps, v),
        Look::Louvred => louvred::panel(&p, def, l, ps, sh, v),
        Look::Engraved => engraved::panel(&p, def, l, ps, sh, v),
        Look::Twin => twin::panel(&p, def, l, ps, sh, v),
        Look::Treadle => treadle::panel(&p, def, l, ps, v),
        Look::Wedge => wedge::panel(&p, def, l, ps, v),
        Look::Stomp => stomp::panel(&p, def, l, ps, sh, v),
        Look::Framed => framed::panel(&p, def, l, ps, v),
        Look::Sloped => sloped::panel(&p, def, l, ps, v),
        Look::Outlined => outlined::panel(&p, def, l, ps, v),
        Look::Reels => reels::panel(&p, def, l, ps, sh, v),
        Look::Units => units::panel(&p, def, l, ps, sh, v),
        Look::Looped => looped::panel(&p, def, l, ps, sh, v),
        Look::Faceplate => faceplate::panel(&p, def, l, ps, sh, v),
        Look::Racked => racked::panel(&p, def, l, ps, sh, v),
        Look::Blackface => blackface::panel(&p, def, l, ps, sh, v),
        Look::Digital(m) => digital::panel(&p, m, def, l, ps, sh, v, preset, library),
        Look::Console => console::panel(&p, def, l, ps, sh, v, preset),
        Look::Rack => rack::panel(&p, def, l, ps, sh, v, preset, cables),
        Look::Touring => touring::panel(&p, def, l, ps, sh, v, preset),
        Look::Cabinet => cabinet::panel(&p, def, l, ps, sh, v, preset),
        Look::Pinstripe(h) => pinstripe::panel(&p, h, def, l, ps, sh, v, preset),
        Look::Spectrum(h) => spectrum::panel(&p, h, def, l, ps, sh, v, preset),
        Look::Fascia => fascia::panel(&p, def, l, ps, sh, v, preset),
        Look::Desktop => desktop::panel(&p, def, l, ps, sh, v, preset),
        Look::Plated(w) => plated::panel(&p, w, def, l, ps, sh, v, preset),
        Look::Gridded(g) => gridded::panel(&p, g, def, l, ps, sh, v, preset),
        Look::Buttoned(b) => buttoned::panel(&p, b, def, l, ps, sh, v, preset),
        Look::Boxed(b) => boxed::panel(&p, b, def, l, ps, sh, v, preset),
        Look::Slabs(b) => slabs::panel(&p, b, def, l, ps, sh, v, preset),
        Look::Machines(m) => machines::panel(&p, m, def, l, ps, sh, v, preset, library),
        Look::Patchbay => patchbay::panel(&p, def, l, ps, sh, v, preset, cables),
        Look::Suitcase => suitcase::panel(&p, def, l, ps, sh, v, preset, cables),
        Look::Studio(d) => studio::panel(&p, d, def, l, ps, sh, v, preset, cables),
        Look::Monitor(m) => monitor::panel(&p, m, def, l, ps, sh, v, preset),
        Look::Keyed(k) => keyed::panel(&p, k, def, l, ps, sh, v, preset, library),
        Look::Table => table::panel(&p, def, l, ps, sh, v, preset),
        Look::Drawbars(organ) => drawbars::panel(&p, organ, def, l, ps, sh, v, preset),
        Look::Compact => compact::panel(&p, def, l, ps, sh, v, preset),
        Look::Sparse(m) => sparse::panel(&p, m, def, l, ps, sh, v, preset, library),
    }
    if v.glow.on { glow::keys(&p, def.style.look, l, v) }
    if !board.is_empty() {
        let any_on = board.iter().any(|d| ps[d.switch].value() > 0.5);
        pedals::button(&p, l.effects, v.effects, any_on, v.hover == Some(Hit::Effects));
    }
    if v.effects { pedals::draw(&p, l, board, ps, sh, v) }
    if v.lit.any() { tip::lights(&p, l, &tip::Painted::new(ctx), ps, v) }
    for i in 1..=3 {
        let k = 4.0 * i as f32;
        p.line(pos2(w - k - 2.0, h - 2.0), pos2(w - 2.0, h - k - 2.0), 1.0, shine(120));
    }
    if let Some(k) = v.resize_to {
        let t = format!("{:.0} %", k * 100.0);
        p.text(pos2(w - 30.0, h - 22.0), Align2::RIGHT_BOTTOM, &t, 20.0, LED);
    }
    if let Some(words) = v.tip.shown().and_then(|(h, _)| crate::tip::words(h, def.style.look, l, ps, cables)) { tip::label(&p, l, &tip::Painted::new(ctx), v, words) }
}

/// The button that opens the circuit, and beside it, when the circuit isn't the original, a mark that brings that back.
pub(super) fn circuit(ctx: &egui::Context, s: f32, def: &Panel, [open, mark]: [Rect; 2], changed: bool, hover: Option<Hit>) {
    let p = Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style };
    let hot = hover == Some(Hit::Circuit);
    p.fill(open, 4.0, shade(if hot { 60 } else { 110 }));
    p.edge(open, 4.0, 1.0, shine(if hot { 120 } else { 60 }));
    // a resistor between two wires
    let m = open.center() - vec2(0.0, 8.0);
    let zigzag: Vec<Pos2> = [(-26.0, 0.0), (-14.0, 0.0), (-11.0, -5.0), (-6.0, 5.0), (-1.0, -5.0), (4.0, 5.0), (9.0, -5.0), (12.0, 0.0), (26.0, 0.0)].map(|(x, y)| m + vec2(x, y)).into();
    for w in zigzag.windows(2) { p.line(w[0], w[1], 1.4, p.ink()) }
    p.thin(open.center() + vec2(0.0, 9.0), Align2::CENTER_CENTER, "CIRCUIT", 11.0, true);
    if !changed { return }
    let hot = hover == Some(Hit::Stock);
    p.fill(mark, 4.0, if hot { Color32::from_rgb(0x4a, 0x3a, 0x1c) } else { Color32::from_rgb(0x2c, 0x23, 0x12) });
    p.edge(mark, 4.0, 1.2, AMBER);
    for (y, t, size, c) in [(-8.0, "MODIFIED", 11.0, AMBER), (9.0, "BACK TO STOCK", 9.5, if hot { Color32::WHITE } else { p.ink() })] {
        let wide = p.thin_in(mark.center() + vec2(0.0, y), Align2::CENTER_CENTER, t, size, true, c);
        debug_assert!(wide < mark.width() - 8.0, "{t} is {wide} wide");
    }
}

/// What the display says: the preset, or what learning waits for.
fn shown(ps: &[P1], sh: &Shared, preset: &str) -> String {
    if let Some(i) = sh.learning() {
        format!("Move a control for {}", ps[i].name())
    } else if preset.is_empty() {
        "Init".into()
    } else {
        preset.into()
    }
}
/// The display, with the arrows beside it. `grey` is the shade of the arrow buttons.
fn display(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str, grey: u8) {
    let d = l.display;
    p.fill(d.expand(2.0), 4.0, Color32::from_gray(0x08));
    p.grad(d, &[(0.0, Color32::from_rgb(0x1a, 0x09, 0x04)), (1.0, Color32::from_rgb(0x2c, 0x10, 0x06))]);
    let shown = shown(ps, sh, preset);
    let wide = p.p.layout_no_wrap(shown.clone(), FontId::proportional(13.0 * p.s), AMBER).size().x / p.s;
    p.text(d.center(), Align2::CENTER_CENTER, &shown, 13.0f32.min(13.0 * (d.width() - 10.0) / wide), AMBER);
    p.grad(Rect::from_min_max(d.min, pos2(d.max.x, d.center().y)), &[(0.0, shine(26)), (1.0, shine(6))]);
    for (x, dir, id) in [(d.min.x - 15.0, -1.0, -1), (d.max.x + 15.0, 1.0, 1)] {
        let b = Rect::from_center_size(pos2(x, d.center().y), vec2(20.0, 22.0));
        let k = if v.hover == Some(Hit::Preset(id)) { 0x18 } else { 0 };
        p.fill(b.translate(vec2(0.0, 1.5)), 3.0, Color32::BLACK);
        p.grad(b, &[(0.0, Color32::from_gray(grey + 0x24 + k)), (0.15, Color32::from_gray(grey + k)), (1.0, Color32::from_gray(grey - 0x18 + k))]);
        let c = b.center();
        let tri = [c + vec2(4.0 * dir, 0.0), c + vec2(-3.0 * dir, -5.0), c + vec2(-3.0 * dir, 5.0)].map(|q| p.at(q)).to_vec();
        p.p.add(Shape::convex_polygon(tri, Color32::from_gray(if grey > 0x80 { 0x24 } else { 0xe0 }), Stroke::NONE));
    }
}

fn wood_panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (w, h) = (l.size.x, l.size.y);
    // body: enamelled steel between two wooden cheeks
    let body = Rect::from_min_max(pos2(CHEEK, 0.0), pos2(w - CHEEK, h));
    p.grad(body, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    let mut rnd = synth_noise(99);
    for i in 0..140 {
        let y = h * i as f32 / 140.0 + rnd() * 3.0;
        let c = if rnd() > 0.5 { shine((rnd() * 1.6) as u8) } else { shade((rnd() * 7.0) as u8) };
        p.line(pos2(CHEEK, y), pos2(w - CHEEK, y), 0.7, c);
    }

    // header
    let head = Rect::from_min_max(pos2(CHEEK, 0.0), pos2(w - CHEEK, HEADER));
    p.grad(head, &[(0.0, Color32::from_gray(0x3a)), (0.06, Color32::from_gray(0x2a)), (1.0, Color32::from_gray(0x1a))]);
    p.text(pos2(CHEEK + 32.0, 29.0), Align2::LEFT_CENTER, def.tagline, 11.0, Color32::from_gray(0x9a));
    let sounding = sh.sounding();
    p.led(pos2(CHEEK + 380.0, 28.0), sounding != 0, LED);
    p.text(pos2(CHEEK + 391.0, 28.0), Align2::LEFT_CENTER, "GATE", 9.5, Color32::from_gray(0x9a));
    p.led(pos2(CHEEK + 440.0, 28.0), sh.learning().is_some(), AMBER);
    p.text(pos2(CHEEK + 451.0, 28.0), Align2::LEFT_CENTER, "LEARN", 9.5, Color32::from_gray(0x9a));

    display(p, l, ps, sh, v, preset, 0x4c);

    for (r, title, accent) in &l.sections {
        // printed: an outline, broken by the title
        if title.is_empty() { continue }
        let r = Rect::from_min_max(r.min + vec2(0.0, 6.0), r.max);
        p.edge(r, 6.0, 1.7, p.ink());
        let gap = Rect::from_center_size(pos2(r.center().x, r.min.y + 0.8), vec2(p.print_width(title, 9.5) + 12.0, 6.0));
        p.fill(gap, 0.0, mix(def.style.top, def.style.bottom, r.min.y / h));
        p.print(pos2(r.center().x, r.min.y + 0.5), title, 9.5, *accent);
    }
    for c in &l.controls {
        let _own = p.own(c);
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        let ghost = sh.ghost(c.index);
        if sh.learning() == Some(c.index) {
            p.fill(c.rect.shrink(1.0), 4.0, AMBER.gamma_multiply(0.45));
        }
        match c.kind {
            Kind::Fader | Kind::Centred | Kind::Slider(..) | Kind::Value | Kind::Across | Kind::Paddle(..) => fader(p, c.rect, q.value(), ghost, hot),
            Kind::Silver(zero) => dial(p, c.rect, q.value(), ghost, hot, Some(zero)),
            Kind::Knob | Kind::Tuning | Kind::Rotary(_) | Kind::Slide(_) | Kind::Choice(_) | Kind::Dial(_) | Kind::BigDial(_) | Kind::Set(_) | Kind::Latch(_) | Kind::Part(_) | Kind::Pick(_) | Kind::Field(_) | Kind::Stepper | Kind::Pins(_) | Kind::Holes(_) | Kind::Column(_) | Kind::Stick(_) | Kind::Steps | Kind::Note | Kind::Ring(_) => dial(p, c.rect, q.value(), ghost, hot, None),
            Kind::Button | Kind::Wave(_) | Kind::Rocker(_) | Kind::Cap(_) | Kind::Pad(_) => lit_button(p, c.rect, q.value() > 0.5, ghost, hot),
            Kind::Switch(names) => switch(p, c.rect, names, q.value(), hot),
        }
        let label = c.label.to_uppercase();
        let size = 7.0f32.min(7.0 * (c.rect.width() - 8.0) / p.print_width(&label, 7.0).max(1.0));
        let above = pos2(c.rect.center().x, c.rect.center().y - 28.0);
        match c.kind {
            Kind::Wave(w) => wave(p, above, w),
            _ if c.grouped => { p.print(above, &label, 5.8, p.ink()); }
            _ => { p.print(pos2(c.rect.center().x, c.rect.center().y + 35.0), &label, size, p.ink()); }
        }
    }

    for (r, name) in &l.groups {
        let y = r.center().y + 35.0;
        let half = p.print(pos2(r.center().x, y), name, 7.0, p.ink()) / 2.0 + 4.0;
        p.line(pos2(r.min.x + 6.0, y), pos2(r.center().x - half, y), 1.0, p.ink());
        p.line(pos2(r.center().x + half, y), pos2(r.max.x - 6.0, y), 1.0, p.ink());
    }

    // keyboard
    let bed = Rect::from_min_max(pos2(CHEEK, h - KEYS_H + 2.0), pos2(w - CHEEK, h));
    p.fill(bed, 0.0, Color32::from_gray(0x10));
    for black in [false, true] {
        for (n, r, b) in l.keys.iter().filter(|k| k.2 == black) {
            key(p, *r, *b, sounding >> *n & 1 == 1);
        }
    }
    p.grad(Rect::from_min_size(pos2(CHEEK, h - KEYS_H + 8.0), vec2(w - 2.0 * CHEEK, 9.0)), &[(0.0, shade(150)), (1.0, shade(0))]);
    // the case: a rail above the panel, the board below it with the name plate, and the wheels
    let rail = Rect::from_min_max(pos2(0.0, HEADER - 11.0), pos2(w, HEADER));
    let strip = Rect::from_min_size(pos2(0.0, h - KEYS_H - STRIP + 4.0), vec2(w, STRIP));
    for (r, drop) in [(rail, 7.0), (strip, 9.0)] {
        board(p, r);
        p.grad(Rect::from_min_size(r.left_bottom(), vec2(w, drop)), &[(0.0, shade(170)), (1.0, shade(0))]);
    }
    let plate = Rect::from_center_size(pos2(w - CHEEK - 100.0, strip.center().y), vec2(150.0, 29.0));
    p.shadow(plate, 4.0, 2.0, 5.0, 170);
    p.fill(plate, 4.0, Color32::from_rgb(0x9a, 0x92, 0x82));
    p.grad(plate.shrink2(vec2(1.0, 1.5)), &[(0.0, Color32::from_rgb(0xf0, 0xea, 0xdc)), (0.5, Color32::from_rgb(0xd8, 0xd1, 0xc0)), (1.0, Color32::from_rgb(0xc2, 0xba, 0xa8))]);
    p.print(plate.center(), def.name, 16.0, Color32::from_rgb(0x1c, 0x1a, 0x18));
    let block = Rect::from_min_max(pos2(CHEEK, h - KEYS_H + 8.0), pos2(CHEEK + WHEELS - 2.0, h));
    p.grad(block, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.edge(block.shrink(5.0), 5.0, 1.2, p.ink().gamma_multiply(0.8));
    for (i, (r, name)) in l.wheels.iter().zip(["PITCH", "MOD"]).enumerate() {
        let at = sh.wheel(i);
        wheel(p, *r, if i == 0 { at * 0.5 + 0.5 } else { at }, v.hover == Some(Hit::Wheel(i)));
        p.print(pos2(r.center().x, r.max.y + 11.0), name, 6.0, p.ink());
    }
    for x in [0.0, w - CHEEK] { wood(p, Rect::from_min_size(pos2(x, 0.0), vec2(CHEEK, h))) }
    p.line(pos2(CHEEK, 0.0), pos2(CHEEK, h), 1.6, shade(150));
    p.line(pos2(w - CHEEK, 0.0), pos2(w - CHEEK, h), 1.6, shade(150));
    for (i, x) in [CHEEK + 14.0, w - CHEEK - 14.0].into_iter().enumerate() { p.screw(pos2(x, 27.0), 0.6 + 1.9 * i as f32) }
}

/// The box that a right-click on the keys opens.
pub(super) fn question(ctx: &egui::Context, s: f32, def: &Panel, r: Rect, on: bool, hot: bool) {
    glow::question(&Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style }, r, on, hot);
}

/// The open preset list, over the controls.
#[allow(clippy::too_many_arguments)]
pub(super) fn list(ctx: &egui::Context, s: f32, def: &Panel, l: &Layout, items: &[(Rect, Option<usize>, &str)], over: Option<usize>, current: &str, about: &str) {
    let p = Pen { p: ctx.layer_painter(LayerId::background()), s, style: def.style };
    let r = l.list;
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
