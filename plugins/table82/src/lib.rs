//! Table-82, an eight-voice wavetable synth plug-in based on the PPG Wave 2.2: parameters, the panel's layout, and what its display shows.

mod figures;
mod voice;

use nih_plug::prelude::*;
use synth_dsp::wavetable::NAMES;
use synth_panel::{Color32, Control, Field, Keypad, Kind, Legend, Page, Panel, Section, Shows, keyed};
use synth_plugin::{Instrument, controls::*};
use voice::{Group, LAST_TABLE, MODES, Patch, Pattern, Poly};

/// Parameters of a group.
const EACH: usize = 42;
const GROUPS: usize = 2 * EACH;

macro_rules! ids {
    ($($n:literal)*; $($id:ident),* $(,)?) => {
        /// A group's parameters, from `n * EACH` on.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy)]
        enum Of { lfo_delay, lfo_wave, lfo_rate, attack_3, decay_3, env3_amt, attack_1, decay_1, sustain_1, release_1, attack_2, decay_2, sustain_2, release_2, cutoff, emphasis, waves_osc, waves_sub, env1_vcf, env2_loud, env1_waves, uw, sw, kw, kf, kl, mw, mf, ml, bd, bi, tw, tf, tl, tm, vf, vl, detu, mo, ms, eo, es }
        /// The others, from `GROUPS` on.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),* }
        const IDS: &[&str] = &[
            $(
                concat!("lfo_delay_", $n),
                concat!("lfo_wave_", $n),
                concat!("lfo_rate_", $n),
                concat!("attack_3_", $n),
                concat!("decay_3_", $n),
                concat!("env3_amt_", $n),
                concat!("attack_1_", $n),
                concat!("decay_1_", $n),
                concat!("sustain_1_", $n),
                concat!("release_1_", $n),
                concat!("attack_2_", $n),
                concat!("decay_2_", $n),
                concat!("sustain_2_", $n),
                concat!("release_2_", $n),
                concat!("cutoff_", $n),
                concat!("emphasis_", $n),
                concat!("waves_osc_", $n),
                concat!("waves_sub_", $n),
                concat!("env1_vcf_", $n),
                concat!("env2_loud_", $n),
                concat!("env1_waves_", $n),
                concat!("uw_", $n),
                concat!("sw_", $n),
                concat!("kw_", $n),
                concat!("kf_", $n),
                concat!("kl_", $n),
                concat!("mw_", $n),
                concat!("mf_", $n),
                concat!("ml_", $n),
                concat!("bd_", $n),
                concat!("bi_", $n),
                concat!("tw_", $n),
                concat!("tf_", $n),
                concat!("tl_", $n),
                concat!("tm_", $n),
                concat!("vf_", $n),
                concat!("vl_", $n),
                concat!("detu_", $n),
                concat!("mo_", $n),
                concat!("ms_", $n),
                concat!("eo_", $n),
                concat!("es_", $n),
            )*
            $(stringify!($id)),*
        ];
    };
}
ids!(1 2;
    wavetable, keyb, split, group, semit1, semit2, semit3, semit4, semit5, semit6, semit7, semit8,
    ttune, mod_depth, basis, volume, seqm, run, clock, hold, sound,
);
const fn of(n: usize, i: Of) -> usize { n * EACH + i as usize }
const fn ix(i: Ix) -> usize { GROUPS + i as usize }

