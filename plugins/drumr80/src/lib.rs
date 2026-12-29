//! Drum-R80, a drum machine based on the TR-808: parameters, the panel's layout, and the glue between host, hardware and voice.

mod kit;
mod voice;

use kit::{CHANNELS, Channel, Knob, Sound};
use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{
    rhythm::{Rhythm, Vary},
    schematic::{Block, Schematic},
};
use synth_panel::{Color32, Control, Grid, Kind, Panel, Rocker, Section, gridded};
use synth_plugin::{Instrument, controls::*};
use voice::{PARTS, Patch, ROWS, Voice, key_of};

/// Its circuits that can be drawn: the name of the drawing's file, its title and its blocks. `examples/schematics.rs` draws them.
pub fn schematics() -> Vec<(&'static str, &'static str, Block)> {
    vec![("drumr80-snare-schematic", "Drum-R80: the snare drum’s schematic", kit::snare::SnareCircuit.block())]
}

synth_plugin::params!(
    accent,
    bd_level, bd_tone, bd_decay, sd_level, sd_tone, sd_snappy, lt_level, lt_tuning, lt_sound, mt_level, mt_tuning, mt_sound, ht_level, ht_tuning, ht_sound,
    rs_level, rs_sound, cp_level, cp_sound, cb_level, cy_level, cy_tone, cy_decay, oh_level, oh_decay, ch_level,
    volume, tempo, run, start, scale, last, vary, every, fill, write, outputs,
    ac_1, bd_1, sd_1, lt_1, mt_1, ht_1, rs_1, cp_1, cb_1, cy_1, oh_1, ch_1,
    ac_2, bd_2, sd_2, lt_2, mt_2, ht_2, rs_2, cp_2, cb_2, cy_2, oh_2, ch_2,
    ac_3, bd_3, sd_3, lt_3, mt_3, ht_3, rs_3, cp_3, cb_3, cy_3, oh_3, ch_3,
);

#[derive(Params)]
struct SynthParams {
    #[id = "accent"] accent: FloatParam,
    #[id = "bd_level"] bd_level: FloatParam,
    #[id = "bd_tone"] bd_tone: FloatParam,
    #[id = "bd_decay"] bd_decay: FloatParam,
    #[id = "sd_level"] sd_level: FloatParam,
    #[id = "sd_tone"] sd_tone: FloatParam,
    #[id = "sd_snappy"] sd_snappy: FloatParam,
    #[id = "lt_level"] lt_level: FloatParam,
    #[id = "lt_tuning"] lt_tuning: FloatParam,
    #[id = "lt_sound"] lt_sound: IntParam,
    #[id = "mt_level"] mt_level: FloatParam,
    #[id = "mt_tuning"] mt_tuning: FloatParam,
    #[id = "mt_sound"] mt_sound: IntParam,
    #[id = "ht_level"] ht_level: FloatParam,
    #[id = "ht_tuning"] ht_tuning: FloatParam,
    #[id = "ht_sound"] ht_sound: IntParam,
    #[id = "rs_level"] rs_level: FloatParam,
    #[id = "rs_sound"] rs_sound: IntParam,
    #[id = "cp_level"] cp_level: FloatParam,
    #[id = "cp_sound"] cp_sound: IntParam,
    #[id = "cb_level"] cb_level: FloatParam,
    #[id = "cy_level"] cy_level: FloatParam,
    #[id = "cy_tone"] cy_tone: FloatParam,
    #[id = "cy_decay"] cy_decay: FloatParam,
    #[id = "oh_level"] oh_level: FloatParam,
    #[id = "oh_decay"] oh_decay: FloatParam,
    #[id = "ch_level"] ch_level: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "tempo"] tempo: FloatParam,
    #[id = "run"] run: IntParam,
    #[id = "start"] start: IntParam,
    #[id = "scale"] scale: IntParam,
    #[id = "last"] last: IntParam,
    #[id = "vary"] vary: IntParam,
    #[id = "every"] every: IntParam,
    #[id = "fill"] fill: IntParam,
    #[id = "write"] write: IntParam,
    #[id = "outputs"] outputs: IntParam,
    #[nested(array, group = "Pattern")] parts: [PartParams; PARTS],
}
/// The rows of a pattern. Ids get its number: `bd_1` is A's bass drum, `_2` is B's and `_3` the fill's.
#[derive(Params)]
struct PartParams {
    #[id = "ac"] ac: IntParam,
    #[id = "bd"] bd: IntParam,
    #[id = "sd"] sd: IntParam,
    #[id = "lt"] lt: IntParam,
    #[id = "mt"] mt: IntParam,
    #[id = "ht"] ht: IntParam,
    #[id = "rs"] rs: IntParam,
    #[id = "cp"] cp: IntParam,
    #[id = "cb"] cb: IntParam,
    #[id = "cy"] cy: IntParam,
    #[id = "oh"] oh: IntParam,
    #[id = "ch"] ch: IntParam,
}

