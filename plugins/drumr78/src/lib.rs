//! Drum-R78, a drum machine based on the Roland CR-78: parameters, the panel's layout, and the glue between host, hardware and voice.

mod beat;
mod kit;
mod voice;

use beat::{ACCENT, BUTTONS, FILLS, Program, Score, TRACKS, Variation};
use kit::Drum;
use nih_plug::prelude::*;
use synth_panel::{Boxed, Color32, Control, Kind, Panel, Section, boxed};
use synth_plugin::{Instrument, settings::*};
use voice::{Outputs, Patch, Voice, key_of};

const BUTTON_NAMES: &[&str; BUTTONS] = &[
    "Rock-1", "Rock-2", "Rock-3", "Rock-4", "Disco-1", "Disco-2", "Waltz", "Shuffle", "Slow Rock", "Swing", "Foxtrot/Tango", "Boogie", "Enka", "Bossa Nova", "Samba", "Mambo/Chacha", "Beguine/Rhumba",
];
const AND_NAMES: &[&str; BUTTONS + 1] = &{
    let mut names = ["Off"; BUTTONS + 1];
    let mut i = 0;
    while i < BUTTONS {
        names[i + 1] = BUTTON_NAMES[i];
        i += 1;
    }
    names
};
const VARIATIONS: &[&str; 3 + FILLS] = &["Off", "Rhythm A/B", "Break", "Fill In 1", "Fill In 2", "Fill In 3", "Fill In 4", "Fill In 5", "Fill In 6", "Fill In 7", "Rolling HB", "Rolling SD"];
const MEASURES: &[&str; 5] = &["2", "4", "8", "12", "16"];
const EVERY: [u32; 5] = [2, 4, 8, 12, 16];
const FADES: &[&str; 3] = &["Off", "Short", "Long"];
const PROGRAMS: &[&str; 5] = &["Off", "I", "II", "III", "IV"];
const WRITES: &[&str; 4] = &["I", "II", "III", "IV"];
/// What a program's track can strike, as the original's selector has it, with the cow bell.
const INSTRUMENTS: [(&str, usize); 12] = [
    ("Bass Drum", Drum::Bass as usize), ("Snare Drum", Drum::Snare as usize), ("Rim Shot", Drum::Rim as usize), ("Hi-Hat", Drum::Hat as usize), ("Cymbal", Drum::Cymbal as usize),
    ("Maracas", Drum::Maracas as usize), ("Claves", Drum::Claves as usize), ("Cow Bell", Drum::Bell as usize), ("High Bongo", Drum::HighBongo as usize), ("Low Bongo", Drum::LowBongo as usize),
    ("Low Conga", Drum::Conga as usize), ("Accent", ACCENT),
];
const INSTRUMENT_NAMES: &[&str; 12] = &{
    let mut names = [""; 12];
    let mut i = 0;
    while i < 12 {
        names[i] = INSTRUMENTS[i].0;
        i += 1;
    }
    names
};
/// A track's 96 clocks are in six rows of sixteen.
const PARTS: usize = 6;

