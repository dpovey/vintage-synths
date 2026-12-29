//! The effects: a board of pedals that opens over the panel, and the button that opens it. It looks the same on every synth, and
//! unlike any of them, because the originals had no such thing.
use super::*;

const TALL: f32 = 184.0;
/// Room for the caption, left of the pedals.
const CAPTION: f32 = 84.0;
/// Between two pedals, and the most room a knob gets: a pedal is as wide as its knobs need, so that one with four is no tighter than the rest.
const GAP: f32 = 8.0;
const WIDEST: f32 = 66.0;
/// A knob, which is smaller where its marks would reach the next one's.
const KNOB: f32 = 15.0;
fn radius(room: f32) -> f32 { KNOB.min(0.5 * room - 5.0) }
/// The box for a note: its size where there is room, and how much of each end is an arrow, beside room for the text.
const NOTE: Vec2 = vec2(58.0, 19.0);
fn arrow(r: Rect) -> f32 { 13.0f32.min(0.5 * (r.width() - 28.0)) }
/// The meter's lamps, by the dB at which each is lit.
const STEPS: [f32; 10] = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 13.0, 16.0, 20.0];
const INK: Color32 = Color32::from_rgb(0x18, 0x17, 0x16);
const PALE: Color32 = Color32::from_rgb(0xc8, 0xc4, 0xba);

/// The board, which covers the top of where the preset list opens.
pub fn board(list: Rect) -> Rect {
    Rect::from_min_size(list.min, vec2(list.width(), list.height().min(TALL)))
}

/// Each pedal's case, and the controls on all of them.
pub(crate) fn place(board: Rect, pedals: &[Pedal]) -> (Vec<Rect>, Vec<Placed>) {
    let n = pedals.iter().map(|d| d.knobs.len()).sum::<usize>().max(1) as f32;
    let room = ((board.width() - CAPTION - 8.0 - GAP * pedals.len() as f32) / n).min(WIDEST);
    let mut controls = Vec::new();
    let mut x = board.min.x + CAPTION;
    let cases = pedals.iter().map(|d| {
        let case = Rect::from_min_max(pos2(x, board.min.y + 9.0), pos2(x + room * d.knobs.len() as f32, board.max.y - 11.0));
        x = case.max.x + GAP;
        let mut add = |index, kind, label, at: Pos2, size| {
            controls.push(Placed { index, kind, label, rect: Rect::from_center_size(at, size), x: at.x, accent: d.colour, grouped: false, skin: Skin::Plain });
        };
        for (k, (index, label)) in d.knobs.iter().enumerate() {
            add(*index, Kind::Knob, *label, pos2(case.min.x + (k as f32 + 0.5) * room, case.min.y + 28.0), vec2(room.min(60.0), 48.0));
        }
        let y = case.max.y - 24.0;
        if let Some(note) = d.note {
            // the switch makes room for it
            let size = vec2(NOTE.x.min(case.width() - 60.0), NOTE.y);
            let left = case.max.x - 5.0 - size.x;
            add(d.switch, Kind::Button, "", pos2((case.min.x + 40.0).min(left - 18.0), y), vec2(32.0, 40.0));
            add(note, Kind::Note, "NOTE", pos2(left + 0.5 * size.x, y + 4.0), size);
        } else {
            add(d.switch, Kind::Button, "", pos2(case.center().x, y), vec2(56.0, 40.0));
        }
        case
    }).collect();
    (cases, controls)
}

/// The value a click on a note's box means: its arrows go to the next one down or up.
pub(super) fn pointed(c: &Placed, now: f32, steps: Option<usize>, at: Pos2) -> Option<f32> {
    let step = 1.0 / steps.unwrap_or(1).max(1) as f32;
    let end = arrow(c.rect);
    if at.x < c.rect.min.x + end { Some((now - step).max(0.0)) } else if at.x > c.rect.max.x - end { Some((now + step).min(1.0)) } else { None }
}

/// What the board shows besides parameters: how many lamps are lit, and the echo's time in ms.
pub(crate) fn shown(sh: &Shared) -> [u32; 2] {
    let [reduction, echo_s] = sh.effects();
    [lit(reduction) as u32, (echo_s * 1e3).round() as u32]
}
fn lit(reduction: f32) -> usize {
    STEPS.iter().filter(|s| reduction >= **s).count()
}

