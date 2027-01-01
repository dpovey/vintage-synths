//! The look of a tape echo of the seventies, a box for the top of an amplifier: black leathercloth, a brushed plate with the knobs, and over it a meter and a window on the
//! tape as it runs past its heads, with a lamp at each that plays and its time under it. The arrangement and the lettering are ours.
use super::*;

const PLATE: Rect = Rect { min: pos2(10.0, 146.0), max: pos2(990.0, 424.0) };
const METER: Rect = Rect { min: pos2(34.0, 24.0), max: pos2(176.0, 124.0) };
const WINDOW: Rect = Rect { min: pos2(200.0, 24.0), max: pos2(742.0, 124.0) };
const KNOB: f32 = 23.0;
const CAP: Vec2 = vec2(44.0, 24.0);
/// From one button of a `Choice` to the next.
const PITCH: f32 = 50.0;
/// Where the tape's six heads are in the window, in its order: what it heard a round ago, the one that erases, the one that records, and three that play.
const HEADS: [f32; 6] = [246.0, 292.0, 338.0, 408.0, 478.0, 660.0];

const RED: Color32 = Color32::from_rgb(0xff, 0x3a, 0x26);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Choice(names) => vec2(PITCH * names.len() as f32, CAP.y + 6.0),
        Kind::Button => CAP + vec2(8.0, 6.0),
        Kind::Rotary(_) => Vec2::splat(2.0 * KNOB + 46.0),
        _ => Vec2::splat(2.0 * KNOB + 8.0),
    }
}
/// Where a switch with `n` positions points at its `i`th, in radians.
fn angle(i: f32, n: usize) -> f32 {
    (270.0 + 36.0 * (i - (n as f32 - 1.0) / 2.0)).to_radians()
}
pub(crate) fn pointed(c: &Placed, n: Option<usize>, at: Pos2) -> Option<f32> {
    match c.kind {
        Kind::Choice(names) => {
            let i = ((at.x - c.rect.min.x) / PITCH).clamp(0.0, names.len() as f32 - 1.0) as usize;
            Some(names[i].1 as f32 / n? as f32)
        }
        Kind::Rotary(names) => {
            let (d, n) = (at - c.rect.center(), names.len());
            if d.length() < KNOB - 4.0 { return None }
            let way = |i: usize| { let a = angle(i as f32, n); d.normalized().dot(vec2(a.cos(), a.sin())) };
            (0..n).max_by(|a, b| way(*a).total_cmp(&way(*b))).map(|i| i as f32 / (n as f32 - 1.0))
        }
        _ => None,
    }
}

fn lamp(p: &Pen, c: Pos2, r: f32, on: bool, colour: Color32) {
    if on { for (k, a) in [(2.9, 0.12), (2.0, 0.25)] { p.p.circle_filled(p.at(c), r * k * p.s, colour.gamma_multiply(a)); } }
    p.disc(c, r + 0.9, Color32::from_gray(0x58), Color32::from_gray(0x14));
    let dark = mix(colour, Color32::BLACK, 0.78);
    p.disc(c, r, if on { mix(colour, Color32::WHITE, 0.5) } else { dark }, if on { colour } else { mix(dark, Color32::BLACK, 0.4) });
}
fn button(p: &Pen, c: Pos2, on: bool, hot: bool) {
    let r = Rect::from_center_size(c, CAP);
    p.fill(r.expand(2.0), 3.5, Color32::BLACK);
    let top = Color32::from_gray(if on { 0x3c } else if hot { 0x62 } else { 0x52 });
    let r = if on { r.translate(vec2(0.0, 1.0)) } else { r };
    p.grad(r, &[(0.0, mix(top, Color32::WHITE, 0.3)), (0.1, top), (1.0, mix(top, Color32::BLACK, 0.5))]);
}
/// A black cap with a skirt and a white line.
fn knob(p: &Pen, c: Pos2, a: f32, hot: bool) {
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * KNOB)), KNOB, 4.0, 7.0, 130);
    p.disc(c, KNOB, Color32::from_gray(if hot { 0x46 } else { 0x38 }), Color32::from_gray(0x0c));
    for i in 0..24 {
        let b = (i as f32 * 15.0).to_radians();
        let d = vec2(b.cos(), b.sin());
        p.line(c + d * (KNOB - 5.5), c + d * (KNOB - 1.0), 1.0, shade(150));
    }
    p.disc(c, KNOB - 6.5, Color32::from_gray(if hot { 0x66 } else { 0x56 }), Color32::from_gray(0x1e));
    let d = vec2(a.cos(), a.sin());
    p.line(c + d * 5.0, c + d * (KNOB - 1.5), 2.6, Color32::from_gray(0xf4));
}

