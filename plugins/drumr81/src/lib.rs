//! Drum-R81, a drum machine based on the Roland TR-606: parameters, the panel's layout, and the glue between host, hardware and voice.

mod kit;
mod voice;

use kit::{DRUMS, Drum as Voices};
use nih_plug::prelude::*;
use synth_dsp::rhythm::{Rhythm, Vary};
use synth_panel::{Case, Color32, Control, Drum, Kind, Machine, Panel, Section, machine};
use synth_plugin::{Instrument, settings::*};
use voice::{PARTS, Patch, ROWS, Voice, key_of};

/// How long a step is, in notes and in beats.
const SCALES: &[&str] = &["1/8T", "1/16T", "1/16", "1/32"];
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
const EVERY: &[&str] = &["Off", "16", "12", "8", "4", "2"];
const PART_NAMES: [&str; PARTS] = ["Pattern A", "Pattern B", "Fill"];

synth_plugin::settings! {
    struct Controls {
        accent: f32 = amount("Accent", 0.6),
        bd_level: f32 = amount("Bass Level", 0.7),
        sd_level: f32 = amount("Snare Level", 0.6),
        tom_level: f32 = amount("Toms Level", 0.6),
        cy_level: f32 = amount("Cymbal Level", 0.5),
        hh_level: f32 = amount("Hi-Hat Level", 0.5),
        volume: f32 = amount("Volume", 0.85),
        tempo: f32 = FloatParam::new("Tempo", 126.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        run: bool = button("Run", false),
        start: bool = either("Start By", false, &["Button", "Song"]),
        scale: usize = pick("Scale", 2, SCALES),
        last: usize = IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into(),
        vary: usize = pick("Vary", 0, &["A", "A B", "B"]),
        every: usize = pick("Fill Every", 0, EVERY),
        fill: bool = button("Fill In", false),
        write: usize = pick("Pattern Write", 0, &["A", "B", "Fill"]),
        quality: bool = either("Quality", false, &["Normal", "Fine"]),
    }
    with { rows: [voice::Rows; PARTS] = rows }
    for { a: "Pattern A" in "Pattern A", b: "Pattern B" in "Pattern B", f: "Fill" in "Fill" }
    /// A pattern's rows, the accents and then the drums as `kit::Drum` has them.
    struct Rows(part) {
        ac: usize = row(part, "Accent"), bd: usize = row(part, "Bass"), sd: usize = row(part, "Snare"), lt: usize = row(part, "Low Tom"),
        ht: usize = row(part, "Hi Tom"), cy: usize = row(part, "Cymbal"), oh: usize = row(part, "Open Hi-Hat"), ch: usize = row(part, "Closed Hi-Hat"),
    }
}
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [voice::Rows; PARTS] {
    std::array::from_fn(|part| std::array::from_fn(|i| read(Rows::at(part, i)) as u16))
}
const _: () = assert!(Rows::IDS.len() == ROWS);

/// Two buttons for each drum, one for a plain stroke and one for an accented.
const PADS: [Drum; 2 * DRUMS] = {
    const NAMES: [&str; DRUMS] = ["Bass drum", "Snare", "Low tom", "Hi tom", "Cymbal", "Open hat", "Closed hat"];
    let mut all = [const { Drum { name: "", key: 0, hard: 64, row: 1 } }; 2 * DRUMS];
    let mut i = 0;
    while i < all.len() {
        all[i] = Drum { name: NAMES[i / 2], key: key_of(Voices::ALL[i / 2]), hard: if i % 2 == 0 { 64 } else { 127 }, row: i as u8 / 2 + 1 };
        i += 1;
    }
    all
};
static PANEL: Machine = Machine {
    case: Case::Silver,
    open: 930,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
    part_names: PART_NAMES,
    write: Ix::write as usize,
    last: Ix::last as usize,
    rows: &["Accent", "Bass drum", "Snare", "Low tom", "Hi tom", "Cymbal", "Open hat", "Closed hat"],
    keys: &{
        let mut keys = [0; DRUMS];
        let mut i = 0;
        while i < keys.len() {
            keys[i] = key_of(Voices::ALL[i]);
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

/// The levels side by side with tempo and volume, and below them what runs the pattern. The buttons for the drums and the steps aren't parameters.
fn controls() -> Section {
    use Kind::{Cap, Knob, Pad, Silver, Value};
    let mut s = Section::new("", PLAIN, vec![]).at(0.0, 0.0, 1240.0, 690.0)
        .place(98.0, 626.0, c(Ix::run, "Start/Stop", Cap(PLAIN)))
        .light(98.0, 578.0)
        .place(890.0, 250.0, c(Ix::tempo, "Tempo", Silver(false)))
        .place(1116.0, 250.0, c(Ix::volume, "Volume", Silver(true)));
    for (i, (ix, name)) in [
        (Ix::accent, "Accent"), (Ix::bd_level, "Bass drum"), (Ix::sd_level, "Snare"), (Ix::tom_level, "Toms"), (Ix::cy_level, "Cymbal"), (Ix::hh_level, "Hi-hat"),
    ].into_iter().enumerate() {
        s = s.place(122.0 + 127.0 * i as f32, 250.0, c(ix, name, Knob));
    }
    for (i, (ix, name)) in [
        (Ix::write, "Write"), (Ix::vary, "Vary"), (Ix::every, "Fill every"), (Ix::fill, "Fill"), (Ix::last, "Last step"), (Ix::scale, "Scale"), (Ix::start, "Start by"), (Ix::quality, "Quality"),
    ].into_iter().enumerate() {
        s = s.place(126.0 + 141.2 * i as f32, 388.0, c(ix, name, if ix as usize == Ix::fill as usize { Pad(PLAIN) } else { Value }));
    }
    s
}

struct DrumR81;

impl Instrument for DrumR81 {
    const NAME: &'static str = "Drum-R81";
    const CLAP_ID: &'static str = "dev.dpvy.drumr81";
    const DESCRIPTION: &'static str = "Drum machine with step patterns, based on the Roland TR-606";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[Ix::bd_level as usize, Ix::sd_level as usize, Ix::tom_level as usize, Ix::cy_level as usize, Ix::hh_level as usize, Ix::volume as usize];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[Ix::accent as usize, Ix::tempo as usize];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::quality as usize];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        let rows = (0..PARTS).map(|part| {
            (0..ROWS).fold(Section::new("", PLAIN, vec![]).at(0.0, 690.0, 1240.0, 240.0), |s, row| {
                s.place(590.5, 738.0 + 17.0 * (row as f32 + 0.5), Control { index: Rows::at(part, row), label: "", kind: Kind::Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        Panel { name: "Drum-R81", tagline: "Drum machine", size: (1240, 690), style: machine(&PANEL), rows: vec![std::iter::once(controls()).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        Patch {
            knobs: [c.bd_level, c.sd_level, c.tom_level, c.cy_level, c.hh_level, c.volume],
            accent: c.accent,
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
            fine: c.quality,
        }
    }
}

synth_plugin::export!(DrumR81);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumR81>::check_panel_and_presets();
    }
}
