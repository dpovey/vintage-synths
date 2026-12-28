//! Digi-83, a sixteen-voice FM synth plug-in based on the Yamaha DX7: parameters, the panel's layout, and its patch files.

mod figures;
mod sysex;
mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_panel::{Color32, Control, DIGITAL_VOLUME, Files, Kind, Loaded, Membrane, Panel, Section, Sound, digital};
use synth_plugin::{Instrument, controls::*};
use voice::{Operator, Patch, Source, Fm};

/// Parameters of one operator, and of all six.
const OP: usize = 22;
const OPS: usize = 6 * OP;

macro_rules! ids {
    ($($n:literal)*; $($id:ident),* $(,)?) => {
        /// An operator's parameters, from `n * OP` on.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy)]
        enum Op { on, r1, r2, r3, r4, l1, l2, l3, l4, level, vel, ams, rs, mode, coarse, fine, detune, bp, ld, rd, lc, rc }
        /// The others, from `OPS` on.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),* }
        const IDS: &[&str] = &[
            $(concat!("on_", $n), concat!("r1_", $n), concat!("r2_", $n), concat!("r3_", $n), concat!("r4_", $n),
              concat!("l1_", $n), concat!("l2_", $n), concat!("l3_", $n), concat!("l4_", $n), concat!("level_", $n), concat!("vel_", $n),
              concat!("ams_", $n), concat!("rs_", $n), concat!("mode_", $n), concat!("coarse_", $n), concat!("fine_", $n), concat!("detune_", $n),
              concat!("bp_", $n), concat!("ld_", $n), concat!("rd_", $n), concat!("lc_", $n), concat!("rc_", $n),)*
            $(stringify!($id)),*
        ];
    };
}
ids!(1 2 3 4 5 6;
    pr1, pr2, pr3, pr4, pl1, pl2, pl3, pl4, algorithm, feedback, sync,
    lfo_speed, lfo_delay, lfo_pitch, lfo_amp, lfo_sync, lfo_wave, pitch_sens, transpose,
    mono, bend_range, bend_step, porta_mode, glissando, porta_time,
    wheel_range, wheel_pitch, wheel_amp, wheel_bias,
    foot_range, foot_pitch, foot_amp, foot_bias,
    breath_range, breath_pitch, breath_amp, breath_bias,
    touch_range, touch_pitch, touch_amp, touch_bias,
    tune, volume, clean,
);
const fn op(n: usize, i: Op) -> usize { n * OP + i as usize }
const fn ix(i: Ix) -> usize { OPS + i as usize }

#[derive(Params)]
struct OperatorParams {
    #[id = "on"] on: IntParam,
    #[id = "r1"] r1: IntParam,
    #[id = "r2"] r2: IntParam,
    #[id = "r3"] r3: IntParam,
    #[id = "r4"] r4: IntParam,
    #[id = "l1"] l1: IntParam,
    #[id = "l2"] l2: IntParam,
    #[id = "l3"] l3: IntParam,
    #[id = "l4"] l4: IntParam,
    #[id = "level"] level: IntParam,
    #[id = "vel"] vel: IntParam,
    #[id = "ams"] ams: IntParam,
    #[id = "rs"] rs: IntParam,
    #[id = "mode"] mode: IntParam,
    #[id = "coarse"] coarse: IntParam,
    #[id = "fine"] fine: IntParam,
    #[id = "detune"] detune: IntParam,
    #[id = "bp"] bp: IntParam,
    #[id = "ld"] ld: IntParam,
    #[id = "rd"] rd: IntParam,
    #[id = "lc"] lc: IntParam,
    #[id = "rc"] rc: IntParam,
}

