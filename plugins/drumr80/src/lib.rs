//! Drum-R80, a drum machine based on the TR-808: parameters, the panel's layout, and the glue between host, hardware and voice.

mod kit;
mod voice;

use kit::{CHANNELS, Channel, Knob, Sound};
use nih_plug::prelude::*;
use synth_dsp::{
    rhythm::{Rhythm, Vary},
    schematic::{Block, Schematic},
};
use synth_panel::{Color32, Control, Grid, Kind, Panel, Rocker, Section, gridded};
use synth_plugin::{Instrument, settings::*};
use voice::{PARTS, Patch, ROWS, Voice, key_of};

/// Its circuits that can be drawn: the name of the drawing's file, its title and its blocks. `examples/schematics.rs` draws them.
pub fn schematics() -> Vec<(&'static str, &'static str, Block)> {
    vec![("drumr80-snare-schematic", "Drum-R80: the snare drum’s schematic", kit::snare::SnareCircuit.block())]
}

/// How long a step is, by the original's numbers for it: as a note of the song and in beats.
const SCALES: &[&str] = &["1: 1/8T", "2: 1/16T", "3: 1/16", "4: 1/32"];
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
const EVERY: &[&str] = &["Manual", "16", "12", "8", "4", "2"];
const VARIES: &[&str] = &["A", "A and B", "B"];
const PART_NAMES: [&str; PARTS] = ["Pattern A", "Pattern B", "Fill In"];

fn level(drum: &str) -> Setting<f32> {
    amount(&format!("{drum} Level"), 0.75)
}

synth_plugin::settings! {
    struct Controls {
        accent: f32 = amount("Accent Level", 0.5),
        bd_level: f32 = level("Bass Drum"),
        bd_tone: f32 = amount("Bass Drum Tone", 0.5),
        bd_decay: f32 = amount("Bass Drum Decay", 0.5),
        sd_level: f32 = level("Snare Drum"),
        sd_tone: f32 = amount("Snare Drum Tone", 0.5),
        sd_snappy: f32 = amount("Snare Drum Snappy", 0.5),
        lt_level: f32 = level("Low Tom"),
        lt_tuning: f32 = amount("Low Tom Tuning", 0.5),
        lt_sound: bool = either("Low Tom Sound", false, &["Low Tom", "Low Conga"]),
        mt_level: f32 = level("Mid Tom"),
        mt_tuning: f32 = amount("Mid Tom Tuning", 0.5),
        mt_sound: bool = either("Mid Tom Sound", false, &["Mid Tom", "Mid Conga"]),
        ht_level: f32 = level("Hi Tom"),
        ht_tuning: f32 = amount("Hi Tom Tuning", 0.5),
        ht_sound: bool = either("Hi Tom Sound", false, &["Hi Tom", "Hi Conga"]),
        rs_level: f32 = level("Rim Shot"),
        rs_sound: bool = either("Rim Shot Sound", false, &["Rim Shot", "Claves"]),
        cp_level: f32 = level("Hand Clap"),
        cp_sound: bool = either("Hand Clap Sound", false, &["Hand Clap", "Maracas"]),
        cb_level: f32 = level("Cow Bell"),
        cy_level: f32 = level("Cymbal"),
        cy_tone: f32 = amount("Cymbal Tone", 0.5),
        cy_decay: f32 = amount("Cymbal Decay", 0.5),
        oh_level: f32 = level("Open Hihat"),
        oh_decay: f32 = amount("Open Hihat Decay", 0.5),
        ch_level: f32 = level("Closed Hihat"),
        volume: f32 = amount("Volume", 0.85),
        tempo: f32 = FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        run: bool = button("Run", false),
        start: bool = either("Start", false, &["Button", "Song"]),
        scale: usize = pick("Pre-Scale", 2, SCALES),
        last: usize = IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into(),
        vary: usize = pick("Basic Variation", 0, VARIES),
        every: usize = pick("Auto Fill In", 0, EVERY),
        fill: bool = button("Fill In", false),
        write: usize = pick("Pattern Write", 0, &PART_NAMES),
        outputs: bool = either("Outputs", false, &["Mix", "Apart"]),
        quality: bool = either("Quality", false, &["Normal", "Fine"]),
    }
    with { rows: [voice::Rows; PARTS] = rows }
    for { 1: "Pattern A" in "Pattern 1", 2: "Pattern B" in "Pattern 2", 3: "Fill In" in "Pattern 3" }
    struct Rows(part) {
        ac: usize = row(part, "Accent"), bd: usize = row(part, "Bass Drum"), sd: usize = row(part, "Snare Drum"), lt: usize = row(part, "Low Tom"),
        mt: usize = row(part, "Mid Tom"), ht: usize = row(part, "Hi Tom"), rs: usize = row(part, "Rim Shot"), cp: usize = row(part, "Hand Clap"),
        cb: usize = row(part, "Cow Bell"), cy: usize = row(part, "Cymbal"), oh: usize = row(part, "Open Hihat"),
        ch: usize = row(part, "Closed Hihat"),
    }
}
/// The rows of each pattern: its accents, and then the drums in the kit's order.
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [voice::Rows; PARTS] {
    std::array::from_fn(|part| std::array::from_fn(|i| read(Rows::at(part, i)) as u16))
}
const _: () = assert!(Rows::IDS.len() == ROWS);