pub(super) fn button(p: &Pen, r: Rect, open: bool, any_on: bool, hot: bool) {
    let g = |x: u8| Color32::from_gray(x + if hot { 0x14 } else { 0 });
    p.fill(r.translate(vec2(0.0, 1.2)), 4.0, shade(200));
    p.grad(r.shrink2(vec2(2.0, 0.0)), &[(0.0, g(if open { 0x20 } else { 0x44 })), (1.0, g(if open { 0x30 } else { 0x1c }))]);
    p.edge(r, 4.0, 2.0, g(0x12));
    p.led(pos2(r.min.x + 13.0, r.center().y), any_on, LED);
    let room = Rect::from_min_max(pos2(r.min.x + 20.0, r.min.y), r.max);
    p.text(room.center(), Align2::CENTER_CENTER, "EFFECTS", 9.5, PALE);
}

fn note(p: &Pen, c: &Placed, text: &str, hot: bool) {
    p.text(pos2(c.rect.center().x, c.rect.min.y - 7.0), Align2::CENTER_CENTER, c.label, 9.0, INK);
    p.fill(c.rect, 3.0, Color32::from_gray(if hot { 0x30 } else { 0x20 }));
    p.text(c.rect.center(), Align2::CENTER_CENTER, text, 10.0, PALE);
    let end = 0.5 * arrow(c.rect);
    for (x, d) in [(c.rect.min.x + end, -1.0), (c.rect.max.x - end, 1.0)] {
        let tip = pos2(x + 2.5 * d, c.rect.center().y);
        for y in [-4.0, 4.0] { p.line(tip, tip + vec2(-4.0 * d, y), 1.4, PALE) }
    }
}

/// How much the compressor turns down: a row of lamps under the name.
fn meter(p: &Pen, case: Rect, lit: usize) {
    let all = Rect::from_min_max(pos2(case.min.x + 9.0, case.min.y + 102.0), pos2(case.max.x - 9.0, case.min.y + 109.0));
    p.fill(all.expand(2.0), 2.0, Color32::from_gray(0x14));
    let w = all.width() / STEPS.len() as f32;
    for (i, step) in STEPS.iter().enumerate() {
        let x = all.min.x + i as f32 * w;
        p.fill(Rect::from_min_max(pos2(x + 0.7, all.min.y), pos2(x + w - 0.7, all.max.y)), 1.0, if i < lit { LED } else { mix(LED, Color32::BLACK, 0.78) });
        if matches!(i, 0 | 3 | 6 | 9) { p.text(pos2(x + 0.5 * w, all.max.y + 7.5), Align2::CENTER_CENTER, &format!("{step:.0}"), 8.0, INK) }
    }
}

fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let (at, r) = (pos2(c.x, c.rect.min.y + 24.0), radius(c.rect.width()));
    let dir = |v: f32| { let a = (120.0 + 300.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(at + d * (r + 2.5), at + d * (r + 5.0), 1.0, INK);
    }
    if let Some(g) = ghost { p.line(at + dir(g) * (r + 1.0), at + dir(g) * (r + 8.0), 2.4, Color32::WHITE) }
    p.shadow(Rect::from_center_size(at, Vec2::splat(2.0 * r)), r, 3.0, 6.0, 150);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.disc(at, r, g(0x50), g(0x0c));
    p.disc(at, r - 3.0, g(0x34), g(0x20));
    p.line(at + dir(v) * 3.0, at + dir(v) * (r - 1.0), 2.2, Color32::from_gray(0xf4));
}

