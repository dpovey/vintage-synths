//! Drum-82, two sampled drum machines in one, based on the Oberheim DMX and the LinnDrum: parameters, both panels' layout, and the glue between host,
//! hardware and voice. What the machines hold is in `sounds.rs`.

mod circuit;
mod sounds;
mod voice;

use nih_plug::prelude::*;
use sounds::{DRUMS, OUTPUTS, STRIPS, TUNES};
use std::sync::Arc;
use synth_dsp::rhythm::{Rhythm, Vary};
use synth_panel::{Color32, Control, Drum, Kind, Machines, Panel, Section, machines};
use synth_plugin::{Instrument, Sides, settings::*};
use voice::{Kit, PARTS, Patch, ROWS, Side};

const STEPS: usize = 16;
const SCALES: &[&str] = &["1/8T", "1/16T", "1/16", "1/32"];
/// How long a step is, in beats.
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
/// The DMX's six, as it shows them, and how many of its 48 ticks to a beat the first of two notes gets of theirs.
const SWINGS: &[&str] = &["50%", "54%", "58%", "62%", "66%", "71%"];
const TICKS: [f64; 6] = [24.0, 26.0, 28.0, 30.0, 32.0, 34.0];
const EVERY: &[&str] = &["Off", "16", "12", "8", "4", "2"];
const PART_NAMES: [&str; PARTS] = ["Pattern A", "Pattern B", "Fill"];

