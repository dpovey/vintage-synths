//! Flange-Eh78: a flanger, based on the Electro-Harmonix Deluxe Electric Mistress. The sound is `synth_dsp::fx::flange`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, flange};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

synth_plugin::settings! {
    struct Controls {
        rate: f32 = law("Rate", flange::INFO.knobs[0].default, 1.0, flange::hertz, "Hz"),
        range: f32 = percent("Range", flange::INFO.knobs[1].default),
        color: f32 = percent("Color", flange::INFO.knobs[2].default),
        mode: usize = pick("Mode", 0, &["Flange", "Filter Matrix"]),
        on: bool = button("On", true),
    }
}

struct FlangeEh78;

impl Effect for FlangeEh78 {
    const NAME: &'static str = "Flange-Eh78";
    const CLAP_ID: &'static str = "dev.dpvy.flangeeh78";
    const DESCRIPTION: &'static str = "Flanger, based on the Electro-Harmonix Deluxe Electric Mistress";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &flange::INFO;
    const TAIL_S: f32 = flange::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Flange-Eh78",
            tagline: "Flanger",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x1f, 0x7a, 0x45), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(168.0, 88.0, c(Ix::color, "COLOR", Kind::Knob))
                    .place(280.0, 88.0, c(Ix::range, "RANGE", Kind::Knob))
                    .place(392.0, 88.0, c(Ix::rate, "RATE", Kind::Knob))
                    .place(280.0, 194.0, c(Ix::mode, "", Kind::Switch(&["FLANGE", "FILTER MATRIX"])))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.rate, c.range, c.color, c.mode as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FlangeEh78);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FlangeEh78>::check_panel();
}
