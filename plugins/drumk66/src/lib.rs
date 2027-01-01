//! Drum-K66, a drum machine based on the Korg Mini Pops 7: parameters, the panel's layout, and the glue between host, hardware and voice.

mod beat;
mod kit;
mod voice;

use beat::{KEYS, Score};
use kit::Drum;
use nih_plug::prelude::*;
use synth_panel::{Control, Kind, Panel, SLAB_CAPS, Section, Slabs, slabs};
use synth_plugin::{Instrument, settings::*};
use voice::{Patch, Voice, key_of};

/// What is printed for each key: the upper row of names, then the lower one.
const NAMES: [&str; 2 * KEYS] = [
    "Waltz", "Samba", "Mambo", "Rumba", "Tango", "Bossanova", "Rock 1", "Rock 3", "March 2/4", "Swing", "Jazz Waltz", "Meringue", "Cha-cha", "Beguine", "Habanera", "Slow Rock", "Rock 2", "Rock 4", "March 6/8", "Latin Swing",
];
/// For the host, a key has both its names.
const KEY_NAMES: &[&str; KEYS] =
    &["Waltz / Jazz Waltz", "Samba / Meringue", "Mambo / Cha-cha", "Rumba / Beguine", "Tango / Habanera", "Bossanova / Slow Rock", "Rock 1 / Rock 2", "Rock 3 / Rock 4", "March 2/4 / March 6/8", "Swing / Latin Swing"];
const AND_NAMES: &[&str; KEYS + 1] = &{
    let mut names = ["Off"; KEYS + 1];
    let mut i = 0;
    while i < KEYS {
        names[i + 1] = KEY_NAMES[i];
        i += 1;
    }
    names
};

