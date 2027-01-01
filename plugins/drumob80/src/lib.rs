//! Drum-Ob80, a sampled drum machine built from voice cards, based on the Oberheim DMX: parameters, the panel's layout, and the glue between host,
//! hardware and voice. What it holds is in `sounds.rs`; the voice is `synth-kit`'s, which it shares with Drum-L82.

mod sounds;

use synth_kit::{Machine, settings::*, voice::{Drums, Kit, PARTS, Patch, ROWS}};
use synth_panel::{Case, Color32, Control, Drum, Kind, Panel, Section, machine};
use synth_plugin::{Instrument, settings::*};

synth_plugin::settings! {
    struct Settings {
        volume: f32 = amount("Volume", 0.8),
        tempo: f32 = tempo(),
        run: bool = button("Run", false),
        start: bool = either("Start By", false, &["Play", "Song"]),
        scale: usize = pick("Step Length", 2, SCALES),
        last: usize = last(),
        vary: usize = pick("Vary", 0, &["A", "A B", "B"]),
        every: usize = pick("Fill Every", 0, EVERY),
        fill: bool = button("Fill In", false),
        write: usize = pick("Pattern Write", 0, &["A", "B", "Fill"]),
        outputs: bool = either("Outputs", false, &["Mix", "Apart"]),
        swing: usize = pick("Swing", 0, SWINGS),
        swing_on: bool = either("Swing On", true, &["1/8", "1/16"]),
        cut: bool = either("Same Card", false, &["Cuts", "Rings"]),
        // ten cards. The pans start where the original's resistors put them
        bass_level: f32 = level("Bass", 0.8), bass_tune: f32 = tune("Bass"), bass_pan: f32 = pan("Bass", 0.0),
        snare_level: f32 = level("Snare", 0.78), snare_tune: f32 = tune("Snare"), snare_pan: f32 = pan("Snare", -0.5),
        hat_level: f32 = level("Hi-Hat", 0.62), hat_tune: f32 = tune("Hi-Hat"), hat_pan: f32 = pan("Hi-Hat", 0.5),
        toms1_level: f32 = level("Toms 1-3", 0.7), toms1_tune: f32 = tune("Toms 1-3"), toms1_pan: f32 = pan("Toms 1-3", -0.91),
        toms2_level: f32 = level("Toms 4-6", 0.7), toms2_tune: f32 = tune("Toms 4-6"), toms2_pan: f32 = pan("Toms 4-6", 0.91),
        cymbal_level: f32 = level("Cymbal", 0.55), cymbal_tune: f32 = tune("Cymbal"), cymbal_pan: f32 = pan("Cymbal", -0.5),
        perc1_level: f32 = level("Perc 1", 0.6), perc1_tune: f32 = tune("Perc 1"), perc1_pan: f32 = pan("Perc 1", -0.91),
        perc2_level: f32 = level("Perc 2", 0.72), perc2_tune: f32 = tune("Perc 2"), perc2_pan: f32 = pan("Perc 2", 0.91),
        perc3_level: f32 = level("Perc 3", 0.5), perc3_tune: f32 = tune("Perc 3"), perc3_pan: f32 = pan("Perc 3", -0.5),
        perc4_level: f32 = level("Perc 4", 0.55), perc4_tune: f32 = tune("Perc 4"), perc4_pan: f32 = pan("Perc 4", 0.5),
    }
    with { rows: [[u16; ROWS]; PARTS] = rows }
    for { a: "Pattern A" in "Pattern A", b: "Pattern B" in "Pattern B", f: "Fill" in "Fill" }
    /// A pattern's rows, in the order of `sounds::ROWS` after the accents.
    struct Rows(part) {
        accent: usize = row(part, "Accent"), bass: usize = row(part, "Bass"), snare: usize = row(part, "Snare"), rim: usize = row(part, "Rimshot"),
        claps: usize = row(part, "Claps"), closed: usize = row(part, "Closed Hi-Hat"), open: usize = row(part, "Open Hi-Hat"), lotom: usize = row(part, "Lo Tom"),
        midtom: usize = row(part, "Mid Tom"), hitom: usize = row(part, "Hi Tom"), ride: usize = row(part, "Ride"), crash: usize = row(part, "Crash"),
        cowbell: usize = row(part, "Cowbell"), shaker: usize = row(part, "Shaker"), tamb: usize = row(part, "Tambourine"), loconga: usize = row(part, "Lo Conga"),
        hiconga: usize = row(part, "Hi Conga"), clave: usize = row(part, "Clave"), timbale: usize = row(part, "Timbale"),
    }
}
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [[u16; ROWS]; PARTS] {
    std::array::from_fn(|part| std::array::from_fn(|i| read(Rows::at(part, i)) as u16))
}
const _: () = assert!(Rows::IDS.len() == sounds::ROWS.len() + 1);

