//! Drum-79, a drum machine based on the Korg KR-55: parameters, the panel's layout, and the glue between host, hardware and voice.

mod beat;
pub mod kit;
mod voice;

use beat::{Bar, ROWS, Time};
use kit::{DRUMS, Drum, Sound};
use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::accent::audio_taper;
use synth_panel::{Buttons, Color32, Control, Kind, Panel, Rocker, Section, buttoned};
use synth_plugin::{Instrument, controls::*};
use voice::{OWN, Patch, Plays, Skins, Vary, Voice, key_of};

synth_plugin::params!(
    bass, snare, cymbal, hats, toms, rim,
    rhythm, variation, swing, swing_all, tempo, volume, fill, run,
    bd_tune, sd_tune, lt_tune, ht_tune, rs_tune, cb_tune, cl_tune, cy_tune,
    bd_decay, sd_decay, lt_decay, ht_decay, rs_decay, cb_decay, cl_decay, cy_decay, oh_decay, ch_decay,
    bd_level, sd_level, lt_level, ht_level, rs_level, cb_level, cl_level, cy_level, oh_level, ch_level,
    plays, time, every, start, skins, outputs, touch, accent,
    write, vary, scale, last,
    ac_1, bd_1, sd_1, lt_1, ht_1, rs_1, cb_1, cl_1, cy_1, oh_1, ch_1,
    ac_2, bd_2, sd_2, lt_2, ht_2, rs_2, cb_2, cl_2, cy_2, oh_2, ch_2,
    ac_3, bd_3, sd_3, lt_3, ht_3, rs_3, cb_3, cl_3, cy_3, oh_3, ch_3,
);

#[derive(Params)]
struct SynthParams {
    #[id = "bass"] bass: FloatParam,
    #[id = "snare"] snare: FloatParam,
    #[id = "cymbal"] cymbal: FloatParam,
    #[id = "hats"] hats: FloatParam,
    #[id = "toms"] toms: FloatParam,
    #[id = "rim"] rim: FloatParam,
    #[id = "rhythm"] rhythm: IntParam,
    #[id = "variation"] variation: IntParam,
    #[id = "swing"] swing: FloatParam,
    #[id = "swing_all"] swing_all: IntParam,
    #[id = "tempo"] tempo: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "fill"] fill: IntParam,
    #[id = "run"] run: IntParam,
    #[id = "bd_tune"] bd_tune: FloatParam,
    #[id = "sd_tune"] sd_tune: FloatParam,
    #[id = "lt_tune"] lt_tune: FloatParam,
    #[id = "ht_tune"] ht_tune: FloatParam,
    #[id = "rs_tune"] rs_tune: FloatParam,
    #[id = "cb_tune"] cb_tune: FloatParam,
    #[id = "cl_tune"] cl_tune: FloatParam,
    #[id = "cy_tune"] cy_tune: FloatParam,
    #[id = "bd_decay"] bd_decay: FloatParam,
    #[id = "sd_decay"] sd_decay: FloatParam,
    #[id = "lt_decay"] lt_decay: FloatParam,
    #[id = "ht_decay"] ht_decay: FloatParam,
    #[id = "rs_decay"] rs_decay: FloatParam,
    #[id = "cb_decay"] cb_decay: FloatParam,
    #[id = "cl_decay"] cl_decay: FloatParam,
    #[id = "cy_decay"] cy_decay: FloatParam,
    #[id = "oh_decay"] oh_decay: FloatParam,
    #[id = "ch_decay"] ch_decay: FloatParam,
    #[id = "bd_level"] bd_level: FloatParam,
    #[id = "sd_level"] sd_level: FloatParam,
    #[id = "lt_level"] lt_level: FloatParam,
    #[id = "ht_level"] ht_level: FloatParam,
    #[id = "rs_level"] rs_level: FloatParam,
    #[id = "cb_level"] cb_level: FloatParam,
    #[id = "cl_level"] cl_level: FloatParam,
    #[id = "cy_level"] cy_level: FloatParam,
    #[id = "oh_level"] oh_level: FloatParam,
    #[id = "ch_level"] ch_level: FloatParam,
    #[id = "plays"] plays: IntParam,
    #[id = "time"] time: IntParam,
    #[id = "every"] every: IntParam,
    #[id = "start"] start: IntParam,
    #[id = "skins"] skins: IntParam,
    #[id = "outputs"] outputs: IntParam,
    #[id = "touch"] touch: IntParam,
    #[id = "accent"] accent: FloatParam,
    #[id = "write"] write: IntParam,
    #[id = "vary"] vary: IntParam,
    #[id = "scale"] scale: IntParam,
    #[id = "last"] last: IntParam,
    #[nested(array, group = "Steps")] parts: [PartParams; OWN],
}
/// The rows of an own pattern. Ids get its number: `bd_1` is A's bass drum, `_2` is B's and `_3` the fill's.
#[derive(Params)]
struct PartParams {
    #[id = "ac"] ac: IntParam,
    #[id = "bd"] bd: IntParam,
    #[id = "sd"] sd: IntParam,
    #[id = "lt"] lt: IntParam,
    #[id = "ht"] ht: IntParam,
    #[id = "rs"] rs: IntParam,
    #[id = "cb"] cb: IntParam,
    #[id = "cl"] cl: IntParam,
    #[id = "cy"] cy: IntParam,
    #[id = "oh"] oh: IntParam,
    #[id = "ch"] ch: IntParam,
}

