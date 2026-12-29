//! Where everything is on the console: the original's arrangement, from its patch sheet, closed up to fit a laptop's screen. Knobs have its
//! colours: blue for frequency, red for time, yellow for response and range, green for shape, pan and mix, grey for level.

use crate::places::{self, MODULES, PLACES};
use crate::settings::*;
use synth_panel::{Color32, Control, Kind, Panel, Section, Studio, studio};

const BLUE: Color32 = Color32::from_rgb(0x2a, 0x5c, 0xb8);
const RED: Color32 = Color32::from_rgb(0xc4, 0x2a, 0x26);
const YELLOW: Color32 = Color32::from_rgb(0xdc, 0xb4, 0x24);
const GREEN: Color32 = Color32::from_rgb(0x2a, 0x8c, 0x4a);
const GREY: Color32 = Color32::from_rgb(0xb4, 0xb6, 0xb8);

static STUDIO: Studio = Studio { modules: MODULES, places: PLACES, sequencer: places::SEQUENCER as u8, levels: at(METERS, 0, 0) as u16, layer: LAYER as u16, run: RUN as u16 };

/// A setting of a module on the console: its number, what is printed under it, what it is, its colour and its middle.
type Spot = (usize, &'static str, Kind, Color32, f32, f32);

/// A module's plate: a title, and its settings. A section has one colour, so it takes several.
fn plate(all: &mut Vec<Section>, title: &'static str, module: usize, [x, y, w, h]: [f32; 4], spots: &[Spot]) {
    all.push(Section::new(title, GREY, Vec::new()).at(x, y, w, h).module(module as u8));
    for (index, label, kind, colour, x, y) in spots {
        all.push(Section::new("", *colour, Vec::new()).at(*x, *y, 0.0, 0.0).module(module as u8).place(*x, *y, Control { index: *index, label, kind: *kind }));
    }
}
/// Middles of `n` places side by side.
fn along(x: f32, w: f32, n: usize) -> impl Fn(usize) -> f32 {
    move |i| x + w * (i as f32 + 0.5) / n as f32
}

pub fn panel() -> Panel {
    use Kind::{Fader, Knob, Pad, Rotary, Slide, Stick};
    const NUMBERED: [[&str; 12]; 5] = [
        ["OSCILLATOR 1", "OSCILLATOR 2", "OSCILLATOR 3", "OSCILLATOR 4", "OSCILLATOR 5", "OSCILLATOR 6", "OSCILLATOR 7", "OSCILLATOR 8", "OSCILLATOR 9", "OSCILLATOR 10", "OSCILLATOR 11", "OSCILLATOR 12"],
        ["FILTER 1", "FILTER 2", "FILTER 3", "FILTER 4", "FILTER 5", "FILTER 6", "FILTER 7", "FILTER 8", "", "", "", ""],
        ["ENVELOPE SHAPER 1", "ENVELOPE SHAPER 2", "ENVELOPE SHAPER 3", "", "", "", "", "", "", "", "", ""],
        ["CHANNEL 1", "CHANNEL 2", "CHANNEL 3", "CHANNEL 4", "CHANNEL 5", "CHANNEL 6", "CHANNEL 7", "CHANNEL 8", "", "", "", ""],
        ["RING MOD. 1", "RING MOD. 2", "RING MOD. 3", "REVERB. 1", "REVERB. 2", "", "", "", "", "", "", ""],
    ];
    let mut all = Vec::new();

    // the first bay: filters, envelope shapers, ring modulators and reverberation
    let (left, wide) = (12.0, 340.0);
    for i in 0..8 {
        let (x, w) = (left + wide / 8.0 * i as f32, wide / 8.0);
        let (set, n) = if i < 4 { (LOW, i) } else { (HIGH, i - 4) };
        let m = x + w / 2.0;
        plate(&mut all, NUMBERED[1][i], places::FILTER + i, [x, 40.0, w, 126.0], &[
            (at(set, n, 0), "frequency", Knob, BLUE, m, 66.0), (at(set, n, 1), "response", Knob, YELLOW, m, 104.0), (at(set, n, 2), "level", Knob, GREY, m, 142.0),
        ]);
    }
    for i in 0..3 {
        let y = 170.0 + 62.0 * i as f32;
        let x = along(left, wide, 9);
        let e = |k| at(ENV, i, k);
        plate(&mut all, NUMBERED[2][i], places::ENVELOPE + i, [left, y, wide, 58.0], &[
            (e(0), "mode", Rotary(MODES), YELLOW, x(0) + 4.0, y + 28.0), (e(8), "start", Pad(RED), RED, x(1), y + 28.0), (e(1), "delay", Knob, RED, x(2), y + 28.0),
            (e(2), "attack", Knob, RED, x(3), y + 28.0), (e(3), "on", Knob, RED, x(4), y + 28.0), (e(4), "decay", Knob, RED, x(5), y + 28.0),
            (e(5), "trapezoid I", Knob, GREY, x(6), y + 28.0), (e(6), "trapezoid II", Knob, GREY, x(7), y + 28.0), (e(7), "signal", Knob, GREY, x(8), y + 28.0),
        ]);
    }
    const FOOT: f32 = 358.0;
    let step = wide / 7.0;
    for i in 0..3 {
        let x = left + step * i as f32;
        plate(&mut all, NUMBERED[4][i], places::RING + i, [x, FOOT, step, 62.0], &[(at(RING, i, 0), "level", Knob, GREY, x + step / 2.0, FOOT + 29.0)]);
    }
    for i in 0..2 {
        let x = left + step * (3 + 2 * i) as f32;
        plate(&mut all, NUMBERED[4][3 + i], places::REVERB + i, [x, FOOT, 2.0 * step, 62.0], &[
            (at(REVERB, i, 0), "mix", Knob, GREEN, x + step / 2.0, FOOT + 29.0), (at(REVERB, i, 1), "level", Knob, GREY, x + 1.5 * step, FOOT + 29.0),
        ]);
    }

    // the second: the oscilloscope, which the look draws, the filter bank, and what the original has not
    let (left, wide) = (360.0, 260.0);
    plate(&mut all, "", places::SCOPE, [left, 40.0, wide, 228.0], &[]);
    let x = along(left, wide, 8);
    let names = ["62.5", "125", "250", "500", "1 k", "2 k", "4 k", "8 k"];
    let bank: Vec<Spot> = (0..8).map(|i| (at(BANK, 0, i), names[i], Knob, BLUE, x(i), 303.0)).collect();
    plate(&mut all, "OCTAVE FILTER BANK", places::BANK, [left, 274.0, wide, 62.0], &bank);
    let x = along(left, wide, 3);
    plate(&mut all, "KEYBOARDS AND METERS", places::KEYS, [left, 342.0, wide, 78.0], &[
        (at(KEYS, 0, 0), "keys", Rotary(&["both alike", "split", "high and low"]), YELLOW, x(0), 378.0), (at(KEYS, 0, 1), "split at", Knob, YELLOW, x(1), 378.0),
        (at(METERS, 0, 0), "", Slide(&[("voltages", 0), ("levels", 1)]), GREY, x(2), 380.0),
    ]);

    // the third: oscillators, noise and random voltages
    let left = 628.0;
    for i in 0..12 {
        let (row, right) = (i % 6, i >= 6);
        let (x0, w) = if right { (left + 152.0, 184.0) } else { (left, 146.0) };
        let y = 40.0 + 53.0 * row as f32;
        let (x, k) = (along(x0, w, if right { 5 } else { 4 }), y + 25.0);
        let plate = |all: &mut _, spots: &[Spot]| plate(all, NUMBERED[0][i], places::OSC + i, [x0, y, w, 50.0], spots);
        if right {
            let (set, n) = if i < 9 { (OSC7, i - 6) } else { (OSC10, i - 9) };
            plate(&mut all, &[
                (at(set, n, 0), "frequency", Knob, BLUE, x(0), k), (at(set, n, 1), "shape ~square", Knob, GREEN, x(1), k), (at(set, n, 3), "level ~square", Knob, GREY, x(2), k),
                (at(set, n, 2), "shape ~tri", Knob, GREEN, x(3), k), (at(set, n, 4), "level ~tri", Knob, GREY, x(4), k),
            ]);
        } else {
            plate(&mut all, &[
                (at(OSC, i, 0), "frequency", Knob, BLUE, x(0), k), (at(OSC, i, 1), "shape", Knob, GREEN, x(1), k), (at(OSC, i, 2), "level ~sine", Knob, GREY, x(2), k),
                (at(OSC, i, 3), "level ~saw", Knob, GREY, x(3), k),
            ]);
        }
    }
    let x = along(left, 336.0, 9);
    let k = FOOT + 29.0;
    for i in 0..2 {
        plate(&mut all, ["NOISE 1", "NOISE 2"][i], places::NOISE + i, [x(2 * i) - 18.6, FOOT, 74.6, 62.0], &[
            (at(NOISE, i, 0), "colour", Knob, BLUE, x(2 * i), k), (at(NOISE, i, 1), "level", Knob, GREY, x(2 * i + 1), k),
        ]);
    }
    plate(&mut all, "RANDOM VOLTAGES", places::RANDOM, [x(4) - 18.6, FOOT, 186.6, 62.0], &[
        (at(RANDOM, 0, 0), "mean", Knob, RED, x(4), k), (at(RANDOM, 0, 1), "variance", Knob, RED, x(5), k), (at(RANDOM, 0, 2), "voltage 1", Knob, GREY, x(6), k),
        (at(RANDOM, 0, 3), "voltage 2", Knob, GREY, x(7), k), (at(RANDOM, 0, 4), "key", Knob, GREY, x(8), k),
    ]);

    // the fourth: meters and the sequencer's display, which the look draws; followers, slew limiters, and what the keyboards and the sequencer give
    let (left, wide) = (972.0, 376.0);
    let y = 156.0;
    let k = y + 45.0;
    plate(&mut all, "PITCH TO VOLTAGE", places::PITCH, [left, y, 2.0 * wide / 9.0, 96.0], &[(at(PITCH, 0, 0), "range", Knob, YELLOW, left + wide / 9.0, k)]);
    for i in 0..2 {
        plate(&mut all, ["FOLLOWER 1", "FOLLOWER 2"][i], places::FOLLOWER + i, [left + wide / 9.0 * (2.0 + 1.5 * i as f32), y, 1.5 * wide / 9.0, 96.0], &[
            (at(FOLLOW, i, 0), "range", Knob, YELLOW, left + wide / 9.0 * (2.75 + 1.5 * i as f32), k),
        ]);
    }
    for i in 0..3 {
        plate(&mut all, ["SLEW 1", "SLEW 2", "SLEW 3"][i], places::SLEW + i, [left + wide / 9.0 * (5.0 + 4.0 / 3.0 * i as f32), y, 4.0 / 3.0 * wide / 9.0, 96.0], &[
            (at(SLEW, i, 0), "time", Knob, RED, left + wide / 9.0 * (5.0 + 4.0 / 3.0 * (i as f32 + 0.5)), k),
        ]);
    }
    let y = 257.0;
    let k = y + 45.0;
    for (i, (set, name)) in [(UPPER, "UPPER KEYBOARD"), (LOWER, "LOWER KEYBOARD")].into_iter().enumerate() {
        let half = wide / 2.0;
        let x = along(left + half * i as f32, half, 4);
        plate(&mut all, name, places::KEYS + i, [left + half * i as f32, y, half, 96.0], &[
            (at(set, 0, 0), "pitch", Knob, BLUE, x(0), k), (at(set, 0, 1), "velocity", Knob, YELLOW, x(1), k), (at(set, 0, 2), "key", Knob, GREY, x(2), k),
            (at(set, 0, 3), "", Slide(&[("release", 0), ("or new key", 1)]), GREY, x(3), k + 2.0),
        ]);
    }
    let x = along(left, wide, 10);
    let ranges: Vec<Spot> = ["A", "B", "key 1", "C", "D", "key 2", "E", "F", "key 3", "key 4"].into_iter().enumerate()
        .map(|(i, name)| (at(SEQ, 0, i), name, Knob, match i { 9 => GREY, _ => [BLUE, YELLOW, GREY][i % 3] }, x(i), FOOT + 29.0)).collect();
    plate(&mut all, "SEQUENCER OUTPUT RANGES", places::SEQUENCER, [left, FOOT, wide, 62.0], &ranges);

    // the desk: the matrices, drawn small by the look; two joysticks with the sequencer's controls between them; the mixer
    let (left, wide) = (564.0, 784.0);
    for (i, (set, x)) in [(LEFT, left), (RIGHT, left + wide - 150.0)].into_iter().enumerate() {
        plate(&mut all, ["LEFT JOYSTICK", "RIGHT JOYSTICK"][i], places::STICK + i, [x, 428.0, 150.0, 122.0], &[
            (at(set, 0, 0), "", Stick(at(set, 0, 1)), GREY, x + 52.0, 494.0), (at(set, 0, 2), "sideways", Knob, YELLOW, x + 122.0, 462.0),
            (at(set, 0, 3), "up", Knob, YELLOW, x + 122.0, 512.0),
        ]);
    }
    let (x0, w) = (left + 156.0, wide - 312.0);
    let (x, low) = (along(x0, w, 6), along(x0, w, 5));
    plate(&mut all, "SEQUENCER CONTROL", places::SEQUENCER, [x0, 428.0, w, 122.0], &[
        (RUN, "", Kind::Choice(&[("reverse", 2), ("forward", 1)]), GREY, x(0) + 28.0, 463.0), (RECORD, "record", Kind::Button, RED, x(2), 463.0),
        (LAYER, "layer", Rotary(&["layer 1", "layer 2", "layer 3", "key 4"]), YELLOW, x(3), 462.0), (REWRITE, "", Slide(&[("notes", 0), ("B D F only", 1)]), GREY, x(4), 464.0),
        (HALT, "stops at", Rotary(&["no stops", "each note", "note's end"]), YELLOW, x(5), 462.0),
        (CLOCK, "", Slide(&[("own clock", 0), ("song", 1)]), GREY, low(0), 517.0),
        (DIVISION, "counts a beat", Rotary(&["1 a beat", "2 a beat", "4 a beat", "8 a beat", "16 a beat", "24 a beat", "48 a beat", "96 a beat"]), RED, low(1), 516.0),
        (RATE, "clock rate", Knob, RED, low(2), 516.0), (ERASE, "erase note", Pad(RED), RED, low(3), 516.0), (RESET, "reset", Pad(GREY), GREY, low(4), 516.0),
    ]);
    for i in 0..8 {
        let w = wide / 8.0;
        let x = left + w * i as f32;
        plate(&mut all, NUMBERED[3][i], places::OUT + i, [x, 554.0, w, 122.0], &[
            (at(OUT, i, 0), "filter", Knob, BLUE, x + 24.0, 580.0), (at(OUT, i, 1), "pan", Knob, GREY, x + 24.0, 614.0),
            (at(OUT, i, 2), "off/on", Kind::Button, RED, x + 24.0, 647.0), (at(OUT, i, 3), "level", Fader, GREY, x + 66.0, 617.0),
        ]);
    }
    let all = all.into_iter().map(|s| s.page(studio::CONSOLE)).collect();
    Panel { name: "Desk-E71", tagline: "ELECTRONIC MUSIC STUDIO", size: (1360, 764), style: synth_panel::studio(&STUDIO), rows: vec![all] }
}
