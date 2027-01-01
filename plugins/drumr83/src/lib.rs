//! Drum-R83, a drum machine based on the TR-909: parameters, the panel's layout, and the glue between host, hardware and voice.

mod kit;
mod voice;

use kit::{CHANNELS, Sound};
use nih_plug::prelude::*;
use synth_dsp::rhythm::{Rhythm, Vary};
use synth_panel::{Case, Color32, Control, Drum, Kind, Machine, Panel, Section, machine};
use synth_plugin::{Instrument, settings::*};
use voice::{DRUMS, PARTS, Patch, ROWS, Voice, key_of};

/// How long a step is, by the original's numbers for it, and in beats.
const SCALES: &[&str] = &["1/8T", "1/16T", "1/16", "1/32"];
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
const EVERY: &[&str] = &["Off", "16", "12", "8", "4", "2"];
const PART_NAMES: [&str; PARTS] = ["Pattern A", "Pattern B", "Fill"];
/// The original's seven, each a 48th of a beat more than the one before, and eight widths of a flam from about 16 to about 48 ms.
const SHUFFLES: &[&str] = &["1", "2", "3", "4", "5", "6", "7"];
const FLAMS: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8"];
const FLAM_S: (f32, f32) = (0.016, 0.048);

fn level(drum: &str, default: f32) -> Setting<f32> {
    amount(&format!("{drum} Level"), default)
}