/// A needle that reads volume in VU: 0 is at 0.71 of the scale, and the needle goes by volts.
fn meter(p: &Pen, volts: f32) {
    let r = METER;
    p.fill(r.expand(5.0), 5.0, Color32::from_gray(0x06));
    p.edge(r.expand(5.0), 5.0, 1.0, shine(36));
    p.grad(r, &[(0.0, Color32::from_rgb(0xf6, 0xe6, 0xb6)), (0.7, Color32::from_rgb(0xee, 0xd2, 0x8e)), (1.0, Color32::from_rgb(0xb8, 0x98, 0x58))]);
    let (foot, far) = (pos2(r.center().x, r.max.y + 26.0), 96.0);
    let to = |v: f32| { let a = (-90.0 + 43.0 * (2.0 * v.clamp(-0.02, 1.04) - 1.0)).to_radians(); vec2(a.cos(), a.sin()) };
    let of = |vu: f32| 10f32.powf(vu / 20.0) * 0.71;
    let clip = Pen { p: p.p.with_clip_rect(p.r(r)), s: p.s, style: p.style };
    let black = Color32::from_gray(0x1a);
    for i in 0..30 { let x = |i: i32| i as f32 / 30.0; clip.line(foot + to(x(i)) * far, foot + to(x(i + 1)) * far, if x(i) > 0.7 { 3.2 } else { 1.2 }, if x(i) > 0.7 { RED } else { black }) }
    for (vu, name) in [(-20.0, "20"), (-10.0, "10"), (-7.0, "7"), (-5.0, "5"), (-3.0, "3"), (0.0, "0"), (3.0, "3")] {
        let d = to(of(vu));
        let ink = if vu > -0.5 { RED } else { black };
        clip.line(foot + d * far, foot + d * (far + 6.0), 1.3, ink);
        clip.bold(foot + d * (far + 13.0), Align2::CENTER_CENTER, name, 9.0, ink);
    }
    clip.bold(pos2(r.min.x + 20.0, r.max.y - 24.0), Align2::CENTER_CENTER, "VU", 13.0, black);
    let d = to(volts * 0.71);
    clip.line(foot + vec2(1.5, 2.0), foot + d * (far + 2.0) + vec2(1.5, 2.0), 1.4, shade(50));
    clip.line(foot, foot + d * (far + 2.0), 1.4, Color32::BLACK);
    p.grad(Rect::from_min_max(pos2(r.min.x, r.max.y - 10.0), r.max), &[(0.0, Color32::from_gray(0x20)), (1.0, Color32::from_gray(0x08))]);
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 26.0)), &[(0.0, shine(50)), (1.0, shine(0))]);
}

