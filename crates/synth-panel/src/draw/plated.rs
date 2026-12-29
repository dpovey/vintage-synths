//! The plated look: a small box of silver plastic. Knobs with fluted silver caps on two steps of its sloping top, and in front of them a
//! framed board printed in black, with silver buttons and red lights; thirteen of the buttons are laid out as an octave of keys. A
//! drawer below it is printed the same way and has the whole pattern in cells.
use super::*;
use crate::writer::{FIRST_KEY, Marks, Mode, Part, REST, SOUNDS, STEPS, TIE, Writer};

const W: f32 = 1200.0;
/// The edges between the top, the middle and the board, and where the case ends.
const TOP: f32 = 119.0;
const MIDDLE: f32 = 291.0;
const CASE: f32 = 590.0;
const BOARD: Rect = Rect { min: pos2(27.0, 306.0), max: pos2(1171.0, 542.0) };
/// The keys, and the black print around them.
const KEYS: Rect = Rect { min: pos2(265.0, 326.0), max: pos2(786.0, 482.0) };
const PRINT: Rect = Rect { min: pos2(150.0, 311.0), max: pos2(1044.0, 395.0) };
/// The two rows of buttons and their lights.
const HIGH: f32 = 373.0;
const LOW: f32 = 451.0;
const LAMP: f32 = 411.0;
/// The numbers under the keys: the middle of the first, and from one to the next.
const NUMBERS: (f32, f32) = (281.6, 32.55);
const NUMBER_Y: f32 = 505.0;
/// The drawer's columns: the left edge of the first, their width, and the heads' middle.
const COLUMNS: (f32, f32) = (110.0, 60.0);
const HEAD_Y: f32 = 605.0;
const GRID: Vec2 = vec2(54.0, 143.0);

const RED: Color32 = Color32::from_rgb(0xff, 0x2c, 0x20);
const ORANGE: Color32 = Color32::from_rgb(0xf0, 0x5a, 0x22);
const BLACK: Color32 = Color32::from_rgb(0x17, 0x17, 0x18);
const PALE: Color32 = Color32::from_rgb(0xf1, 0xf0, 0xec);

const KNOB: f32 = 22.0;
const LARGE: f32 = 36.0;

pub(crate) fn frame(w: f32) -> Frame {
    Frame {
        rows: Rect::from_min_max(pos2(20.0, 14.0), pos2(w - 20.0, MIDDLE)),
        keys: KEYS,
        range: (FIRST_KEY, FIRST_KEY + 12),
        black_h: 93.0,
        wheels: Vec::new(),
        bender: None,
        pads: Vec::new(),
        display: Rect::from_min_size(pos2(902.0, 34.0), vec2(236.0, 28.0)),
        effects: Rect::from_min_size(pos2(926.0, 80.0), vec2(90.0, 24.0)),
        list: Rect::from_min_max(pos2(16.0, TOP + 3.0), pos2(w - 16.0, 312.0)),
    }
}

/// The room a control takes for the mouse, about its middle.
pub fn reach(k: Kind) -> Vec2 {
    match k {
        Kind::Silver(_) => Vec2::splat(2.0 * LARGE + 14.0),
        Kind::Rotary(_) => Vec2::splat(2.0 * LARGE + 66.0),
        Kind::Slide(_) => vec2(64.0, 30.0),
        Kind::Column(_) => GRID,
        Kind::Choice(_) => vec2(GRID.x, 17.0),
        Kind::Value => vec2(62.0, 34.0),
        Kind::Button => vec2(GRID.x, 17.0),
        Kind::Cap(_) => vec2(78.0, 52.0),
        _ => vec2(66.0, 66.0),
    }
}

