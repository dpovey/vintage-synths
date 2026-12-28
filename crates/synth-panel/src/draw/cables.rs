//! Patch cables over a panel, for every look that has jacks.
use super::*;

const CABLES: [Color32; 7] = [
    Color32::from_rgb(0xd9, 0x3a, 0x2f), Color32::from_rgb(0xe8, 0xb4, 0x22), Color32::from_rgb(0x2f, 0x7f, 0xd0), Color32::from_rgb(0x37, 0xa3, 0x5a),
    Color32::from_rgb(0xe9, 0xe6, 0xdc), Color32::from_rgb(0xe8, 0x74, 0x1f), Color32::from_rgb(0x9a, 0x5c, 0xc6),
];

/// A plug in a jack, seen end on. `k`: its size against a full one.
fn plug(p: &Pen, c: Pos2, col: Color32, k: f32) {
    p.shadow(Rect::from_center_size(c, Vec2::splat(15.0 * k)), 7.5 * k, 3.0, 6.0, 190);
    p.disc(c, 7.8 * k, mix(col, Color32::WHITE, 0.35), mix(col, Color32::BLACK, 0.55));
    p.disc(c, 4.6 * k, mix(col, Color32::BLACK, 0.15), mix(col, Color32::BLACK, 0.45));
}
/// `slack`: how far a long one sinks, against its length. `there`: 1 as it is, less for one that lets the panel through.
fn cable(p: &Pen, a: Pos2, b: Pos2, col: Color32, k: f32, slack: f32, there: f32) {
    let far = a.distance(b);
    // it hangs: the ends leave downwards, and a long one sinks further
    let sag = 16.0 + slack * far;
    let pts: Vec<Pos2> = (0..=40).map(|i| {
        let t = i as f32 / 40.0;
        a + (b - a) * t + vec2(0.0, sag * 4.0 * t * (1.0 - t) * (1.0 - 0.25 * (2.0 * t - 1.0).powi(2)))
    }).collect();
    let draw = |off: Vec2, w: f32, c: Color32| {
        p.p.add(Shape::line(pts.iter().map(|q| p.at(*q + off)).collect(), Stroke::new(w * k * p.s, if there < 1.0 { c.gamma_multiply(there) } else { c })));
    };
    // see-through strokes would add up where they lie on each other
    if there < 1.0 { return draw(Vec2::ZERO, 4.0, col) }
    draw(vec2(2.0, 5.0), 6.0, shade(80));
    draw(Vec2::ZERO, 5.0, mix(col, Color32::BLACK, 0.5));
    draw(vec2(-0.3, -0.4), 3.7, col);
    draw(vec2(-0.6, -1.1), 1.0, mix(col, Color32::WHITE, 0.45));
}

/// The plug in the mouse's hand would fit in this jack.
pub(super) fn fits(v: &View, b: &Board, jack: usize) -> bool {
    v.loose.filter(|c| c.out).is_some_and(|c| b.pair(c.fixed, jack).is_some())
}

/// All cables and their plugs, `k` times the full thickness. However they are shown, those of the jack under the mouse and the one in
/// its hand are there in full.
pub(super) fn draw(p: &Pen, l: &Layout, v: &View, b: &Board, k: f32, slack: f32) {
    let place = |i: usize| l.jacks.iter().find(|j| j.index == i).map(|j| pos2(j.x, j.y));
    let near = |i: usize| v.hover == Some(Hit::Jack(i));
    let mut hanging: Vec<(Pos2, Pos2, usize, f32)> = b.cables().into_iter()
        .filter_map(|(o, i, _)| Some((place(o)?, place(i)?, o, if near(o) || near(i) { 1.0 } else { v.shown.strength() }))).collect();
    if let Some(c) = v.loose.filter(|c| c.out) && let Some(at) = place(c.fixed) { hanging.push((at, c.at, c.fixed, 1.0)) }
    for (a, b, o, there) in hanging.iter().filter(|c| c.3 > 0.0) { cable(p, *a, *b, CABLES[o % CABLES.len()], k, slack, *there) }
    for (a, b, o, _) in &hanging { for c in [a, b] { plug(p, *c, CABLES[o % CABLES.len()], k) } }
}
