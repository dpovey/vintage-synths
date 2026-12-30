//! The look of a small studio unit of the early 1970s: a brushed aluminium plate between dark blue handles, printed with its own block
//! diagram, with moulded black knobs and a toggle switch set into it. The diagram belongs to the one unit there is, a delay whose
//! length follows the level.
use super::*;

const HANDLE: f32 = 22.0;
/// By kind: the main knob, the second, and a small one.
const MAIN: f32 = 47.0;
const SECOND: f32 = 33.0;
const SMALL: f32 = 17.0;
const TOGGLE: Vec2 = vec2(150.0, 58.0);

pub(crate) fn frame(w: f32, h: f32) -> Frame {
    outboard::frame(w, h)
}
fn radius(k: Kind) -> f32 {
    match k { Kind::Silver(_) => MAIN, Kind::Tuning => SMALL, _ => SECOND }
}
pub fn reach(k: Kind) -> Vec2 {
    if matches!(k, Kind::Switch(_)) { TOGGLE } else { Vec2::splat(2.0 * radius(k) + 6.0) }
}
pub(crate) fn pointed(c: &Placed, at: Pos2) -> Option<f32> {
    let Kind::Switch(names) = c.kind else { return None };
    let n = names.len() as f32;
    Some(((at.x - c.rect.min.x) / c.rect.width() * n).floor().clamp(0.0, n - 1.0) / (n - 1.0))
}

fn dir(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}

/// A printed line through these points with an arrow head at its end.
fn arrow(p: &Pen, points: &[(f32, f32)]) {
    let pts: Vec<Pos2> = points.iter().map(|q| pos2(q.0, q.1)).collect();
    p.p.add(Shape::line(pts.iter().map(|q| p.at(*q)).collect(), Stroke::new(1.5 * p.s, p.ink())));
    let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
    head(p, b, (b - a).normalized());
}
fn head(p: &Pen, tip: Pos2, d: Vec2) {
    let side = vec2(-d.y, d.x) * 3.6;
    let tri = [tip, tip - d * 9.0 + side, tip - d * 9.0 - side].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, p.ink(), Stroke::NONE));
}
pub(super) fn words(p: &Pen, c: Pos2, a: Align2, t: &str, size: f32) {
    let n = t.split('\n').count() as f32;
    for (i, line) in t.split('\n').enumerate() { p.thin(c + vec2(0.0, (i as f32 - (n - 1.0) / 2.0) * size * 1.12), a, line, size, true) }
}
fn boxed(p: &Pen, r: Rect, t: &str, size: f32) {
    p.edge(r, 0.0, 1.8, p.ink());
    words(p, r.center(), Align2::CENTER_CENTER, t, size);
}

fn plate(p: &Pen, r: Rect) {
    let g = Color32::from_gray;
    p.grad(r, &[(0.0, g(0xda)), (0.35, g(0xd2)), (0.7, g(0xc6)), (1.0, g(0xb4))]);
    // brushed from side to side
    let mut rnd = synth_noise(68);
    let mut m = Mesh::default();
    for _ in 0..3200 {
        let (x, y, w) = (r.min.x + rnd() * r.width(), r.min.y + rnd() * r.height(), 30.0 + 190.0 * rnd());
        let c = if rnd() > 0.5 { shine((rnd() * 8.0) as u8) } else { shade((rnd() * 13.0) as u8) };
        m.add_colored_rect(p.r(Rect::from_min_max(pos2(x, y), pos2((x + w).min(r.max.x), y + 0.5))), c);
    }
    p.p.add(Shape::mesh(m));
    p.line(r.left_top() + vec2(0.0, 0.8), r.right_top() + vec2(0.0, 0.8), 1.4, shine(170));
    p.line(r.left_bottom() - vec2(0.0, 0.8), r.right_bottom() - vec2(0.0, 0.8), 1.4, shade(90));
}
fn handle(p: &Pen, r: Rect, right: bool) {
    let blue = |k: f32| mix(Color32::from_rgb(0x26, 0x32, 0x4a), Color32::BLACK, k);
    p.fill(r, 0.0, blue(0.35));
    for i in 0..22 {
        let x = r.min.x + r.width() * i as f32 / 22.0;
        let t = i as f32 / 21.0;
        let lit = if right { t } else { 1.0 - t };
        p.fill(Rect::from_min_size(pos2(x, r.min.y), vec2(r.width() / 22.0 + 0.4, r.height())), 0.0, blue(0.12 + 0.5 * (lit - 0.35).abs()));
    }
    let edge = if right { r.min.x } else { r.max.x };
    p.line(pos2(edge, r.min.y), pos2(edge, r.max.y), 1.6, shade(150));
}