/// Where the mouse finds a button that writes.
pub fn place(part: Part) -> Rect {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_center_size(pos2(x, y), vec2(w, h));
    match part {
        Part::Clear => at(90.0, HIGH, 54.0, 28.0),
        Part::Pitch => at(207.0, HIGH, 50.0, 28.0),
        Part::Normal => at(183.0, LOW, 32.0, 54.0),
        Part::Time => at(1013.0, 357.0, 52.0, 26.0),
        Part::Down => at(820.0, LOW, 32.0, 54.0),
        Part::Up => at(884.5, LOW, 32.0, 54.0),
        Part::Accent => at(949.0, LOW, 32.0, 54.0),
        Part::Slide => at(1013.0, LOW, 32.0, 54.0),
        Part::Back => at(1106.0, HIGH, 54.0, 28.0),
        Part::Next => at(1106.0, LOW, 78.0, 52.0),
        Part::Drawer => at(1069.0, 92.0, 90.0, 24.0),
        Part::Step(n) => at(NUMBERS.0 + NUMBERS.1 * n as f32, NUMBER_Y, 30.0, 24.0),
        Part::Column(n) => at(COLUMNS.0 + COLUMNS.1 * (n as f32 + 0.5), HEAD_Y, 54.0, 17.0),
    }
}

/// Which way a pointer looks, clockwise from the lower left.
fn turn(v: f32) -> Vec2 {
    let a = (120.0 + 300.0 * v).to_radians();
    vec2(a.cos(), a.sin())
}
/// The same for a switch: up to three positions fan out on the right, more of them go over the top.
fn stop(i: usize, n: usize) -> Vec2 {
    let share = i as f32 / (n as f32 - 1.0).max(1.0);
    let a = if n <= 3 { -38.0 + 76.0 * share } else { 192.0 + 156.0 * share };
    vec2(a.to_radians().cos(), a.to_radians().sin())
}

pub(crate) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2, dragging: bool) -> Option<f32> {
    let top = steps? as f32;
    let m = c.rect.center();
    let across = |n: usize| (((at.x - c.rect.min.x) / c.rect.width() * n as f32) as usize).min(n - 1);
    match c.kind {
        Kind::Slide(names) => Some(names[across(names.len())].1 as f32 / top),
        Kind::Choice(names) if !dragging => {
            let step = names[across(names.len())].1 as f32;
            let out = (now * top).round() == step && names.iter().all(|x| x.1 != 0);
            Some(if out { 0.0 } else { step / top })
        }
        Kind::Column(names) if !dragging => {
            let n = names.len();
            Some((((c.rect.max.y - at.y) / c.rect.height() * n as f32) as usize).min(n - 1) as f32 / top)
        }
        Kind::Rotary(names) if !dragging => {
            let d = at - m;
            if d.length() < LARGE + 3.0 { return None }
            let i = (0..names.len()).max_by(|a, b| stop(*a, names.len()).dot(d).total_cmp(&stop(*b, names.len()).dot(d)))?;
            (stop(i, names.len()).dot(d.normalized()) > 0.85).then_some(i as f32 / top)
        }
        _ => None,
    }
}

fn text(p: &Pen, at: Pos2, t: &str, size: f32, c: Color32) -> f32 {
    p.bold(at, Align2::CENTER_CENTER, t, size, c)
}