synth_plugin::settings! {
    struct Controls {
        rhythm: usize = pick("Rhythm", 6, KEY_NAMES),
        and: usize = pick("And Rhythm", 0, AND_NAMES),
        row: bool = either("Row", false, &["Upper", "Lower"]),
        tempo: f32 = FloatParam::new("Tempo", 120.0, FloatRange::Skewed { min: 34.0, max: 410.0, factor: 0.5 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        volume: f32 = amount("Volume", 0.9),
        balance: f32 = amount("Balance", 0.5),
        quijada: f32 = amount("Quijada", 0.5),
        guiro: f32 = amount("Guiro", 0.5),
        tambourine: f32 = amount("Tambourine", 0.5),
        cymbal1: f32 = amount("Cymbal 1 Level", 0.5),
        cymbal2: f32 = amount("Cymbal 2 Level", 0.5),
        hat: f32 = amount("Hi-Hat Level", 0.5),
        snare1: f32 = amount("Snare 1 Level", 0.5),
        snare2: f32 = amount("Snare 2 Level", 0.5),
        jingle: f32 = amount("Tambourine Level", 0.5),
        noise: f32 = amount("Noise Level", 0.5),
        rattle: f32 = amount("Quijada Speed", 0.5),
        edge: f32 = amount("Quijada Tone", 0.5),
        scrape: f32 = amount("Guiro Speed", 0.65),
        gain: f32 = amount("Preamp Gain", 0.1),
        run: bool = button("Run", false),
        start: bool = either("Start By", false, &["Key", "Song"]),
        quality: bool = either("Quality", false, &["Normal", "Fine"]),
    }
}

/// How the panel reaches the rhythms and the voices.
static PLATE: Slabs = Slabs {
    key: Ix::rhythm as usize,
    and: Ix::and as usize,
    lower: Ix::row as usize,
    names: NAMES,
    pads: {
        const fn pad(name: &'static str, d: Drum) -> (&'static str, u8) { (name, key_of(d)) }
        &[
            pad("Bass drum", Drum::Bass), pad("Snare 1", Drum::Snare1), pad("Snare 2", Drum::Snare2), pad("Rim shot", Drum::Rim), pad("Hi-hat", Drum::Hat), pad("Cymbal 1", Drum::Cymbal1), pad("Cymbal 2", Drum::Cymbal2),
            pad("Cow bell", Drum::CowBell), pad("Conga", Drum::Conga), pad("Large bongo", Drum::LargeBongo), pad("Small bongo", Drum::SmallBongo), pad("Claves", Drum::Claves), pad("Quijada", Drum::Quijada),
            pad("Guiro", Drum::Guiro), pad("Tambourine", Drum::Tambourine),
        ]
    },
};

struct DrumK66;

impl Instrument for DrumK66 {
    const NAME: &'static str = "Drum-K66";
    const CLAP_ID: &'static str = "dev.dpvy.drumk66";
    const DESCRIPTION: &'static str = "Drum machine with 20 rhythms, based on the Korg Mini Pops 7";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[Ix::quijada as usize, Ix::guiro as usize, Ix::tambourine as usize, Ix::volume as usize, Ix::balance as usize];
    const RUN: Option<usize> = Some(Ix::run as usize);
    const KNOBS: &'static [usize] = &[
        Ix::tempo as usize, Ix::cymbal1 as usize, Ix::cymbal2 as usize, Ix::hat as usize, Ix::snare1 as usize, Ix::snare2 as usize, Ix::jingle as usize, Ix::noise as usize,
    ];
    const KEPT: &'static [usize] = &[Ix::start as usize, Ix::quality as usize];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{BigDial, Cap, Fader, Set, Slide, Switch, Tuning, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let [blue, yellow] = SLAB_CAPS;
        let all = Section::new("", yellow, vec![]).at(0.0, 0.0, 1200.0, 640.0)
            .place(576.0, 276.0, c(Ix::volume, "Volume", Fader))
            .place(686.0, 276.0, c(Ix::balance, "Balance", Fader))
            .place(842.0, 254.0, c(Ix::tempo, "Tempo", BigDial(&[])))
            .place(980.0, 262.0, c(Ix::start, "Start by", Switch(&["Key", "Song"])))
            .place(1080.0, 262.0, c(Ix::row, "Row", Switch(&["Upper", "Lower"])))
            .place(118.0, 312.0, c(Ix::and, "Pushed together with", Value))
            .place(479.0, 530.0, c(Ix::rhythm, "", Set(&[])))
            .place(980.0, 528.0, c(Ix::run, "Start", Cap(yellow)))
            .place(600.0, 28.0, c(Ix::quality, "", Slide(&[("Normal", 0), ("Fine", 1)])));
        let sounds = Section::new("", blue, vec![]).at(0.0, 0.0, 1200.0, 640.0)
            .place(246.0, 276.0, c(Ix::quijada, "Quijada", Fader))
            .place(356.0, 276.0, c(Ix::guiro, "Guiro", Fader))
            .place(466.0, 276.0, c(Ix::tambourine, "Tambourine", Fader));
        let board = [
            (Ix::cymbal1, "Cymbal 1"), (Ix::cymbal2, "Cymbal 2"), (Ix::hat, "Hi-hat"), (Ix::snare1, "Snare 1"), (Ix::snare2, "Snare 2"), (Ix::jingle, "Tambourine"), (Ix::noise, "Noise"), (Ix::rattle, "Quijada speed"),
            (Ix::edge, "Quijada tone"), (Ix::scrape, "Guiro speed"), (Ix::gain, "Preamp"),
        ];
        let trimmers = board.into_iter().enumerate().fold(Section::new("", blue, vec![]).at(0.0, 0.0, 1200.0, 640.0), |s, (i, (ix, label))| s.place(101.0 + 92.0 * i as f32 + if i > 6 { 30.0 } else { 0.0 } + if i > 9 { 30.0 } else { 0.0 }, 110.0, c(ix, label, Tuning)));
        Panel { name: "Drum-K66", tagline: "Rhythm machine", size: (1200, 640), style: slabs(&PLATE), rows: vec![vec![all, sounds, trimmers]] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        Patch {
            panel: kit::Panel {
                balance: c.balance, volume: c.volume, quijada: c.quijada, guiro: c.guiro, tambourine: c.tambourine,
                loud: [c.cymbal1, c.cymbal2, c.hat, c.snare1, c.snare2, c.jingle, c.noise], scrapes: [c.rattle, c.edge, c.scrape], gain: c.gain,
            },
            score: Score { key: c.rhythm.min(KEYS - 1), and: c.and.checked_sub(1).map(|i| i.min(KEYS - 1)), lower: c.row },
            tempo: c.tempo,
            run: c.run,
            with_song: c.start,
            fine: c.quality,
        }
    }
}

synth_plugin::export!(DrumK66);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DrumK66>::check_panel_and_presets();
    }
    #[test]
    fn the_keys_have_the_rhythms_names() {
        let book = beat::book();
        for (name, r) in NAMES.iter().zip(book) { assert_eq!(*name, r.name) }
        for (i, both) in KEY_NAMES.iter().enumerate() { assert_eq!(*both, format!("{} / {}", NAMES[i], NAMES[i + KEYS])) }
    }
}
