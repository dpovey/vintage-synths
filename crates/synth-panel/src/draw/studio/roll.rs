//! The sequencer's page, painted.
use super::*;
use crate::studio::{BEAT, COUNT, GOING, ROLL, Roll, SECOND, TOOLS, tool};
use synth_surface::tape::{Event, LAYERS, MIDDLE, STEPS, Tape};

const LAYER_INKS: [Color32; 4] = [Color32::from_rgb(0x4a, 0x9c, 0xf0), Color32::from_rgb(0xf0, 0x96, 0x32), Color32::from_rgb(0x4c, 0xc0, 0x6c), Color32::from_rgb(0xd8, 0xd8, 0xd4)];

pub(super) fn page(p: &Pen, d: &Studio, l: &Layout, ps: &[P1], sh: &Shared, v: &View) {
    let r = &v.studio.roll;
    let Some(tape) = &sh.tape else { return };
    let (count, beat, layer) = (sh.screen.get(COUNT), sh.screen.get(BEAT), d.layer(ps));
    fine(p, pos2(16.0, 60.0), Align2::LEFT_CENTER, "SEQUENCER TIME", 8.0, INK);
    lit(p, Rect::from_min_max(pos2(110.0, 46.0), pos2(214.0, 76.0)), &format!("{count:04.0}"));
    fine(p, pos2(16.0, 104.0), Align2::LEFT_CENTER, "EVENTS", 8.0, INK);
    lit(p, Rect::from_min_max(pos2(110.0, 90.0), pos2(214.0, 120.0)), &format!("{} of 256", tape.len()));
    for c in &l.controls { control(p, c, ps, sh, v) }
    for (i, (name, _)) in TOOLS.iter().enumerate() {
        let (b, hot) = (tool(i), v.hover == Some(Hit::Studio(Part::Tool(i as u8))));
        let sure = r.sure as usize == i && i >= 7;
        p.fill(b, 3.0, if sure { Color32::from_rgb(0xb0, 0x20, 0x18) } else { Color32::from_gray(if hot { 0x58 } else { 0x34 }) });
        fine(p, b.center(), Align2::CENTER_CENTER, if sure { "sure?" } else { name }, 8.2, Color32::WHITE);
    }
    let name = |n: u8| if n == LAYERS - 1 { "key 4".to_string() } else { format!("layer {}", n + 1) };
    let says = r.chosen.map_or(format!("snap {}     new events go to {}", r.step(), name(layer)), |(_, e)| {
        let volts = |c: u8| (c as f32 - MIDDLE as f32) / 24.0;
        let more = if e.layer == LAYERS - 1 { String::new() } else { format!("     first {} ({:+.2} V)     second {:+.2} V", note_name(e.first), volts(e.first), volts(e.second)) };
        format!("snap {}     {}     from {} to {}{more}", r.step(), name(e.layer), e.start, e.stop)
    });
    fine(p, pos2(524.0, 157.0), Align2::LEFT_CENTER, &says, 9.0, INK);

    let night = Color32::from_rgb(0x16, 0x1a, 0x1e);
    p.fill(ROLL.expand(2.0), 2.0, night);
    p.fill(SECOND.expand(2.0), 2.0, night);
    // the keys a first voltage stands for, where half a volt is an octave
    for n in 0..STEPS {
        let y = Roll::y(n);
        let h = Roll::y(0) - Roll::y(1);
        if matches!(n % 12, 1 | 3 | 6 | 8 | 10) { p.fill(Rect::from_min_max(pos2(ROLL.min.x, y), pos2(ROLL.max.x, y + h)), 0.0, Color32::from_gray(0x10)) }
        if n % 12 == 0 {
            p.line(pos2(ROLL.min.x, y + h), pos2(ROLL.max.x, y + h), 0.7, Color32::from_gray(0x50));
            fine(p, pos2(ROLL.min.x - 6.0, y + h / 2.0), Align2::RIGHT_CENTER, &note_name(n), 8.0, INK);
        }
    }
    fine(p, pos2(ROLL.min.x - 6.0, ROLL.max.y - 7.0), Align2::RIGHT_CENTER, "key 4", 8.0, INK);
    p.line(pos2(ROLL.min.x, ROLL.max.y - 14.0), pos2(ROLL.max.x, ROLL.max.y - 14.0), 0.9, Color32::from_gray(0x70));
    fine(p, pos2(SECOND.min.x - 6.0, SECOND.center().y), Align2::RIGHT_CENTER, "second", 8.0, INK);
    // a line for every beat, or as many as there is room for, with its count
    let every = { let mut n = beat.max(1.0); while n / r.span() as f32 * ROLL.width() < 14.0 { n *= if beat == 10.0 && n != 50.0 { 5.0 } else { 2.0 } } n };
    let mut at = (r.from as f32 / every).ceil() * every;
    while at <= (r.from + r.span()) as f32 {
        let (x, bar) = (r.x(at), (at / every) as u32 % 4 == 0);
        for f in [ROLL, SECOND] { p.line(pos2(x, f.min.y), pos2(x, f.max.y), if bar { 0.9 } else { 0.5 }, Color32::from_gray(if bar { 0x60 } else { 0x38 })) }
        if bar { fine(p, pos2(x, 666.0), Align2::CENTER_CENTER, &format!("{at:.0}"), 7.6, INK) }
        at += every;
    }
    let all: Vec<Event> = tape.events();
    for mine in [false, true] {
        for e in all.iter().filter(|e| (e.layer == layer) == mine) { event(p, r, tape, e, mine) }
    }
    let x = r.x(count);
    if (ROLL.min.x..=ROLL.max.x).contains(&x) {
        let c = if sh.screen.get(GOING) != 0.0 { AMBER } else { Color32::from_gray(0xc0) };
        for f in [ROLL, SECOND] { p.line(pos2(x, f.min.y), pos2(x, f.max.y), 1.2, c) }
    }
}

fn event(p: &Pen, r: &Roll, _: &Tape, e: &Event, mine: bool) {
    let Some(bar) = r.bar(e) else { return };
    let chosen = r.chosen.is_some_and(|c| c.1 == *e);
    let ink = LAYER_INKS[e.layer as usize].gamma_multiply(if mine || e.layer == LAYERS - 1 { 1.0 } else { 0.4 });
    p.fill(bar, 1.5, ink);
    if chosen { p.edge(bar.expand(1.2), 1.5, 1.4, Color32::WHITE) }
    if !mine || e.layer == LAYERS - 1 || bar.min.x <= ROLL.min.x && e.start < r.from { return }
    let y = SECOND.max.y - SECOND.height() * (e.second as f32 + 0.5) / STEPS as f32;
    p.line(pos2(bar.min.x + 1.0, SECOND.max.y), pos2(bar.min.x + 1.0, y), 2.0, ink);
    p.p.circle_filled(p.at(pos2(bar.min.x + 1.0, y)), if chosen { 3.6 } else { 2.6 } * p.s, ink);
}

/// The key a step stands for where half a volt is an octave: 24 is middle C.
fn note_name(step: u8) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", NAMES[step as usize % 12], step / 12 + 2)
}
