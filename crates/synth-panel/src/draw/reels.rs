//! The look of a professional tape recorder of about 1970: two aluminium reels on a satin deck, the heads between them, and below, on dark
//! steel, a display, lit keys and a row of knobs. The reels, the tape and the counter are where the machine's tape is.
use super::*;

const SPLIT: f32 = 336.0;
const REEL: f32 = 138.0;
const HUB: f32 = 60.0;
const FULL: f32 = 124.0;
const LEFT: Pos2 = pos2(204.0, 160.0);
const RIGHT: Pos2 = pos2(736.0, 160.0);
/// What a full reel holds, as the machine does.
const HOLDS_S: f32 = 60.0;
const KNOB: f32 = 24.0;
const KEY: Vec2 = vec2(86.0, 46.0);
const PITCH: f32 = 94.0;
const BUTTON: Vec2 = vec2(70.0, 46.0);
const RED: Color32 = Color32::from_rgb(0xe2, 0x3a, 0x2c);
const GREEN: Color32 = Color32::from_rgb(0x4f, 0xb8, 0x5c);
const TAPE: Color32 = Color32::from_rgb(0x4a, 0x2e, 0x20);

pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Choice(names) => vec2(PITCH * names.len() as f32, KEY.y),
        Kind::Button => BUTTON,
        Kind::Stepper => rack::reach(k),
        _ => Vec2::splat(2.0 * KNOB + 8.0),
    }
}
pub(crate) fn pointed(c: &Placed, now: f32, n: Option<usize>, at: Pos2) -> Option<f32> {
    let Kind::Choice(keys) = c.kind else { return rack::pointed(c, now, n, at) };
    let step = keys[((at.x - c.rect.min.x) / PITCH).clamp(0.0, keys.len() as f32 - 1.0) as usize].1;
    let n = n? as f32;
    Some(if (now * n).round() == step as f32 { 0.0 } else { step as f32 / n })
}

/// Where the tape from `from` touches a pack of this radius, going around its foot.
fn tangent(from: Pos2, c: Pos2, r: f32) -> Pos2 {
    let d = from - c;
    let (a, b) = (d.y.atan2(d.x), (r / d.length()).acos());
    let [p, q] = [a + b, a - b].map(|a| c + vec2(a.cos(), a.sin()) * r);
    if p.y > q.y { p } else { q }
}

fn strip(p: &Pen, from: Pos2, to: Pos2) {
    p.line(from + vec2(0.0, 2.0), to + vec2(0.0, 2.0), 4.0, shade(60));
    p.line(from, to, 3.4, TAPE);
    p.line(from - vec2(0.0, 1.0), to - vec2(0.0, 1.0), 0.8, shine(60));
}

/// A reel with its tape; `pack`: the tape's radius on it, `turn` in radians. The tape runs off between the flanges to `to`.
fn reel(p: &Pen, c: Pos2, pack: f32, turn: f32, to: Pos2) {
    let g = Color32::from_gray;
    p.shadow(Rect::from_center_size(c, Vec2::splat(2.0 * REEL)), REEL, 7.0, 16.0, 130);
    p.disc(c, REEL, g(0x74), g(0x5e));
    p.disc(c, pack, Color32::from_rgb(0x5a, 0x3a, 0x29), Color32::from_rgb(0x38, 0x22, 0x18));
    for i in 0..((pack - HUB) / 3.2) as usize { p.p.circle_stroke(p.at(c), (HUB + 3.2 * i as f32) * p.s, Stroke::new(0.5 * p.s, shade(34))); }
    strip(p, tangent(to, c, pack - 1.6), to);
    // the front flange: a rim, a middle and three spokes, with the tape showing between them
    let dir = |a: f32| vec2(a.cos(), a.sin());
    let third = std::f32::consts::TAU / 3.0;
    let ring = |from: f32, to: f32, a0: f32, a1: f32, m: &mut Mesh| {
        let n = ((a1 - a0) * 26.0).ceil() as u32;
        let base = m.vertices.len() as u32;
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            // turned metal: two opposite wedges catch the light, and they stay where they are
            let lit = 0.5 + 0.5 * (2.0 * a + 1.3).cos();
            let col = mix(g(0x98), g(0xe6), lit * lit);
            m.colored_vertex(p.at(c + dir(a) * from), mix(col, g(0x70), 0.18));
            m.colored_vertex(p.at(c + dir(a) * to), col);
            if i > 0 {
                let k = base + 2 * i;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1);
            }
        }
    };
    let mut m = Mesh::default();
    ring(REEL - 13.0, REEL - 1.0, 0.0, std::f32::consts::TAU, &mut m);
    ring(12.0, 55.0, 0.0, std::f32::consts::TAU, &mut m);
    for i in 0..3 { let a = turn + third * i as f32; ring(54.0, REEL - 12.0, a - 0.30, a + 0.30, &mut m) }
    p.p.add(Shape::mesh(m));
    for i in 0..3 {
        let (a, b) = (turn + third * i as f32 + 0.30, turn + third * (i + 1) as f32 - 0.30);
        let arc = |r: f32, a: f32, b: f32| (0..=20).map(|k| p.at(c + dir(a + (b - a) * k as f32 / 20.0) * r)).collect::<Vec<_>>();
        let mut edge = arc(REEL - 13.0, a, b);
        edge.extend(arc(55.0, b, a));
        p.p.add(Shape::closed_line(edge, Stroke::new(1.2 * p.s, shade(120))));
    }
    p.p.circle_stroke(p.at(c), (REEL - 0.8) * p.s, Stroke::new(1.0 * p.s, g(0x6c)));
    // the hub, with the three lugs that hold the reel
    p.disc(c, 30.0, g(0x3c), g(0x1a));
    p.disc(c, 25.0, g(0x6a), g(0x34));
    for i in 0..3 {
        let d = dir(turn + third * i as f32);
        p.line(c + d * 7.0, c + d * 27.0, 6.0, g(0x1c));
        p.line(c + d * 7.0, c + d * 26.0, 3.2, g(0x9a));
    }
    p.disc(c, 9.0, g(0xd8), g(0x7a));
}

