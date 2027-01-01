//! Where the pedals lie: from right to left as the sound goes, the first row in front and the next ones behind it. Everything is in the units of the
//! effects' panels; the scale is what turns them into points of the window.
//!
//! Rows are packed as full as the width takes, and the scale and the number of rows are chosen together: many wide rows make small pedals, and so does one
//! long one.

/// At the sides, between pedals in a row, and between rows.
pub const SIDE: f32 = 16.0;
const GAP: f32 = 28.0;
const BACK: f32 = 40.0;
/// Two low units that are no higher than this together share a place, one behind the other.
const TALL: f32 = 500.0;
/// Room above the last row for the buttons of a pedal.
const ABOVE: f32 = 14.0;
/// Scales: below the first a knob can't be used; the second is the most that is chosen without being asked for, the third the most.
pub const LEAST: f32 = 0.36;
const MOST: f32 = 0.7;
pub const BIG: f32 = 1.0;
/// Above this, larger pedals are worth less.
const COMFORT: f32 = 0.55;
/// The layout stays as it is while it is at least this good beside the best one.
const KEEP: f32 = 0.94;

/// A place in a row: one pedal or two.
#[derive(Clone, PartialEq, Debug)]
struct Pile {
    first: usize,
    n: usize,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub row: usize,
}

/// A row's front edge and depth, in points.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Row {
    pub base: f32,
    pub depth: f32,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Layout {
    pub scale: f32,
    /// In points, one for each pedal.
    pub spots: Vec<Spot>,
    pub rows: Vec<Row>,
    /// The height of all of it, at least the window's.
    pub tall: f32,
    /// How wide its rows may be, before the scale: as many pedals are in each as that takes.
    pub reach: f32,
}

fn piles(sizes: &[(f32, f32)]) -> Vec<Pile> {
    let (mut all, mut i) = (Vec::new(), 0);
    while i < sizes.len() {
        let (w, h) = sizes[i];
        match sizes.get(i + 1) {
            Some(b) if h + b.1 + GAP * 0.6 <= TALL => all.push(Pile { first: i, n: 2, w: w.max(b.0), h: h + b.1 + GAP * 0.6 }),
            _ => all.push(Pile { first: i, n: 1, w, h }),
        }
        i += all.last().unwrap().n;
    }
    all
}

fn wide(row: &[Pile]) -> f32 {
    row.iter().map(|p| p.w + GAP).sum::<f32>() - GAP
}
fn depth(row: &[Pile]) -> f32 {
    row.iter().fold(0.0, |m, p| m.max(p.h))
}
fn deep(rows: &[&[Pile]]) -> f32 {
    rows.iter().map(|r| depth(r) + BACK).sum::<f32>() - BACK
}
fn widest(rows: &[&[Pile]]) -> f32 {
    rows.iter().map(|r| wide(r)).fold(1.0, f32::max)
}

fn cut<'a>(all: &'a [Pile], breaks: &[usize]) -> Vec<&'a [Pile]> {
    let mut at = 0;
    breaks.iter().map(|n| { at += n; &all[at - n..at] }).collect()
}
/// As many in a row as its width takes.
fn pack(all: &[Pile], width: f32) -> Vec<usize> {
    let (mut breaks, mut w) = (Vec::new(), 0.0);
    for p in all {
        match breaks.last_mut() {
            Some(n) if w + GAP + p.w <= width + 0.01 => { *n += 1; w += GAP + p.w }
            _ => { breaks.push(1); w = p.w }
        }
    }
    breaks
}

/// The window's size, and the room that is left in it for the pedals.
fn room((w, h): (f32, f32)) -> (f32, f32) {
    ((w - 2.0 * SIDE).max(1.0), (h - 2.0 * SIDE - ABOVE).max(1.0))
}

