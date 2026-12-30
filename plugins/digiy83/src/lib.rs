//! Digi-Y83, a sixteen-voice FM synth plug-in based on the Yamaha DX7: parameters, the panel's layout, and its patch files.

mod figures;
mod sysex;
mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::unit::{Cents, Semis};
use synth_panel::{Color32, Control, DIGITAL_VOLUME, Files, Kind, Loaded, Membrane, Panel, Section, Sound, digital};
use synth_plugin::{Instrument, settings::*};
use voice::{Operator, Patch, Source, Fm};

const CURVES: &[&str] = &["-LIN", "-EXP", "+EXP", "+LIN"];
const WAVES: &[&str] = &["Tri", "Saw Dn", "Saw Up", "Square", "Sine", "S/Hold"];
const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// One of the original's numbers.
fn number<T: Value>(name: &str, default: i32, min: i32, max: i32) -> Setting<T> {
    IntParam::new(name, default, IntRange::Linear { min, max }).into()
}
fn to_99(name: &str, default: i32) -> Setting<u8> {
    number(name, default, 0, 99)
}
/// Shown as a key.
fn breakpoint(op: &str) -> Setting<u8> {
    let key = |v: i32| format!("{}{}", KEYS[(v + 9) as usize % 12], (v + 9) / 12 - 1);
    IntParam::new(format!("{op} Breakpt"), 39, IntRange::Linear { min: 0, max: 99 })
        .with_value_to_string(Arc::new(key))
        .with_string_to_value(Arc::new(move |s| (0..=99).find(|v| key(*v).eq_ignore_ascii_case(s.trim()))))
        .into()
}

synth_plugin::settings! {
    for { 1: "OP1" in "Operator 1", 2: "OP2" in "Operator 2", 3: "OP3" in "Operator 3", 4: "OP4" in "Operator 4", 5: "OP5" in "Operator 5", 6: "OP6" in "Operator 6" }
    /// What each operator has.
    struct Each(op, Op) {
        on: bool = button(&format!("{op} On"), true),
        r1: u8 = to_99(&format!("{op} Rate 1"), 99),
        r2: u8 = to_99(&format!("{op} Rate 2"), 99),
        r3: u8 = to_99(&format!("{op} Rate 3"), 99),
        r4: u8 = to_99(&format!("{op} Rate 4"), 99),
        l1: u8 = to_99(&format!("{op} Level 1"), 99),
        l2: u8 = to_99(&format!("{op} Level 2"), 99),
        l3: u8 = to_99(&format!("{op} Level 3"), 99),
        l4: u8 = to_99(&format!("{op} Level 4"), 0),
        level: u8 = to_99(&format!("{op} Output"), if op == "OP1" { 99 } else { 0 }),
        vel: u8 = number(&format!("{op} Velocity"), 0, 0, 7),
        ams: u8 = number(&format!("{op} Amp Sens"), 0, 0, 3),
        rs: u8 = number(&format!("{op} Rate Scale"), 0, 0, 7),
        mode: bool = either(&format!("{op} Mode"), false, &["Ratio", "Fixed"]),
        coarse: u8 = number(&format!("{op} Coarse"), 1, 0, 31),
        fine: u8 = to_99(&format!("{op} Fine"), 0),
        detune: i8 = number(&format!("{op} Detune"), 0, -7, 7),
        bp: u8 = breakpoint(op),
        ld: u8 = to_99(&format!("{op} L Depth"), 0),
        rd: u8 = to_99(&format!("{op} R Depth"), 0),
        lc: usize = pick(&format!("{op} L Curve"), 0, CURVES),
        rc: usize = pick(&format!("{op} R Curve"), 0, CURVES),
    }
    struct Controls {
        pr1: u8 = to_99("Pitch Rate 1", 99),
        pr2: u8 = to_99("Pitch Rate 2", 99),
        pr3: u8 = to_99("Pitch Rate 3", 99),
        pr4: u8 = to_99("Pitch Rate 4", 99),
        pl1: u8 = to_99("Pitch Level 1", 50),
        pl2: u8 = to_99("Pitch Level 2", 50),
        pl3: u8 = to_99("Pitch Level 3", 50),
        pl4: u8 = to_99("Pitch Level 4", 50),
        algorithm: u8 = number("Algorithm", 1, 1, 32),
        feedback: u8 = number("Feedback", 0, 0, 7),
        sync: bool = button("Osc Sync", true),
        lfo_speed: u8 = to_99("LFO Speed", 35),
        lfo_delay: u8 = to_99("LFO Delay", 0),
        lfo_pitch: u8 = to_99("LFO PMD", 0),
        lfo_amp: u8 = to_99("LFO AMD", 0),
        lfo_sync: bool = button("LFO Sync", true),
        lfo_wave: usize = pick("LFO Wave", 0, WAVES),
        pitch_sens: u8 = number("Pitch Sens", 3, 0, 7),
        transpose: Semis = semitones("Transpose", 0, -24, 24),
        mono: bool = either("Poly/Mono", false, &["Poly", "Mono"]),
        bend_range: u8 = number("Bend Range", 2, 0, 12),
        bend_step: u8 = number("Bend Step", 0, 0, 12),
        porta_mode: bool = either("Porta Mode", false, &["Retain", "Follow"]),
        glissando: bool = button("Glissando", false),
        porta_time: u8 = to_99("Porta Time", 0),
        wheel_range: u8 = to_99("Wheel Range", 50),
        wheel_pitch: bool = button("Wheel > Pitch", true),
        wheel_amp: bool = button("Wheel > Amp", false),
        wheel_bias: bool = button("Wheel > EG Bias", false),
        foot_range: u8 = to_99("Foot Range", 50),
        foot_pitch: bool = button("Foot > Pitch", false),
        foot_amp: bool = button("Foot > Amp", false),
        foot_bias: bool = button("Foot > EG Bias", false),
        breath_range: u8 = to_99("Breath Range", 50),
        breath_pitch: bool = button("Breath > Pitch", false),
        breath_amp: bool = button("Breath > Amp", false),
        breath_bias: bool = button("Breath > EG Bias", false),
        touch_range: u8 = to_99("Touch Range", 50),
        touch_pitch: bool = button("Touch > Pitch", true),
        touch_amp: bool = button("Touch > Amp", false),
        touch_bias: bool = button("Touch > EG Bias", false),
        tune: Cents = cents("Master Tune", 75.0),
        volume: f32 = amount("Volume", 0.8),
        clean: bool = either("Sound", false, &["Original", "Clean"]),
    }
    with { ops: [Each; 6] = operators }
}
fn operators(read: &mut dyn FnMut(usize) -> f32) -> [Each; 6] {
    std::array::from_fn(|n| Each::of(|i| read(Each::at(n, i))))
}
const fn op(n: usize, i: Op) -> usize { Each::at(n, i as usize) }