const fn drum(name: &'static str, key: u8, hard: u8, row: u8) -> Drum {
    Drum { name, key, hard, row }
}
static PANEL: synth_panel::Machine = synth_panel::Machine {
    case: Case::Cards,
    open: 1072,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
    part_names: PART_NAMES,
    write: Ix::write as usize,
    last: Ix::last as usize,
    rows: &["Accent", "Bass", "Snare", "Rimshot", "Claps", "Closed hat", "Open hat", "Tom 5", "Tom 3", "Tom 1", "Ride", "Crash", "Cowbell", "Shaker", "Tambourine", "Conga lo", "Conga hi", "Clave hi", "Timbale"],
    keys: &sounds::ROWS,
    drums: &[
        drum("1", 36, SOFT, 1), drum("2", 36, HALF, 1), drum("3", 36, FULL, 1),
        drum("1", 38, SOFT, 2), drum("2", 38, HALF, 2), drum("3", 38, FULL, 2),
        drum("Closed", 42, ONE, 5), drum("Accent", 44, ONE, 5), drum("Open", 46, ONE, 6),
        drum("1", 50, ONE, 9), drum("2", 48, ONE, 9), drum("3", 47, ONE, 8),
        drum("4", 45, ONE, 8), drum("5", 43, ONE, 7), drum("6", 41, ONE, 7),
        drum("Ride 1", 51, SOFT, 10), drum("Ride 2", 51, FULL, 10), drum("Crash", 49, ONE, 11),
        drum("Tamb 1", 54, SOFT, 14), drum("Tamb 2", 54, FULL, 14), drum("Rimshot", 37, ONE, 3),
        drum("Shaker 1", 70, SOFT, 13), drum("Shaker 2", 70, FULL, 13), drum("Claps", 39, ONE, 4),
        drum("Cowbell", 56, ONE, 12), drum("Clave hi", 75, ONE, 17), drum("Clave lo", 77, ONE, 17),
        drum("Conga hi", 62, ONE, 16), drum("Conga lo", 64, ONE, 15), drum("Timbale", 65, ONE, 18),
    ],
};

const fn c(ix: Ix, label: &'static str, kind: Kind) -> Control {
    Control { index: ix as usize, label, kind }
}
const PLAIN: Color32 = Color32::WHITE;

/// A card's fader under its two trimmers, and the buttons around the keypad.
fn controls() -> Section {
    use Kind::{Cap, Fader, Pad, Tuning, Value};
    let mut s = Section::new("", PLAIN, vec![]).at(0.0, 0.0, 1240.0, 690.0)
        .place(782.0, 233.0, c(Ix::volume, "Volume", Fader))
        .place(870.0, 237.0, c(Ix::tempo, "Tempo", Value))
        .place(948.0, 237.0, c(Ix::last, "Last", Value))
        .place(870.0, 325.0, c(Ix::scale, "Quantize", Value))
        .place(948.0, 325.0, c(Ix::cut, "Same card", Value))
        .place(909.0, 499.0, c(Ix::run, "Play/Stop", Cap(Color32::from_rgb(0xef, 0xe9, 0xd2))))
        .light(909.0, 443.0)
        .place(1029.5, 439.0, c(Ix::swing, "Swing", Value))
        .place(1076.5, 439.0, c(Ix::swing_on, "Swing\nnote", Value))
        .place(1123.5, 439.0, c(Ix::start, "Start\nby", Value))
        .place(1170.5, 439.0, c(Ix::outputs, "Out-\nputs", Value))
        .place(1029.5, 519.0, c(Ix::write, "Write", Value))
        .place(1076.5, 519.0, c(Ix::vary, "Vary", Value))
        .place(1123.5, 519.0, c(Ix::every, "Fill\nevery", Value))
        .place(1170.5, 519.0, c(Ix::fill, "Fill", Pad(PLAIN)));
    for (i, (name, level, tune, pan)) in [
        ("Bass", Ix::bass_level, Ix::bass_tune, Ix::bass_pan), ("Snare", Ix::snare_level, Ix::snare_tune, Ix::snare_pan),
        ("Hi-hat", Ix::hat_level, Ix::hat_tune, Ix::hat_pan), ("Toms", Ix::toms1_level, Ix::toms1_tune, Ix::toms1_pan),
        ("Toms", Ix::toms2_level, Ix::toms2_tune, Ix::toms2_pan), ("Cymbal", Ix::cymbal_level, Ix::cymbal_tune, Ix::cymbal_pan),
        ("Perc 1", Ix::perc1_level, Ix::perc1_tune, Ix::perc1_pan), ("Perc 2", Ix::perc2_level, Ix::perc2_tune, Ix::perc2_pan),
        ("Perc 3", Ix::perc3_level, Ix::perc3_tune, Ix::perc3_pan), ("Perc 4", Ix::perc4_level, Ix::perc4_tune, Ix::perc4_pan),
    ].into_iter().enumerate() {
        let x = 80.0 + 68.0 * i as f32;
        s = s.place(x, 40.0, c(tune, "Tune", Tuning)).place(x, 84.0, c(pan, "Pan", Tuning)).place(x, 233.0, c(level, name, Fader));
    }
    s
}
/// The first few of an array, and nothing for the rest.
fn first<const N: usize, const M: usize>(some: [f32; N]) -> [f32; M] {
    std::array::from_fn(|i| some.get(i).copied().unwrap_or(0.0))
}

