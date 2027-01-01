//! The light in the keys that play, amber, and magenta for those that are pressed, over the panel's own drawing of them, and the box a right-click on the keys opens.

use super::*;
use crate::glow::{LABEL, Light, Played};

/// The light's colours: at a key's dark edge, all through it, where it is hottest, and the moment it is struck.
struct Colours([Color32; 4]);
/// The displays' amber, a little nearer to gold.
const AMBER_LIGHT: Colours = Colours([Color32::from_rgb(0xf0, 0x80, 0x0c), Color32::from_rgb(0xff, 0xa8, 0x28), Color32::from_rgb(0xff, 0xdc, 0x88), Color32::from_rgb(0xff, 0xf5, 0xd6)]);
/// Under full pressure. Both have all the red there is, so what is between them is coral and rose, never brown or grey.
const MAGENTA_LIGHT: Colours = Colours([Color32::from_rgb(0xe8, 0x1c, 0x9c), Color32::from_rgb(0xff, 0x38, 0xc0), Color32::from_rgb(0xff, 0x9c, 0xe6), Color32::from_rgb(0xff, 0xe0, 0xf8)]);
/// What a weak light shines through in a white key, also in one of another colour: amber through blue would be grey.
const IVORY: Color32 = Color32::from_rgb(0xf0, 0xee, 0xe8);
fn colours(press: f32) -> [Color32; 4] {
    std::array::from_fn(|i| mix(AMBER_LIGHT.0[i], MAGENTA_LIGHT.0[i], press))
}

/// Something that lights up: with which keys, where, and for a white key the part between its black neighbours.
struct Spot {
    keys: u128,
    rect: Rect,
    neck: Option<Rect>,
}
impl Spot {
    fn button(keys: u128, rect: Rect) -> Self {
        Self { keys, rect, neck: None }
    }
}

/// What the panel's own drawing shows as played: the keys the engine sounds, except where a pattern's written notes are shown instead.
pub(crate) fn played(look: Look, ps: &[P1], sh: &Shared, v: &View) -> Played {
    let mut p = Played { down: sh.sounding(), strikes: sh.strikes().map(Some), pressures: sh.pressures() };
    if let Look::Plated(w) = look && v.desk.mode == writer::Mode::Normal && (sh.step.load(Relaxed) as usize) < crate::grid::STEPS {
        let m = w.marks(ps, w.shown(&v.desk, sh, ps));
        let (sounds, heard) = (p.down, p.strikes);
        (p.down, p.strikes) = (0, [None; _]);
        if sounds != 0 && m.time != writer::REST {
            // it has the strength of the note that is heard, which may be in another key
            let (from, to) = (sounds.trailing_zeros() as usize, (writer::FIRST_KEY + m.note) as usize);
            p.down = 1 << to;
            (p.strikes[to], p.pressures[to]) = (heard[from], p.pressures[from]);
        }
    }
    p
}

/// The places that light up when every key is struck this hard (0..1), and by which keys.
pub(crate) fn places(look: Look, l: &Layout, hard: f32) -> Vec<(u128, Rect)> {
    spots(look, l, |_| hard).into_iter().map(|s| (s.keys, s.rect)).collect()
}
/// `hard`: how hard a key was last struck.
fn spots(look: Look, l: &Layout, hard: impl Fn(u8) -> f32) -> Vec<Spot> {
    match look {
        // its notes are played with buttons under a printed keyboard
        Look::Plated(_) => l.keys.iter().map(|(n, r, b)| Spot::button(1 << n, plated::note(*r, *b))).collect(),
        Look::Buttoned(b) => b.keys.iter().enumerate().map(|(i, k)| Spot::button(1 << k.0 | 1 << k.1, buttoned::place(crate::grid::Part::Name(i as u8 + 1)))).collect(),
        Look::Boxed(b) => b.pads.iter().enumerate().map(|(i, k)| Spot::button(1 << k.1, boxed::place(crate::grid::Part::Name(i as u8)))).collect(),
        Look::Slabs(b) => b.pads.iter().enumerate().map(|(i, k)| Spot::button(1 << k.1, slabs::place(crate::grid::Part::Name(i as u8)))).collect(),
        Look::Gridded(g) => g.keys.iter().enumerate().map(|(i, k)| Spot::button(1 << k.0 | k.1.map_or(0, |o| 1 << o.1), gridded::place(crate::grid::Part::Name(i as u8 + 1)))).collect(),
        // a pad lights for the drum it plays with PERC too, whether or not that is on, if it plays it about as hard
        Look::Machines(m) => (0..m.drums.len()).filter_map(|n| {
            let r = machines::place(crate::machines::Part::Drum(n as u8), m)?;
            let keys = [false, true].iter().filter_map(|perc| m.under(n, *perc)).filter(|d| m.answers(d, hard(d.key))).fold(0, |keys, d| keys | 1 << d.key);
            (keys != 0).then(|| Spot::button(keys, r))
        }).collect(),
        _ => {
            let blacks: Vec<Rect> = l.keys.iter().filter(|k| k.2).map(|k| k.1).collect();
            let white = |r: Rect| {
                let low = blacks.iter().filter(|b| b.intersects(r)).map(|b| b.max.y).fold(r.min.y, f32::max);
                let left = blacks.iter().filter(|b| b.min.x < r.min.x).map(|b| b.max.x).fold(r.min.x, f32::max);
                let right = blacks.iter().filter(|b| b.max.x > r.max.x).map(|b| b.min.x).fold(r.max.x, f32::min);
                Rect::from_min_max(pos2(left, r.min.y), pos2(right, low))
            };
            l.keys.iter().map(|(n, r, b)| Spot { keys: 1 << n, rect: *r, neck: (!b).then(|| white(*r)) }).collect()
        }
    }
}

