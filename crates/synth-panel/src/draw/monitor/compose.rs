//! Page R on the monitor look's screen.
use super::*;
use crate::monitor::compose::{self as paper, BEATS, CELLS, DUR, GRIDS, KEY, MOVE, Paper, TIMES_, UNIT, VEL, WHAT, WINDOW};
use synth_surface::composer::{Composer, INNER, List, Note, Play, SECTIONS, STEPS, Step, TICKS, TRACKS};

fn key_name(k: u8) -> String {
    format!("{}{}", ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][k as usize % 12], k as i32 / 12 - 1)
}
fn times(n: u8) -> String { if n == 0 { "EVER".into() } else { n.to_string() } }

pub(super) fn page(p: &Pen, d: &Desk, sh: &Shared, chosen: usize, on: &dyn Fn(Part) -> bool) {
    let Some(c) = &sh.composer else { return };
    let cell = |i: usize| sh.screen.get(CELLS + i);
    let running = cell(2) > 0.5;
    if d.paper.song { song(p, &d.paper, c, running.then(|| [cell(5), cell(6), cell(7)]), on) } else { pattern(p, d, c, chosen, (running && cell(3) as u8 == d.paper.pattern).then(|| cell(4)), on) }
    let w = &d.paper;
    for n in paper::rows(w.song) {
        let at = paper::row(*n);
        let time = c.time(w.pattern);
        let (list, k) = paper::list_of(w.place);
        let step = c.step(list, k);
        let (name, text) = match *n {
            KEY => ("KEY", key_name(w.note.key)), VEL => ("VEL", w.note.vel.to_string()), DUR => ("LENGTH", w.note.dur.to_string()), BEATS => ("TIME", time.beats.to_string()), UNIT => ("OF", format!("1/{}", time.unit)),
            WHAT => ("STEP", step.play.text()), TIMES_ => ("TIMES", if step.play == Play::End { "-".into() } else { times(step.times) }), _ => ("SHOWN", format!("{}-{}", w.scroll + 1, (w.scroll + WINDOW).min(STEPS))),
        };
        left(p, at.x, at.y, name, HALF);
        left(p, at.x + if *n == MOVE { 46.0 } else { 58.0 }, at.y, &text, GREEN);
        boxed(p, paper::button(*n, false), "-", false, on(Part::Less(*n)));
        boxed(p, paper::button(*n, true), "+", false, on(Part::More(*n)));
    }
    let bars = match w.length { None => "THE SONG GOES ON FOR EVER".into(), Some(t) => format!("THE SONG IS {:.4} BARS OF 4/4", t as f64 / (4 * TICKS) as f64).replace(".0000", "") };
    let used = format!("{} PATTERN{} IN USE", w.used, if w.used == 1 { "" } else { "S" });
    mono(p, pos2(1040.0, if w.song { 472.0 } else { 484.0 }), Align2::RIGHT_CENTER, &if w.song { bars } else { used }, 12.0, HALF);
}

/// The steps of the white keys, and whether it is a sharp.
fn degree(key: u8) -> (i32, bool) {
    let (d, sharp) = [(0, false), (0, true), (1, false), (1, true), (2, false), (3, false), (3, true), (4, false), (4, true), (5, false), (5, true), (6, false)][key as usize % 12];
    (key as i32 / 12 * 7 + d, sharp)
}