fn scale(rows: &[&[Pile]], window: (f32, f32)) -> f32 {
    let (w, h) = room(window);
    MOST.min(w / widest(rows)).min(h / deep(rows))
}
/// How good a layout is: size counts for less once the knobs are comfortable, and every further row costs a little.
fn worth(rows: &[&[Pile]], window: (f32, f32)) -> f32 {
    let s = scale(rows, window);
    (s.min(COMFORT) + 0.3 * (s - COMFORT).max(0.0)) * 0.93_f32.powi(rows.len() as i32 - 1)
}

/// Pedals of these sizes in a window. `asked` is a scale that the player has chosen. `before` is the layout of the same pedals in the same order, if there was
/// one: small changes of the window keep its rows.
pub fn fit(sizes: &[(f32, f32)], window: (f32, f32), asked: Option<f32>, before: Option<&Layout>) -> Layout {
    let all = piles(sizes);
    if all.is_empty() { return Layout { scale: asked.unwrap_or(0.5), tall: window.1, ..Default::default() } }
    if let Some(s) = asked { return at(sizes, window, s, f32::INFINITY) }
    let mut best = (0.0, 0.0);
    for i in 0..all.len() {
        for j in i..all.len() {
            let reach = wide(&all[i..=j]);
            let w = worth(&cut(&all, &pack(&all, reach)), window);
            if w > best.0 + 1e-6 { best = (w, reach) }
        }
    }
    let (good, mut reach) = best;
    if let Some(b) = before && worth(&cut(&all, &pack(&all, b.reach)), window) >= KEEP * good { reach = b.reach }
    let s = scale(&cut(&all, &pack(&all, reach)), window).max(LEAST);
    // at the least scale the window may be too narrow for such rows, or have room for more
    at(sizes, window, s, if s > LEAST { reach } else { f32::INFINITY })
}

/// At this scale, in rows that are no wider than `reach`, nor than the window. Both stay as they are while a pedal is in the hand, or the others would jump.
pub fn at(sizes: &[(f32, f32)], window: (f32, f32), s: f32, reach: f32) -> Layout {
    let all = piles(sizes);
    let reach = reach.min(room(window).0 / s);
    let breaks = pack(&all, reach);
    let rows = cut(&all, &breaks);
    let d = deep(&rows) * s;
    let tall = window.1.max(d + 2.0 * SIDE + ABOVE);
    let right = (window.0 + if rows.is_empty() { 0.0 } else { widest(&rows) * s }) / 2.0;
    let mut base = tall - (tall - d - ABOVE) / 2.0;
    let mut out = Layout { scale: s, spots: vec![Spot::default(); sizes.len()], rows: Vec::new(), tall, reach };
    for (i, row) in rows.iter().enumerate() {
        let (h, mut x) = (depth(row) * s, right);
        for p in *row {
            x -= p.w * s;
            let mut y = base - (h - p.h * s) / 2.0;
            for (spot, size) in out.spots[p.first..].iter_mut().zip(&sizes[p.first..]).take(p.n) {
                let (w, h) = (size.0 * s, size.1 * s);
                y -= h;
                *spot = Spot { x: x + (p.w * s - w) / 2.0, y, w, h, row: i };
                y -= GAP * 0.6 * s;
            }
            x -= GAP * s;
        }
        out.rows.push(Row { base, depth: h });
        base -= h + BACK * s;
    }
    out
}