/// Light that fades out over `blur` around the edge. Over something dark it adds up; over something light it colours it.
fn halo(p: &Pen, r: Rect, round: f32, blur: f32, c: Color32, k: f32) {
    let c = c.gamma_multiply(k);
    let c = Color32::from_rgba_premultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * 0.8) as u8);
    p.p.add(egui::epaint::RectShape::filled(p.r(r), round * p.s, c).with_blur_width(blur * p.s));
}

pub(super) fn keys(p: &Pen, look: Look, l: &Layout, v: &View) {
    let lit: Vec<(Spot, Light)> = spots(look, l, |key| v.glow.keys.hard(key)).into_iter().map(|s| { let k = v.glow.keys.brightest(s.keys); (s, k) }).filter(|s| s.1.glow > 0.0).collect();
    // the halos first, so that none lies over a key that is lit
    for (s, k) in &lit {
        let [_, warm, ..] = colours(k.press);
        let open = s.rect.with_min_y(s.neck.map_or(s.rect.min.y, |n| (n.max.y - 6.0).max(n.min.y)));
        // harder also reaches further
        let far = k.glow * k.glow;
        halo(p, open.expand(6.0 + 3.0 * k.strike), 9.0, 30.0, warm, 0.36 * (far + 0.5 * k.strike));
        halo(p, open.expand(2.0 + k.strike), 5.0, 10.0, warm, 0.58 * (k.glow + 0.17 * k.strike));
    }
    for (s, k) in &lit {
        let [deep, warm, hot, struck] = colours(k.press);
        let at = |c: Color32| mix(c, struck, 0.6 * k.strike);
        let c = |c: Color32, a: f32| at(c).gamma_multiply(k.glow * a);
        if let Some(neck) = s.neck {
            // as if by itself on ivory, but covering more of what is there
            let c = |c: Color32, a: f32| {
                let (k, cover) = (k.glow * a, 1.0 - (1.0 - k.glow * a).powi(3));
                mix(IVORY, at(c), k / cover).gamma_multiply(cover)
            };
            let (r, y) = (s.rect.shrink2(vec2(1.2, 0.0)), neck.max.y);
            let neck = Rect::from_min_max(pos2(neck.min.x.max(r.min.x), r.min.y), pos2(neck.max.x.min(r.max.x), y));
            let mid = mix(deep, warm, (y - r.min.y) / r.height());
            p.grad(neck, &[(0.0, c(deep, 0.9)), (1.0, c(mid, 0.96))]);
            p.grad(Rect::from_min_max(pos2(r.min.x, y), r.max - vec2(0.0, 2.0)), &[(0.0, c(mid, 0.96)), (0.55, c(mix(warm, hot, 0.6), 0.97)), (1.0, c(warm, 0.96))]);
        } else {
            let r = s.rect.shrink(1.6);
            p.fill(r, 2.0, c(deep, 0.95));
            p.grad(r.shrink(1.4), &[(0.0, c(mix(deep, warm, 0.5), 0.95)), (0.6, c(mix(warm, hot, 0.6), 0.95)), (1.0, c(warm, 0.95))]);
        }
    }
}

/// The box: beside the mouse, all of it on the panel.
pub(crate) fn asks(at: Pos2, size: Vec2) -> Rect {
    let room = vec2(178.0, 30.0);
    let min = at + vec2(2.0, -room.y - 2.0);
    Rect::from_min_size(pos2(min.x.min(size.x - room.x - 4.0).max(4.0), min.y.max(4.0)), room)
}
pub(super) fn question(p: &Pen, r: Rect, on: bool, hot: bool) {
    p.shadow(r, 5.0, 3.0, 9.0, 170);
    p.fill(r, 5.0, Color32::from_rgb(0x1a, 0x0c, 0x07));
    p.edge(r, 5.0, 1.2, AMBER.gamma_multiply(0.5));
    if hot { p.fill(r.shrink(3.0), 3.0, AMBER.gamma_multiply(0.22)) }
    let b = Rect::from_center_size(pos2(r.min.x + 17.0, r.center().y), vec2(12.0, 12.0));
    p.edge(b, 2.0, 1.2, AMBER);
    if on { p.fill(b.shrink(3.0), 1.0, AMBER) }
    p.text(pos2(r.min.x + 32.0, r.center().y), Align2::LEFT_CENTER, LABEL, 13.0, AMBER);
}
