//! Table-P82, an eight-voice wavetable synth plug-in based on the PPG Wave 2.2: parameters, the panel's layout, and what its display shows.

mod figures;
mod voice;

use nih_plug::prelude::*;
use synth_dsp::wavetable::NAMES;
use synth_panel::{Color32, Control, Field, Keypad, Kind, Legend, Page, Panel, Section, Shows, keyed};
use synth_dsp::unit::Hz;
use synth_plugin::{Instrument, settings::*};
use voice::{Group, LAST_TABLE, MODES, Patch, Pattern, Poly};

const SHAPES: &[&str] = &["Triangle", "Saw", "Falling", "Square"];
const PATTERNS: &[&str] = &["Off", "Up", "Down", "Alternating", "Random", "Up Twice"];
/// The numbers of those on the display, which are the original's.
const SEQM: &[u8] = &[99, 11, 12, 13, 14, 21];
const CLOCKS: &[&str] = &["1/2", "1/4", "1/4T", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 8] = [2.0, 1.0, 2.0 / 3.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
/// The original's lowest key.
const LOWEST: u8 = 36;

/// One of the original's numbers.
fn number<T: Value>(name: &str, default: i32, min: i32, max: i32) -> Setting<T> {
    IntParam::new(name, default, IntRange::Linear { min, max }).into()
}

synth_plugin::settings! {
    for { 1: "A" in "Group 1", 2: "B" in "Group 2" }
    /// What each of the two groups has.
    struct Half(group, Of) {
        lfo_delay: f32 = number(&format!("{group} LFO Delay"), 0, 0, 63),
        lfo_wave: usize = pick(&format!("{group} LFO Wave"), 0, SHAPES),
        lfo_rate: f32 = number(&format!("{group} LFO Rate"), 40, 0, 63),
        attack_3: f32 = number(&format!("{group} Attack 3"), 0, 0, 63),
        decay_3: f32 = number(&format!("{group} Decay 3"), 30, 0, 63),
        env3_amt: f32 = number(&format!("{group} Env 3 Att"), 32, 0, 63),
        attack_1: f32 = number(&format!("{group} Attack 1"), 0, 0, 63),
        decay_1: f32 = number(&format!("{group} Decay 1"), 34, 0, 63),
        sustain_1: f32 = number(&format!("{group} Sustain 1"), 40, 0, 63),
        release_1: f32 = number(&format!("{group} Release 1"), 24, 0, 63),
        attack_2: f32 = number(&format!("{group} Attack 2"), 0, 0, 63),
        decay_2: f32 = number(&format!("{group} Decay 2"), 34, 0, 63),
        sustain_2: f32 = number(&format!("{group} Sustain 2"), 63, 0, 63),
        release_2: f32 = number(&format!("{group} Release 2"), 24, 0, 63),
        cutoff: f32 = number(&format!("{group} VCF Cutoff"), 63, 0, 63),
        emphasis: f32 = number(&format!("{group} VCF Emphasis"), 0, 0, 63),
        waves_osc: f32 = number(&format!("{group} Waves Osc"), 63, 0, 63),
        waves_sub: f32 = number(&format!("{group} Waves Sub"), 0, 0, 63),
        env1_vcf: f32 = number(&format!("{group} Env 1 > VCF"), 0, 0, 63),
        env2_loud: f32 = number(&format!("{group} Env 2 > Loudness"), 63, 0, 63),
        env1_waves: f32 = number(&format!("{group} Env 1 > Waves"), 0, 0, 63),
        uw: bool = number(&format!("{group} UW"), 0, 0, 1),
        sw: u8 = number(&format!("{group} SW"), 0, 0, 3),
        kw: u8 = number(&format!("{group} KW"), 0, 0, 7),
        kf: u8 = number(&format!("{group} KF"), 0, 0, 7),
        kl: u8 = number(&format!("{group} KL"), 4, 0, 7),
        mw: bool = number(&format!("{group} MW"), 0, 0, 1),
        mf: bool = number(&format!("{group} MF"), 0, 0, 1),
        ml: bool = number(&format!("{group} ML"), 0, 0, 1),
        bd: u8 = number(&format!("{group} BD"), 1, 0, 7),
        bi: u8 = number(&format!("{group} BI"), 0, 0, 3),
        tw: bool = number(&format!("{group} TW"), 0, 0, 1),
        tf: bool = number(&format!("{group} TF"), 0, 0, 1),
        tl: bool = number(&format!("{group} TL"), 0, 0, 1),
        tm: bool = number(&format!("{group} TM"), 0, 0, 1),
        vf: bool = number(&format!("{group} VF"), 0, 0, 1),
        vl: bool = number(&format!("{group} VL"), 0, 0, 1),
        detu: u8 = number(&format!("{group} DETU"), 0, 0, 7),
        mo: bool = number(&format!("{group} MO"), 1, 0, 1),
        ms: bool = number(&format!("{group} MS"), 1, 0, 1),
        eo: bool = number(&format!("{group} EO"), 0, 0, 1),
        es: bool = number(&format!("{group} ES"), 0, 0, 1),
    }
    struct Controls {
        wavetable: usize = number("Wavetable", 0, 0, LAST_TABLE as i32),
        keyb: u8 = number("KEYB", 0, 0, MODES as i32 - 1),
        split: u8 = number("KEYB-SPLIT", 24, 0, 60),
        group: usize = pick("Group", 0, &["A", "B"]),
        semit1: f32 = number("SEMIT 1", 0, 0, 60),
        semit2: f32 = number("SEMIT 2", 0, 0, 60),
        semit3: f32 = number("SEMIT 3", 0, 0, 60),
        semit4: f32 = number("SEMIT 4", 0, 0, 60),
        semit5: f32 = number("SEMIT 5", 0, 0, 60),
        semit6: f32 = number("SEMIT 6", 0, 0, 60),
        semit7: f32 = number("SEMIT 7", 0, 0, 60),
        semit8: f32 = number("SEMIT 8", 0, 0, 60),
        ttune: Hz = number("TTUNE", 440, 400, 499),
        mod_depth: f32 = number("Mod Depth", 0, 0, 63),
        basis: f32 = amount("Basis", 0.5),
        volume: f32 = amount("Master Volume", 0.7),
        seqm: usize = pick("SEQM", 0, PATTERNS),
        run: bool = button("Run", false),
        clock: usize = pick("Clock", 3, CLOCKS),
        hold: bool = button("Arpeggio Hold", false),
        sound: bool = either("Sound", false, &["Original", "Clean"]),
    }
    with { groups: [Half; 2] = halves }
}
fn halves(read: &mut dyn FnMut(usize) -> f32) -> [Half; 2] {
    [0, 1].map(|n| Half::of(|i| read(Half::at(n, i))))
}
const fn of(n: usize, i: Of) -> usize { Half::at(n, i as usize) }

const fn grouped(row: usize, column: usize, i: Of) -> Field { Field(row, column, 1, Shows::Grouped(i as usize)) }
const fn analog(row: usize, n: usize, i: Of) -> Field { Field(row, 5 + 3 * n, 2, Shows::Grouped(i as usize)) }
const fn semit(n: usize) -> Field { Field(1, 15 + 3 * n, 2, Shows::Param(Ix::semit1 as usize + n)) }
const PROGRAM: Field = Field(0, 5, 2, Shows::Program);

static KEYPAD: Keypad = Keypad {
    open: 830,
    group: Ix::group as usize,
    run: Ix::run as usize,
    each: Half::IDS.len(),
    pages: [
        Page {
            lines: ["PROG:   WAVETABLE:   DTF:  KEYB-SPLIT:", "KEYB:  TTUNE:    GROUP:@       TABLE-P82"],
            fields: &[
                PROGRAM, Field(0, 18, 2, Shows::Param(Ix::wavetable as usize)), Field(0, 25, 1, Shows::Transfer), Field(0, 38, 2, Shows::Param(Ix::split as usize)),
                Field(1, 5, 1, Shows::Param(Ix::keyb as usize)), Field(1, 13, 3, Shows::Param(Ix::ttune as usize)),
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
                PROGRAM, Field(0, 13, 2, Shows::Code(Ix::seqm as usize, SEQM)), Field(0, 20, 1, Shows::Param(Ix::run as usize)),
                Field(0, 28, 1, Shows::Param(Ix::clock as usize)), Field(0, 35, 1, Shows::Param(Ix::hold as usize)), Field(1, 6, 1, Shows::Param(Ix::sound as usize)),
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

struct TableP82;

impl Instrument for TableP82 {
    const NAME: &'static str = "Table-P82";
    const CLAP_ID: &'static str = "dev.dpvy.table82";
    const DESCRIPTION: &'static str = "Eight-voice wavetable synth, based on the PPG Wave 2.2";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        of(0, Of::attack_1), of(0, Of::decay_1), of(0, Of::sustain_1), of(0, Of::release_1),
        of(0, Of::attack_2), of(0, Of::decay_2), of(0, Of::sustain_2), of(0, Of::release_2), Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        of(0, Of::cutoff), of(0, Of::emphasis), of(0, Of::waves_osc), of(0, Of::waves_sub), of(0, Of::env1_vcf), of(0, Of::env1_waves),
        of(0, Of::lfo_rate), Ix::wavetable as usize,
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
            row(frame("", 24.0, HIGH.0, 60.0, 245.0), HIGH.2, &[(54.0, knob(Ix::basis as usize, "BASIS"))]).place(54.0, LOW.2, knob(Ix::volume as usize, "MASTER\nVOLUME")),
            row(frame("", 0.0, 0.0, 1.0, 1.0), 285.0, &[(888.0, knob(Ix::clock as usize, "SEQU.\nCLOCK"))]),
            frame("PANEL FUNCTION", 490.0, LOW.0, 84.0, LOW.1),
        ];
        for n in 0..2 {
            let k = |i: Of, label| knob(of(n, i), label);
            let shape = Control { index: of(n, Of::lfo_wave), label: "WAVE\nSHAPE", kind: Kind::Rotary(&["~tri", "~saw", "~fall", "~square"]) };
            let own = [
                row(frame("LOW FREQ. OSCILLATOR", 92.0, HIGH.0, 174.0, HIGH.1), HIGH.2, &[(122.0, k(Of::lfo_delay, "DELAY")), (179.0, shape), (236.0, k(Of::lfo_rate, "RATE"))]),
                row(frame("ADSR-ENVELOPE 1", 274.0, HIGH.0, 208.0, HIGH.1), HIGH.2, &[
                    (302.0, k(Of::attack_1, "ATTACK 1")), (353.0, k(Of::decay_1, "DECAY 1")), (404.0, k(Of::sustain_1, "SUSTAIN 1")), (455.0, k(Of::release_1, "RELEASE 1")),
                ]),
                row(frame("MODIFIERS", 490.0, HIGH.0, 237.0, HIGH.1), HIGH.2, &[
                    (520.0, k(Of::cutoff, "VCF-\nCUTOFF")), (579.0, k(Of::emphasis, "VCF-\nEMPHASIS")), (638.0, k(Of::waves_osc, "WAVES-\nOSC.")), (697.0, k(Of::waves_sub, "WAVES-\nSUB.")),
                ]),
                row(frame("AD-ENVELOPE 3", 92.0, LOW.0, 174.0, LOW.1), LOW.2, &[(122.0, k(Of::attack_3, "ATTACK 3")), (179.0, k(Of::decay_3, "DECAY 3")), (236.0, k(Of::env3_amt, "ENV. 3\nATT."))]),
                row(frame("ADSR-ENVELOPE 2", 274.0, LOW.0, 208.0, LOW.1), LOW.2, &[
                    (302.0, k(Of::attack_2, "ATTACK 2")), (353.0, k(Of::decay_2, "DECAY 2")), (404.0, k(Of::sustain_2, "SUSTAIN 2")), (455.0, k(Of::release_2, "RELEASE 2")),
                ]),
                row(frame("MODIFIERS CONTROL", 578.0, LOW.0, 149.0, LOW.1), LOW.2, &[
                    (604.0, k(Of::env1_vcf, "ENV. 1\n> VCF")), (652.5, k(Of::env2_loud, "ENV. 2\n> LOUDN.")), (701.0, k(Of::env1_waves, "ENV. 1\n> WAVES")),
                ]),
            ];
            sections.extend(own.map(|s| s.when(Ix::group as usize, &[n as u8])));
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
                (Ix::wavetable as usize, "Table"), (Ix::keyb as usize, "Keyb"), (Ix::split as usize, "Split"), (Ix::group as usize, "Group"), (Ix::ttune as usize, "Ttune"),
                (Ix::mod_depth as usize, "Mod depth"), (Ix::sound as usize, "Sound"),
            ]),
            boxes(lid("ARPEGGIO", sky, RIGHT, 534.0, 326.0, 62.0), RIGHT, 574.0, &[(Ix::seqm as usize, "Seqm"), (Ix::run as usize, "Run"), (Ix::hold as usize, "Hold")]),
            boxes(lid("SEMITONES, VOICE BY VOICE", sky, LEFT, 602.0, 366.0, 62.0), LEFT, 642.0, &[
                (Ix::semit1 as usize, "1  A"), (Ix::semit2 as usize, "2  B"), (Ix::semit3 as usize, "3  A"), (Ix::semit4 as usize, "4  B"), (Ix::semit5 as usize, "5  A"), (Ix::semit6 as usize, "6  B"),
                (Ix::semit7 as usize, "7  A"), (Ix::semit8 as usize, "8  B"),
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
            sections.extend(own.map(|s| s.when(Ix::group as usize, &[n as u8])));
        }
        Panel { name: "Table-P82", tagline: "Eight-voice wavetable synthesizer", size: (1440, 520), style: keyed(&KEYPAD), rows: vec![sections] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let group = |g: Half| Group {
            lfo_delay: g.lfo_delay, lfo_wave: g.lfo_wave as u8, lfo_rate: g.lfo_rate,
            attack_3: g.attack_3, decay_3: g.decay_3, amount_3: g.env3_amt,
            env_1: [g.attack_1, g.decay_1, g.sustain_1, g.release_1],
            env_2: [g.attack_2, g.decay_2, g.sustain_2, g.release_2],
            cutoff: g.cutoff, emphasis: g.emphasis, waves_osc: g.waves_osc, waves_sub: g.waves_sub,
            env_filter: g.env1_vcf, env_loud: g.env2_loud, env_waves: g.env1_waves,
            upper: g.uw, sub: g.sw, key_waves: g.kw, key_filter: g.kf, key_loud: g.kl,
            mod_waves: g.mw, mod_filter: g.mf, mod_loud: g.ml, bend_to: g.bd, bend_by: g.bi,
            touch_waves: g.tw, touch_filter: g.tf, touch_loud: g.tl, touch_mod: g.tm, vel_filter: g.vf, vel_loud: g.vl,
            detune: g.detu, mod_main: g.mo, mod_sub: g.ms, env_main: g.eo, env_sub: g.es,
        };
        let pattern = match c.seqm {
            1 => Some(Pattern::Up),
            2 => Some(Pattern::Down),
            3 => Some(Pattern::Alternating),
            4 => Some(Pattern::Random),
            5 => Some(Pattern::UpTwice),
            _ => None,
        };
        Patch {
            groups: c.groups.map(group),
            semitones: [c.semit1, c.semit2, c.semit3, c.semit4, c.semit5, c.semit6, c.semit7, c.semit8],
            heard: c.group,
            table: c.wavetable,
            mode: c.keyb,
            split: LOWEST + c.split,
            tune: c.ttune,
            depth: c.mod_depth,
            basis: c.basis,
            volume: c.volume,
            pattern: pattern.filter(|_| c.run),
            beat: BEATS[c.clock.min(BEATS.len() - 1)],
            hold: c.hold,
            clean: c.sound,
        }
    }
}

synth_plugin::export!(TableP82);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<TableP82>::check_panel_and_presets();
    }

    #[test]
    fn the_numbering_follows_the_parameters() {
        assert_eq!((Half::IDS.len(), IDS.len()), (42, 105));
        assert_eq!((IDS[of(0, Of::cutoff)], IDS[of(1, Of::es)], IDS[Ix::semit8 as usize], IDS[Ix::sound as usize]), ("cutoff_1", "es_2", "semit8", "sound"));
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
        assert!(matches!(keyb, Shows::Param(i) if i == Ix::keyb as usize));
        assert!(matches!(KEYPAD.pages[0].fields[KEYPAD.transfer].3, Shows::Transfer));
        assert_eq!(NAMES.len(), LAST_TABLE + 1);
    }
}
