//! Drum-L82, a sampled drum machine with a mixer, based on the LinnDrum: parameters, the panel's layout, and the glue between host, hardware and voice.
//! What it holds is in `sounds.rs`; the voice is `synth-kit`'s, which it shares with Drum-Ob80.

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
        cut: bool = either("Cut Off", false, &["Cuts", "Rings"]),
        // fifteen channels, six tuning knobs, the trimmer for the clock that the others share, the closed hihat's length, and which snare is in
        bass_level: f32 = level("Bass", 0.78), bass_pan: f32 = pan("Bass", 0.0),
        snare_level: f32 = level("Snare", 0.78), snare_pan: f32 = pan("Snare", 0.0),
        side_level: f32 = level("Sidestick", 0.58), side_pan: f32 = pan("Sidestick", 0.0),
        hat_level: f32 = level("Hi-Hat", 0.54), hat_pan: f32 = pan("Hi-Hat", 0.25),
        hitom_level: f32 = level("Hi Tom", 0.62), hitom_pan: f32 = pan("Hi Tom", 0.4),
        midtom_level: f32 = level("Mid Tom", 0.63), midtom_pan: f32 = pan("Mid Tom", 0.0),
        lotom_level: f32 = level("Lo Tom", 0.64), lotom_pan: f32 = pan("Lo Tom", -0.4),
        ride_level: f32 = level("Ride", 0.45), ride_pan: f32 = pan("Ride", 0.35),
        crash_level: f32 = level("Crash", 0.69), crash_pan: f32 = pan("Crash", -0.4),
        cabasa_level: f32 = level("Cabasa", 0.52), cabasa_pan: f32 = pan("Cabasa", 0.2),
        tamb_level: f32 = level("Tambourine", 0.57), tamb_pan: f32 = pan("Tambourine", -0.2),
        hiconga_level: f32 = level("Hi Conga", 0.6), hiconga_pan: f32 = pan("Hi Conga", 0.3),
        loconga_level: f32 = level("Lo Conga", 0.61), loconga_pan: f32 = pan("Lo Conga", -0.3),
        cowbell_level: f32 = level("Cowbell", 0.52), cowbell_pan: f32 = pan("Cowbell", 0.2),
        claps_level: f32 = level("Claps", 0.84), claps_pan: f32 = pan("Claps", -0.1),
        snare_tune: f32 = tune("Snare"), hitom_tune: f32 = tune("Hi Tom"), midtom_tune: f32 = tune("Mid Tom"), lotom_tune: f32 = tune("Lo Tom"),
        hiconga_tune: f32 = tune("Hi Conga"), loconga_tune: f32 = tune("Lo Conga"), others_tune: f32 = tune("Others"),
        hat_decay: f32 = amount("Hihat Decay", 0.72), snare_chip: bool = either("Snare Chip", false, &["1", "2"]),
    }
    with { rows: [[u16; ROWS]; PARTS] = rows }
    for { a: "Pattern A" in "Pattern A", b: "Pattern B" in "Pattern B", f: "Fill" in "Fill" }
    /// A pattern's rows, in the order of `sounds::ROWS` after the accents.
    struct Rows(part) {
        accent: usize = row(part, "Accent"), bass: usize = row(part, "Bass"), snare: usize = row(part, "Snare"), side: usize = row(part, "Sidestick"),
        claps: usize = row(part, "Claps"), closed: usize = row(part, "Hihat"), open: usize = row(part, "Open Hihat"), lotom: usize = row(part, "Lo Tom"),
        midtom: usize = row(part, "Mid Tom"), hitom: usize = row(part, "Hi Tom"), ride: usize = row(part, "Ride"), crash: usize = row(part, "Crash"),
        cowbell: usize = row(part, "Cowbell"), cabasa: usize = row(part, "Cabasa"), tamb: usize = row(part, "Tambourine"), loconga: usize = row(part, "Lo Conga"),
        hiconga: usize = row(part, "Hi Conga"),
    }
}
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [[u16; ROWS]; PARTS] {
    std::array::from_fn(|part| std::array::from_fn(|i| if i < Rows::IDS.len() { read(Rows::at(part, i)) as u16 } else { 0 }))
}
const _: () = assert!(Rows::IDS.len() == sounds::ROWS.len() + 1);