#[derive(Params)]
struct SynthParams {
    #[nested(array, group = "Operator")]
    ops: [OperatorParams; 6],
    #[id = "pr1"] pr1: IntParam,
    #[id = "pr2"] pr2: IntParam,
    #[id = "pr3"] pr3: IntParam,
    #[id = "pr4"] pr4: IntParam,
    #[id = "pl1"] pl1: IntParam,
    #[id = "pl2"] pl2: IntParam,
    #[id = "pl3"] pl3: IntParam,
    #[id = "pl4"] pl4: IntParam,
    #[id = "algorithm"] algorithm: IntParam,
    #[id = "feedback"] feedback: IntParam,
    #[id = "sync"] sync: IntParam,
    #[id = "lfo_speed"] lfo_speed: IntParam,
    #[id = "lfo_delay"] lfo_delay: IntParam,
    #[id = "lfo_pitch"] lfo_pitch: IntParam,
    #[id = "lfo_amp"] lfo_amp: IntParam,
    #[id = "lfo_sync"] lfo_sync: IntParam,
    #[id = "lfo_wave"] lfo_wave: IntParam,
    #[id = "pitch_sens"] pitch_sens: IntParam,
    #[id = "transpose"] transpose: IntParam,
    #[id = "mono"] mono: IntParam,
    #[id = "bend_range"] bend_range: IntParam,
    #[id = "bend_step"] bend_step: IntParam,
    #[id = "porta_mode"] porta_mode: IntParam,
    #[id = "glissando"] glissando: IntParam,
    #[id = "porta_time"] porta_time: IntParam,
    #[id = "wheel_range"] wheel_range: IntParam,
    #[id = "wheel_pitch"] wheel_pitch: IntParam,
    #[id = "wheel_amp"] wheel_amp: IntParam,
    #[id = "wheel_bias"] wheel_bias: IntParam,
    #[id = "foot_range"] foot_range: IntParam,
    #[id = "foot_pitch"] foot_pitch: IntParam,
    #[id = "foot_amp"] foot_amp: IntParam,
    #[id = "foot_bias"] foot_bias: IntParam,
    #[id = "breath_range"] breath_range: IntParam,
    #[id = "breath_pitch"] breath_pitch: IntParam,
    #[id = "breath_amp"] breath_amp: IntParam,
    #[id = "breath_bias"] breath_bias: IntParam,
    #[id = "touch_range"] touch_range: IntParam,
    #[id = "touch_pitch"] touch_pitch: IntParam,
    #[id = "touch_amp"] touch_amp: IntParam,
    #[id = "touch_bias"] touch_bias: IntParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "clean"] clean: IntParam,
}

const CURVES: &[&str] = &["-LIN", "-EXP", "+EXP", "+LIN"];
const RATIO_FIXED: &[&str] = &["Ratio", "Fixed"];
const WAVES: &[&str] = &["Tri", "Saw Dn", "Saw Up", "Square", "Sine", "S/Hold"];
const POLY_MONO: &[&str] = &["Poly", "Mono"];
/// Poly / mono.
const PORTA_MODES: &[&str] = &["Retain", "Follow"];
const SOUNDS: &[&str] = &["Original", "Clean"];
const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

fn number(name: impl Into<String>, default: i32, min: i32, max: i32) -> IntParam {
    IntParam::new(name, default, IntRange::Linear { min, max })
}

fn operator(n: usize) -> OperatorParams {
    let name = |s: &str| format!("OP{} {s}", n + 1);
    let to_99 = |s: &str, default| number(name(s), default, 0, 99);
    let key = |v: i32| format!("{}{}", KEYS[(v + 9) as usize % 12], (v + 9) / 12 - 1);
    OperatorParams {
        on: button(&name("On"), true),
        r1: to_99("Rate 1", 99),
        r2: to_99("Rate 2", 99),
        r3: to_99("Rate 3", 99),
        r4: to_99("Rate 4", 99),
        l1: to_99("Level 1", 99),
        l2: to_99("Level 2", 99),
        l3: to_99("Level 3", 99),
        l4: to_99("Level 4", 0),
        level: to_99("Output", if n == 0 { 99 } else { 0 }),
        vel: number(name("Velocity"), 0, 0, 7),
        ams: number(name("Amp Sens"), 0, 0, 3),
        rs: number(name("Rate Scale"), 0, 0, 7),
        mode: choice(&name("Mode"), 0, RATIO_FIXED),
        coarse: number(name("Coarse"), 1, 0, 31),
        fine: to_99("Fine", 0),
        detune: number(name("Detune"), 0, -7, 7),
        bp: to_99("Breakpt", 39)
            .with_value_to_string(Arc::new(key))
            .with_string_to_value(Arc::new(move |s| (0..=99).find(|v| key(*v).eq_ignore_ascii_case(s.trim())))),
        ld: to_99("L Depth", 0),
        rd: to_99("R Depth", 0),
        lc: choice(&name("L Curve"), 0, CURVES),
        rc: choice(&name("R Curve"), 0, CURVES),
    }
}