fn pattern(p: &Pen, d: &Desk, c: &Composer, chosen: usize, playing: Option<f32>, on: &dyn Fn(Part) -> bool) {
    let w = &d.paper;
    let time = c.time(w.pattern);
    let (slots, size) = (time.slots(), time.slot());
    let x = |slot: f32| paper::slot_x(slot, slots);
    let (first, last) = (paper::staff(0), paper::staff(TRACKS - 1));
    let beat = 4 * TICKS / time.unit as u32;
    for b in 0..time.beats as u32 {
        let at = x(b as f32 * beat as f32 / size as f32 - 0.5);
        // so many that their numbers would touch
        if time.beats <= 16 || b % 2 == 0 { mono(p, pos2(at + 2.0, 91.0), Align2::LEFT_CENTER, &(b + 1).to_string(), 10.0, HALF) }
        p.line(pos2(at, first.min.y), pos2(at, last.max.y), 0.8, DIM.gamma_multiply(0.7));
    }
    for track in 0..TRACKS {
        let (r, name) = (paper::staff(track), paper::name(track));
        let lit = track == chosen;
        let ink = if lit { BLACK } else { GREEN };
        if lit { p.fill(name.union(r), 0.0, GREEN) } else if on(Part::Slot(track as u8)) { p.fill(name, 0.0, DIM.gamma_multiply(0.7)) }
        mono(p, pos2(name.min.x + 6.0, name.center().y), Align2::LEFT_CENTER, &(track + 1).to_string(), 24.0, ink);
        left(p, name.min.x + 30.0, name.center().y, d.names.get(track).map_or("", |n| &n.0), ink);
        let notes: Vec<(usize, Note)> = (0..slots).filter_map(|s| Some((s, c.note(w.pattern, track, s)?))).collect();
        // a clef that suits them, by its own letter
        let mean = notes.iter().map(|n| n.1.key as f32).sum::<f32>() / notes.len().max(1) as f32;
        let (clef, middle) = if !notes.is_empty() && mean < 57.0 { ("F", degree(50).0) } else { ("G", degree(71).0) };
        let quiet = if lit { mix(GREEN, BLACK, 0.45) } else { DIM };
        for k in -2..=2 { p.line(pos2(r.min.x, r.center().y + 5.0 * k as f32), pos2(r.max.x, r.center().y + 5.0 * k as f32), 0.7, quiet) }
        left(p, r.min.x + 5.0, r.center().y, clef, if lit { BLACK } else { HALF });
        for (s, n) in notes {
            let (at, sharp) = degree(n.key);
            // an octave nearer until it is on the staff, or just off it
            let mut from = at - middle;
            while from.abs() > 6 { from -= 7 * from.signum() }
            let q = pos2(x(s as f32), r.center().y - 2.5 * from as f32);
            let ticks = n.dur as u32 * size;
            let mine = lit && w.slot == Some(s);
            let end = x((s + n.dur as usize).min(slots) as f32 - 0.5);
            p.line(pos2(q.x, q.y), pos2(end.max(q.x), q.y), 1.4, if lit { mix(GREEN, BLACK, 0.6) } else { HALF });
            let up = from <= 0;
            let side = if up { 3.4 } else { -3.4 };
            if ticks < 96 { p.line(pos2(q.x + side, q.y), pos2(q.x + side, q.y + if up { -13.0 } else { 13.0 }), 1.1, ink) }
            for f in 0..[12, 6, 3].iter().filter(|t| ticks <= **t).count() {
                let y = q.y + if up { -13.0 + 3.5 * f as f32 } else { 13.0 - 3.5 * f as f32 };
                p.line(pos2(q.x + side, y), pos2(q.x + side + 4.5, y + if up { 3.0 } else { -3.0 }), 1.1, ink);
            }
            // as big as it is loud; a long one is open
            let big = vec2(3.0, 2.3) * (0.72 + 0.04 * n.vel as f32) * 1.25;
            p.p.add(Shape::ellipse_filled(p.at(q), big * p.s, ink));
            if ticks >= 48 { p.p.add(Shape::ellipse_filled(p.at(q), big * 0.55 * p.s, if lit { GREEN } else { BLACK })); }
            if sharp { mono(p, q - vec2(8.5, 0.0), Align2::CENTER_CENTER, "#", 10.0, ink) }
            if mine { p.edge(Rect::from_min_max(pos2(q.x - 6.5, r.min.y + 1.0), pos2(q.x + 6.5, r.max.y - 1.0)), 0.0, 1.4, BLACK) }
        }
    }
    if let Some(t) = playing {
        let at = x(t / size as f32);
        p.line(pos2(at, first.min.y), pos2(at, last.max.y), 1.8, BRIGHT);
    }
    left(p, 76.0, 457.0, "LINE UP WITH", HALF);
    let now = c.grid.load(std::sync::atomic::Ordering::Relaxed);
    for (i, g) in GRIDS.iter().enumerate() { boxed(p, paper::grid(i as u8), &paper::length_name(*g as u32 * size), *g == now, on(Part::Grid(i as u8))) }
}

fn step(p: &Pen, r: Rect, s: Step, end: bool, lit: bool, playing: bool, hot: bool, size: f32) {
    if lit { p.fill(r, 0.0, GREEN) } else {
        if hot { p.fill(r, 0.0, DIM.gamma_multiply(0.7)) }
        p.edge(r, 0.0, if playing { 2.0 } else { 0.8 }, if playing { BRIGHT } else { DIM });
    }
    let text = match s.play {
        Play::End => if end { "END".into() } else { return },
        _ if s.times == 1 => s.play.text(),
        _ if s.times == 0 => format!("{}xEV", s.play.text()),
        _ => format!("{}x{}", s.play.text(), s.times),
    };
    mono(p, r.center() + vec2(0.0, if size > 12.0 { 4.0 } else { 0.0 }), Align2::CENTER_CENTER, &text, size, if lit { BLACK } else if s.play == Play::End { HALF } else { GREEN });
}

/// `playing`: the step of the song, the section in it and the step in that.
fn song(p: &Pen, w: &Paper, c: &Composer, playing: Option<[f32; 3]>, on: &dyn Fn(Part) -> bool) {
    left(p, 76.0, 114.0, "SONG", HALF);
    let steps = c.steps(List::Song);
    for i in w.scroll..(w.scroll + WINDOW).min(STEPS) {
        let r = paper::place(i, w.scroll);
        let lit = i == w.place;
        step(p, r, steps.get(i).copied().unwrap_or_default(), i == steps.len(), lit, playing.is_some_and(|x| x[0] == i as f32), on(Part::Place(i as u16)), 13.0);
        mono(p, r.min + vec2(3.0, 6.5), Align2::LEFT_CENTER, &(i + 1).to_string(), 9.5, if lit { BLACK } else { HALF });
    }
    left(p, 76.0, 206.0, "SECTIONS", HALF);
    for n in 0..SECTIONS {
        let steps = c.steps(List::Section(n as u8));
        for k in 0..INNER {
            let i = STEPS + n * INNER + k;
            let r = paper::place(i, 0);
            if k == 0 { left(p, r.min.x - 14.0, r.center().y, &Play::Section(n as u8).text(), GREEN) }
            step(p, r, steps.get(k).copied().unwrap_or_default(), k == steps.len() && k > 0, i == w.place, playing.is_some_and(|x| x[1] == n as f32 && x[2] == k as f32), on(Part::Place(i as u16)), 11.5);
        }
    }
}
