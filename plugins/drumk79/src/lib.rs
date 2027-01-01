//! Drum-K79, a drum machine based on the Korg KR-55: parameters, the panel's layout, and the glue between host, hardware and voice.

mod beat;
pub mod kit;
mod voice;

use beat::{Bar, ROWS, Time};
use kit::{DRUMS, Drum, Sound};
use nih_plug::prelude::*;
use synth_dsp::taper::audio_taper;
use synth_panel::{Buttons, Color32, Control, Kind, Panel, Rocker, Section, buttoned};
use synth_plugin::{Instrument, settings::*};
use voice::{OWN, Patch, Plays, Skins, Vary, Voice, key_of};

const EVERY: &[&str] = &["Off", "16", "8", "4", "2"];
/// How long an own step is, as a note of the song and in beats.
const SCALES: &[&str] = &["1/8T", "1/16T", "1/16", "1/32"];
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
const PART_NAMES: [&str; OWN] = ["Steps A", "Steps B", "Steps Fill"];
/// With SWING up, the first two of every four steps last six times as long as the others.
const SWING: f64 = 6.0 / 7.0 - 0.5;

/// How loud a drum of the original's six knobs is.
fn volume(drum: &str, default: f32) -> Setting<f32> {
    amount(&format!("{drum} Volume"), default)
}
/// One that it lacks: in the middle, a drum is as it was.
fn knob(drum: &str, what: &str) -> Setting<f32> {
    amount(&format!("{drum} {what}"), 0.5)
}
fn rhythms() -> &'static [&'static str] {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| beat::groups().iter().map(|g| g.name).collect())
}

impl Position for Vary {
    const ALL: &'static [Self] = &[Self::A, Self::Turns, Self::B];
}
impl Position for Skins {
    const ALL: &'static [Self] = &[Self::ByRhythm, Self::Toms, Self::Congas];
}
impl Position for Time {
    const ALL: &'static [Self] = &[Self::Own, Self::Waltz, Self::Ballad, Self::Five];
}