/// A fluted silver cap over a black ring. `v` is where its pointer is, as a direction.
fn cap(p: &Pen, m: Pos2, r: f32, v: Vec2, ghost: Option<Vec2>, hot: bool) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 10 } else { 0 }));
    p.shadow(Rect::from_center_size(m, Vec2::splat(2.0 * r)), r, 6.0, 12.0, 120);
    p.disc(m, r + 3.5, g(0x10), g(0x30));
    p.disc(m, r, g(0xd8), g(0x58));
    for i in 0..48 {
        let t = std::f32::consts::TAU * i as f32 / 48.0;
        let d = vec2(t.cos(), t.sin());
        p.line(m + d * (r * 0.80), m + d * (r - 0.6), 0.9, shade(120));
    }
    p.disc(m, r * 0.80, g(0xf0), g(0x9c));
    // turned metal
    for i in 0..90 {
        let t = std::f32::consts::TAU * i as f32 / 90.0;
        let lit = (2.0 * t + 0.9).cos();
        let c = if lit > 0.0 { shine((lit * 84.0) as u8) } else { shade((-lit * 30.0) as u8) };
        p.line(m + vec2(t.cos(), t.sin()) * 1.5, m + vec2(t.cos(), t.sin()) * (r * 0.76), 1.2, c);
    }
    if let Some(d) = ghost { p.line(m + d * (r * 0.9), m + d * (r + 8.0), 2.6, AMBER) }
    p.line(m + v * (r * 0.52), m + v * (r - 0.5), 2.2, BLACK);
}
/// The same knob in the rack, which prints the scale.
pub(super) fn knob(p: &Pen, m: Pos2, r: f32, v: f32, ghost: Option<f32>, hot: bool) {
    cap(p, m, r, turn(v), ghost.map(turn), hot);
}
fn ticks(p: &Pen, m: Pos2, r: f32) {
    for i in 0..=10 {
        let d = turn(i as f32 / 10.0);
        p.line(m + d * (r + 7.0), m + d * (r + 11.5), 1.1, p.ink());
    }
}
/// The button under this key of the printed keyboard.
pub fn note(key: Rect, black: bool) -> Rect {
    Rect::from_center_size(pos2(key.center().x, if black { HIGH } else { LOW }), vec2(24.0, 46.0))
}
/// A bar of chromed plastic: flat, with a lit upper edge.
fn button(p: &Pen, r: Rect, hot: bool, down: bool) {
    let g = |x: u8| Color32::from_gray(x.saturating_add(if hot { 14 } else { 0 }));
    p.fill(r.expand(1.6), 2.0, Color32::from_gray(0x16));
    if !down { p.shadow(r, 1.0, 3.0, 5.0, 130) }
    p.grad(r, &[(0.0, g(0xf0)), (0.10, g(0xd2)), (0.5, g(0xb6)), (0.88, g(if down { 0xb0 } else { 0xa2 })), (1.0, g(0x6a))]);
    p.line(pos2(r.max.x - 0.8, r.min.y + 1.0), pos2(r.max.x - 0.8, r.max.y - 1.0), 1.2, shade(70));
    p.line(pos2(r.min.x + 0.8, r.min.y + 1.0), pos2(r.min.x + 0.8, r.max.y - 1.0), 1.0, shine(110));
}
fn lamp(p: &Pen, at: Pos2, on: bool) {
    if on { for (r, a) in [(13.0, 0.10), (10.0, 0.20), (7.5, 0.34)] { p.p.circle_filled(p.at(at), r * p.s, RED.gamma_multiply(a)); } }
    p.disc(at, 5.4, Color32::from_gray(0x20), Color32::from_gray(0x90));
    let core = if on { RED } else { Color32::from_rgb(0x5e, 0x12, 0x12) };
    p.disc(at, 4.3, mix(core, Color32::WHITE, if on { 0.6 } else { 0.22 }), core);
}
/// White print on a black tab.
pub(super) fn tab(p: &Pen, at: Pos2, t: &str, size: f32) {
    let wide = p.p.layout_no_wrap(t.into(), FontId::new(size * p.s, moulded::lettering()), PALE).size().x / p.s;
    p.fill(Rect::from_center_size(at, vec2(wide + 8.0, size + 4.0)), 1.0, BLACK);
    text(p, at, t, size, PALE);
}
/// A sixteenth, a held one or a rest, for how a step counts.
fn sign(p: &Pen, at: Pos2, time: u8, c: Color32) {
    match time {
        SOUNDS => { p.p.circle_filled(p.at(at), 3.6 * p.s, c); }
        TIE => { p.p.circle_stroke(p.at(at), 3.3 * p.s, Stroke::new(1.4 * p.s, c)); }
        _ => p.line(at - vec2(4.0, 0.0), at + vec2(4.0, 0.0), 1.8, c),
    }
}

/// Fine grain of moulded plastic, in one mesh.
fn plastic(p: &Pen, r: Rect, stops: &[(f32, Color32)]) {
    p.grad(r, stops);
    let mut rnd = synth_noise(r.min.y as u32 + 5);
    let mut m = Mesh::default();
    for _ in 0..(r.area() / 26.0) as usize {
        let at = r.min + vec2(rnd() * (r.width() - 1.0), rnd() * (r.height() - 1.0));
        m.add_colored_rect(p.r(Rect::from_min_size(at, vec2(0.8, 0.7))), if rnd() > 0.5 { shine(10) } else { shade(8) });
    }
    p.p.add(Shape::mesh(m));
}