const STEPS: usize = 16;
const TIMES: &[&str] = &["Own", "3/4", "12/8", "5/4"];
const EVERY: &[&str] = &["Off", "16", "8", "4", "2"];
const VARIES: &[&str] = &["A", "A and B", "B"];
/// How long an own step is, as a note of the song and in beats.
const SCALES: &[&str] = &["1/8T", "1/16T", "1/16", "1/32"];
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
const PART_NAMES: [&str; OWN] = ["Steps A", "Steps B", "Steps Fill"];
/// With SWING up, the first two of every four steps last six times as long as the others.
const SWING: f64 = 6.0 / 7.0 - 0.5;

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
        let volume = |name: &str, start| amount(&format!("{name} Volume"), start);
        let tune = |name: &str| amount(&format!("{name} Tune"), 0.5);
        let decay = |name: &str| amount(&format!("{name} Decay"), 0.5);
        let level = |name: &str| amount(&format!("{name} Level"), 0.5);
        static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
        let names = NAMES.get_or_init(|| beat::groups().iter().map(|g| g.name).collect());
        Self {
            // the cymbal and the hi-hats as far below the rest as in the recorded unit
            bass: volume("Bass Drum", 1.0), snare: volume("Snare Drum", 1.0), cymbal: volume("Cymbal", 0.7), hats: volume("Hi-Hat", 0.9), toms: volume("Tom and Conga", 1.0),
            rim: volume("Rim Shot, Cow Bell, Claves", 1.0),
            rhythm: choice("Rhythm", 4, names), variation: choice("Variation", 0, &["A", "B", "C"]),
            swing: amount("Swing", 0.35), swing_all: choice("Swing Beat", 0, &["Swing Only", "All Rhythms"]),
            tempo: FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)),
            volume: amount("Volume", 0.85),
            fill: button("Intro/Fill In", false), run: button("Run", false),
            bd_tune: tune("Bass Drum"), sd_tune: tune("Snare Drum"), lt_tune: tune("Low Tom"), ht_tune: tune("High Tom"), rs_tune: tune("Rim Shot"),
            cb_tune: tune("Cow Bell"), cl_tune: tune("Claves"), cy_tune: tune("Cymbal and Hi-Hat"),
            bd_decay: decay("Bass Drum"), sd_decay: decay("Snare Drum"), lt_decay: decay("Low Tom"), ht_decay: decay("High Tom"), rs_decay: decay("Rim Shot"),
            cb_decay: decay("Cow Bell"), cl_decay: decay("Claves"), cy_decay: decay("Cymbal"), oh_decay: decay("Open Hi-Hat"), ch_decay: decay("Closed Hi-Hat"),
            bd_level: level("Bass Drum"), sd_level: level("Snare Drum"), lt_level: level("Low Tom"), ht_level: level("High Tom"), rs_level: level("Rim Shot"),
            cb_level: level("Cow Bell"), cl_level: level("Claves"), cy_level: level("Cymbal"), oh_level: level("Open Hi-Hat"), ch_level: level("Closed Hi-Hat"),
            plays: choice("Plays", 0, &["Rhythm", "Own Steps"]),
            time: choice("Time", 0, TIMES),
            every: choice("Auto Fill", 0, EVERY),
            start: choice("Start", 0, &["Button", "Song"]),
            skins: choice("Toms", 0, &["By Rhythm", "Toms", "Congas"]),
            outputs: choice("Outputs", 0, &["Mix", "Apart"]),
            touch: choice("Key Touch", 0, &["Off", "On"]),
            accent: amount("Accent", 0.5),
            write: choice("Write", 0, &PART_NAMES),
            vary: choice("Steps Variation", 0, VARIES),
            scale: choice("Step", 2, SCALES),
            last: IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }),
            parts: PART_NAMES.map(|part| {
                let r = |name: &str| row(part, name);
                PartParams {
                    ac: r("Accent"), bd: r("Bass Drum"), sd: r("Snare Drum"), lt: r("Low Tom"), ht: r("High Tom"), rs: r("Rim Shot"), cb: r("Cow Bell"),
                    cl: r("Claves"), cy: r("Cymbal"), oh: r("Open Hi-Hat"), ch: r("Closed Hi-Hat"),
                }
            }),
        }
    }
}

