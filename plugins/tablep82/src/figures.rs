//! What the drawer shows: the whole wavetable with the places that are being played, those two waves, and the envelopes.

use super::{Ix, NAMES, Of, of, voice};
use synth_dsp::wavetable::{HALF, POSITIONS, UPPER, Waves};
use synth_panel::{Color32, Sketch};

const PAPER: Color32 = Color32::from_rgb(0x0c, 0x13, 0x28);
const GRID: Color32 = Color32::from_rgb(0x24, 0x34, 0x60);
const DIM: Color32 = Color32::from_rgb(0x3c, 0x5c, 0xa4);
const PRINT: Color32 = Color32::from_rgb(0xc4, 0xd4, 0xf4);
const MAIN: Color32 = Color32::from_rgb(0xff, 0xb4, 0x54);
const SUB: Color32 = Color32::from_rgb(0x5c, 0xe0, 0xd0);

fn paper(s: &Sketch) {
    let (w, h) = s.size();
    s.fill(0.0, 0.0, w, h, PAPER);
}
fn wave(table: usize, at: usize) -> &'static [u8; HALF] {
    voice::picture().stored(table, at)
}
/// Where the group on the panel is: played, or as its knobs say while nothing sounds. The second is the sub's, if it is on.
fn places(s: &Sketch) -> (bool, usize, Option<usize>) {
    let g = s.value(Ix::group as usize) as usize;
    let sub_on = s.value(of(g, Of::sw)) < 3.0;
    // counted from 1, and 0 while it is silent
    let live = |i: usize| (s.reading(i) as usize).checked_sub(1);
    if let Some(main) = live(2 * g) { return (true, main, live(2 * g + 1)) }
    let first = POSITIONS as f32 * s.value(of(g, Of::uw));
    let main = first + s.value(of(g, Of::waves_osc));
    let sub = s.value(of(g, Of::waves_sub)) + if s.value(of(g, Of::sw)) < 0.5 { main } else { first };
    let place = |x: f32| (x as usize).min(2 * POSITIONS - 1);
    (false, place(main), sub_on.then(|| place(sub)))
}

/// All positions, the first in front.
pub fn table(s: &Sketch) {
    paper(s);
    let (w, h) = s.size();
    let table = s.value(Ix::wavetable as usize) as usize;
    let (live, main, sub) = places(s);
    // the half of the double table that the main oscillator is in
    let behind = main >= POSITIONS;
    let first = if behind { POSITIONS } else { 0 };
    let name = if behind { NAMES[UPPER] } else { NAMES[table.min(UPPER)] };
    s.text(w * 0.5, 13.0, 11.0, &format!("{:02}  {}", if behind { UPPER } else { table }, name.to_uppercase()), PRINT);
    let line = |i: usize| -> Vec<(f32, f32)> {
        let back = i as f32 / (POSITIONS - 1) as f32;
        let (x, y) = (16.0 + 118.0 * back, h - 40.0 - (h - 96.0) * back);
        let wave = wave(table, first + i);
        (0..2 * HALF).step_by(2).map(|n| (x + (w - 186.0) * n as f32 / (2 * HALF) as f32, y - 19.0 * Waves::sample(wave, n))).collect()
    };
    for i in (0..POSITIONS).rev() { s.line(&line(i), 0.8, if i % 8 == 0 { PRINT.gamma_multiply(0.62) } else { DIM.gamma_multiply(0.8) }) }
    for (at, colour, name) in [(sub, SUB, "SUB"), (Some(main), MAIN, "MAIN")] {
        let Some(at) = at else { continue };
        if (first..first + POSITIONS).contains(&at) {
            let pts = line(at - first);
            s.line(&pts, if live { 2.4 } else { 1.4 }, colour);
            let end = pts[pts.len() - 1];
            // beside each other where the two waves are close
            s.text(end.0 + if name == "SUB" { 38.0 } else { 15.0 }, end.1, 6.6, name, colour);
        }
    }
    s.text(w * 0.5, h - 9.0, 6.6, if live { "PLAYING" } else { "AS SET; PLAY A NOTE TO SEE IT MOVE" }, PRINT.gamma_multiply(0.7));
}