/// The parameters in the order of a voice's bytes, with what must be added to a byte.
fn layout() -> impl Iterator<Item = (usize, i32)> {
    use Op::*;
    const ORDER: [Op; 21] = [r1, r2, r3, r4, l1, l2, l3, l4, bp, ld, rd, lc, rc, rs, ams, vel, level, mode, coarse, fine, detune];
    let ops = (0..6).rev().flat_map(|n| ORDER.map(|i| (op(n, i), if matches!(i, detune) { -7 } else { 0 })));
    // the first 19 that aren't an operator's are in the file's order
    ops.chain((0..19).map(|i| Ix::pr1 as usize + i).map(|i| (i, match i { _ if i == Ix::algorithm as usize => 1, _ if i == Ix::transpose as usize => -24, _ => 0 })))
}

fn sound(v: sysex::Voice) -> Sound {
    let mut values: Vec<_> = layout().zip(v.values).map(|((i, add), b)| (IDS[i].to_string(), (b as i32 + add) as f32)).collect();
    // a file doesn't say, and a voice with an operator left off would not sound like itself
    values.extend((0..6).map(|n| (IDS[op(n, Op::on)].to_string(), 1.0)));
    Sound { name: v.name, values }
}

fn voice_of(s: &Sound) -> sysex::Voice {
    let get = |i: usize| s.values.iter().find(|v| v.0 == IDS[i]).map(|v| v.1.round() as i32);
    let mut v = sysex::Voice::init();
    for (((i, add), b), top) in layout().zip(&mut v.values).zip(sysex::HIGHEST) {
        if let Some(x) = get(i) { *b = (x - add).clamp(0, top as i32) as u8 }
    }
    // the file has no place for a switch: an operator that is off is stored at no level
    for n in 0..6 {
        if get(op(n, Op::on)) == Some(0) { v.values[21 * (5 - n) + 16] = 0 }
    }
    v.name = s.name.clone();
    v
}