synth_plugin::settings! {
    struct Controls {
        rhythm: usize = pick("Rhythm", 0, BUTTON_NAMES),
        and: usize = pick("And Rhythm", 0, AND_NAMES),
        version: bool = either("Version", false, &["A", "B"]),
        variation: usize = pick("Variation", 0, VARIATIONS),
        measure: usize = pick("Measure", 1, MEASURES),
        auto: bool = either("Variation By", false, &["Measure", "Manual"]),
        manual: bool = button("Manual", false),
        volume: f32 = amount("Volume", 0.8),
        balance: f32 = amount("Balance", 0.5),
        metal: f32 = amount("Metallic Beat", 0.0),
        tambourine: f32 = amount("Tambourine", 0.0),
        guiro: f32 = amount("Guiro", 0.0),
        accent: f32 = amount("Accent", 0.5),
        tempo: f32 = FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        no_cymbals: bool = button("Cancel Cymbal and Hi-Hat", false),
        no_bass: bool = button("Cancel Bass Drum", false),
        no_snare: bool = button("Cancel Snare Drum", false),
        no_bells: bool = button("Cancel Cow Bell and Claves", false),
        fade_in: usize = pick("Fade In", 0, FADES),
        fade_out: usize = pick("Fade Out", 0, FADES),
        run: bool = button("Run", false),
        start: bool = either("Start By", false, &["Button", "Song"]),
        program: usize = pick("Program", 0, PROGRAMS),
        write: usize = pick("Program Write", 0, WRITES),
        outputs: usize = pick("Outputs", 0, &["Low", "High", "Apart"]),
        quality: bool = either("Quality", false, &["Normal", "Fine"]),
    }
    with { programs: [Program; 4] = programs }
    for { 1: "Program I" in "Program I", 2: "Program II" in "Program II", 3: "Program III" in "Program III", 4: "Program IV" in "Program IV" }
    /// Each track's instrument and its clocks, sixteen in a row.
    struct Tracks(part) {
        i1: usize = pick(&format!("{part} Track 1"), 0, INSTRUMENT_NAMES), a1: usize = clocks(part, 1, 0), b1: usize = clocks(part, 1, 1), c1: usize = clocks(part, 1, 2),
        d1: usize = clocks(part, 1, 3), e1: usize = clocks(part, 1, 4), f1: usize = clocks(part, 1, 5),
        i2: usize = pick(&format!("{part} Track 2"), 1, INSTRUMENT_NAMES), a2: usize = clocks(part, 2, 0), b2: usize = clocks(part, 2, 1), c2: usize = clocks(part, 2, 2),
        d2: usize = clocks(part, 2, 3), e2: usize = clocks(part, 2, 4), f2: usize = clocks(part, 2, 5),
        i3: usize = pick(&format!("{part} Track 3"), 3, INSTRUMENT_NAMES), a3: usize = clocks(part, 3, 0), b3: usize = clocks(part, 3, 1), c3: usize = clocks(part, 3, 2),
        d3: usize = clocks(part, 3, 3), e3: usize = clocks(part, 3, 4), f3: usize = clocks(part, 3, 5),
        i4: usize = pick(&format!("{part} Track 4"), 11, INSTRUMENT_NAMES), a4: usize = clocks(part, 4, 0), b4: usize = clocks(part, 4, 1), c4: usize = clocks(part, 4, 2),
        d4: usize = clocks(part, 4, 3), e4: usize = clocks(part, 4, 4), f4: usize = clocks(part, 4, 5),
    }
}
fn clocks(part: &str, track: usize, sixth: usize) -> Setting<usize> { row(part, &format!("Track {track} Clocks {}-{}", 16 * sixth + 1, 16 * sixth + 16)) }
const _: () = assert!(Tracks::IDS.len() == TRACKS * (1 + PARTS));
fn programs(read: &mut dyn FnMut(usize) -> f32) -> [Program; 4] {
    std::array::from_fn(|program| Program {
        rows: std::array::from_fn(|track| {
            let mut at = |i: usize| read(Tracks::at(program, track * (1 + PARTS) + i)) as u64;
            let instrument = INSTRUMENTS[(at(0) as usize).min(11)].1;
            let all: u128 = (0..PARTS).fold(0, |all, i| all | (at(1 + i) as u128) << (16 * i));
            (instrument, [(all & (1 << 48) - 1) as u64, (all >> 48) as u64])
        }),
    })
}

