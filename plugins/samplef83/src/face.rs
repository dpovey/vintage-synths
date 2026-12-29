//! What is where on the screen's pages, and beside the keys.

use crate::settings::{Global, Of, SETS, all, of};
use synth_panel::monitor::{COMPOSE, CONTROL, SOUNDS};
use synth_panel::*;

static MONITOR: Monitor = Monitor {
    sound: all(Global::sound) as u16, pattern: all(Global::pattern) as u16, plays: all(Global::plays) as u16,
    looped: |n| [Of::looped, Of::loop_start, Of::loop_length, Of::start].map(|i| of(n, i)),
};
const NUMBERS: &[(&str, u8)] = &[("1", 0), ("2", 1), ("3", 2), ("4", 3), ("5", 4), ("6", 5), ("7", 6), ("8", 7)];

pub fn panel() -> Panel {
    let green = Color32::GREEN;
    let section = || Section::new("", green, vec![]).at(0.0, 0.0, 0.0, 0.0);
    let control = |index, label, kind| Control { index, label, kind };
    let own = section()
        .place(236.0, 69.0, control(all(Global::sound), "", Kind::Choice(NUMBERS)))
        .place(924.0, 69.0, control(all(Global::run), "", Kind::Choice(&[("STOP", 0), ("PLAY", 1)])))
        .place(230.0, 631.0, control(all(Global::filter), "ALL FILTERS", Kind::Across))
        .place(390.0, 631.0, control(all(Global::volume), "VOLUME", Kind::Across));

    // the table of the eight sounds
    let mut table = section().page(SOUNDS);
    let columns = [(Of::level, "LEVEL"), (Of::low, "FROM"), (Of::high, "TO"), (Of::tune, "TUNE"), (Of::fine, "FINE"), (Of::pan, "PAN")];
    for (k, (i, name)) in columns.into_iter().enumerate() {
        let x = 288.0 + 68.0 * k as f32;
        table = table.print(x - 20.0, 104.0, name);
        for n in 0..SETS { table = table.place(x, 130.5 + 28.0 * n as f32, control(of(n, i), "", Kind::Stepper)) }
    }
    let shared = [
        [(Global::keys, "KEYBOARD"), (Global::glide, "GLIDE"), (Global::follow, "FILTER BY")],
        [(Global::bend, "BEND"), (Global::glissando, "MODE"), (Global::tune, "MASTER TUNE")],
    ];
    table = table.print(76.0, 104.0, "SOUND").print(76.0, 372.0, "ALL SOUNDS");
    for (k, column) in shared.into_iter().enumerate() {
        for (row, (i, label)) in column.into_iter().enumerate() { table = table.place(182.0 + 262.0 * k as f32, 398.0 + 28.0 * row as f32, control(all(i), label, Kind::Value)) }
    }
    table = table.place(182.0, 482.0, control(all(Global::speed), "GLIDE SPEED", Kind::Value)).place(444.0, 482.0, control(all(Global::constant), "CONSTANT TIME", Kind::Value));

    let mut composer = section().page(COMPOSE);
    for (x, i, label) in [(182.0, Global::pattern, "PATTERN"), (422.0, Global::plays, "PLAYS"), (662.0, Global::with_host, "WITH THE HOST")] {
        composer = composer.place(x, 508.0, control(all(i), label, Kind::Value));
    }

    let pages = (0..SETS).map(|n| {
        let mut s = section().page(CONTROL).when(all(Global::sound), &[n as u8]);
        let columns = [
            ("SOUND", [(Of::filter, "FILTER"), (Of::attack, "ATTACK"), (Of::damping, "DAMPING"), (Of::sustain, "SUSTAIN"), (Of::slur, "SLUR")].as_slice()),
            ("LOOP", &[(Of::looped, "LOOP"), (Of::loop_start, "FIRST SEGMENT"), (Of::loop_length, "LENGTH"), (Of::start, "NOTE STARTS AT")]),
            ("TIME AND VIBRATO", &[(Of::timed, "PLAYED"), (Of::time, "TIME"), (Of::vib_depth, "VIB DEPTH"), (Of::vib_speed, "VIB SPEED")]),
            ("TOUCH", &[(Of::touch_level, "TO LEVEL %"), (Of::touch_filter, "TO FILTER"), (Of::touch_attack, "TO ATTACK")]),
        ];
        for (k, (title, column)) in columns.into_iter().enumerate() {
            let x = 218.0 + 238.0 * k as f32;
            s = s.print(x - 102.0, 312.0, title);
            for (row, (i, label)) in column.iter().enumerate() { s = s.place(x, 340.0 + 32.0 * row as f32, control(of(n, *i), label, Kind::Value)) }
        }
        s
    });
    Panel {
        name: "SAMPLE-F83",
        tagline: "Eight voices, eight bits, 16 kilobytes each",
        size: (1280, 760),
        style: monitor(&MONITOR),
        rows: vec![vec![own, table, composer].into_iter().chain(pages).collect()],
    }
}