pub(super) fn knob(p: &Pen, c: Pos2, r: f32, v: f32, hot: bool) {
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * r)), r, 5.0, 11.0, 150);
    let g = |x: u8| Color32::from_gray(x + if hot { 14 } else { 0 });
    // a skirt that carries the mark, and a fluted grip
    p.disc(c, r, g(0x48), g(0x0a));
    p.disc(c, r - 1.8, g(0x24), g(0x14));
    let grip = r * 0.68;
    let n = (grip * 1.9) as usize;
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * grip)), grip, 3.0, 6.0, 190);
    p.disc(c, grip, g(0x46), g(0x0c));
    for i in 0..n {
        let t = std::f32::consts::TAU * i as f32 / n as f32;
        let d = vec2(t.cos(), t.sin());
        p.line(c + d * (grip - 3.2), c + d * (grip - 0.2), 1.1, shade(170));
    }
    p.disc(c, grip - 3.4, g(0x38), g(0x18));
    p.disc(c, grip - 5.0, g(0x26), g(0x20));
    let (d, tip) = (dir(v), r - 2.4);
    let side = vec2(-d.y, d.x) * (r * 0.055).max(1.3);
    let tri = [c + d * tip, c + d * (grip + 1.0) + side, c + d * (grip + 1.0) - side].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, g(0xe8), Stroke::NONE));
}