synth_plugin::settings! {
    struct Controls {
        // the cymbal and the hi-hats as far below the rest as in the recorded unit
        bass: f32 = volume("Bass Drum", 1.0),
        snare: f32 = volume("Snare Drum", 1.0),
        cymbal: f32 = volume("Cymbal", 0.7),
        hats: f32 = volume("Hi-Hat", 0.9),
        toms: f32 = volume("Tom and Conga", 1.0),
        rim: f32 = volume("Rim Shot, Cow Bell, Claves", 1.0),
        rhythm: usize = pick("Rhythm", 4, rhythms()),
        variation: usize = pick("Variation", 0, &["A", "B", "C"]),
        swing: f32 = amount("Swing", 0.35),
        swing_all: bool = either("Swing Beat", false, &["Swing Only", "All Rhythms"]),
        tempo: f32 = FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        volume: f32 = amount("Volume", 0.85),
        fill: bool = button("Intro/Fill In", false),
        run: bool = button("Run", false),
        bd_tune: f32 = knob("Bass Drum", "Tune"), sd_tune: f32 = knob("Snare Drum", "Tune"), lt_tune: f32 = knob("Low Tom", "Tune"),
        ht_tune: f32 = knob("High Tom", "Tune"), rs_tune: f32 = knob("Rim Shot", "Tune"), cb_tune: f32 = knob("Cow Bell", "Tune"),
        cl_tune: f32 = knob("Claves", "Tune"), cy_tune: f32 = knob("Cymbal and Hi-Hat", "Tune"),
        bd_decay: f32 = knob("Bass Drum", "Decay"), sd_decay: f32 = knob("Snare Drum", "Decay"), lt_decay: f32 = knob("Low Tom", "Decay"),
        ht_decay: f32 = knob("High Tom", "Decay"), rs_decay: f32 = knob("Rim Shot", "Decay"), cb_decay: f32 = knob("Cow Bell", "Decay"),
        cl_decay: f32 = knob("Claves", "Decay"), cy_decay: f32 = knob("Cymbal", "Decay"), oh_decay: f32 = knob("Open Hi-Hat", "Decay"),
        ch_decay: f32 = knob("Closed Hi-Hat", "Decay"),
        bd_level: f32 = knob("Bass Drum", "Level"), sd_level: f32 = knob("Snare Drum", "Level"), lt_level: f32 = knob("Low Tom", "Level"),
        ht_level: f32 = knob("High Tom", "Level"), rs_level: f32 = knob("Rim Shot", "Level"), cb_level: f32 = knob("Cow Bell", "Level"),
        cl_level: f32 = knob("Claves", "Level"), cy_level: f32 = knob("Cymbal", "Level"), oh_level: f32 = knob("Open Hi-Hat", "Level"),
        ch_level: f32 = knob("Closed Hi-Hat", "Level"),
        plays: bool = either("Plays", false, &["Rhythm", "Own Steps"]),
        time: Time = choice("Time", Time::Own, &["Own", "3/4", "12/8", "5/4"]),
        every: usize = pick("Auto Fill", 0, EVERY),
        start: bool = either("Start", false, &["Button", "Song"]),
        skins: Skins = choice("Toms", Skins::ByRhythm, &["By Rhythm", "Toms", "Congas"]),
        outputs: bool = either("Outputs", false, &["Mix", "Apart"]),
        touch: bool = either("Key Touch", false, &["Off", "On"]),
        accent: f32 = amount("Accent", 0.5),
        write: usize = pick("Write", 0, &PART_NAMES),
        vary: Vary = choice("Steps Variation", Vary::A, &["A", "A and B", "B"]),
        scale: usize = pick("Step", 2, SCALES),
        last: usize = IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into(),
        quality: bool = either("Quality", false, &["Normal", "Fine"]),
    }
    with { rows: [Bar; OWN] = rows }
    for { 1: "Steps A" in "Steps 1", 2: "Steps B" in "Steps 2", 3: "Steps Fill" in "Steps 3" }
    struct Rows(part) {
        ac: usize = row(part, "Accent"), bd: usize = row(part, "Bass Drum"), sd: usize = row(part, "Snare Drum"), lt: usize = row(part, "Low Tom"),
        ht: usize = row(part, "High Tom"), rs: usize = row(part, "Rim Shot"), cb: usize = row(part, "Cow Bell"), cl: usize = row(part, "Claves"),
        cy: usize = row(part, "Cymbal"), oh: usize = row(part, "Open Hi-Hat"), ch: usize = row(part, "Closed Hi-Hat"),
    }
}
/// The rows of each pattern: its accents, and then the drums in the kit's order.
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [Bar; OWN] {
    std::array::from_fn(|part| std::array::from_fn(|i| read(Rows::at(part, i)) as u32))
}
const _: () = assert!(Rows::IDS.len() == ROWS);

/// How the panel's buttons and its editor reach the rhythms and the own steps.
static BUTTONS: Buttons = Buttons {
    open: 1008,
    rhythm: Ix::rhythm as usize, variation: Ix::variation as usize, plays: Ix::plays as usize, skins: Ix::skins as usize,
    names: |group, variation| beat::groups()[group].names[variation],
    congas: |group| beat::groups()[group].congas,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
    part_names: PART_NAMES,
    write: Ix::write as usize, last: Ix::last as usize,
    rows: ["Accent", "Bass Drum", "Snare Drum", "Low Tom", "High Tom", "Rim Shot", "Cow Bell", "Claves", "Cymbal", "Open Hi-Hat", "Closed Hi-Hat"],
    keys: {
        let mut keys = [(0, 0); DRUMS];
        let mut i = 0;
        while i < DRUMS {
            keys[i] = (key_of(Drum::ALL[i], false), key_of(Drum::ALL[i], true));
            i += 1;
        }
        keys
    },
};

struct DrumK79;