#[derive(Params)]
struct GroupParams {
    #[id = "lfo_delay"] lfo_delay: IntParam,
    #[id = "lfo_wave"] lfo_wave: IntParam,
    #[id = "lfo_rate"] lfo_rate: IntParam,
    #[id = "attack_3"] attack_3: IntParam,
    #[id = "decay_3"] decay_3: IntParam,
    #[id = "env3_amt"] env3_amt: IntParam,
    #[id = "attack_1"] attack_1: IntParam,
    #[id = "decay_1"] decay_1: IntParam,
    #[id = "sustain_1"] sustain_1: IntParam,
    #[id = "release_1"] release_1: IntParam,
    #[id = "attack_2"] attack_2: IntParam,
    #[id = "decay_2"] decay_2: IntParam,
    #[id = "sustain_2"] sustain_2: IntParam,
    #[id = "release_2"] release_2: IntParam,
    #[id = "cutoff"] cutoff: IntParam,
    #[id = "emphasis"] emphasis: IntParam,
    #[id = "waves_osc"] waves_osc: IntParam,
    #[id = "waves_sub"] waves_sub: IntParam,
    #[id = "env1_vcf"] env1_vcf: IntParam,
    #[id = "env2_loud"] env2_loud: IntParam,
    #[id = "env1_waves"] env1_waves: IntParam,
    #[id = "uw"] uw: IntParam,
    #[id = "sw"] sw: IntParam,
    #[id = "kw"] kw: IntParam,
    #[id = "kf"] kf: IntParam,
    #[id = "kl"] kl: IntParam,
    #[id = "mw"] mw: IntParam,
    #[id = "mf"] mf: IntParam,
    #[id = "ml"] ml: IntParam,
    #[id = "bd"] bd: IntParam,
    #[id = "bi"] bi: IntParam,
    #[id = "tw"] tw: IntParam,
    #[id = "tf"] tf: IntParam,
    #[id = "tl"] tl: IntParam,
    #[id = "tm"] tm: IntParam,
    #[id = "vf"] vf: IntParam,
    #[id = "vl"] vl: IntParam,
    #[id = "detu"] detu: IntParam,
    #[id = "mo"] mo: IntParam,
    #[id = "ms"] ms: IntParam,
    #[id = "eo"] eo: IntParam,
    #[id = "es"] es: IntParam,
}

#[derive(Params)]
struct SynthParams {
    #[nested(array, group = "Group")]
    groups: [GroupParams; 2],
    #[id = "wavetable"] wavetable: IntParam,
    #[id = "keyb"] keyb: IntParam,
    #[id = "split"] split: IntParam,
    #[id = "group"] group: IntParam,
    #[id = "semit1"] semit1: IntParam,
    #[id = "semit2"] semit2: IntParam,
    #[id = "semit3"] semit3: IntParam,
    #[id = "semit4"] semit4: IntParam,
    #[id = "semit5"] semit5: IntParam,
    #[id = "semit6"] semit6: IntParam,
    #[id = "semit7"] semit7: IntParam,
    #[id = "semit8"] semit8: IntParam,
    #[id = "ttune"] ttune: IntParam,
    #[id = "mod_depth"] mod_depth: IntParam,
    #[id = "basis"] basis: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "seqm"] seqm: IntParam,
    #[id = "run"] run: IntParam,
    #[id = "clock"] clock: IntParam,
    #[id = "hold"] hold: IntParam,
    #[id = "sound"] sound: IntParam,
}