const STEPS: usize = 16;
/// How long a step is, by the original's numbers for it: as a note of the song and in beats.
const SCALES: &[&str] = &["1: 1/8T", "2: 1/16T", "3: 1/16", "4: 1/32"];
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
const EVERY: &[&str] = &["Manual", "16", "12", "8", "4", "2"];
const VARIES: &[&str] = &["A", "A and B", "B"];
const PART_NAMES: [&str; PARTS] = ["Pattern A", "Pattern B", "Fill In"];

/// A row of a pattern, as text `x..x`. Its bit 0 is step 1.
fn row(part: &str, name: &str) -> IntParam {
    IntParam::new(format!("{part} {name}"), 0, IntRange::Linear { min: 0, max: (1 << STEPS) - 1 })
        .with_value_to_string(Arc::new(|v| (0..STEPS).map(|i| if v >> i & 1 == 1 { 'x' } else { '.' }).collect()))
        .with_string_to_value(Arc::new(|t| {
            let t = t.trim();
            (t.len() <= STEPS && t.bytes().all(|c| matches!(c, b'x' | b'X' | b'.' | b'-')))
                .then(|| t.bytes().enumerate().map(|(i, c)| (matches!(c, b'x' | b'X') as i32) << i).sum())
        }))
}

impl Default for SynthParams {
    fn default() -> Self {
        let level = |name: &str| amount(&format!("{name} Level"), 0.75);
        Self {
            accent: amount("Accent Level", 0.5),
            bd_level: level("Bass Drum"), bd_tone: amount("Bass Drum Tone", 0.5), bd_decay: amount("Bass Drum Decay", 0.5),
            sd_level: level("Snare Drum"), sd_tone: amount("Snare Drum Tone", 0.5), sd_snappy: amount("Snare Drum Snappy", 0.5),
            lt_level: level("Low Tom"), lt_tuning: amount("Low Tom Tuning", 0.5), lt_sound: choice("Low Tom Sound", 0, &["Low Tom", "Low Conga"]),
            mt_level: level("Mid Tom"), mt_tuning: amount("Mid Tom Tuning", 0.5), mt_sound: choice("Mid Tom Sound", 0, &["Mid Tom", "Mid Conga"]),
            ht_level: level("Hi Tom"), ht_tuning: amount("Hi Tom Tuning", 0.5), ht_sound: choice("Hi Tom Sound", 0, &["Hi Tom", "Hi Conga"]),
            rs_level: level("Rim Shot"), rs_sound: choice("Rim Shot Sound", 0, &["Rim Shot", "Claves"]),
            cp_level: level("Hand Clap"), cp_sound: choice("Hand Clap Sound", 0, &["Hand Clap", "Maracas"]),
            cb_level: level("Cow Bell"),
            cy_level: level("Cymbal"), cy_tone: amount("Cymbal Tone", 0.5), cy_decay: amount("Cymbal Decay", 0.5),
            oh_level: level("Open Hihat"), oh_decay: amount("Open Hihat Decay", 0.5),
            ch_level: level("Closed Hihat"),
            volume: amount("Volume", 0.85),
            tempo: FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)),
            run: button("Run", false),
            start: choice("Start", 0, &["Button", "Song"]),
            scale: choice("Pre-Scale", 2, SCALES),
            last: IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }),
            vary: choice("Basic Variation", 0, VARIES),
            every: choice("Auto Fill In", 0, EVERY),
            fill: button("Fill In", false),
            write: choice("Pattern Write", 0, &PART_NAMES),
            outputs: choice("Outputs", 0, &["Mix", "Apart"]),
            parts: PART_NAMES.map(|part| {
                let r = |name: &str| row(part, name);
                PartParams {
                    ac: r("Accent"), bd: r("Bass Drum"), sd: r("Snare Drum"), lt: r("Low Tom"), mt: r("Mid Tom"), ht: r("Hi Tom"), rs: r("Rim Shot"),
                    cp: r("Hand Clap"), cb: r("Cow Bell"), cy: r("Cymbal"), oh: r("Open Hihat"), ch: r("Closed Hihat"),
                }
            }),
        }
    }
}

/// The switches between a channel's two sounds.
const SOUNDS: [Option<Ix>; CHANNELS] = [None, None, Some(Ix::lt_sound), Some(Ix::mt_sound), Some(Ix::ht_sound), Some(Ix::rs_sound), Some(Ix::cp_sound), None, None, None, None];