/// How the panel's buttons and its editor reach the rhythms and the own steps.
static BUTTONS: Buttons = Buttons {
    open: 1008,
    rhythm: Ix::rhythm as usize, variation: Ix::variation as usize, plays: Ix::plays as usize, skins: Ix::skins as usize,
    names: |group, variation| beat::groups()[group].names[variation],
    congas: |group| beat::groups()[group].congas,
    parts: [Ix::ac_1 as usize, Ix::ac_2 as usize, Ix::ac_3 as usize],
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

struct Drum79;

impl Instrument for Drum79 {
    const NAME: &'static str = "Drum-79";
    const CLAP_ID: &'static str = "dev.dpvy.drum79";
    const DESCRIPTION: &'static str = "Drum machine with rhythms of its own, based on the Korg KR-55";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::bass as usize, Ix::snare as usize, Ix::cymbal as usize, Ix::hats as usize, Ix::toms as usize, Ix::rim as usize, Ix::swing as usize,
        Ix::accent as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::bd_tune as usize, Ix::bd_decay as usize, Ix::sd_tune as usize, Ix::sd_decay as usize, Ix::cy_tune as usize, Ix::cy_decay as usize,
        Ix::oh_decay as usize, Ix::ch_decay as usize,
    ];
    const OUTPUTS: &'static [&'static str] = &[
        "Bass Drum", "Snare Drum", "Low Tom", "High Tom", "Rim Shot", "Cow Bell", "Claves", "Cymbal", "Open Hi-Hat", "Closed Hi-Hat",
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize, Ix::touch as usize];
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
            .place(966.0, Y[2], c(Ix::accent, "Accent", Knob));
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
        Panel { name: "Drum-79", tagline: "Rhythm box", size: (1200, 720), style: buttoned(&BUTTONS), rows: vec![std::iter::once(s).chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let rows: [Bar; OWN] = BUTTONS.parts.map(|first| std::array::from_fn(|row| read(first + row) as u32));
        let mut v = |i: Ix| read(i as usize);
        let mut sound = Sound::default();
        // in the kit's order, which has the toms and the rim shot before the metal
        for (b, i) in sound.balance.iter_mut().zip([Ix::bass, Ix::snare, Ix::toms, Ix::rim, Ix::cymbal, Ix::hats]) { *b = audio_taper(v(i)) }
        for (t, i) in sound.tune.iter_mut().zip([Ix::bd_tune, Ix::sd_tune, Ix::lt_tune, Ix::ht_tune, Ix::rs_tune, Ix::cb_tune, Ix::cl_tune, Ix::cy_tune]) { *t = v(i) }
        for (d, i) in sound.decay.iter_mut().zip([
            Ix::bd_decay, Ix::sd_decay, Ix::lt_decay, Ix::ht_decay, Ix::rs_decay, Ix::cb_decay, Ix::cl_decay, Ix::cy_decay, Ix::oh_decay, Ix::ch_decay,
        ]) { *d = v(i) }
        let level = [
            Ix::bd_level, Ix::sd_level, Ix::lt_level, Ix::ht_level, Ix::rs_level, Ix::cb_level, Ix::cl_level, Ix::cy_level, Ix::oh_level, Ix::ch_level,
        ].map(|i| { let x = v(i); if x < 0.5 { 4.0 * x * x } else { 2.0 * x } });
        let at = |x: f32, top: usize| (x.round().max(0.0) as usize).min(top);
        Patch {
            sound, level,
            accent: v(Ix::accent),
            touch: v(Ix::touch) > 0.5,
            volume: v(Ix::volume),
            tempo: v(Ix::tempo),
            run: v(Ix::run) > 0.5,
            with_song: v(Ix::start) > 0.5,
            fill: v(Ix::fill) > 0.5,
            every: [0, 16, 8, 4, 2][at(v(Ix::every), 4)],
            swing: 0.5 + SWING * v(Ix::swing) as f64,
            swing_all: v(Ix::swing_all) > 0.5,
            plays: if v(Ix::plays) > 0.5 {
                Plays::Own { rows, len: at(v(Ix::last), STEPS).max(1), beats: BEATS[at(v(Ix::scale), 3)], vary: [Vary::A, Vary::Turns, Vary::B][at(v(Ix::vary), 2)] }
            } else {
                Plays::Rhythm { group: at(v(Ix::rhythm), 15), variation: at(v(Ix::variation), 2), time: [Time::Own, Time::Waltz, Time::Ballad, Time::Five][at(v(Ix::time), 3)] }
            },
            skins: [Skins::ByRhythm, Skins::Toms, Skins::Congas][at(v(Ix::skins), 2)],
            apart: v(Ix::outputs) > 0.5,
        }
    }
}

synth_plugin::export!(Drum79);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Drum79>::check_panel_and_presets();
    }

    #[test]
    fn a_row_reads_as_it_is_written() {
        let r = row("A", "Bass Drum");
        for v in [0, 1, 0x8000, 0x1111, 0xffff] {
            let t = r.normalized_value_to_string(r.preview_normalized(v), false);
            assert_eq!((t.len(), r.string_to_normalized_value(&t).map(|n| r.preview_plain(n))), (16, Some(v)), "{t}");
        }
        for bad in ["17", "x...x...x...x...x", "xyz"] { assert_eq!(r.string_to_normalized_value(bad), None, "{bad}") }
    }
}