/// A drum's volume. They start as a mix, with drums and claps in front.
fn level(drum: &str, default: f32) -> Setting<f32> {
    amount(&format!("{drum} Level"), default)
}
/// How far its clock is from where the sound was made, in semitones.
fn tune(drum: &str) -> Setting<f32> {
    FloatParam::new(format!("{drum} Tune"), 0.0, FloatRange::Linear { min: -12.0, max: 12.0 })
        .with_unit(" st")
        .with_value_to_string(Arc::new(|v| format!("{:+.1}", if v.abs() < 0.05 { 0.0 } else { v })))
        .into()
}
/// From -1, left, to 1.
fn pan(drum: &str, default: f32) -> Setting<f32> {
    FloatParam::new(format!("{drum} Pan"), default, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| match (v * 100.0).round() {
            0.0 => "Centre".into(),
            v if v < 0.0 => format!("L {}", -v),
            v => format!("R {v}"),
        }))
        .with_string_to_value(Arc::new(|t| {
            let t = t.trim().to_uppercase();
            let (sign, n) = match t.split_at_checked(1)? { ("C", _) => return Some(0.0), ("L", n) => (-0.01, n), ("R", n) => (0.01, n), _ => (0.01, t.as_str()) };
            Some(sign * n.trim().parse::<f32>().ok()?)
        }))
        .into()
}
/// A row of a pattern, as text `x..x`. Its bit 0 is step 1.
fn row(part: &str, name: &str) -> Setting<usize> {
    IntParam::new(format!("{part} {name}"), 0, IntRange::Linear { min: 0, max: (1 << STEPS) - 1 })
        .with_value_to_string(Arc::new(|v| (0..STEPS).map(|i| if v >> i & 1 == 1 { 'x' } else { '.' }).collect()))
        .with_string_to_value(Arc::new(|t| {
            let t = t.trim();
            (t.len() <= STEPS && t.bytes().all(|c| matches!(c, b'x' | b'X' | b'.' | b'-')))
                .then(|| t.bytes().enumerate().map(|(i, c)| (matches!(c, b'x' | b'X') as i32) << i).sum())
        }))
        .into()
}
fn tempo() -> Setting<f32> {
    FloatParam::new("Tempo", 112.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into()
}
fn last() -> Setting<usize> {
    IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into()
}

synth_plugin::settings! {
    struct Settings {
        // what both machines share
        machine: usize = pick("Machine", 0, &["1", "2"]),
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

        // machine 1: ten cards. The pans start where the DMX's resistors put them
        m1_bass_level: f32 = level("1 Bass", 0.8), m1_bass_tune: f32 = tune("1 Bass"), m1_bass_pan: f32 = pan("1 Bass", 0.0),
        m1_snare_level: f32 = level("1 Snare", 0.78), m1_snare_tune: f32 = tune("1 Snare"), m1_snare_pan: f32 = pan("1 Snare", -0.5),
        m1_hat_level: f32 = level("1 Hi-Hat", 0.62), m1_hat_tune: f32 = tune("1 Hi-Hat"), m1_hat_pan: f32 = pan("1 Hi-Hat", 0.5),
        m1_toms1_level: f32 = level("1 Toms 1-3", 0.7), m1_toms1_tune: f32 = tune("1 Toms 1-3"), m1_toms1_pan: f32 = pan("1 Toms 1-3", -0.91),
        m1_toms2_level: f32 = level("1 Toms 4-6", 0.7), m1_toms2_tune: f32 = tune("1 Toms 4-6"), m1_toms2_pan: f32 = pan("1 Toms 4-6", 0.91),
        m1_cymbal_level: f32 = level("1 Cymbal", 0.55), m1_cymbal_tune: f32 = tune("1 Cymbal"), m1_cymbal_pan: f32 = pan("1 Cymbal", -0.5),
        m1_perc1_level: f32 = level("1 Perc 1", 0.6), m1_perc1_tune: f32 = tune("1 Perc 1"), m1_perc1_pan: f32 = pan("1 Perc 1", -0.91),
        m1_perc2_level: f32 = level("1 Perc 2", 0.72), m1_perc2_tune: f32 = tune("1 Perc 2"), m1_perc2_pan: f32 = pan("1 Perc 2", 0.91),
        m1_perc3_level: f32 = level("1 Perc 3", 0.5), m1_perc3_tune: f32 = tune("1 Perc 3"), m1_perc3_pan: f32 = pan("1 Perc 3", -0.5),
        m1_perc4_level: f32 = level("1 Perc 4", 0.55), m1_perc4_tune: f32 = tune("1 Perc 4"), m1_perc4_pan: f32 = pan("1 Perc 4", 0.5),

        // machine 2: fifteen channels, six tuning knobs, the trimmer for the clock that the others share, the closed hi-hat's length, and which snare is in
        m2_bass_level: f32 = level("2 Bass", 0.78), m2_bass_pan: f32 = pan("2 Bass", 0.0),
        m2_snare_level: f32 = level("2 Snare", 0.78), m2_snare_pan: f32 = pan("2 Snare", 0.0),
        m2_side_level: f32 = level("2 Sidestick", 0.58), m2_side_pan: f32 = pan("2 Sidestick", 0.0),
        m2_hat_level: f32 = level("2 Hi-Hat", 0.54), m2_hat_pan: f32 = pan("2 Hi-Hat", 0.25),
        m2_hitom_level: f32 = level("2 Hi Tom", 0.62), m2_hitom_pan: f32 = pan("2 Hi Tom", 0.4),
        m2_midtom_level: f32 = level("2 Mid Tom", 0.63), m2_midtom_pan: f32 = pan("2 Mid Tom", 0.0),
        m2_lotom_level: f32 = level("2 Lo Tom", 0.64), m2_lotom_pan: f32 = pan("2 Lo Tom", -0.4),
        m2_ride_level: f32 = level("2 Ride", 0.45), m2_ride_pan: f32 = pan("2 Ride", 0.35),
        m2_crash_level: f32 = level("2 Crash", 0.69), m2_crash_pan: f32 = pan("2 Crash", -0.4),
        m2_cabasa_level: f32 = level("2 Cabasa", 0.52), m2_cabasa_pan: f32 = pan("2 Cabasa", 0.2),
        m2_tamb_level: f32 = level("2 Tambourine", 0.57), m2_tamb_pan: f32 = pan("2 Tambourine", -0.2),
        m2_hiconga_level: f32 = level("2 Hi Conga", 0.6), m2_hiconga_pan: f32 = pan("2 Hi Conga", 0.3),
        m2_loconga_level: f32 = level("2 Lo Conga", 0.61), m2_loconga_pan: f32 = pan("2 Lo Conga", -0.3),
        m2_cowbell_level: f32 = level("2 Cowbell", 0.52), m2_cowbell_pan: f32 = pan("2 Cowbell", 0.2),
        m2_claps_level: f32 = level("2 Claps", 0.84), m2_claps_pan: f32 = pan("2 Claps", -0.1),
        m2_snare_tune: f32 = tune("2 Snare"), m2_hitom_tune: f32 = tune("2 Hi Tom"), m2_midtom_tune: f32 = tune("2 Mid Tom"), m2_lotom_tune: f32 = tune("2 Lo Tom"),
        m2_hiconga_tune: f32 = tune("2 Hi Conga"), m2_loconga_tune: f32 = tune("2 Lo Conga"), m2_others_tune: f32 = tune("2 Others"),
        m2_hat_decay: f32 = amount("2 Hihat Decay", 0.72), m2_snare_chip: bool = either("2 Snare Chip", false, &["1", "2"]),
    }
    with { rows: [[u16; ROWS]; PARTS] = rows }
    for { a: "Pattern A" in "Pattern A", b: "Pattern B" in "Pattern B", f: "Fill" in "Fill" }
    /// A pattern's rows, in the order of `sounds::row` after the accents.
    struct Rows(part) {
        accent: usize = row(part, "Accent"), bass: usize = row(part, "Bass"), snare: usize = row(part, "Snare"), rim: usize = row(part, "Rim Shot"),
        claps: usize = row(part, "Claps"), closed: usize = row(part, "Closed Hi-Hat"), open: usize = row(part, "Open Hi-Hat"), lotom: usize = row(part, "Lo Tom"),
        midtom: usize = row(part, "Mid Tom"), hitom: usize = row(part, "Hi Tom"), ride: usize = row(part, "Ride"), crash: usize = row(part, "Crash"),
        cowbell: usize = row(part, "Cowbell"), shaker: usize = row(part, "Shaker"), tamb: usize = row(part, "Tambourine"), loconga: usize = row(part, "Lo Conga"),
        hiconga: usize = row(part, "Hi Conga"), clave: usize = row(part, "Clave"), timbale: usize = row(part, "Timbale"),
    }
}
fn rows(read: &mut dyn FnMut(usize) -> f32) -> [[u16; ROWS]; PARTS] {
    std::array::from_fn(|part| std::array::from_fn(|i| read(Rows::at(part, i)) as u16))
}
const _: () = assert!(Rows::IDS.len() == ROWS && ROWS == DRUMS + 1);

/// What each machine has to itself, and what a keyboard's faders and knobs move while it is the second.
static SIDES: Sides = Sides {
    switch: Ix::machine as usize,
    own: [Ix::m1_bass_level as usize..Ix::m1_perc4_pan as usize + 1, Ix::m2_bass_level as usize..Ix::m2_snare_chip as usize + 1],
    faders: &[
        Ix::m2_bass_level as usize, Ix::m2_snare_level as usize, Ix::m2_hat_level as usize, Ix::m2_claps_level as usize, Ix::m2_hitom_level as usize,
        Ix::m2_midtom_level as usize, Ix::m2_lotom_level as usize, Ix::m2_crash_level as usize, Ix::volume as usize,
    ],
    knobs: &[
        Ix::m2_snare_tune as usize, Ix::m2_hitom_tune as usize, Ix::m2_midtom_tune as usize, Ix::m2_lotom_tune as usize, Ix::m2_hiconga_tune as usize,
        Ix::m2_loconga_tune as usize, Ix::m2_hat_decay as usize, Ix::m2_others_tune as usize,
    ],
};

const fn drum(name: &'static str, key: u8, hard: u8, row: u8) -> Drum {
    Drum { name, key, hard, row }
}
/// The three strengths of the buttons that share a sound: 12 and 6 dB down, and full.
const SOFT: u8 = 64;
const HALF: u8 = 90;
const FULL: u8 = 127;
/// Of a button that has its sound alone.
const ONE: u8 = 110;
static MACHINES: Machines = Machines {
    open: 1072,
    machine: Ix::machine as usize,
    parts: [Rows::at(0, 0), Rows::at(1, 0), Rows::at(2, 0)],
    part_names: PART_NAMES,
    write: Ix::write as usize,
    last: Ix::last as usize,
    rows: [
        ["Accent", "Bass", "Snare", "Rimshot", "Claps", "Closed hat", "Open hat", "Tom 5", "Tom 3", "Tom 1", "Ride", "Crash", "Cowbell", "Shaker", "Tambourine", "Conga lo", "Conga hi", "Clave hi", "Timbale"],
        ["Accent", "Bass", "Snare", "Sidestick", "Claps", "Hihat", "Open hihat", "Lo tom", "Mid tom", "Hi tom", "Ride", "Crash", "Cowbell", "Cabasa", "Tambourine", "Lo conga", "Hi conga", "", ""],
    ],
    keys: sounds::KEYS,
    drums: [
        &[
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
        &[
            drum("Hihat 1", 42, SOFT, 5), drum("Hihat 2", 42, FULL, 5), drum("Open", 46, ONE, 6), drum("Hi tom", 50, ONE, 9),
            drum("Mid tom", 47, ONE, 8), drum("Lo tom", 43, ONE, 7), drum("Ride 1", 51, SOFT, 10), drum("Ride 2", 51, FULL, 10),
            drum("Sidestick", 37, ONE, 3), drum("Snare 1", 38, SOFT, 2), drum("Snare 2", 38, HALF, 2), drum("Snare 3", 38, FULL, 2),
            drum("Bass 1", 36, SOFT, 1), drum("Bass 2", 36, FULL, 1), drum("Crash", 49, ONE, 11),
            drum("Cabasa 1", 70, SOFT, 13), drum("Cabasa 2", 70, FULL, 13), drum("Tamb 1", 54, SOFT, 14), drum("Tamb 2", 54, FULL, 14),
            drum("Hi conga", 62, ONE, 16), drum("Lo conga", 64, ONE, 15), drum("Cowbell", 56, ONE, 12), drum("Claps", 39, ONE, 4),
        ],
    ],
};

const fn c(ix: Ix, label: &'static str, kind: Kind) -> Control {
    Control { index: ix as usize, label, kind }
}
const PLAIN: Color32 = Color32::WHITE;
const SWITCH: Kind = Kind::Slide(&[("1", 0), ("2", 1)]);

/// The black machine: a card's fader under its two trimmers, and the buttons around the keypad.
fn first() -> Section {
    use Kind::{Cap, Fader, Pad, Tuning, Value};
    let mut s = Section::new("", PLAIN, vec![]).at(0.0, 0.0, 1240.0, 690.0)
        .place(1092.0, 52.0, c(Ix::machine, "Machine", SWITCH))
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
        ("Bass", Ix::m1_bass_level, Ix::m1_bass_tune, Ix::m1_bass_pan), ("Snare", Ix::m1_snare_level, Ix::m1_snare_tune, Ix::m1_snare_pan),
        ("Hi-hat", Ix::m1_hat_level, Ix::m1_hat_tune, Ix::m1_hat_pan), ("Toms", Ix::m1_toms1_level, Ix::m1_toms1_tune, Ix::m1_toms1_pan),
        ("Toms", Ix::m1_toms2_level, Ix::m1_toms2_tune, Ix::m1_toms2_pan), ("Cymbal", Ix::m1_cymbal_level, Ix::m1_cymbal_tune, Ix::m1_cymbal_pan),
        ("Perc 1", Ix::m1_perc1_level, Ix::m1_perc1_tune, Ix::m1_perc1_pan), ("Perc 2", Ix::m1_perc2_level, Ix::m1_perc2_tune, Ix::m1_perc2_pan),
        ("Perc 3", Ix::m1_perc3_level, Ix::m1_perc3_tune, Ix::m1_perc3_pan), ("Perc 4", Ix::m1_perc4_level, Ix::m1_perc4_tune, Ix::m1_perc4_pan),
    ].into_iter().enumerate() {
        let x = 80.0 + 68.0 * i as f32;
        s = s.place(x, 40.0, c(tune, "Tune", Tuning)).place(x, 84.0, c(pan, "Pan", Tuning)).place(x, 233.0, c(level, name, Fader));
    }
    s
}
/// The brown one: rhythm at the left, tuning and the mixer at the right.
fn second() -> Section {
    use Kind::{Cap, Centred, Choice, Knob, Pad, Silver, Slider, Tuning, Value};
    let mut s = Section::new("", PLAIN, vec![]).at(0.0, 0.0, 1240.0, 690.0)
        .place(1092.0, 52.0, c(Ix::machine, "Machine", SWITCH))
        .place(101.0, 234.0, c(Ix::outputs, "Outputs", Value))
        .place(101.0, 311.0, c(Ix::m2_snare_chip, "Snare chip", Value))
        .place(101.0, 388.0, c(Ix::fill, "Fill", Pad(PLAIN)))
        .place(183.0, 234.0, c(Ix::start, "Start by", Value))
        .place(389.0, 230.0, c(Ix::swing, "Shuffle", Choice(&[("A", 0), ("B", 1), ("C", 2), ("D", 3), ("E", 4), ("F", 5)])))
        .place(389.0, 300.0, c(Ix::scale, "Step length", Choice(&[("1/8T", 0), ("1/16T", 1), ("1/16", 2), ("1/32", 3)])))
        .place(596.4, 236.0, c(Ix::tempo, "Tempo", Silver(false)))
        .place(596.4, 552.0, c(Ix::run, "Play/Stop", Cap(PLAIN)))
        .light(596.4, 494.0)
        .place(1137.6, 240.0, c(Ix::volume, "Volume", Silver(true)))
        .place(1151.0, 352.0, c(Ix::m2_others_tune, "Tune", Tuning));
    for (i, (ix, name)) in [(Ix::swing_on, "Shuffles"), (Ix::write, "Write"), (Ix::vary, "Vary"), (Ix::every, "Fill every"), (Ix::last, "Last"), (Ix::cut, "Cut off")].into_iter().enumerate() {
        s = s.place(247.0 + 55.0 * i as f32, 388.0, c(ix, name, Value));
    }
    for (x, ix, name) in [
        (679.0, Ix::m2_snare_tune, "Snare"), (742.0, Ix::m2_hitom_tune, "Hi tom"), (804.0, Ix::m2_midtom_tune, "Mid tom"), (866.0, Ix::m2_lotom_tune, "Lo tom"),
        (928.0, Ix::m2_hiconga_tune, "Hi conga"), (990.0, Ix::m2_loconga_tune, "Lo conga"), (1054.0, Ix::m2_hat_decay, "Hihat decay"),
    ] { s = s.place(x, 236.0, c(ix, name, Knob)) }
    for (i, (name, level, pan)) in [
        ("Bass", Ix::m2_bass_level, Ix::m2_bass_pan), ("Snare", Ix::m2_snare_level, Ix::m2_snare_pan), ("Side\nstick", Ix::m2_side_level, Ix::m2_side_pan),
        ("Hi\nhat", Ix::m2_hat_level, Ix::m2_hat_pan), ("Hi\ntom", Ix::m2_hitom_level, Ix::m2_hitom_pan), ("Mid\ntom", Ix::m2_midtom_level, Ix::m2_midtom_pan),
        ("Lo\ntom", Ix::m2_lotom_level, Ix::m2_lotom_pan), ("Ride", Ix::m2_ride_level, Ix::m2_ride_pan), ("Crash", Ix::m2_crash_level, Ix::m2_crash_pan),
        ("Ca-\nbasa", Ix::m2_cabasa_level, Ix::m2_cabasa_pan), ("Tamb", Ix::m2_tamb_level, Ix::m2_tamb_pan), ("Hi\ncga", Ix::m2_hiconga_level, Ix::m2_hiconga_pan),
        ("Lo\ncga", Ix::m2_loconga_level, Ix::m2_loconga_pan), ("Cow\nbell", Ix::m2_cowbell_level, Ix::m2_cowbell_pan), ("Claps", Ix::m2_claps_level, Ix::m2_claps_pan),
    ].into_iter().enumerate() {
        let x = 669.0 + 32.0 * i as f32;
        s = s.place(x, 349.5, c(pan, name, Centred)).place(x, 526.0, c(level, name, Slider(PLAIN, &[])));
    }
    s
}

struct Drum82;

/// How far the second of two notes is late, and how many steps the two are. Triplets have no second of two, so they stay even.
fn swing(setting: usize, sixteenths: bool, scale: usize) -> (f64, u32) {
    let steps = (if sixteenths { 0.5 } else { 1.0 } / BEATS[scale.min(3)]).round() as u32;
    if scale < 2 { (0.0, 2) } else { (TICKS[setting.min(5)] / 48.0 - 0.5, steps) }
}

impl Instrument for Drum82 {
    const NAME: &'static str = "Drum-82";
    const CLAP_ID: &'static str = "dev.dpvy.drum82";
    const DESCRIPTION: &'static str = "Two drum machines, after the Oberheim DMX and LinnDrum";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::m1_bass_level as usize, Ix::m1_snare_level as usize, Ix::m1_hat_level as usize, Ix::m1_toms1_level as usize, Ix::m1_toms2_level as usize,
        Ix::m1_cymbal_level as usize, Ix::m1_perc1_level as usize, Ix::m1_perc2_level as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::m1_bass_tune as usize, Ix::m1_snare_tune as usize, Ix::m1_hat_tune as usize, Ix::m1_toms1_tune as usize, Ix::m1_toms2_tune as usize,
        Ix::m1_cymbal_tune as usize, Ix::m1_perc1_tune as usize, Ix::m1_perc2_tune as usize,
    ];
    const SIDES: Option<&'static Sides> = Some(&SIDES);
    const OUTPUTS: &'static [&'static str] = OUTPUTS;
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize];
    type Params = SynthParams;
    type Engine = Kit;

    fn panel() -> Panel {
        let rows = (0..PARTS).map(|part| {
            (0..ROWS).fold(Section::new("", PLAIN, vec![]).at(0.0, 690.0, 1240.0, 382.0), |s, row| {
                s.place(590.5, 738.0 + 17.0 * (row as f32 + 0.5), Control { index: Rows::at(part, row), label: "", kind: Kind::Steps })
            }).when(Ix::write as usize, &[part as u8])
        });
        let both = [first().when(Ix::machine as usize, &[0]), second().when(Ix::machine as usize, &[1])];
        Panel { name: "Drum-82", tagline: "Two drum machines", size: (1240, 690), style: machines(&MACHINES), rows: vec![both.into_iter().chain(rows).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let s = Settings::read(read);
        /// The first few of an array, and nothing for the rest.
        fn first<const N: usize, const M: usize>(some: [f32; N]) -> [f32; M] {
            std::array::from_fn(|i| some.get(i).copied().unwrap_or(0.0))
        }
        let one = Side {
            level: first::<_, STRIPS>([
                s.m1_bass_level, s.m1_snare_level, s.m1_hat_level, s.m1_toms1_level, s.m1_toms2_level, s.m1_cymbal_level, s.m1_perc1_level, s.m1_perc2_level, s.m1_perc3_level, s.m1_perc4_level,
            ]),
            pan: first([s.m1_bass_pan, s.m1_snare_pan, s.m1_hat_pan, s.m1_toms1_pan, s.m1_toms2_pan, s.m1_cymbal_pan, s.m1_perc1_pan, s.m1_perc2_pan, s.m1_perc3_pan, s.m1_perc4_pan]),
            tune: [s.m1_bass_tune, s.m1_snare_tune, s.m1_hat_tune, s.m1_toms1_tune, s.m1_toms2_tune, s.m1_cymbal_tune, s.m1_perc1_tune, s.m1_perc2_tune, s.m1_perc3_tune, s.m1_perc4_tune],
        };
        let two = Side {
            level: [
                s.m2_bass_level, s.m2_snare_level, s.m2_side_level, s.m2_hat_level, s.m2_hitom_level, s.m2_midtom_level, s.m2_lotom_level, s.m2_ride_level, s.m2_crash_level,
                s.m2_cabasa_level, s.m2_tamb_level, s.m2_hiconga_level, s.m2_loconga_level, s.m2_cowbell_level, s.m2_claps_level,
            ],
            pan: [
                s.m2_bass_pan, s.m2_snare_pan, s.m2_side_pan, s.m2_hat_pan, s.m2_hitom_pan, s.m2_midtom_pan, s.m2_lotom_pan, s.m2_ride_pan, s.m2_crash_pan,
                s.m2_cabasa_pan, s.m2_tamb_pan, s.m2_hiconga_pan, s.m2_loconga_pan, s.m2_cowbell_pan, s.m2_claps_pan,
            ],
            tune: first::<_, TUNES>([s.m2_snare_tune, s.m2_hitom_tune, s.m2_midtom_tune, s.m2_lotom_tune, s.m2_hiconga_tune, s.m2_loconga_tune, s.m2_others_tune]),
        };
        Patch {
            machine: s.machine.min(1),
            sides: [one, two],
            hat_decay: s.m2_hat_decay,
            chip: s.m2_snare_chip,
            volume: s.volume,
            tempo: s.tempo,
            run: s.run,
            with_song: s.start,
            fill: s.fill,
            rhythm: Rhythm {
                len: s.last.clamp(1, STEPS),
                beats: BEATS[s.scale.min(3)],
                vary: [Vary::A, Vary::Turns, Vary::B][s.vary.min(2)],
                every: [0, 16, 12, 8, 4, 2][s.every.min(5)],
            },
            swing: swing(s.swing, s.swing_on, s.scale),
            rows: s.rows,
            apart: s.outputs,
            rings: s.cut,
        }
    }
}

synth_plugin::export!(Drum82);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Drum82>::check_panel_and_presets();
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
    fn swing_has_the_originals_six_and_leaves_triplets_alone() {
        // as the DMX printed them: 66.7 is 66, and 70.8 is 71
        for (shown, ticks) in SWINGS.iter().zip(TICKS) { assert!((shown.trim_end_matches('%').parse::<f64>().unwrap() - ticks / 0.48).abs() < 0.7, "{shown}") }
        assert_eq!([swing(0, true, 2), swing(0, false, 3)].map(|s| s.0), [0.0; 2]);
        assert!((swing(4, true, 2).0 - 1.0 / 6.0).abs() < 1e-12);
        // two sixteenths or two eighths, in sixteenths and in thirty-seconds
        assert_eq!([(true, 2), (false, 2), (true, 3), (false, 3)].map(|(on, scale)| swing(1, on, scale).1), [2, 4, 4, 8]);
        for on in [false, true] { assert_eq!([swing(5, on, 0).0, swing(5, on, 1).0], [0.0; 2]) }
    }

    #[test]
    fn every_button_plays_a_drum_of_its_machine_and_writes_its_row() {
        for (side, drums) in MACHINES.drums.iter().enumerate() {
            for d in *drums {
                let played = sounds::struck(side, d.key).unwrap_or_else(|| panic!("{} of machine {} is silent", d.name, side + 1));
                assert!(!MACHINES.rows[side][d.row as usize].is_empty());
                let written = sounds::row(side, d.row as usize - 1, false).expect("a row with a drum");
                assert_eq!(sounds::SOUNDS[played].out, sounds::SOUNDS[written].out, "{}", d.name);
            }
            for row in 1..ROWS { assert_eq!(MACHINES.rows[side][row].is_empty(), sounds::row(side, row - 1, false).is_none(), "row {row} of machine {}", side + 1) }
        }
        assert_eq!(MACHINES.drums.map(|d| d.len()), [30, 23]);
    }
}