fn toggle(p: &Pen, c: Pos2, at: f32, hot: bool) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 10 } else { 0 }));
    let hex: Vec<Pos2> = (0..6).map(|i| { let a = i as f32 * std::f32::consts::FRAC_PI_3; p.at(c + vec2(a.cos(), a.sin()) * 13.0) }).collect();
    p.shadow(Rect::from_center_size(c, Vec2::splat(22.0)), 11.0, 2.0, 5.0, 130);
    p.p.add(Shape::convex_polygon(hex, g(0xb4), Stroke::new(0.8 * p.s, g(0x5a))));
    p.disc(c, 9.6, g(0xee), g(0x86));
    p.disc(c, 6.6, g(0x3a), g(0x16));
    // the bat, thicker at its end; upright it points at you
    let tip = c + vec2(17.0 * (at - 1.0), if at == 1.0 { -4.0 } else { 1.5 });
    p.shadow(Rect::from_center_size(tip + vec2(1.0, 4.0), Vec2::splat(9.0)), 4.5, 1.0, 5.0, 110);
    for i in 0..=14 {
        let t = i as f32 / 14.0;
        p.disc(c + (tip - c) * t, 2.7 + 2.6 * t, g(0xf2), g(0x86));
    }
    p.disc(tip, 4.4, g(0xff), g(0xb8));
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    plate(p, Rect::from_min_max(pos2(HANDLE, 0.0), pos2(w - HANDLE, h)));
    handle(p, Rect::from_min_max(pos2(0.0, 0.0), pos2(HANDLE, h)), false);
    handle(p, Rect::from_min_max(pos2(w - HANDLE, 0.0), pos2(w, h)), true);
    for (i, (x, y)) in [(38.0, 18.0), (w - 40.0, 18.0), (38.0, h - 18.0), (w - 40.0, h - 18.0)].into_iter().enumerate() { p.screw(pos2(x, y), 0.4 + 1.1 * i as f32) }

    let of = |want: fn(Kind) -> bool| l.controls.iter().find(|c| want(c.kind)).map_or(pos2(0.0, 0.0), |c| c.rect.center());
    let (second, main) = (of(|k| k == Kind::Knob), of(|k| matches!(k, Kind::Silver(_))));
    let switch = of(|k| matches!(k, Kind::Switch(_)));

    // the signal's path: in, to the follower and to the delay; both to the switch; out
    let input = pos2(60.0, 164.0);
    let node = pos2(138.0, input.y);
    let follower = Rect::from_center_size(pos2(110.0, second.y), vec2(88.0, 38.0));
    let delay = Rect::from_center_size(pos2(285.0, input.y), vec2(106.0, 50.0));
    let raise = Rect::from_center_size(pos2(392.0, input.y), vec2(52.0, 42.0));
    let sum = pos2(raise.center().x, second.y + 20.0);
    let choose = Rect::from_center_size(switch, vec2(154.0, 60.0));
    arrow(p, &[(input.x + 6.0, input.y), (delay.min.x, input.y)]);
    p.p.circle_filled(p.at(node), 3.0 * p.s, p.ink());
    arrow(p, &[(node.x, node.y), (node.x, follower.max.y)]);
    arrow(p, &[(node.x + 42.0, node.y), (node.x + 42.0, choose.min.y)]);
    p.p.circle_filled(p.at(node + vec2(42.0, 0.0)), 3.0 * p.s, p.ink());
    arrow(p, &[(follower.max.x, second.y), (second.x - SECOND - 3.0, second.y)]);
    arrow(p, &[(second.x + SECOND + 3.0, second.y), (354.0, second.y), (354.0, 46.0), (sum.x - 9.0, 46.0), (sum.x - 9.0, sum.y - 17.0)]);
    arrow(p, &[(main.x, main.y - MAIN - 20.0), (main.x, 46.0), (sum.x + 9.0, 46.0), (sum.x + 9.0, sum.y - 17.0)]);
    arrow(p, &[(sum.x, sum.y + 21.0), (raise.center().x, raise.min.y)]);
    arrow(p, &[(raise.min.x, raise.center().y), (delay.max.x, input.y)]);
    arrow(p, &[(delay.center().x, delay.max.y), (delay.center().x, choose.min.y)]);
    let out = pos2(60.0, switch.y);
    arrow(p, &[(choose.min.x, out.y), (out.x + 6.0, out.y)]);
    for (at, name) in [(input, "INPUT"), (out, "OUTPUT")] {
        p.p.circle_stroke(p.at(at), 5.0 * p.s, Stroke::new(1.8 * p.s, p.ink()));
        p.thin(at - vec2(0.0, 16.0), Align2::CENTER_CENTER, name, 10.5, true);
    }
    boxed(p, follower, "LEVEL\nFOLLOWER", 11.0);
    boxed(p, delay, "CONTROLLED\nDELAY", 12.0);
    boxed(p, raise, "", 12.0);
    p.thin(raise.center() + vec2(-6.0, 2.0), Align2::CENTER_CENTER, "LOG", 13.0, true);
    p.thin(raise.center() + vec2(14.0, -7.0), Align2::CENTER_CENTER, "-1", 9.0, true);
    p.edge(choose, 0.0, 1.8, p.ink());
    let tri = [sum + vec2(-23.0, -17.0), sum + vec2(23.0, -17.0), sum + vec2(0.0, 21.0)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::closed_line(tri, Stroke::new(1.8 * p.s, p.ink())));
    p.line(sum + vec2(-5.0, -5.0), sum + vec2(5.0, -5.0), 1.8, p.ink());
    p.line(sum + vec2(0.0, -10.0), sum + vec2(0.0, 0.0), 1.8, p.ink());

    p.thin(pos2(w - 58.0, 23.0), Align2::RIGHT_CENTER, &format!("{}  {}", def.name.to_uppercase(), def.tagline.to_uppercase()), 17.0, true);
    for c in &l.controls {
        let _own = p.own(c);
        let (q, m, r) = (&ps[c.index], c.rect.center(), radius(c.kind));
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Switch(names) => {
                let at = (q.value() * (names.len() as f32 - 1.0)).round();
                p.thin(m - vec2(0.0, 21.0), Align2::CENTER_CENTER, names[1], 10.5, true);
                words(p, m - vec2(46.0, -3.0), Align2::CENTER_CENTER, names[0], 10.5);
                words(p, m + vec2(47.0, 3.0), Align2::CENTER_CENTER, names[2], 10.5);
                toggle(p, m + vec2(0.0, 3.0), at, hot);
                continue;
            }
            Kind::Silver(_) => {
                // an arc with an arrow at either end, and what they mean
                let arc: Vec<Pos2> = (0..=30).map(|i| m + dir(0.30 + 0.40 * i as f32 / 30.0) * (r + 9.0)).collect();
                p.p.add(Shape::line(arc.iter().map(|q| p.at(*q)).collect(), Stroke::new(1.5 * p.s, p.ink())));
                head(p, arc[0] + (arc[0] - arc[2]).normalized() * 5.0, (arc[0] - arc[2]).normalized());
                head(p, arc[30] + (arc[30] - arc[28]).normalized() * 5.0, (arc[30] - arc[28]).normalized());
                words(p, m + vec2(-r - 17.0, -24.0), Align2::CENTER_CENTER, "–", 16.0);
                words(p, m + vec2(r + 17.0, -24.0), Align2::CENTER_CENTER, "+", 16.0);
                words(p, m + vec2(r + 12.0, 6.0), Align2::LEFT_CENTER, c.label, 13.0);
                p.thin(m + vec2(0.0, r + 15.0), Align2::CENTER_CENTER, &q.text(q.value()), 14.0, true);
            }
            Kind::Tuning => {
                p.thin(m + vec2(r + 12.0, -9.0), Align2::LEFT_CENTER, c.label, 13.0, true);
                p.thin(m + vec2(r + 12.0, 6.0), Align2::LEFT_CENTER, &q.text(q.value()), 11.5, true);
                words(p, m + vec2(r + 98.0, 0.0), Align2::LEFT_CENTER, "RECREATES THE RADIOPHONIC\nWORKSHOP'S FAULT, USING\nEVIDENCE FROM A 1982 FILM", 9.5);
                p.thin(m + vec2(-15.0, r + 12.0), Align2::CENTER_CENTER, "NONE", 9.0, true);
                p.thin(m + vec2(19.0, r + 12.0), Align2::CENTER_CENTER, "MANY", 9.0, true);
            }
            _ => {
                words(p, m + vec2(-r - 5.0, -r - 1.0), Align2::RIGHT_CENTER, c.label, 11.5);
                p.thin(m + vec2(-r - 4.0, r - 2.0), Align2::CENTER_CENTER, "ZERO", 10.5, true);
                p.thin(m + vec2(r + 4.0, r - 2.0), Align2::CENTER_CENTER, "MAX", 10.5, true);
                p.thin(m + vec2(0.0, r + 10.0), Align2::CENTER_CENTER, &q.text(q.value()), 11.5, true);
            }
        }
        knob(p, m, r, q.value(), hot);
    }
}