fn knobs(p: &Pen, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    for c in l.controls.iter().filter(|c| c.rect.min.y < CASE) {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, ghost, hot) = (q.value(), sh.ghost(c.index), v.hover == Some(Hit::Control(c.index)));
        let m = c.rect.center();
        if sh.learning() == Some(c.index) { p.fill(Rect::from_center_size(m, c.rect.size().min(Vec2::splat(88.0))), 6.0, AMBER.gamma_multiply(0.6)) }
        let label = c.label.to_uppercase();
        match c.kind {
            Kind::Slide(names) => {
                text(p, m + vec2(0.0, -24.0), &label, 9.4, p.ink());
                let n = names.len();
                let slot = Rect::from_center_size(m, vec2(46.0, 13.0));
                p.fill(slot.expand(1.2).translate(vec2(0.0, 1.0)), 2.0, shine(140));
                p.fill(slot, 2.0, Color32::from_gray(0x14));
                let now = (at * (n as f32 - 1.0)).round();
                for (i, (t, _)) in names.iter().enumerate() {
                    let x = slot.min.x + slot.width() * (i as f32 + 0.5) / n as f32;
                    p.lines(pos2(x, m.y + 17.0), Align2::CENTER_CENTER, t, 8.0);
                    if i as f32 == now { button(p, Rect::from_center_size(pos2(x, m.y), vec2(slot.width() / n as f32 - 3.0, 10.0)), hot, false) }
                }
            }
            Kind::Rotary(names) => {
                text(p, m - vec2(0.0, 72.0), &label, 10.0, p.ink());
                let n = names.len();
                let share = |v: f32| stop((v * (n as f32 - 1.0)).round() as usize, n);
                for (i, t) in names.iter().enumerate() {
                    let d = stop(i, n);
                    p.p.circle_filled(p.at(m + d * (LARGE + 8.0)), 1.6 * p.s, p.ink());
                    if n <= 3 { p.bold(m + d * (LARGE + 14.0), Align2::LEFT_CENTER, &t.to_uppercase(), 8.6, p.ink()); } else { text(p, m + d * vec2(LARGE + 23.0, LARGE + 18.0), t, 8.6, p.ink()); }
                }
                cap(p, m, LARGE, share(at), ghost.map(share), hot);
            }
            Kind::Silver(off) => {
                text(p, m - vec2(0.0, 72.0), &label, 10.0, p.ink());
                ticks(p, m, LARGE);
                for (x, t) in [(-48.0, if off { "OFF" } else { "SLOW" }), (48.0, if off { "MAX" } else { "FAST" })] { text(p, m + vec2(x, 50.0), t, 7.6, p.ink()); }
                cap(p, m, LARGE, turn(at), ghost.map(turn), hot);
            }
            Kind::Cap(_) => {
                button(p, Rect::from_center_size(m, vec2(72.0, 46.0)), hot, at > 0.5);
                text(p, m + vec2(0.0, 44.0), &label, 9.4, p.ink());
            }
            _ => {
                text(p, m - vec2(0.0, 45.0), &label, 9.4, p.ink());
                p.fill(Rect::from_center_size(m - vec2(0.0, 34.0), vec2(4.0, 5.0)), 0.0, p.ink());
                ticks(p, m, KNOB);
                cap(p, m, KNOB, turn(at), ghost.map(turn), hot);
            }
        }
    }
}