/// The tape over its heads. `plays`: which of the six are at work; `third`: seconds to the last.
fn window(p: &Pen, plays: [bool; 6], third: f32) {
    let r = WINDOW;
    p.fill(r.expand(5.0), 6.0, Color32::from_gray(0x05));
    p.edge(r.expand(5.0), 6.0, 1.0, shine(36));
    p.grad(r, &[(0.0, Color32::from_gray(0x2a)), (0.5, Color32::from_gray(0x1c)), (1.0, Color32::from_gray(0x12))]);
    let y = r.min.y + 46.0;
    for (i, (x, name)) in HEADS.into_iter().zip(["LOOP", "ERASE", "REC", "1", "2", "3"]).enumerate() {
        let body = Rect::from_min_max(pos2(x - 15.0, y - 1.0), pos2(x + 15.0, y + 21.0));
        p.grad(body, &[(0.0, Color32::from_gray(0xe2)), (0.35, Color32::from_gray(0xa8)), (1.0, Color32::from_gray(0x5a))]);
        p.line(pos2(x, y - 1.0), pos2(x, y + 14.0), 1.0, Color32::from_gray(0x22));
        lamp(p, pos2(x, r.min.y + 15.0), 3.4, plays[i], if i == 2 { RED } else { AMBER });
        p.bold(pos2(x, r.min.y + 29.0), Align2::CENTER_CENTER, name, 9.5, if plays[i] { Color32::from_gray(0xf0) } else { Color32::from_gray(0x92) });
        if i > 2 && third > 0.0 {
            let time = third * 1e3 * [3.0 / 16.0, 3.0 / 8.0, 1.0][i - 3];
            p.bold(pos2(x, r.max.y - 15.0), Align2::CENTER_CENTER, &format!("{time:.0} ms"), 11.5, if plays[i] { AMBER } else { Color32::from_gray(0x84) });
        }
    }
    // the tape, and what turns it
    p.grad(Rect::from_min_max(pos2(r.min.x, y - 5.0), pos2(r.max.x, y)), &[(0.0, Color32::from_rgb(0x8a, 0x5c, 0x3c)), (1.0, Color32::from_rgb(0x52, 0x32, 0x20))]);
    p.disc(pos2(r.max.x - 26.0, y + 9.0), 9.0, Color32::from_gray(0xf0), Color32::from_gray(0x70));
    p.disc(pos2(r.max.x - 26.0, y - 18.0), 13.0, Color32::from_gray(0x3a), Color32::from_gray(0x0a));
    p.grad(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 20.0)), &[(0.0, shine(22)), (1.0, shine(2))]);
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    let ink = p.ink();
    // leathercloth
    p.grad(Rect::from_min_size(Pos2::ZERO, l.size), &[(0.0, Color32::from_gray(0x1e)), (1.0, Color32::from_gray(0x10))]);
    let mut rnd = synth_noise(31);
    let mut m = Mesh::default();
    for _ in 0..(w * h / 70.0) as usize {
        let at = pos2(rnd() * w, rnd() * h);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(2.0, 1.3))), if rnd() > 0.5 { shine(7) } else { shade(70) });
    }
    p.p.add(Shape::mesh(m));
    // the plate, brushed along
    p.fill(PLATE.expand(2.0), 5.0, Color32::BLACK);
    p.grad(PLATE, &[(0.0, p.style.top), (1.0, p.style.bottom)]);
    let mut m = Mesh::default();
    for _ in 0..1500 {
        let (x, y, long) = (rnd() * PLATE.width(), rnd() * PLATE.height(), 30.0 + 160.0 * rnd());
        let r = Rect::from_min_size(PLATE.min + vec2(x, y), vec2(long.min(PLATE.width() - x), 0.7));
        m.add_colored_rect(p.r(r), if rnd() > 0.5 { shine(3) } else { shade(7) });
    }
    p.p.add(Shape::mesh(m));
    p.edge(PLATE, 3.0, 1.0, shine(46));
    for (i, at) in [PLATE.left_top() + vec2(11.0, 11.0), PLATE.right_top() + vec2(-11.0, 11.0), PLATE.left_bottom() + vec2(11.0, -11.0), PLATE.right_bottom() - vec2(11.0, 11.0)].into_iter().enumerate() {
        p.screw(at, 0.4 + 1.3 * i as f32);
    }
    for (r, title, colour) in &l.sections {
        if title.is_empty() { continue }
        p.fill(Rect::from_min_size(r.min, vec2(r.width(), 17.0)), 2.0, *colour);
        p.bold(pos2(r.center().x, r.min.y + 8.8), Align2::CENTER_CENTER, title, 10.5, ink);
        p.edge(*r, 2.0, 1.0, mix(*colour, Color32::WHITE, 0.25));
    }

    let value = |label: &str| l.controls.iter().find(|c| c.label == label).map_or(0.0, |c| ps[c.index].plain());
    let [vu, peak, third, heads] = sh.readings();
    meter(p, vu);
    lamp(p, pos2(METER.max.x - 14.0, METER.min.y + 78.0), 4.0, peak > 0.5, RED);
    let heads = heads as u8;
    window(p, std::array::from_fn(|i| heads >> i & 1 == 1), third);
    p.print(pos2(862.0, 62.0), def.name, 25.0, ink);
    p.bold(pos2(862.0, 88.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 9.5, ink);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Button => {
                button(p, m, q.value() > 0.5, hot);
                lamp(p, m - vec2(0.0, 23.0), 3.6, q.value() > 0.5, AMBER);
                p.lines(m + vec2(0.0, 27.0), Align2::CENTER_CENTER, c.label, 9.5);
            }
            Kind::Choice(names) => {
                for (i, (name, step)) in names.iter().enumerate() {
                    let at = pos2(c.rect.min.x + PITCH * (i as f32 + 0.5), m.y);
                    button(p, at, q.plain().round() == *step as f32, hot);
                    lamp(p, at - vec2(0.0, 23.0), 3.6, q.plain().round() == *step as f32, AMBER);
                    p.bold(at, Align2::CENTER_CENTER, name, 9.5, Color32::from_gray(0xf0));
                }
                p.lines(m + vec2(0.0, 27.0), Align2::CENTER_CENTER, c.label, 9.5);
            }
            Kind::Rotary(names) => {
                let n = names.len();
                for (i, name) in names.iter().enumerate() {
                    let a = angle(i as f32, n);
                    let d = vec2(a.cos(), a.sin());
                    p.line(m + d * (KNOB + 2.0), m + d * (KNOB + 6.0), 1.3, ink);
                    let on = (q.value() * (n as f32 - 1.0)).round() as usize == i;
                    p.bold(m + d * (KNOB + 15.0), Align2::CENTER_CENTER, name, 12.5, if on { AMBER } else { ink });
                }
                knob(p, m, angle(q.value() * (n as f32 - 1.0), n), hot);
                p.lines(m + vec2(0.0, KNOB + 14.0), Align2::CENTER_CENTER, c.label, 9.5);
            }
            _ => {
                for i in 0..=10 {
                    let a = (120.0 + 30.0 * i as f32).to_radians();
                    let d = vec2(a.cos(), a.sin());
                    p.line(m + d * (KNOB + 2.0), m + d * (KNOB + if i % 5 == 0 { 7.0 } else { 5.0 }), 1.1, ink);
                }
                knob(p, m, (120.0 + 300.0 * q.value()).to_radians(), hot);
                p.bold(m - vec2(0.0, KNOB + 17.0), Align2::CENTER_CENTER, c.label, 9.5, ink);
                // a time that the song sets is under the heads
                let free = c.label != "REPEAT TIME" || value("SYNC") < 0.5;
                p.bold(m + vec2(0.0, KNOB + 14.0), Align2::CENTER_CENTER, &if free { q.text(q.value()) } else { "by the song".into() }, 10.5, if free { ink } else { AMBER });
            }
        }
    }
}