impl Instrument for DrumK79 {
    const NAME: &'static str = "Drum-K79";
    const CLAP_ID: &'static str = "dev.dpvy.drum79";
    const DESCRIPTION: &'static str = "Drum machine with 48 rhythms, based on the Korg KR-55";
    const IDS: &'static [&'static str] = IDS;
    const ADDED: &'static [&'static str] = &["fx_pitch", "fx_pitch_left", "fx_pitch_right", "fx_pitch_delay", "fx_pitch_repeats", "fx_pitch_mix", "quality"];
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bass as usize, Ix::snare as usize, Ix::cymbal as usize, Ix::hats as usize, Ix::toms as usize, Ix::rim as usize, Ix::swing as usize,
        Ix::accent as usize, Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        Ix::bd_tune as usize, Ix::bd_decay as usize, Ix::sd_tune as usize, Ix::sd_decay as usize, Ix::cy_tune as usize, Ix::cy_decay as usize,
        Ix::oh_decay as usize, Ix::ch_decay as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &[
        "Bass Drum", "Snare Drum", "Low Tom", "High Tom", "Rim Shot", "Cow Bell", "Claves", "Cymbal", "Open Hi-Hat", "Closed Hi-Hat",
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize, Ix::touch as usize, Ix::quality as usize];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{Cap, Dial, Knob, Pad, Set, Silver, Slide, Steps, Switch, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let cream = Color32::from_rgb(0xf0, 0xe8, 0xc4);
        static SWING: Rocker = Rocker { colour: Color32::BLACK, upright: true, ends: ["Swing only", "All rhythms"], first_is_on: false };
        let mut s = Section::new("", cream, vec![]).at(0.0, 0.0, 1200.0, 720.0);
        // on the face: the original's controls
        for (i, (ix, label)) in [
            (Ix::bass, "Bass drum"), (Ix::snare, "Snare drum"), (Ix::cymbal, "Cymbal"), (Ix::hats, "Hi-hat"), (Ix::toms, "Tomtom\nConga"), (Ix::rim, "Rim shot\nCow bell\nClaves"),
        ].into_iter().enumerate() { s = s.place(122.0 + 88.0 * i as f32, 338.0, c(ix, label, Silver(false))) }
        s = s.place(318.0, 535.0, c(Ix::rhythm, "Rhythm", Set(&[])))
            .place(618.0, 535.0, c(Ix::variation, "Variation", Switch(&["A", "B", "C"])))
            .place(728.0, 492.0, c(Ix::swing, "Swing beat", Dial(&[])))
            .place(728.0, 606.0, c(Ix::swing_all, "", Kind::Rocker(&SWING)))
            .place(882.0, 492.0, c(Ix::tempo, "Tempo", Dial(&[(0.0, "0"), (0.1, "1"), (0.2, "2"), (0.3, "3"), (0.4, "4"), (0.5, "5"), (0.6, "6"), (0.7, "7"), (0.8, "8"), (0.9, "9"), (1.0, "10")])))
            .place(1044.0, 492.0, c(Ix::volume, "Volume", Silver(true)))
            .place(882.0, 620.0, c(Ix::fill, "Intro/fill in", Pad(Color32::BLACK)))
            .place(1044.0, 620.0, c(Ix::run, "Start/stop", Cap(cream)))
            .light(934.0, 430.0);
        // on the lid: what it lacks
        for (row, ixs) in [
            [Some(Ix::bd_tune), Some(Ix::sd_tune), Some(Ix::lt_tune), Some(Ix::ht_tune), Some(Ix::rs_tune), Some(Ix::cb_tune), Some(Ix::cl_tune), Some(Ix::cy_tune), None, None],
            [Ix::bd_decay, Ix::sd_decay, Ix::lt_decay, Ix::ht_decay, Ix::rs_decay, Ix::cb_decay, Ix::cl_decay, Ix::cy_decay, Ix::oh_decay, Ix::ch_decay].map(Some),
            [Ix::bd_level, Ix::sd_level, Ix::lt_level, Ix::ht_level, Ix::rs_level, Ix::cb_level, Ix::cl_level, Ix::cy_level, Ix::oh_level, Ix::ch_level].map(Some),
        ].into_iter().enumerate() {
            for (i, ix) in ixs.into_iter().enumerate() {
                if let Some(ix) = ix { s = s.place(150.0 + 66.0 * i as f32, 114.0 + 58.0 * row as f32, c(ix, "", Knob)) }
            }
        }
        const Y: [f32; 3] = [100.0, 164.0, 228.0];
        s = s.place(852.0, Y[0], c(Ix::plays, "Plays", Slide(&[("Rhythm", 0), ("Steps", 1)])))
            .place(966.0, Y[0], c(Ix::time, "Time", Slide(&[("Own", 0), ("3/4", 1), ("12/8", 2), ("5/4", 3)])))
            .place(1088.0, Y[0], c(Ix::every, "Auto fill", Slide(&[("Off", 0), ("16", 1), ("8", 2), ("4", 3), ("2", 4)])))
            .place(852.0, Y[1], c(Ix::start, "Start by", Slide(&[("Button", 0), ("Song", 1)])))
            .place(966.0, Y[1], c(Ix::skins, "Toms", Slide(&[("Auto", 0), ("Tom", 1), ("Conga", 2)])))
            .place(1088.0, Y[1], c(Ix::outputs, "Outputs", Slide(&[("Mix", 0), ("Apart", 1)])))
            .place(852.0, Y[2], c(Ix::touch, "Key touch", Slide(&[("Off", 0), ("On", 1)])))
            .place(966.0, Y[2], c(Ix::accent, "Accent", Knob))
            .place(1088.0, Y[2], c(Ix::quality, "Quality", Slide(&[("Normal", 0), ("Fine", 1)])));
        // in the drawer: steps of one's own
        s = s.place(150.0, 760.0, c(Ix::write, "Write", Slide(&[("A", 0), ("B", 1), ("Fill", 2)])))
            .place(420.0, 760.0, c(Ix::vary, "Play", Slide(&[("A", 0), ("AB", 1), ("B", 2)])))
            .place(560.0, 760.0, c(Ix::scale, "A step is", Slide(&[("1/8T", 0), ("1/16T", 1), ("1/16", 2), ("1/32", 3)])))
            .place(690.0, 762.0, c(Ix::last, "Last step", Value));
        let rows = (0..OWN).map(|part| {
            (0..ROWS).fold(Section::new("", cream, vec![]).at(0.0, 720.0, 1200.0, 288.0), |s, row| {
                s.place(639.8, 814.0 + 17.0 * (row as f32 + 0.5), Control { index: BUTTONS.parts[part] + row, label: "", kind: Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        Panel { name: "Drum-K79", tagline: "Rhythm box", size: (1200, 720), style: buttoned(&BUTTONS), rows: vec![std::iter::once(s).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let sound = Sound {
            // in the kit's order, which has the toms and the rim shot before the metal
            balance: [c.bass, c.snare, c.toms, c.rim, c.cymbal, c.hats].map(audio_taper),
            // the hi-hats go by the cymbal's
            tune: [c.bd_tune, c.sd_tune, c.lt_tune, c.ht_tune, c.rs_tune, c.cb_tune, c.cl_tune, c.cy_tune, 0.5, 0.5],
            decay: [c.bd_decay, c.sd_decay, c.lt_decay, c.ht_decay, c.rs_decay, c.cb_decay, c.cl_decay, c.cy_decay, c.oh_decay, c.ch_decay],
            ..Sound::default()
        };
        let level = [c.bd_level, c.sd_level, c.lt_level, c.ht_level, c.rs_level, c.cb_level, c.cl_level, c.cy_level, c.oh_level, c.ch_level];
        Patch {
            sound,
            level: level.map(|x| if x < 0.5 { 4.0 * x * x } else { 2.0 * x }),
            accent: c.accent,
            touch: c.touch,
            volume: c.volume,
            tempo: c.tempo,
            run: c.run,
            with_song: c.start,
            fill: c.fill,
            every: [0, 16, 8, 4, 2][c.every.min(4)],
            swing: 0.5 + SWING * c.swing as f64,
            swing_all: c.swing_all,
            plays: if c.plays {
                Plays::Own { rows: c.rows, len: c.last.clamp(1, STEPS), beats: BEATS[c.scale.min(3)], vary: c.vary }
            } else {
                Plays::Rhythm { group: c.rhythm.min(15), variation: c.variation.min(2), time: c.time }
            },
            skins: c.skins,
            apart: c.outputs,
            fine: c.quality,
        }
    }
}

synth_plugin::export!(DrumK79);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumK79>::check_panel_and_presets();
    }
    #[test]
    fn every_patch_stays_in_numbers_at_every_rate() {
        synth_plugin::Synth::<DrumK79>::check_rates();
    }
}