static FILES: Files = Files {
    extension: "syx",
    slots: sysex::BANK,
    read: |bytes| Ok(match sysex::read(bytes)? {
        sysex::File::Bank(b) => Loaded::Cartridge(b.into_iter().map(sound).collect()),
        sysex::File::Single(v) => Loaded::Sound(sound(*v)),
    }),
    write: |sounds| sysex::write(&sounds.iter().map(voice_of).collect::<Vec<_>>()),
};

static MEMBRANE: Membrane = Membrane {
    open: 838,
    edit: [
        "", "", "", "", "", "", "ALGORITHM", "FEEDBACK", "WAVE", "SPEED", "DELAY", "PMD", "AMD", "SYNC", "PITCH", "AMPLITUDE",
        "MODE/\nSYNC", "FREQUENCY\nCOARSE", "FREQUENCY\nFINE", "DETUNE", "RATE", "LEVEL", "BREAK\nPOINT", "CURVE", "DEPTH", "KEYBOARD\nRATE\nSCALING",
        "OUTPUT\nLEVEL", "VELOCITY\nSENS.", "RATE", "LEVEL", "KEY\nTRANSPOSE", "",
    ],
    edit_groups: &[
        (0, 5, "OPERATOR ON-OFF"), (8, 13, "LFO"), (14, 15, "MOD SENSITIVITY"),
        (16, 19, "OSCILLATOR"), (20, 21, "EG"), (22, 24, "KEYBOARD LEVEL SCALING"), (26, 27, "OPERATOR"), (28, 29, "PITCH EG"),
    ],
    function: [
        "MASTER\nTUNE", "POLY/\nMONO", "RANGE", "STEP", "MODE", "GLISSANDO", "TIME", "ORIGINAL/\nCLEAN", "", "VOICE\nINIT", "", "", "", "", "", "",
        "RANGE", "PITCH", "AMPLITUDE", "EG BIAS", "RANGE", "PITCH", "AMPLITUDE", "EG BIAS", "RANGE", "PITCH", "AMPLITUDE", "EG BIAS", "RANGE", "PITCH", "AMPLITUDE", "EG BIAS",
    ],
    function_groups: &[
        (2, 3, "PITCH BEND"), (4, 6, "PORTAMENTO"),
        (16, 19, "MODULATION WHEEL"), (20, 23, "FOOT CONTROL"), (24, 27, "BREATH CONTROL"), (28, 31, "AFTER TOUCH"),
    ],
    pick: edits,
    operators: 6,
    toggles: 6,
    init: 9,
    status: |value, n| {
        let on: String = (0..6).map(|n| if value(op(n, Op::on)) > 0.5 { '1' } else { '0' }).collect();
        format!("ALG{:>2} {on} OP{}", value(Ix::algorithm as usize), n + 1)
    },
    chart: figures::chart,
};

/// What each of the 32 buttons sets.
fn edits(button: usize, function: bool, n: usize) -> Vec<usize> {
    if function {
        return match button {
            0 => vec![Ix::tune as usize],
            1..=6 => vec![Ix::mono as usize + button - 1],
            7 => vec![Ix::clean as usize],
            16..=31 => vec![Ix::wheel_range as usize + button - 16],
            _ => vec![],
        };
    }
    let o = |i: &[Op]| i.iter().map(|i| op(n, *i)).collect::<Vec<_>>();
    let all = |i: &[Ix]| i.iter().map(|i| *i as usize).collect::<Vec<_>>();
    match button {
        0..=5 => vec![op(button, Op::on)],
        6 => all(&[Ix::algorithm]),
        7 => all(&[Ix::feedback]),
        8 => all(&[Ix::lfo_wave]),
        9 => all(&[Ix::lfo_speed]),
        10 => all(&[Ix::lfo_delay]),
        11 => all(&[Ix::lfo_pitch]),
        12 => all(&[Ix::lfo_amp]),
        13 => all(&[Ix::lfo_sync]),
        14 => all(&[Ix::pitch_sens]),
        15 => o(&[Op::ams]),
        16 => vec![op(n, Op::mode), Ix::sync as usize],
        17 => o(&[Op::coarse]),
        18 => o(&[Op::fine]),
        19 => o(&[Op::detune]),
        20 => o(&[Op::r1, Op::r2, Op::r3, Op::r4]),
        21 => o(&[Op::l1, Op::l2, Op::l3, Op::l4]),
        22 => o(&[Op::bp]),
        23 => o(&[Op::lc, Op::rc]),
        24 => o(&[Op::ld, Op::rd]),
        25 => o(&[Op::rs]),
        26 => o(&[Op::level]),
        27 => o(&[Op::vel]),
        28 => all(&[Ix::pr1, Ix::pr2, Ix::pr3, Ix::pr4]),
        29 => all(&[Ix::pl1, Ix::pl2, Ix::pl3, Ix::pl4]),
        30 => all(&[Ix::transpose]),
        _ => vec![],
    }
}