/// The switches between a channel's two sounds.
const SOUNDS: [Option<Ix>; CHANNELS] = [None, None, Some(Ix::lt_sound), Some(Ix::mt_sound), Some(Ix::ht_sound), Some(Ix::rs_sound), Some(Ix::cp_sound), None, None, None, None];

/// How the panel's buttons and its pattern editor reach the patterns.
static GRID: Grid = Grid {
    open: 976,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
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
    const ADDED: &'static [&'static str] = &["fx_pitch", "fx_pitch_left", "fx_pitch_right", "fx_pitch_delay", "fx_pitch_repeats", "fx_pitch_mix", "quality"];
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bd_level as usize, Ix::sd_level as usize, Ix::lt_level as usize, Ix::mt_level as usize, Ix::ht_level as usize,
        Ix::cp_level as usize, Ix::ch_level as usize, Ix::oh_level as usize, Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        Ix::bd_tone as usize, Ix::bd_decay as usize, Ix::sd_tone as usize, Ix::sd_snappy as usize, Ix::oh_decay as usize,
        Ix::cy_tone as usize, Ix::cy_decay as usize, Ix::accent as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &[
        "Bass Drum", "Snare Drum", "Low Tom", "Mid Tom", "Hi Tom", "Rim Shot", "Hand Clap", "Cow Bell", "Cymbal", "Open Hihat", "Closed Hihat",
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize, Ix::quality as usize];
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
            .place(330.0, 378.0, c(Ix::quality, "Quality", Slide(&[("Normal", 0), ("Fine", 1)])))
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
        let c = Controls::read(read);
        let sound = Sound {
            level: [c.bd_level, c.sd_level, c.lt_level, c.mt_level, c.ht_level, c.rs_level, c.cp_level, c.cb_level, c.cy_level, c.oh_level, c.ch_level].map(Knob::new),
            bass_tone: Knob::reversed(Knob::new(c.bd_tone).at),
            bass_decay: Knob::new(c.bd_decay),
            snare_tone: Knob::new(c.sd_tone),
            snappy: Knob::new(c.sd_snappy),
            tuning: [c.lt_tuning, c.mt_tuning, c.ht_tuning].map(Knob::new),
            conga: [c.lt_sound, c.mt_sound, c.ht_sound],
            claves: c.rs_sound,
            maracas: c.cp_sound,
            cymbal_tone: Knob::new(c.cy_tone),
            cymbal_decay: Knob::new(c.cy_decay),
            open_decay: Knob::new(c.oh_decay),
        };
        Patch {
            sound,
            accent: c.accent,
            volume: c.volume,
            tempo: c.tempo,
            run: c.run,
            with_song: c.start,
            fill: c.fill,
            rhythm: Rhythm {
                len: c.last.clamp(1, STEPS),
                beats: BEATS[c.scale.min(3)],
                vary: [Vary::A, Vary::Turns, Vary::B][c.vary.min(2)],
                every: [0, 16, 12, 8, 4, 2][c.every.min(5)],
            },
            rows: c.rows,
            apart: c.outputs,
            fine: c.quality,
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
}