/// A lit push button; its light is in the cap.
fn cap(p: &Pen, c: Pos2, size: Vec2, col: Color32, label: &str, on: bool, hot: bool) {
    let r = Rect::from_center_size(c, size);
    p.fill(r.translate(vec2(0.0, 0.9)), 4.0, p.bevel());
    p.fill(r, 4.0, Color32::from_gray(0x0a));
    let r = r.shrink(2.4);
    if on { p.shadow(r, 3.0, 0.0, 15.0, 0) }
    let dark = mix(col, Color32::from_gray(0x2c), 0.80);
    let c0 = if on { col } else if hot { mix(dark, Color32::WHITE, 0.12) } else { dark };
    p.grad(r, &[(0.0, mix(c0, Color32::WHITE, 0.32)), (0.1, mix(c0, Color32::WHITE, 0.08)), (0.85, mix(c0, Color32::BLACK, 0.16)), (1.0, mix(c0, Color32::BLACK, 0.5))]);
    p.bold(c, Align2::CENTER_CENTER, label, 12.0, if on { Color32::from_gray(0x10) } else { p.ink() });
}

/// What the machine does, and what to do next.
fn says(state: u8, place: f32, length: f32, song: bool, reverse: bool, [first, bars, play]: [u32; 3]) -> (String, String) {
    let play = play.max(first + bars);
    let plan = if bars == 1 { format!("records bar {first}, plays from bar {play}") } else { format!("records bars {first} to {}, plays from bar {play}", first + bars - 1) };
    let full = length >= HOLDS_S - 0.01;
    match state {
        3 if song => {
            let bar = if length > 0.0 { ((place / length * bars as f32) as u32 + 1).min(bars) } else { 1 };
            (if full { "1 RECORDING,  as much as the tape holds".into() } else { format!("1 RECORDING  bar {bar} of {bars}") }, format!("then plays from bar {play}"))
        }
        3 => (format!("1 RECORDING  {place:.1} s"), "2 PLAY plays it,  STOP keeps it".into()),
        4 => ("THE TAPE IS FULL".into(), "2 PLAY plays it".into()),
        5 => (format!("2 PLAYING{}  {:.1} of {length:.1} s", if reverse { " BACKWARDS" } else { "" }, if reverse { length - place } else { place }), String::new()),
        6 => ("END OF THE PHRASE".into(), if song { "the song starts it again" } else { "STOP, then 2 PLAY, plays it again" }.into()),
        2 => ("SONG  runs the machine".into(), plan),
        _ if song => ("SONG  runs the machine".into(), plan),
        1 => (format!("READY  {length:.1} s on the tape"), "2 PLAY plays it".into()),
        _ => ("THE TAPE IS EMPTY".into(), "first 1 RECORD a phrase,  then 2 PLAY it".into()),
    }
}

