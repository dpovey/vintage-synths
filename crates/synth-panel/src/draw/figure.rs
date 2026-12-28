//! What a synth draws itself: graphs of its own parameters, which this crate knows nothing about.
use super::*;
use synth_surface::READINGS;

/// A rectangle to draw in. Places are in design points from its top left.
pub struct Sketch<'a> {
    pub(super) pen: &'a Pen,
    pub(super) ps: &'a [P1],
    pub(super) rect: Rect,
    pub(super) readings: [f32; READINGS],
}

impl Sketch<'_> {
    pub fn size(&self) -> (f32, f32) {
        (self.rect.width(), self.rect.height())
    }
    /// A parameter's plain value.
    pub fn value(&self, index: usize) -> f32 {
        self.ps[index].plain()
    }
    /// One of `Engine::readings`.
    pub fn reading(&self, n: usize) -> f32 {
        self.readings[n]
    }
    fn at(&self, (x, y): (f32, f32)) -> Pos2 {
        self.rect.min + vec2(x, y)
    }
    pub fn line(&self, points: &[(f32, f32)], width: f32, colour: Color32) {
        let points = points.iter().map(|q| self.pen.at(self.at(*q))).collect();
        self.pen.p.add(Shape::line(points, Stroke::new(width * self.pen.s, colour)));
    }
    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        self.pen.fill(Rect::from_min_size(self.at((x, y)), vec2(w, h)), if w > 8.0 { 1.0 } else { 0.0 }, colour);
    }
    pub fn dot(&self, x: f32, y: f32, radius: f32, colour: Color32) {
        self.pen.p.circle_filled(self.pen.at(self.at((x, y))), radius * self.pen.s, colour);
    }
    /// Centred.
    pub fn text(&self, x: f32, y: f32, size: f32, text: &str, colour: Color32) {
        self.pen.p.text(self.pen.at(self.at((x, y))), Align2::CENTER_CENTER, text, FontId::new(size * self.pen.s, moulded::lettering()), colour);
    }
}