struct DrumOb80;
impl Drums for DrumOb80 {
    fn machine() -> &'static Machine { &sounds::MACHINE }
}

impl Instrument for DrumOb80 {
    const NAME: &'static str = "Drum-Ob80";
    const CLAP_ID: &'static str = "dev.dpvy.drumob80";
    const DESCRIPTION: &'static str = "Sampled drums on voice cards, based on the Oberheim DMX";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bass_level as usize, Ix::snare_level as usize, Ix::hat_level as usize, Ix::toms1_level as usize, Ix::toms2_level as usize,
        Ix::cymbal_level as usize, Ix::perc1_level as usize, Ix::perc2_level as usize, Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        Ix::bass_tune as usize, Ix::snare_tune as usize, Ix::hat_tune as usize, Ix::toms1_tune as usize, Ix::toms2_tune as usize,
        Ix::cymbal_tune as usize, Ix::perc1_tune as usize, Ix::perc2_tune as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &[
        "Bass", "Snare", "Rimshot", "Hi-Hat", "Hi Tom", "Mid Tom", "Lo Tom", "Ride", "Crash", "Claps", "Shaker", "Tambourine", "Cowbell", "Claves", "Congas", "Timbale",
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize];
    type Params = SynthParams;
    type Engine = Kit<Self>;

    fn panel() -> Panel {
        let rows = (0..PARTS).map(|part| {
            (0..Rows::IDS.len()).fold(Section::new("", PLAIN, vec![]).at(0.0, 690.0, 1240.0, 382.0), |s, row| {
                s.place(590.5, 738.0 + 17.0 * (row as f32 + 0.5), Control { index: Rows::at(part, row), label: "", kind: Kind::Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        Panel { name: "Drum-Ob80", tagline: "Drum machine", size: (1240, 690), style: machine(&PANEL), rows: vec![std::iter::once(controls()).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let s = Settings::read(read);
        Patch {
            level: first([s.bass_level, s.snare_level, s.hat_level, s.toms1_level, s.toms2_level, s.cymbal_level, s.perc1_level, s.perc2_level, s.perc3_level, s.perc4_level]),
            pan: first([s.bass_pan, s.snare_pan, s.hat_pan, s.toms1_pan, s.toms2_pan, s.cymbal_pan, s.perc1_pan, s.perc2_pan, s.perc3_pan, s.perc4_pan]),
            tune: [s.bass_tune, s.snare_tune, s.hat_tune, s.toms1_tune, s.toms2_tune, s.cymbal_tune, s.perc1_tune, s.perc2_tune, s.perc3_tune, s.perc4_tune],
            hat_decay: 0.0,
            chip: false,
            volume: s.volume,
            tempo: s.tempo,
            run: s.run,
            with_song: s.start,
            fill: s.fill,
            rhythm: rhythm(s.last, s.scale, s.vary, s.every),
            swing: swing(s.swing, s.swing_on, s.scale),
            rows: s.rows,
            apart: s.outputs,
            rings: s.cut,
        }
    }
}

synth_plugin::export!(DrumOb80);

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::prelude::Params;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumOb80>::check_panel_and_presets();
    }

    #[test]
    fn a_row_and_a_pan_read_as_they_are_written() {
        // Safety: the pointers are to what this keeps
        let all = SynthParams::default();
        for (id, p, _) in all.param_map() {
            for v in [0.0, 0.2, 0.25, 0.5, 0.75, 1.0] {
                let v = unsafe { p.preview_normalized(p.preview_plain(v)) };
                let t = unsafe { p.normalized_value_to_string(v, false) };
                let back = unsafe { p.string_to_normalized_value(&t) };
                assert!(back.is_some_and(|b| (b - v).abs() < 0.006), "{id}: {v} is {t:?}, which is {back:?}");
            }
        }
    }

    #[test]
    fn every_button_plays_a_drum_and_writes_its_row() {
        let sounds = sounds::MACHINE.sounds;
        for d in PANEL.drums {
            let played = sounds::MACHINE.struck(d.key).unwrap_or_else(|| panic!("{} is silent", d.name));
            let written = sounds::MACHINE.row(d.row as usize - 1, false).expect("a row with a drum");
            assert_eq!(sounds[played].out, sounds[written].out, "{}", d.name);
        }
        assert_eq!((PANEL.drums.len(), PANEL.rows.len()), (30, Rows::IDS.len()));
        assert!(sounds.iter().all(|s| s.out < DrumOb80::OUTPUTS.len()));
    }
}