const fn drum(name: &'static str, key: u8, hard: u8, row: u8) -> Drum {
    Drum { name, key, hard, row }
}
static PANEL: synth_panel::Machine = synth_panel::Machine {
    case: Case::Mixer,
    open: 1038,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
    part_names: PART_NAMES,
    write: Ix::write as usize,
    last: Ix::last as usize,
    rows: &["Accent", "Bass", "Snare", "Sidestick", "Claps", "Hihat", "Open hihat", "Lo tom", "Mid tom", "Hi tom", "Ride", "Crash", "Cowbell", "Cabasa", "Tambourine", "Lo conga", "Hi conga"],
    keys: &sounds::ROWS,
    drums: &[
        drum("Hihat 1", 42, SOFT, 5), drum("Hihat 2", 42, FULL, 5), drum("Open", 46, ONE, 6), drum("Hi tom", 50, ONE, 9),
        drum("Mid tom", 47, ONE, 8), drum("Lo tom", 43, ONE, 7), drum("Ride 1", 51, SOFT, 10), drum("Ride 2", 51, FULL, 10),
        drum("Sidestick", 37, ONE, 3), drum("Snare 1", 38, SOFT, 2), drum("Snare 2", 38, HALF, 2), drum("Snare 3", 38, FULL, 2),
        drum("Bass 1", 36, SOFT, 1), drum("Bass 2", 36, FULL, 1), drum("Crash", 49, ONE, 11),
        drum("Cabasa 1", 70, SOFT, 13), drum("Cabasa 2", 70, FULL, 13), drum("Tamb 1", 54, SOFT, 14), drum("Tamb 2", 54, FULL, 14),
        drum("Hi conga", 62, ONE, 16), drum("Lo conga", 64, ONE, 15), drum("Cowbell", 56, ONE, 12), drum("Claps", 39, ONE, 4),
    ],
};

const fn c(ix: Ix, label: &'static str, kind: Kind) -> Control {
    Control { index: ix as usize, label, kind }
}
const PLAIN: Color32 = Color32::WHITE;

/// Rhythm at the left, tuning and the mixer at the right.
fn controls() -> Section {
    use Kind::{Cap, Centred, Choice, Knob, Pad, Silver, Slider, Tuning, Value};
    let mut s = Section::new("", PLAIN, vec![]).at(0.0, 0.0, 1240.0, 690.0)
        .place(101.0, 234.0, c(Ix::outputs, "Outputs", Value))
        .place(101.0, 311.0, c(Ix::snare_chip, "Snare chip", Value))
        .place(101.0, 388.0, c(Ix::fill, "Fill", Pad(PLAIN)))
        .place(183.0, 234.0, c(Ix::start, "Start by", Value))
        .place(389.0, 230.0, c(Ix::swing, "Shuffle", Choice(&[("A", 0), ("B", 1), ("C", 2), ("D", 3), ("E", 4), ("F", 5)])))
        .place(389.0, 300.0, c(Ix::scale, "Step length", Choice(&[("1/8T", 0), ("1/16T", 1), ("1/16", 2), ("1/32", 3)])))
        .place(596.4, 236.0, c(Ix::tempo, "Tempo", Silver(false)))
        .place(596.4, 552.0, c(Ix::run, "Play/Stop", Cap(PLAIN)))
        .light(596.4, 494.0)
        .place(1137.6, 240.0, c(Ix::volume, "Volume", Silver(true)))
        .place(1151.0, 352.0, c(Ix::others_tune, "Tune", Tuning));
    for (i, (ix, name)) in [(Ix::swing_on, "Shuffles"), (Ix::write, "Write"), (Ix::vary, "Vary"), (Ix::every, "Fill every"), (Ix::last, "Last"), (Ix::cut, "Cut off")].into_iter().enumerate() {
        s = s.place(247.0 + 55.0 * i as f32, 388.0, c(ix, name, Value));
    }
    for (x, ix, name) in [
        (679.0, Ix::snare_tune, "Snare"), (742.0, Ix::hitom_tune, "Hi tom"), (804.0, Ix::midtom_tune, "Mid tom"), (866.0, Ix::lotom_tune, "Lo tom"),
        (928.0, Ix::hiconga_tune, "Hi conga"), (990.0, Ix::loconga_tune, "Lo conga"), (1054.0, Ix::hat_decay, "Hihat decay"),
    ] { s = s.place(x, 236.0, c(ix, name, Knob)) }
    for (i, (name, level, pan)) in [
        ("Bass", Ix::bass_level, Ix::bass_pan), ("Snare", Ix::snare_level, Ix::snare_pan), ("Side\nstick", Ix::side_level, Ix::side_pan),
        ("Hi\nhat", Ix::hat_level, Ix::hat_pan), ("Hi\ntom", Ix::hitom_level, Ix::hitom_pan), ("Mid\ntom", Ix::midtom_level, Ix::midtom_pan),
        ("Lo\ntom", Ix::lotom_level, Ix::lotom_pan), ("Ride", Ix::ride_level, Ix::ride_pan), ("Crash", Ix::crash_level, Ix::crash_pan),
        ("Ca-\nbasa", Ix::cabasa_level, Ix::cabasa_pan), ("Tamb", Ix::tamb_level, Ix::tamb_pan), ("Hi\ncga", Ix::hiconga_level, Ix::hiconga_pan),
        ("Lo\ncga", Ix::loconga_level, Ix::loconga_pan), ("Cow\nbell", Ix::cowbell_level, Ix::cowbell_pan), ("Claps", Ix::claps_level, Ix::claps_pan),
    ].into_iter().enumerate() {
        let x = 669.0 + 32.0 * i as f32;
        s = s.place(x, 349.5, c(pan, name, Centred)).place(x, 526.0, c(level, name, Slider(PLAIN, &[])));
    }
    s
}

