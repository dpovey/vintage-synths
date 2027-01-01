//! Fuzz-Se73: a fuzz pedal, based on the Shin-ei FY-2. The sound is `synth_dsp::fx::scoop`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, scoop};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Effect, settings::*};

const PICKUP: &[&str] = &["LINE", "PICKUP"];

synth_plugin::settings! {
    struct Controls {
        volume: f32 = percent("Volume", scoop::INFO.knobs[0].default),
        fuzz: f32 = percent("Fuzz", scoop::INFO.knobs[1].default),
        scoop: f32 = percent("Scoop", scoop::INFO.knobs[2].default),
        guitar: f32 = percent("Guitar", scoop::INFO.knobs[3].default),
        pickup: usize = pick("Pickup", scoop::INFO.knobs[4].default as usize, PICKUP),
        on: bool = button("On", true),
    }
}

struct FuzzSe73;

impl Effect for FuzzSe73 {
    const NAME: &'static str = "Fuzz-Se73";
    const CLAP_ID: &'static str = "dev.dpvy.fuzzse73";
    const DESCRIPTION: &'static str = "Fuzz pedal, based on the Shin-ei FY-2";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &scoop::INFO;
    const TAIL_S: f32 = scoop::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Fuzz-Se73",
            tagline: "Fuzz",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x8a, 0x3a, 0x2c), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(145.0, 88.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(235.0, 88.0, c(Ix::fuzz, "FUZZ", Kind::Knob))
                    .place(325.0, 88.0, c(Ix::scoop, "SCOOP", Kind::Knob))
                    .place(415.0, 88.0, c(Ix::guitar, "GUITAR", Kind::Knob))
                    .place(390.0, 194.0, c(Ix::pickup, "", Kind::Switch(PICKUP)))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.volume, c.fuzz, c.scoop, c.guitar, c.pickup as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FuzzSe73);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FuzzSe73>::check_panel();
}