const SHAPES: &[&str] = &["Triangle", "Saw", "Falling", "Square"];
const AB: &[&str] = &["A", "B"];
const SOUNDS: &[&str] = &["Original", "Clean"];
const PATTERNS: &[&str] = &["Off", "Up", "Down", "Alternating", "Random", "Up Twice"];
/// The numbers of those on the display, which are the original's.
const SEQM: &[u8] = &[99, 11, 12, 13, 14, 21];
const CLOCKS: &[&str] = &["1/2", "1/4", "1/4T", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 8] = [2.0, 1.0, 2.0 / 3.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
/// The original's lowest key.
const LOWEST: u8 = 36;

fn number(name: impl Into<String>, default: i32, min: i32, max: i32) -> IntParam {
    IntParam::new(name, default, IntRange::Linear { min, max })
}

fn group(n: usize) -> GroupParams {
    let name = |s: &str| format!("{} {s}", AB[n]);
    GroupParams {
        lfo_delay: number(name("LFO Delay"), 0, 0, 63),
        lfo_wave: choice(&name("LFO Wave"), 0, SHAPES),
        lfo_rate: number(name("LFO Rate"), 40, 0, 63),
        attack_3: number(name("Attack 3"), 0, 0, 63),
        decay_3: number(name("Decay 3"), 30, 0, 63),
        env3_amt: number(name("Env 3 Att"), 32, 0, 63),
        attack_1: number(name("Attack 1"), 0, 0, 63),
        decay_1: number(name("Decay 1"), 34, 0, 63),
        sustain_1: number(name("Sustain 1"), 40, 0, 63),
        release_1: number(name("Release 1"), 24, 0, 63),
        attack_2: number(name("Attack 2"), 0, 0, 63),
        decay_2: number(name("Decay 2"), 34, 0, 63),
        sustain_2: number(name("Sustain 2"), 63, 0, 63),
        release_2: number(name("Release 2"), 24, 0, 63),
        cutoff: number(name("VCF Cutoff"), 63, 0, 63),
        emphasis: number(name("VCF Emphasis"), 0, 0, 63),
        waves_osc: number(name("Waves Osc"), 63, 0, 63),
        waves_sub: number(name("Waves Sub"), 0, 0, 63),
        env1_vcf: number(name("Env 1 > VCF"), 0, 0, 63),
        env2_loud: number(name("Env 2 > Loudness"), 63, 0, 63),
        env1_waves: number(name("Env 1 > Waves"), 0, 0, 63),
        uw: number(name("UW"), 0, 0, 1),
        sw: number(name("SW"), 0, 0, 3),
        kw: number(name("KW"), 0, 0, 7),
        kf: number(name("KF"), 0, 0, 7),
        kl: number(name("KL"), 4, 0, 7),
        mw: number(name("MW"), 0, 0, 1),
        mf: number(name("MF"), 0, 0, 1),
        ml: number(name("ML"), 0, 0, 1),
        bd: number(name("BD"), 1, 0, 7),
        bi: number(name("BI"), 0, 0, 3),
        tw: number(name("TW"), 0, 0, 1),
        tf: number(name("TF"), 0, 0, 1),
        tl: number(name("TL"), 0, 0, 1),
        tm: number(name("TM"), 0, 0, 1),
        vf: number(name("VF"), 0, 0, 1),
        vl: number(name("VL"), 0, 0, 1),
        detu: number(name("DETU"), 0, 0, 7),
        mo: number(name("MO"), 1, 0, 1),
        ms: number(name("MS"), 1, 0, 1),
        eo: number(name("EO"), 0, 0, 1),
        es: number(name("ES"), 0, 0, 1),
    }
}

impl Default for SynthParams {
    fn default() -> Self {
        let semit = |n: usize| number(format!("SEMIT {n}"), 0, 0, 60);
        Self {
            groups: std::array::from_fn(group),
            wavetable: number("Wavetable", 0, 0, LAST_TABLE as i32),
            keyb: number("KEYB", 0, 0, MODES as i32 - 1),
            split: number("KEYB-SPLIT", 24, 0, 60),
            group: choice("Group", 0, AB),
            semit1: semit(1),
            semit2: semit(2),
            semit3: semit(3),
            semit4: semit(4),
            semit5: semit(5),
            semit6: semit(6),
            semit7: semit(7),
            semit8: semit(8),
            ttune: number("TTUNE", 440, 400, 499),
            mod_depth: number("Mod Depth", 0, 0, 63),
            basis: amount("Basis", 0.5),
            volume: amount("Master Volume", 0.7),
            seqm: choice("SEQM", 0, PATTERNS),
            run: button("Run", false),
            clock: choice("Clock", 3, CLOCKS),
            hold: button("Arpeggio Hold", false),
            sound: choice("Sound", 0, SOUNDS),
        }
    }
}

const fn grouped(row: usize, column: usize, i: Of) -> Field { Field(row, column, 1, Shows::Grouped(i as usize)) }
const fn analog(row: usize, n: usize, i: Of) -> Field { Field(row, 5 + 3 * n, 2, Shows::Grouped(i as usize)) }
const fn semit(n: usize) -> Field { Field(1, 15 + 3 * n, 2, Shows::Param(ix(Ix::semit1) + n)) }
const PROGRAM: Field = Field(0, 5, 2, Shows::Program);

static KEYPAD: Keypad = Keypad {
    open: 830,
    group: ix(Ix::group),
    run: ix(Ix::run),
    each: EACH,
    pages: [
        Page {
            lines: ["PROG:   WAVETABLE:   DTF:  KEYB-SPLIT:", "KEYB:  TTUNE:    GROUP:@       TABLE-82"],
            fields: &[
                PROGRAM, Field(0, 18, 2, Shows::Param(ix(Ix::wavetable))), Field(0, 25, 1, Shows::Transfer), Field(0, 38, 2, Shows::Param(ix(Ix::split))),
                Field(1, 5, 1, Shows::Param(ix(Ix::keyb))), Field(1, 13, 3, Shows::Param(ix(Ix::ttune))),
            ],
        },
        Page {
            lines: ["PROG:   UW  SW  KW  KF  KL  MW  MF  ML", "GROUP:@ BD  BI  TW  TF  TL  TM  VF  VL"],
            fields: &[
                PROGRAM, grouped(0, 10, Of::uw), grouped(0, 14, Of::sw), grouped(0, 18, Of::kw), grouped(0, 22, Of::kf), grouped(0, 26, Of::kl),
                grouped(0, 30, Of::mw), grouped(0, 34, Of::mf), grouped(0, 38, Of::ml), grouped(1, 10, Of::bd), grouped(1, 14, Of::bi),
                grouped(1, 18, Of::tw), grouped(1, 22, Of::tf), grouped(1, 26, Of::tl), grouped(1, 30, Of::tm), grouped(1, 34, Of::vf), grouped(1, 38, Of::vl),
            ],
        },
        Page {
            lines: ["PROG:   DETU:  MO:  MS:  EO:  ES:", "GROUP:@ SEMIT:"],
            fields: &[
                PROGRAM, grouped(0, 13, Of::detu), grouped(0, 18, Of::mo), grouped(0, 23, Of::ms), grouped(0, 28, Of::eo), grouped(0, 33, Of::es),
                semit(0), semit(1), semit(2), semit(3), semit(4), semit(5), semit(6), semit(7),
            ],
        },
        Page {
            lines: ["P:", "GR:@"],
            fields: &[
                Field(0, 2, 2, Shows::Program), analog(0, 0, Of::lfo_delay), analog(0, 1, Of::lfo_wave), analog(0, 2, Of::lfo_rate),
                analog(0, 3, Of::attack_1), analog(0, 4, Of::decay_1), analog(0, 5, Of::sustain_1), analog(0, 6, Of::release_1),
                analog(0, 7, Of::cutoff), analog(0, 8, Of::emphasis), analog(0, 9, Of::waves_osc), analog(0, 10, Of::waves_sub),
                analog(1, 0, Of::attack_3), analog(1, 1, Of::decay_3), analog(1, 2, Of::env3_amt),
                analog(1, 3, Of::attack_2), analog(1, 4, Of::decay_2), analog(1, 5, Of::sustain_2), analog(1, 6, Of::release_2),
                analog(1, 7, Of::env1_vcf), analog(1, 8, Of::env2_loud), analog(1, 9, Of::env1_waves),
            ],
        },
        Page {
            lines: ["PROG:   SEQM:   RUN:  CLOCK:  HOLD:", "SOUND:    0 ORIGINAL  1 CLEAN"],
            fields: &[
                PROGRAM, Field(0, 13, 2, Shows::Code(ix(Ix::seqm), SEQM)), Field(0, 20, 1, Shows::Param(ix(Ix::run))),
                Field(0, 28, 1, Shows::Param(ix(Ix::clock))), Field(0, 35, 1, Shows::Param(ix(Ix::hold))), Field(1, 6, 1, Shows::Param(ix(Ix::sound))),
            ],
        },
    ],
    keyboard: 4,
    transfer: 2,
    legends: &[
        Legend(750.0, 82.0, "KEYBOARD-MODES", &[
            "0  POLY   8 x 1", "1  QUAD   4 x 2", "2  DUO   2 x 4", "3  MONO   1 x 8", "4  A-QUAD   B-QUAD", "5  A-MONO 4   B-QUAD", "6  A-MONO 2   B-POLY 6",
            "7  A-POLY 6   B-MONO 2", "8  A-MONO 4   B-MONO 4",
        ]),
        Legend(750.0, 200.0, "SEQUENCE-MODES", &["11  UP", "12  DOWN", "13  ALTERNATING", "14  RANDOM", "21  UP, TWICE", "99  NORMAL"]),
        Legend(1286.0, 82.0, "DIGITAL-PARAMETER-LIST", &[
            "SOURCE", "   K  KEYBOARD   M  MOD.", "   T  TOUCH   V  VELOCITY", "DESTINATION", "   W  WAVES   F  FILTER", "   L  LOUDNESS   M  MOD.", "BD  1 PITCH  2 F  3 W  4 SUB",
            "   5 P+F  6 P+W  7 F+W", "BI  0 2ND  1 3RD  2 5TH  3 OCT",
        ]),
        Legend(1286.0, 200.0, "SUB-WAVES  (SW)", &["0  FOLLOWS   1  FIXED", "2  ENVELOPE 3   3  OFF"]),
        Legend(1286.0, 254.0, "DATA-TRANSFER-MODES", &["4  A > B", "5  B > A"]),
    ],
};

struct Table82;

impl Instrument for Table82 {
    const NAME: &'static str = "Table-82";
    const CLAP_ID: &'static str = "dev.dpvy.table82";
    const DESCRIPTION: &'static str = "Eight-voice wavetable synth with analogue filters, based on the PPG Wave 2.2";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        of(0, Of::attack_1), of(0, Of::decay_1), of(0, Of::sustain_1), of(0, Of::release_1),
        of(0, Of::attack_2), of(0, Of::decay_2), of(0, Of::sustain_2), of(0, Of::release_2), ix(Ix::volume),
    ];
    const KNOBS: &'static [usize] = &[
        of(0, Of::cutoff), of(0, Of::emphasis), of(0, Of::waves_osc), of(0, Of::waves_sub), of(0, Of::env1_vcf), of(0, Of::env1_waves),
        of(0, Of::lfo_rate), ix(Ix::wavetable),
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        let white = Color32::from_rgb(0xf2, 0xf4, 0xf6);
        let (sky, amber) = (Color32::from_rgb(0x6f, 0xb4, 0xff), Color32::from_rgb(0xff, 0xb4, 0x54));
        let knob = |index, label| Control { index, label, kind: Kind::Knob };
        let frame = |title, x: f32, y: f32, w: f32, h: f32| Section::new(title, white, vec![]).at(x, y, w, h);
        // the two rows of the panel: frames, and knobs in them
        const HIGH: (f32, f32, f32) = (76.0, 112.0, 127.0);
        const LOW: (f32, f32, f32) = (200.0, 121.0, 245.0);
        let row = |mut s: Section, y: f32, knobs: &[(f32, Control)]| {
            for (x, c) in knobs { s = s.place(*x, y, Control { ..Control { index: c.index, label: c.label, kind: c.kind } }) }
            s
        };
        let mut sections = vec![
            row(frame("", 24.0, HIGH.0, 60.0, 245.0), HIGH.2, &[(54.0, knob(ix(Ix::basis), "BASIS"))]).place(54.0, LOW.2, knob(ix(Ix::volume), "MASTER\nVOLUME")),
            row(frame("", 0.0, 0.0, 1.0, 1.0), 285.0, &[(888.0, knob(ix(Ix::clock), "SEQU.\nCLOCK"))]),
            frame("PANEL FUNCTION", 490.0, LOW.0, 85.0, LOW.1),
        ];
        for n in 0..2 {
            let k = |i: Of, label| knob(of(n, i), label);
            let shape = Control { index: of(n, Of::lfo_wave), label: "WAVE\nSHAPE", kind: Kind::Rotary(&["~tri", "~saw", "~fall", "~square"]) };
            let own = [
                row(frame("LOW FREQ. OSCILLATOR", 92.0, HIGH.0, 174.0, HIGH.1), HIGH.2, &[(122.0, k(Of::lfo_delay, "DELAY")), (179.0, shape), (236.0, k(Of::lfo_rate, "RATE"))]),
                row(frame("ADSR-ENVELOPE 1", 274.0, HIGH.0, 208.0, HIGH.1), HIGH.2, &[
                    (302.0, k(Of::attack_1, "ATTACK 1")), (353.0, k(Of::decay_1, "DECAY 1")), (404.0, k(Of::sustain_1, "SUSTAIN 1")), (455.0, k(Of::release_1, "RELEASE 1")),
                ]),
                row(frame("MODIFIERS", 490.0, HIGH.0, 236.0, HIGH.1), HIGH.2, &[
                    (520.0, k(Of::cutoff, "VCF-\nCUTOFF")), (579.0, k(Of::emphasis, "VCF-\nEMPHASIS")), (638.0, k(Of::waves_osc, "WAVES-\nOSC.")), (697.0, k(Of::waves_sub, "WAVES-\nSUB.")),
                ]),
                row(frame("AD-ENVELOPE 3", 92.0, LOW.0, 174.0, LOW.1), LOW.2, &[(122.0, k(Of::attack_3, "ATTACK 3")), (179.0, k(Of::decay_3, "DECAY 3")), (236.0, k(Of::env3_amt, "ENV. 3\nATT."))]),
                row(frame("ADSR-ENVELOPE 2", 274.0, LOW.0, 208.0, LOW.1), LOW.2, &[
                    (302.0, k(Of::attack_2, "ATTACK 2")), (353.0, k(Of::decay_2, "DECAY 2")), (404.0, k(Of::sustain_2, "SUSTAIN 2")), (455.0, k(Of::release_2, "RELEASE 2")),
                ]),
                row(frame("MODIFIERS CONTROL", 582.0, LOW.0, 144.0, LOW.1), LOW.2, &[
                    (606.0, k(Of::env1_vcf, "ENV. 1\n> VCF")), (654.0, k(Of::env2_loud, "ENV. 2\n> LOUDN.")), (702.0, k(Of::env1_waves, "ENV. 1\n> WAVES")),
                ]),
            ];
            sections.extend(own.map(|s| s.when(ix(Ix::group), &[n as u8])));
        }

        // the drawer: a row of boxes from this left edge
        const STEP: f32 = 44.0;
        let boxes = |mut s: Section, x: f32, y: f32, list: &[(usize, &'static str)]| {
            for (k, (i, label)) in list.iter().enumerate() { s = s.place(x + 7.0 + (k as f32 + 0.5) * STEP, y, Control { index: *i, label, kind: Kind::Value }) }
            s
        };
        const LEFT: f32 = 716.0;
        const RIGHT: f32 = 1088.0;
        let lid = |title, colour, x: f32, y: f32, w: f32, h: f32| Section::new(title, colour, vec![]).at(x, y, w, h);
        sections.extend([
            lid("", sky, 24.0, 534.0, 1.0, 1.0).figure(24.0, 534.0, 462.0, 282.0, figures::table).figure(494.0, 534.0, 214.0, 282.0, figures::waves)
                .figure(RIGHT, 670.0, 326.0, 146.0, figures::envelopes),
            boxes(lid("WAVETABLE AND KEYS", sky, LEFT, 534.0, 366.0, 62.0), LEFT, 574.0, &[
                (ix(Ix::wavetable), "Table"), (ix(Ix::keyb), "Keyb"), (ix(Ix::split), "Split"), (ix(Ix::group), "Group"), (ix(Ix::ttune), "Ttune"),
                (ix(Ix::mod_depth), "Mod depth"), (ix(Ix::sound), "Sound"),
            ]),
            boxes(lid("ARPEGGIO", sky, RIGHT, 534.0, 326.0, 62.0), RIGHT, 574.0, &[(ix(Ix::seqm), "Seqm"), (ix(Ix::run), "Run"), (ix(Ix::hold), "Hold")]),
            boxes(lid("SEMITONES, VOICE BY VOICE", sky, LEFT, 602.0, 366.0, 62.0), LEFT, 642.0, &[
                (ix(Ix::semit1), "1  A"), (ix(Ix::semit2), "2  B"), (ix(Ix::semit3), "3  A"), (ix(Ix::semit4), "4  B"), (ix(Ix::semit5), "5  A"), (ix(Ix::semit6), "6  B"),
                (ix(Ix::semit7), "7  A"), (ix(Ix::semit8), "8  B"),
            ]),
        ]);
        for n in 0..2 {
            let i = |i: Of| of(n, i);
            let digital = lid(["DIGITAL PARAMETERS OF GROUP A", "DIGITAL PARAMETERS OF GROUP B"][n], amber, LEFT, 670.0, 366.0, 146.0);
            let own = [
                boxes(boxes(digital, LEFT, 720.0, &[
                    (i(Of::uw), "UW upper"), (i(Of::sw), "SW sub"), (i(Of::kw), "KW waves"), (i(Of::kf), "KF filter"), (i(Of::kl), "KL loud"), (i(Of::mw), "MW waves"),
                    (i(Of::mf), "MF filter"), (i(Of::ml), "ML loud"),
                ]), LEFT, 776.0, &[
                    (i(Of::bd), "BD dest"), (i(Of::bi), "BI interval"), (i(Of::tw), "TW waves"), (i(Of::tf), "TF filter"), (i(Of::tl), "TL loud"), (i(Of::tm), "TM mod"),
                    (i(Of::vf), "VF filter"), (i(Of::vl), "VL loud"),
                ]),
                boxes(lid(["TUNING OF GROUP A", "TUNING OF GROUP B"][n], amber, RIGHT, 602.0, 326.0, 62.0), RIGHT, 642.0, &[
                    (i(Of::detu), "DETU"), (i(Of::mo), "MO main"), (i(Of::ms), "MS sub"), (i(Of::eo), "EO main"), (i(Of::es), "ES sub"),
                ]),
            ];
            sections.extend(own.map(|s| s.when(ix(Ix::group), &[n as u8])));
        }
        Panel { name: "Table-82", tagline: "Eight-voice wavetable synthesizer", size: (1440, 520), style: keyed(&KEYPAD), rows: vec![sections] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let groups = std::array::from_fn(|n| {
            macro_rules! f { ($i:ident) => { read(of(n, Of::$i)) }; }
            macro_rules! u { ($i:ident) => { read(of(n, Of::$i)).round() as u8 }; }
            macro_rules! b { ($i:ident) => { read(of(n, Of::$i)) > 0.5 }; }
            Group {
                lfo_delay: f!(lfo_delay), lfo_wave: u!(lfo_wave), lfo_rate: f!(lfo_rate),
                attack_3: f!(attack_3), decay_3: f!(decay_3), amount_3: f!(env3_amt),
                env_1: [f!(attack_1), f!(decay_1), f!(sustain_1), f!(release_1)],
                env_2: [f!(attack_2), f!(decay_2), f!(sustain_2), f!(release_2)],
                cutoff: f!(cutoff), emphasis: f!(emphasis), waves_osc: f!(waves_osc), waves_sub: f!(waves_sub),
                env_filter: f!(env1_vcf), env_loud: f!(env2_loud), env_waves: f!(env1_waves),
                upper: b!(uw), sub: u!(sw), key_waves: u!(kw), key_filter: u!(kf), key_loud: u!(kl),
                mod_waves: b!(mw), mod_filter: b!(mf), mod_loud: b!(ml), bend_to: u!(bd), bend_by: u!(bi),
                touch_waves: b!(tw), touch_filter: b!(tf), touch_loud: b!(tl), touch_mod: b!(tm), vel_filter: b!(vf), vel_loud: b!(vl),
                detune: u!(detu), mod_main: b!(mo), mod_sub: b!(ms), env_main: b!(eo), env_sub: b!(es),
            }
        });
        let semitones = std::array::from_fn(|n| read(ix(Ix::semit1) + n));
        let mut v = |i: Ix| read(ix(i));
        let pattern = match v(Ix::seqm).round() as u8 {
            1 => Some(Pattern::Up),
            2 => Some(Pattern::Down),
            3 => Some(Pattern::Alternating),
            4 => Some(Pattern::Random),
            5 => Some(Pattern::UpTwice),
            _ => None,
        };
        Patch {
            groups,
            semitones,
            heard: v(Ix::group).round() as usize,
            table: v(Ix::wavetable).round() as usize,
            mode: v(Ix::keyb).round() as u8,
            split: LOWEST + v(Ix::split).round() as u8,
            tune_hz: v(Ix::ttune),
            depth: v(Ix::mod_depth),
            basis: v(Ix::basis),
            volume: v(Ix::volume),
            pattern: pattern.filter(|_| v(Ix::run) > 0.5),
            beat: BEATS[(v(Ix::clock).round() as usize).min(BEATS.len() - 1)],
            hold: v(Ix::hold) > 0.5,
            clean: v(Ix::sound) > 0.5,
        }
    }
}

synth_plugin::export!(Table82);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Table82>::check_panel_and_presets();
    }

    #[test]
    fn the_numbering_follows_the_parameters() {
        assert_eq!(IDS.len(), GROUPS + 21);
        assert_eq!((IDS[of(0, Of::cutoff)], IDS[of(1, Of::es)], IDS[ix(Ix::semit8)], IDS[ix(Ix::sound)]), ("cutoff_1", "es_2", "semit8", "sound"));
        assert_eq!((SEQM.len(), CLOCKS.len()), (PATTERNS.len(), BEATS.len()));
    }

    #[test]
    fn the_displays_fields_fit_where_they_are_printed() {
        for page in &KEYPAD.pages {
            let mut taken = [[false; 40]; 2];
            for (row, line) in page.lines.iter().enumerate() {
                assert!(line.len() <= 40, "{line}");
                for (i, c) in line.chars().enumerate() { taken[row][i] = c != ' ' }
            }
            for Field(row, column, width, _) in page.fields {
                for t in &mut taken[*row][*column..column + width] { assert!(!std::mem::replace(t, true), "{:?} at {row} {column}", page.lines) }
            }
        }
        let Field(_, _, _, keyb) = KEYPAD.pages[0].fields[KEYPAD.keyboard];
        assert!(matches!(keyb, Shows::Param(i) if i == ix(Ix::keyb)));
        assert!(matches!(KEYPAD.pages[0].fields[KEYPAD.transfer].3, Shows::Transfer));
        assert_eq!(NAMES.len(), LAST_TABLE + 1);
    }
}