/// The first few of an array, and nothing for the rest.
fn first<const N: usize, const M: usize>(some: [f32; N]) -> [f32; M] {
    std::array::from_fn(|i| some.get(i).copied().unwrap_or(0.0))
}

struct DrumL82;
impl Drums for DrumL82 {
    fn machine() -> &'static Machine { &sounds::MACHINE }
}

impl Instrument for DrumL82 {
    const NAME: &'static str = "Drum-L82";
    // from when it was called Drum-82; a project knows it by this
    const CLAP_ID: &'static str = "dev.dpvy.drum82";
    const DESCRIPTION: &'static str = "Sampled drums with a mixer, based on the LinnDrum";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bass_level as usize, Ix::snare_level as usize, Ix::hat_level as usize, Ix::claps_level as usize, Ix::hitom_level as usize,
        Ix::midtom_level as usize, Ix::lotom_level as usize, Ix::crash_level as usize, Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        Ix::snare_tune as usize, Ix::hitom_tune as usize, Ix::midtom_tune as usize, Ix::lotom_tune as usize, Ix::hiconga_tune as usize,
        Ix::loconga_tune as usize, Ix::hat_decay as usize, Ix::others_tune as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &[
        "Bass", "Snare", "Sidestick", "Hihat", "Hi Tom", "Mid Tom", "Lo Tom", "Ride", "Crash", "Claps", "Cabasa", "Tambourine", "Cowbell", "Congas",
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize];
    type Params = SynthParams;
    type Engine = Kit<Self>;

    fn panel() -> Panel {
        let rows = (0..PARTS).map(|part| {
            (0..Rows::IDS.len()).fold(Section::new("", PLAIN, vec![]).at(0.0, 690.0, 1240.0, 348.0), |s, row| {
                s.place(590.5, 738.0 + 17.0 * (row as f32 + 0.5), Control { index: Rows::at(part, row), label: "", kind: Kind::Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        Panel { name: "Drum-L82", tagline: "Drum machine", size: (1240, 690), style: machine(&PANEL), rows: vec![std::iter::once(controls()).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let s = Settings::read(read);
        Patch {
            level: [s.bass_level, s.snare_level, s.side_level, s.hat_level, s.hitom_level, s.midtom_level, s.lotom_level, s.ride_level, s.crash_level, s.cabasa_level, s.tamb_level, s.hiconga_level, s.loconga_level, s.cowbell_level, s.claps_level],
            pan: [s.bass_pan, s.snare_pan, s.side_pan, s.hat_pan, s.hitom_pan, s.midtom_pan, s.lotom_pan, s.ride_pan, s.crash_pan, s.cabasa_pan, s.tamb_pan, s.hiconga_pan, s.loconga_pan, s.cowbell_pan, s.claps_pan],
            tune: first([s.snare_tune, s.hitom_tune, s.midtom_tune, s.lotom_tune, s.hiconga_tune, s.loconga_tune, s.others_tune]),
            hat_decay: s.hat_decay,
            chip: s.snare_chip,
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

synth_plugin::export!(DrumL82);

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::prelude::Params;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumL82>::check_panel_and_presets();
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
        assert_eq!((PANEL.drums.len(), PANEL.rows.len()), (23, Rows::IDS.len()));
        assert!(sounds.iter().all(|s| s.out < DrumL82::OUTPUTS.len()));
    }
}