/// The two waves as the hardware reads them.
pub fn waves(s: &Sketch) {
    paper(s);
    let (w, h) = s.size();
    let table = s.value(Ix::wavetable as usize) as usize;
    let (_, main, sub) = places(s);
    for (i, (at, colour, name)) in [(Some(main), MAIN, "MAIN"), (sub, SUB, "SUB")].into_iter().enumerate() {
        let (top, high) = (24.0 + (h * 0.5) * i as f32, h * 0.5 - 32.0);
        let y = |v: f32| top + high * (0.5 - 0.48 * v);
        s.line(&[(8.0, y(0.0)), (w - 8.0, y(0.0))], 0.6, GRID);
        s.line(&[(w / 2.0, top), (w / 2.0, top + high)], 0.6, GRID);
        let label = match at {
            Some(at) if at >= POSITIONS => format!("{name}  UPPER {}", at - POSITIONS),
            Some(at) => format!("{name}  {at}"),
            None => format!("{name}  OFF"),
        };
        s.text(w / 2.0, top - 11.0, 7.6, &label, colour);
        let Some(at) = at else { continue };
        let wave = wave(table, at);
        let step = (w - 16.0) / (2 * HALF) as f32;
        let pts: Vec<(f32, f32)> = (0..2 * HALF).flat_map(|n| { let v = y(Waves::sample(wave, n)); [(8.0 + step * n as f32, v), (8.0 + step * (n + 1) as f32, v)] }).collect();
        s.line(&pts, 1.3, colour);
    }
}

/// Of the group on the panel, over the same time.
pub fn envelopes(s: &Sketch) {
    paper(s);
    let (w, h) = s.size();
    let g = s.value(Ix::group as usize) as usize;
    let v = |i: Of| s.value(of(g, i));
    let shapes = [
        (Of::attack_1, [v(Of::attack_1), v(Of::decay_1), v(Of::sustain_1), v(Of::release_1)], MAIN, "1 FILTER, WAVES"),
        (Of::attack_2, [v(Of::attack_2), v(Of::decay_2), v(Of::sustain_2), v(Of::release_2)], PRINT, "2 LOUDNESS"),
        (Of::attack_3, [v(Of::attack_3), v(Of::decay_3), 0.0, 0.0], SUB, "3 PITCH, SUB"),
    ];
    let y = |v: f32| h - 12.0 - v * (h - 38.0);
    s.line(&[(8.0, y(0.0)), (w - 8.0, y(0.0))], 0.6, GRID);
    let span = w - 16.0;
    // a time takes room by its knob, so that short ones can be seen too
    let room = |knob: f32| span * (0.015 + 0.235 * knob / 63.0);
    for (i, (which, [a, d, sus, r], colour, name)) in shapes.into_iter().enumerate() {
        let ad = matches!(which, Of::attack_3);
        let automatic = !ad && a >= voice::AUTOMATIC;
        let level = if ad || automatic { 0.0 } else { sus / 63.0 };
        let mut x = 8.0 + room(a);
        let mut pts = vec![(8.0, y(0.0)), (x, y(1.0))];
        let fall = |pts: &mut Vec<(f32, f32)>, x: &mut f32, from: f32, to: f32, knob: f32| {
            for k in 1..=12 { pts.push((*x + room(knob) * k as f32 / 12.0, y(to + (from - to) * (-4.6 * k as f32 / 12.0).exp()))) }
            *x += room(knob);
        };
        fall(&mut pts, &mut x, 1.0, level, if automatic { r } else { d });
        if !ad && !automatic {
            x += span * 0.2;
            pts.push((x, y(level)));
            fall(&mut pts, &mut x, level, 0.0, r);
        }
        s.line(&pts, 1.5, colour);
        s.text(w * (0.18 + 0.32 * i as f32), 12.0, 6.8, name, colour);
    }
}
