//! The effects: a board of pedals that opens over the panel, and the button that opens it. It looks the same on every synth, and
//! unlike any of them, because the originals had no such thing.
use super::*;

const TALL: f32 = 184.0;
/// Room for the caption, left of the pedals.
const CAPTION: f32 = 104.0;
const WIDEST: f32 = 250.0;
const KNOB: f32 = 15.0;
const INK: Color32 = Color32::from_rgb(0x18, 0x17, 0x16);
const PALE: Color32 = Color32::from_rgb(0xc8, 0xc4, 0xba);

/// The board, which covers the top of where the preset list opens.
pub fn board(list: Rect) -> Rect {
    Rect::from_min_size(list.min, vec2(list.width(), list.height().min(TALL)))
}

/// Each pedal's case, and the controls on all of them.
pub(crate) fn place(board: Rect, pedals: &[Pedal]) -> (Vec<Rect>, Vec<Placed>) {
    let n = pedals.len().max(1) as f32;
    let step = ((board.width() - CAPTION - 8.0) / n).min(WIDEST);
    let mut controls = Vec::new();
    let cases = pedals.iter().enumerate().map(|(i, d)| {
        let case = Rect::from_min_max(
            pos2(board.min.x + CAPTION + i as f32 * step, board.min.y + 9.0),
            pos2(board.min.x + CAPTION + (i + 1) as f32 * step - 10.0, board.max.y - 11.0),
        );
        let mut add = |index, kind, label, at: Pos2, size| {
            controls.push(Placed { index, kind, label, rect: Rect::from_center_size(at, size), x: at.x, accent: d.colour, grouped: false, skin: Skin::Plain });
        };
        let room = case.width() / d.knobs.len() as f32;
        for (k, (index, label)) in d.knobs.iter().enumerate() {
            add(*index, Kind::Knob, *label, pos2(case.min.x + (k as f32 + 0.5) * room, case.min.y + 28.0), vec2(room.min(60.0), 48.0));
        }
        add(d.switch, Kind::Button, "", pos2(case.center().x, case.max.y - 24.0), vec2(56.0, 40.0));
        case
    }).collect();
    (cases, controls)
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

fn knob(p: &Pen, c: &Placed, v: f32, ghost: Option<f32>, hot: bool) {
    let at = pos2(c.x, c.rect.min.y + 24.0);
    let dir = |v: f32| { let a = (120.0 + 300.0 * v).to_radians(); vec2(a.cos(), a.sin()) };
    for i in 0..=10 {
        let d = dir(i as f32 / 10.0);
        p.line(at + d * (KNOB + 2.5), at + d * (KNOB + 5.0), 1.0, INK);
    }
    if let Some(g) = ghost { p.line(at + dir(g) * (KNOB + 1.0), at + dir(g) * (KNOB + 8.0), 2.4, Color32::WHITE) }
    p.shadow(Rect::from_center_size(at, Vec2::splat(2.0 * KNOB)), KNOB, 3.0, 6.0, 150);
    let g = |x: u8| Color32::from_gray(x + if hot { 0x18 } else { 0 });
    p.disc(at, KNOB, g(0x50), g(0x0c));
    p.disc(at, KNOB - 3.0, g(0x34), g(0x20));
    p.line(at + dir(v) * 3.0, at + dir(v) * (KNOB - 1.0), 2.2, Color32::from_gray(0xf4));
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
        p.print(pos2(case.center().x, case.min.y + 91.0), &d.name.to_uppercase(), 13.0, INK);
    }
    for c in &l.pedals {
        let q = &ps[c.index];
        let hot = v.hover == Some(Hit::Control(c.index));
        if sh.learning() == Some(c.index) { p.fill(c.rect.shrink(1.0), 4.0, Color32::WHITE.gamma_multiply(0.5)) }
        if c.kind == Kind::Knob {
            knob(p, c, q.value(), sh.ghost(c.index), hot);
            p.text(pos2(c.x, c.rect.max.y + 5.0), Align2::CENTER_CENTER, &c.label.to_uppercase(), 9.0, INK);
            p.text(pos2(c.x, c.rect.max.y + 17.0), Align2::CENTER_CENTER, &q.text(q.value()), 9.5, INK.gamma_multiply(0.8));
        } else {
            let at = c.rect.center();
            p.disc(at + vec2(0.0, 1.5), 15.0, shade(120), shade(120));
            p.disc(at, 14.0, Color32::from_gray(0xc8), Color32::from_gray(0x58));
            let g = |x: u8| Color32::from_gray(x + if hot { 0x10 } else { 0 });
            p.disc(at, 10.0, g(0xe8), g(0x90));
            p.led(at - vec2(36.0, 0.0), q.value() > 0.5, LED);
        }
    }
}