/// The framed board with the buttons that write.
fn board(p: &Pen, w: &Writer, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let ink = p.ink();
    let desk = &v.desk;
    p.fill(BOARD.expand(7.0), 3.0, shade(70));
    p.fill(BOARD.expand(6.0), 3.0, mix(def.style.bottom, Color32::BLACK, 0.16));
    p.fill(BOARD.expand(1.5), 1.0, Color32::from_gray(0x30));
    plastic(p, BOARD, &[(0.0, Color32::from_gray(0xd2)), (1.0, Color32::from_gray(0xe0))]);
    p.edge(BOARD.shrink(4.0), 0.0, 1.0, ink);
    let (y0, y1) = (BOARD.min.y + 4.0, BOARD.max.y - 4.0);
    for x in [150.0, 1050.0] { p.line(pos2(x, y0), pos2(x, y1), 1.0, ink) }
    p.line(pos2(31.0, 396.0), pos2(150.0, 396.0), 1.0, ink);
    p.line(pos2(1050.0, 396.0), pos2(1167.0, 396.0), 1.0, ink);

    // the black print: a bar over the keys, the block of PITCH MODE, and the frame of the numbers below
    p.fill(PRINT.with_max_x(KEYS.max.x + 11.0).with_max_y(KEYS.min.y), 0.0, BLACK);
    p.fill(Rect::from_min_max(PRINT.min, pos2(KEYS.min.x, PRINT.max.y)), 0.0, BLACK);
    p.fill(Rect::from_min_max(pos2(218.0, LAMP + 40.0), pos2(KEYS.min.x + 4.0, 519.0)), 0.0, BLACK);
    p.fill(Rect::from_min_max(pos2(KEYS.max.x, KEYS.min.y), pos2(KEYS.max.x + 11.0, 519.0)), 0.0, BLACK);
    p.fill(Rect::from_min_max(pos2(218.0, KEYS.max.y - 4.0), pos2(KEYS.max.x + 11.0, 519.0)), 0.0, BLACK);

    // the keys: white fields with a button in each, black tabs between them
    p.fill(KEYS, 4.0, Color32::from_gray(0xe6));
    let sounding = sh.sounding();
    let step = w.shown(desk, sh, ps);
    let m = w.marks(ps, step);
    let writes = desk.mode != Mode::Normal;
    // the step's note as it is written, like its other marks; without a pattern, the key that sounds
    let marked = desk.mode == Mode::Pitch || (!writes && (sh.step.load(Relaxed) as usize) < STEPS);
    let lit = |n: u8| if marked { m.time != REST && m.note == n - FIRST_KEY } else { sounding >> n & 1 == 1 };
    for (_, r, _) in l.keys.iter().filter(|k| !k.2).skip(1) { p.line(pos2(r.min.x, KEYS.min.y + 1.0), pos2(r.min.x, KEYS.max.y - 5.0), 1.0, ink) }
    for black in [false, true] {
        for (n, r, _) in l.keys.iter().filter(|k| k.2 == black) {
            let hot = v.hover == Some(Hit::Key(*n));
            let name = w.names.get((*n - FIRST_KEY) as usize).copied().unwrap_or("");
            if black { p.fill(*r, 3.0, BLACK) }
            let (x, down) = (r.center().x, hot && v.drag.is_some());
            text(p, pos2(x, 318.0), name, 9.0, PALE);
            lamp(p, pos2(x, if black { 335.0 } else { LAMP }), lit(*n));
            button(p, note(*r, black), hot, down);
        }
    }

    // the pattern's steps in the black frame
    text(p, pos2(241.0, NUMBER_Y - 4.0), "STEP", 9.0, ORANGE);
    let plays = sh.step.load(Relaxed) as usize;
    let len = w.len(ps);
    for i in 0..STEPS {
        let r = place(Part::Step(i as u8));
        let at = r.center();
        let k = w.marks(ps, i);
        let c = if i >= len { Color32::from_gray(0x50) } else if v.hover == Some(Hit::Write(Part::Step(i as u8))) { Color32::WHITE } else { ORANGE };
        if i == plays { p.fill(Rect::from_center_size(at - vec2(0.0, 4.0), vec2(20.0, 14.0)), 2.0, RED) }
        text(p, at - vec2(0.0, 4.0), &(i + 1).to_string(), 9.4, if i == plays { Color32::WHITE } else { c });
        sign(p, at + vec2(0.0, 7.5), k.time, if i < len { PALE } else { Color32::from_gray(0x50) });
        if writes && i == step { p.edge(r.shrink2(vec2(2.0, 0.0)), 2.0, 1.4, PALE) }
    }
    text(p, pos2(KEYS.center().x, 530.0), if desk.mode == Mode::Pitch { "NOTES WRITE THE STEP AND GO ON TO THE NEXT" } else { "NOTES PLAY" }, 7.4, ink);

    let put = |part: Part, size: Vec2| {
        let hot = v.hover == Some(Hit::Write(part));
        button(p, Rect::from_center_size(place(part).center(), size), hot, hot && v.drag.is_some());
    };
    let (tall, flat, wide) = (vec2(24.0, 46.0), vec2(46.0, 21.0), vec2(72.0, 46.0));
    let mid = |part: Part| place(part).center();

    text(p, pos2(90.0, 338.0), "PATTERN CLEAR", 8.6, ink);
    if desk.sure { tab(p, pos2(90.0, 354.0), "AGAIN TO CLEAR", 7.0) }
    put(Part::Clear, flat);
    lamp(p, l.light.unwrap_or_default(), sh.light.load(Relaxed));
    p.bold(l.light.unwrap_or_default() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, "RUN", 7.6, ink);

    text(p, pos2(207.0, 321.0), "PITCH MODE", 10.0, PALE);
    lamp(p, pos2(207.0, 342.0), desk.mode == Mode::Pitch);
    put(Part::Pitch, flat);
    lamp(p, pos2(236.0, LAMP), !writes);
    text(p, pos2(192.0, LAMP - 5.0), "NORMAL", 8.6, ink);
    text(p, pos2(192.0, LAMP + 5.0), "MODE", 8.6, ink);
    put(Part::Normal, tall);
    tab(p, pos2(183.0, 493.0), "PLAY", 8.0);

    text(p, pos2(917.0, 320.0), "TIME MODE", 9.4, ink);
    lamp(p, pos2(917.0, 336.0), desk.mode == Mode::Time);
    put(Part::Time, flat);
    for (part, time, t) in [(Part::Down, SOUNDS, "NOTE"), (Part::Up, TIE, "TIE"), (Part::Accent, REST, "REST")] {
        let x = mid(part).x;
        sign(p, pos2(x, 349.0), time, ink);
        text(p, pos2(x, 362.0), t, 7.4, ink);
    }
    let bar = Rect::from_min_max(pos2(KEYS.max.x + 11.0, 372.0), pos2(1050.0, 396.0));
    p.fill(bar, 0.0, BLACK);
    text(p, pos2(852.0, 378.0), "TRANSPOSE", 7.6, PALE);
    for (part, y, t) in [(Part::Down, 389.0, "DOWN"), (Part::Up, 389.0, "UP"), (Part::Accent, 384.0, "ACCENT"), (Part::Slide, 384.0, "SLIDE")] {
        text(p, pos2(mid(part).x, y), t, 8.6, PALE);
        put(part, tall);
    }
    for x in [852.0, 917.0, 981.0] { p.line(pos2(x, 398.0), pos2(x, 488.0), 0.8, ink.gamma_multiply(0.5)) }
    let time = desk.mode == Mode::Time;
    for (part, on) in [
        (Part::Down, if time { m.time == SOUNDS } else { m.octave == 2 }), (Part::Up, if time { m.time == TIE } else { m.octave == 1 }),
        (Part::Accent, if time { m.time == REST } else { m.accent }), (Part::Slide, m.slide),
    ] { lamp(p, pos2(mid(part).x, LAMP), on) }
    text(p, pos2(917.0, 505.0), &if writes { format!("WRITES STEP {}", step + 1) } else { format!("STEP {}", step + 1) }, 9.0, ink);

    text(p, pos2(1106.0, 340.0), "BACK", 8.6, ink);
    put(Part::Back, flat);
    text(p, pos2(1106.0, LAMP), "STEP", 8.6, ink);
    put(Part::Next, wide);
    text(p, pos2(1106.0, 495.0), "NEXT", 9.4, ink);
}