/// How the panel's buttons and its pattern editor reach the patterns.
static GRID: Grid = Grid {
    open: 976,
    parts: [Ix::ac_1 as usize, Ix::ac_2 as usize, Ix::ac_3 as usize],
    part_names: PART_NAMES,
    write: Ix::write as usize, last: Ix::last as usize, scale: Ix::scale as usize, vary: Ix::vary as usize,
    names: [
        ("AC", "ACcent"), ("BD", "BassDrum"), ("SD", "SnareDrum"), ("LT", "LowTom"), ("MT", "MidTom"), ("HT", "HiTom"),
        ("RS", "RimShot"), ("CP", "HandClap"), ("CB", "CowBell"), ("CY", "CYmbal"), ("OH", "OpenHihat"), ("CH", "ClsdHihat"),
    ],
    keys: {
        let mut keys = [(0, None); CHANNELS];
        let mut i = 0;
        while i < CHANNELS {
            let c = Channel::ALL[i];
            keys[i] = (key_of(c, false), match SOUNDS[i] { Some(ix) => Some((ix as usize, key_of(c, true))), None => None });
            i += 1;
        }
        keys
    },
};

struct DrumR80;

impl Instrument for DrumR80 {
    const NAME: &'static str = "Drum-R80";
    const CLAP_ID: &'static str = "dev.dpvy.drum80";
    const DESCRIPTION: &'static str = "Drum machine with step patterns, based on the Roland TR-808";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bd_level as usize, Ix::sd_level as usize, Ix::lt_level as usize, Ix::mt_level as usize, Ix::ht_level as usize,
        Ix::cp_level as usize, Ix::ch_level as usize, Ix::oh_level as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::bd_tone as usize, Ix::bd_decay as usize, Ix::sd_tone as usize, Ix::sd_snappy as usize, Ix::oh_decay as usize,
        Ix::cy_tone as usize, Ix::cy_decay as usize, Ix::accent as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &[
        "Bass Drum", "Snare Drum", "Low Tom", "Mid Tom", "Hi Tom", "Rim Shot", "Hand Clap", "Cow Bell", "Cymbal", "Open Hihat", "Closed Hihat",
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{Cap, Knob, Pad, Rotary, Silver, Slide, Steps, Switch, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let cream = Color32::from_rgb(0xf3, 0xef, 0xb6);
        // the middle of a column, and the heights of its three knobs
        let x = |i: usize| 276.0 + 73.8 * (i as f32 + 0.5);
        const Y: [f32; 3] = [103.0, 184.0, 263.0];
        let mut s = Section::new("", cream, vec![]).at(0.0, 0.0, 1200.0, 692.0)
            .place(98.0, 129.0, c(Ix::write, "", Rotary(&["A", "B", "Fill"])))
            .place(214.0, 238.0, c(Ix::every, "Measures\nAuto fill in", Rotary(EVERY)))
            .place(110.0, 356.0, c(Ix::tempo, "Tempo", Silver(false)))
            .place(228.0, 378.0, c(Ix::start, "Start by", Slide(&[("Button", 0), ("Song", 1)])))
            .light(228.0, 428.0)
            .place(1114.0, 385.0, c(Ix::volume, "Master volume", Silver(true)))
            .place(116.0, 491.0, c(Ix::vary, "Basic variation", Slide(&[("A", 0), ("AB", 1), ("B", 2)])))
            .place(116.0, 592.0, c(Ix::run, "Start/Stop", Cap(cream)))
            .place(228.0, 501.0, c(Ix::scale, "Pre-scale", Switch(&["1", "2", "3", "4"])))
            .place(230.0, 604.0, c(Ix::last, "Last step", Value))
            .place(1116.0, 499.0, c(Ix::outputs, "Outputs", Slide(&[("Mix", 0), ("Apart", 1)])))
            .place(1116.0, 603.0, c(Ix::fill, "Tap", Pad(cream)))
            .place(x(0), Y[0], c(Ix::accent, "Level", Knob));
        for (i, level) in [
            Ix::bd_level, Ix::sd_level, Ix::lt_level, Ix::mt_level, Ix::ht_level, Ix::rs_level, Ix::cp_level, Ix::cb_level, Ix::cy_level, Ix::oh_level, Ix::ch_level,
        ].into_iter().enumerate() { s = s.place(x(i + 1), Y[0], c(level, "Level", Knob)) }
        for (i, y, ix, label) in [
            (1, 1, Ix::bd_tone, "Tone"), (1, 2, Ix::bd_decay, "Decay"), (2, 1, Ix::sd_tone, "Tone"), (2, 2, Ix::sd_snappy, "Snappy"),
            (3, 1, Ix::lt_tuning, "Tuning"), (4, 1, Ix::mt_tuning, "Tuning"), (5, 1, Ix::ht_tuning, "Tuning"),
            (9, 1, Ix::cy_tone, "Tone"), (9, 2, Ix::cy_decay, "Decay"), (10, 2, Ix::oh_decay, "Decay"),
        ] { s = s.place(x(i), Y[y], c(ix, label, Knob)) }
        const fn pair(ends: [&'static str; 2]) -> Rocker {
            Rocker { colour: Color32::BLACK, upright: true, ends, first_is_on: true }
        }
        static PAIRS: [Rocker; 5] = [
            pair(["LowConga", "LowTom"]), pair(["MidConga", "MidTom"]), pair(["HiConga", "HiTom"]), pair(["CLaves", "RimShot"]), pair(["MAracas", "HandClap"]),
        ];
        for (i, (ix, pair)) in SOUNDS.into_iter().flatten().zip(&PAIRS).enumerate() { s = s.place(x(i + 3), 293.0, c(ix, "", Kind::Rocker(pair))) }
        let rows = (0..PARTS).map(|part| {
            (0..ROWS).fold(Section::new("", cream, vec![]).at(0.0, 692.0, 1200.0, 284.0), |s, row| {
                s.place(665.0, 746.0 + 18.0 * (row as f32 + 0.5), Control { index: GRID.parts[part] + row, label: "", kind: Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        Panel { name: "Drum-R80", tagline: "Rhythm machine", size: (1200, 692), style: gridded(&GRID), rows: vec![std::iter::once(s).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let rows = GRID.parts.map(|first| std::array::from_fn(|row| read(first + row) as u16));
        let mut v = |i: Ix| read(i as usize);
        let mut k = |i: Ix| Knob::new(v(i));
        let sound = Sound {
            level: [
                k(Ix::bd_level), k(Ix::sd_level), k(Ix::lt_level), k(Ix::mt_level), k(Ix::ht_level), k(Ix::rs_level), k(Ix::cp_level), k(Ix::cb_level),
                k(Ix::cy_level), k(Ix::oh_level), k(Ix::ch_level),
            ],
            bass_tone: Knob::reversed(k(Ix::bd_tone).at), bass_decay: k(Ix::bd_decay), snare_tone: k(Ix::sd_tone), snappy: k(Ix::sd_snappy),
            tuning: [k(Ix::lt_tuning), k(Ix::mt_tuning), k(Ix::ht_tuning)],
            conga: [v(Ix::lt_sound) > 0.5, v(Ix::mt_sound) > 0.5, v(Ix::ht_sound) > 0.5],
            claves: v(Ix::rs_sound) > 0.5,
            maracas: v(Ix::cp_sound) > 0.5,
            cymbal_tone: Knob::new(v(Ix::cy_tone)), cymbal_decay: Knob::new(v(Ix::cy_decay)), open_decay: Knob::new(v(Ix::oh_decay)),
        };
        Patch {
            sound,
            accent: v(Ix::accent),
            volume: v(Ix::volume),
            tempo: v(Ix::tempo),
            run: v(Ix::run) > 0.5,
            with_song: v(Ix::start) > 0.5,
            fill: v(Ix::fill) > 0.5,
            rhythm: Rhythm {
                len: (v(Ix::last) as usize).clamp(1, STEPS),
                beats: BEATS[(v(Ix::scale) as usize).min(3)],
                vary: [Vary::A, Vary::Turns, Vary::B][(v(Ix::vary) as usize).min(2)],
                every: [0, 16, 12, 8, 4, 2][(v(Ix::every) as usize).min(5)],
            },
            rows,
            apart: v(Ix::outputs) > 0.5,
        }
    }
}

synth_plugin::export!(DrumR80);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumR80>::check_panel_and_presets();
    }

    #[test]
    fn a_row_reads_as_it_is_written() {
        let r = row("A", "Bass Drum");
        for v in [0, 1, 0x8000, 0x1111, 0xffff] {
            let t = r.normalized_value_to_string(r.preview_normalized(v), false);
            assert_eq!((t.len(), r.string_to_normalized_value(&t).map(|n| r.preview_plain(n))), (16, Some(v)), "{t}");
        }
        assert_eq!(r.normalized_value_to_string(r.preview_normalized(0x11), false), "x...x...........");
        for bad in ["17", "x...x...x...x...x", "xyz"] { assert_eq!(r.string_to_normalized_value(bad), None, "{bad}") }
    }
}