impl Default for SynthParams {
    fn default() -> Self {
        let to_99 = |s: &str, default| number(s, default, 0, 99);
        Self {
            ops: std::array::from_fn(operator),
            pr1: to_99("Pitch Rate 1", 99),
            pr2: to_99("Pitch Rate 2", 99),
            pr3: to_99("Pitch Rate 3", 99),
            pr4: to_99("Pitch Rate 4", 99),
            pl1: to_99("Pitch Level 1", 50),
            pl2: to_99("Pitch Level 2", 50),
            pl3: to_99("Pitch Level 3", 50),
            pl4: to_99("Pitch Level 4", 50),
            algorithm: number("Algorithm", 1, 1, 32),
            feedback: number("Feedback", 0, 0, 7),
            sync: button("Osc Sync", true),
            lfo_speed: to_99("LFO Speed", 35),
            lfo_delay: to_99("LFO Delay", 0),
            lfo_pitch: to_99("LFO PMD", 0),
            lfo_amp: to_99("LFO AMD", 0),
            lfo_sync: button("LFO Sync", true),
            lfo_wave: choice("LFO Wave", 0, WAVES),
            pitch_sens: number("Pitch Sens", 3, 0, 7),
            transpose: semitones("Transpose", 0, -24, 24),
            mono: choice("Poly/Mono", 0, POLY_MONO),
            bend_range: number("Bend Range", 2, 0, 12),
            bend_step: number("Bend Step", 0, 0, 12),
            porta_mode: choice("Porta Mode", 0, PORTA_MODES),
            glissando: button("Glissando", false),
            porta_time: to_99("Porta Time", 0),
            wheel_range: to_99("Wheel Range", 50),
            wheel_pitch: button("Wheel > Pitch", true),
            wheel_amp: button("Wheel > Amp", false),
            wheel_bias: button("Wheel > EG Bias", false),
            foot_range: to_99("Foot Range", 50),
            foot_pitch: button("Foot > Pitch", false),
            foot_amp: button("Foot > Amp", false),
            foot_bias: button("Foot > EG Bias", false),
            breath_range: to_99("Breath Range", 50),
            breath_pitch: button("Breath > Pitch", false),
            breath_amp: button("Breath > Amp", false),
            breath_bias: button("Breath > EG Bias", false),
            touch_range: to_99("Touch Range", 50),
            touch_pitch: button("Touch > Pitch", true),
            touch_amp: button("Touch > Amp", false),
            touch_bias: button("Touch > EG Bias", false),
            tune: cents("Master Tune", 75.0),
            volume: amount("Volume", 0.8),
            clean: choice("Sound", 0, SOUNDS),
        }
    }
}

/// The parameters in the order of a voice's bytes, with what must be added to a byte.
fn layout() -> impl Iterator<Item = (usize, i32)> {
    use Op::*;
    const ORDER: [Op; 21] = [r1, r2, r3, r4, l1, l2, l3, l4, bp, ld, rd, lc, rc, rs, ams, vel, level, mode, coarse, fine, detune];
    let ops = (0..6).rev().flat_map(|n| ORDER.map(|i| (op(n, i), if matches!(i, detune) { -7 } else { 0 })));
    ops.chain((0..19).map(|i| (OPS + i, match i { _ if i == Ix::algorithm as usize => 1, _ if i == Ix::transpose as usize => -24, _ => 0 })))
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
    pick,
    operators: 6,
    toggles: 6,
    init: 9,
    status: |value, n| {
        let on: String = (0..6).map(|n| if value(op(n, Op::on)) > 0.5 { '1' } else { '0' }).collect();
        format!("ALG{:>2} {on} OP{}", value(ix(Ix::algorithm)), n + 1)
    },
    chart: figures::chart,
};

