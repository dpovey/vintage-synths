//! Plate-Et57: a plate reverb for any track, based on the EMT 140. The plate, its damper and its valve amplifier are `synth_dsp::fx::plate`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{fx::{Info, plate}, unit::Secs};
use synth_panel::{Color32, Control, Kind, Panel, SHEET, Section};
use synth_plugin::{outboard::Effect, settings::*};

synth_plugin::settings! {
    struct Controls {
        decay: f32 = FloatParam::new("Decay", plate::INFO.knobs[0].default, FloatRange::Linear { min: plate::SHORTEST_S, max: plate::LONGEST_S })
            .with_value_to_string(Arc::new(|v| format!("{v:.1} s")))
            .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches(['s', ' ']).parse().ok())).into(),
        before: Secs = time("Pre-Delay", 0.0, 0.0, plate::BEFORE_S, plate::INFO.knobs[1].power),
        cut: usize = pick("Bass Cut", 0, &["0", "1", "2", "3"]),
        plate: usize = pick("Plate", 0, &["Bright", "Dark"]),
        mix: f32 = percent("Mix", plate::INFO.knobs[4].default),
    }
}

/// Where the decay knob's scale has a number, in the knob's travel.
const SECONDS: &[(f32, &str)] = &[(at(1.0), "1"), (at(1.5), ""), (at(2.0), "2"), (at(2.5), ""), (at(3.0), "3"), (at(3.5), ""), (at(4.0), "4"), (at(4.5), "")];
const fn at(seconds: f32) -> f32 {
    (seconds - plate::SHORTEST_S) / (plate::LONGEST_S - plate::SHORTEST_S)
}

struct PlateEt57;

impl Effect for PlateEt57 {
    const NAME: &'static str = "Plate-Et57";
    const CLAP_ID: &'static str = "dev.dpvy.plateet57";
    const DESCRIPTION: &'static str = "Plate reverb based on the EMT 140";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &plate::INFO;
    const TAIL_S: f32 = plate::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Plate-Et57",
            tagline: "Plate reverb",
            size: (640, 340),
            style: SHEET,
            rows: vec![vec![
                // its colour is the damper's
                Section::new("", Color32::from_rgb(0xb0, 0x8d, 0x5c), vec![]).at(0.0, 0.0, 640.0, 340.0)
                    .place(315.0, 146.0, c(Ix::decay, "DECAY", Kind::Dial(SECONDS)))
                    .place(461.0, 124.0, c(Ix::before, "PRE-DELAY", Kind::Knob))
                    .place(567.0, 124.0, c(Ix::mix, "MIX", Kind::Knob))
                    .place(322.0, 290.0, c(Ix::cut, "BASS CUT", Kind::Switch(&["0", "1", "2", "3"])))
                    .place(514.0, 290.0, c(Ix::plate, "PLATE", Kind::Switch(&["BRIGHT", "DARK"]))),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.decay, c.before.0, c.cut as f32, c.plate as f32, c.mix]);
        true
    }
}

synth_plugin::export_effect!(PlateEt57);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PlateEt57>::check_panel();
}