pub(super) fn panel(p: &Pen, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let (w, h) = (l.size.x, l.size.y);
    let g = Color32::from_gray;
    let [state, place, length, _] = sh.readings();
    let value = |label: &str| l.controls.iter().find(|c| c.label == label).map_or(0.0, |c| ps[c.index].plain());

    // the deck
    let deck = Rect::from_min_max(pos2(0.0, 0.0), pos2(w, SPLIT));
    p.grad(deck, &[(0.0, g(0xd2)), (0.5, g(0xc6)), (1.0, g(0xae))]);
    let mut rnd = synth_noise(31);
    let mut m = Mesh::default();
    for _ in 0..1500 {
        let at = pos2(rnd() * w, rnd() * SPLIT);
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(1.0, 0.9))), if rnd() > 0.5 { shine(7) } else { shade(9) });
    }
    p.p.add(Shape::mesh(m));
    for (i, (x, y)) in [(16.0, 16.0), (w - 16.0, 16.0), (16.0, SPLIT - 16.0), (w - 16.0, SPLIT - 16.0)].into_iter().enumerate() { p.screw(pos2(x, y), 0.4 + 1.3 * i as f32) }

    // the tape goes from the left reel past the heads to the right one
    let share = (place / HOLDS_S).clamp(0.0, 1.0);
    let radius = |share: f32| (HUB * HUB + (FULL * FULL - HUB * HUB) * share).sqrt();
    let (a, b) = (radius(1.0 - share), radius(share));
    let (ra, rb) = (pos2(334.0, 306.0), pos2(606.0, 306.0));
    let under = vec2(0.0, 8.0);
    // about 38 cm of tape a second
    let turn = |r: f32| place * 3.6 * 110.0 / r;
    reel(p, LEFT, a, turn(a), ra + under);
    reel(p, RIGHT, b, turn(b) + 0.7, rb + under);

    let block = Rect::from_center_size(pos2(470.0, 254.0), vec2(232.0, 92.0));
    p.shadow(block, 6.0, 4.0, 9.0, 130);
    p.fill(block, 6.0, g(0x18));
    p.grad(block.shrink(1.2), &[(0.0, g(0x5c)), (0.05, g(0x3a)), (1.0, g(0x22))]);
    for x in [404.0, 456.0, 508.0] {
        let head = Rect::from_center_size(pos2(x, 293.0), vec2(30.0, 24.0));
        p.fill(head.expand(1.2), 3.0, shade(170));
        p.grad(head, &[(0.0, g(0x8a)), (0.3, g(0xda)), (0.7, g(0xb8)), (1.0, g(0x7c))]);
        p.line(pos2(x, head.min.y + 3.0), pos2(x, head.max.y), 1.0, shade(150));
    }
    p.bold(pos2(470.0, 226.0), Align2::CENTER_CENTER, &def.name.to_uppercase(), 25.0, p.ink());
    p.bold(pos2(470.0, 249.0), Align2::CENTER_CENTER, &def.tagline.to_uppercase(), 9.0, p.ink().gamma_multiply(0.8));
    let path = [ra + under, pos2(388.0, 306.0), pos2(552.0, 306.0), rb + under];
    for w in path.windows(2) { strip(p, w[0], w[1]) }
    for c in [ra, rb] {
        p.shadow(Rect::from_center_size(c, Vec2::splat(18.0)), 9.0, 3.0, 5.0, 130);
        p.disc(c, 9.0, g(0xf0), g(0x78));
        p.disc(c, 3.4, g(0x50), g(0x20));
    }
    // the capstan and the roller that presses the tape to it
    p.disc(pos2(554.0, 300.0), 4.2, g(0xf8), g(0x90));
    let up = if matches!(state as u8, 3 | 5) { 0.0 } else { 5.0 };
    p.disc(pos2(554.0, 318.0 + up), 11.0, g(0x44), g(0x12));
    p.disc(pos2(554.0, 318.0 + up), 4.0, g(0xd0), g(0x70));

    // the counter
    let dial = Rect::from_center_size(pos2(470.0, 128.0), vec2(104.0, 34.0));
    p.fill(dial.expand(3.0), 4.0, g(0x7c));
    p.fill(dial.expand(1.6), 3.0, g(0x12));
    p.grad(dial, &[(0.0, g(0x0c)), (0.5, g(0x34)), (1.0, g(0x0c))]);
    let tenths = (place * 10.0) as u32;
    for (i, d) in [tenths / 6000 % 10, tenths / 600 % 10, tenths / 100 % 6, tenths / 10 % 10, tenths % 10].into_iter().enumerate() {
        let x = dial.min.x + 11.0 + 20.4 * i as f32;
        if i > 0 { p.line(pos2(x - 10.2, dial.min.y), pos2(x - 10.2, dial.max.y), 1.0, Color32::BLACK) }
        p.bold(pos2(x, dial.center().y), Align2::CENTER_CENTER, &d.to_string(), 19.0, if i == 4 { Color32::from_rgb(0xff, 0x8a, 0x70) } else { g(0xf0) });
    }
    let dark = Pen { p: p.p.clone(), s: p.s, style: Style { ink: g(0x26), ..p.style } };
    dark.thin(dial.center_bottom() + vec2(0.0, 13.0), Align2::CENTER_CENTER, "MIN   SEC   1/10", 9.0, true);

    // the controls
    let low = Rect::from_min_max(pos2(0.0, SPLIT), pos2(w, h));
    p.grad(low, &[(0.0, def.style.top), (1.0, def.style.bottom)]);
    p.grad(Rect::from_min_size(low.min, vec2(w, 5.0)), &[(0.0, shade(190)), (1.0, shade(0))]);
    let glass = Rect::from_min_max(pos2(30.0, SPLIT + 14.0), pos2(w - 30.0, SPLIT + 46.0));
    p.fill(glass.expand(2.0), 4.0, g(0x08));
    p.grad(glass, &[(0.0, Color32::from_rgb(0x1a, 0x0c, 0x05)), (1.0, Color32::from_rgb(0x2c, 0x14, 0x07))]);
    let bar = |label| value(label).round() as u32;
    let song = value("KEYS").round() == 3.0;
    let (now, next) = says(state as u8, place, length, song, value("REVERSE") > 0.5, [bar("RECORD\nFROM BAR"), bar("FOR\nBARS"), bar("PLAY\nFROM BAR")]);
    let y = glass.center().y;
    p.text(pos2(glass.min.x + 14.0, y), Align2::LEFT_CENTER, &now, 16.0, if state as u8 == 3 { Color32::from_rgb(0xff, 0x6a, 0x4a) } else { AMBER });
    p.text(pos2(glass.max.x - 14.0, y), Align2::RIGHT_CENTER, &next, 14.0, AMBER.gamma_multiply(0.85));
    p.grad(Rect::from_min_max(glass.min, pos2(glass.max.x, y)), &[(0.0, shine(24)), (1.0, shine(5))]);

    for c in &l.controls {
        let _own = p.own(c);
        let (q, m) = (&ps[c.index], c.rect.center());
        let hot = v.hover == Some(Hit::Control(c.index));
        match c.kind {
            Kind::Choice(keys) => for (i, (name, step)) in keys.iter().enumerate() {
                let at = pos2(c.rect.min.x + PITCH * (i as f32 + 0.5), m.y);
                let col = match step { 0 => g(0xe4), 1 => GREEN, 2 => RED, _ => AMBER };
                cap(p, at, KEY, col, name, q.plain().round() == *step as f32, hot);
            },
            Kind::Button => cap(p, m, BUTTON, g(0xe4), c.label, q.value() > 0.5, hot),
            Kind::Stepper => {
                rack::field(p, c, &q.text(q.value()), q.value(), true, None, hot);
                bench::words(p, m - vec2(c.rect.width() / 2.0 + 6.0, 0.0), Align2::RIGHT_CENTER, c.label, 10.5);
            }
            _ => {
                p.thin(m - vec2(0.0, KNOB + 14.0), Align2::CENTER_CENTER, c.label, 11.5, true);
                bench::knob(p, m, KNOB, q.value(), hot);
                p.thin(m + vec2(0.0, KNOB + 11.0), Align2::CENTER_CENTER, &q.text(q.value()), 11.5, true);
            }
        }
    }
    for [x0, y0, x1, y1] in &l.rules { p.line(pos2(*x0, *y0), pos2(*x1, *y1), 1.0, p.ink().gamma_multiply(0.45)) }
    for (x, y, t) in &l.prints { p.thin(pos2(*x, *y), Align2::CENTER_CENTER, t, 10.5, true) }
}

#[cfg(test)]
mod tests {
    use super::says;

    #[test]
    fn the_display_says_what_happens_and_what_to_do_next() {
        let hand = |state, place, reverse| says(state, place, 8.0, false, reverse, [1, 4, 5]).0;
        assert_eq!(hand(0, 0.0, false), "THE TAPE IS EMPTY");
        assert_eq!(hand(5, 8.0, true), "2 PLAYING BACKWARDS  0.0 of 8.0 s");
        assert_eq!(says(2, 0.0, 0.0, true, false, [3, 1, 2]).1, "records bar 3, plays from bar 4", "the reverse can't come before the end");
        assert_eq!(says(3, 7.99, 8.0, true, false, [1, 4, 5]).0, "1 RECORDING  bar 4 of 4");
    }
}