/// What each of the 32 buttons sets.
fn pick(button: usize, function: bool, n: usize) -> Vec<usize> {
    if function {
        return match button {
            0 => vec![ix(Ix::tune)],
            1..=6 => vec![ix(Ix::mono) + button - 1],
            7 => vec![ix(Ix::clean)],
            16..=31 => vec![ix(Ix::wheel_range) + button - 16],
            _ => vec![],
        };
    }
    let o = |i: &[Op]| i.iter().map(|i| op(n, *i)).collect::<Vec<_>>();
    let all = |i: &[Ix]| i.iter().map(|i| ix(*i)).collect::<Vec<_>>();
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
        16 => vec![op(n, Op::mode), ix(Ix::sync)],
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

struct Digi83;

impl Instrument for Digi83 {
    const NAME: &'static str = "Digi-83";
    const CLAP_ID: &'static str = "dev.dpvy.digi83";
    const DESCRIPTION: &'static str = "Six-operator FM synth with sixteen voices, based on the Yamaha DX7";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FILES: Option<&'static Files> = Some(&FILES);
    const FADERS: &'static [usize] = &[
        op(0, Op::level), op(1, Op::level), op(2, Op::level), op(3, Op::level), op(4, Op::level), op(5, Op::level),
        ix(Ix::feedback), ix(Ix::lfo_speed), ix(Ix::volume),
    ];
    const KNOBS: &'static [usize] = &[
        ix(Ix::algorithm), ix(Ix::lfo_pitch), ix(Ix::lfo_amp), ix(Ix::lfo_delay), op(0, Op::r2), op(0, Op::r4), ix(Ix::transpose), ix(Ix::porta_time),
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
                (ix(Ix::algorithm), "Number"), (ix(Ix::feedback), "Feedback"), (ix(Ix::sync), "Osc sync"), (ix(Ix::transpose), "Transpose"),
            ]),
            row(row(at("PITCH EG", violet, x + 171.0, TOP, 167.0, 154.0).figure(x + 179.0, TOP + 18.0, 151.0, 66.0, figures::pitch_envelope), x + 180.5, TOP + 104.0, &[
                (ix(Ix::pr1), "Rate 1"), (ix(Ix::pr2), "Rate 2"), (ix(Ix::pr3), "Rate 3"), (ix(Ix::pr4), "Rate 4"),
            ]), x + 180.5, TOP + 136.0, &[
                (ix(Ix::pl1), "Level 1"), (ix(Ix::pl2), "Level 2"), (ix(Ix::pl3), "Level 3"), (ix(Ix::pl4), "Level 4"),
            ]),
            row(at("LFO", violet, x, y, 338.0, 38.0), x + 72.0, y + 19.0, &[
                (ix(Ix::lfo_wave), "Wave"), (ix(Ix::lfo_speed), "Speed"), (ix(Ix::lfo_delay), "Delay"), (ix(Ix::lfo_pitch), "Pitch dep"),
                (ix(Ix::lfo_amp), "Amp dep"), (ix(Ix::lfo_sync), "Key sync"), (ix(Ix::pitch_sens), "P. sens"),
            ]),
            row(at("FUNCTION", brown, x, y + 42.0, 338.0, 38.0), x + 72.0, y + 61.0, &[
                (ix(Ix::mono), "Poly/mono"), (ix(Ix::bend_range), "Bend rng"), (ix(Ix::bend_step), "Bend step"), (ix(Ix::porta_mode), "Porta"),
                (ix(Ix::glissando), "Gliss"), (ix(Ix::porta_time), "Time"), (ix(Ix::tune), "Tune"),
            ]),
            row(row(row(row(at("CONTROL", brown, x, y + 84.0, 338.0, 94.0)
                .place(x + 72.0 + 6.5 * STEP, y + 102.0, c(ix(Ix::clean), "Sound")), x + 6.0, y + 130.0, &[
                (ix(Ix::wheel_range), "Wheel"), (ix(Ix::wheel_pitch), "> Pitch"), (ix(Ix::wheel_amp), "> Amp"), (ix(Ix::wheel_bias), "> EG bias"),
            ]), x + 168.0, y + 130.0, &[
                (ix(Ix::foot_range), "Foot"), (ix(Ix::foot_pitch), "> Pitch"), (ix(Ix::foot_amp), "> Amp"), (ix(Ix::foot_bias), "> EG bias"),
            ]), x + 6.0, y + 163.0, &[
                (ix(Ix::breath_range), "Breath"), (ix(Ix::breath_pitch), "> Pitch"), (ix(Ix::breath_amp), "> Amp"), (ix(Ix::breath_bias), "> EG bias"),
            ]), x + 168.0, y + 163.0, &[
                (ix(Ix::touch_range), "Touch"), (ix(Ix::touch_pitch), "> Pitch"), (ix(Ix::touch_amp), "> Amp"), (ix(Ix::touch_bias), "> EG bias"),
            ]),
        ];
        let volume = Section::new("", teal, vec![]).at(0.0, 0.0, 1.0, 1.0)
            .place(DIGITAL_VOLUME.0, DIGITAL_VOLUME.1, Control { index: ix(Ix::volume), label: "Volume", kind: Kind::Fader });
        Panel {
            name: "Digi-83",
            tagline: "Six-operator FM synthesizer",
            size: (1360, 480),
            style: digital(&MEMBRANE),
            rows: vec![std::iter::once(volume).chain(ops).chain(common).collect()],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let ops = std::array::from_fn(|n| {
            let mut v = |i: Op| read(op(n, i)).round() as i32;
            macro_rules! u { ($i:ident) => { v(Op::$i) as u8 }; }
            Operator {
                on: v(Op::on) > 0,
                rates: [u!(r1), u!(r2), u!(r3), u!(r4)],
                levels: [u!(l1), u!(l2), u!(l3), u!(l4)],
                breakpoint: u!(bp),
                depths: [u!(ld), u!(rd)],
                curves: [u!(lc), u!(rc)],
                rate_scaling: u!(rs),
                amp_sens: u!(ams),
                vel_sens: u!(vel),
                level: u!(level),
                fixed: v(Op::mode) > 0,
                coarse: u!(coarse),
                fine: u!(fine),
                detune: v(Op::detune) as i8,
            }
        });
        let sources = std::array::from_fn(|n| {
            let mut v = |i: usize| read(ix(Ix::wheel_range) + 4 * n + i).round() as u8;
            Source { range: v(0), pitch: v(1) > 0, amp: v(2) > 0, bias: v(3) > 0 }
        });
        let (tune_cents, volume) = (read(ix(Ix::tune)), read(ix(Ix::volume)));
        let mut v = |i: Ix| read(ix(i)).round() as i32;
        macro_rules! u { ($i:ident) => { v(Ix::$i) as u8 }; }
        Patch {
            ops, sources, tune_cents, volume,
            pitch_rates: [u!(pr1), u!(pr2), u!(pr3), u!(pr4)],
            pitch_levels: [u!(pl1), u!(pl2), u!(pl3), u!(pl4)],
            algorithm: u!(algorithm).saturating_sub(1),
            feedback: u!(feedback),
            sync: v(Ix::sync) > 0,
            lfo_speed: u!(lfo_speed),
            lfo_delay: u!(lfo_delay),
            lfo_pitch: u!(lfo_pitch),
            lfo_amp: u!(lfo_amp),
            lfo_sync: v(Ix::lfo_sync) > 0,
            lfo_wave: u!(lfo_wave),
            pitch_sens: u!(pitch_sens),
            transpose: v(Ix::transpose) as i8,
            mono: v(Ix::mono) > 0,
            bend_range: u!(bend_range),
            bend_step: u!(bend_step),
            porta_full: v(Ix::porta_mode) > 0,
            glissando: v(Ix::glissando) > 0,
            porta_time: u!(porta_time),
            clean: v(Ix::clean) > 0,
        }
    }
}

synth_plugin::export!(Digi83);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Digi83>::check_panel_and_presets();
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
            assert_eq!(!pick(n, false, 0).is_empty(), !MEMBRANE.edit[n].is_empty() || grouped(MEMBRANE.edit_groups), "edit {}", n + 1);
            assert_eq!(!pick(n, true, 0).is_empty() || n == MEMBRANE.init, !MEMBRANE.function[n].is_empty(), "function {}", n + 1);
            for f in [false, true] { assert!(pick(n, f, 5).iter().all(|i| *i < IDS.len())) }
        }
    }
}