/// How the panel's buttons and its drawer reach the rhythms and the programs.
static BOX: Boxed = Boxed {
    open: 880,
    rhythm: Ix::rhythm as usize,
    and: Ix::and as usize,
    version: Ix::version as usize,
    program: Ix::program as usize,
    write: Ix::write as usize,
    first: [Tracks::at(0, 0), Tracks::at(1, 0), Tracks::at(2, 0), Tracks::at(3, 0)],
    pads: {
        const fn pad(name: &'static str, d: Drum) -> (&'static str, u8) { (name, key_of(d)) }
        &[
            pad("Bass drum", Drum::Bass), pad("Snare drum", Drum::Snare), pad("Rim shot", Drum::Rim), pad("Hi-hat", Drum::Hat), pad("Cymbal", Drum::Cymbal), pad("Maracas", Drum::Maracas), pad("Claves", Drum::Claves),
            pad("Cow bell", Drum::Bell), pad("High bongo", Drum::HighBongo), pad("Low bongo", Drum::LowBongo), pad("Low conga", Drum::Conga), pad("Tambourine", Drum::Tambourine), pad("Guiro", Drum::Guiro), pad("Metallic", Drum::Metal),
        ]
    },
};

struct DrumR78;

impl Instrument for DrumR78 {
    const NAME: &'static str = "Drum-R78";
    const CLAP_ID: &'static str = "dev.dpvy.drumr78";
    const DESCRIPTION: &'static str = "Drum machine with 34 rhythms and programs, based on the Roland CR-78";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[Ix::volume as usize, Ix::balance as usize, Ix::metal as usize, Ix::tambourine as usize, Ix::guiro as usize];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[Ix::accent as usize, Ix::tempo as usize];
    const OUTPUTS: &'static [&'static str] = &["Low", "High"];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::outputs as usize, Ix::quality as usize];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{BigDial, Cap, Fader, Pad, Rotary, Set, Slide, Steps, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let white = Color32::WHITE;
        let mut s = Section::new("", white, vec![]).at(0.0, 0.0, 1200.0, 640.0)
            .place(150.0, 148.0, c(Ix::variation, "Variation", Rotary(&["OFF", "RHYTHM", "BREAK", "1", "2", "3", "4", "5", "6", "7", "HB", "SD"])))
            .place(150.0, 306.0, c(Ix::measure, "Measure", Rotary(&["2", "4", "8", "12", "16"])))
            .place(76.0, 410.0, c(Ix::auto, "", Slide(&[("Auto", 0), ("Manual", 1)])))
            .place(180.0, 410.0, c(Ix::manual, "Manual", Pad(white)))
            .place(320.0, 180.0, c(Ix::volume, "Volume", Fader))
            .place(384.0, 180.0, c(Ix::balance, "Balance", Fader))
            .place(476.0, 180.0, c(Ix::metal, "Metallic\nbeat", Fader))
            .place(540.0, 180.0, c(Ix::tambourine, "Tam-\nbourine", Fader))
            .place(604.0, 180.0, c(Ix::guiro, "Guiro", Fader))
            .place(746.0, 148.0, c(Ix::accent, "Accent", BigDial(&[])))
            .place(912.0, 148.0, c(Ix::tempo, "Tempo", BigDial(&[])))
            .place(1098.0, 126.0, c(Ix::fade_in, "Fade in", Slide(&[("Off", 0), ("Short", 1), ("Long", 2)])))
            .place(1098.0, 184.0, c(Ix::fade_out, "Fade out", Slide(&[("Off", 0), ("Short", 1), ("Long", 2)])))
            .light(1098.0, 236.0)
            .place(1098.0, 288.0, c(Ix::run, "Start/stop", Cap(white)))
            .place(1098.0, 372.0, c(Ix::version, "Rhythm", Slide(&[("A", 0), ("B", 1)])))
            .place(476.0, 336.0, c(Ix::program, "Program rhythm", Set(&["Off", "I", "II", "III", "IV"])))
            .place(1058.0, 434.0, c(Ix::start, "Start by", Slide(&[("Button", 0), ("Song", 1)])))
            .place(1145.0, 434.0, c(Ix::quality, "Quality", Slide(&[("Normal", 0), ("Fine", 1)])))
            .place(1098.0, 492.0, c(Ix::outputs, "Output", Slide(&[("Low", 0), ("High", 1), ("Apart", 2)])))
            .place(623.0, 482.0, c(Ix::rhythm, "", Set(&[])))
            .place(352.0, 438.0, c(Ix::and, "Pushed together with", Value));
        for (i, (ix, label)) in [(Ix::no_cymbals, "Cymbal\nhi-hat"), (Ix::no_bass, "Bass\ndrum"), (Ix::no_snare, "Snare\ndrum"), (Ix::no_bells, "Cow bell\nclaves")].into_iter().enumerate() {
            s = s.place(728.0 + 72.0 * i as f32, 326.0, c(ix, label, Cap(Color32::BLACK)));
        }
        // in the drawer: the programs
        s = s.place(110.0, 680.0, c(Ix::write, "Write", Slide(&[("I", 0), ("II", 1), ("III", 2), ("IV", 3)])));
        let tracks = (0..4).map(|program| {
            (0..TRACKS).fold(Section::new("", white, vec![]).at(0.0, 640.0, 1200.0, 240.0), |s, track| {
                let y = 738.0 + 28.0 * track as f32;
                let at = |i: usize| Tracks::at(program, track * (1 + PARTS) + i);
                (0..PARTS).fold(s.place(104.0, y, Control { index: at(0), label: "", kind: Value }), |s, i| {
                    s.place(Boxed::CELLS.0 + Boxed::CELLS.1 * (16.0 * i as f32 + 8.0), y, Control { index: at(1 + i), label: "", kind: Steps })
                })
            }).when(Ix::write as usize, &[program as u8])
        });
        Panel { name: "Drum-R78", tagline: "Rhythm machine", size: (1200, 640), style: boxed(&BOX), rows: vec![std::iter::once(s).chain(tracks).collect()] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        Patch {
            panel: kit::Panel { balance: c.balance, tambourine: c.tambourine, guiro: c.guiro, metal: c.metal, accent: c.accent, volume: c.volume },
            score: Score {
                rhythm: c.rhythm.min(BUTTONS - 1),
                and: c.and.checked_sub(1).map(|i| i.min(BUTTONS - 1)),
                version: c.version as usize,
                variation: match c.variation { 0 => Variation::Off, 1 => Variation::Other, 2 => Variation::Break, n => Variation::Fill((n - 3).min(FILLS - 1)) },
                every: if c.auto { 0 } else { EVERY[c.measure.min(4)] },
                program: c.program.checked_sub(1).map(|i| c.programs[i.min(3)]),
            },
            cancel: [c.no_cymbals, c.no_bass, c.no_snare, c.no_bells],
            fades: [c.fade_in.min(2), c.fade_out.min(2)],
            manual: c.manual,
            tempo: c.tempo,
            run: c.run,
            with_song: c.start,
            outputs: [Outputs::Low, Outputs::High, Outputs::Apart][c.outputs.min(2)],
            fine: c.quality,
        }
    }
}

synth_plugin::export!(DrumR78);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumR78>::check_panel_and_presets();
    }
    #[test]
    fn every_patch_plays_at_every_rate() {
        synth_plugin::Synth::<DrumR78>::check_rates();
    }
    #[test]
    fn the_buttons_have_the_rhythms_names() {
        for (name, r) in BUTTON_NAMES.iter().zip(&beat::book().rhythms) {
            let [a, b] = r.names;
            assert_eq!(*name, if a == b { a.to_string() } else { format!("{a}/{b}") });
        }
    }
    #[test]
    fn a_programs_clocks_are_read_in_order() {
        let first = Tracks::at(1, 0);
        // track 1 strikes at the first clock, the 18th, and the 50th, which is the second measure's second
        let got = programs(&mut |i| match i { i if i == first => 3.0, i if i == first + 1 => 1.0, i if i == first + 2 => 2.0, i if i == first + 4 => 2.0, _ => 0.0 })[1];
        assert_eq!(got.rows[0], (Drum::Hat as usize, [1 | 1 << 17, 2]));
    }
}