synth_plugin::settings! {
    struct Controls {
        accent: f32 = amount("Accent Level", 0.7),
        bd_tune: f32 = amount("Bass Tune", 0.4),
        bd_level: f32 = level("Bass", 0.8),
        bd_attack: f32 = amount("Bass Attack", 0.5),
        bd_decay: f32 = amount("Bass Decay", 0.5),
        sd_tune: f32 = amount("Snare Tune", 0.4),
        sd_level: f32 = level("Snare", 0.7),
        sd_tone: f32 = amount("Snare Tone", 0.5),
        sd_snappy: f32 = amount("Snare Snappy", 0.6),
        lt_tune: f32 = amount("Low Tom Tune", 0.5),
        lt_level: f32 = level("Low Tom", 0.6),
        lt_decay: f32 = amount("Low Tom Decay", 0.5),
        mt_tune: f32 = amount("Mid Tom Tune", 0.5),
        mt_level: f32 = level("Mid Tom", 0.6),
        mt_decay: f32 = amount("Mid Tom Decay", 0.5),
        ht_tune: f32 = amount("Hi Tom Tune", 0.5),
        ht_level: f32 = level("Hi Tom", 0.6),
        ht_decay: f32 = amount("Hi Tom Decay", 0.5),
        rs_level: f32 = level("Rim Shot", 0.6),
        cp_level: f32 = level("Hand Clap", 0.8),
        hh_level: f32 = level("Hi-Hat", 0.8),
        ch_decay: f32 = amount("Closed Hi-Hat Decay", 0.4),
        oh_decay: f32 = amount("Open Hi-Hat Decay", 0.5),
        cr_level: f32 = level("Crash", 0.7),
        cr_tune: f32 = amount("Crash Tune", 0.5),
        rd_level: f32 = level("Ride", 0.7),
        rd_tune: f32 = amount("Ride Tune", 0.5),
        volume: f32 = amount("Volume", 0.8),
        tempo: f32 = FloatParam::new("Tempo", 124.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        run: bool = button("Run", false),
        start: bool = either("Start By", false, &["Button", "Song"]),
        scale: usize = pick("Scale", 2, SCALES),
        last: usize = IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into(),
        shuffle: usize = pick("Shuffle", 0, SHUFFLES),
        flam: usize = pick("Flam", 2, FLAMS),
        vary: usize = pick("Vary", 0, &["A", "A B", "B"]),
        every: usize = pick("Fill Every", 0, EVERY),
        fill: bool = button("Fill In", false),
        write: usize = pick("Pattern Write", 0, &["A", "B", "Fill"]),
        outputs: bool = either("Outputs", false, &["Mix", "Apart"]),
        quality: bool = either("Quality", false, &["Normal", "Fine"]),
    }
    with { rows: [voice::Rows; PARTS] = rows }
    for { a: "Pattern A" in "Pattern A", b: "Pattern B" in "Pattern B", f: "Fill" in "Fill" }
    /// A pattern's rows, in the order of `voice::DRUMS` between the accents and the flams.
    struct Rows(part) {
        ac: usize = row(part, "Accent"), bd: usize = row(part, "Bass"), sd: usize = row(part, "Snare"), lt: usize = row(part, "Low Tom"),
        mt: usize = row(part, "Mid Tom"), ht: usize = row(part, "Hi Tom"), rs: usize = row(part, "Rim Shot"), cp: usize = row(part, "Hand Clap"),
        ch: usize = row(part, "Closed Hi-Hat"), oh: usize = row(part, "Open Hi-Hat"), cr: usize = row(part, "Crash"), rd: usize = row(part, "Ride"),
        fl: usize = row(part, "Flam"),
    }
}
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [voice::Rows; PARTS] {
    std::array::from_fn(|part| std::array::from_fn(|i| read(Rows::at(part, i)) as u16))
}
const _: () = assert!(Rows::IDS.len() == ROWS);

/// Two buttons for each drum as the original has them, one for a plain stroke and one for an accented.
const PADS: [Drum; 2 * DRUMS.len()] = {
    const NAMES: [&str; DRUMS.len()] = ["Bass drum", "Snare", "Low tom", "Mid tom", "Hi tom", "Rim shot", "Clap", "Closed hat", "Open hat", "Crash", "Ride"];
    let mut all = [const { Drum { name: "", key: 0, hard: 64, row: 1 } }; 2 * DRUMS.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = Drum { name: NAMES[i / 2], key: key_of(DRUMS[i / 2]), hard: if i % 2 == 0 { 64 } else { 127 }, row: i as u8 / 2 + 1 };
        i += 1;
    }
    all
};
static PANEL: Machine = Machine {
    case: Case::Desk,
    open: 970,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
    part_names: PART_NAMES,
    write: Ix::write as usize,
    last: Ix::last as usize,
    rows: &["Accent", "Bass drum", "Snare", "Low tom", "Mid tom", "Hi tom", "Rim shot", "Clap", "Closed hat", "Open hat", "Crash", "Ride", "Flam"],
    keys: &{
        let mut keys = [0; DRUMS.len()];
        let mut i = 0;
        while i < keys.len() {
            keys[i] = key_of(DRUMS[i]);
            i += 1;
        }
        keys
    },
    drums: &PADS,
};

const fn c(ix: Ix, label: &'static str, kind: Kind) -> Control {
    Control { index: ix as usize, label, kind }
}
const PLAIN: Color32 = Color32::WHITE;

/// The drums' knobs side by side, and below them what runs the pattern. The buttons for the drums aren't parameters.
fn controls() -> Section {
    use Kind::{Cap, Knob, Pad, Silver, Value};
    let mut s = Section::new("", PLAIN, vec![]).at(0.0, 0.0, 1240.0, 690.0)
        .place(98.0, 474.0, c(Ix::run, "Start/Stop", Cap(PLAIN)))
        .light(98.0, 424.0)
        .place(180.0, 446.0, c(Ix::tempo, "Tempo", Silver(false)))
        .place(1082.0, 456.0, c(Ix::accent, "Accent", Knob))
        .place(1146.0, 456.0, c(Ix::volume, "Volume", Silver(true)));
    for (i, (ix, name)) in [
        (Ix::start, "Start by"), (Ix::write, "Write"), (Ix::vary, "Vary"), (Ix::every, "Fill every"), (Ix::fill, "Fill"), (Ix::last, "Last"), (Ix::scale, "Scale"),
        (Ix::shuffle, "Shuffle"), (Ix::flam, "Flam"), (Ix::outputs, "Outputs"), (Ix::quality, "Quality"),
    ].into_iter().enumerate() {
        s = s.place(268.0 + 73.0 * i as f32, 462.0, c(ix, name, if ix as usize == Ix::fill as usize { Pad(PLAIN) } else { Value }));
    }
    let x = |column: usize| 56.0 + 75.2 * (column as f32 + 0.5);
    for (column, [upper, lower]) in [
        [Some((Ix::bd_tune, "Tune")), Some((Ix::bd_attack, "Attack"))], [Some((Ix::bd_level, "Level")), Some((Ix::bd_decay, "Decay"))],
        [Some((Ix::sd_tune, "Tune")), Some((Ix::sd_tone, "Tone"))], [Some((Ix::sd_level, "Level")), Some((Ix::sd_snappy, "Snappy"))],
        [Some((Ix::lt_tune, "Tune")), Some((Ix::lt_decay, "Decay"))], [Some((Ix::lt_level, "Level")), None],
        [Some((Ix::mt_tune, "Tune")), Some((Ix::mt_decay, "Decay"))], [Some((Ix::mt_level, "Level")), None],
        [Some((Ix::ht_tune, "Tune")), Some((Ix::ht_decay, "Decay"))], [Some((Ix::ht_level, "Level")), None],
        [Some((Ix::rs_level, "Level")), Some((Ix::cp_level, "Level"))],
        [Some((Ix::hh_level, "Level")), Some((Ix::ch_decay, "CH decay"))], [None, Some((Ix::oh_decay, "OH decay"))],
        [Some((Ix::cr_level, "Crash")), Some((Ix::cr_tune, "Tune"))], [Some((Ix::rd_level, "Ride")), Some((Ix::rd_tune, "Tune"))],
    ].into_iter().enumerate() {
        for (y, knob) in [(222.0, upper), (330.0, lower)] {
            if let Some((ix, name)) = knob { s = s.place(x(column), y, c(ix, name, Knob)) }
        }
    }
    s
}

struct DrumR83;

impl Instrument for DrumR83 {
    const NAME: &'static str = "Drum-R83";
    const CLAP_ID: &'static str = "dev.dpvy.drumr83";
    const DESCRIPTION: &'static str = "Drum machine with step patterns, based on the Roland TR-909";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bd_level as usize, Ix::sd_level as usize, Ix::lt_level as usize, Ix::mt_level as usize, Ix::ht_level as usize,
        Ix::cp_level as usize, Ix::hh_level as usize, Ix::cr_level as usize, Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        Ix::bd_tune as usize, Ix::bd_attack as usize, Ix::bd_decay as usize, Ix::sd_tone as usize, Ix::sd_snappy as usize,
        Ix::ch_decay as usize, Ix::oh_decay as usize, Ix::accent as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &["Bass Drum", "Snare Drum", "Low Tom", "Mid Tom", "Hi Tom", "Rim Shot", "Hand Clap", "Hi-Hat", "Crash", "Ride"];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize, Ix::quality as usize];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        let rows = (0..PARTS).map(|part| {
            (0..ROWS).fold(Section::new("", PLAIN, vec![]).at(0.0, 690.0, 1240.0, 280.0), |s, row| {
                s.place(590.5, 738.0 + 17.0 * (row as f32 + 0.5), Control { index: Rows::at(part, row), label: "", kind: Kind::Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        Panel { name: "Drum-R83", tagline: "Drum machine", size: (1240, 690), style: machine(&PANEL), rows: vec![std::iter::once(controls()).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let level: [f32; CHANNELS] = [c.bd_level, c.sd_level, c.lt_level, c.mt_level, c.ht_level, c.rs_level, c.cp_level, c.hh_level, c.cr_level, c.rd_level];
        Patch {
            sound: Sound {
                level,
                bass_tune: c.bd_tune, bass_attack: c.bd_attack, bass_decay: c.bd_decay,
                snare_tune: c.sd_tune, snare_tone: c.sd_tone, snappy: c.sd_snappy,
                tom_tune: [c.lt_tune, c.mt_tune, c.ht_tune], tom_decay: [c.lt_decay, c.mt_decay, c.ht_decay],
                closed_decay: c.ch_decay, open_decay: c.oh_decay, crash_tune: c.cr_tune, ride_tune: c.rd_tune,
            },
            accent: c.accent,
            volume: c.volume,
            tempo: c.tempo,
            run: c.run,
            with_song: c.start,
            fill: c.fill,
            shuffle: shuffle(c.shuffle, c.scale),
            flam: FLAM_S.0 + (FLAM_S.1 - FLAM_S.0) * c.flam.min(7) as f32 / 7.0,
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
/// What `Drummer::swing` wants: a sixteenth of every two comes this share of an eighth late. Triplets have no second of two.
fn shuffle(setting: usize, scale: usize) -> (f64, u32) {
    match scale { 0 | 1 => (0.0, 2), 2 => (setting.min(6) as f64 / 24.0, 2), _ => (setting.min(6) as f64 / 24.0, 4) }
}

synth_plugin::export!(DrumR83);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumR83>::check_panel_and_presets();
    }
}