/// What a cell of the drawer shows for its step, and the names of its rows.
fn drawer(p: &Pen, w: &Writer, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let ink = p.ink();
    let r = Rect::from_min_max(pos2(0.0, CASE), pos2(W, l.size.y));
    plastic(p, r, &[(0.0, mix(def.style.bottom, Color32::BLACK, 0.10)), (1.0, def.style.bottom)]);
    p.grad(Rect::from_min_size(r.min, vec2(W, 9.0)), &[(0.0, shade(150)), (1.0, shade(0))]);
    let left = COLUMNS.0 - 10.0;
    let row = |y: f32, t: &str| { p.bold(pos2(left, y), Align2::RIGHT_CENTER, t, 8.6, ink); };
    row(HEAD_Y, "STEP");
    for (y, t) in [(772.0, "TRANSPOSE"), (793.0, "ACCENT"), (814.0, "SLIDE"), (835.0, "TIME")] { row(y, t) }
    let (len, plays) = (w.len(ps), sh.step.load(Relaxed) as usize);
    let writes = v.desk.mode != Mode::Normal;
    let shown = w.shown(&v.desk, sh, ps);
    let name_rows = |c: &Placed, names: &[&str]| for (i, n) in names.iter().enumerate() {
        let h = c.rect.height() / names.len() as f32;
        p.bold(pos2(left, c.rect.max.y - (i as f32 + 0.5) * h), Align2::RIGHT_CENTER, n, 7.6, ink);
    };
    let step_of = |x: f32| ((x - COLUMNS.0) / COLUMNS.1) as usize;
    for i in 0..STEPS {
        let r = place(Part::Column(i as u8));
        let hot = v.hover == Some(Hit::Write(Part::Column(i as u8)));
        p.fill(r, 2.0, if i == plays { RED } else if hot { Color32::from_gray(0x48) } else { BLACK });
        text(p, r.center(), &(i + 1).to_string(), 9.4, if i == plays { Color32::WHITE } else if i < len { ORANGE } else { Color32::from_gray(0x68) });
        if writes && i == shown { p.edge(Rect::from_min_max(r.min - vec2(2.5, 2.5), pos2(r.max.x + 2.5, 846.0)), 3.0, 1.6, ORANGE) }
    }
    for c in l.controls.iter().filter(|c| c.rect.min.y >= CASE) {
        let _own = p.own(c);
        let q = &ps[c.index];
        let (at, hot) = (q.value(), v.hover == Some(Hit::Control(c.index)));
        if sh.learning() == Some(c.index) { p.fill(c.rect.expand(2.0), 3.0, AMBER) }
        let step = step_of(c.x);
        let faint = |c: Color32| if step < len { c } else { mix(c, def.style.bottom, 0.65) };
        let cell = |r: Rect, on: bool| {
            p.fill(r, 2.0, faint(if on { BLACK } else if hot { Color32::from_gray(0xf4) } else { Color32::from_gray(0xe2) }));
            p.edge(r, 2.0, 0.7, faint(Color32::from_gray(0x6a)));
        };
        let print = |on: bool| faint(if on { PALE } else { Color32::from_gray(0x78) });
        match c.kind {
            Kind::Column(names) => {
                if step == 0 { name_rows(c, names) }
                let h = c.rect.height() / names.len() as f32;
                let Marks { note, accent, slide, time, .. } = w.marks(ps, step);
                for (i, name) in names.iter().enumerate() {
                    let r = Rect::from_min_size(pos2(c.rect.min.x, c.rect.max.y - (i as f32 + 1.0) * h), vec2(c.rect.width(), h)).shrink2(vec2(0.0, 0.7));
                    let black = name.contains('#');
                    p.fill(r, 1.0, faint(Color32::from_gray(if black { 0xae } else { 0xe2 } + if hot { 10 } else { 0 })));
                    if i != note as usize || time == REST { continue }
                    // a tie lets the note before it sound on, whatever is written here
                    if time == TIE { p.edge(r, 1.0, 1.2, faint(BLACK)); continue }
                    p.fill(r, 1.0, faint(if accent { RED } else { BLACK }));
                    if slide { p.line(pos2(r.max.x - 14.0, r.center().y), pos2(r.max.x + 5.0, r.center().y), 3.0, faint(ORANGE)) }
                }
            }
            Kind::Choice(names) => {
                let now = (at * q.steps().unwrap_or(1) as f32).round() as u8;
                let wide = c.rect.width() / names.len() as f32;
                for (i, (t, s)) in names.iter().enumerate() {
                    let r = Rect::from_min_size(pos2(c.rect.min.x + i as f32 * wide, c.rect.min.y), vec2(wide, c.rect.height())).shrink2(vec2(0.7, 0.5));
                    cell(r, now == *s);
                    let c = print(now == *s);
                    match *t { "~note" => sign(p, r.center(), SOUNDS, c), "~tie" => sign(p, r.center(), TIE, c), "~rest" => sign(p, r.center(), REST, c), t => { text(p, r.center(), &t.to_uppercase(), 7.0, c); } }
                }
            }
            Kind::Value => {
                text(p, c.rect.center() - vec2(0.0, 29.0), &c.label.to_uppercase(), 9.0, ink);
                p.fill(c.rect, 3.0, if hot { Color32::from_gray(0x38) } else { BLACK });
                text(p, c.rect.center(), &q.text(at), 18.0, ORANGE);
                if let Some(g) = sh.ghost(c.index) { p.fill(Rect::from_center_size(pos2(c.rect.min.x + c.rect.width() * g, c.rect.max.y - 2.0), vec2(3.0, 6.0)), 0.0, AMBER) }
                for (i, t) in ["drag to set", "how many play"].iter().enumerate() { text(p, c.rect.center() + vec2(0.0, 27.0 + 11.0 * i as f32), t, 7.6, ink); }
            }
            _ => {
                cell(c.rect.shrink2(vec2(0.7, 0.5)), at > 0.5);
                text(p, c.rect.center(), if at > 0.5 { "ON" } else { "-" }, 7.4, print(at > 0.5));
            }
        }
    }
    for (i, t) in ["Click a cell for", "its note, again", "for a rest."].iter().enumerate() { text(p, pos2(1132.0, 716.0 + 12.0 * i as f32), t, 7.8, ink); }
    for (i, t) in ["A slide holds the", "note and glides", "to the next one."].iter().enumerate() { text(p, pos2(1132.0, 802.0 + 12.0 * i as f32), t, 7.8, ink); }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn panel(p: &Pen, w: &Writer, def: &Panel, l: &Layout, ps: &[P1], sh: &Shared, v: &View, preset: &str) {
    let (light, dark, ink) = (def.style.top, def.style.bottom, p.ink());
    let row = |y0: f32, y1: f32| Rect::from_min_max(pos2(0.0, y0), pos2(W, y1));
    plastic(p, row(0.0, TOP), &[(0.0, Color32::WHITE), (0.03, light), (1.0, mix(light, dark, 0.6))]);
    plastic(p, row(TOP, MIDDLE), &[(0.0, mix(light, Color32::WHITE, 0.35)), (0.03, light), (1.0, dark)]);
    plastic(p, row(MIDDLE, CASE), &[(0.0, light), (0.9, dark), (0.92, mix(dark, Color32::WHITE, 0.5)), (1.0, mix(dark, Color32::BLACK, 0.3))]);
    for y in [TOP, MIDDLE] {
        p.line(pos2(0.0, y - 1.0), pos2(W, y - 1.0), 1.6, shade(90));
        p.line(pos2(0.0, y + 0.6), pos2(W, y + 0.6), 1.4, shine(170));
    }
    for x in [306.0, 852.0] { p.line(pos2(x, 23.0), pos2(x, 108.0), 1.4, ink) }

    // the name over a line, and what it is under it
    let right = 942.0;
    p.p.text(p.at(pos2(right, 204.0)), Align2::RIGHT_CENTER, def.name.to_uppercase(), FontId::new(25.0 * p.s, lettering()), ink);
    p.line(pos2(714.0, 224.0), pos2(right, 224.0), 1.2, ink);
    p.p.text(p.at(pos2(right, 236.0)), Align2::RIGHT_CENTER, def.tagline.to_uppercase(), FontId::new(9.6 * p.s, lettering()), ink);

    board(p, w, def, l, ps, sh, v);
    knobs(p, l, ps, sh, v);
    if l.size.y > CASE { drawer(p, w, def, l, ps, sh, v) }

    let writing = w.status(&v.desk, ps);
    display(p, l, ps, sh, v, writing.as_deref().unwrap_or(preset), 0x4c);

    // the drawer's button, like the one for the effects
    let r = place(Part::Drawer);
    let open = l.size.y > CASE;
    let g = |x: u8| Color32::from_gray(x + if v.hover == Some(Hit::Write(Part::Drawer)) { 0x14 } else { 0 });
    p.fill(r.translate(vec2(0.0, 1.2)), 4.0, shade(200));
    p.grad(r.shrink2(vec2(2.0, 0.0)), &[(0.0, g(if open { 0x20 } else { 0x44 })), (1.0, g(if open { 0x30 } else { 0x1c }))]);
    p.edge(r, 4.0, 2.0, g(0x12));
    p.text(r.center() + vec2(8.0, 0.0), Align2::CENTER_CENTER, "PATTERN", 9.5, PALE);
    let c = pos2(r.min.x + 14.0, r.center().y);
    let up = if open { -1.0 } else { 1.0 };
    let tri = [c + vec2(0.0, 3.0 * up), c + vec2(-4.5, -3.0 * up), c + vec2(4.5, -3.0 * up)].map(|q| p.at(q)).to_vec();
    p.p.add(Shape::convex_polygon(tri, PALE, Stroke::NONE));
}