/// Of all places that the pedal with this number could have in the order, the nearest to where its middle is held, in points.
pub fn nearest(sizes: &[(f32, f32)], i: usize, window: (f32, f32), s: f32, reach: f32, (x, y): (f32, f32)) -> usize {
    let mut rest = sizes.to_vec();
    let own = rest.remove(i);
    let far = |to: usize| {
        let mut all = rest.clone();
        all.insert(to, own);
        let p = at(&all, window, s, reach).spots[to];
        // it stays where it is unless another place is clearly nearer
        (p.x + p.w / 2.0 - x).hypot(1.6 * (p.y + p.h / 2.0 - y)) - if to == i { 22.0 } else { 0.0 }
    };
    (0..=rest.len()).map(|to| (far(to), to)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(i, |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PEDAL: (f32, f32) = (380.0, 452.0);
    const WAH: (f32, f32) = (545.0, 442.0);
    const LOW: (f32, f32) = (360.0, 233.0);
    const WIDE: (f32, f32) = (640.0, 356.0);

    fn rows(l: &Layout) -> Vec<usize> {
        (0..l.rows.len()).map(|r| l.spots.iter().filter(|s| s.row == r).count()).collect()
    }
    fn is_right(l: &Layout, sizes: &[(f32, f32)], window: (f32, f32)) {
        for (i, a) in l.spots.iter().enumerate() {
            assert!(a.x >= SIDE - 0.1 && a.x + a.w <= window.0 - SIDE + 0.1 && a.y >= 0.0 && a.y + a.h <= l.tall, "{a:?} is inside {window:?}");
            assert!((a.w - sizes[i].0 * l.scale).abs() < 0.01);
            for b in &l.spots[i + 1..] {
                assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{a:?} and {b:?} lie on each other");
                assert!(b.row > a.row || b.row == a.row && b.x < a.x + a.w, "the sound goes from right to left and back");
            }
        }
    }

    #[test]
    fn rows_are_as_full_as_the_window_allows() {
        let window = (1180.0, 620.0);
        let four = [WAH, PEDAL, PEDAL, PEDAL];
        assert_eq!(rows(&fit(&four, window, None, None)), [4]);
        let eleven = [WAH, PEDAL, PEDAL, PEDAL, PEDAL, WIDE, LOW, LOW, WIDE, WIDE, WIDE];
        for n in 1..=11 {
            for w in (500..2600).step_by(37) {
                for h in [300.0, 620.0, 1100.0] {
                    let (sizes, window) = (&eleven[..n], (w as f32, h));
                    let l = fit(sizes, window, None, None);
                    is_right(&l, sizes, window);
                    assert!(l.scale >= LEAST && (l.scale == LEAST || l.tall <= h + 0.01), "it scrolls only when the pedals are as small as they get");
                    is_right(&fit(sizes, window, Some(0.6), None), sizes, (window.0.max(480.0), h));
                }
            }
        }
    }

    #[test]
    fn two_low_units_share_a_place() {
        let l = fit(&[PEDAL, LOW, LOW, WIDE], (1400.0, 600.0), None, None);
        assert_eq!(rows(&l), [4]);
        assert!((l.spots[1].x - l.spots[2].x).abs() < 0.01 && l.spots[2].y < l.spots[1].y);
    }

    #[test]
    fn a_small_change_of_the_window_moves_no_pedal_to_another_row() {
        let six = [WAH, PEDAL, PEDAL, PEDAL, PEDAL, LOW];
        let (mut l, mut turns) = (fit(&six, (700.0, 620.0), None, None), 0);
        for w in (700..1800).chain((700..1800).rev()) {
            let new = fit(&six, (w as f32, 620.0), None, Some(&l));
            if rows(&new) != rows(&l) { turns += 1 }
            l = new;
        }
        assert!((2..=8).contains(&turns), "{turns} changes on the way there and back");
    }

    #[test]
    fn a_pedal_goes_to_the_place_it_is_held_over() {
        let sizes = [WAH, PEDAL, PEDAL, PEDAL, PEDAL, LOW];
        let window = (1180.0, 620.0);
        let l = fit(&sizes, window, None, None);
        for i in 0..sizes.len() {
            let s = l.spots[i];
            assert_eq!(nearest(&sizes, i, window, l.scale, l.reach, (s.x + s.w / 2.0, s.y + s.h / 2.0)), i, "it stays");
        }
        let right = nearest(&sizes, 3, window, l.scale, l.reach, (window.0, l.tall));
        let left = nearest(&sizes, 1, window, l.scale, l.reach, (0.0, 0.0));
        assert_eq!((right, left), (0, 5));
    }
}