/// The open board.
pub(super) fn draw(p: &Pen, l: &Layout, defs: &[Pedal], ps: &[P1], sh: &Shared, v: &View) {
    let b = l.board;
    p.shadow(b, 5.0, 5.0, 14.0, 220);
    p.fill(b, 5.0, Color32::from_gray(0x0e));
    p.grad(b.shrink(2.0), &[(0.0, Color32::from_gray(0x2e)), (0.04, Color32::from_gray(0x22)), (1.0, Color32::from_gray(0x18))]);
    let mut rnd = synth_noise(5);
    for _ in 0..260 {
        // carpet
        let at = b.min + vec2(3.0 + rnd() * (b.width() - 6.0), 3.0 + rnd() * (b.height() - 6.0));
        p.line(at, at + vec2(rnd() * 3.0 - 1.5, rnd() * 3.0 - 1.5), 0.7, shine(9));
    }
    let x = b.min.x + 14.0;
    p.text(pos2(x, b.min.y + 24.0), Align2::LEFT_CENTER, "EFFECTS", 13.0, PALE);
    for (i, t) in ["added after", "the synth,", "left to right"].iter().enumerate() {
        p.text(pos2(x, b.min.y + 44.0 + 13.0 * i as f32), Align2::LEFT_CENTER, t, 10.0, PALE.gamma_multiply(0.7));
    }

    let mid = b.max.y - 50.0;
    for w in l.cases.windows(2) { p.line(pos2(w[0].max.x - 2.0, mid), pos2(w[1].min.x + 2.0, mid), 4.0, Color32::from_gray(0x05)) }
    for (case, d) in l.cases.iter().zip(defs) {
        p.shadow(*case, 7.0, 4.0, 8.0, 200);
        p.fill(*case, 7.0, mix(d.colour, Color32::BLACK, 0.45));
        p.fill(Rect::from_min_max(case.min, case.max - vec2(0.0, 4.0)), 7.0, d.colour);
        p.grad(Rect::from_min_max(case.min + vec2(3.0, 1.0), pos2(case.max.x - 3.0, case.min.y + 60.0)), &[(0.0, shine(16)), (1.0, shine(0))]);
        let name = d.name.to_uppercase();
        let size = 13.0f32.min(13.0 * (case.width() - 12.0) / p.print_width(&name, 13.0));
        p.print(pos2(case.center().x, case.min.y + 91.0), &name, size, INK);
        if d.meter { meter(p, *case, lit(sh.effects()[0])) }
    }
    // the knobs whose place a note has taken
    let idle = |i: usize| defs.iter().any(|d| d.knobs[0].0 == i && d.note.is_some_and(|n| ps[n].value() > 0.0));
    for c in &l.pedals {
        let _own = p.owns(Hit::Control(c.index), INK);
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect.shrink(1.0), 4.0, Color32::WHITE.gamma_multiply(0.5)) }
        if c.kind == Kind::Note {
            note(p, c, &q.text(q.value()), hot);
        } else if c.kind == Kind::Knob {
            knob(p, c, q.value(), sh.ghost(c.index), hot);
            let mut text = q.text(q.value());
            if idle(c.index) {
                p.disc(pos2(c.x, c.rect.min.y + 24.0), radius(c.rect.width()) + 2.0, c.accent.gamma_multiply(0.6), c.accent.gamma_multiply(0.6));
                // what the note comes to at this tempo, once the host has run it
                let s = sh.effects()[1];
                text = if s <= 0.0 { String::new() } else if s < 0.9995 { format!("{:.0} ms", s * 1e3) } else { format!("{s:.2} s") };
            }
            p.text(pos2(c.x, c.rect.max.y + 5.0), Align2::CENTER_CENTER, &short(c.label), 9.0, INK);
            p.text(pos2(c.x, c.rect.max.y + 17.0), Align2::CENTER_CENTER, &text, 9.5, INK.gamma_multiply(0.8));
        } else {
            let at = c.rect.center();
            p.disc(at + vec2(0.0, 1.5), 15.0, shade(120), shade(120));
            p.disc(at, 14.0, Color32::from_gray(0xc8), Color32::from_gray(0x58));
            let g = |x: u8| Color32::from_gray(x + if hot { 0x10 } else { 0 });
            p.disc(at, 10.0, g(0xe8), g(0x90));
            p.led(at - vec2(if c.rect.width() < 40.0 { 24.0 } else { 36.0 }, 0.0), q.value() > 0.5, LED);
        }
    }
}

/// A knob's name as there is room for it.
pub(super) fn short(label: &str) -> String {
    if label == "Threshold" { "THRESH".into() } else { label.to_uppercase() }
}