struct DigiY83;

impl Instrument for DigiY83 {
    const NAME: &'static str = "Digi-Y83";
    const CLAP_ID: &'static str = "dev.dpvy.digi83";
    const DESCRIPTION: &'static str = "Six-operator FM synth, based on the Yamaha DX7";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FILES: Option<&'static Files> = Some(&FILES);
    const FADERS: &'static [usize] = &[
        op(0, Op::level), op(1, Op::level), op(2, Op::level), op(3, Op::level), op(4, Op::level), op(5, Op::level),
        Ix::feedback as usize, Ix::lfo_speed as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::algorithm as usize, Ix::lfo_pitch as usize, Ix::lfo_amp as usize, Ix::lfo_delay as usize, op(0, Op::r2), op(0, Op::r4), Ix::transpose as usize, Ix::porta_time as usize,
    ];
    type Params = SynthParams;
    type Engine = Fm;

    fn panel() -> Panel {
        let c = |index, label| Control { index, label, kind: Kind::Value };
        let (violet, brown, teal) = (Color32::from_rgb(0x8d, 0x86, 0xcc), Color32::from_rgb(0xb8, 0x74, 0x44), Color32::from_rgb(0x34, 0xb8, 0xaa));
        const TOP: f32 = 490.0;
        const STEP: f32 = 37.0;
        // a row of boxes from this left edge
        let row = |mut s: Section, x: f32, y: f32, boxes: &[(usize, &'static str)]| {
            for (k, (i, label)) in boxes.iter().enumerate() { s = s.place(x + (k as f32 + 0.5) * STEP, y, c(*i, label)) }
            s
        };
        let ops = (0..6).map(|n| {
            let (x, i) = (30.0 + 161.0 * n as f32, |i| op(n, i));
            let name = ["OPERATOR 1", "OPERATOR 2", "OPERATOR 3", "OPERATOR 4", "OPERATOR 5", "OPERATOR 6"][n];
            let mut s = Section::new(name, teal, vec![]).at(x, TOP, 157.0, 336.0)
                .place(x + 134.0, TOP + 17.0, c(i(Op::on), ""))
                .figure(x + 6.0, TOP + 36.0, 145.0, 66.0, figures::ENVELOPES[n]);
            let left = x + 4.5;
            for (y, boxes) in [
                (120.0, [(Op::r1, "Rate 1"), (Op::r2, "Rate 2"), (Op::r3, "Rate 3"), (Op::r4, "Rate 4")]),
                (151.0, [(Op::l1, "Level 1"), (Op::l2, "Level 2"), (Op::l3, "Level 3"), (Op::l4, "Level 4")]),
                (187.0, [(Op::level, "Output"), (Op::vel, "Velocity"), (Op::ams, "Amp sens"), (Op::rs, "Rate scal")]),
                (218.0, [(Op::mode, "Mode"), (Op::coarse, "Coarse"), (Op::fine, "Fine"), (Op::detune, "Detune")]),
                (317.0, [(Op::lc, "L curve"), (Op::ld, "L depth"), (Op::rd, "R depth"), (Op::rc, "R curve")]),
            ] { s = row(s, left, TOP + y, &boxes.map(|(o, t)| (i(o), t))) }
            s.figure(x + 6.0, TOP + 240.0, 107.0, 58.0, figures::SCALINGS[n]).place(left + 3.5 * STEP, TOP + 270.0, c(i(Op::bp), "Break pt"))
        });
        let x = 996.0;
        let at = |title, colour, x: f32, y: f32, w: f32, h: f32| Section::new(title, colour, vec![]).at(x, y, w, h);
        let y = TOP + 158.0;
        let common = [
            row(at("ALGORITHM", violet, x, TOP, 167.0, 154.0).figure(x + 8.0, TOP + 16.0, 151.0, 102.0, figures::algorithm), x + 9.5, TOP + 136.0, &[
                (Ix::algorithm as usize, "Number"), (Ix::feedback as usize, "Feedback"), (Ix::sync as usize, "Osc sync"), (Ix::transpose as usize, "Transpose"),
            ]),
            row(row(at("PITCH EG", violet, x + 171.0, TOP, 167.0, 154.0).figure(x + 179.0, TOP + 18.0, 151.0, 66.0, figures::pitch_envelope), x + 180.5, TOP + 104.0, &[
                (Ix::pr1 as usize, "Rate 1"), (Ix::pr2 as usize, "Rate 2"), (Ix::pr3 as usize, "Rate 3"), (Ix::pr4 as usize, "Rate 4"),
            ]), x + 180.5, TOP + 136.0, &[
                (Ix::pl1 as usize, "Level 1"), (Ix::pl2 as usize, "Level 2"), (Ix::pl3 as usize, "Level 3"), (Ix::pl4 as usize, "Level 4"),
            ]),
            row(at("LFO", violet, x, y, 338.0, 38.0), x + 72.0, y + 19.0, &[
                (Ix::lfo_wave as usize, "Wave"), (Ix::lfo_speed as usize, "Speed"), (Ix::lfo_delay as usize, "Delay"), (Ix::lfo_pitch as usize, "Pitch dep"),
                (Ix::lfo_amp as usize, "Amp dep"), (Ix::lfo_sync as usize, "Key sync"), (Ix::pitch_sens as usize, "P. sens"),
            ]),
            row(at("FUNCTION", brown, x, y + 42.0, 338.0, 38.0), x + 72.0, y + 61.0, &[
                (Ix::mono as usize, "Poly/mono"), (Ix::bend_range as usize, "Bend rng"), (Ix::bend_step as usize, "Bend step"), (Ix::porta_mode as usize, "Porta"),
                (Ix::glissando as usize, "Gliss"), (Ix::porta_time as usize, "Time"), (Ix::tune as usize, "Tune"),
            ]),
            row(row(row(row(at("CONTROL", brown, x, y + 84.0, 338.0, 94.0)
                .place(x + 72.0 + 6.5 * STEP, y + 102.0, c(Ix::clean as usize, "Sound")), x + 6.0, y + 130.0, &[
                (Ix::wheel_range as usize, "Wheel"), (Ix::wheel_pitch as usize, "> Pitch"), (Ix::wheel_amp as usize, "> Amp"), (Ix::wheel_bias as usize, "> EG bias"),
            ]), x + 168.0, y + 130.0, &[
                (Ix::foot_range as usize, "Foot"), (Ix::foot_pitch as usize, "> Pitch"), (Ix::foot_amp as usize, "> Amp"), (Ix::foot_bias as usize, "> EG bias"),
            ]), x + 6.0, y + 163.0, &[
                (Ix::breath_range as usize, "Breath"), (Ix::breath_pitch as usize, "> Pitch"), (Ix::breath_amp as usize, "> Amp"), (Ix::breath_bias as usize, "> EG bias"),
            ]), x + 168.0, y + 163.0, &[
                (Ix::touch_range as usize, "Touch"), (Ix::touch_pitch as usize, "> Pitch"), (Ix::touch_amp as usize, "> Amp"), (Ix::touch_bias as usize, "> EG bias"),
            ]),
        ];
        let volume = Section::new("", teal, vec![]).at(0.0, 0.0, 1.0, 1.0)
            .place(DIGITAL_VOLUME.0, DIGITAL_VOLUME.1, Control { index: Ix::volume as usize, label: "Volume", kind: Kind::Fader });
        Panel {
            name: "Digi-Y83",
            tagline: "Six-operator FM synthesizer",
            size: (1360, 480),
            style: digital(&MEMBRANE),
            rows: vec![std::iter::once(volume).chain(ops).chain(common).collect()],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let operator = |o: Each| Operator {
            on: o.on,
            rates: [o.r1, o.r2, o.r3, o.r4],
            levels: [o.l1, o.l2, o.l3, o.l4],
            breakpoint: o.bp,
            depths: [o.ld, o.rd],
            curves: [o.lc as u8, o.rc as u8],
            rate_scaling: o.rs,
            amp_sens: o.ams,
            vel_sens: o.vel,
            level: o.level,
            fixed: o.mode,
            coarse: o.coarse,
            fine: o.fine,
            detune: o.detune,
        };
        Patch {
            ops: c.ops.map(operator),
            sources: [
                Source { range: c.wheel_range, pitch: c.wheel_pitch, amp: c.wheel_amp, bias: c.wheel_bias },
                Source { range: c.foot_range, pitch: c.foot_pitch, amp: c.foot_amp, bias: c.foot_bias },
                Source { range: c.breath_range, pitch: c.breath_pitch, amp: c.breath_amp, bias: c.breath_bias },
                Source { range: c.touch_range, pitch: c.touch_pitch, amp: c.touch_amp, bias: c.touch_bias },
            ],
            tune: c.tune,
            volume: c.volume,
            pitch_rates: [c.pr1, c.pr2, c.pr3, c.pr4],
            pitch_levels: [c.pl1, c.pl2, c.pl3, c.pl4],
            algorithm: c.algorithm.saturating_sub(1),
            feedback: c.feedback,
            sync: c.sync,
            lfo_speed: c.lfo_speed,
            lfo_delay: c.lfo_delay,
            lfo_pitch: c.lfo_pitch,
            lfo_amp: c.lfo_amp,
            lfo_sync: c.lfo_sync,
            lfo_wave: c.lfo_wave as u8,
            pitch_sens: c.pitch_sens,
            transpose: c.transpose.0 as i8,
            mono: c.mono,
            bend_range: c.bend_range,
            bend_step: c.bend_step,
            porta_full: c.porta_mode,
            glissando: c.glissando,
            porta_time: c.porta_time,
            clean: c.clean,
        }
    }
}

synth_plugin::export!(DigiY83);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DigiY83>::check_panel_and_presets();
    }

    #[test]
    fn a_voice_file_reaches_the_right_parameters() {
        let mut v = sysex::Voice::init();
        let at = |n: usize, i: usize| 21 * (6 - n) + i;
        (v.values[at(6, 0)], v.values[at(1, 16)], v.values[at(3, 20)], v.values[at(2, 18)]) = (11, 77, 14, 5);
        (v.values[134], v.values[144], v.values[142], v.values[143]) = (31, 0, 5, 6);
        v.name = "A".into();
        let s = sound(v.clone());
        for (id, want) in [("r1_6", 11.0), ("level_1", 77.0), ("detune_3", 7.0), ("detune_1", 0.0), ("coarse_2", 5.0), ("algorithm", 32.0), ("transpose", -24.0), ("lfo_wave", 5.0), ("pitch_sens", 6.0), ("on_4", 1.0), ("bp_1", 39.0)] {
            assert_eq!(s.values.iter().find(|x| x.0 == id).map(|x| x.1), Some(want), "{id}");
        }
        assert_eq!(voice_of(&s), v, "and comes back");
        assert_eq!(s.values.len(), 145 + 6);
        let mut s = s;
        s.values.iter_mut().find(|x| x.0 == "on_1").unwrap().1 = 0.0;
        assert_eq!(voice_of(&s).values[at(1, 16)], 0);
        // the voice a synth starts with is the parameters' defaults
        let params = SynthParams::default();
        let own = params.param_map();
        for (id, x) in sound(sysex::Voice::init()).values {
            let p = own.iter().find(|p| p.0 == id).unwrap().1;
            assert_eq!(unsafe { p.unmodulated_plain_value() }, x, "{id}");
        }
    }

    #[test]
    fn every_printed_button_does_something_and_no_other() {
        for n in 0..32 {
            let grouped = |g: &[(usize, usize, &str)]| g.iter().any(|g| (g.0..=g.1).contains(&n));
            assert_eq!(!edits(n, false, 0).is_empty(), !MEMBRANE.edit[n].is_empty() || grouped(MEMBRANE.edit_groups), "edit {}", n + 1);
            assert_eq!(!edits(n, true, 0).is_empty() || n == MEMBRANE.init, !MEMBRANE.function[n].is_empty(), "function {}", n + 1);
            for f in [false, true] { assert!(edits(n, f, 5).iter().all(|i| *i < IDS.len())) }
        }
    }
}
